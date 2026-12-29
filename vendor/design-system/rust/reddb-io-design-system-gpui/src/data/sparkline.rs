//! The web's Sparkline (`kits/data/src/Sparkline.svelte`), from its Component Spec
//! (sparkline.spec.json): an axis-free line, area or column trend inside the figure's
//! composition inset, with the web's dashed reference line, latest-observation dot,
//! and the crosshair, dot and reading under the pointer.
use super::charts::time_axes::time_sample;
use super::plot::{ChartCurve, Marks, Range, Trace, drawing, empty, format_chart_number};
use super::viz_sync::{Linked, VizSyncStore};
use super::{VizTooltip, VizTooltipRow};
use crate::specs::sparkline as spec;
use crate::{Appearance, Color, SeriesRole, ShadowStep};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    App, Bounds, ElementId, Entity, InteractiveElement as _, IntoElement, ParentElement as _, Pixels,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _,
    Window, canvas, div, fill,
    point, px, relative, size,
};
use std::{cell::Cell, rc::Rc};

/// A Sparkline's size, from its Spec: the drawing's height in md control rows of the
/// current Density. `Xs` one, for a table cell; `Sm` one and a quarter; `Md` (default)
/// one and a half; `Lg` two; `Xl` three.
pub type SparklineSize = spec::Size;

/// The web's `SPARKLINE_ROWS`.
fn rows(size: SparklineSize) -> f32 {
    match size {
        SparklineSize::Xs => 1.,
        SparklineSize::Sm => 1.25,
        SparklineSize::Md => 1.5,
        SparklineSize::Lg => 2.,
        SparklineSize::Xl => 3.,
    }
}

/// The marks' inset from the drawing's edges, the web's `pad`.
const PAD: f32 = 2.;

/// The trend marks used by a Sparkline.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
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
    size: Option<SparklineSize>,
    /// The rows a tile that gives the trend a line of its own asks for; `size` goes over it.
    tile: Option<f32>,
    /// The mark a toned card draws its trend in, over the series.
    mark: Option<Color>,
    height: Option<Pixels>,
    width: Option<Pixels>,
    stroke_width: Pixels,
    series: SeriesRole,
    variant: SparklineVariant,
    curve: ChartCurve,
    inset: bool,
    show_endpoints: bool,
    reference_value: Option<f64>,
    timestamps: Vec<i64>,
    format_time: Option<Rc<dyn Fn(i64) -> SharedString>>,
    store: Option<Entity<VizSyncStore>>,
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
            values: values.into_iter().map(|value| finite(value.into())).collect(),
            size: None,
            tile: None,
            mark: None,
            height: None,
            width: None,
            stroke_width: px(2.),
            series: SeriesRole::One,
            variant: SparklineVariant::Line,
            curve: ChartCurve::default(),
            inset: true,
            show_endpoints: false,
            reference_value: None,
            timestamps: Vec::new(),
            format_time: None,
            store: None,
        }
    }

    /// Drops the figure's own inset, for a host that already pads its content, such as a
    /// KpiCard, a VizFrame or a dense DashboardGrid. The web's `--reddb-composition-inset: 0px`.
    pub fn bare(mut self) -> Self {
        self.inset = false;
        self
    }

    /// The drawing's height in md control rows, from the Spec; one and a half by default.
    pub fn size(mut self, size: SparklineSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Draws the trend in the mark of the card that holds it: the web's
    /// `--reddb-composition-accent`.
    pub(super) fn mark(mut self, mark: Color) -> Self {
        self.mark = Some(mark);
        self
    }

    /// The drawing's height in md control rows in a tile that gives it a line of its own, unless
    /// the application chose a size: the web's `SPARKLINE_TILE_CONTEXT`.
    pub(super) fn tile(mut self, rows: f32) -> Self {
        self.tile = Some(rows);
        self
    }

    /// A fixed drawing height, over `size`.
    pub fn height(mut self, height: Pixels) -> Self {
        self.height = positive(height);
        self
    }

    /// A fixed drawing width; omitted, the trend fills its container.
    pub fn width(mut self, width: Pixels) -> Self {
        self.width = positive(width);
        self
    }

    /// The line's and the area outline's width; 2px by default.
    pub fn stroke_width(mut self, width: Pixels) -> Self {
        if let Some(width) = positive(width) {
            self.stroke_width = width;
        }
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

    /// When each value was taken, in milliseconds since the epoch and in the order of the
    /// values. With them the tooltip names the time instead of the position.
    pub fn timestamps(mut self, timestamps: impl IntoIterator<Item = i64>) -> Self {
        self.timestamps = timestamps.into_iter().collect();
        self
    }

    /// Writes a value's time in the tooltip, as `Dec 9` for daily values: the web's `formatX`.
    /// It reads [`timestamps`](Self::timestamps); omitted, the exact UTC time.
    pub fn format_time(mut self, format: impl Fn(i64) -> SharedString + 'static) -> Self {
        self.format_time = Some(Rc::new(format));
        self
    }

    /// Shares the inspected moment with the other charts of a group: its time with
    /// [`timestamps`](Self::timestamps), its position without. Give each chart its own id.
    pub fn linked(mut self, store: &Entity<VizSyncStore>) -> Self {
        self.store = Some(store.clone());
        self
    }

    /// The observation at `index` by its time, or by its position without one.
    fn place(&self, index: usize) -> SharedString {
        match (self.timestamps.get(index), &self.format_time) {
            (Some(&time), Some(format)) => format(time),
            (Some(&time), None) => time_sample(time),
            (None, _) => format!("#{}", index + 1).into(),
        }
    }

    /// Marks the latest observation with a resting dot, as the web's `showEndpoints`.
    pub fn show_endpoints(mut self, show: bool) -> Self {
        self.show_endpoints = show;
        self
    }

    /// Draws a dashed horizontal reference line at a value, such as a target or a mean.
    pub fn reference_value(mut self, value: f64) -> Self {
        self.reference_value = value.is_finite().then_some(value);
        self
    }
}

/// The values the drawing runs between, for the trend and every mark over it: the web's
/// `sparklineDomain`. A flat line runs through the middle; areas and columns stand on zero, so a
/// run of zeros lies on the floor.
fn domain(readings: Range, variant: SparklineVariant) -> Range {
    let line = variant == SparklineVariant::Line;
    let range = if line { readings } else { readings.include_zero() };
    if range.min < range.max {
        range
    } else if line {
        Range { min: range.min - 1., max: range.max + 1. }
    } else {
        Range { min: range.min, max: range.min + 1. }
    }
}

/// A value's y in a drawing `height` tall, kept `PAD` inside its edges.
fn value_y(bounds: Range, value: f64, height: f32) -> f32 {
    let fraction = (value - bounds.min) / (bounds.max - bounds.min).max(1e-9);
    let y = height - PAD - fraction as f32 * (height - PAD * 2.).max(1.);
    y.min(height - PAD).max(PAD)
}

/// The observation at `index`'s x in a drawing `width` wide.
fn index_x(index: usize, count: usize, width: f32) -> f32 {
    let fraction = if count == 1 { 0.5 } else { index as f32 / (count - 1) as f32 };
    PAD + fraction * (width - PAD * 2.).max(1.)
}

impl RenderOnce for Sparkline {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let height = self
            .height
            .unwrap_or_else(|| {
                let count = self.size.map(rows).or(self.tile).unwrap_or(rows(SparklineSize::default()));
                (a.spatial().control_height_md() * count).round()
            });
        let inset = if self.inset { a.spatial().inset_sm() } else { px(0.) };
        let readings = Range::from_values(self.values.iter().copied().flatten());
        let trend = div()
            .id(self.id.clone())
            .test_support()
            .role(Role::Image)
            .aria_label(self.label.clone())
            .aria_description(readings.map_or_else(|| "No samples".to_owned(), Range::summary))
            .relative()
            .min_w_0()
            .p(inset)
            .map(|trend| match self.width {
                Some(width) => trend.w(width + inset * 2.).max_w_full(),
                None => trend.w_full(),
            });
        let Some(readings) = readings else {
            return trend.child(empty(a).h(height));
        };
        let paint = self.mark.unwrap_or_else(|| a.series_color(self.series));
        let color = paint.gpui();
        let range = domain(readings, self.variant);
        let count = self.values.len();
        let marks = match self.variant {
            // The web's columns: 0.72 of a slot, inset 2px like the line.
            SparklineVariant::Bar => Marks::Bars {
                width: 0.72,
                inset: true,
                values: self
                    .values
                    .iter()
                    .map(|value| value.map(|value| range.fraction(value)))
                    .collect(),
                baseline: range.fraction(0.),
                color,
            },
            SparklineVariant::Line | SparklineVariant::Area => {
                let last = count.saturating_sub(1);
                let points = self
                    .values
                    .iter()
                    .enumerate()
                    .map(|(index, value)| {
                        let x = if last == 0 { 0.5 } else { index as f32 / last as f32 };
                        value.map(|value| (x, range.fraction(value)))
                    })
                    .collect();
                Marks::Traces {
                    traces: vec![Trace {
                        color,
                        points,
                        shape: None,
                        dashed: false,
                        stroke: self.stroke_width,
                    }],
                    curve: self.curve,
                    area_baseline: matches!(self.variant, SparklineVariant::Area)
                        .then(|| range.fraction(0.)),
                    area_opacity: 0.25,
                }
            }
        };

        // The observation under the pointer, with the drawing's width when it was read.
        let hover = window.use_keyed_state((self.id.clone(), "sparkline-hover"), cx, |_, _| {
            None::<(usize, f32)>
        });
        let hovered = (*hover.read(cx)).filter(|&(index, _)| index < count);
        // The observation this trend points at: its own pointer's, or its group's.
        let link = Linked::new(self.store.as_ref(), &self.id, &self.timestamps);
        let active = hovered.map(|(index, _)| index).or_else(|| link.as_ref()?.index(count, cx));
        let scale = range;
        let h = height.as_f32();
        let canvas_color = a.palette().canvas.gpui();
        let reference = self.reference_value.map(|value| value_y(scale, value, h));
        let latest = self
            .show_endpoints
            .then(|| self.values.last().copied().flatten())
            .flatten()
            .filter(|_| active.is_none())
            .map(|value| value_y(scale, value, h));
        let resting = active.and_then(|index| Some((index, value_y(scale, self.values[index]?, h))));
        let pointed = hovered.map(|(index, width)| {
            let value = self.values[index];
            (index, value, index_x(index, count, width), value.map(|value| value_y(scale, value, h)), width)
        });

        let drawn = Rc::new(Cell::new(Bounds::<Pixels>::default()));
        let measure = drawn.clone();
        let rule = a.palette().muted.gpui().opacity(0.6);
        let crosshair = a.palette().ink.gpui().opacity(0.3);
        let overlay = canvas(
            |_, _, _| (),
            move |bounds, (), window, _| {
                measure.set(bounds);
                // `border-t border-dashed`, as Chrome dashes a 1px edge.
                if let Some(y) = reference {
                    let top = bounds.top() + px(y);
                    let left = bounds.left().as_f32();
                    let (count, gap) = dash_gap(bounds.size.width.as_f32());
                    for index in 0..count {
                        let start = left + index as f32 * (DASH + gap);
                        paint_span(window, start, start + DASH, top, rule);
                    }
                }
                if let Some(index) = active {
                    let left = bounds.left() + px(index_x(index, count, bounds.size.width.as_f32()));
                    window.paint_quad(fill(
                        Bounds::new(point(left, bounds.top()), size(px(1.), bounds.size.height)),
                        crosshair,
                    ));
                }
            },
        )
        .absolute()
        .inset_0();
        // A round mark over the trend: `size` across, its `ring` in the canvas colour.
        let dot = |y: f32, across: f32, ring: f32| {
            div()
                .absolute()
                .top(px(y - across / 2.))
                .size(px(across))
                .rounded_full()
                .border(px(ring))
                .border_color(canvas_color)
                .bg(color)
        };

        let leave = hover.clone();
        let track = hover.clone();
        let (left_link, moved_link) = (link.clone(), link);
        // A tile's own label names the trend already, so its reading keeps the place and the value.
        let tooltip_label = if self.tile.is_some() { String::new() } else { format!("{} ", self.label) };
        let first = self.values.first().copied().flatten();
        let drawing_box = div()
            .relative()
            .h(height)
            .map(|drawing| match self.width {
                Some(width) => drawing.w(width).max_w_full(),
                None => drawing.w_full(),
            })
            .child(drawing(a, false, marks).size_full())
            .child(overlay)
            .children(latest.map(|y| {
                // `right` places it `PAD` in from the drawing's end before its width is known.
                dot(y, 8., 1.).right(px(PAD - 4.))
            }))
            .children(resting.map(|(index, y)| {
                let share = if count == 1 { 0.5 } else { index as f32 / (count - 1) as f32 };
                let track = div().absolute().inset_0().left(px(PAD)).right(px(PAD));
                track.child(dot(y, 10., 2.).left(relative(share)).ml(px(-5.)).shadow(a.shadow(ShadowStep::Sm)))
            }));
        trend
            .child(drawing_box)
            // `ChartHoverTooltip`: the observation, its value and its change from the first.
            .children(pointed.map(|(index, value, x, y, width)| {
                let reading = value.map(format_chart_number).unwrap_or_default();
                let mut row = VizTooltipRow::new(format!("{tooltip_label}{}", self.place(index)), reading).swatch(paint);
                if let (Some(first), Some(value)) = (first, value)
                    && first != 0.
                    && index > 0
                {
                    let delta = (value - first) / first.abs() * 100.;
                    row = row.detail(format!("{}{delta:.1}%", if delta >= 0. { "+" } else { "" }));
                }
                VizTooltip::new(a, (self.id.clone(), "tooltip"))
                    .rows([row])
                    .anchor(x as f64, y.unwrap_or(0.) as f64, width as f64, h as f64)
            }))
            .on_hover(move |over, _, cx| {
                if !*over {
                    if let Some(link) = &left_link {
                        link.share(None, cx);
                    }
                    leave.update(cx, |state, cx| {
                        *state = None;
                        cx.notify();
                    });
                }
            })
            // The web reads the pointer across the whole figure, inset included.
            .on_mouse_move(move |event, _, cx| {
                if count == 0 {
                    return;
                }
                let bounds = drawn.get();
                let left = bounds.left() - inset;
                let across = (bounds.size.width + inset * 2.).as_f32().max(1.);
                let fraction = ((event.position.x - left).as_f32() / across).clamp(0., 1.);
                let index = if count == 1 { 0 } else { (fraction * (count - 1) as f32).round() as usize };
                let next = Some((index, bounds.size.width.as_f32()));
                if let Some(link) = &moved_link {
                    link.share(Some(index), cx);
                }
                track.update(cx, |state, cx| {
                    if *state != next {
                        *state = next;
                        cx.notify();
                    }
                });
            })
    }
}

/// A 1px dashed edge's dash, and the gap Chrome starts from: `StrokeData`'s ratios
/// for a thin dashed stroke.
const DASH: f32 = 3.;
const GAP: f32 = 2.;

/// Chrome's `SelectBestDashGap` for an open edge `length` long: the dash count whose
/// gap, stretched or squeezed so the edge starts and ends on a dash, is nearest `GAP`.
fn dash_gap(length: f32) -> (usize, f32) {
    if length <= DASH * 2. {
        return (1, 0.);
    }
    let fewer = ((length + GAP) / (DASH + GAP)).floor();
    let more = fewer + 1.;
    let fewer_gap = (length - fewer * DASH) / (fewer - 1.).max(1.);
    let more_gap = (length - more * DASH) / (more - 1.);
    if more_gap <= 0. || (fewer_gap - GAP).abs() < (more_gap - GAP).abs() {
        (fewer as usize, fewer_gap)
    } else {
        (more as usize, more_gap)
    }
}

/// A 1px-tall span from `start` to `end`, its partly covered end pixels drawn at the
/// share they cover, as Chrome antialiases a dash that does not start on a pixel.
fn paint_span(window: &mut Window, start: f32, end: f32, top: Pixels, color: gpui_kit::Hsla) {
    let scale = window.scale_factor();
    let (start, end) = (start * scale, end * scale);
    let mut quad = |from: f32, to: f32, cover: f32| {
        if to > from && cover > 0. {
            window.paint_quad(fill(
                Bounds::new(point(px(from / scale), top), size(px((to - from) / scale), px(1.))),
                color.opacity(cover.min(1.)),
            ));
        }
    };
    let (inner_start, inner_end) = (start.ceil(), end.floor());
    if inner_start > inner_end {
        // Within one pixel.
        quad(start.floor(), start.floor() + 1., end - start);
        return;
    }
    quad(start.floor(), inner_start, inner_start - start);
    quad(inner_start, inner_end, 1.);
    quad(inner_end, inner_end + 1., end - inner_end);
}

fn finite(value: Option<f64>) -> Option<f64> {
    value.filter(|value| value.is_finite())
}

fn positive(length: Pixels) -> Option<Pixels> {
    (length.as_f32().is_finite() && length.as_f32() > 0.).then_some(length)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Scheme;
    use gpui_kit::{HeadlessAppContext, platform};

    /// The web's tooltip place: the application's time, the exact one, then the position.
    #[test]
    fn a_value_is_named_by_its_time_when_it_has_one() {
        let mut app = HeadlessAppContext::with_asset_source(platform::current_platform(true).text_system(), std::sync::Arc::new(crate::Assets));
        app.update(|cx| {
            let a = Appearance::initialize(cx, Scheme::Dark);
            let trend = || Sparkline::new(&a, "load", "Load", [1., 2., 3.]);
            assert_eq!(trend().place(1), "#2");
            let timed = || trend().timestamps([1_767_225_600_000, 1_767_312_000_000]);
            assert_eq!(timed().place(1), "2026-01-02 00:00:00 UTC");
            assert_eq!(timed().format_time(|_| "Jan 2".into()).place(1), "Jan 2");
            assert_eq!(timed().place(2), "#3", "a value without a time keeps its position");
        });
    }
}
