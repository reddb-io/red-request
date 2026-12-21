#[path = "monitor.rs"]
mod monitor;
#[path = "time_axes.rs"]
pub(super) mod time_axes;
pub use monitor::{CountPlacement, LegendOverflow, MonitorOptions, MonitorView};
pub use super::plot::ChartCurve;
use super::plot::{Marks, Range, Trace, axis, drawing, empty};
use super::{VizPinnedPoint, VizSyncAction, VizSyncStore};
use crate::{Appearance, SeriesRole, TextRole};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, Bounds, ClickEvent, Div, ElementId, Entity, FontWeight,
    InteractiveElement as _, IntoElement, MouseButton, ParentElement as _, Pixels, RenderOnce,
    Role, SharedString, Stateful, StatefulInteractiveElement as _, Styled, TestSupportExt as _,
    Window, base::ObservedElement, canvas, div, px, relative,
};
use std::{cell::Cell, rc::Rc};

/// Plot height expressed in rows of the current Density.
#[derive(Clone, Copy, Default)]
pub enum ChartSize {
    /// Three control rows.
    Small,
    /// Six control rows.
    #[default]
    Medium,
    /// Ten control rows.
    Large,
}

impl ChartSize {
    fn height(self, appearance: &Appearance) -> Pixels {
        appearance.spatial().control_height_md()
            * match self {
                Self::Small => 3.,
                Self::Medium => 6.,
                Self::Large => 10.,
            }
    }
}

/// The trend marks used by a Sparkline.
#[derive(Clone, Copy, Default)]
pub enum SparklineVariant {
    #[default]
    Line,
    Area,
    Bar,
}

/// A fluid, axis-free trend for a card, table cell, or compact metric.
#[derive(IntoElement)]
pub struct Sparkline {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    values: Vec<Option<f64>>,
    height: Option<Pixels>,
    series: SeriesRole,
    variant: SparklineVariant,
    curve: ChartCurve,
    inset: bool,
}

impl Sparkline {
    /// Creates a line trend. `None` or a non-finite reading leaves a gap.
    pub fn new<V: Into<Option<f64>>>(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        values: impl IntoIterator<Item = V>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            values: values
                .into_iter()
                .map(|value| finite(value.into()))
                .collect(),
            height: None,
            series: SeriesRole::One,
            variant: SparklineVariant::Line,
            curve: ChartCurve::default(),
            inset: true,
        }
    }

    /// Drops the figure's own inset, for a host that already pads its content, such as a
    /// KpiCard, a VizFrame or a dense DashboardGrid. The web's `--reddb-composition-inset: 0px`.
    pub fn bare(mut self) -> Self {
        self.inset = false;
        self
    }

    /// Overrides the default height, one and a half control rows at the current Density.
    pub fn height(mut self, height: Pixels) -> Self {
        self.height = positive_height(height);
        self
    }

    /// Applies a categorical series role.
    pub fn series(mut self, series: SeriesRole) -> Self {
        self.series = series;
        self
    }

    /// Chooses line, area, or bar marks.
    pub fn variant(mut self, variant: SparklineVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Selects smooth or straight interpolation for lines and areas. Bars are unchanged.
    pub fn curve(mut self, curve: ChartCurve) -> Self {
        self.curve = curve;
        self
    }
}

impl RenderOnce for Sparkline {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        // The web's `ROWS`: one and a half of the Density's control height, rounded.
        let height = self
            .height
            .unwrap_or_else(|| (a.spatial().control_height_md() * 1.5).round());
        let readings = Range::from_values(self.values.iter().copied().flatten());
        let trend = div()
            .id(self.id)
            .test_support()
            .role(Role::Image)
            .aria_label(self.label)
            .aria_description(readings.map_or_else(|| "No samples".to_owned(), Range::summary))
            .w_full()
            .min_w_0()
            .when(self.inset, |trend| trend.p(a.spatial().inset_sm()));
        let Some(readings) = readings else {
            return trend.child(empty(a).h(height));
        };
        let color = a.series_color(self.series).gpui();
        let range = match self.variant {
            SparklineVariant::Line => readings,
            SparklineVariant::Area | SparklineVariant::Bar => readings.include_zero(),
        };
        let marks = match self.variant {
            // The web's columns: 0.72 of a slot, inset 2px like the line.
            SparklineVariant::Bar => Marks::Bars {
                width: 0.72,
                inset: true,
                values: self
                    .values
                    .into_iter()
                    .map(|value| value.map(|value| range.fraction(value)))
                    .collect(),
                baseline: range.fraction(0.),
                color,
            },
            SparklineVariant::Line | SparklineVariant::Area => {
                let last = self.values.len().saturating_sub(1);
                let points = self
                    .values
                    .into_iter()
                    .enumerate()
                    .map(|(index, value)| {
                        let x = if last == 0 {
                            0.5
                        } else {
                            index as f32 / last as f32
                        };
                        value.map(|value| (x, range.fraction(value)))
                    })
                    .collect();
                Marks::Traces {
                    traces: vec![Trace { color, points, shape: None, dashed: false }],
                    curve: self.curve,
                    area_baseline: matches!(self.variant, SparklineVariant::Area)
                        .then(|| range.fraction(0.)),
                    area_opacity: 0.25,
                }
            }
        };
        trend.child(drawing(a, false, marks).h(height))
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
    let names: Vec<&str> = datasets.iter().map(|dataset| dataset.label.as_ref()).collect();
    let (positions, count) = automatic_chart_positions(&names);
    datasets
        .iter()
        .zip(positions)
        .map(|(dataset, position)| {
            dataset
                .series
                .map_or_else(|| a.chart_color(position, count), |role| a.series_color(role))
                .gpui()
        })
        .collect()
}

type SelectTime = Rc<dyn Fn(i64, &mut Window, &mut App)>;
type HiddenChange = Rc<dyn Fn(Vec<SharedString>, &mut Window, &mut App)>;

/// A TimeSeries' four sizes, each relative to Density (`time-series.spec.json`): `Xs` a
/// compact tile with a three-row plot and a tighter legend and readout, `Sm` three rows,
/// `Md` six and `Lg` ten.
pub type TimeSeriesSize = crate::specs::time_series::Size;

impl From<ChartSize> for TimeSeriesSize {
    fn from(size: ChartSize) -> Self {
        match size {
            ChartSize::Small => Self::Sm,
            ChartSize::Medium => Self::Md,
            ChartSize::Large => Self::Lg,
        }
    }
}

/// The web TimeSeries' marks. Columns stay the web's own for now.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TimeSeriesVariant {
    /// Each series' own range, drawn as a line.
    #[default]
    Line,
    /// Each series filled to zero at 0.3 under its line.
    Area,
    /// Contributions stacked around zero, each band filled at 0.7 under its top edge.
    StackedArea,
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
    height: Option<Pixels>,
    fill_height: bool,
    variant: TimeSeriesVariant,
    curve: ChartCurve,
    format_time: Option<Rc<dyn Fn(i64) -> SharedString>>,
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
            height: None,
            fill_height: false,
            variant: TimeSeriesVariant::Line,
            curve: ChartCurve::default(),
            interactive: false,
            on_select: None,
            store: None,
            format_time: None,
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

    /// The datasets (by label) the plot and readout leave out. The legend restores them.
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

    /// Keeps samples explorable even without a selection callback. Static by default.
    /// A selection callback always enables exploration.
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

    /// Formats the time axis and the readout's sample. Omitted, the axis prints compact UTC
    /// labels that follow the span (the web's `formatTimeTick`) and the readout the exact
    /// UTC timestamp.
    pub fn format_time(mut self, format: impl Fn(i64) -> SharedString + 'static) -> Self {
        self.format_time = Some(Rc::new(format));
        self
    }

    /// The readout's and the explorer's label for a sample.
    fn sample_label(&self, time: i64) -> SharedString {
        self.format_time.as_ref().map_or_else(|| time_axes::time_sample(time), |format| format(time))
    }

    /// A monitor's time labels: the caller's, or UTC month, day and time.
    fn monitor_time(&self, time: i64) -> SharedString {
        self.format_time.as_ref().map_or_else(
            || {
                jiff::Timestamp::from_millisecond(time)
                    .map(|stamp| stamp.strftime("%m-%d %H:%M").to_string())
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

    fn sample_cursor(
        &self,
        a: &Appearance,
        start: i64,
        end: i64,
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
        let state = cursor_state.unwrap_or_else(|| self.cursor_state(window, cx));
        let (focus, local) = state.read(cx).clone();
        let cursor = shared_cursor(self.store.as_ref(), local, cx);
        let index = cursor_index(&times, cursor);
        let current = times[index];
        let anchor = self
            .store
            .as_ref()
            .and_then(|store| store.read(cx).snapshot().pinned_point.as_ref())
            .filter(|p| p.x >= start as f64 && p.x <= end as f64);
        let mut reading = self.sample_label(current).to_string();
        for dataset in &self.datasets {
            let point = time_value_at(&dataset.points, current);
            reading.push_str(&format!(
                ", {}: {}",
                dataset.label,
                point.map_or_else(|| "No sample".to_owned(), super::plot::number)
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
        let live = self.monitor.is_some() && self.store.is_none();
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
        let position = time_fraction(cursor.unwrap_or(current), start, end);
        let crosshair = self.store.is_some() && cursor.is_some_and(|t| t >= start && t <= end);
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
        Some((
            div()
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .when(select.is_some() || link.is_some(), |el| el.cursor_pointer())
                .child(canvas(move |rect, _, _| measure.set(rect), |_, (), _, _| {}).size_full())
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
                            .left(relative(time_fraction(t, start, end)))
                            .h_full()
                            .w(px(1.))
                            .bg(a.palette().muted.gpui()),
                    )
                })
                .when(
                    crosshair || (live && local.is_some()) || (link.is_none() && focus.is_focused(window)),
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
                .when(live, |el| el
                    .on_hover(move |over, window, cx| {
                        if !*over {
                            leave.update(cx, |state, _| state.1 = None);
                            window.refresh();
                        }
                    })
                    .on_mouse_move(move |event, window, cx| {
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
                        "escape" if live => {
                            state.update(cx, |state, _| state.1 = None);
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
        // The web's `CHART_ROWS`; `xs` keeps `sm`'s three, and an unsized chart six.
        let rows = match size {
            TimeSeriesSize::Xs | TimeSeriesSize::Sm => 3.,
            TimeSeriesSize::Md => 6.,
            TimeSeriesSize::Lg => 10.,
        };
        let height = self.height.unwrap_or_else(|| a.spatial().control_height_md() * rows);
        let local = window.use_keyed_state((self.id.clone(), "time-series-hidden"), cx, |_, _| {
            Vec::<SharedString>::new()
        });
        let hidden = self.hidden.clone().unwrap_or_else(|| local.read(cx).clone());
        let colors = dataset_colors(a, &self.datasets);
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
        let domain = viewport
            .map(|(from, to)| (from.floor() as i64, to.ceil() as i64))
            .unwrap_or_else(|| time_axes::time_domain(&samples));
        let stacked = self.variant == TimeSeriesVariant::StackedArea;
        // `barDomain` for stacked areas: each sample's positive and negative sums, from zero.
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
        let value_labels: Vec<SharedString> = extremes
            .map(|(low, high)| vec![time_axes::chart_number(low).into(), time_axes::chart_number(high).into()])
            .unwrap_or_default();
        let values = extremes.map_or((0., 1.), |(low, high)| time_axes::nice(low, high));
        let gutters = time_axes::gutters(
            &samples,
            domain,
            &value_labels,
            self.format_time.as_deref(),
            a.spatial().inset_sm().as_f32(),
        );
        // Stacked bands keep only the samples every shown series has (`timeSeriesAreas`).
        let complete: Vec<i64> = samples
            .iter()
            .copied()
            .filter(|&time| visible.iter().all(|&index| time_value_at(&self.datasets[index].points, time).is_some()))
            .collect();
        let mut positive = std::collections::HashMap::<i64, f64>::new();
        let mut negative = std::collections::HashMap::<i64, f64>::new();
        let bands = visible
            .iter()
            .map(|&index| {
                let dataset = &self.datasets[index];
                let points = if stacked {
                    samples
                        .iter()
                        .map(|&time| {
                            let value = time_value_at(&dataset.points, time).filter(|_| complete.contains(&time))?;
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
            .collect();
        let fill = match self.variant {
            TimeSeriesVariant::Line => None,
            TimeSeriesVariant::Area => Some(0.3),
            TimeSeriesVariant::StackedArea => Some(0.7),
        };
        let interaction = self.sample_cursor(a, domain.0, domain.1, window, cx, None).map(|(overlay, _)| overlay);
        let cursor = if interaction.is_some() {
            let local = self.cursor_state(window, cx).read(cx).1;
            shared_cursor(self.store.as_ref(), local, cx)
        } else {
            None
        };
        let sample = (!samples.is_empty()).then(|| samples[cursor_index(&samples, cursor)]);

        let explorer = div()
            .relative()
            .w_full()
            .flex_none()
            .map(|explorer| if self.fill_height { explorer.flex_1().min_h(height) } else { explorer.h(height) })
            .child(
                time_axes::explorer(
                    a,
                    time_axes::Drawing {
                        bands,
                        samples: samples.clone(),
                        domain,
                        values,
                        gutters,
                        fill,
                        curve: self.curve,
                        format_time: self.format_time.clone(),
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
            }));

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
        let readout = slots
            .readout
            .apply(div(), a)
            // The web's tighter row gap when the readings wrap.
            .gap_y(a.spatial().gap_sm())
            .child(div().child(sample.map_or_else(|| "No samples".into(), |time| self.sample_label(time))))
            .children(visible.iter().map(|&index| {
                let dataset = &self.datasets[index];
                let value = sample
                    .and_then(|time| time_value_at(&dataset.points, time))
                    .map_or_else(|| "No sample".into(), |value| SharedString::from(time_axes::chart_number(value)));
                // `{label} <strong>{value}</strong>`: a space's width apart.
                div()
                    .flex()
                    .child(SharedString::from(format!("{}\u{a0}", dataset.label)))
                    .child(reading_value(value))
            }))
            .when(visible.is_empty(), |readout| {
                readout.child(div().child("All series hidden. Use the legend to restore them."))
            });

        slots
            .root
            .apply(div(), a)
            .id(self.id.clone())
            .test_support()
            .role(Role::Group)
            .aria_label(self.label.clone())
            .aria_description(readings.map_or_else(|| "No samples".to_owned(), Range::summary))
            .p(a.spatial().inset_sm())
            .when(self.fill_height, |chart| chart.h_full().flex_1())
            .child(explorer)
            .child(legend)
            .child(readout)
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

fn plot_timestamp(rect: Bounds<Pixels>, x: Pixels, start: i64, end: i64) -> Option<f64> {
    if rect.size.width <= px(0.) {
        return None;
    }
    let padding = px(2.).min(rect.size.width / 2.).min(rect.size.height / 2.);
    let plot = rect.inset(padding);
    let fraction = ((x - plot.left()) / plot.size.width.max(px(1.))).clamp(0., 1.);
    Some(start as f64 + f64::from(fraction) * (end as f64 - start as f64))
}

fn cursor_index(times: &[i64], cursor: Option<i64>) -> usize {
    cursor.map_or(times.len() - 1, |stamp| nearest_timestamp(times, stamp))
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

/// A labeled comparison category in a BarChart.
pub struct BarCategory {
    label: SharedString,
    value: Option<f64>,
}

impl BarCategory {
    /// Creates a category. Missing readings reserve a slot with no bar.
    pub fn new(label: impl Into<SharedString>, value: impl Into<Option<f64>>) -> Self {
        Self {
            label: label.into(),
            value: finite(value.into()),
        }
    }
}

/// A single-series comparison chart with a zero baseline and signed values.
#[derive(IntoElement)]
pub struct BarChart {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    categories: Vec<BarCategory>,
    horizontal: bool,
    contiguous: bool,
    size: ChartSize,
    height: Option<Pixels>,
    fill_height: bool,
    series: SeriesRole,
}

impl BarChart {
    /// Creates a vertical bar chart in the caller's category order.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        categories: impl IntoIterator<Item = BarCategory>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            categories: categories.into_iter().collect(),
            horizontal: false,
            contiguous: false,
            size: ChartSize::Medium,
            height: None,
            fill_height: false,
            series: SeriesRole::One,
        }
    }

    /// Sets the plot height scale relative to the current Density.
    pub fn size(mut self, size: ChartSize) -> Self {
        self.size = size;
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

    /// Applies a categorical series role.
    pub fn series(mut self, role: SeriesRole) -> Self {
        self.series = role;
        self
    }
}

impl BarChart {
    /// Render labeled horizontal comparisons with a shared zero baseline.
    /// Each row has a distinct categorical role and an always-visible reading.
    pub fn horizontal(mut self) -> Self {
        self.horizontal = true;
        self
    }
}

fn horizontal_bars(
    a: &Appearance,
    categories: Vec<BarCategory>,
    range: Range,
    height: Pixels,
    fill: bool,
) -> Div {
    let gap = a.small_gap();
    let row_height = a.spatial().control_height_md();
    let zero = range.fraction(0.);
    let hover = a.palette().hover.gpui();
    let count = categories.len();
    let plot = div()
        .flex()
        .flex_col()
        .gap(gap)
        .justify_center()
        .children(categories.into_iter().enumerate().map(|(index, category)| {
            let value = category.value.map_or_else(|| "—".into(), super::plot::number);
            let end = category.value.map_or(zero, |v| range.fraction(v));
            let series = SeriesRole::CATEGORICAL;
            let color = a.series_color(series[index % series.len()]).gpui();
            div()
                .id(("category", index))
                .test_support()
                .role(Role::Group)
                .aria_label(format!("{}, {value}", category.label))
                .flex()
                .items_center()
                .h(row_height)
                .gap(gap)
                .px(gap)
                .rounded(a.radius())
                .hover(move |style| style.bg(hover))
                .child(
                    a.text(TextRole::Caption)
                        .w(relative(0.16))
                        .truncate()
                        .child(category.label),
                )
                .child(
                    div().flex_1().min_w_0().relative().h(row_height - gap)
                        .bg(a.palette().sunken.gpui())
                        .child(div().absolute().h_full()
                            .left(relative(zero.min(end)))
                            .w(relative((end - zero).abs()))
                            .bg(color)),
                )
                .child(
                    a.text(TextRole::Body)
                        .w(relative(0.18))
                        .text_right()
                        .font_weight(FontWeight::MEDIUM)
                        .child(value),
                )
        }));
    plot_height(plot, height.max((row_height + gap) * count as f32), fill)
}

impl RenderOnce for BarChart {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let height = self.height.unwrap_or_else(|| self.size.height(a));
        let readings =
            Range::from_values(self.categories.iter().filter_map(|category| category.value));
        let title = plot_title(a, self.label.clone());
        let chart = figure(a, self.id, self.label, readings, self.fill_height).child(title);
        if self.horizontal && let Some(range) = readings {
            return chart.child(horizontal_bars(
                a, self.categories, range.include_zero(), height, self.fill_height,
            ));
        }
        let labels = div()
            .flex()
            .children(self.categories.iter().enumerate().map(|(index, category)| {
                let value = category
                    .value
                    .map_or_else(|| "No sample".to_owned(), super::plot::number);
                div()
                    .id(("category", index))
                    .test_support()
                    .role(Role::Group)
                    .aria_label(format!("{}, {value}", category.label))
                    .flex_1()
                    .min_w_0()
                    .child(
                        a.text(TextRole::Caption)
                            .text_color(a.palette().muted.gpui())
                            .text_center()
                            .truncate()
                            .child(category.label.clone()),
                    )
            }));
        let Some(readings) = readings else {
            // A known category with no reading is distinct from an empty chart.
            return chart
                .child(plot_height(empty(a), height, self.fill_height))
                .when(!self.categories.is_empty(), |chart| chart.child(labels));
        };
        let range = readings.include_zero();
        let marks = Marks::Bars {
            width: if self.contiguous { 1. } else { 0.65 },
            inset: false,
            values: self
                .categories
                .iter()
                .map(|category| category.value.map(|value| range.fraction(value)))
                .collect(),
            baseline: range.fraction(0.),
            color: a.series_color(self.series).gpui(),
        };
        chart.child(plot_with_axes(
            a,
            height,
            self.fill_height,
            range,
            marks,
            labels,
            None,
        ))
    }
}

fn plot_height<E: Styled>(plot: E, height: Pixels, fill: bool) -> E {
    if fill {
        plot.flex_1().min_h(height)
    } else {
        plot.h(height)
    }
}

fn plot_with_axes(
    a: &Appearance,
    height: Pixels,
    fill: bool,
    range: Range,
    marks: Marks,
    labels: Div,
    interaction: Option<AnyElement>,
) -> Div {
    let gap = a.small_gap();
    let caption_height = a.text_line_height(TextRole::Caption);
    div()
        .flex()
        .gap(gap)
        .when(fill, |plot| {
            plot.flex_1().min_h(height + caption_height + gap)
        })
        .child(
            div()
                .flex()
                .flex_col()
                .flex_none()
                .gap(gap)
                .child(plot_height(axis(a, range), height, fill))
                .child(div().h(caption_height).flex_none()),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(gap)
                .child(plot_height(
                    div()
                        .relative()
                        .w_full()
                        .child(drawing(a, true, marks).h_full())
                        .children(interaction),
                    height,
                    fill,
                ))
                .child(
                    labels
                        .h(caption_height)
                        .line_height(caption_height)
                        .flex_none(),
                ),
        )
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

fn plot_title(a: &Appearance, label: SharedString) -> Div {
    a.text(TextRole::Heading)
        .font_weight(FontWeight::MEDIUM)
        .child(label)
}

fn finite(value: Option<f64>) -> Option<f64> {
    value.filter(|value| value.is_finite())
}

fn positive_height(height: Pixels) -> Option<Pixels> {
    (height.as_f32().is_finite() && height.as_f32() > 0.).then_some(height)
}

/// Distribution of finite readings across equal-width intervals. The maximum belongs to the last bin.
#[derive(IntoElement)]
pub struct Histogram {
    a: Appearance,
    id: ElementId,
    label: SharedString,
    values: Vec<f64>,
    bins: u16,
    size: ChartSize,
    series: SeriesRole,
}
impl Histogram {
    pub fn new(
        a: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        values: impl IntoIterator<Item = f64>,
    ) -> Self {
        Self {
            a: a.clone(),
            id: id.into(),
            label: label.into(),
            values: values.into_iter().filter(|v| v.is_finite()).collect(),
            bins: 10,
            size: ChartSize::Medium,
            series: SeriesRole::One,
        }
    }
    pub fn bins(mut self, bins: u16) -> Self {
        self.bins = bins.max(1);
        self
    }
    pub fn size(mut self, size: ChartSize) -> Self {
        self.size = size;
        self
    }
    pub fn series(mut self, series: SeriesRole) -> Self {
        self.series = series;
        self
    }
}
fn histogram_categories(values: &[f64], bins: u16) -> Vec<BarCategory> {
    let Some((&first, rest)) = values.split_first() else {
        return Vec::new();
    };
    let (lo, hi) = rest
        .iter()
        .fold((first, first), |(lo, hi), &x| (lo.min(x), hi.max(x)));
    if hi == lo {
        return vec![BarCategory::new(lo.to_string(), values.len() as f64)];
    }
    let n = usize::from(bins.max(1));
    let mut counts = vec![0usize; n];
    let span = hi - lo;
    for &x in values {
        let t = if span.is_finite() {
            (x - lo) / span
        } else {
            (x * 0.5 - lo * 0.5) / (hi * 0.5 - lo * 0.5)
        };
        counts[((t * n as f64) as usize).min(n - 1)] += 1;
    }
    let edge = |i: usize| {
        let t = i as f64 / n as f64;
        if i == n {
            hi
        } else if span.is_finite() {
            lo + span * t
        } else {
            lo * (1. - t) + hi * t
        }
    };
    counts
        .into_iter()
        .enumerate()
        .map(|(i, count)| {
            let (start, end) = (edge(i), edge(i + 1));
            let precision = (1. - (end - start).abs().log10().floor()).clamp(0., 15.) as usize;
            let display = |x: f64| {
                if x != 0. && x.abs() < 1e-14 {
                    format!("{x:e}")
                } else {
                    format!("{x:.precision$}")
                }
            };
            BarCategory::new(format!("{}–{}", display(start), display(end)), count as f64)
        })
        .collect()
}
impl RenderOnce for Histogram {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut chart = BarChart::new(
            &self.a,
            self.id,
            self.label,
            histogram_categories(&self.values, self.bins),
        )
        .size(self.size)
        .series(self.series);
        chart.contiguous = true;
        chart
    }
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
mod histogram_tests {
    use super::*;
    #[test]
    fn bins_keep_the_upper_edge_single_values_and_extreme_ranges() {
        let counts = |v: &[f64], n| {
            histogram_categories(v, n)
                .into_iter()
                .map(|c| c.value.unwrap() as usize)
                .collect::<Vec<_>>()
        };
        assert!(counts(&[], 10).is_empty());
        assert_eq!(counts(&[3., 3.], 10), vec![2]);
        assert_eq!(counts(&[0., 1., 2., 3., 4.], 2), vec![2, 3]);
        assert_eq!(counts(&[-f64::MAX, 0., f64::MAX], 2), vec![1, 2]);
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
        }
    }

    /// The web's figure: one and a half control rows of drawing inside `inset_sm`,
    /// which a host that already pads its content drops with `bare`.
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
