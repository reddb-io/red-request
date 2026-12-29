//! A drawing in its own units, as the web's SVG marks: paths, circles, rects and text, in
//! named marks the pointer and the keyboard reach. `Scene` places nothing itself; the
//! charts and diagrams build one from their data and paint it at an origin and a scale.
use super::chart_paint::{Anchor, paint_rect, paint_text};
use crate::{Appearance, TextRole};
use gpui_kit::{
    Font, FontWeight, Hsla, LineJoin, PathBuilder, PathStyle, Pixels, Point, SharedString, StrokeOptions, Window, font, point, px,
};

/// One command of a path.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Step {
    Move(f32, f32),
    Line(f32, f32),
    Cubic((f32, f32), (f32, f32), (f32, f32)),
    Close,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Stroke {
    pub color: Hsla,
    pub width: f32,
    pub dash: Option<[f32; 2]>,
    /// `stroke-linejoin="round"`.
    pub round: bool,
}

impl Stroke {
    pub fn new(color: Hsla, width: f32) -> Self {
        Self { color, width, dash: None, round: false }
    }

    pub fn dashed(mut self, on: f32, off: f32) -> Self {
        self.dash = Some([on, off]);
        self
    }

    pub fn round(mut self) -> Self {
        self.round = true;
        self
    }

    fn fade(self, opacity: f32) -> Self {
        Self { color: self.color.opacity(opacity), ..self }
    }
}

#[derive(Clone, Debug)]
pub(super) enum Shape {
    Path { steps: Vec<Step>, fill: Option<Hsla>, stroke: Option<Stroke> },
    Circle { at: (f32, f32), radius: f32, fill: Option<Hsla>, stroke: Option<Stroke> },
    Rect { at: (f32, f32), size: (f32, f32), radius: f32, fill: Option<Hsla>, stroke: Option<Stroke> },
    Text(Label),
    /// The web's `HitStroke`: an unpainted twin of a thin line that widens the pointer's
    /// target to this many pixels, whatever the scale.
    Reach { steps: Vec<Step>, width: f32 },
}

/// A drawing's type: the caption, the caption at 500, the caption in the mono face, the label
/// role, and the body at 500.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) enum Face {
    #[default]
    Caption,
    Strong,
    Code,
    Label,
    Title,
}

/// SVG `<text>` on one line.
#[derive(Clone, Debug)]
pub(super) struct Label {
    pub text: SharedString,
    pub at: (f32, f32),
    pub anchor: Anchor,
    /// `dominant-baseline="middle"`.
    pub middle: bool,
    pub face: Face,
    pub color: Hsla,
}

impl Label {
    pub fn new(text: impl Into<SharedString>, at: (f32, f32), color: Hsla) -> Self {
        Self { text: text.into(), at, anchor: Anchor::Start, middle: false, face: Face::Caption, color }
    }

    pub fn anchor(mut self, anchor: Anchor) -> Self {
        self.anchor = anchor;
        self
    }

    pub fn middle(mut self) -> Self {
        self.middle = true;
        self
    }

    pub fn code(self) -> Self {
        self.face(Face::Code)
    }

    pub fn face(mut self, face: Face) -> Self {
        self.face = face;
        self
    }
}

/// A part of the drawing with a name: a point, a slice, a flow.
#[derive(Clone, Debug)]
pub(super) struct Mark {
    pub id: SharedString,
    pub label: SharedString,
    pub shapes: Vec<Shape>,
    /// It is read, and cannot be selected.
    pub fixed: bool,
}

/// The ground under the marks, the marks in drawing order, and what stands over them.
#[derive(Clone, Debug, Default)]
pub(super) struct Scene {
    pub ground: Vec<Shape>,
    pub marks: Vec<Mark>,
    pub over: Vec<Shape>,
}

/// The faces a scene's text is set in.
#[derive(Clone)]
pub(super) struct Pen {
    faces: [(Font, Pixels); 5],
}

impl Pen {
    pub fn new(a: &Appearance) -> Self {
        let caption = a.text_size(TextRole::Caption);
        let sans = font(a.text_family(TextRole::Caption));
        let label = Font { weight: a.text_weight(TextRole::Label).unwrap_or_default(), ..font(a.text_family(TextRole::Label)) };
        Self {
            faces: [
                (sans.clone(), caption),
                (Font { weight: FontWeight::MEDIUM, ..sans }, caption),
                (font(a.mono_family()), caption),
                (label, a.text_size(TextRole::Label)),
                (Font { weight: FontWeight::MEDIUM, ..font(a.text_family(TextRole::Body)) }, a.text_size(TextRole::Body)),
            ],
        }
    }

    fn face(&self, face: Face) -> &(Font, Pixels) {
        &self.faces[face as usize]
    }
}

/// Where a scene's zero sits, and how many pixels one unit takes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct View {
    pub origin: Point<Pixels>,
    pub scale: f32,
}

impl View {
    pub fn at(origin: Point<Pixels>) -> Self {
        Self { origin, scale: 1. }
    }

    fn place(&self, (x, y): (f32, f32)) -> Point<Pixels> {
        point(self.origin.x + px(x * self.scale), self.origin.y + px(y * self.scale))
    }
}

/// A closed circle in four cubics.
pub(super) fn circle((x, y): (f32, f32), r: f32) -> Vec<Step> {
    let k = r * 0.552_284_8;
    vec![
        Step::Move(x + r, y),
        Step::Cubic((x + r, y + k), (x + k, y + r), (x, y + r)),
        Step::Cubic((x - k, y + r), (x - r, y + k), (x - r, y)),
        Step::Cubic((x - r, y - k), (x - k, y - r), (x, y - r)),
        Step::Cubic((x + k, y - r), (x + r, y - k), (x + r, y)),
        Step::Close,
    ]
}

fn rounded((x, y): (f32, f32), (w, h): (f32, f32), radius: f32) -> Vec<Step> {
    let r = radius.min(w / 2.).min(h / 2.);
    let k = r * (1. - 0.552_284_8);
    let (right, bottom) = (x + w, y + h);
    vec![
        Step::Move(x + r, y),
        Step::Line(right - r, y),
        Step::Cubic((right - k, y), (right, y + k), (right, y + r)),
        Step::Line(right, bottom - r),
        Step::Cubic((right, bottom - k), (right - k, bottom), (right - r, bottom)),
        Step::Line(x + r, bottom),
        Step::Cubic((x + k, bottom), (x, bottom - k), (x, bottom - r)),
        Step::Line(x, y + r),
        Step::Cubic((x, y + k), (x + k, y), (x + r, y)),
        Step::Close,
    ]
}

/// A path in SVG's own commands, absolute.
#[derive(Clone, Debug, Default)]
pub(super) struct Trail {
    steps: Vec<Step>,
    at: (f32, f32),
}

impl Trail {
    pub fn new(x: f32, y: f32) -> Self {
        Self::default().m(x, y)
    }

    pub fn m(mut self, x: f32, y: f32) -> Self {
        self.steps.push(Step::Move(x, y));
        self.at = (x, y);
        self
    }

    /// A step that goes nowhere is left out: it has no direction to join.
    pub fn l(mut self, x: f32, y: f32) -> Self {
        if self.at == (x, y) {
            return self;
        }
        self.steps.push(Step::Line(x, y));
        self.at = (x, y);
        self
    }

    pub fn h(self, x: f32) -> Self {
        let y = self.at.1;
        self.l(x, y)
    }

    pub fn v(self, y: f32) -> Self {
        let x = self.at.0;
        self.l(x, y)
    }

    /// A quadratic, drawn as the cubic that follows it exactly.
    pub fn q(mut self, cx: f32, cy: f32, x: f32, y: f32) -> Self {
        if self.at == (x, y) {
            return self;
        }
        let toward = |from: f32, control: f32| from + (control - from) * 2. / 3.;
        let first = (toward(self.at.0, cx), toward(self.at.1, cy));
        let second = (toward(x, cx), toward(y, cy));
        self.steps.push(Step::Cubic(first, second, (x, y)));
        self.at = (x, y);
        self
    }

    pub fn z(mut self) -> Self {
        self.steps.push(Step::Close);
        self
    }

    pub fn fill(self, fill: Hsla) -> Shape {
        Shape::Path { steps: self.steps, fill: Some(fill), stroke: None }
    }

    pub fn stroke(self, stroke: Stroke) -> Shape {
        Shape::Path { steps: self.steps, fill: None, stroke: Some(stroke) }
    }

    pub fn paint(self, fill: Hsla, stroke: Stroke) -> Shape {
        Shape::Path { steps: self.steps, fill: Some(fill), stroke: Some(stroke) }
    }

    /// Paints the line by itself, outside a scene.
    pub fn paint_on(&self, window: &mut Window, view: &View, stroke: Stroke) {
        paint_path(window, view, &self.steps, None, Some(stroke));
    }

    /// The point `share` of the way along the path, at a steady pace.
    pub fn along(&self, share: f32) -> (f32, f32) {
        let runs = flatten(&self.steps);
        let pieces = || runs.iter().flat_map(|run| run.windows(2)).map(|pair| (pair[0], pair[1]));
        let length = |((x0, y0), (x1, y1)): ((f32, f32), (f32, f32))| (x1 - x0).hypot(y1 - y0);
        let mut left = pieces().map(length).sum::<f32>() * share.clamp(0., 1.);
        for piece in pieces() {
            let own = length(piece);
            if left <= own && own > 0. {
                let ((x0, y0), (x1, y1)) = piece;
                return (x0 + (x1 - x0) * left / own, y0 + (y1 - y0) * left / own);
            }
            left -= own;
        }
        self.at
    }

    /// Widens the pointer's target around the path.
    pub fn reach(&self) -> Shape {
        Shape::Reach { steps: self.steps.clone(), width: 24. }
    }
}

fn trace(mut path: PathBuilder, steps: &[Step], view: &View) -> PathBuilder {
    for step in steps {
        match *step {
            Step::Move(x, y) => path.move_to(view.place((x, y))),
            Step::Line(x, y) => path.line_to(view.place((x, y))),
            Step::Cubic(a, b, to) => path.cubic_bezier_to(view.place(to), view.place(a), view.place(b)),
            Step::Close => path.close(),
        }
    }
    path
}

pub(super) fn paint_path(window: &mut Window, view: &View, steps: &[Step], fill: Option<Hsla>, stroke: Option<Stroke>) {
    if let Some(color) = fill.filter(|color| color.a > 0.) {
        if let Ok(path) = trace(PathBuilder::fill(), steps, view).build() {
            window.paint_path(path, color);
        }
    }
    if let Some(stroke) = stroke.filter(|stroke| stroke.color.a > 0. && stroke.width > 0.) {
        let mut path = PathBuilder::stroke(px(stroke.width * view.scale));
        if stroke.round {
            path = path.with_style(PathStyle::Stroke(StrokeOptions {
                line_width: stroke.width * view.scale,
                line_join: LineJoin::Round,
                ..Default::default()
            }));
        }
        if let Some(dash) = stroke.dash {
            path = path.dash_array(&dash.map(|part| px(part * view.scale)));
        }
        if let Ok(path) = trace(path, steps, view).build() {
            window.paint_path(path, stroke.color);
        }
    }
}

impl Shape {
    /// A one-unit line across or down, painted on whole pixels as the browser's.
    pub fn line(from: (f32, f32), to: (f32, f32), stroke: Stroke) -> Self {
        Self::Path { steps: vec![Step::Move(from.0, from.1), Step::Line(to.0, to.1)], fill: None, stroke: Some(stroke) }
    }

    fn paint(&self, view: &View, pen: &Pen, opacity: f32, window: &mut Window) {
        let fade = |color: &Option<Hsla>| color.map(|color| color.opacity(opacity));
        match self {
            Self::Path { steps, fill, stroke } => {
                // A straight level or upright line is a rect, so its edges land as the browser's do.
                if let ([Step::Move(x0, y0), Step::Line(x1, y1)], None, Some(Stroke { color, width, dash: None, .. })) =
                    (steps.as_slice(), fill, stroke)
                    && (x0 == x1 || y0 == y1)
                {
                    let (s, half) = (view.scale, width * view.scale / 2.);
                    let (left, right) = (x0.min(*x1) * s, x0.max(*x1) * s);
                    let (top, bottom) = (y0.min(*y1) * s, y0.max(*y1) * s);
                    let color = color.opacity(opacity);
                    if y0 == y1 {
                        paint_rect(window, view.origin, left, top - half, right, top + half, color);
                    } else {
                        paint_rect(window, view.origin, left - half, top, left + half, bottom, color);
                    }
                    return;
                }
                paint_path(window, view, steps, fade(fill), stroke.map(|stroke| stroke.fade(opacity)));
            }
            Self::Circle { at, radius, fill, stroke } => {
                let stroke = stroke.map(|stroke| stroke.fade(opacity));
                let fill = fade(fill);
                match (fill, stroke) {
                    // One colour is one disc, so a faded mark does not darken where they meet.
                    (Some(fill), Some(stroke)) if fill == stroke.color => {
                        paint_path(window, view, &circle(*at, radius + stroke.width / 2.), Some(fill), None);
                    }
                    (fill, Some(stroke)) => {
                        paint_path(window, view, &circle(*at, (radius - stroke.width / 2.).max(0.)), fill, None);
                        paint_path(window, view, &circle(*at, *radius), None, Some(stroke));
                    }
                    (fill, None) => paint_path(window, view, &circle(*at, *radius), fill, None),
                }
            }
            Self::Rect { at, size, radius, fill, stroke } => {
                let stroke = stroke.map(|stroke| stroke.fade(opacity));
                if *radius > 0. || stroke.is_some() {
                    paint_path(window, view, &rounded(*at, *size, *radius), fade(fill), stroke);
                } else if let Some(color) = fade(fill) {
                    let s = view.scale;
                    paint_rect(window, view.origin, at.0 * s, at.1 * s, (at.0 + size.0) * s, (at.1 + size.1) * s, color);
                }
            }
            Self::Text(label) => {
                let (font, size) = pen.face(label.face);
                let color = label.color.opacity(opacity);
                let size = *size * view.scale;
                paint_text(window, font, size, &label.text, view.place(label.at), label.anchor, label.middle, color, None);
            }
            Self::Reach { .. } => {}
        }
    }

    /// Whether the point is on the painted shape, or within a `Reach`.
    fn holds(&self, (x, y): (f32, f32), scale: f32, pen: &Pen) -> bool {
        match self {
            Self::Path { steps, fill, stroke } => {
                let runs = flatten(steps);
                fill.is_some() && inside(&runs, (x, y))
                    || stroke.is_some_and(|stroke| near(&runs, (x, y), stroke.width / 2.))
            }
            Self::Reach { steps, width } => near(&flatten(steps), (x, y), width / scale / 2.),
            Self::Circle { at, radius, stroke, .. } => {
                (x - at.0).hypot(y - at.1) <= radius + stroke.map_or(0., |stroke| stroke.width / 2.)
            }
            Self::Rect { .. } | Self::Text(_) => {
                let (left, top, right, bottom) = self.bounds(pen);
                (left..=right).contains(&x) && (top..=bottom).contains(&y)
            }
        }
    }

    /// The shape's box, (left, top, right, bottom), without its stroke. Text is measured by its
    /// characters.
    fn bounds(&self, pen: &Pen) -> (f32, f32, f32, f32) {
        match self {
            Self::Path { steps, .. } | Self::Reach { steps, .. } => flatten(steps)
                .into_iter()
                .flatten()
                .fold(EMPTY, |(left, top, right, bottom), (x, y)| (left.min(x), top.min(y), right.max(x), bottom.max(y))),
            Self::Circle { at, radius, .. } => (at.0 - radius, at.1 - radius, at.0 + radius, at.1 + radius),
            Self::Rect { at, size, .. } => (at.0, at.1, at.0 + size.0, at.1 + size.1),
            Self::Text(label) => {
                let text = pen.face(label.face).1.as_f32();
                let width = label.text.chars().count() as f32 * text * if label.face == Face::Code { 0.6 } else { 0.54 };
                let left = match label.anchor {
                    Anchor::Start => label.at.0,
                    Anchor::Middle => label.at.0 - width / 2.,
                    Anchor::End => label.at.0 - width,
                };
                let top = label.at.1 - text * if label.middle { 0.65 } else { 0.95 };
                (left, top, left + width, top + text * 1.25)
            }
        }
    }
}

const EMPTY: (f32, f32, f32, f32) = (f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY);

/// A path as straight runs, curves in 24 pieces.
fn flatten(steps: &[Step]) -> Vec<Vec<(f32, f32)>> {
    let mut runs: Vec<Vec<(f32, f32)>> = Vec::new();
    for step in steps {
        match *step {
            Step::Move(x, y) => runs.push(vec![(x, y)]),
            Step::Line(x, y) => {
                if let Some(run) = runs.last_mut() {
                    run.push((x, y));
                }
            }
            Step::Cubic(a, b, to) => {
                let Some(run) = runs.last_mut() else { continue };
                let Some(&from) = run.last() else { continue };
                run.extend((1..=24).map(|index| {
                    let t = index as f32 / 24.;
                    let u = 1. - t;
                    let blend = |p: f32, a: f32, b: f32, q: f32| u * u * u * p + 3. * u * u * t * a + 3. * u * t * t * b + t * t * t * q;
                    (blend(from.0, a.0, b.0, to.0), blend(from.1, a.1, b.1, to.1))
                }));
            }
            Step::Close => {
                if let Some(run) = runs.last_mut() {
                    let first = run[0];
                    run.push(first);
                }
            }
        }
    }
    runs
}

/// Even-odd, over every run at once.
fn inside(runs: &[Vec<(f32, f32)>], (x, y): (f32, f32)) -> bool {
    let mut odd = false;
    for run in runs {
        for index in 0..run.len() {
            let ((x0, y0), (x1, y1)) = (run[index], run[(index + 1) % run.len()]);
            if (y0 > y) != (y1 > y) && x < x0 + (y - y0) / (y1 - y0) * (x1 - x0) {
                odd = !odd;
            }
        }
    }
    odd
}

fn near(runs: &[Vec<(f32, f32)>], (x, y): (f32, f32), reach: f32) -> bool {
    runs.iter().flat_map(|run| run.windows(2)).any(|pair| {
        let ((x0, y0), (x1, y1)) = (pair[0], pair[1]);
        let (dx, dy) = (x1 - x0, y1 - y0);
        let length = dx * dx + dy * dy;
        let t = if length > 0. { (((x - x0) * dx + (y - y0) * dy) / length).clamp(0., 1.) } else { 0. };
        (x - x0 - t * dx).hypot(y - y0 - t * dy) <= reach
    })
}

impl Mark {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>, shapes: Vec<Shape>) -> Self {
        Self { id: id.into(), label: label.into(), shapes, fixed: false }
    }

    /// A mark that is only read.
    pub fn fixed(mut self, fixed: bool) -> Self {
        self.fixed = fixed;
        self
    }

    /// The mark's box in the scene's units, as the browser's focus outline takes it.
    pub fn bounds(&self, pen: &Pen) -> (f32, f32, f32, f32) {
        self.shapes.iter().fold(EMPTY, |(left, top, right, bottom), shape| {
            let (x0, y0, x1, y1) = shape.bounds(pen);
            (left.min(x0), top.min(y0), right.max(x1), bottom.max(y1))
        })
    }
}

impl Scene {
    /// Paints the ground, each mark at the opacity `dim` gives it, then what stands over them.
    pub fn paint(&self, view: &View, pen: &Pen, window: &mut Window, dim: impl Fn(&Mark) -> f32) {
        for shape in &self.ground {
            shape.paint(view, pen, 1., window);
        }
        for mark in &self.marks {
            let opacity = dim(mark);
            for shape in &mark.shapes {
                shape.paint(view, pen, opacity, window);
            }
        }
        for shape in &self.over {
            shape.paint(view, pen, 1., window);
        }
    }

    /// The topmost mark under a point in the scene's units, drawn at `scale`.
    pub fn hit(&self, at: (f32, f32), scale: f32, pen: &Pen) -> Option<&Mark> {
        self.marks.iter().rev().find(|mark| mark.shapes.iter().any(|shape| shape.holds(at, scale, pen)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pen() -> Pen {
        Pen { faces: std::array::from_fn(|_| (font("Sans"), px(12.))) }
    }

    #[test]
    fn the_topmost_mark_answers_and_a_thin_line_is_easy_to_reach() {
        let ink = gpui_kit::black();
        let steps = vec![Step::Move(0., 0.), Step::Line(100., 0.)];
        let scene = Scene {
            ground: Vec::new(),
            marks: vec![
                Mark::new("area", "Area", vec![Shape::Path {
                    steps: vec![Step::Move(0., -50.), Step::Line(100., -50.), Step::Line(100., 50.), Step::Line(0., 50.), Step::Close],
                    fill: Some(ink),
                    stroke: None,
                }]),
                Mark::new("line", "Line", vec![
                    Shape::Reach { steps: steps.clone(), width: 24. },
                    Shape::Path { steps, fill: None, stroke: Some(Stroke::new(ink, 1.)) },
                ]),
                Mark::new("dot", "Dot", vec![Shape::Circle { at: (50., 0.), radius: 5., fill: Some(ink), stroke: None }]),
            ],
            ..Default::default()
        };
        let at = |x, y, scale| scene.hit((x, y), scale, &pen()).map(|mark| mark.id.to_string());
        assert_eq!(at(50., 3., 1.).as_deref(), Some("dot"));
        assert_eq!(at(20., 11., 1.).as_deref(), Some("line"));
        assert_eq!(at(20., 20., 1.).as_deref(), Some("area"));
        // Twice the scale halves the reach in the drawing's own units.
        assert_eq!(at(20., 11., 2.).as_deref(), Some("area"));
        assert_eq!(at(20., 80., 1.), None);
        assert_eq!(scene.marks[2].bounds(&pen()), (45., -5., 55., 5.));
    }
}
