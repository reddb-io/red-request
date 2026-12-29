//! Scatter and Quadrant: the web's `Scatter.svelte` and `Quadrant.svelte` on
//! `core/scatter-analysis.ts`: linear or logarithmic scales, a least-squares trend, the
//! Pareto frontier, highlighted regions and labels that never cover each other.
use super::chart_paint::Anchor;
use super::chart_scale::{chart_ticks, nice_domain};
use super::plot::format_number;
use super::scene::{Label, Mark, Scene, Shape, Step, Stroke};
use super::visualization::{Drawn, Frame, Row, SelectedChange, Stage, VisualizationSize, unique};
use crate::{Appearance, Color, SeriesRole};
use gpui_kit::{App, ElementId, Hsla, IntoElement, Pixels, RenderOnce, SharedString, Window};
use std::rc::Rc;

type Format = Rc<dyn Fn(f64) -> SharedString>;
type Range = (f64, f64);

/// An axis's scale. Logarithms need positive readings and bounds.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ScatterScale {
    #[default]
    Linear,
    Log,
}

/// Which way a measurement gets better, for the Pareto frontier.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ScatterGoal {
    Minimize,
    Maximize,
}

/// One observation.
#[derive(Clone, Debug)]
pub struct ScatterPoint {
    id: SharedString,
    label: SharedString,
    x: f64,
    y: f64,
    radius: Option<f32>,
    role: Option<SeriesRole>,
    description: Option<SharedString>,
}

/// A point on a Quadrant.
pub type QuadrantPoint = ScatterPoint;

impl ScatterPoint {
    /// Creates an observation; `id` names it in the selection.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>, x: f64, y: f64) -> Self {
        Self { id: id.into(), label: label.into(), x, y, radius: None, role: None, description: None }
    }

    /// The dot's radius in pixels; five by default.
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = Some(radius);
        self
    }

    /// Paints the dot in a series role. Omitted, the automatic chart palette by id.
    pub fn series(mut self, role: SeriesRole) -> Self {
        self.role = Some(role);
        self
    }

    /// Says more about the observation in the data table.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }
}

/// A highlighted part of the plane, in the measurements' units.
#[derive(Clone, Debug)]
pub struct ScatterRegion {
    id: SharedString,
    x: Range,
    y: Range,
    role: Option<SeriesRole>,
}

impl ScatterRegion {
    /// Creates a region between increasing bounds. It is clipped to the plane.
    pub fn new(id: impl Into<SharedString>, x: (f64, f64), y: (f64, f64)) -> Self {
        Self { id: id.into(), x, y, role: None }
    }

    /// Paints the region in a series role; a quiet grey by default.
    pub fn series(mut self, role: SeriesRole) -> Self {
        self.role = Some(role);
        self
    }
}

/// What the web's `ScatterAnalysisOptions` holds, and each chart's own overlays.
struct Analysis {
    points: Vec<ScatterPoint>,
    x_domain: Option<Range>,
    y_domain: Option<Range>,
    x_scale: ScatterScale,
    y_scale: ScatterScale,
    trend: bool,
    pareto: Option<(ScatterGoal, ScatterGoal)>,
    point_labels: bool,
    highlights: Vec<ScatterRegion>,
    stroke_width: f32,
    x_label: SharedString,
    y_label: SharedString,
    format_x: Format,
    format_y: Format,
    /// A Quadrant's dividing coordinates and region names.
    split: Option<(Option<(f64, f64)>, [SharedString; 4])>,
}

impl Analysis {
    fn new(points: impl IntoIterator<Item = ScatterPoint>) -> Self {
        let format: Format = Rc::new(|value| format_number(value).into());
        Self {
            points: points.into_iter().collect(),
            x_domain: None,
            y_domain: None,
            x_scale: ScatterScale::Linear,
            y_scale: ScatterScale::Linear,
            trend: false,
            pareto: None,
            point_labels: false,
            highlights: Vec::new(),
            stroke_width: 1.5,
            x_label: SharedString::default(),
            y_label: SharedString::default(),
            format_x: format.clone(),
            format_y: format,
            split: None,
        }
    }
}

/// The web's `domain`: the readings' range, with room around a single value.
pub(super) fn domain(values: impl Iterator<Item = f64>, explicit: Option<Range>) -> Result<Range, &'static str> {
    if let Some((low, high)) = explicit {
        return if low.is_finite() && high.is_finite() && low < high { Ok((low, high)) } else { Err("The domain must be finite and increasing.") };
    }
    let (low, high) = values.fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), value| (low.min(value), high.max(value)));
    if low > high {
        return Ok((0., 1.));
    }
    if low == high {
        let room = if low == 0. { 1. } else { low.abs() * 0.1 };
        return Ok((low - room, high + room));
    }
    Ok((low, high))
}

fn project(value: f64, range: Range, start: f64, end: f64, scale: ScatterScale) -> f64 {
    let to = |value: f64| if scale == ScatterScale::Log { value.log10() } else { value };
    start + (to(value) - to(range.0)) / (to(range.1) - to(range.0)) * (end - start)
}

/// How many steps an axis has room for.
const STEPS: usize = 4;

/// 1, 2 and 5 in each power of ten, the round values of a logarithmic axis, and whether each
/// is the power itself.
fn log_steps((low, high): Range) -> Vec<(f64, bool)> {
    let (from, to) = (low.log10().floor() as i32, high.log10().ceil() as i32);
    (from..=to)
        .flat_map(|power| [1, 2, 5].map(|digit| (format!("{digit}e{power}").parse().unwrap_or(f64::NAN), digit == 1)))
        .collect()
}

/// `scaleTicks`: round values inside a range. A logarithmic axis over many decades keeps only
/// its powers of ten.
fn ticks(range: Range, scale: ScatterScale, steps: usize, format: &Format) -> Vec<f64> {
    if scale == ScatterScale::Linear {
        return chart_ticks(range, steps as f64, Some(&|value| format(value)));
    }
    let inside: Vec<_> = log_steps(range).into_iter().filter(|(value, _)| (range.0..=range.1).contains(value)).collect();
    let powers = inside.iter().filter(|(_, power)| *power).count();
    let sparse = inside.len() > steps + 2 && powers > 1;
    let values: Vec<f64> = inside.into_iter().filter(|(_, power)| *power || !sparse).map(|(value, _)| value).collect();
    if values.len() > 1 { values } else { vec![range.0, range.1] }
}

/// `scaleDomain`: measured bounds open to the nearest round value; declared ones stay exact.
fn open_domain(values: impl Iterator<Item = f64>, explicit: Option<Range>, scale: ScatterScale) -> Result<Range, &'static str> {
    let (low, high) = domain(values, explicit)?;
    if explicit.is_some() {
        return Ok((low, high));
    }
    if scale == ScatterScale::Linear {
        return Ok(nice_domain(low, high, None));
    }
    if low <= 0. {
        return Ok((low, high));
    }
    let steps = log_steps((low, high));
    let under = steps.iter().rev().find(|(value, _)| *value <= low).map_or(low, |(value, _)| *value);
    let over = steps.iter().find(|(value, _)| *value >= high).map_or(high, |(value, _)| *value);
    Ok((under, over))
}

/// The least-squares line's ends, with two different x values or more.
fn regression(points: &[ScatterPoint]) -> Option<[(f64, f64); 2]> {
    let count = points.len() as f64;
    let mean = |read: fn(&ScatterPoint) -> f64| points.iter().map(read).sum::<f64>() / count;
    let (x, y) = (mean(|point| point.x), mean(|point| point.y));
    let spread: f64 = points.iter().map(|point| (point.x - x).powi(2)).sum();
    if points.len() < 2 || spread == 0. {
        return None;
    }
    let slope = points.iter().map(|point| (point.x - x) * (point.y - y)).sum::<f64>() / spread;
    let (low, high) = domain(points.iter().map(|point| point.x), None).ok()?;
    Some([low, high].map(|at| (at, y + slope * (at - x))))
}

/// The observations no other one beats on both measurements, from left to right.
fn frontier(points: &[ScatterPoint], (x, y): (ScatterGoal, ScatterGoal)) -> Vec<(f64, f64)> {
    let sign = |goal: ScatterGoal| if goal == ScatterGoal::Minimize { 1. } else { -1. };
    let (sx, sy) = (sign(x), sign(y));
    let mut sorted: Vec<(f64, f64)> = points.iter().map(|point| (point.x, point.y)).collect();
    sorted.sort_by(|a, b| (sx * a.0).total_cmp(&(sx * b.0)).then((sy * a.1).total_cmp(&(sy * b.1))));
    let mut best = f64::INFINITY;
    sorted.retain(|point| {
        let value = sy * point.1;
        let better = value < best;
        best = best.min(value);
        better
    });
    sorted.sort_by(|a, b| a.0.total_cmp(&b.0));
    sorted
}

struct Plane {
    x: Range,
    y: Range,
    line: Vec<(f64, f64)>,
    frontier: Vec<(f64, f64)>,
    highlights: Vec<(Range, Range, Hsla)>,
    paints: Vec<Color>,
}

impl Analysis {
    fn plane(&self, a: &Appearance) -> Result<Plane, &'static str> {
        unique(self.points.iter().map(|point| &point.id), "Each point needs its own id.")?;
        if self.points.iter().any(|point| !point.x.is_finite() || !point.y.is_finite()) {
            return Err("Every point needs finite coordinates.");
        }
        if self.points.iter().any(|point| point.radius.is_some_and(|radius| !radius.is_finite() || radius < 0.)) {
            return Err("A point's radius cannot be negative.");
        }
        let x = open_domain(self.points.iter().map(|point| point.x), self.x_domain, self.x_scale)?;
        let y = open_domain(self.points.iter().map(|point| point.y), self.y_domain, self.y_scale)?;
        let positive = |scale, range: Range, read: fn(&ScatterPoint) -> f64| {
            scale == ScatterScale::Linear || range.0 > 0. && self.points.iter().all(|point| read(point) > 0.)
        };
        if !positive(self.x_scale, x, |point| point.x) || !positive(self.y_scale, y, |point| point.y) {
            return Err("A logarithmic scale needs positive readings and bounds.");
        }
        unique(self.highlights.iter().map(|region| &region.id), "Each highlighted region needs its own id.")?;
        let rises = |(low, high): Range| low.is_finite() && high.is_finite() && low < high;
        if self.highlights.iter().any(|region| !rises(region.x) || !rises(region.y)) {
            return Err("A highlighted region needs increasing bounds.");
        }
        let clip = |range: Range, to: Range| Some((range.0.max(to.0), range.1.min(to.1))).filter(|(low, high)| low < high);
        let quiet = a.palette().border_muted().gpui();
        let highlights = self
            .highlights
            .iter()
            .filter_map(|region| {
                let paint = region.role.map_or(quiet, |role| a.series_color(role).gpui());
                Some((clip(region.x, x)?, clip(region.y, y)?, paint))
            })
            .collect();
        let line = self.trend.then(|| regression(&self.points)).flatten().map_or_else(Vec::new, |[from, to]| {
            // A straight trend bends on a logarithmic plane.
            let steps = if self.x_scale == ScatterScale::Log || self.y_scale == ScatterScale::Log { 64 } else { 1 };
            (0..=steps)
                .map(|step| {
                    let share = step as f64 / steps as f64;
                    (from.0 + (to.0 - from.0) * share, from.1 + (to.1 - from.1) * share)
                })
                .collect()
        });
        let ids: Vec<&str> = self.points.iter().map(|point| point.id.as_ref()).collect();
        let (positions, count) = super::charts::automatic_chart_positions(&ids);
        let paints = self
            .points
            .iter()
            .zip(positions)
            .map(|(point, position)| point.role.map_or_else(|| a.chart_color(position, count), |role| a.series_color(role)))
            .collect();
        let frontier = self.pareto.map_or_else(Vec::new, |goals| frontier(&self.points, goals));
        Ok(Plane { x, y, line, frontier, highlights, paints })
    }

    fn draw(self, a: &Appearance) -> Result<Drawn, &'static str> {
        let plane = self.plane(a)?;
        let rows = self
            .points
            .iter()
            .map(|point| Row {
                id: point.id.clone(),
                label: point.label.clone(),
                value: format!("{} / {}", (self.format_x)(point.x), (self.format_y)(point.y)).into(),
                description: point.description.clone(),
            })
            .collect();
        let palette = a.palette();
        let (ink, muted, edge) = (palette.ink.gpui(), palette.muted.gpui(), palette.border_muted().gpui());
        let scene = move |stage: &Stage| self.scene(&plane, stage, ink, muted, edge);
        Ok(Drawn { scene: Rc::new(scene), rows, legend: Vec::new() })
    }

    fn scene(&self, plane: &Plane, stage: &Stage, ink: Hsla, muted: Hsla, edge: Hsla) -> Scene {
        let (width, height) = (stage.width as f64, stage.height as f64);
        // Without room for the axes the marks stand alone; the tooltip and the table keep the
        // readings.
        let bare = height < 144.;
        let (top, bottom) = if bare { (8., height - 8.) } else { (28., height - 44.) };
        let steps = (((bottom - top) / 24.) as usize).clamp(1, STEPS);
        let x_ticks = ticks(plane.x, self.x_scale, STEPS, &self.format_x);
        let y_ticks = ticks(plane.y, self.y_scale, steps, &self.format_y);
        let x_names: Vec<_> = x_ticks.iter().map(|value| (self.format_x)(*value)).collect();
        let y_names: Vec<_> = y_ticks.iter().map(|value| (self.format_y)(*value)).collect();
        let widest = y_names.iter().map(|name| name.chars().count() as f64 * 7. + 12.).fold(44., f64::max);
        let (left, right) = if bare { (8., width - 8.) } else { (widest.min(width * 0.25), width - 20.) };
        let px = |value: f64| project(value, plane.x, left, right, self.x_scale) as f32;
        let py = |value: f64| project(value, plane.y, bottom, top, self.y_scale) as f32;
        let (l, r, t, b) = (left as f32, right as f32, top as f32, bottom as f32);

        let mut ground: Vec<Shape> = Vec::new();
        for &((x0, x1), (y0, y1), fill) in &plane.highlights {
            let at = (px(x0), py(y1));
            ground.push(Shape::Rect { at, size: (px(x1) - at.0, py(y0) - at.1), radius: 0., fill: Some(fill), stroke: None });
        }
        for (value, name) in y_ticks.into_iter().zip(y_names) {
            let y = py(value);
            ground.push(Shape::line((l, y), (r, y), Stroke::new(edge, 1.)));
            if !bare {
                ground.push(Shape::Text(Label::new(name, (l - 8., y), muted).anchor(Anchor::End).middle()));
            }
        }
        if !bare {
            for (value, name) in x_ticks.into_iter().zip(x_names) {
                ground.push(Shape::Text(Label::new(name, (px(value), stage.height - 24.), muted).anchor(Anchor::Middle)));
            }
            ground.push(Shape::Text(Label::new(self.y_label.clone(), (l, 16.), muted)));
            ground.push(Shape::Text(Label::new(self.x_label.clone(), (r, stage.height - 5.), muted).anchor(Anchor::End)));
        }
        if let Some((thresholds, names)) = &self.split {
            let middle = |(low, high): Range| (low + high) / 2.;
            let (x, y) = thresholds.unwrap_or((middle(plane.x), middle(plane.y)));
            let (x, y) = (px(x), py(y));
            ground.push(Shape::line((x, t), (x, b), Stroke::new(edge, 1.)));
            ground.push(Shape::line((l, y), (r, y), Stroke::new(edge, 1.)));
            for (index, name) in names.iter().enumerate().filter(|_| !bare) {
                let (x, anchor) = if index % 2 == 0 { (l + 8., Anchor::Start) } else { (r - 8., Anchor::End) };
                let y = if index < 2 { t + 12. } else { b - 10. };
                ground.push(Shape::Text(Label::new(name.clone(), (x, y), muted).anchor(anchor)));
            }
        }
        let path = |points: &[(f64, f64)]| {
            let mut steps: Vec<Step> = Vec::new();
            let mut open = false;
            for &(x, y) in points {
                let (x, y) = (px(x), py(y));
                if x.is_finite() && y.is_finite() {
                    steps.push(if open { Step::Line(x, y) } else { Step::Move(x, y) });
                }
                open = x.is_finite() && y.is_finite();
            }
            steps
        };
        for (points, color, dash) in [(&plane.line, muted, [5., 5.]), (&plane.frontier, ink, [2., 4.])] {
            if points.len() > 1 {
                let stroke = Stroke::new(color, self.stroke_width).dashed(dash[0], dash[1]);
                ground.push(Shape::Path { steps: path(points), fill: None, stroke: Some(stroke) });
            }
        }

        // A label keeps clear of the other points as well as of the labels before it.
        let clear = |left: f32, above: f32, width: f32, id: &SharedString| {
            self.points.iter().all(|other| {
                let (x, y, r) = (px(other.x), py(other.y), other.radius.unwrap_or(5.) + 1.);
                other.id == *id || left >= x + r || left + width <= x - r || above >= y + r || above + 14. <= y - r
            })
        };
        // (left, top, width) of each label placed, all 14 px tall.
        let mut placed: Vec<(f32, f32, f32)> = Vec::new();
        let marks = self.points.iter().zip(&plane.paints).map(|(point, paint)| {
            let (x, y, paint) = (px(point.x), py(point.y), paint.gpui());
            let selected = stage.selected == point.id;
            let stroke = if selected { Stroke::new(ink, 3.) } else { Stroke::new(paint, self.stroke_width) };
            let mut shapes = vec![Shape::Circle {
                at: (x, y),
                radius: point.radius.unwrap_or(5.),
                fill: Some(paint),
                stroke: Some(stroke),
            }];
            if self.point_labels && (l..=r).contains(&x) && (t..=b).contains(&y) {
                let text = super::visualization::short(&point.label, 30);
                let width = (text.chars().count() as f32 * 6.5).min(r - l);
                let spot = [(9., -8., Anchor::Start), (9., 14., Anchor::Start), (-9., -8., Anchor::End), (-9., 14., Anchor::End)]
                    .into_iter()
                    .find_map(|(dx, dy, anchor)| {
                        let left = x + dx - if anchor == Anchor::End { width } else { 0. };
                        let above = y + dy - 11.;
                        let fits = left >= l && left + width <= r && above >= t && above + 14. <= b;
                        let free = placed.iter().all(|&(x, y, w)| left >= x + w || left + width <= x || above >= y + 14. || above + 14. <= y);
                        (fits && free && clear(left, above, width, &point.id)).then_some(((left, above, width), (x + dx, y + dy), anchor))
                    });
                if let Some((space, at, anchor)) = spot {
                    placed.push(space);
                    shapes.push(Shape::Text(Label::new(text, at, ink).anchor(anchor)));
                }
            }
            // `scatterReading`: each measurement by its own axis's name.
            let named = |label: &SharedString, axis: &'static str| if label.is_empty() { axis.into() } else { label.clone() };
            let label = format!(
                "{} · {}: {} · {}: {}",
                point.label,
                named(&self.x_label, "x"),
                (self.format_x)(point.x),
                named(&self.y_label, "y"),
                (self.format_y)(point.y)
            );
            Mark::new(point.id.clone(), label, shapes)
        });
        let marks = marks.collect();
        Scene { ground, marks, ..Default::default() }
    }
}

/// Observations on two measured axes, as the web's Scatter.
#[derive(IntoElement)]
pub struct Scatter {
    frame: Frame,
    analysis: Analysis,
}

impl Scatter {
    /// Creates a plot of observations. The axes span the readings.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        data: impl IntoIterator<Item = ScatterPoint>,
    ) -> Self {
        Self { frame: Frame::new(appearance, id, label), analysis: Analysis::new(data) }
    }

    /// The horizontal axis's exact bounds, to compare several plots.
    pub fn x_domain(mut self, low: f64, high: f64) -> Self {
        self.analysis.x_domain = Some((low, high));
        self
    }

    /// The vertical axis's exact bounds.
    pub fn y_domain(mut self, low: f64, high: f64) -> Self {
        self.analysis.y_domain = Some((low, high));
        self
    }

    /// The horizontal axis's scale; linear by default.
    pub fn x_scale(mut self, scale: ScatterScale) -> Self {
        self.analysis.x_scale = scale;
        self
    }

    /// The vertical axis's scale; linear by default.
    pub fn y_scale(mut self, scale: ScatterScale) -> Self {
        self.analysis.y_scale = scale;
        self
    }

    /// Names the horizontal measurement and its unit.
    pub fn x_label(mut self, label: impl Into<SharedString>) -> Self {
        self.analysis.x_label = label.into();
        self
    }

    /// Names the vertical measurement and its unit.
    pub fn y_label(mut self, label: impl Into<SharedString>) -> Self {
        self.analysis.y_label = label.into();
        self
    }

    /// Formats the horizontal readings.
    pub fn format_x(mut self, format: impl Fn(f64) -> SharedString + 'static) -> Self {
        self.analysis.format_x = Rc::new(format);
        self
    }

    /// Formats the vertical readings.
    pub fn format_y(mut self, format: impl Fn(f64) -> SharedString + 'static) -> Self {
        self.analysis.format_y = Rc::new(format);
        self
    }

    /// Draws the least-squares line.
    pub fn trend(mut self, trend: bool) -> Self {
        self.analysis.trend = trend;
        self
    }

    /// Draws the frontier of the observations no other one beats on both measurements.
    pub fn pareto(mut self, x: ScatterGoal, y: ScatterGoal) -> Self {
        self.analysis.pareto = Some((x, y));
        self
    }

    /// Writes each point's name where it covers no other; `false` by default.
    pub fn point_labels(mut self, on: bool) -> Self {
        self.analysis.point_labels = on;
        self
    }

    /// Fills parts of the plane.
    pub fn highlights(mut self, regions: impl IntoIterator<Item = ScatterRegion>) -> Self {
        self.analysis.highlights = regions.into_iter().collect();
        self
    }

    /// The width of the dots' edge, the trend and the frontier; 1.5 by default.
    pub fn stroke_width(mut self, width: f32) -> Self {
        self.analysis.stroke_width = if width.is_finite() && width > 0. { width } else { 1.5 };
        self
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

    /// The selected point's id. Omitted, the plot keeps its own selection.
    pub fn selected(mut self, id: impl Into<SharedString>) -> Self {
        self.frame.selected = Some(id.into());
        self
    }

    /// Reports the point a click, a key or the data table selects.
    pub fn on_selected_change(mut self, change: impl Fn(SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.frame.on_selected_change = Some(Rc::new(change) as SelectedChange);
        self
    }

    /// Selects points with the pointer and the keyboard; `true` by default.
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

impl RenderOnce for Scatter {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let drawn = self.analysis.draw(&self.frame.appearance);
        self.frame.render(drawn, window, cx)
    }
}

/// Observations over four named regions, as the web's Quadrant.
#[derive(IntoElement)]
pub struct Quadrant {
    frame: Frame,
    analysis: Analysis,
}

impl Quadrant {
    /// Creates a plane from zero to one hundred on both axes, split in the middle.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        data: impl IntoIterator<Item = QuadrantPoint>,
    ) -> Self {
        let mut analysis = Analysis::new(data);
        analysis.x_domain = Some((0., 100.));
        analysis.y_domain = Some((0., 100.));
        analysis.point_labels = true;
        analysis.split = Some((None, ["High / Low", "High / High", "Low / Low", "Low / High"].map(Into::into)));
        Self { frame: Frame::new(appearance, id, label), analysis }
    }

    /// The horizontal axis's bounds; zero to one hundred by default.
    pub fn x_domain(mut self, low: f64, high: f64) -> Self {
        self.analysis.x_domain = Some((low, high));
        self
    }

    /// The vertical axis's bounds; zero to one hundred by default.
    pub fn y_domain(mut self, low: f64, high: f64) -> Self {
        self.analysis.y_domain = Some((low, high));
        self
    }

    /// Where the plane divides. Omitted, the middle of each axis.
    pub fn thresholds(mut self, x: f64, y: f64) -> Self {
        if let Some((thresholds, _)) = &mut self.analysis.split {
            *thresholds = Some((x, y));
        }
        self
    }

    /// The regions' names: upper left, upper right, lower left, lower right.
    pub fn regions(mut self, names: [SharedString; 4]) -> Self {
        if let Some((_, regions)) = &mut self.analysis.split {
            *regions = names;
        }
        self
    }

    /// The horizontal axis's scale; linear by default.
    pub fn x_scale(mut self, scale: ScatterScale) -> Self {
        self.analysis.x_scale = scale;
        self
    }

    /// The vertical axis's scale; linear by default.
    pub fn y_scale(mut self, scale: ScatterScale) -> Self {
        self.analysis.y_scale = scale;
        self
    }

    /// Names the horizontal measurement.
    pub fn x_label(mut self, label: impl Into<SharedString>) -> Self {
        self.analysis.x_label = label.into();
        self
    }

    /// Names the vertical measurement.
    pub fn y_label(mut self, label: impl Into<SharedString>) -> Self {
        self.analysis.y_label = label.into();
        self
    }

    /// Draws the frontier of the observations no other one beats on both measurements.
    pub fn pareto(mut self, x: ScatterGoal, y: ScatterGoal) -> Self {
        self.analysis.pareto = Some((x, y));
        self
    }

    /// Writes each point's name where it covers no other; `true` by default.
    pub fn point_labels(mut self, on: bool) -> Self {
        self.analysis.point_labels = on;
        self
    }

    /// Fills parts of the plane.
    pub fn highlights(mut self, regions: impl IntoIterator<Item = ScatterRegion>) -> Self {
        self.analysis.highlights = regions.into_iter().collect();
        self
    }

    /// The width of the dots' edge and the frontier; 1.5 by default.
    pub fn stroke_width(mut self, width: f32) -> Self {
        self.analysis.stroke_width = if width.is_finite() && width > 0. { width } else { 1.5 };
        self
    }

    /// Says more under the title.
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

    /// The selected point's id. Omitted, the plane keeps its own selection.
    pub fn selected(mut self, id: impl Into<SharedString>) -> Self {
        self.frame.selected = Some(id.into());
        self
    }

    /// Reports the point a click, a key or the data table selects.
    pub fn on_selected_change(mut self, change: impl Fn(SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.frame.on_selected_change = Some(Rc::new(change) as SelectedChange);
        self
    }

    /// Selects points with the pointer and the keyboard; `true` by default.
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

impl RenderOnce for Quadrant {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let drawn = self.analysis.draw(&self.frame.appearance);
        self.frame.render(drawn, window, cx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn point(id: &'static str, x: f64, y: f64) -> ScatterPoint {
        ScatterPoint::new(id, id, x, y)
    }

    #[test]
    fn the_frontier_keeps_the_points_nothing_beats() {
        let points = [point("a", 1., 9.), point("b", 2., 4.), point("c", 3., 5.), point("d", 4., 1.)];
        let cheap_and_fast = frontier(&points, (ScatterGoal::Minimize, ScatterGoal::Minimize));
        assert_eq!(cheap_and_fast, [(1., 9.), (2., 4.), (4., 1.)]);
        let most = frontier(&points, (ScatterGoal::Maximize, ScatterGoal::Maximize));
        assert_eq!(most, [(1., 9.), (3., 5.), (4., 1.)]);
    }

    #[test]
    fn a_trend_needs_two_different_places() {
        assert_eq!(regression(&[point("a", 1., 2.), point("b", 1., 5.)]), None);
        assert_eq!(regression(&[point("a", 1., 2.), point("b", 3., 6.)]), Some([(1., 2.), (3., 6.)]));
    }

    #[test]
    fn scales_and_domains_follow_the_web() {
        let plain: Format = Rc::new(|value| value.to_string().into());
        assert_eq!(ticks((1., 10_000.), ScatterScale::Log, STEPS, &plain), [1., 10., 100., 1000., 10_000.]);
        assert_eq!(ticks((0.1, 1.), ScatterScale::Log, STEPS, &plain), [0.1, 0.2, 0.5, 1.]);
        assert_eq!(ticks((0., 8.), ScatterScale::Linear, STEPS, &plain), [0., 2., 4., 6., 8.]);
        assert_eq!(open_domain([1.3, 7.8].into_iter(), None, ScatterScale::Linear), Ok((1., 8.)));
        assert_eq!(open_domain([1.3, 7.8].into_iter(), Some((1.3, 7.8)), ScatterScale::Linear), Ok((1.3, 7.8)));
        assert_eq!(open_domain([12., 940.].into_iter(), None, ScatterScale::Log), Ok((10., 1000.)));
        assert_eq!(project(100., (1., 10_000.), 0., 400., ScatterScale::Log), 200.);
        assert_eq!(domain([5.].into_iter(), None), Ok((4.5, 5.5)));
        assert_eq!(domain(std::iter::empty(), None), Ok((0., 1.)));
        assert!(domain([1.].into_iter(), Some((2., 2.))).is_err());
    }
}
