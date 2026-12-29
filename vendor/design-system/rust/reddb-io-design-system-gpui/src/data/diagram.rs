//! Diagram: the web's `Diagram.svelte` and `diagram.ts`: steps in ranks, joined by arrows.
use super::chart_paint::Anchor;
use super::scene::{Face, Label, Mark, Scene, Shape, Stroke, Trail};
use super::visualization::{Drawn, Frame, Row, SelectedChange, Stage, VisualizationSize, short, tint, unique};
use crate::{Appearance, SeriesRole};
use gpui_kit::{App, ElementId, IntoElement, Pixels, RenderOnce, SharedString, Window};
use std::rc::Rc;

/// The way a diagram reads.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum DiagramDirection {
    #[default]
    Right,
    Down,
}

/// What a node is, which gives it its outline.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum DiagramNodeKind {
    #[default]
    Process,
    Decision,
    Store,
    Terminal,
}

impl DiagramNodeKind {
    fn name(self) -> &'static str {
        match self {
            Self::Process => "process",
            Self::Decision => "decision",
            Self::Store => "store",
            Self::Terminal => "terminal",
        }
    }
}

/// A step of the diagram.
#[derive(Clone, Debug)]
pub struct DiagramNode {
    id: SharedString,
    label: SharedString,
    kind: DiagramNodeKind,
    description: Option<SharedString>,
    role: Option<SeriesRole>,
}

impl DiagramNode {
    /// Creates a step; edges name it by `id`.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self { id: id.into(), label: label.into(), kind: DiagramNodeKind::Process, description: None, role: None }
    }

    /// A process (the default), a decision, a store or a terminal.
    pub fn kind(mut self, kind: DiagramNodeKind) -> Self {
        self.kind = kind;
        self
    }

    /// A second line under the name.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Tints the step with a series role. Omitted, it is neutral.
    pub fn series(mut self, role: SeriesRole) -> Self {
        self.role = Some(role);
        self
    }
}

/// An arrow between two steps.
#[derive(Clone, Debug)]
pub struct DiagramEdge {
    id: SharedString,
    label: SharedString,
    source: SharedString,
    target: SharedString,
    dashed: bool,
}

impl DiagramEdge {
    /// Creates an arrow from the step `source` to the step `target`.
    pub fn new(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        source: impl Into<SharedString>,
        target: impl Into<SharedString>,
    ) -> Self {
        Self { id: id.into(), label: label.into(), source: source.into(), target: target.into(), dashed: false }
    }

    /// Draws the arrow in dashes, for an optional or asynchronous path.
    pub fn dashed(mut self, dashed: bool) -> Self {
        self.dashed = dashed;
        self
    }
}

/// Stable ranks; the steps of a cycle keep distinct positions instead of overlapping.
pub(super) struct Ranks {
    pub rank: Vec<usize>,
    pub counts: Vec<usize>,
}

impl Ranks {
    pub fn new(nodes: usize, edges: &[(usize, usize)]) -> Self {
        let mut degree = vec![0usize; nodes];
        for &(_, target) in edges {
            degree[target] += 1;
        }
        let mut rank = vec![0usize; nodes];
        let mut queue: Vec<usize> = (0..nodes).filter(|&node| degree[node] == 0).collect();
        let mut next = 0;
        while let Some(&node) = queue.get(next) {
            next += 1;
            for &(_, target) in edges.iter().filter(|edge| edge.0 == node) {
                rank[target] = rank[target].max(rank[node] + 1);
                degree[target] -= 1;
                if degree[target] == 0 {
                    queue.push(target);
                }
            }
        }
        let mut free = queue.iter().map(|&node| rank[node] + 1).max().unwrap_or(0);
        for node in 0..nodes {
            if degree[node] > 0 {
                rank[node] = free;
                free += 1;
            }
        }
        let mut counts = vec![0; rank.iter().max().map_or(1, |last| last + 1)];
        for &rank in &rank {
            counts[rank] += 1;
        }
        Self { rank, counts }
    }

    /// The drawing's width and height in md controls.
    fn units(&self, direction: DiagramDirection) -> (f32, f32) {
        let (levels, lanes) = (self.counts.len() as f32, self.counts.iter().copied().max().unwrap_or(0).max(1) as f32);
        let ((columns, rows), gap) = match direction {
            DiagramDirection::Right => ((levels, lanes), 2.),
            DiagramDirection::Down => ((lanes, levels), 3.5),
        };
        (columns * 5.5 + (columns - 1.) * 3.5 + 2., rows * 2.25 + (rows - 1.) * gap + 2.)
    }

    /// The steps' centres. Bounded gaps: a large stage never stretches a small diagram.
    fn centres(&self, width: f32, height: f32, direction: DiagramDirection, unit: f32) -> Vec<(f32, f32)> {
        let (columns, rows) = self.units(direction);
        let (node_width, node_height) = (unit * NODE.0, unit * NODE.1);
        let (drawing_width, drawing_height) = (columns * unit, rows * unit);
        let left = ((width - drawing_width) / 2.).max(0.) + unit;
        let top = ((height - drawing_height) / 2.).max(0.) + unit;
        let mut lane = vec![0usize; self.counts.len()];
        self.rank
            .iter()
            .map(|&rank| {
                let across = lane[rank] as f32 - (self.counts[rank] as f32 - 1.) / 2.;
                lane[rank] += 1;
                let along = rank as f32;
                match direction {
                    DiagramDirection::Right => (
                        left + along * (node_width + unit * 3.5) + node_width / 2.,
                        top + drawing_height / 2. - unit + across * (node_height + unit * 2.),
                    ),
                    DiagramDirection::Down => (
                        left + drawing_width / 2. - unit + across * (node_width + unit * 3.5),
                        top + along * (node_height + unit * 3.5) + node_height / 2.,
                    ),
                }
            })
            .collect()
    }
}

/// A step's width and height, in md controls.
const NODE: (f32, f32) = (5.5, 2.25);

/// An arrow's line, its head, and where its name stands.
struct Connection {
    line: Trail,
    head: Trail,
    label: (f32, f32),
    anchor: Anchor,
}

/// Joins two steps with rounded elbows; an arrow that goes back takes a rail beside them.
fn connection(a: (f32, f32), b: (f32, f32), direction: DiagramDirection, unit: f32) -> Connection {
    let (half_width, half_height) = (unit * NODE.0 / 2., unit * NODE.1 / 2.);
    let onward = |(x, y): (f32, f32)| Trail::new(x - 6., y - 4.).l(x, y).l(x - 6., y + 4.);
    let downward = |(x, y): (f32, f32)| Trail::new(x - 4., y - 6.).l(x, y).l(x + 4., y - 6.);
    match direction {
        DiagramDirection::Right if b.0 <= a.0 => {
            let (from, to) = ((a.0, a.1 - half_height), (b.0, b.1 - half_height));
            let rail = from.1.min(to.1) - unit / 2.;
            Connection {
                line: Trail::new(from.0, from.1).v(rail).h(to.0).v(to.1),
                head: downward(to),
                label: ((from.0 + to.0) / 2., rail + 14.),
                anchor: Anchor::Middle,
            }
        }
        DiagramDirection::Down if b.1 <= a.1 => {
            let (from, to) = ((a.0 - half_width, a.1), (b.0 - half_width, b.1));
            let rail = from.0.min(to.0) - unit / 2.;
            Connection {
                line: Trail::new(from.0, from.1).h(rail).v(to.1).h(to.0),
                head: onward(to),
                label: (rail, (from.1 + to.1) / 2. - 10.),
                anchor: Anchor::Middle,
            }
        }
        DiagramDirection::Right => {
            let ((sx, sy), (tx, ty)) = ((a.0 + half_width, a.1), (b.0 - half_width, b.1));
            let middle = (sx + tx) / 2.;
            let r = (unit / 4.).min((ty - sy).abs() / 2.);
            let turn = r.copysign(ty - sy);
            let level = sy == ty;
            Connection {
                line: Trail::new(sx, sy)
                    .h(middle - r)
                    .q(middle, sy, middle, sy + turn)
                    .v(ty - turn)
                    .q(middle, ty, middle + r, ty)
                    .h(tx),
                head: onward((tx, ty)),
                label: (if level { middle } else { tx - 10. }, ty - 12.),
                anchor: if level { Anchor::Middle } else { Anchor::End },
            }
        }
        DiagramDirection::Down => {
            let ((sx, sy), (tx, ty)) = ((a.0, a.1 + half_height), (b.0, b.1 - half_height));
            let middle = (sy + ty) / 2.;
            let r = (unit / 4.).min((tx - sx).abs() / 2.);
            let turn = r.copysign(tx - sx);
            let level = sx == tx;
            Connection {
                line: Trail::new(sx, sy)
                    .v(middle - r)
                    .q(sx, middle, sx + turn, middle)
                    .h(tx - turn)
                    .q(tx, middle, tx, middle + r)
                    .v(ty),
                head: downward((tx, ty)),
                label: if level { (sx + unit / 2., middle + 4.) } else { ((sx + tx) / 2., middle - 12.) },
                anchor: if level { Anchor::Start } else { Anchor::Middle },
            }
        }
    }
}

/// Steps and the arrows between them, as the web's Diagram.
#[derive(IntoElement)]
pub struct Diagram {
    frame: Frame,
    nodes: Vec<DiagramNode>,
    edges: Vec<DiagramEdge>,
    direction: DiagramDirection,
}

impl Diagram {
    /// Creates a diagram; the arrows give the steps their ranks.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        nodes: impl IntoIterator<Item = DiagramNode>,
        edges: impl IntoIterator<Item = DiagramEdge>,
    ) -> Self {
        let mut frame = Frame::new(appearance, id, label);
        frame.size = VisualizationSize::Md;
        Self {
            frame,
            nodes: nodes.into_iter().collect(),
            edges: edges.into_iter().collect(),
            direction: DiagramDirection::Right,
        }
    }

    /// Reads to the right (the default) or down.
    pub fn direction(mut self, direction: DiagramDirection) -> Self {
        self.direction = direction;
        self
    }

    fn draw(self) -> (Frame, Result<Drawn, &'static str>) {
        let Self { mut frame, nodes, edges, direction } = self;
        let place = |id: &SharedString| nodes.iter().position(|node| node.id == *id).ok_or("An arrow names a step that is not there.");
        let ends = unique(nodes.iter().map(|node| &node.id), "Each step needs its own id.")
            .and_then(|()| unique(edges.iter().map(|edge| &edge.id), "Each arrow needs its own id."))
            .and_then(|()| edges.iter().map(|edge| Ok((place(&edge.source)?, place(&edge.target)?))).collect::<Result<Vec<_>, _>>());
        let ends = match ends {
            Ok(ends) => ends,
            Err(reason) => return (frame, Err(reason)),
        };
        let scale = match frame.size {
            VisualizationSize::Xs => 0.75,
            VisualizationSize::Sm => 0.875,
            VisualizationSize::Md => 1.,
            VisualizationSize::Lg => 1.125,
            VisualizationSize::Xl => 1.25,
        };
        let ranks = Ranks::new(nodes.len(), &ends);
        let (columns, rows) = ranks.units(direction);
        frame.min_columns = columns * scale;
        frame.rows = Some(rows * scale);

        let mut table: Vec<Row> = nodes
            .iter()
            .map(|node| Row {
                id: node.id.clone(),
                label: node.label.clone(),
                value: node.description.clone().unwrap_or_else(|| node.kind.name().into()),
                description: node.description.clone(),
            })
            .collect();
        table.extend(edges.iter().map(|edge| Row {
            id: edge.id.clone(),
            label: edge.label.clone(),
            value: format!("{} to {}", edge.source, edge.target).into(),
            description: None,
        }));

        let a = &frame.appearance;
        let palette = a.palette();
        let (ink, muted, surface, canvas) = (palette.ink.gpui(), palette.muted.gpui(), palette.raised.gpui(), palette.canvas.gpui());
        let paints: Vec<_> = nodes.iter().map(|node| node.role.map(|role| a.series_color(role).gpui())).collect();
        let scene = move |stage: &Stage| {
            let u = stage.unit * scale;
            let centres = ranks.centres(stage.width, stage.height, direction, u);
            let mut marks = Vec::with_capacity(nodes.len() + edges.len());
            for (edge, &(source, target)) in edges.iter().zip(&ends) {
                let join = connection(centres[source], centres[target], direction, u);
                let active = stage.selected == edge.id;
                let stroke = Stroke::new(if active { ink } else { muted }, if active { 2. } else { 1.25 });
                let line = if edge.dashed { stroke.dashed(5., 5.) } else { stroke };
                marks.push(Mark::new(
                    edge.id.clone(),
                    edge.label.clone(),
                    vec![
                        join.line.reach(),
                        join.line.stroke(line),
                        join.head.stroke(stroke.round()),
                        Shape::Text(Label::new(short(&edge.label, 20), join.label, muted).anchor(join.anchor)),
                    ],
                ));
            }
            let (width, height) = (u * NODE.0, u * NODE.1);
            for ((node, paint), &(x, y)) in nodes.iter().zip(&paints).zip(&centres) {
                let (left, top) = (x - width / 2., y - height / 2.);
                let (right, bottom) = (left + width, top + height);
                let active = stage.selected == node.id;
                let fill = match paint {
                    Some(paint) => tint(*paint, canvas, if active { 0.16 } else { 0.08 }),
                    None if active => tint(ink, canvas, 0.08),
                    None => surface,
                };
                let edge = match paint {
                    _ if active => ink,
                    Some(paint) => tint(*paint, canvas, 0.55),
                    None => tint(ink, canvas, 0.36),
                };
                let stroke = Stroke::new(edge, if active { 2. } else { 1.25 });
                let mut shapes = match node.kind {
                    DiagramNodeKind::Decision => {
                        vec![Trail::new(x, top).l(right, y).l(x, bottom).l(left, y).z().paint(fill, stroke.round())]
                    }
                    DiagramNodeKind::Store => {
                        let lip = u * 0.3;
                        vec![
                            Trail::new(left, top + lip)
                                .q(left, top, x, top)
                                .q(right, top, right, top + lip)
                                .v(bottom - lip)
                                .q(right, bottom, x, bottom)
                                .q(left, bottom, left, bottom - lip)
                                .z()
                                .paint(fill, stroke),
                            Trail::new(left, top + lip)
                                .q(left, top + lip * 2., x, top + lip * 2.)
                                .q(right, top + lip * 2., right, top + lip)
                                .stroke(Stroke::new(edge, 1.)),
                        ]
                    }
                    kind => vec![Shape::Rect {
                        at: (left, top),
                        size: (width, height),
                        radius: if kind == DiagramNodeKind::Terminal { height / 2. } else { u / 4. },
                        fill: Some(fill),
                        stroke: Some(stroke),
                    }],
                };
                let room = |character: f32| ((width - u) / character).floor() as usize;
                let name = short(&node.label, room(7.5));
                let baseline = y + if node.description.is_some() { -3. } else { 5. };
                shapes.push(Shape::Text(Label::new(name, (x, baseline), ink).anchor(Anchor::Middle).face(Face::Label)));
                let mut label = node.label.to_string();
                if let Some(description) = &node.description {
                    let text = short(description, room(6.5));
                    shapes.push(Shape::Text(Label::new(text, (x, y + 18.), muted).anchor(Anchor::Middle)));
                    label = format!("{label}: {description}");
                }
                marks.push(Mark::new(node.id.clone(), label, shapes));
            }
            Scene { ground: Vec::new(), marks, ..Default::default() }
        };
        (frame, Ok(Drawn { scene: Rc::new(scene), rows: table, legend: Vec::new() }))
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

    /// How large the steps are, and so the drawing: 7/8, 1 or 9/8; relative to
    /// Density, `Md` by default.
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

impl RenderOnce for Diagram {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (frame, drawn) = self.draw();
        frame.render(drawn, window, cx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranks_follow_the_arrows_and_a_cycle_never_overlaps() {
        let ranks = Ranks::new(4, &[(0, 1), (0, 2), (1, 3), (2, 3)]);
        assert_eq!(ranks.rank, [0, 1, 1, 2]);
        assert_eq!(ranks.units(DiagramDirection::Right), (3. * 5.5 + 2. * 3.5 + 2., 2. * 2.25 + 2. + 2.));
        let cycle = Ranks::new(3, &[(0, 1), (1, 2), (2, 1)]);
        assert_eq!(cycle.rank, [0, 1, 2]);
        assert_eq!(Ranks::new(0, &[]).counts, [0]);
    }

    #[test]
    fn a_small_diagram_stays_in_the_middle_of_a_wide_stage() {
        let ranks = Ranks::new(2, &[(0, 1)]);
        let centres = ranks.centres(1000., 200., DiagramDirection::Right, 40.);
        assert_eq!((centres[0].0 + centres[1].0) / 2., 500.);
        assert_eq!(centres[1].0 - centres[0].0, 40. * 9.);
        assert_eq!(centres[0].1, 100.);
    }
}
