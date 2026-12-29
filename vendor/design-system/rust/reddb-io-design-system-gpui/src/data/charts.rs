#[path = "monitor.rs"]
mod monitor;
#[path = "time_axes.rs"]
pub(super) mod time_axes;
#[path = "histogram.rs"]
mod histogram;
pub use histogram::{Histogram, HistogramSize};
pub(crate) use histogram::paint_covered;
pub use monitor::{CountPlacement, LegendOverflow, MonitorOptions, MonitorView};
pub use super::plot::ChartCurve;
pub use super::sparkline::{Sparkline, SparklineSize, SparklineVariant};
use super::chart_scale::value_scale;
use super::plot::{Marks, Range, Trace, drawing, empty};
use super::{ChartReadout, VizPinnedPoint, VizSyncAction, VizSyncStore, VizTooltip, VizTooltipRow};
use crate::{Appearance, Color, SeriesRole, TextRole};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, Bounds, ClickEvent, Div, ElementId, Entity,
    InteractiveElement as _, IntoElement, MouseButton, ParentElement as _, Pixels, RenderOnce,
    Role, SharedString, Stateful, StatefulInteractiveElement as _, Styled, TestSupportExt as _,
    Window, base::ObservedElement, canvas, div, px, relative,
};
use std::{cell::Cell, rc::Rc};

/// Plot height expressed in rows of the current Density.
#[derive(Clone, Copy, Default)]
pub enum ChartSize {
    /// Two control rows.
    ExtraSmall,
    /// Three control rows.
    Small,
    /// Six control rows.
    #[default]
    Medium,
    /// Ten control rows.
    Large,
    /// Fourteen control rows.
    ExtraLarge,
}

impl ChartSize {
    fn height(self, appearance: &Appearance) -> Pixels {
        appearance.spatial().control_height_md() * self.rows()
    }

    /// The web's `CHART_ROWS`.
    pub(crate) fn rows(self) -> f32 {
        match self {
            Self::ExtraSmall => 2.,
            Self::Small => 3.,
            Self::Medium => 6.,
            Self::Large => 10.,
            Self::ExtraLarge => 14.,
        }
    }
}

/// An observation at a Unix timestamp in milliseconds.
#[derive(Clone, Copy, Debug)]
pub struct TimeSeriesPoint {
    timestamp: i64,
    value: Option<f64>,
}

impl TimeSeriesPoint {
    /// Creates an observation. `None` or a non-finite reading leaves a gap.
    pub fn new(timestamp: i64, value: impl Into<Option<f64>>) -> Self {
        Self {
            timestamp,
            value: finite(value.into()),
        }
    }
}

fn time_value_at(points: &[TimeSeriesPoint], timestamp: i64) -> Option<f64> {
    let index = points
        .binary_search_by_key(&timestamp, |p| p.timestamp)
        .ok()?;
    points[index].value
}

/// A named series whose samples share the plot axes with the other datasets.
#[derive(Clone)]
pub struct TimeSeriesDataset {
    icon: Option<crate::IconName>,
    shape: Option<ChartCurve>,
    dashed: bool,
    label: SharedString,
    points: Rc<Vec<TimeSeriesPoint>>,
    series: Option<SeriesRole>,
}

impl TimeSeriesDataset {
    /// Creates a dataset and orders its samples chronologically.
    pub fn new(
        label: impl Into<SharedString>,
        points: impl IntoIterator<Item = TimeSeriesPoint>,
    ) -> Self {
        let mut points: Vec<_> = points.into_iter().collect();
        points.sort_by_key(|sample| sample.timestamp);
        Self {
            label: label.into(),
            points: Rc::new(points),
            series: None,
            icon: None,
            shape: None,
            dashed: false,
        }
    }

    /// Show an icon instead of the series name in compact monitors.
    pub fn icon(mut self, icon: crate::IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Overrides interpolation for this series.
    pub fn shape(mut self, shape: ChartCurve) -> Self {
        self.shape = Some(shape);
        self
    }

    /// Draw a dashed stroke independently of interpolation.
    pub fn dashed(mut self, dashed: bool) -> Self {
        self.dashed = dashed;
        self
    }

    fn pin_detail(&self, pin: &VizPinnedPoint, current: i64) -> Option<String> {
        let delta = pin.compare_in_series(current as f64, |x| {
            if x.fract() != 0. {
                return None;
            }
            time_value_at(&self.points, x as i64)
        })?;
        if delta.delta_x == 0. {
            return Some("Pinned A".to_owned());
        }
        let sign = |v: f64| if v > 0. { "+" } else { "" };
        let mut detail = format!(
            "vs A: {}{}",
            sign(delta.delta_y),
            super::plot::number(delta.delta_y)
        );
        if let Some(percent) = delta.percent_change {
            detail.push_str(&format!(" ({}{percent:.1}%)", sign(percent)));
        }
        Some(detail)
    }

    /// Sets a stable color role when the caller reorders datasets.
    pub fn series(mut self, series: SeriesRole) -> Self {
        self.series = Some(series);
        self
    }

    pub(super) fn name(&self) -> &SharedString {
        &self.label
    }

    /// Each sample's timestamp and reading, in time order; `None` is a gap.
    /// The samples inside a time range.
    pub(super) fn within(&self, (from, to): (f64, f64)) -> Self {
        let mut inside = self.clone();
        Rc::make_mut(&mut inside.points).retain(|point| (from..=to).contains(&(point.timestamp as f64)));
        inside
    }

    pub(super) fn samples(&self) -> impl Iterator<Item = (i64, Option<f64>)> + '_ {
        self.points.iter().map(|point| (point.timestamp, point.value))
    }
}

/// Each identity's position in the web's `automaticChartPalette`: the distinct names in
/// `Intl.Collator("en", { numeric: true })` order, so reordering datasets never repaints
/// one. Returns the positions, in input order, and how many identities compete.
pub(super) fn automatic_chart_positions(names: &[&str]) -> (Vec<usize>, usize) {
    let mut sorted: Vec<&str> = names.to_vec();
    sorted.sort_by(|a, b| natural_order(a, b).then_with(|| a.cmp(b)));
    sorted.dedup();
    let positions = names
        .iter()
        .map(|name| sorted.iter().position(|other| other == name).unwrap_or(0))
        .collect();
    (positions, sorted.len())
}

/// A numeric, case-insensitive collation: digit runs compare by value, letters by their
/// lowercase form, as `Intl.Collator("en", { numeric: true })` orders plain names.
fn natural_order(a: &str, b: &str) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    let (mut a, mut b) = (a.chars().peekable(), b.chars().peekable());
    loop {
        match (a.peek().copied(), b.peek().copied()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(x), Some(y)) if x.is_ascii_digit() && y.is_ascii_digit() => {
                let run = |chars: &mut std::iter::Peekable<std::str::Chars>| {
                    let mut digits = String::new();
                    while let Some(digit) = chars.next_if(char::is_ascii_digit) {
                        digits.push(digit);
                    }
                    digits.trim_start_matches('0').to_owned()
                };
                let (x, y) = (run(&mut a), run(&mut b));
                let order = x.len().cmp(&y.len()).then_with(|| x.cmp(&y));
                if order != Ordering::Equal {
                    return order;
                }
            }
            (Some(x), Some(y)) => {
                let order = x.to_lowercase().cmp(y.to_lowercase());
                if order != Ordering::Equal {
                    return order;
                }
                a.next();
                b.next();
            }
        }
    }
}

/// Each dataset's paint: its explicit Series Role, otherwise the web's automatic chart
/// palette by sorted name (`chartColor` over `automaticChartPalette`).
pub(super) fn dataset_colors(a: &Appearance, datasets: &[TimeSeriesDataset]) -> Vec<gpui_kit::Hsla> {
    dataset_paints(a, datasets).into_iter().map(|paint| paint.gpui()).collect()
}

/// As [`dataset_colors`], for the parts that take a DS color.
pub(super) fn dataset_paints(a: &Appearance, datasets: &[TimeSeriesDataset]) -> Vec<Color> {
    let names: Vec<&str> = datasets.iter().map(|dataset| dataset.label.as_ref()).collect();
    let (positions, count) = automatic_chart_positions(&names);
    datasets
        .iter()
        .zip(positions)
        .map(|(dataset, position)| {
            dataset.series.map_or_else(|| a.chart_color(position, count), |role| a.series_color(role))
        })
        .collect()
}

/// Where the tooltip stands in the plot: at the pointer, or at the sample the keyboard chose.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct PlotHover {
    at: Option<(f32, f32)>,
    keyboard: bool,
    /// The plot's size, for a chart whose cursor another one of its group moves.
    size: (f32, f32),
}

type SelectTime = Rc<dyn Fn(i64, &mut Window, &mut App)>;
type FormatValue = Rc<dyn Fn(f64) -> SharedString>;
type HiddenChange = Rc<dyn Fn(Vec<SharedString>, &mut Window, &mut App)>;

/// A TimeSeries' five sizes, each relative to Density (`time-series.spec.json`): `Xs` a
/// compact tile with a two-row plot and a tighter readout, `Sm` three rows, `Md` six,
/// `Lg` ten and `Xl` fourteen.
pub type TimeSeriesSize = crate::specs::time_series::Size;

/// The plot's rows of md controls: the web's `CHART_ROWS`.
fn plot_rows(size: TimeSeriesSize) -> f32 {
    match size {
        TimeSeriesSize::Xs => 2.,
        TimeSeriesSize::Sm => 3.,
        TimeSeriesSize::Md => 6.,
        TimeSeriesSize::Lg => 10.,
        TimeSeriesSize::Xl => 14.,
    }
}

impl From<ChartSize> for TimeSeriesSize {
    fn from(size: ChartSize) -> Self {
        match size {
            ChartSize::ExtraSmall => Self::Xs,
            ChartSize::Small => Self::Sm,
            ChartSize::Medium => Self::Md,
            ChartSize::Large => Self::Lg,
            ChartSize::ExtraLarge => Self::Xl,
        }
    }
}

/// The web TimeSeries' marks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TimeSeriesVariant {
    /// Each series' own range, drawn as a line.
    #[default]
    Line,
    /// Each series filled to zero at 0.3 under its line.
    Area,
    /// Contributions stacked around zero, each band filled at 0.7 under its top edge.
    StackedArea,
    /// Columns around each sample, stacked around zero.
    Bar,
}

/// A native chart for one or more named numeric series over time.
#[derive(IntoElement)]
pub struct TimeSeries {
    monitor: Option<MonitorOptions>,
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    datasets: Vec<TimeSeriesDataset>,
    size: Option<TimeSeriesSize>,
    minimal: Option<bool>,
    height: Option<Pixels>,
    fill_height: bool,
    variant: TimeSeriesVariant,
    curve: ChartCurve,
    format: Option<FormatValue>,
    format_time: Option<Rc<dyn Fn(i64) -> SharedString>>,
    readout: ChartReadout,
    hidden: Option<Vec<SharedString>>,
    on_hidden_change: Option<HiddenChange>,
    store: Option<Entity<VizSyncStore>>,
    interactive: bool,
    on_select: Option<SelectTime>,
}

impl TimeSeries {
    /// Creates a medium line chart with a shared time and value axis.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        datasets: impl IntoIterator<Item = TimeSeriesDataset>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            datasets: datasets.into_iter().collect(),
            monitor: None,
            size: None,
            minimal: None,
            height: None,
            fill_height: false,
            variant: TimeSeriesVariant::Line,
            curve: ChartCurve::default(),
            interactive: true,
            on_select: None,
            store: None,
            format: None,
            format_time: None,
            readout: ChartReadout::default(),
            hidden: None,
            on_hidden_change: None,
        }
    }

    /// Sets the size, relative to Density: the plot's rows and the legend's and readout's
    /// rhythm. Omitted, six rows with `Md`'s legend and readout. Takes a [`ChartSize`] too.
    pub fn size(mut self, size: impl Into<TimeSeriesSize>) -> Self {
        self.size = Some(size.into());
        self
    }

    /// Overrides the Density-based plot height, or its minimum when filling the parent.
    pub fn height(mut self, height: Pixels) -> Self {
        self.height = positive_height(height);
        self
    }

    /// Fills a bounded parent vertically, keeping the nominal plot height as a minimum.
    pub fn fill_height(mut self) -> Self {
        self.fill_height = true;
        self
    }

    /// Selects smooth or straight interpolation for lines and areas.
    pub fn curve(mut self, curve: ChartCurve) -> Self {
        self.curve = curve;
        self
    }

    /// Fills under each series down to zero: the `Area` variant, or back to `Line`.
    pub fn area(mut self, area: bool) -> Self {
        self.variant = if area { TimeSeriesVariant::Area } else { TimeSeriesVariant::Line };
        self
    }

    /// Chooses lines, areas filled to zero, or stacked areas.
    pub fn variant(mut self, variant: TimeSeriesVariant) -> Self {
        self.variant = variant;
        self
    }

    /// The datasets (by label) the plot and the readings leave out. The legend restores them.
    /// Omitted, the chart keeps its own.
    pub fn hidden_series(mut self, hidden: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.hidden = Some(hidden.into_iter().map(Into::into).collect());
        self
    }

    /// Reports the hidden datasets after a legend toggle.
    pub fn on_hidden_series_change(
        mut self,
        change: impl Fn(Vec<SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_hidden_change = Some(Rc::new(change));
        self
    }

    /// Reads each sample with the pointer and the keyboard; `true` by default. A selection
    /// callback always enables it.
    pub fn interactive(mut self, enabled: bool) -> Self {
        self.interactive = enabled;
        self
    }

    /// Share the cursor, pinned instant and zoom with sibling timelines.
    /// Use a distinct chart id per source within the group.
    pub fn linked(mut self, store: &Entity<VizSyncStore>) -> Self {
        self.store = Some(store.clone());
        self
    }

    /// Enables timestamp selection by click, tap or keyboard. Receives Unix milliseconds.
    /// Arrow keys, Home and End move the cursor without changing the active query.
    pub fn on_select(mut self, select: impl Fn(i64, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(select));
        self
    }

    /// Drops the axes, the grid and their gutters, as the web's `presentation="minimal"`.
    /// Omitted, `Xs` does without a height of its own, and the other sizes keep them.
    pub fn minimal(mut self, minimal: bool) -> Self {
        self.minimal = Some(minimal);
        self
    }

    /// Where the readings go: a tooltip by default, or a line under the plot.
    pub fn readout(mut self, readout: ChartReadout) -> Self {
        self.readout = readout;
        self
    }

    /// Formats the value axis and the readings. Omitted, at most two decimals.
    pub fn format(mut self, format: impl Fn(f64) -> SharedString + 'static) -> Self {
        self.format = Some(Rc::new(format));
        self
    }

    /// Formats the time axis and the readings' sample. Omitted, the axis prints compact UTC
    /// labels and the readings the exact UTC timestamp. The axis picks the times: round ones.
    pub fn format_time(mut self, format: impl Fn(i64) -> SharedString + 'static) -> Self {
        self.format_time = Some(Rc::new(format));
        self
    }

    fn read(&self) -> FormatValue {
        self.format.clone().unwrap_or_else(|| Rc::new(|value| time_axes::chart_number(value).into()))
    }

    /// The readings' and the explorer's label for a sample.
    fn sample_label(&self, time: i64) -> SharedString {
        self.format_time.as_ref().map_or_else(|| time_axes::time_sample(time), |format| format(time))
    }

    /// A monitor's time labels: the caller's, or the UTC time as the web's `monitorTime`.
    fn monitor_time(&self, time: i64) -> SharedString {
        self.format_time.as_ref().map_or_else(
            || {
                jiff::Timestamp::from_millisecond(time)
                    .map(|stamp| stamp.strftime("%H:%M:%S").to_string())
                    .unwrap_or_else(|_| time.to_string())
                    .into()
            },
            |format| format(time),
        )
    }
}

impl TimeSeries {
    fn cursor_state(&self, window: &mut Window, cx: &mut App) -> Entity<(gpui_kit::FocusHandle, Option<i64>)> {
        window.use_keyed_state((self.id.clone(), "time-cursor"), cx, |_, cx| {
            (cx.focus_handle().tab_index(0).tab_stop(true), None::<i64>)
        })
    }

    fn hover_state(&self, window: &mut Window, cx: &mut App) -> Entity<PlotHover> {
        window.use_keyed_state((self.id.clone(), "time-hover"), cx, |_, _| PlotHover::default())
    }

    /// The layer that inspects the samples. A monitor passes its own cursor, and draws its
    /// own readings and rule.
    fn sample_cursor(
        &self,
        a: &Appearance,
        start: f64,
        end: f64,
        window: &mut Window,
        cx: &mut App,
        cursor_state: Option<Entity<(gpui_kit::FocusHandle, Option<i64>)>>,
    ) -> Option<(AnyElement, SharedString)> {
        let select = self.on_select.clone();
        if !self.interactive && select.is_none() && self.store.is_none() {
            return None;
        }
        let mut times: Vec<_> = self
            .datasets
            .iter()
            .flat_map(|dataset| dataset.points.iter().map(|point| point.timestamp))
            .collect();
        times.sort_unstable();
        times.dedup();
        // No samples, or a zoom between two of them: there is nothing to inspect.
        if times.is_empty() {
            return None;
        }
        let monitored = cursor_state.is_some();
        let hover = (!monitored).then(|| self.hover_state(window, cx));
        let state = cursor_state.unwrap_or_else(|| self.cursor_state(window, cx));
        let read = self.read();
        let (focus, local) = state.read(cx).clone();
        let cursor = shared_cursor(self.store.as_ref(), local, cx);
        let index = cursor_index(&times, cursor);
        let current = times[index];
        let anchor = self
            .store
            .as_ref()
            .and_then(|store| store.read(cx).snapshot().pinned_point.as_ref())
            .filter(|p| p.x >= start && p.x <= end);
        let mut reading = self.sample_label(current).to_string();
        for dataset in &self.datasets {
            let point = time_value_at(&dataset.points, current);
            reading.push_str(&format!(
                ", {}: {}",
                dataset.label,
                point.map_or_else(|| "No sample".into(), |value| read(value))
            ));
            if let Some(detail) = anchor.and_then(|pin| dataset.pin_detail(pin, current)) {
                reading.push_str(", ");
                reading.push_str(&detail);
            }
        }
        let reading: SharedString = reading.into();
        let label = format!("Explore {}", self.label);

        let times = Rc::new(times);
        let last_index = times.len() - 1;
        let follows = self.store.is_none();
        let live = monitored && follows;
        let follow = state.clone();
        let leave = state.clone();
        let hover_times = times.clone();
        let bounds = Rc::new(Cell::new(Bounds::<Pixels>::default()));
        let measure = bounds.clone();
        let hover_bounds = bounds.clone();
        let keys = times.clone();
        // Pointer and keyboard activation must share the same pin and callback.
        let activate: SelectTime = {
            let store = self.store.clone();
            let primary = self
                .datasets
                .first()
                .map(|d| (d.label.clone(), d.points.clone()));
            let format = self.format_time.clone();
            let select = select.clone();
            Rc::new(move |stamp, window, cx| {
                let label = format.as_ref().map_or_else(|| time_axes::time_sample(stamp), |format| format(stamp));
                if let Some(store) = &store
                    && let Some((name, points)) = &primary
                    && let Some(y) = time_value_at(points, stamp)
                {
                    let pin = VizPinnedPoint {
                        x: stamp as f64,
                        y,
                        series_id: Some(name.to_string()),
                        label: label.to_string(),
                    };
                    store.update(cx, |s, cx| {
                        let same = s
                            .snapshot()
                            .pinned_point
                            .as_ref()
                            .is_some_and(|p| p.x == pin.x && p.series_id == pin.series_id);
                        s.dispatch(VizSyncAction::Pin((!same).then_some(pin)), cx);
                    });
                }
                if let Some(select) = &select {
                    select(stamp, window, cx);
                }
            })
        };
        let keyboard = activate.clone();
        let pointer_focus = focus.clone();
        let ring = a.workspace_colors().focus.gpui();
        // The columns' domain ends between two milliseconds.
        let fraction = move |time: i64| if start == end { 0.5 } else { ((time as f64 - start) / (end - start)) as f32 };
        let position = fraction(cursor.unwrap_or(current));
        let crosshair = self.store.is_some() && cursor.is_some_and(|t| (start..=end).contains(&(t as f64)));
        let pinned = anchor.map(|p| p.x.round() as i64);
        let pointer_state = state.clone();
        let source = self.id.clone();
        let link = self.store.clone();
        let key_link = link.clone();
        let key_source = source.clone();
        let pointer_times = times.clone();
        let can_activate = select.is_some() || link.is_some();
        let pointer_focus_down = focus.clone();
        let pointer_bounds = bounds.clone();
        let drag = window.use_keyed_state((self.id.clone(), "time-brush"), cx, |_, _| {
            None::<(Pixels, Pixels)>
        });
        let preview = *drag.read(cx);
        let cancel = drag.clone();
        let drag_escape = drag.clone();
        let (hover_leave, hover_move, hover_key, hover_size) = (hover.clone(), hover.clone(), hover.clone(), hover);
        let key_bounds = bounds.clone();
        // The readings stand beside the pointer, wherever the plot is.
        let point_at = {
            let bounds = bounds.clone();
            move |at: gpui_kit::Point<Pixels>, cx: &mut App| {
                let Some(hover) = &hover_move else { return };
                let plot = bounds.get();
                let at = at - plot.origin;
                let at = Some((at.x.as_f32(), at.y.as_f32()));
                let size = (plot.size.width.as_f32(), plot.size.height.as_f32());
                hover.update(cx, |hover, _| *hover = PlotHover { at, keyboard: false, size });
            }
        };
        let point_linked = point_at.clone();
        let leave_plot = move |cx: &mut App| {
            if let Some(hover) = &hover_leave {
                hover.update(cx, |hover, _| hover.at = None);
            }
        };
        let leave_linked = leave_plot.clone();
        Some((
            div()
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .when(select.is_some() || link.is_some(), |el| el.cursor_pointer())
                .child(
                    canvas(
                        move |rect, _, cx| {
                            measure.set(rect);
                            let size = (rect.size.width.as_f32(), rect.size.height.as_f32());
                            if let Some(hover) = hover_size.filter(|hover| hover.read(cx).size != size) {
                                cx.defer(move |cx| {
                                    hover.update(cx, |hover, cx| {
                                        hover.size = size;
                                        cx.notify();
                                    })
                                });
                            }
                        },
                        |_, (), _, _| {},
                    )
                    .size_full(),
                )
                .when_some(preview, |el, (start, current)| {
                    el.child(
                        div()
                            .absolute()
                            .top_0()
                            .h_full()
                            .left(start.min(current))
                            .w(start.max(current) - start.min(current))
                            .bg(ring.opacity(0.18)),
                    )
                })
                .when_some(pinned, |el, t| {
                    el.child(
                        div()
                            .absolute()
                            .top_0()
                            .left(relative(fraction(t)))
                            .h_full()
                            .w(px(1.))
                            .bg(a.palette().muted.gpui()),
                    )
                })
                .when(
                    monitored && (crosshair || (live && local.is_some()) || (link.is_none() && focus.is_focused(window))),
                    |el| {
                        el.child(
                            div()
                                .absolute()
                                .top_0()
                                .left(relative(position))
                                .h_full()
                                .w(px(2.))
                                .bg(ring),
                        )
                    },
                )
                .id("time-samples")
                .test_support()
                .track_focus(&focus)
                .focus_visible(move |style| style.border_1().border_color(ring))
                .when(follows, |el| el
                    .on_hover(move |over, window, cx| {
                        if !*over {
                            if live {
                                leave.update(cx, |state, _| state.1 = None);
                            }
                            leave_plot(cx);
                            window.refresh();
                        }
                    })
                    .on_mouse_move(move |event, window, cx| {
                        if !live {
                            point_at(event.position, cx);
                            window.refresh();
                        }
                        if let Some(x) = plot_timestamp(hover_bounds.get(), event.position.x, start, end) {
                            let t = hover_times[nearest_timestamp(&hover_times, x.round() as i64)];
                            if follow.read(cx).1 != Some(t) {
                                follow.update(cx, |state, _| state.1 = Some(t));
                                window.refresh();
                            }
                        }
                    }))
                .when_some(link.clone(), |el, store| {
                    let leave_store = store.clone();
                    let leave_source = source.clone();
                    let hover_source = source.clone();
                    let hover_store = store.clone();
                    let hover_times = times.clone();
                    let hover_bounds = bounds.clone();
                    let down = drag.clone();
                    let down_bounds = bounds.clone();
                    let release = drag.clone();
                    el.on_hover(move |over, _, cx| {
                        if !*over {
                            leave_linked(cx);
                            send_hover(&leave_store, &leave_source, None, cx);
                        }
                    })
                    .on_mouse_move(move |event, window, cx| {
                        if let Some((from, _)) = *drag.read(cx) {
                            let current = event.position.x - hover_bounds.get().left();
                            drag.update(cx, |pos, _| *pos = Some((from, current)));
                            window.refresh();
                            return;
                        }
                        point_linked(event.position, cx);
                        if let Some(x) =
                            plot_timestamp(hover_bounds.get(), event.position.x, start, end)
                        {
                            let sample =
                                hover_times[nearest_timestamp(&hover_times, x.round() as i64)];
                            send_hover(&hover_store, &hover_source, Some(sample), cx);
                        }
                    })
                    .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                        pointer_focus_down.focus(window, cx);
                        let from = event.position.x - down_bounds.get().left();
                        down.update(cx, |pos, _| *pos = Some((from, from)));
                    })
                    .on_mouse_up_out(MouseButton::Left, move |_, window, cx| {
                        if cancel.read(cx).is_some() {
                            cancel.update(cx, |pos, _| *pos = None);
                            window.refresh();
                        }
                    })
                    .on_mouse_up(
                        MouseButton::Left,
                        move |event, window, cx| {
                            let Some((offset, _)) = release.update(cx, |pos, _| pos.take()) else {
                                return;
                            };
                            window.refresh();
                            let rect = pointer_bounds.get();
                            let from = rect.left() + offset;
                            let Some(x) = plot_timestamp(rect, from, start, end) else {
                                return;
                            };
                            if (event.position.x - from).as_f32().abs() >= 14. {
                                if let Some(to) = plot_timestamp(rect, event.position.x, start, end)
                                {
                                    store.update(cx, |s, cx| {
                                        s.dispatch(VizSyncAction::Brush(Some((x, to))), cx)
                                    });
                                }
                                return;
                            }
                            let stamp =
                                pointer_times[nearest_timestamp(&pointer_times, x.round() as i64)];
                            send_hover(&store, &source, Some(stamp), cx);
                            activate(stamp, window, cx);
                        },
                    )
                })
                .on_click(move |event, window, cx| {
                    if link.is_some() || matches!(event, ClickEvent::Keyboard(_)) {
                        return;
                    }
                    let Some(x) = plot_timestamp(bounds.get(), event.position().x, start, end)
                    else {
                        return;
                    };
                    pointer_focus.focus(window, cx);
                    let timestamp = times[nearest_timestamp(&times, x.round() as i64)];
                    pointer_state.update(cx, |state, _| state.1 = Some(timestamp));
                    window.refresh();
                    if let Some(select) = &select {
                        select(timestamp, window, cx);
                    }
                })
                .on_key_down(move |event, window, cx| {
                    if event.keystroke.modifiers.modified() {
                        return;
                    }
                    // Multiple key events can arrive before the next frame.
                    let cursor = shared_cursor(key_link.as_ref(), state.read(cx).1, cx);
                    let index = cursor_index(&keys, cursor);
                    let last = keys.len() - 1;
                    let next = match event.keystroke.key.as_str() {
                        "escape" if live || follows && state.read(cx).1.is_some() => {
                            state.update(cx, |state, _| state.1 = None);
                            if let Some(hover) = &hover_key {
                                hover.update(cx, |hover, _| hover.at = None);
                            }
                            window.refresh();
                            cx.stop_propagation();
                            return;
                        }
                        "escape" if key_link.is_some() => {
                            drag_escape.update(cx, |pos, _| *pos = None);
                            window.refresh();
                            if let Some(store) = &key_link {
                                send_hover(store, &key_source, None, cx);
                            }
                            cx.stop_propagation();
                            return;
                        }
                        "home" => 0,
                        "end" => last,
                        "left" | "down" => index.saturating_sub(1),
                        "right" | "up" => (index + 1).min(last),
                        "enter" | "space" if can_activate => {
                            if !event.is_held && drag_escape.read(cx).is_none() {
                                keyboard(keys[index], window, cx);
                            }
                            cx.stop_propagation();
                            return;
                        }
                        _ => return,
                    };
                    if let Some(hover) = &hover_key {
                        let plot = key_bounds.get().size;
                        let size = (plot.width.as_f32(), plot.height.as_f32());
                        let at = Some((fraction(keys[next]) * size.0, 0.));
                        hover.update(cx, |hover, _| *hover = PlotHover { at, keyboard: true, size });
                    }
                    if let Some(store) = &key_link {
                        send_hover(store, &key_source, Some(keys[next]), cx);
                    } else {
                        state.update(cx, |value, _| value.1 = Some(keys[next]));
                    }
                    window.refresh();
                    cx.stop_propagation();
                })
                .role(Role::Slider)
                .aria_label(label)
                .aria_value(reading.clone())
                .aria_numeric_value(index as f64)
                .aria_min_numeric_value(0.)
                .aria_max_numeric_value(last_index as f64)
                .aria_numeric_value_step(1.)
                .into_any_element(),
            reading,
        ))
    }
}

impl RenderOnce for TimeSeries {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        if let Some(options) = self.monitor.take() {
            return self.render_monitor(options, window, cx);
        }
        let sync = self.store.as_ref().map(|store| store.read(cx).snapshot());
        let viewport = sync.and_then(|state| state.brush_range);
        if let Some(state) = sync.filter(|state| state.brush_range.is_some()) {
            for data in &mut self.datasets {
                Rc::make_mut(&mut data.points).retain(|p| state.includes_time(p.timestamp as f64));
            }
        }
        let a = &self.appearance;
        let size = self.size.unwrap_or(TimeSeriesSize::Md);
        let slots = crate::specs::time_series::resolve(crate::specs::time_series::Props { size });
        // An unsized chart keeps six rows.
        let height = self.height.unwrap_or_else(|| a.spatial().control_height_md() * plot_rows(size));
        let local = window.use_keyed_state((self.id.clone(), "time-series-hidden"), cx, |_, _| {
            Vec::<SharedString>::new()
        });
        let hidden = self.hidden.clone().unwrap_or_else(|| local.read(cx).clone());
        let paints = dataset_paints(a, &self.datasets);
        let colors: Vec<_> = paints.iter().map(|paint| paint.gpui()).collect();
        let visible: Vec<usize> = (0..self.datasets.len())
            .filter(|&index| !hidden.contains(&self.datasets[index].label))
            .collect();
        // Every dataset's samples set the time axis and the value domain, hidden or not.
        let mut samples: Vec<i64> = self
            .datasets
            .iter()
            .flat_map(|dataset| dataset.points.iter().map(|point| point.timestamp))
            .collect();
        samples.sort_unstable();
        samples.dedup();
        let readings = Range::from_values(
            self.datasets
                .iter()
                .flat_map(|dataset| dataset.points.iter().filter_map(|point| point.value)),
        );
        let columns = self.variant == TimeSeriesVariant::Bar;
        let domain = viewport
            .map(|(from, to)| (from.floor(), to.ceil()))
            .or_else(|| time_axes::column_domain(&samples).filter(|_| columns))
            .unwrap_or_else(|| time_axes::time_domain(&samples));
        let stacked = columns || self.variant == TimeSeriesVariant::StackedArea;
        // `barDomain` for columns and stacked areas: each sample's positive and negative sums, from zero.
        let extremes = if stacked {
            let (low, high) = samples.iter().fold((0f64, 0f64), |(low, high), &time| {
                let (mut below, mut above) = (0., 0.);
                for value in self.datasets.iter().filter_map(|dataset| time_value_at(&dataset.points, time)) {
                    if value < 0. { below += value } else { above += value }
                }
                (low.min(below), high.max(above))
            });
            Some((low, if high == low { low + 1. } else { high }))
        } else {
            readings.map(|range| {
                if self.variant == TimeSeriesVariant::Area { range.include_zero() } else { range }
            })
            .map(|range| (range.min, range.max))
        };
        let read = self.read();
        let values = value_scale(extremes, Some(&*read));
        let minimal = self.minimal.unwrap_or(size == TimeSeriesSize::Xs && self.height.is_none() && !self.fill_height);
        let room = super::room::offered();
        // The value labels widen the start gutter only, so the plot's height is known before them.
        let upright = time_axes::gutters(&samples, domain, &[], self.format_time.as_deref(), a.spatial().inset_sm().as_f32());
        let value_labels: Vec<SharedString> =
            time_axes::value_ticks(values, height.as_f32() - upright.top - upright.bottom, &*read).into_iter().map(|tick| read(tick)).collect();
        let gutters = time_axes::gutters(
            &samples,
            domain,
            &value_labels,
            self.format_time.as_deref(),
            a.spatial().inset_sm().as_f32(),
        );
        let gutters = if minimal {
            let inset = a.spatial().inset_sm().as_f32();
            time_axes::Gutters { top: inset, right: inset, bottom: 0., left: 0. }
        } else {
            gutters
        };
        // Stacked bands keep only the samples every shown series has (`timeSeriesAreas`).
        let complete: Vec<i64> = samples
            .iter()
            .copied()
            .filter(|&time| visible.iter().all(|&index| time_value_at(&self.datasets[index].points, time).is_some()))
            .collect();
        let mut positive = std::collections::HashMap::<i64, f64>::new();
        let mut negative = std::collections::HashMap::<i64, f64>::new();
        // A hidden series keeps its place in a stack of columns (`timeSeriesBars`), and a
        // missing sample leaves the others where they are.
        let drawn: Vec<usize> = if columns { (0..self.datasets.len()).collect() } else { visible.clone() };
        let bands = drawn
            .iter()
            .map(|&index| {
                let dataset = &self.datasets[index];
                let points = if stacked {
                    samples
                        .iter()
                        .map(|&time| {
                            let value = time_value_at(&dataset.points, time).filter(|_| columns || complete.contains(&time))?;
                            let sums = if value < 0. { &mut negative } else { &mut positive };
                            let low = *sums.get(&time).unwrap_or(&0.);
                            sums.insert(time, low + value);
                            Some((time, low, low + value))
                        })
                        .collect()
                } else {
                    dataset
                        .points
                        .iter()
                        .map(|point| point.value.map(|value| (point.timestamp, 0., value)))
                        .collect()
                };
                time_axes::Band { color: colors[index], points, dashed: dataset.dashed, shape: dataset.shape }
            })
            .collect::<Vec<_>>();
        let bands = bands.into_iter().zip(&drawn).filter(|(_, index)| visible.contains(index)).map(|(band, _)| band).collect();
        let fill = match self.variant {
            TimeSeriesVariant::Line | TimeSeriesVariant::Bar => None,
            TimeSeriesVariant::Area => Some(0.3),
            TimeSeriesVariant::StackedArea => Some(0.7),
        };
        let interaction = self.sample_cursor(a, domain.0, domain.1, window, cx, None).map(|(overlay, _)| overlay);
        let explores = interaction.is_some();
        let cursor = if explores {
            let local = self.cursor_state(window, cx).read(cx).1;
            shared_cursor(self.store.as_ref(), local, cx)
        } else {
            None
        };
        let sample = (!samples.is_empty()).then(|| samples[cursor_index(&samples, cursor)]);
        let pin = self
            .store
            .as_ref()
            .and_then(|store| store.read(cx).snapshot().pinned_point.clone())
            .filter(|pin| (domain.0..=domain.1).contains(&pin.x));
        // The tooltip follows the pointer. Without one it stands at the sample the keyboard
        // chose, or at the one another chart of the group is showing.
        let tooltip = explores.then(|| {
            let focused = self.cursor_state(window, cx).read(cx).0.is_focused(window);
            let hover = *self.hover_state(window, cx).read(cx);
            let shared = self.store.is_some() && hover.size.0 > 0.;
            let at = hover.at.filter(|_| !hover.keyboard || focused).or_else(|| {
                let time = cursor.filter(|time| shared && (domain.0..=domain.1).contains(&(*time as f64)))?;
                Some((((time as f64 - domain.0) / (domain.1 - domain.0)) as f32 * hover.size.0, 0.))
            })?;
            let sample = sample.filter(|_| !visible.is_empty())?;
            let rows = visible.iter().map(|&index| {
                let dataset = &self.datasets[index];
                let value = time_value_at(&dataset.points, sample).map_or_else(|| "No sample".into(), |value| read(value));
                let row = VizTooltipRow::new(dataset.label.clone(), value).swatch(paints[index]);
                match pin.as_ref().and_then(|pin| dataset.pin_detail(pin, sample)) {
                    Some(detail) => row.detail(detail),
                    None => row,
                }
            });
            let alone = self.datasets.len() == 1 && pin.is_none();
            let tooltip = VizTooltip::new(a, (self.id.clone(), "tooltip"))
                .sample(self.sample_label(sample), rows.collect(), alone)
                .anchor(
                    f64::from(at.0 + gutters.left),
                    f64::from(at.1 + gutters.top),
                    f64::from(hover.size.0 + gutters.left + gutters.right),
                    f64::from(hover.size.1 + gutters.top + gutters.bottom),
                );
            Some(match &pin {
                Some(pin) => tooltip.subtitle(format!("Compare vs {}", pin.label)),
                None => tooltip,
            })
        });
        let tooltip = tooltip.flatten();
        let inspecting = tooltip.is_some();
        // An overlay readout holds the same values in the plot's corner.
        let tooltip = tooltip.filter(|_| self.readout != ChartReadout::Overlay);

        let explorer = div()
            .relative()
            .w_full()
            .flex_none()
            .map(|explorer| if self.fill_height || room.is_some() { explorer.flex_1().min_h(height) } else { explorer.h(height) })
            .child(
                time_axes::explorer(
                    a,
                    time_axes::Drawing {
                        bands,
                        samples: samples.clone(),
                        domain,
                        values,
                        gutters,
                        axes: !minimal,
                        fill,
                        columns,
                        curve: self.curve,
                        format_time: self.format_time.clone(),
                        read: read.clone(),
                        cursor,
                    },
                )
                .size_full(),
            )
            .children(interaction.map(|overlay| {
                div()
                    .absolute()
                    .top(px(gutters.top))
                    .left(px(gutters.left))
                    .right(px(gutters.right))
                    .bottom(px(gutters.bottom))
                    .child(overlay)
            }))
            .when(visible.is_empty() && !self.datasets.is_empty(), |explorer| {
                explorer.child(
                    a.text(TextRole::Caption)
                        .absolute()
                        .inset_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .p(a.spatial().inset_sm())
                        .text_color(a.palette().muted.gpui())
                        .child("All series hidden. Use the legend to restore them."),
                )
            })
            .children(tooltip);

        let toggle: Rc<dyn Fn(&SharedString, &mut Window, &mut App)> = {
            let controlled = self.hidden.is_some();
            let change = self.on_hidden_change.clone();
            let hidden = hidden.clone();
            Rc::new(move |label, window, cx| {
                let mut next = hidden.clone();
                if let Some(at) = next.iter().position(|name| name == label) {
                    next.remove(at);
                } else {
                    next.push(label.clone());
                }
                if !controlled {
                    let stored = next.clone();
                    local.update(cx, |state, cx| {
                        *state = stored;
                        cx.notify();
                    });
                }
                if let Some(change) = &change {
                    change(next, window, cx);
                }
            })
        };
        let hover = a.palette().hover.gpui();
        let ink = a.palette().ink.gpui();
        let muted = a.palette().muted.gpui();
        let legend = slots
            .legend
            .apply(div(), a)
            .children(self.datasets.iter().enumerate().map(|(index, dataset)| {
                let off = hidden.contains(&dataset.label);
                let toggle = toggle.clone();
                let label = dataset.label.clone();
                let color = colors[index];
                slots
                    .legend_item
                    .apply(div(), a)
                    .max_w_full()
                    .id((self.id.clone(), SharedString::from(format!("series-{index}"))))
                    .test_support()
                    .role(Role::Button)
                    .aria_label(dataset.label.clone())
                    .aria_toggled(if off { gpui_kit::accesskit::Toggled::False } else { gpui_kit::accesskit::Toggled::True })
                    .cursor_pointer()
                    .text_color(if off { muted } else { ink })
                    .hover(move |style| style.bg(hover))
                    .on_click(move |_, window, cx| toggle(&label, window, cx))
                    .child(
                        div()
                            .size(a.spatial().gap_md())
                            .flex_none()
                            .rounded_full()
                            .border_1()
                            .border_color(color)
                            .when(!off, |swatch| swatch.bg(color)),
                    )
                    .child(slots.legend_label.apply_text(div(), a).child(dataset.label.clone()))
            }));

        let reading_value = |text: SharedString| slots.reading_value.apply_text(div(), a).child(text);
        let overlay = self.readout == ChartReadout::Overlay;
        let readout = (self.readout == ChartReadout::Inline || overlay && inspecting).then(|| slots
            .readout
            .apply(div(), a)
            // The web's tighter row gap when the readings wrap.
            .gap_y(a.spatial().gap_sm())
            .child(div().child(sample.map_or_else(|| "No samples".into(), |time| self.sample_label(time))))
            .children(visible.iter().map(|&index| {
                let dataset = &self.datasets[index];
                let value = sample
                    .and_then(|time| time_value_at(&dataset.points, time))
                    .map_or_else(|| "No sample".into(), |value| read(value));
                // `{label} <strong>{value}</strong>`: a space's width apart.
                div()
                    .flex()
                    .child(SharedString::from(format!("{}\u{a0}", dataset.label)))
                    .child(reading_value(value))
            }))
            .when(overlay, |readout| super::chart_actions::over_plot(a, readout)));

        slots
            .root
            .apply(div(), a)
            .id(self.id.clone())
            .test_support()
            .role(Role::Group)
            .aria_label(self.label.clone())
            .aria_description(readings.map_or_else(|| "No samples".to_owned(), Range::summary))
            .p(super::room::inset(a))
            .when(self.fill_height, |chart| chart.h_full().flex_1())
            .when_some(room, |chart, room| chart.flex_1().min_h(room))
            .map(|chart| if overlay {
                chart.child(explorer.children(readout)).child(legend)
            } else {
                chart.child(explorer).child(legend).children(readout)
            })
    }
}

fn shared_cursor(
    store: Option<&Entity<VizSyncStore>>,
    local: Option<i64>,
    cx: &App,
) -> Option<i64> {
    match store {
        Some(store) => store.read(cx).snapshot().hover_x.map(|x| x.round() as i64),
        None => local,
    }
}

fn send_hover(store: &Entity<VizSyncStore>, id: &ElementId, stamp: Option<i64>, cx: &mut App) {
    store.update(cx, |s, cx| {
        s.dispatch(
            VizSyncAction::Hover(id.clone(), stamp.map(|t| t as f64)),
            cx,
        )
    });
}

fn plot_timestamp(rect: Bounds<Pixels>, x: Pixels, start: f64, end: f64) -> Option<f64> {
    if rect.size.width <= px(0.) {
        return None;
    }
    let padding = px(2.).min(rect.size.width / 2.).min(rect.size.height / 2.);
    let plot = rect.inset(padding);
    let fraction = ((x - plot.left()) / plot.size.width.max(px(1.))).clamp(0., 1.);
    Some(start + f64::from(fraction) * (end - start))
}

fn cursor_index(times: &[i64], cursor: Option<i64>) -> usize {
    cursor.map_or(times.len().saturating_sub(1), |stamp| nearest_timestamp(times, stamp))
}

// Search the actual sampled timestamps rather than evenly spaced slots.
fn nearest_timestamp(times: &[i64], stamp: i64) -> usize {
    let upper = times.partition_point(|&time| time < stamp);
    if upper == 0 {
        0
    } else if upper == times.len()
        || times[upper - 1].abs_diff(stamp) <= times[upper].abs_diff(stamp)
    {
        upper - 1
    } else {
        upper
    }
}

fn time_fraction(timestamp: i64, start: i64, end: i64) -> f32 {
    if start == end {
        return 0.5;
    }
    let offset = i128::from(timestamp) - i128::from(start);
    let span = i128::from(end) - i128::from(start);
    (offset as f64 / span as f64) as f32
}

fn figure(
    a: &Appearance,
    id: ElementId,
    label: SharedString,
    range: Option<Range>,
    fill: bool,
) -> ObservedElement<Stateful<Div>> {
    div()
        .id(id)
        .test_support()
        .role(Role::Group)
        .aria_label(label)
        .aria_description(range.map_or_else(|| "No samples".to_owned(), Range::summary))
        .w_full()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(a.small_gap())
        .when(fill, |chart| chart.h_full().flex_1())
}

fn finite(value: Option<f64>) -> Option<f64> {
    value.filter(|value| value.is_finite())
}

fn positive_height(height: Pixels) -> Option<Pixels> {
    (height.as_f32().is_finite() && height.as_f32() > 0.).then_some(height)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn comparisons_use_exact_local_samples_and_skip_percentages_from_zero() {
        let errors = TimeSeriesDataset::new(
            "Errors",
            [
                TimeSeriesPoint::new(0, 0.),
                TimeSeriesPoint::new(100, 2.),
                TimeSeriesPoint::new(200, None),
            ],
        );
        let mut pin = VizPinnedPoint {
            x: 0.,
            y: 40.,
            label: "Start".into(),
            series_id: Some("Requests".into()),
        };
        assert_eq!(errors.pin_detail(&pin, 100).as_deref(), Some("vs A: +2"));
        assert_eq!(errors.pin_detail(&pin, 200), None);
        pin.x = 0.5;
        assert_eq!(errors.pin_detail(&pin, 100), None);
        pin.x = 100.;
        assert_eq!(
            errors.pin_detail(&pin, 0).as_deref(),
            Some("vs A: -2 (-100.0%)")
        );
    }

    #[test]
    fn cursor_uses_elapsed_time_and_the_earlier_sample_on_ties() {
        let times = [10, 20, 100];
        for (stamp, expected) in [(2, 0), (15, 0), (16, 1), (60, 1), (61, 2), (120, 2)] {
            assert_eq!(nearest_timestamp(&times, stamp), expected);
        }
        assert_eq!(nearest_timestamp(&[i64::MIN, i64::MAX], 0), 1);
    }

    #[test]
    fn timestamps_keep_order_and_missing_samples() {
        let data = TimeSeriesDataset::new(
            "Requests",
            [
                TimeSeriesPoint::new(i64::MAX, 3.),
                TimeSeriesPoint::new(i64::MAX - 1, f64::NAN),
                TimeSeriesPoint::new(i64::MAX - 2, 1.),
            ],
        );
        assert!(data.points[1].value.is_none());
        assert_eq!(
            time_fraction(
                data.points[1].timestamp,
                data.points[0].timestamp,
                data.points[2].timestamp
            ),
            0.5
        );
        assert_eq!(time_fraction(0, i64::MIN, i64::MAX), 0.5);
    }
}

#[cfg(test)]
mod sparkline_tests {
    use super::*;
    use crate::Scheme;
    use gpui_kit::test::{TestQueryExt as _, TestWindowExt as _};
    use gpui_kit::{AppContext as _, Context, HeadlessAppContext, Render, WindowOptions, open_window, platform};
    use std::sync::Arc;

    struct Trends(Appearance);

    impl Render for Trends {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let a = &self.0;
            div()
                .w(px(240.))
                .child(Sparkline::new(a, "figure", "Figure", [1., 3., 2.]))
                .child(Sparkline::new(a, "bare", "Bare", [1., 3., 2.]).bare())
                .child(Sparkline::new(a, "cell", "Cell", [1., 3., 2.]).bare().size(SparklineSize::Xs))
        }
    }

    /// The web's figure: one and a half control rows of drawing inside `inset_sm`,
    /// which a host that already pads its content drops with `bare`. The Spec's `xs`
    /// draws one row.
    #[test]
    fn a_sparkline_is_inset_like_the_webs_figure_unless_bare() {
        let mut app = HeadlessAppContext::with_asset_source(
            platform::current_platform(true).text_system(),
            Arc::new(crate::Assets),
        );
        let (handle, a) = app.update(|cx| {
            let a = Appearance::initialize(cx, Scheme::Dark);
            let window = open_window(
                WindowOptions { show: false, focus: false, ..Default::default() },
                cx,
                |_, cx| cx.new(|_| Trends(a.clone())),
            )
            .unwrap();
            (window.0, a)
        });
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            let rows = (a.spatial().control_height_md() * 1.5).round();
            let inset = a.spatial().inset_sm();
            let figure = window.find_by_label("Figure").bounds();
            assert_eq!(figure.size.height, rows + inset * 2.);
            assert_eq!(window.find_by_label("Bare").bounds().size.height, rows);
            assert_eq!(window.find_by_label("Cell").bounds().size.height, a.spatial().control_height_md().round());
        })
        .unwrap();
    }

    /// The web's `automaticChartPalette`: datasets without a Series Role take
    /// `--reddb-color-chart-<n>` by sorted name (numbers by value), and an explicit role wins.
    #[test]
    fn datasets_without_a_role_take_the_webs_chart_palette_by_sorted_name() {
        let names = ["Edge", "region 10", "Cloud", "Region 2", "Edge"];
        assert_eq!(automatic_chart_positions(&names), (vec![1, 3, 0, 2, 1], 4));
        let mut app = HeadlessAppContext::with_asset_source(
            platform::current_platform(true).text_system(),
            Arc::new(crate::Assets),
        );
        app.update(|cx| {
            let a = Appearance::initialize(cx, Scheme::Light);
            let dataset = |name: &'static str| TimeSeriesDataset::new(name, [TimeSeriesPoint::new(0, 1.)]);
            let colors = dataset_colors(&a, &[dataset("Edge"), dataset("Cloud"), dataset("Origin").series(SeriesRole::Two)]);
            // Light chart-1 is the Theme's #3d6feb, the web's first automatic dataset.
            assert_eq!(colors[1], crate::tokens::Color::from_hex("#3d6feb").unwrap().gpui());
            assert_eq!(colors[0], a.chart_color(1, 3).gpui());
            assert_eq!(colors[2], a.series_color(SeriesRole::Two).gpui());
        });
    }
}
