//! PercentileFan: the median and the bands up to p99 of one distribution, the web's
//! `PercentileFan.svelte`.
use super::chart_paint::{Anchor, paint_rule, paint_text};
use super::chart_scale::chart_ticks;
use super::charts::time_axes::{axis_label_width, value_axis_gutter};
use super::dense_frame::{DenseChartSize, FAN_DEFAULT_ROWS, FAN_ROWS, Format, Pointer, formatter, paint_dot, reading_card};
use super::viz_sync::{Linked, VizSyncStore};
use super::{VizTooltip, VizTooltipRow};
use crate::viz_core::{CompactUnit, Domain, finite_domain, project};
use crate::{Appearance, Color, SeriesRole, TextRole};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    App, Bounds, ElementId, Entity, InteractiveElement as _, IntoElement, ParentElement as _, PathBuilder, Pixels, Point,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window, canvas, div, font, point, px,
};
use std::cell::Cell;
use std::rc::Rc;

/// The room under the plot for one line of labels, the web's `CATEGORY_AXIS_GUTTER_PX`.
const LABEL_GUTTER: f32 = 28.;
/// The plot height a value tick asks for.
const TICK_ROOM: f32 = 30.;
/// Half the width of the column a lone sample draws.
const SINGLE_SAMPLE_HALF: f32 = 12.;
/// The bands from p99 down to the axis: how strong each one is, and how the legend shows it.
const BANDS: [f32; 3] = [0.14, 0.26, 0.40];

#[derive(Clone, Copy, Debug)]
pub struct PercentilePoint {
    pub x: f64,
    pub p50: f64,
    pub p90: f64,
    pub p95: f64,
    pub p99: f64,
}

/// `buildPercentileFanGeometry`, before the width is known: what the height decides.
#[derive(Clone, Debug, PartialEq)]
struct Fan {
    left: f32,
    right: f32,
    top: f32,
    bottom: f32,
    domain: Domain,
    ticks: Vec<f64>,
    /// Each sample's place across the plot, from zero to one.
    across: Vec<f32>,
}

impl Fan {
    fn new(data: &[PercentilePoint], height: f32, axes: bool, named: bool, format: &Format) -> Self {
        let values: Vec<f64> = data.iter().flat_map(|point| [point.p50, point.p90, point.p95, point.p99]).collect();
        let raw = finite_domain(&values, None);
        let max = raw.max * 1.08;
        let domain = Domain { min: raw.min.min(0.), max: if max == 0. { 1. } else { max } };
        // A fan without axes still holds its marks: a dot of the reading is 4px from its centre.
        let top = if axes { 10. } else { 4. };
        let bottom = if axes && named { LABEL_GUTTER } else if axes { 8. } else { 4. };
        let ticks = if axes {
            let room = ((height - top - bottom) / TICK_ROOM).floor().clamp(1., 5.);
            chart_ticks((domain.min, domain.max), room as f64, Some(&|value| format(value)))
        } else {
            Vec::new()
        };
        let labels: Vec<SharedString> = ticks.iter().map(|value| format(*value)).collect();
        let xs: Vec<f64> = data.iter().map(|point| point.x).collect();
        let span = finite_domain(&xs, None);
        Self {
            left: if axes { value_axis_gutter(&labels) } else { 4. },
            right: if axes { 14. } else { 4. },
            top,
            bottom,
            domain,
            ticks,
            across: xs.into_iter().map(|x| project(x, span, 0., 1.) as f32).collect(),
        }
    }

    fn x(&self, index: usize, width: f32) -> f32 {
        self.left + self.across[index] * (width - self.right - self.left).max(1.)
    }

    fn y(&self, value: f64, height: f32) -> f32 {
        project(value, self.domain, (height - self.bottom).max(self.top + 1.) as f64, self.top as f64) as f32
    }

    /// The sample nearest a point `x` across the drawing.
    fn nearest(&self, x: f32, width: f32) -> Option<usize> {
        let away = |index: &usize| (self.x(*index, width) - x).abs();
        (0..self.across.len()).min_by(|a, b| away(a).total_cmp(&away(b)))
    }

    /// `sampleTicks`: every n-th sample's label, so no two touch; the ones at the ends stay inside
    /// the drawing.
    fn sample_ticks(&self, labels: &[SharedString], width: f32) -> Vec<(usize, f32, Anchor)> {
        let count = labels.len().min(self.across.len());
        let Some(last) = count.checked_sub(1) else { return Vec::new() };
        let room = axis_label_width(labels) + 16.;
        let span = (self.x(last, width) - self.x(0, width)).max(1.);
        let step = ((room * last as f32 / span).ceil() as usize).max(1);
        let mut taken = f32::NEG_INFINITY;
        (0..count)
            .step_by(step)
            .filter(|index| !labels[*index].is_empty())
            .filter_map(|index| {
                let x = self.x(index, width);
                let length = axis_label_width(&labels[index..=index]);
                let (anchor, start) = if x - length / 2. < 0. {
                    (Anchor::Start, x)
                } else if x + length / 2. > width {
                    (Anchor::End, x - length)
                } else {
                    (Anchor::Middle, x - length / 2.)
                };
                if start < taken {
                    return None;
                }
                taken = start + length + 8.;
                Some((index, x, anchor))
            })
            .collect()
    }
}

/// A band between two edges, each from left to right.
fn band(upper: &[Point<Pixels>], lower: &[Point<Pixels>]) -> Option<gpui_kit::Path> {
    let (first, rest) = upper.split_first()?;
    let mut path = PathBuilder::fill();
    path.move_to(*first);
    rest.iter().chain(lower.iter().rev()).for_each(|corner| path.line_to(*corner));
    path.close();
    path.build().ok()
}

/// The spread of a latency over time: the median as a line, and what is over it up to p90, p95
/// and p99 as bands that fade.
#[derive(IntoElement)]
pub struct PercentileFan {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    data: Vec<PercentilePoint>,
    labels: Vec<SharedString>,
    color: Option<Color>,
    unit: CompactUnit,
    format: Option<Format>,
    size: Option<DenseChartSize>,
    height: Option<Pixels>,
    store: Option<Entity<VizSyncStore>>,
}

impl PercentileFan {
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>, data: Vec<PercentilePoint>) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: "Latency percentiles".into(),
            data,
            labels: Vec::new(),
            color: None,
            unit: CompactUnit::DurationMs,
            format: None,
            size: None,
            height: None,
            store: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// What each sample is called, such as its time: under the plot and in the reading. Its
    /// position without one.
    pub fn labels(mut self, labels: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.labels = labels.into_iter().map(Into::into).collect();
        self
    }

    /// The fan's colour. The first Series Role without one.
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    pub fn unit(mut self, unit: CompactUnit) -> Self {
        self.unit = unit;
        self
    }

    /// Writes the values your way, in place of the `unit`.
    pub fn format(mut self, format: impl Fn(f64) -> SharedString + 'static) -> Self {
        self.format = Some(Rc::new(format));
        self
    }

    /// The plot's height in md control rows, relative to Density: `Xs` two rows, the fan alone,
    /// `Sm` three, `Md` six, `Lg` ten, `Xl` fourteen. Omitted, eight.
    pub fn size(mut self, size: DenseChartSize) -> Self {
        self.size = Some(size);
        self
    }

    /// The plot's height, in place of the size.
    pub fn height(mut self, height: Pixels) -> Self {
        self.height = Some(height);
        self
    }

    /// Shares the inspected sample's `x` with the other charts of a group, and reads theirs. Give
    /// each chart its own id.
    pub fn linked(mut self, store: &Entity<VizSyncStore>) -> Self {
        self.store = Some(store.clone());
        self
    }
}

impl RenderOnce for PercentileFan {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let s = a.spatial();
        let p = a.palette();
        let format = formatter(self.format.clone(), self.unit);
        let bare = self.size == Some(DenseChartSize::Xs) && self.height.is_none();
        let rows = self.size.map_or(FAN_DEFAULT_ROWS, |size| size.of(FAN_ROWS));
        let height = self.height.unwrap_or_else(|| s.control_height_md() * rows);
        // Over the window the plot takes what its legend leaves.
        let legend = if bare { px(0.) } else { a.text_line_height(TextRole::Caption) + s.gap_md() };
        let height = super::room::offered().map_or(height, |room| height.max(room - legend));
        let paint = self.color.unwrap_or_else(|| a.series_color(SeriesRole::One));
        let named = self.labels.iter().any(|label| !label.is_empty());
        let fan = Rc::new(Fan::new(&self.data, height.as_f32(), !bare, named, &format));
        let link = Linked::new(self.store.as_ref(), &self.id, &[]);
        let places: Rc<[f64]> = self.data.iter().map(|sample| sample.x).collect();
        let pointer = Pointer::<usize>::new(&self.id, window, cx).shared(link.clone().map(|link| {
            let places = places.clone();
            move |at: Option<&usize>, cx: &mut App| link.share_time(at.and_then(|at| places.get(*at).copied()), cx)
        }));
        let reading = pointer.read(cx);
        let read = reading.as_ref().map(|(index, ..)| *index).filter(|index| *index < places.len()).or_else(|| {
            let time = link.as_ref()?.time(cx)?;
            let away = |index: &usize| (places[*index] - time).abs();
            (0..places.len()).min_by(|a, b| away(a).total_cmp(&away(b)))
        });

        let tooltip = reading.and_then(|(index, at, frame)| {
            let sample = self.data.get(index)?;
            let title = self.labels.get(index).filter(|label| !label.is_empty()).cloned();
            let row = |label: &'static str, value: f64, color: Color| VizTooltipRow::new(label, format(value)).swatch(color);
            let card = VizTooltip::new(a, (self.id.clone(), "fan-tooltip"))
                .title(title.unwrap_or_else(|| format!("#{}", index + 1).into()))
                .rows([
                    row("p99", sample.p99, paint),
                    row("p95", sample.p95, paint),
                    row("p90", sample.p90, paint),
                    row("p50 (median)", sample.p50, p.ink),
                ]);
            Some(reading_card(card, at, frame))
        });

        let color = paint.gpui();
        let (muted, ground, line) = (p.muted.gpui(), p.canvas.gpui(), p.border_muted().gpui().opacity(0.5));
        let mut face = font(a.mono_family());
        face.features = crate::tabular_figures();
        let text_size = a.text_size(TextRole::Caption);
        let drawn = Rc::new(Cell::new(Bounds::<Pixels>::default()));
        let measure = drawn.clone();
        let (geometry, data, labels) = (fan.clone(), self.data, self.labels);
        let drawing = canvas(
            move |bounds, _, _| measure.set(bounds),
            move |bounds, (), window, _| {
                let fan = &geometry;
                let (width, height) = (bounds.size.width.as_f32(), bounds.size.height.as_f32());
                let at = |x: f32, y: f32| point(bounds.left() + px(x), bounds.top() + px(y));
                for value in &fan.ticks {
                    let y = fan.y(*value, height);
                    let origin = at(fan.left, 0.);
                    paint_rule(window, origin, false, y, width - fan.right - fan.left, [2., 3.], line);
                    paint_text(window, &face, text_size, &format(*value), at(fan.left - 6., y), Anchor::End, true, muted, None);
                }
                if named && !fan.ticks.is_empty() {
                    for (index, x, anchor) in fan.sample_ticks(&labels, width) {
                        paint_text(window, &face, text_size, &labels[index], at(x, height - 8.), anchor, false, muted, None);
                    }
                }
                // A lone sample is a column under its own quantiles: a band needs two sides.
                let edge = |value: fn(&PercentilePoint) -> f64| -> Vec<Point<Pixels>> {
                    let place = |index: usize, aside: f32| at(fan.x(index, width) + aside, fan.y(value(&data[index]), height));
                    match data.len() {
                        1 => vec![place(0, -SINGLE_SAMPLE_HALF), place(0, SINGLE_SAMPLE_HALF)],
                        count => (0..count).map(|index| place(index, 0.)).collect(),
                    }
                };
                let edges = [edge(|point| point.p99), edge(|point| point.p95), edge(|point| point.p90)];
                let foot = bounds.top() + px(fan.y(fan.domain.min, height));
                let base: Vec<_> = edges[2].iter().map(|corner| point(corner.x, foot)).collect();
                for (index, strength) in BANDS.into_iter().enumerate() {
                    let lower = edges.get(index + 1).unwrap_or(&base);
                    if let Some(path) = band(&edges[index], lower) {
                        window.paint_path(path, color.opacity(strength));
                    }
                }
                let median = edge(|point| point.p50);
                if let Some((first, rest)) = median.split_first() {
                    let mut path = PathBuilder::stroke(px(2.));
                    path.move_to(*first);
                    rest.iter().for_each(|corner| path.line_to(*corner));
                    if let Ok(path) = path.build() {
                        window.paint_path(path, color);
                    }
                }
                if let Some(index) = read {
                    let x = fan.x(index, width);
                    paint_rule(window, at(0., fan.top), true, x, height - fan.bottom - fan.top, [3., 2.], muted);
                    paint_dot(window, at(x, fan.y(data[index].p50, height)), 4., color, ground, 1.5);
                    paint_dot(window, at(x, fan.y(data[index].p99, height)), 3., color.opacity(0.7), ground, 1.2);
                }
            },
        )
        .size_full();
        let plot = pointer.figure(div().id("fan-plot")).test_support().w_full().min_w_0().h(height).child(drawing);
        let plot = pointer.follow(plot, move |at| {
            let plot = drawn.get();
            fan.nearest((at.x - plot.left()).as_f32(), plot.size.width.as_f32())
        });

        div()
            .id(self.id.clone())
            .test_support()
            .role(Role::Group)
            .aria_label(self.label)
            .flex()
            .flex_col()
            .gap(s.gap_md())
            .w_full()
            .min_w_0()
            .child(plot.children(tooltip))
            // Two rows have no line for the legend: the reading names each quantile.
            .when(!bare, |root| {
                let entry = |mark: gpui_kit::Div, text: &'static str| {
                    div().flex().items_center().gap(px(6.)).child(mark.flex_none().w(px(12.))).child(text)
                };
                let swatch = |strength: f32| div().h(px(8.)).rounded(px(2.)).bg(color.opacity(strength));
                root.child(
                    a.text(TextRole::Caption)
                        .text_color(muted)
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap(s.gap_lg())
                        .child(entry(swatch(0.18), "p95–p99"))
                        .child(entry(swatch(0.34), "p90–p95"))
                        .child(entry(swatch(0.52), "p50–p90"))
                        .child(entry(div().h(px(2.)).bg(color), "p50 median")),
                )
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(x: f64, p99: f64) -> PercentilePoint {
        PercentilePoint { x, p50: p99 / 4., p90: p99 / 2., p95: p99 * 0.75, p99 }
    }

    fn whole() -> Format {
        Rc::new(|value| format!("{value}").into())
    }

    /// `viz-core.test.ts` draws the same fan.
    #[test]
    fn a_fan_keeps_room_for_its_own_labels_and_round_readings() {
        let data = [sample(0., 100.), sample(1., 200.)];
        let fan = Fan::new(&data, 200., true, true, &whole());
        assert_eq!((fan.domain.min, fan.domain.max), (0., 216.));
        assert_eq!(fan.ticks, [0., 50., 100., 150., 200.]);
        assert_eq!((fan.top, fan.bottom, fan.right), (10., 28., 14.));
        assert_eq!((fan.x(0, 400.), fan.x(1, 400.)), (fan.left, 386.));
        assert_eq!((fan.y(0., 200.), fan.y(216., 200.)), (172., 10.));
        assert_eq!(fan.nearest(380., 400.), Some(1));
        // Without axes the fan fills its box, with room for a dot.
        let bare = Fan::new(&data, 56., false, true, &whole());
        assert_eq!((bare.left, bare.right, bare.top, bare.bottom), (4., 4., 4., 4.));
        assert!(bare.ticks.is_empty());
    }

    #[test]
    fn labels_that_would_touch_are_left_out() {
        let data: Vec<_> = (0..24).map(|hour| sample(hour as f64, 100.)).collect();
        let labels: Vec<SharedString> = (0..24).map(|hour| format!("{hour:02}:00").into()).collect();
        let fan = Fan::new(&data, 200., true, true, &whole());
        let ticks = fan.sample_ticks(&labels, 400.);
        assert!(ticks.len() > 2 && ticks.len() < 12, "{}", ticks.len());
        assert!(ticks.windows(2).all(|pair| pair[1].1 - pair[0].1 >= axis_label_width(&labels[..1])));
        assert!(Fan::new(&[], 200., true, false, &whole()).sample_ticks(&[], 400.).is_empty());
    }
}
