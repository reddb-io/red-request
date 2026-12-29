//! CompositeChart: the web's `CompositeChart.svelte`, lines, areas, columns, candles and
//! squares on one sample axis and one or two value scales, drawn by `internal/CompositeChartPanel` and
//! `CompositeChartPlot` on the CompositeChart Spec (composite-chart.spec.json). The toolbar
//! holds the series legend and the axis key; Maximize waits in the corner for the pointer or
//! the keyboard; a tooltip reads the inspected sample. `composite_model.rs` places every
//! mark; this file draws and inspects them.
use super::chart_actions::{CHART, ChartAction, corner, over_plot};
use super::chart_paint::{Anchor, paint_rect, paint_rule, paint_text};
use super::composite_model::{
    self as model, Candle, Cursor, Geometry, Input, LayerKind, Layout, Model, Observation, Options, ReferenceAt,
    ReferenceSource, Scale, Side, Source,
};
use super::{ChartSize, VizTooltip, VizTooltipRow};
use crate::base::{Dialog, DialogSize};
use crate::specs::composite_chart as spec;
use crate::{Appearance, Color, IconName, SeriesRole, TextRole};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, Bounds, ElementId, Entity, FocusHandle, HighlightStyle, Hsla, InteractiveElement as _,
    IntoElement, ParentElement as _, PathBuilder, Pixels, RenderOnce, Role, SharedString,
    StatefulInteractiveElement, Styled as _, StyledText, TestSupportExt as _, Window,
    accesskit::Toggled, canvas, div, linear_color_stop, linear_gradient, point, px, size,
};
use std::cell::Cell;
use std::rc::Rc;

pub use super::composite_model::{CompositeColumnMode, CompositeDash, CompositeX};

/// A composite chart's size, from its Spec: the plot's height in md controls. `Xs` draws
/// two rows, `Sm` three, `Md` six, `Lg` ten, `Xl` fourteen; omitted, the layout chooses.
pub type CompositeChartSize = spec::Size;

impl From<ChartSize> for spec::Size {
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

/// How much room a chart's details take.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ChartLayout {
    /// Ten rows.
    #[default]
    Roomy,
    /// Six rows.
    Dense,
    /// Dense under 512 px of width, roomy above.
    Auto,
}

/// Where the inspected sample's readings go.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ChartReadout {
    /// In a tooltip beside the pointer or the keyboard's sample. The plot keeps all its room.
    #[default]
    Auto,
    /// Always under the plot.
    Inline,
    /// Over the plot, while the pointer or the keyboard is on it.
    Overlay,
    /// As `Auto`: no line of its own.
    Hidden,
}

/// One reading of a line, an area or a column.
#[derive(Clone, Debug)]
pub struct CompositePoint(Observation);

impl CompositePoint {
    /// Creates a reading. `None` is a gap: a line never crosses it.
    pub fn new(x: impl Into<CompositeX>, y: impl Into<Option<f64>>) -> Self {
        Self(Observation { x: x.into(), value: y.into(), candle: None, paint: None })
    }

    pub(super) fn paint(mut self, paint: Color) -> Self {
        self.0.paint = Some(paint);
        self
    }
}

/// One open, high, low and close reading. Bounds that contradict each other are left out.
#[derive(Clone, Debug)]
pub struct CandlePoint(Observation);

impl CandlePoint {
    pub fn new(x: impl Into<CompositeX>, open: f64, high: f64, low: f64, close: f64) -> Self {
        let candle = Some(Candle { open, high, low, close });
        Self(Observation { x: x.into(), value: None, candle, paint: None })
    }
}

/// One layer of a composite chart.
#[derive(Clone, Debug)]
pub struct CompositeSeries {
    id: SharedString,
    label: SharedString,
    kind: LayerKind,
    side: Side,
    role: Option<SeriesRole>,
    order: Option<i32>,
    data: Vec<Observation>,
    gradient: bool,
    keep_duplicates: bool,
    dash: CompositeDash,
    lane: bool,
    format: Option<CountFormat>,
}

/// Writes a count of squares.
#[derive(Clone)]
struct CountFormat(model::FormatValue);

impl std::fmt::Debug for CountFormat {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str("CountFormat")
    }
}

impl CompositeSeries {
    fn new(kind: LayerKind, id: impl Into<SharedString>, label: impl Into<SharedString>, data: Vec<Observation>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            kind,
            side: Side::Primary,
            role: None,
            order: None,
            data,
            gradient: false,
            keep_duplicates: false,
            dash: CompositeDash::Solid,
            lane: false,
            format: None,
        }
    }

    /// Straight segments between readings.
    pub fn line(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        data: impl IntoIterator<Item = CompositePoint>,
    ) -> Self {
        Self::new(LayerKind::Line, id, label, data.into_iter().map(|point| point.0).collect())
    }

    /// A line filled down to zero.
    pub fn area(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        data: impl IntoIterator<Item = CompositePoint>,
    ) -> Self {
        Self::new(LayerKind::Area, id, label, data.into_iter().map(|point| point.0).collect())
    }

    /// Columns from zero, or bars when the chart is horizontal.
    pub fn column(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        data: impl IntoIterator<Item = CompositePoint>,
    ) -> Self {
        Self::new(LayerKind::Column, id, label, data.into_iter().map(|point| point.0).collect())
    }

    /// Candles: hollow when rising, filled when falling, a cross when unchanged.
    pub fn candlestick(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        data: impl IntoIterator<Item = CandlePoint>,
    ) -> Self {
        Self::new(LayerKind::Candlestick, id, label, data.into_iter().map(|point| point.0).collect())
    }

    /// Counts as squares, one for each unit, such as the devices online behind their traffic.
    /// They keep their own scale, so they never stretch the axes the other layers read, and
    /// every other layer is drawn over them. A vertical chart takes one, muted unless `series`
    /// gives it a role. Counts are whole and not negative; anything else is a missing reading.
    pub fn squares(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        data: impl IntoIterator<Item = CompositePoint>,
    ) -> Self {
        let series = Self::new(LayerKind::Squares, id, label, data.into_iter().map(|point| point.0).collect());
        Self { side: Side::Count, ..series }
    }

    /// Stands squares in a lane of their own below the other layers, with its scale. Alone,
    /// squares fill the plot.
    pub fn lane(mut self) -> Self {
        self.lane = true;
        self
    }

    /// Formats the counts of squares in the tooltip and the readout. The other layers read
    /// the format of their axis.
    pub fn format(mut self, format: impl Fn(f64) -> SharedString + 'static) -> Self {
        self.format = Some(CountFormat(Rc::new(format)));
        self
    }

    /// Paints the layer in a series role. Omitted, it takes the automatic chart palette by id.
    pub fn series(mut self, role: SeriesRole) -> Self {
        self.role = Some(role);
        self
    }

    /// Reads the secondary value scale, which `CompositeChart::secondary_axis` must name.
    pub fn secondary(mut self) -> Self {
        if self.kind != LayerKind::Squares {
            self.side = Side::Secondary;
        }
        self
    }

    /// Draws after the layers with a lower order. Omitted, the layer's place in the list.
    pub fn order(mut self, order: i32) -> Self {
        self.order = Some(order);
        self
    }

    /// Fades an area towards zero.
    pub fn gradient(mut self, gradient: bool) -> Self {
        self.gradient = gradient;
        self
    }

    /// Dashes a line, to set a trend or a target apart.
    pub fn dash(mut self, dash: CompositeDash) -> Self {
        self.dash = dash;
        self
    }

    /// Keeps several readings at one coordinate, to draw a vertical reset. Lines and areas only.
    pub fn preserve_duplicate_x(mut self, keep: bool) -> Self {
        self.keep_duplicates = keep;
        self
    }
}

/// A value scale's name, format and bounds.
#[derive(Clone, Default)]
pub struct CompositeAxis(Scale);

impl CompositeAxis {
    /// Creates a scale named in the chart's toolbar.
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self(Scale { label: Some(label.into()), ..Default::default() })
    }

    /// Formats this scale's ticks and readings. Omitted, at most two decimals.
    pub fn format(mut self, format: impl Fn(f64) -> SharedString + 'static) -> Self {
        self.0.format = Some(Rc::new(format));
        self
    }

    pub(super) fn read(&self, value: f64) -> SharedString {
        self.0.read(value)
    }

    /// Whether a chart called `chart` names this scale in its first row.
    pub(super) fn titled(&self, chart: &SharedString) -> bool {
        titled(&self.0, &Scale::default(), chart)
    }

    /// Exact bounds. Omitted, the readings', with zero under columns and areas.
    pub fn domain(mut self, low: f64, high: f64) -> Self {
        self.0.domain = Some((low, high));
        self
    }
}

/// The axis key names the primary scale, unless it is the only one and says what the chart's
/// own label says.
fn titled(primary: &Scale, secondary: &Scale, chart: &SharedString) -> bool {
    primary.label.is_some() && (secondary.label.is_some() || primary.label.as_ref() != Some(chart))
}

/// A dashed rule at a level or at a sample.
#[derive(Clone, Debug)]
pub struct CompositeReference {
    id: SharedString,
    label: SharedString,
    role: SeriesRole,
    show_label: bool,
    at: ReferenceAt,
}

impl CompositeReference {
    /// A level on the primary value scale.
    pub fn value(id: impl Into<SharedString>, label: impl Into<SharedString>, value: f64) -> Self {
        Self::new(id.into(), label.into(), ReferenceAt::Value(value, Side::Primary))
    }

    /// A level on the secondary value scale.
    pub fn secondary_value(id: impl Into<SharedString>, label: impl Into<SharedString>, value: f64) -> Self {
        Self::new(id.into(), label.into(), ReferenceAt::Value(value, Side::Secondary))
    }

    /// A mark on the sample axis.
    pub fn sample(id: impl Into<SharedString>, label: impl Into<SharedString>, x: impl Into<CompositeX>) -> Self {
        Self::new(id.into(), label.into(), ReferenceAt::Sample(x.into()))
    }

    fn new(id: SharedString, label: SharedString, at: ReferenceAt) -> Self {
        Self { id, label, role: SeriesRole::Six, show_label: false, at }
    }

    /// Paints the rule in a series role; six by default.
    pub fn series(mut self, role: SeriesRole) -> Self {
        self.role = role;
        self
    }

    /// Writes a sample mark's label at the top of the plot.
    pub fn show_label(mut self, show: bool) -> Self {
        self.show_label = show;
        self
    }
}

type HiddenChange = Rc<dyn Fn(Vec<SharedString>, &mut Window, &mut App)>;
type ActiveChange = Rc<dyn Fn(Option<f64>, &mut Window, &mut App)>;
type ExpandedChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// Lines, areas, columns, candles and squares over one sample axis, as the web's CompositeChart.
#[derive(IntoElement)]
pub struct CompositeChart {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    series: Vec<CompositeSeries>,
    primary: Option<CompositeAxis>,
    secondary: Option<CompositeAxis>,
    references: Vec<CompositeReference>,
    format_x: Option<model::FormatX>,
    horizontal: bool,
    minimal: bool,
    legend: bool,
    interactive: bool,
    layout: ChartLayout,
    readout: ChartReadout,
    size: Option<CompositeChartSize>,
    height: Option<Pixels>,
    fill_height: bool,
    time_range: Option<(f64, f64)>,
    columns: CompositeColumnMode,
    bar_padding: f32,
    stroke_width: Option<Pixels>,
    data_labels: bool,
    totals: bool,
    hidden: Option<Vec<SharedString>>,
    on_hidden_change: Option<HiddenChange>,
    active: Option<Option<f64>>,
    on_active_change: Option<ActiveChange>,
    expandable: bool,
    expanded: Option<bool>,
    on_expanded_change: Option<ExpandedChange>,
    expand_label: SharedString,
    /// Readings announced one element each, for a wrapper's few categories.
    pub(super) announced: Vec<SharedString>,
    /// Drawn inside another chart, which has the id and the name.
    pub(super) embedded: bool,
    /// The chart around this one keeps a data button in the corner.
    pub(super) cornered: bool,
}

impl CompositeChart {
    /// Creates a chart of layers, drawn in order.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        series: impl IntoIterator<Item = CompositeSeries>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            series: series.into_iter().collect(),
            primary: None,
            secondary: None,
            references: Vec::new(),
            format_x: None,
            horizontal: false,
            minimal: false,
            legend: true,
            interactive: true,
            layout: ChartLayout::Roomy,
            readout: ChartReadout::Auto,
            size: None,
            height: None,
            fill_height: false,
            time_range: None,
            columns: CompositeColumnMode::Grouped,
            bar_padding: 0.28,
            stroke_width: None,
            data_labels: false,
            totals: false,
            hidden: None,
            on_hidden_change: None,
            active: None,
            on_active_change: None,
            expandable: true,
            expanded: None,
            on_expanded_change: None,
            expand_label: "Maximize".into(),
            announced: Vec::new(),
            embedded: false,
            cornered: false,
        }
    }

    /// Names, formats or bounds the primary value scale.
    pub fn primary_axis(mut self, axis: CompositeAxis) -> Self {
        self.primary = Some(axis);
        self
    }

    /// Names, formats or bounds the secondary value scale, which `secondary` series read.
    pub fn secondary_axis(mut self, axis: CompositeAxis) -> Self {
        self.secondary = Some(axis);
        self
    }

    /// Dashed rules at levels or samples. They do not widen the scales.
    pub fn references(mut self, references: impl IntoIterator<Item = CompositeReference>) -> Self {
        self.references = references.into_iter().collect();
        self
    }

    /// Formats the sample axis and the readout. Omitted, UTC for times and the coordinate itself.
    pub fn format_x(mut self, format: impl Fn(&CompositeX) -> SharedString + 'static) -> Self {
        self.format_x = Some(Rc::new(format));
        self
    }

    /// Runs the samples down the side and the values across. Candles stay vertical.
    pub fn horizontal(mut self) -> Self {
        self.horizontal = true;
        self
    }

    /// Drops the axes, the grid and their gutters, as the web's `presentation="minimal"`.
    /// `Xs` does without a height of its own.
    pub fn minimal(mut self) -> Self {
        self.minimal = true;
        self
    }

    /// Shows the series toggles; `true` by default.
    pub fn legend(mut self, legend: bool) -> Self {
        self.legend = legend;
        self
    }

    /// Inspects samples with the pointer and the keyboard; `true` by default.
    pub fn interactive(mut self, interactive: bool) -> Self {
        self.interactive = interactive;
        self
    }

    /// How much room the details take; roomy by default.
    pub fn layout(mut self, layout: ChartLayout) -> Self {
        self.layout = layout;
        self
    }

    /// Where the readings go; a tooltip by default.
    pub fn readout(mut self, readout: ChartReadout) -> Self {
        self.readout = readout;
        self
    }

    /// The plot's height in md controls, relative to Density. Omitted, the layout chooses.
    pub fn size(mut self, size: impl Into<CompositeChartSize>) -> Self {
        self.size = Some(size.into());
        self
    }

    /// Overrides the Density-based plot height, or its minimum when filling the parent.
    pub fn height(mut self, height: Pixels) -> Self {
        self.height = (height.as_f32().is_finite() && height.as_f32() > 0.).then_some(height);
        self
    }

    /// Fills a bounded parent vertically, keeping the nominal plot height as a minimum.
    pub fn fill_height(mut self) -> Self {
        self.fill_height = true;
        self
    }

    /// Shows an exact range of the sample axis: numbers, or milliseconds since the epoch.
    pub fn time_range(mut self, start: f64, end: f64) -> Self {
        self.time_range = Some((start, end));
        self
    }

    /// Columns side by side, or stacked; side by side by default.
    pub fn column_mode(mut self, mode: CompositeColumnMode) -> Self {
        self.columns = mode;
        self
    }

    /// The share of each sample's room left empty around its columns; 0.28 by default.
    pub fn bar_padding(mut self, padding: f32) -> Self {
        self.bar_padding = padding;
        self
    }

    /// The width of lines and candle strokes. Omitted, 1.5 px for lines and 1 px for candles.
    pub fn stroke_width(mut self, width: Pixels) -> Self {
        self.stroke_width = (width.as_f32().is_finite() && width.as_f32() > 0.).then_some(width);
        self
    }

    /// Writes each column's value where it fits.
    pub fn data_labels(mut self, on: bool) -> Self {
        self.data_labels = on;
        self
    }

    /// Writes each stack's total.
    pub fn show_totals(mut self, on: bool) -> Self {
        self.totals = on;
        self
    }

    /// The ids left out of the drawing and the readout. The scales do not move.
    pub fn hidden_series(mut self, hidden: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.hidden = Some(hidden.into_iter().map(Into::into).collect());
        self
    }

    /// Reports the ids a legend toggle leaves hidden.
    pub fn on_hidden_series_change(mut self, change: impl Fn(Vec<SharedString>, &mut Window, &mut App) + 'static) -> Self {
        self.on_hidden_change = Some(Rc::new(change));
        self
    }

    /// The inspected coordinate, shared with other charts. `None` clears the cursor and reads
    /// the latest sample.
    pub fn active_x(mut self, active: Option<f64>) -> Self {
        self.active = Some(active);
        self
    }

    /// Reports the coordinate under inspection: a number, or milliseconds since the epoch.
    pub fn on_active_x_change(mut self, change: impl Fn(Option<f64>, &mut Window, &mut App) + 'static) -> Self {
        self.on_active_change = Some(Rc::new(change));
        self
    }

    /// Offers Maximize and its expanded view; `true` by default.
    pub fn expandable(mut self, expandable: bool) -> Self {
        self.expandable = expandable;
        self
    }

    /// Shows the expanded view.
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = Some(expanded);
        self
    }

    /// Reports opening and closing the expanded view.
    pub fn on_expanded_change(mut self, change: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_expanded_change = Some(Rc::new(change));
        self
    }

    /// The maximize button's name and hint.
    pub fn expand_label(mut self, label: impl Into<SharedString>) -> Self {
        self.expand_label = label.into();
        self
    }

    /// Replaces the layers, for a wrapper that names its own.
    pub(super) fn layers(mut self, series: impl IntoIterator<Item = CompositeSeries>) -> Self {
        self.series = series.into_iter().collect();
        self
    }

    fn model(&mut self) -> Result<Model, &'static str> {
        let a = &self.appearance;
        // Plain squares are muted, so they take no color from the other layers.
        let plain = |series: &CompositeSeries| series.kind == LayerKind::Squares && series.role.is_none();
        let ids: Vec<&str> =
            self.series.iter().filter(|series| !plain(series)).map(|series| series.id.as_ref()).collect();
        let (positions, count) = super::charts::automatic_chart_positions(&ids);
        let mut positions = positions.into_iter();
        let paints: Vec<Color> = self
            .series
            .iter()
            .map(|series| {
                if plain(series) {
                    return a.palette().muted;
                }
                let position = positions.next().unwrap_or(0);
                series.role.map_or_else(|| a.chart_color(position, count), |role| a.series_color(role))
            })
            .collect();
        let format = self.series.iter().find_map(|series| series.format.clone());
        let counts = Scale { format: format.map(|format| format.0), ..Default::default() };
        let sources = std::mem::take(&mut self.series)
            .into_iter()
            .zip(paints)
            .map(|(series, paint)| Source {
                id: series.id,
                label: series.label,
                kind: series.kind,
                side: series.side,
                paint,
                order: series.order,
                data: series.data,
                gradient: series.gradient,
                keep_duplicates: series.keep_duplicates,
                dash: series.dash,
                lane: series.lane,
            })
            .collect();
        let references = self
            .references
            .iter()
            .map(|reference| ReferenceSource {
                id: reference.id.clone(),
                label: reference.label.clone(),
                paint: a.series_color(reference.role),
                show_label: reference.show_label,
                at: reference.at.clone(),
            })
            .collect();
        model::resolve(Input {
            sources,
            primary: self.primary.clone().unwrap_or_default().0,
            secondary: self.secondary.clone().unwrap_or_default().0,
            counts,
            references,
            time_range: self.time_range,
            options: Options {
                horizontal: self.horizontal,
                minimal: self.minimal
                    || self.size == Some(CompositeChartSize::Xs) && self.height.is_none() && !self.fill_height,
                columns: self.columns,
                bar_padding: self.bar_padding,
                data_labels: self.data_labels,
                totals: self.totals,
            },
            format_x: self.format_x.clone(),
        })
    }
}

/// The pointer over the plot, and the plot's size, for the tooltip.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Hover {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    /// Where the keyboard put it, which lasts while the plot has the keyboard.
    keyboard: bool,
}

#[derive(Default)]
struct Local {
    active: Option<f64>,
    hover: Option<Hover>,
    /// The pointer is over the chart, for an overlaid readout.
    over: bool,
    hidden: Vec<SharedString>,
    expanded: bool,
    /// The plot is under the web's `@lg` container width.
    narrow: bool,
    /// How tall a plot that fills its parent came out, in the page and expanded.
    tall: [Option<f32>; 2],
}

/// The web's `@lg` container query: 32rem.
const WIDE_CHART: f32 = 512.;

/// What the plot paints, shared by the inline and expanded views.
#[derive(Clone)]
struct Drawing {
    model: Rc<Model>,
    hidden: Rc<Vec<SharedString>>,
    cursor: Option<f64>,
    stroke: Option<Pixels>,
    grid: Hsla,
    ink: Hsla,
    muted: Hsla,
    /// The ground of the inspected column.
    band: Hsla,
    canvas: Hsla,
    face: gpui_kit::Font,
    caption: Pixels,
}

impl Drawing {
    fn layout(&self, bounds: Bounds<Pixels>) -> Layout {
        let width = bounds.size.width.as_f32().floor().max(1.);
        let height = bounds.size.height.as_f32().floor().max(1.);
        model::layout(&self.model, width, height, &self.hidden)
    }

    fn paint(&self, bounds: Bounds<Pixels>, window: &mut Window) {
        let layout = self.layout(bounds);
        let geometry = model::geometry(&self.model, &layout, &self.hidden);
        let origin = bounds.origin + point(px(layout.left), px(layout.top));
        let horizontal = self.model.options.horizontal;
        let (w, h) = (layout.plot_width, layout.plot_height);
        let cursor = self.cursor.map(|cursor| self.model.cursor(&layout, &self.hidden, cursor));
        if let Some(Cursor::Band { x, y, width, height }) = cursor {
            paint_rect(window, origin, x.max(0.), y.max(0.), (x + width).min(w), (y + height).min(layout.extent), self.band);
        }
        if !self.model.options.minimal {
            // The grid: a pixel-wide line through each value tick.
            for tick in &layout.primary_ticks {
                let p = tick.position;
                if horizontal {
                    paint_rect(window, origin, p - 0.5, 0., p + 0.5, h, self.grid);
                } else {
                    paint_rect(window, origin, 0., p - 0.5, w, p + 0.5, self.grid);
                }
            }
        }
        self.paint_squares(&geometry, &layout, origin, window);
        let plot = Bounds::new(origin, size(px(w), px(h)));
        window.with_content_mask(Some(gpui_kit::ContentMask { bounds: plot }), |window| {
            self.paint_layers(&geometry, &layout, origin, window);
            let marks: Vec<_> = self
                .model
                .references
                .iter()
                .filter(|reference| reference.show_label && reference.sample && !horizontal)
                .map(|reference| (self.model.sample_at(&layout, reference.value), reference.label.clone()))
                .collect();
            let labels = model::reference_labels(&marks, w, h);
            for reference in &self.model.references {
                let position = if reference.sample {
                    self.model.sample_at(&layout, reference.value)
                } else {
                    self.model.value_at(&layout, reference.side, reference.value)
                };
                let down = reference.sample != horizontal;
                paint_rule(window, origin, down, position, if down { h } else { w }, [4., 3.], reference.paint.gpui());
            }
            for ((_, name), at) in marks.iter().zip(labels) {
                if let Some(at) = at {
                    let anchor = if at.end { Anchor::End } else { Anchor::Start };
                    self.text(window, origin, name, (at.x, at.y), anchor, false, self.muted, false);
                }
            }
        });
        if let Some(Cursor::Line(position)) = cursor {
            // Through the lane too.
            paint_rule(window, origin, !horizontal, position, if horizontal { w } else { layout.extent }, [3., 3.], self.muted);
        }
        for total in &geometry.totals {
            if !self.model.options.totals {
                break;
            }
            let text = self.model.scale(total.side).read(total.value);
            if let Some(at) = model::total_label(total, &text, &self.model, &layout) {
                self.text(window, origin, &text, at, Anchor::Middle, false, self.ink, true);
            }
        }
        if self.model.options.minimal {
            return;
        }
        for tick in &layout.sample_ticks {
            let (at, anchor) = if horizontal {
                ((-6., tick.position), Anchor::End)
            } else {
                ((tick.position, layout.extent + 17.), Anchor::Middle)
            };
            self.text(window, origin, &tick.label, at, anchor, horizontal, self.muted, false);
        }
        if let Some(squares) = &layout.squares {
            if squares.named {
                let name = squares.label(&self.model.layers[squares.layer].label);
                self.text(window, origin, &name, (0., squares.top - 10.), Anchor::Start, false, self.muted, false);
            }
            for tick in &squares.ticks {
                self.text(window, origin, &tick.label, (-6., tick.position), Anchor::End, true, self.muted, false);
            }
        }
        for tick in &layout.primary_ticks {
            let (at, anchor) = if horizontal {
                ((tick.position, h + 17.), Anchor::Middle)
            } else {
                ((-6., tick.position), Anchor::End)
            };
            self.text(window, origin, &tick.label, at, anchor, !horizontal, self.muted, false);
        }
        for tick in &layout.secondary_ticks {
            let (at, anchor) = if horizontal {
                ((tick.position, -8.), Anchor::Middle)
            } else {
                ((w + 6., tick.position), Anchor::Start)
            };
            self.text(window, origin, &tick.label, at, anchor, !horizontal, self.muted, false);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn text(
        &self,
        window: &mut Window,
        origin: gpui_kit::Point<Pixels>,
        text: &str,
        (x, y): (f32, f32),
        anchor: Anchor,
        middle: bool,
        color: Hsla,
        halo: bool,
    ) {
        let at = point(origin.x + px(x), origin.y + px(y));
        paint_text(window, &self.face, self.caption, text, at, anchor, middle, color, halo.then_some(self.canvas));
    }

    /// Squares behind the other layers stay faint; the inspected sample's stand out.
    fn paint_squares(&self, geometry: &Geometry, layout: &Layout, origin: gpui_kit::Point<Pixels>, window: &mut Window) {
        let Some(squares) = &layout.squares else { return };
        let (usual, inspected) = if squares.lane { (0.62, 1.) } else { (0.23, 0.55) };
        let (side, right) = (squares.side(), layout.plot_width);
        for marks in &geometry.layers {
            let paint = self.model.layers[marks.layer].paint.gpui();
            for column in &marks.squares {
                let color = paint.opacity(if self.cursor == Some(column.key) { inspected } else { usual });
                for &(y, tall) in &column.squares {
                    paint_rect(window, origin, column.x.max(0.), y, (column.x + side).min(right), y + tall, color);
                }
            }
        }
    }

    fn paint_layers(&self, geometry: &Geometry, layout: &Layout, origin: gpui_kit::Point<Pixels>, window: &mut Window) {
        let horizontal = self.model.options.horizontal;
        let at = |(x, y): (f32, f32)| point(origin.x + px(x), origin.y + px(y));
        for marks in &geometry.layers {
            let layer = &self.model.layers[marks.layer];
            let color = layer.paint.gpui();
            if layer.kind == LayerKind::Area {
                // One path for every run, so a gap does not restart the fade.
                let zero = |(x, y): (f32, f32)| at(if horizontal { (marks.zero, y) } else { (x, marks.zero) });
                let mut area = PathBuilder::fill();
                for run in marks.runs.iter().filter(|run| run.len() > 1) {
                    area.move_to(zero(run[0]));
                    for &mark in run {
                        area.line_to(at(mark));
                    }
                    area.line_to(zero(run[run.len() - 1]));
                    area.close();
                }
                if let Ok(path) = area.build() {
                    if layer.gradient {
                        // From the readings to zero: down, or leftwards when horizontal.
                        let fade = linear_gradient(
                            if horizontal { 270. } else { 180. },
                            linear_color_stop(color.opacity(0.24), 0.),
                            linear_color_stop(color.opacity(0.), 1.),
                        );
                        window.paint_path(path, fade);
                    } else {
                        window.paint_path(path, color.opacity(0.2));
                    }
                }
            }
            for column in &marks.columns {
                let (right, bottom) = (column.x + column.width, column.y + column.height);
                paint_rect(window, origin, column.x, column.y, right, bottom, column.paint.gpui());
            }
            if self.model.options.data_labels {
                for column in &marks.columns {
                    let text = self.model.scale(layer.side).read(column.value);
                    if let Some(at) = model::column_label(column, &text, &self.model, layout) {
                        self.text(window, origin, &text, at, Anchor::Middle, true, self.ink, true);
                    }
                }
            }
            let half = self.stroke.map_or(1., Pixels::as_f32) / 2.;
            for candle in &marks.candles {
                let (left, right, bottom) = (candle.x, candle.x + candle.width, candle.y + candle.height);
                paint_rect(window, origin, candle.center - half, candle.high, candle.center + half, candle.low, color);
                match candle.rising {
                    None => paint_rect(window, origin, left, candle.y - half, right, candle.y + half, color),
                    Some(rising) => {
                        paint_rect(window, origin, left - half, candle.y - half, right + half, bottom + half, color);
                        if rising && candle.height > half * 2. {
                            paint_rect(window, origin, left + half, candle.y + half, right - half, bottom - half, self.canvas);
                        }
                    }
                }
            }
            let stroke = self.stroke.unwrap_or(px(1.5));
            for run in &marks.runs {
                if let [only] = run.as_slice() {
                    // A reading between two gaps has no segment, so it takes a dot.
                    let radius = stroke * 1.75;
                    let bounds = Bounds::centered_at(at(*only), size(radius * 2., radius * 2.));
                    window.paint_quad(gpui_kit::fill(bounds, color).corner_radii(radius));
                    continue;
                }
                let mut line = PathBuilder::stroke(stroke);
                if let Some(dash) = layer.dash.array() {
                    line = line.dash_array(&dash.map(px));
                }
                line.move_to(at(run[0]));
                for &mark in &run[1..] {
                    line.line_to(at(mark));
                }
                if let Ok(path) = line.build() {
                    window.paint_path(path, color);
                }
            }
        }
    }
}

/// The legend's mark for a layer: the web's 16 × 12 glyph, fitted to the swatch.
fn glyph(kind: LayerKind, dash: CompositeDash, color: Hsla, width: Pixels, height: Pixels) -> impl IntoElement {
    let scale = (width.as_f32() / 16.).min(height.as_f32() / 12.);
    let (dx, dy) = ((width.as_f32() - 16. * scale) / 2., (height.as_f32() - 12. * scale) / 2.);
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            let mut mark = |x0: f32, y0: f32, x1: f32, y1: f32| {
                let place = |x: f32, y: f32| (dx + x * scale, dy + y * scale);
                let ((x0, y0), (x1, y1)) = (place(x0, y0), place(x1, y1));
                paint_rect(window, bounds.origin, x0, y0, x1, y1, color);
            };
            match kind {
                LayerKind::Column => mark(3., 2., 13., 10.),
                LayerKind::Candlestick => {
                    mark(7.5, 0., 8.5, 12.);
                    mark(4., 2.5, 12., 3.5);
                    mark(4., 8.5, 12., 9.5);
                    mark(3.5, 2.5, 4.5, 9.5);
                    mark(11.5, 2.5, 12.5, 9.5);
                }
                LayerKind::Squares => {
                    for (x, y) in [(3., 1.), (9., 1.), (3., 7.), (9., 7.)] {
                        mark(x, y, x + 4., y + 4.);
                    }
                }
                LayerKind::Line | LayerKind::Area => {
                    let [on, off] = dash.array().unwrap_or([16., 0.]);
                    let mut x = 0.;
                    while x < 16. {
                        mark(x, 5., f32::min(x + on, 16.), 7.);
                        x += on + off;
                    }
                }
            }
        },
    )
    .size_full()
}

impl RenderOnce for CompositeChart {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let resolved = self.model();
        let a = &self.appearance;
        let s = a.spatial();
        let palette = a.palette();
        let slots = spec::resolve(spec::Props { size: self.size.unwrap_or_default() });
        let id = |part: String| ElementId::from((self.id.clone(), part));
        let local = window.use_keyed_state((self.id.clone(), "composite-chart"), cx, |_, _| Local::default());
        let focus = |part: &'static str, window: &mut Window, cx: &mut App| -> FocusHandle {
            window
                .use_keyed_state((self.id.clone(), part), cx, |_, cx| cx.focus_handle().tab_index(0).tab_stop(true))
                .read(cx)
                .clone()
        };
        let inline_focus = focus("composite-focus", window, cx);
        let detail_focus = focus("composite-detail-focus", window, cx);

        let room = super::room::offered();
        let grows = self.fill_height || room.is_some();
        let root = div()
            .map(|root| slots.root.apply(root, a))
            // The web's section is a block, which its figure fills.
            .w_full()
            .flex()
            .flex_col()
            .when(self.fill_height, |root| root.flex_1().min_h_0())
            .when_some(room, |root, room| root.flex_1().min_h(room));
        let model = match resolved {
            Ok(model) => Rc::new(model),
            Err(reason) => {
                // The web throws here. A window has no error page to fall back to, so the
                // chart keeps its place and says what is wrong with its data.
                return root
                    .id(self.id.clone())
                    .test_support()
                    .role(Role::Group)
                    .aria_label(self.label.clone())
                    .child(
                        a.text(TextRole::Caption)
                            .flex()
                            .items_center()
                            .justify_center()
                            .min_h(s.control_height_md() * 3.)
                            .p(s.inset_sm())
                            .text_color(palette.muted.gpui())
                            .child(reason),
                    )
                    .into_any_element();
            }
        };

        let state = local.read(cx);
        let hidden = Rc::new(self.hidden.clone().unwrap_or_else(|| state.hidden.clone()));
        let active = self.active.unwrap_or(state.active);
        let expanded = self.expanded.unwrap_or(state.expanded);
        let (hover, over, narrow, tall) = (state.hover, state.over, state.narrow, state.tall);
        let dense = self.layout == ChartLayout::Dense || self.layout == ChartLayout::Auto && narrow;
        let cursor = active.filter(|active| (model.sample_domain.0..=model.sample_domain.1).contains(active));
        let index = model.index(active);
        let sample = model.sample_label(index);
        let visible: Vec<_> = model.layers.iter().filter(|layer| !hidden.contains(&layer.id)).collect();
        let readings: Vec<(SharedString, SharedString, Color)> =
            visible.iter().map(|layer| (layer.label.clone(), model.reading(layer, index), layer.paint)).collect();
        let announcement: SharedString = std::iter::once(sample.to_string())
            .chain(readings.iter().map(|(label, value, _)| format!("{label}: {value}")))
            .collect::<Vec<_>>()
            .join(". ")
            .into();
        let empty = if !model.layers.is_empty() && visible.is_empty() {
            Some(if self.legend { "All series hidden. Use the legend to restore them." } else { "All series hidden." })
        } else if visible.iter().all(|layer| layer.points.iter().all(|point| point.value.is_none())) {
            Some("No valid samples in this period.")
        } else {
            None
        };
        let drawing = Drawing {
            model: model.clone(),
            hidden: hidden.clone(),
            cursor: cursor.filter(|_| self.interactive),
            stroke: self.stroke_width,
            grid: palette.border_muted().gpui(),
            ink: palette.ink.gpui(),
            muted: palette.muted.gpui(),
            band: palette.state_subtle().gpui(),
            canvas: palette.canvas.gpui(),
            face: gpui_kit::font(a.text_family(TextRole::Caption)),
            caption: a.text_size(TextRole::Caption),
        };
        let rows = match self.size {
            Some(CompositeChartSize::Xs) => 2.,
            Some(CompositeChartSize::Sm) => 3.,
            Some(CompositeChartSize::Md) => 6.,
            Some(CompositeChartSize::Lg) => 10.,
            Some(CompositeChartSize::Xl) => 14.,
            None => if dense { 6. } else { 10. },
        };
        let height = self.height.unwrap_or_else(|| s.control_height_md() * rows);

        let inspect = Inspect {
            local: local.clone(),
            controlled: self.active,
            change: self.on_active_change.clone(),
        };
        let toggle = {
            let (local, controlled) = (local.clone(), self.hidden.is_some());
            let (hidden, change) = (hidden.clone(), self.on_hidden_change.clone());
            Rc::new(move |id: &SharedString, window: &mut Window, cx: &mut App| {
                let mut next = hidden.as_ref().clone();
                match next.iter().position(|other| other == id) {
                    Some(at) => drop(next.remove(at)),
                    None => next.push(id.clone()),
                }
                if !controlled {
                    let stored = next.clone();
                    local.update(cx, |state, cx| {
                        state.hidden = stored;
                        cx.notify();
                    });
                }
                if let Some(change) = &change {
                    change(next, window, cx);
                }
            })
        };
        let set_expanded = {
            let (local, controlled) = (local.clone(), self.expanded.is_some());
            let change = self.on_expanded_change.clone();
            Rc::new(move |open: bool, window: &mut Window, cx: &mut App| {
                if !controlled {
                    local.update(cx, |state, cx| {
                        state.expanded = open;
                        cx.notify();
                    });
                }
                if let Some(change) = &change {
                    change(open, window, cx);
                }
            })
        };

        let sides = if self.horizontal { ("bottom", "top") } else { ("left", "right") };
        // A lone scale named like its chart would say the same thing twice.
        let titled = titled(&model.primary, &model.secondary, &self.label);
        let axis_key = [(&model.primary, sides.0), (&model.secondary, sides.1)]
            .into_iter()
            .skip(usize::from(!titled))
            .filter_map(|(scale, side)| scale.label.as_ref().map(|label| format!("{label} ({side})")))
            .collect::<Vec<_>>()
            .join(" · ");
        // With no row to share, the actions stand over the drawing's corner.
        let floating = !self.legend && axis_key.is_empty();
        let attended = self.interactive && inline_focus.is_focused(window);
        let maximize = self.expandable.then(|| {
            let open = set_expanded.clone();
            let label = format!("{} {}", self.expand_label, self.label);
            ChartAction::new(id("maximize".into()), IconName::Maximize, self.expand_label.clone(), label)
                .floating(floating)
                .attended(attended)
                .render(a, window, cx, move |window, cx| open(true, window, cx))
        });
        // A chart around this one keeps its data button at the end of the same row.
        let reserved = if self.cornered { corner(a) } else { px(0.) };

        let ring = a.workspace_colors().focus.gpui();
        let plot = |detail: bool, focus: &FocusHandle| -> AnyElement {
            let prefix = if detail { "detail-" } else { "" };
            let fills = detail || grows;
            let bounds = Rc::new(Cell::new(Bounds::<Pixels>::default()));
            let paint = drawing.clone();
            let measured = bounds.clone();
            let width_state = (self.layout == ChartLayout::Auto && !detail).then(|| local.clone());
            // The legend says what a square stands for, which follows the plot's height.
            let counted = fills && model.layers.iter().any(|layer| layer.kind == LayerKind::Squares);
            let height_state = counted.then(|| local.clone());
            div()
                .id(id(format!("{prefix}plot")))
                .test_support()
                .relative()
                .overflow_hidden()
                .w_full()
                .flex_none()
                .when(fills, |plot| plot.flex_1().min_h(height))
                .when(!fills, |plot| plot.h(height))
                .child(
                    canvas(
                        move |now, _, cx| {
                            measured.set(now);
                            let narrow = now.size.width < px(WIDE_CHART);
                            if let Some(local) = width_state.filter(|local| local.read(cx).narrow != narrow) {
                                cx.defer(move |cx| {
                                    local.update(cx, |state, cx| {
                                        state.narrow = narrow;
                                        cx.notify();
                                    })
                                });
                            }
                            let (view, tall) = (usize::from(detail), Some(now.size.height.as_f32()));
                            if let Some(local) = height_state.filter(|local| local.read(cx).tall[view] != tall) {
                                cx.defer(move |cx| {
                                    local.update(cx, |state, cx| {
                                        state.tall[view] = tall;
                                        cx.notify();
                                    })
                                });
                            }
                        },
                        move |bounds, (), window, _| paint.paint(bounds, window),
                    )
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full(),
                )
                // A wrapper's few categories each answer for their reading.
                .children(self.announced.iter().enumerate().map(|(index, reading)| {
                    div()
                        .id(("category", index))
                        .test_support()
                        .role(Role::Group)
                        .aria_label(reading.clone())
                        .absolute()
                        .size_0()
                }))
                .children(empty.map(|text| {
                    a.text(TextRole::Caption)
                        .absolute()
                        .inset_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .p(s.inset_sm())
                        .text_color(palette.muted.gpui())
                        .child(text)
                }))
                .when(self.interactive, |plot| {
                    let count = model.samples.len();
                    plot.role(Role::Slider)
                        .aria_label(format!("Explore {}", self.label))
                        .aria_value(announcement.clone())
                        .aria_numeric_value(index as f64)
                        .aria_min_numeric_value(0.)
                        .aria_max_numeric_value(count.saturating_sub(1) as f64)
                        .aria_numeric_value_step(1.)
                        .when(!model.references.is_empty(), |plot| {
                            let names: Vec<&str> = model.references.iter().map(|reference| reference.label.as_ref()).collect();
                            plot.aria_description(format!("References: {}", names.join(", ")))
                        })
                        .when(count > 0, |plot| plot.track_focus(focus))
                        // `ChartHoverTooltip`: the inspected sample's readings beside the pointer.
                        .children(
                            hover
                                .filter(|at| empty.is_none() && !readings.is_empty() && (!at.keyboard || focus.is_focused(window)))
                                .filter(|_| detail == (self.expandable && expanded))
                                // An overlay readout holds the same values in the plot's corner.
                                .filter(|_| self.readout != ChartReadout::Overlay)
                                .map(|at| {
                                    let lines = model.tooltip(&hidden, index).into_iter().map(|line| {
                                        let row = VizTooltipRow::new(line.label, line.value);
                                        match line.paint {
                                            Some(paint) => row.swatch(paint),
                                            None => row,
                                        }
                                    });
                                    VizTooltip::new(a, id(format!("{prefix}tooltip")))
                                        .sample(sample.clone(), lines.collect(), model.layers.len() == 1)
                                        .anchor(at.x as f64, at.y as f64, at.width as f64, at.height as f64)
                                }),
                        )
                        .map(|plot| inspect.bind(plot, &drawing, bounds.clone()))
                })
                .when(crate::base::focus::keyboard_focused(focus, window), |plot| {
                    // The web's inset outline, over the drawing.
                    plot.child(div().absolute().inset_0().border_2().border_color(ring))
                })
                .into_any_element()
        };

        let legend = |detail: bool| {
            let prefix = if detail { "detail-" } else { "" };
            let hover_bg = palette.hover.gpui();
            let (width, line) = (s.inset_sm(), a.text_size(TextRole::Caption));
            let fills = detail || grows;
            let tall = tall[usize::from(detail)].filter(|_| fills).unwrap_or(height.as_f32()).floor();
            slots
                .legend
                .apply(div(), a)
                .id(id(format!("{prefix}legend")))
                .test_support()
                .role(Role::Group)
                .aria_label(format!("{} series", self.label))
                .children(model.layers.iter().map(|layer| {
                    let shown = !hidden.contains(&layer.id);
                    let (toggle, series) = (toggle.clone(), layer.id.clone());
                    let name = model.legend_label(layer, tall, &hidden);
                    slots
                        .legend_item
                        .apply(div(), a)
                        .max_w_full()
                        .id(id(format!("{prefix}series-{}", layer.id)))
                        .test_support()
                        .role(Role::Button)
                        .aria_label(name.clone())
                        .aria_toggled(if shown { Toggled::True } else { Toggled::False })
                        .focusable()
                        .tab_index(0)
                        .map(|item| crate::base::focus::keyboard_ring(item, ring))
                        .cursor_pointer()
                        .text_color(if shown { palette.ink.gpui() } else { palette.muted.gpui() })
                        .hover(move |style| style.bg(hover_bg))
                        .on_click(move |_, window, cx| toggle(&series, window, cx))
                        .child(
                            slots
                                .swatch
                                .apply(div(), a)
                                .relative()
                                .w(width)
                                .h(line)
                                .child(glyph(layer.kind, layer.dash, layer.paint.gpui(), width, line)),
                        )
                        .child(name)
                }))
        };
        let toolbar = |detail: bool, maximize: Option<gpui_kit::Div>| {
            (!floating).then(|| {
                slots
                    .toolbar
                    .apply(div(), a)
                    .gap_y(s.gap_sm())
                    .when(self.legend, |bar| bar.child(legend(detail)))
                    .child(slots.axes.apply(div(), a).when(!axis_key.is_empty(), |key| key.child(axis_key.clone())))
                    .when(!detail, |bar| {
                        bar.child(div().ml_auto().flex_none().flex().items_center().pr(reserved).children(maximize))
                    })
            })
        };

        let overlay = self.readout == ChartReadout::Overlay;
        let inspecting = over || cursor.is_some() || inline_focus.is_focused(window) || detail_focus.is_focused(window);
        let readout = || {
            let shown = self.interactive && (overlay && inspecting || self.readout == ChartReadout::Inline);
            shown.then(|| {
                let strong = HighlightStyle {
                    font_weight: Some(gpui_kit::FontWeight::MEDIUM),
                    color: Some(palette.ink.gpui()),
                    ..Default::default()
                };
                slots
                    .readout
                    .apply(div(), a)
                    .gap_y(s.gap_sm())
                    .when(overlay, |readout| over_plot(a, readout))
                    .child(sample.clone())
                    .children(readings.iter().map(|(label, value, _)| {
                        // One line, as the web's span: the series name, a space, the strong reading.
                        let text = format!("{label} {value}");
                        let range = label.len() + 1..text.len();
                        StyledText::new(SharedString::from(text)).with_highlights([(range, strong)])
                    }))
            })
        };
        let panel = |detail: bool, focus: &FocusHandle, maximize: Option<gpui_kit::Div>| {
            let fills = detail || grows;
            let (in_row, over) = if floating { (None, maximize) } else { (maximize, None) };
            slots
                .panel
                .apply(div(), a)
                .relative()
                .when(fills, |panel| panel.flex_1())
                .children(toolbar(detail, in_row))
                .child(
                    div()
                        .relative()
                        .flex()
                        .flex_col()
                        .min_h_0()
                        .when(fills, |body| body.flex_1())
                        .child(plot(detail, focus))
                        .children(readout()),
                )
                .children(over.map(|action| div().absolute().top_0().right(reserved).child(action)))
        };

        let enter = local.clone();
        let detail = (self.expandable && expanded).then(|| {
            let close = set_expanded.clone();
            Dialog::new(a, id("detail".into()), self.label.clone())
                .size(DialogSize::Wide)
                .open(true)
                .on_open_change(move |open, window, cx| close(*open, window, cx))
                .content(
                    div()
                        .flex()
                        .flex_col()
                        .min_w_0()
                        .h(s.control_height_md() * 14.)
                        .child(panel(true, &detail_focus, None)),
                )
        });
        let root = root.child(
            panel(false, &inline_focus, maximize)
                .id(id("panel".into()))
                .when(!self.embedded, |panel| panel.group(CHART))
                .when(overlay, |panel| {
                    panel.on_hover(move |over, _, cx| {
                        enter.update(cx, |state, cx| {
                            state.over = *over;
                            cx.notify();
                        })
                    })
                }),
        );
        let root = root.children(detail);
        if self.embedded {
            return root.into_any_element();
        }
        root.id(self.id.clone()).test_support().role(Role::Group).aria_label(self.label.clone()).into_any_element()
    }
}

/// Moves the inspected sample, for the pointer and the keyboard.
#[derive(Clone)]
struct Inspect {
    local: Entity<Local>,
    controlled: Option<Option<f64>>,
    change: Option<ActiveChange>,
}

impl Inspect {
    /// The cursor now: several keys can arrive before the next frame.
    fn active(&self, cx: &App) -> Option<f64> {
        self.controlled.unwrap_or_else(|| self.local.read(cx).active)
    }

    fn set(&self, next: Option<f64>, window: &mut Window, cx: &mut App) {
        if self.active(cx) == next {
            return;
        }
        if self.controlled.is_none() {
            self.local.update(cx, |state, cx| {
                state.active = next;
                cx.notify();
            });
        }
        if let Some(change) = &self.change {
            change(next, window, cx);
        }
    }

    fn hover(&self, hover: Option<Hover>, cx: &mut App) {
        self.local.update(cx, |state, cx| {
            if state.hover != hover {
                state.hover = hover;
                cx.notify();
            }
        });
    }

    fn bind<E: StatefulInteractiveElement>(&self, plot: E, drawing: &Drawing, bounds: Rc<Cell<Bounds<Pixels>>>) -> E {
        let (leave, pointer, keys) = (self.clone(), self.clone(), self.clone());
        let drawing = drawing.clone();
        let (model, placed, shown) = (drawing.model.clone(), drawing.clone(), bounds.clone());
        plot.on_hover(move |over, _, cx| {
            if !*over {
                leave.hover(None, cx);
            }
        })
        .on_mouse_move(move |event, window, cx| {
            let bounds = bounds.get();
            let at = event.position - bounds.origin;
            let (x, y) = (at.x.as_f32(), at.y.as_f32());
            if let Some(key) = drawing.model.key_at(&drawing.layout(bounds), x, y) {
                let (width, height) = (bounds.size.width.as_f32(), bounds.size.height.as_f32());
                pointer.hover(Some(Hover { x, y, width, height, keyboard: false }), cx);
                pointer.set(Some(key), window, cx);
            }
        })
        .on_key_down(move |event, window, cx| {
            let last = model.samples.len().saturating_sub(1);
            if model.samples.is_empty() || event.keystroke.modifiers.modified() {
                return;
            }
            let index = model.index(keys.active(cx));
            let next = match event.keystroke.key.as_str() {
                // Escape clears the cursor, and closes an expanded view only without one.
                "escape" if keys.active(cx).is_some() => {
                    keys.hover(None, cx);
                    keys.set(None, window, cx);
                    cx.stop_propagation();
                    return;
                }
                "home" => 0,
                "end" => last,
                "right" | "up" => (index + 1).min(last),
                "left" | "down" => index.saturating_sub(1),
                _ => return,
            };
            let key = model.samples[next].0;
            // The readings stand at the sample the keyboard chose, as they follow the pointer.
            let bounds = shown.get();
            let layout = placed.layout(bounds);
            let at = model.sample_at(&layout, key);
            let (x, y) = if model.options.horizontal { (layout.left, layout.top + at) } else { (layout.left + at, layout.top) };
            let (width, height) = (bounds.size.width.as_f32(), bounds.size.height.as_f32());
            keys.hover(Some(Hover { x, y, width, height, keyboard: true }), cx);
            keys.set(Some(key), window, cx);
            cx.stop_propagation();
        })
    }
}
