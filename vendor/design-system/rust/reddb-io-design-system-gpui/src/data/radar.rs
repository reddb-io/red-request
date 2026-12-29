//! Radar: the web's `Radar.svelte` and `radar.ts`: three measurements or more around a
//! center, one outline per series.
use super::chart_paint::Anchor;
use super::scene::{Label, Mark, Scene, Shape, Step, Stroke};
use super::visualization::{Drawn, Entry, Frame, Row, SelectedChange, Stage, VisualizationSize, short, tint, unique};
use crate::{Appearance, Color, SeriesRole};
use gpui_kit::{App, ElementId, IntoElement, Pixels, RenderOnce, SharedString, Window};
use std::rc::Rc;

/// One measurement around the center.
#[derive(Clone, Debug)]
pub struct RadarAxis {
    id: SharedString,
    label: SharedString,
    low: f64,
    high: f64,
    higher_is_better: bool,
}

impl RadarAxis {
    /// Creates a measurement from zero to one hundred; `id` matches the series' readings.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self { id: id.into(), label: label.into(), low: 0., high: 100., higher_is_better: true }
    }

    /// The readings at the center and at the edge.
    pub fn bounds(mut self, low: f64, high: f64) -> Self {
        (self.low, self.high) = (low, high);
        self
    }

    /// Whether a higher reading goes outwards; `false` turns the axis around.
    pub fn higher_is_better(mut self, higher: bool) -> Self {
        self.higher_is_better = higher;
        self
    }

    fn share(&self, value: f64) -> f32 {
        let share = (value - self.low) / (self.high - self.low);
        (if self.higher_is_better { share } else { 1. - share }) as f32
    }
}

/// One outline: a reading per axis.
#[derive(Clone, Debug)]
pub struct RadarSeries {
    id: SharedString,
    label: SharedString,
    values: Vec<(SharedString, Option<f64>)>,
    role: Option<SeriesRole>,
    description: Option<SharedString>,
}

impl RadarSeries {
    /// Creates a series from readings by axis id. A missing one leaves the outline open.
    pub fn new<K: Into<SharedString>, V: Into<Option<f64>>>(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        values: impl IntoIterator<Item = (K, V)>,
    ) -> Self {
        let values = values.into_iter().map(|(axis, value)| (axis.into(), value.into())).collect();
        Self { id: id.into(), label: label.into(), values, role: None, description: None }
    }

    /// Paints the series in a series role. Omitted, the automatic chart palette by id.
    pub fn series(mut self, role: SeriesRole) -> Self {
        self.role = Some(role);
        self
    }

    /// Says more about the series in the data table.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    fn reading(&self, axis: &RadarAxis) -> Option<f64> {
        self.values.iter().rev().find(|(id, _)| *id == axis.id).and_then(|(_, value)| *value)
    }
}

/// Several measurements of a few series around one center, as the web's Radar.
#[derive(IntoElement)]
pub struct Radar {
    frame: Frame,
    axes: Vec<RadarAxis>,
    data: Vec<RadarSeries>,
}

/// The point at `share` of the radius on axis `index` of `count`, the first one straight up.
fn spoke(index: usize, count: usize, share: f32, center: (f32, f32), radius: f32) -> (f32, f32) {
    let angle = index as f32 / count as f32 * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
    (center.0 + angle.cos() * radius * share, center.1 + angle.sin() * radius * share)
}

/// Where the radar stands: its center, its radius and how many radii out its labels sit.
#[derive(Clone, Copy, Debug, PartialEq)]
struct RadarFrame {
    center: (f32, f32),
    radius: f32,
    label: f32,
    /// Which rings say their share: each while a line of text fits between two, then every
    /// other, then none.
    every: usize,
}

const LABEL_CHARACTER: f32 = 6.2;

/// The longest word of the axis names, in characters: the room beside the shape holds it whole.
fn radar_word(axes: &[RadarAxis]) -> usize {
    axes.iter().flat_map(|axis| axis.label.split_whitespace()).map(|word| word.chars().count()).max().unwrap_or(0).min(14)
}

/// An axis's name in the room beside the shape: on one line, or on two between its words.
fn radar_label(label: &str, room: f32) -> Vec<String> {
    let columns = ((room / LABEL_CHARACTER) as usize).max(8);
    if label.chars().count() <= columns {
        return vec![label.to_owned()];
    }
    let mut words = label.split_whitespace().peekable();
    let mut first = words.next().unwrap_or_default().to_owned();
    while let Some(word) = words.next_if(|word| first.chars().count() + word.chars().count() < columns) {
        first = format!("{first} {word}");
    }
    let rest = words.collect::<Vec<_>>().join(" ");
    [first, rest].into_iter().filter(|line| !line.is_empty()).map(|line| short(&line, columns)).collect()
}

/// The shape's reach below its center and to its sides, in radii, and the room for the labels
/// beside it, above it and between.
fn radar_extent(count: usize, width: f32, low: bool, word: usize) -> [f32; 5] {
    let ends = || (0..count).map(|index| spoke(index, count, 1., (0., 0.), 1.));
    let below = ends().map(|(_, y)| y).fold(f32::MIN, f32::max);
    let beside = ends().map(|(x, _)| x.abs()).fold(f32::MIN, f32::max);
    let narrow = width < 360.;
    let gap = if narrow || low { 14. } else { 20. };
    let side = if narrow { 58f32 } else { 78. }.max(gap + word as f32 * LABEL_CHARACTER);
    [below, beside, side, if low { 20. } else { 34. }, gap]
}

/// `radarHeight`: the tallest a radar gets in a width, its shape reaching the labels at both
/// sides.
pub(super) fn radar_height(count: usize, width: f32, word: usize) -> f32 {
    let [below, beside, side, edge, _] = radar_extent(count, width, false, word);
    ((width / 2. - side) / beside).max(24.) * (1. + below) + edge * 2.
}

/// `radarFrame`: as large as the shape allows. An odd number of axes does not reach as far
/// down as up, nor always as far to the sides.
fn radar_frame(count: usize, width: f32, height: f32, word: usize) -> RadarFrame {
    let [below, beside, side, edge, gap] = radar_extent(count, width, height < 160., word);
    let radius = ((width / 2. - side) / beside).min((height - edge * 2.) / (1. + below)).max(24.);
    RadarFrame {
        center: (width / 2., (height - radius * (1. + below)) / 2. + radius),
        radius,
        label: 1. + gap / radius,
        every: if radius >= 56. { 1 } else if radius >= 28. { 2 } else { 0 },
    }
}

impl Radar {
    /// Creates a radar of at least three axes.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        axes: impl IntoIterator<Item = RadarAxis>,
        data: impl IntoIterator<Item = RadarSeries>,
    ) -> Self {
        let mut frame = Frame::new(appearance, id, label);
        frame.min_columns = 5.;
        let axes: Vec<RadarAxis> = axes.into_iter().collect();
        let (count, word) = (axes.len(), radar_word(&axes));
        if count > 2 {
            frame.fit_height = Some(Rc::new(move |width| radar_height(count, width, word)));
        }
        Self { frame, axes, data: data.into_iter().collect() }
    }

    fn draw(axes: Vec<RadarAxis>, data: Vec<RadarSeries>, a: &Appearance) -> Result<Drawn, &'static str> {
        unique(axes.iter().map(|axis| &axis.id), "Each axis needs its own id.")?;
        unique(data.iter().map(|series| &series.id), "Each series needs its own id.")?;
        if axes.len() < 3 {
            return Err("A radar needs at least three axes.");
        }
        for axis in &axes {
            if !axis.low.is_finite() || !axis.high.is_finite() || axis.low >= axis.high {
                return Err("An axis needs increasing bounds.");
            }
            if data.iter().filter_map(|series| series.reading(axis)).any(|value| !(axis.low..=axis.high).contains(&value)) {
                return Err("A reading is outside its axis.");
            }
        }
        let ids: Vec<&str> = data.iter().map(|series| series.id.as_ref()).collect();
        let (positions, count) = super::charts::automatic_chart_positions(&ids);
        let paints: Vec<Color> = data
            .iter()
            .zip(positions)
            .map(|(series, position)| series.role.map_or_else(|| a.chart_color(position, count), |role| a.series_color(role)))
            .collect();
        let rows: Vec<Row> = data
            .iter()
            .map(|series| {
                let readings = axes.iter().map(|axis| {
                    let value = series.reading(axis).map_or_else(|| "unavailable".to_owned(), |value| value.to_string());
                    format!("{}: {value}", axis.label)
                });
                Row {
                    id: series.id.clone(),
                    label: series.label.clone(),
                    value: readings.collect::<Vec<_>>().join(" · ").into(),
                    description: series.description.clone(),
                }
            })
            .collect();
        let legend = data
            .iter()
            .zip(&paints)
            .map(|(series, paint)| Entry { id: series.id.clone(), label: series.label.clone(), paint: *paint })
            .collect();
        let names: Vec<SharedString> = rows.iter().map(|row| row.value.clone()).collect();
        let palette = a.palette();
        let (muted, edge, canvas) = (palette.muted.gpui(), palette.border_muted().gpui(), palette.canvas.gpui());
        let scene = move |stage: &Stage| {
            let (w, h) = (stage.width, stage.height);
            let count = axes.len();
            let RadarFrame { center, radius, label: outside, every } = radar_frame(count, w, h, radar_word(&axes));
            let mut ground = Vec::new();
            for (ring, share) in [0.25, 0.5, 0.75, 1.].into_iter().enumerate() {
                let mut steps: Vec<Step> = (0..count)
                    .map(|index| {
                        let (x, y) = spoke(index, count, share, center, radius);
                        if index == 0 { Step::Move(x, y) } else { Step::Line(x, y) }
                    })
                    .collect();
                steps.push(Step::Close);
                let stroke = Stroke::new(edge.opacity(if share == 1. { 0.9 } else { 0.55 }), 1.);
                ground.push(Shape::Path { steps, fill: None, stroke: Some(stroke) });
                if every > 0 && (ring + 1) % every == 0 {
                    let at = (center.0 + 4., center.1 - radius * share + 3.);
                    ground.push(Shape::Text(Label::new(format!("{:.0}", share * 100.), at, muted).code()));
                }
            }
            for (index, axis) in axes.iter().enumerate() {
                let end = spoke(index, count, 1., center, radius);
                let at = spoke(index, count, outside, center, radius);
                ground.push(Shape::line(center, end, Stroke::new(edge.opacity(0.65), 1.)));
                let anchor = match at.0 - center.0 {
                    offset if offset.abs() < 1. => Anchor::Middle,
                    offset if offset > 0. => Anchor::Start,
                    _ => Anchor::End,
                };
                let room = if anchor == Anchor::Middle { w } else { w / 2. - (at.0 - center.0).abs() };
                let lines = radar_label(&axis.label, room);
                let top = at.1 - (lines.len() - 1) as f32 * 7.;
                ground.extend(lines.into_iter().enumerate().map(|(line, text)| {
                    Shape::Text(Label::new(text, (at.0, top + line as f32 * 14.), muted).anchor(anchor).middle())
                }));
            }
            let active = stage.hovered.as_ref().or(Some(&stage.selected).filter(|id| !id.is_empty()));
            let marks = data.iter().zip(&paints).zip(&names).map(|((series, paint), name)| {
                let focused = active == Some(&series.id);
                let color = paint.gpui().opacity(if active.is_some() && !focused { 0.26 } else { 1. });
                let points: Vec<Option<(f32, f32)>> = axes
                    .iter()
                    .enumerate()
                    .map(|(index, axis)| series.reading(axis).map(|value| spoke(index, count, axis.share(value), center, radius)))
                    .collect();
                let complete = points.iter().all(Option::is_some);
                let mut steps: Vec<Step> = Vec::new();
                for (index, point) in points.iter().enumerate() {
                    let Some((x, y)) = *point else { continue };
                    let joined = index > 0 && points[index - 1].is_some();
                    steps.push(if joined { Step::Line(x, y) } else { Step::Move(x, y) });
                }
                if complete {
                    steps.push(Step::Close);
                }
                let fill = complete.then(|| tint(paint.gpui(), canvas, 0.14).opacity(if focused { 0.68 } else { 0.45 } * color.a));
                let stroke = Stroke::new(color, if focused { 2.75 } else { 1.75 });
                let mut shapes = vec![Shape::Path { steps, fill, stroke: Some(stroke) }];
                shapes.extend(points.iter().flatten().map(|&at| Shape::Circle {
                    at,
                    radius: if focused { 4. } else { 3. },
                    fill: Some(color),
                    stroke: Some(Stroke::new(canvas.opacity(color.a), 1.)),
                }));
                Mark::new(series.id.clone(), name.clone(), shapes)
            });
            let marks = marks.collect();
            Scene { ground, marks, ..Default::default() }
        };
        Ok(Drawn { scene: Rc::new(scene), rows, legend })
    }

    /// Says more under the title: units, aggregation, sampling.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.frame.description = Some(description.into());
        self
    }

    /// The drawing's exact width. Omitted, the parent's, scrolling when it is too narrow.
    pub fn width(mut self, width: Pixels) -> Self {
        self.frame.width = Some(width);
        self
    }

    /// The drawing's exact height. Omitted, the size's.
    pub fn height(mut self, height: Pixels) -> Self {
        self.frame.height = Some(height);
        self
    }

    /// The drawing's height in md controls, relative to Density; `Lg` by default.
    pub fn size(mut self, size: VisualizationSize) -> Self {
        self.frame.size = size;
        self
    }

    /// The selected id. Omitted, the chart keeps its own selection.
    pub fn selected(mut self, id: impl Into<SharedString>) -> Self {
        self.frame.selected = Some(id.into());
        self
    }

    /// Reports the id a click, a key, the legend or the data table selects.
    pub fn on_selected_change(mut self, change: impl Fn(SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.frame.on_selected_change = Some(Rc::new(change) as SelectedChange);
        self
    }

    /// Selects with the pointer and the keyboard; `true` by default.
    pub fn interactive(mut self, interactive: bool) -> Self {
        self.frame.interactive = interactive;
        self
    }

    /// Links to a detailed view.
    pub fn detail_href(mut self, href: impl Into<SharedString>) -> Self {
        self.frame.detail_href = Some(href.into());
        self
    }
}

impl RenderOnce for Radar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let drawn = Self::draw(self.axes, self.data, &self.frame.appearance);
        self.frame.render(drawn, window, cx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_axis_points_up_and_a_lower_reading_can_be_the_better_one() {
        let (x, y) = spoke(0, 3, 1., (100., 100.), 50.);
        assert!((x - 100.).abs() < 1e-3 && (y - 50.).abs() < 1e-3);
        // Three axes reach half as far down as up, so the drawing takes that room.
        let frame = radar_frame(3, 600., 320., 0);
        assert!((frame.radius - 168.).abs() < 0.1 && (frame.center.1 - 202.).abs() < 0.1, "{frame:?}");
        assert!((radar_frame(4, 600., 320., 0).radius - 126.).abs() < 0.1);
        let axis = RadarAxis::new("latency", "Latency").bounds(0., 200.);
        assert_eq!(axis.share(50.), 0.25);
        assert_eq!(axis.higher_is_better(false).share(50.), 0.75);
    }

    #[test]
    fn the_rings_and_the_names_fit_the_size_and_the_width() {
        assert_eq!((radar_frame(5, 640., 112., 0).every, radar_frame(5, 640., 392., 0).every), (2, 1));
        let tall = radar_frame(5, 440., radar_height(5, 440., 11), 11).radius;
        assert!((tall - radar_frame(5, 440., 900., 11).radius).abs() < 0.1, "no empty band under it");
        assert_eq!(radar_label("Operational simplicity", 200.), ["Operational simplicity"]);
        assert_eq!(radar_label("Operational simplicity", 69.), ["Operational", "simplicity"]);
        assert_eq!(radar_label("Internationalization", 69.), ["Internatio…"]);
    }
}
