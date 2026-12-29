//! WorkflowDiagram: the web's `workflow.ts`: tasks with their state, their ports and the
//! channels between them, in a viewport the person moves.
use super::VisualizationSize;
use super::chart_paint::Anchor;
use super::diagram::{DiagramDirection, Ranks};
use super::mark_list::{Choice, Listed, disclosure, rows};
use super::pan_zoom::{Drawing, SceneBounds};
use super::scene::{Face, Label, Mark, Scene, Shape, Stroke, Trail};
use super::scene_viewport::SceneViewport;
use super::visualization::{SelectedChange, refusal, short, unique};
use crate::base::Tone;
use crate::{Appearance, SeriesRole, TextRole};
use gpui_kit::{
    App, ElementId, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, SharedString,
    Styled as _, TestSupportExt as _, Window, div,
};
use std::collections::HashMap;
use std::rc::Rc;

/// Which side of a task a port is on.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WorkflowSide {
    Input,
    Output,
}

/// A named end for channels on a task.
#[derive(Clone, Debug)]
pub struct WorkflowPort {
    id: SharedString,
    label: SharedString,
    side: WorkflowSide,
}

impl WorkflowPort {
    /// A port that channels arrive at.
    pub fn input(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self { id: id.into(), label: label.into(), side: WorkflowSide::Input }
    }

    /// A port that channels leave from.
    pub fn output(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self { id: id.into(), label: label.into(), side: WorkflowSide::Output }
    }
}

/// A task and the state it is in.
#[derive(Clone, Debug)]
pub struct WorkflowNode {
    id: SharedString,
    label: SharedString,
    state: SharedString,
    description: Option<SharedString>,
    progress: Option<f32>,
    tone: Tone,
    ports: Vec<WorkflowPort>,
}

impl WorkflowNode {
    /// Creates a task with one input and one output.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>, state: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            state: state.into(),
            description: None,
            progress: None,
            tone: Tone::Neutral,
            ports: vec![WorkflowPort::input("in", "Input"), WorkflowPort::output("out", "Output")],
        }
    }

    /// A line under the state.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// How much of the task is done, from 0 to 100.
    pub fn progress(mut self, progress: f32) -> Self {
        self.progress = Some(progress);
        self
    }

    /// The colour of the state.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// The task's own ports, instead of one input and one output.
    pub fn ports(mut self, ports: impl IntoIterator<Item = WorkflowPort>) -> Self {
        self.ports = ports.into_iter().collect();
        self
    }

    fn name(&self) -> String {
        let progress = self.progress.map(|progress| format!("{}%", progress.round()));
        let parts = [Some(self.label.to_string()), Some(self.state.to_string()), self.description.clone().map(Into::into), progress];
        parts.into_iter().flatten().filter(|part: &String| !part.is_empty()).collect::<Vec<_>>().join(", ")
    }
}

/// A channel from one task to another.
#[derive(Clone, Debug)]
pub struct WorkflowEdge {
    id: SharedString,
    label: SharedString,
    source: SharedString,
    target: SharedString,
    source_port: Option<SharedString>,
    target_port: Option<SharedString>,
    bus: Option<SharedString>,
    active: bool,
    packet_label: Option<SharedString>,
}

impl WorkflowEdge {
    /// Creates a channel between the first ports of two tasks.
    pub fn new(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        source: impl Into<SharedString>,
        target: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            source: source.into(),
            target: target.into(),
            source_port: None,
            target_port: None,
            bus: None,
            active: false,
            packet_label: None,
        }
    }

    /// The output it leaves from.
    pub fn source_port(mut self, port: impl Into<SharedString>) -> Self {
        self.source_port = Some(port.into());
        self
    }

    /// The input it arrives at.
    pub fn target_port(mut self, port: impl Into<SharedString>) -> Self {
        self.target_port = Some(port.into());
        self
    }

    /// The bus it runs in. The channels of a bus run side by side under its name.
    pub fn bus(mut self, bus: impl Into<SharedString>) -> Self {
        self.bus = Some(bus.into());
        self
    }

    /// Something runs through it: a packet moves along it while the diagram plays.
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    /// Names the packet.
    pub fn packet_label(mut self, label: impl Into<SharedString>) -> Self {
        self.packet_label = Some(label.into());
        self
    }
}

/// The tasks of a workflow and the channels between them.
#[derive(Clone, Debug, Default)]
pub struct WorkflowData {
    nodes: Vec<WorkflowNode>,
    edges: Vec<WorkflowEdge>,
}

impl WorkflowData {
    pub fn new(nodes: impl IntoIterator<Item = WorkflowNode>, edges: impl IntoIterator<Item = WorkflowEdge>) -> Self {
        Self { nodes: nodes.into_iter().collect(), edges: edges.into_iter().collect() }
    }
}

/// A channel's line, its arrow and where its bus is named.
struct Channel {
    line: Trail,
    arrow: Trail,
    label: (f32, f32),
    /// Its place among the channels of its bus.
    index: usize,
}

/// Where everything goes, in pixels at a scale of one.
struct Layout {
    unit: f32,
    width: f32,
    height: f32,
    node: (f32, f32),
    nodes: Vec<(f32, f32)>,
    ports: Vec<Vec<(f32, f32)>>,
    channels: Vec<Channel>,
}

impl Layout {
    fn new(data: &WorkflowData, direction: DiagramDirection, unit: f32) -> Result<Self, &'static str> {
        let ids = data.nodes.iter().map(|node| &node.id).chain(data.edges.iter().map(|edge| &edge.id));
        unique(ids, "Each task and each channel needs its own id.")?;
        for node in &data.nodes {
            unique(node.ports.iter().map(|port| &port.id), "Each port of a task needs its own id.")?;
            if !node.progress.is_none_or(f32::is_finite) {
                return Err("A task's progress must be a number.");
            }
        }
        let index: HashMap<&SharedString, usize> = data.nodes.iter().enumerate().map(|(index, node)| (&node.id, index)).collect();
        let place = |id: &SharedString| index.get(id).copied().ok_or("A channel names a task that is not there.");
        let ends = data
            .edges
            .iter()
            .map(|edge| Ok((place(&edge.source)?, place(&edge.target)?)))
            .collect::<Result<Vec<_>, &'static str>>()?;
        let ranks = Ranks::new(data.nodes.len(), &ends);
        let (levels, lanes) = (ranks.counts.len() as f32, ranks.counts.iter().copied().max().unwrap_or(0).max(1) as f32);
        let right = direction == DiagramDirection::Right;
        let node = (unit * 7., unit * 3.5);
        let gap = unit * 2.;
        let (columns, lines) = if right { (levels, lanes) } else { (lanes, levels) };
        let mut lane = vec![0usize; ranks.counts.len()];
        let nodes: Vec<(f32, f32)> = ranks
            .rank
            .iter()
            .map(|&rank| {
                let (along, across) = (rank as f32, lane[rank] as f32);
                lane[rank] += 1;
                let (column, line) = if right { (along, across) } else { (across, along) };
                (gap + column * (node.0 + gap), gap + line * (node.1 + gap))
            })
            .collect();

        // Where the port at `at` among the ones of its side stands.
        let spot = |task: usize, side: WorkflowSide, at: usize| {
            let count = data.nodes[task].ports.iter().filter(|port| port.side == side).count();
            let fraction = (at + 1) as f32 / (count + 1) as f32;
            let far = side == WorkflowSide::Output;
            let (x, y) = nodes[task];
            match (right, far) {
                (true, _) => (x + if far { node.0 } else { 0. }, y + node.1 * fraction),
                (false, _) => (x + node.0 * fraction, y + if far { node.1 } else { 0. }),
            }
        };
        let port = |task: usize, side: WorkflowSide, id: &Option<SharedString>| {
            let mut ports = data.nodes[task].ports.iter().filter(|port| port.side == side);
            let at = match id {
                None => ports.next().map(|_| 0),
                Some(id) => ports.position(|port| port.id == *id),
            };
            at.map(|at| spot(task, side, at)).ok_or("A channel names a port that is not there.")
        };
        let ports = data
            .nodes
            .iter()
            .enumerate()
            .map(|(task, node)| {
                let mut seen = [0usize; 2];
                node.ports
                    .iter()
                    .map(|port| {
                        let at = &mut seen[port.side as usize];
                        *at += 1;
                        spot(task, port.side, *at - 1)
                    })
                    .collect()
            })
            .collect();

        let mut totals: HashMap<&SharedString, (usize, usize)> = HashMap::new();
        for bus in data.edges.iter().filter_map(|edge| edge.bus.as_ref()) {
            totals.entry(bus).or_default().1 += 1;
        }
        let channels = data
            .edges
            .iter()
            .zip(&ends)
            .map(|(edge, &(source, target))| {
                let a = port(source, WorkflowSide::Output, &edge.source_port)?;
                let b = port(target, WorkflowSide::Input, &edge.target_port)?;
                let (index, total) = match edge.bus.as_ref().and_then(|bus| totals.get_mut(bus)) {
                    Some((next, total)) => {
                        *next += 1;
                        (*next - 1, *total)
                    }
                    None => (0, 1),
                };
                // The channels of a bus share the corridor, however many they are.
                let offset = if total > 1 { (index as f32 / (total - 1) as f32 - 0.5) * gap * 0.6 } else { 0. };
                let half = unit / 2.;
                let start = Trail::new(a.0, a.1);
                let line = match (right, if right { b.0 <= a.0 } else { b.1 <= a.1 }) {
                    (true, true) => {
                        let rail = a.1.min(b.1) - gap * 0.5 - offset;
                        start.h(a.0 + half).v(rail).h(b.0 - half).v(b.1).h(b.0)
                    }
                    (false, true) => {
                        let rail = a.0.min(b.0) - gap * 0.5 - offset;
                        start.v(a.1 + half).h(rail).v(b.1 - half).h(b.0).v(b.1)
                    }
                    (true, false) => start.h((a.0 + b.0) / 2. + offset).v(b.1).h(b.0),
                    (false, false) => start.v((a.1 + b.1) / 2. + offset).h(b.0).v(b.1),
                };
                let arrow = if right {
                    Trail::new(b.0 - 7., b.1 - 4.).l(b.0, b.1).l(b.0 - 7., b.1 + 4.)
                } else {
                    Trail::new(b.0 - 4., b.1 - 7.).l(b.0, b.1).l(b.0 + 4., b.1 - 7.)
                };
                Ok(Channel { line, arrow, label: ((a.0 + b.0) / 2., a.1.min(b.1) - 12.), index })
            })
            .collect::<Result<Vec<_>, &'static str>>()?;
        Ok(Self {
            unit,
            width: columns * (node.0 + gap) + gap,
            height: lines * (node.1 + gap) + gap,
            node,
            nodes,
            ports,
            channels,
        })
    }

    /// The task and some room around it, for the camera to aim at.
    fn around(&self, task: usize) -> SceneBounds {
        let (x, y) = self.nodes[task];
        SceneBounds::new(x - 24., y - 24., self.node.0 + 48., self.node.1 + 48.)
    }

    /// The drawing; `phase` is the packets' place on their way, while they move.
    fn scene(&self, a: &Appearance, data: &WorkflowData, selected: Option<&SharedString>, reach: bool, phase: Option<f32>) -> Scene {
        let palette = a.palette();
        let (ink, muted) = (palette.ink.gpui(), palette.muted.gpui());
        let (surface, edge) = (palette.raised.gpui(), palette.border_muted().gpui());
        let packet = a.series_color(SeriesRole::One).gpui();
        let unit = self.unit;

        let mut marks = Vec::new();
        for (channel, at) in data.edges.iter().zip(&self.channels) {
            let chosen = selected == Some(&channel.id);
            let color = if chosen { ink } else { muted };
            let mut shapes = Vec::new();
            if reach {
                shapes.push(at.line.reach());
            }
            shapes.push(at.line.clone().stroke(Stroke::new(color, if chosen { 2. } else { 1.25 })));
            shapes.push(at.arrow.clone().stroke(Stroke::new(color, 1.)));
            if let Some(bus) = channel.bus.as_ref().filter(|_| at.index == 0) {
                shapes.push(Shape::Text(Label::new(short(bus, 9), at.label, muted).anchor(Anchor::Middle)));
            }
            if let Some(phase) = phase.filter(|_| channel.active) {
                let (x, y) = at.line.along(phase);
                shapes.push(Shape::Circle { at: (x, y), radius: 3., fill: Some(packet), stroke: None });
                if let Some(label) = &channel.packet_label {
                    shapes.push(Shape::Text(Label::new(short(label, 12), (x, y - 8.), ink)));
                }
            }
            let name = format!("{}: {} to {}", channel.label, channel.source, channel.target);
            marks.push(Mark::new(channel.id.clone(), name, shapes));
        }

        let (width, height) = self.node;
        let inset = unit * 0.375;
        let room = width - inset * 2.;
        // The characters a line has room for, at so many units each.
        let columns = |character: f32| ((room / character) as usize).max(8);
        for ((node, &(x, y)), ports) in data.nodes.iter().zip(&self.nodes).zip(&self.ports) {
            let chosen = selected == Some(&node.id);
            let text = |words: String, line: f32, color| Label::new(words, (x + inset, y + line), color);
            let state = match node.tone {
                Tone::Neutral => muted,
                tone => crate::base::feedback::colors(a, tone).foreground.gpui(),
            };
            let mut shapes = vec![
                Shape::Rect {
                    at: (x, y),
                    size: self.node,
                    radius: unit * 0.125,
                    fill: Some(surface),
                    stroke: Some(if chosen { Stroke::new(ink, 2.) } else { Stroke::new(muted, 1.) }),
                },
                Shape::Text(text(short(&node.label, columns(9.)), unit * 0.9, ink).face(Face::Title)),
                Shape::Text(text(short(&node.state, 24), unit * 1.7, state)),
            ];
            if let Some(description) = &node.description {
                shapes.push(Shape::Text(text(short(description, columns(7.)), unit * 2.4, muted)));
            }
            if let Some(progress) = node.progress {
                let bar = |width: f32, color| Shape::Rect {
                    at: (x + inset, y + height - unit * 0.45),
                    size: (width, unit * 0.125),
                    radius: 0.,
                    fill: Some(color),
                    stroke: None,
                };
                shapes.push(bar(room, edge));
                shapes.push(bar(room * progress.clamp(0., 100.) / 100., ink));
            }
            shapes.extend(ports.iter().map(|&at| Shape::Circle {
                at,
                radius: 3.,
                fill: Some(surface),
                stroke: Some(Stroke::new(muted, 1.)),
            }));
            marks.push(Mark::new(node.id.clone(), node.name(), shapes));
        }
        Scene { ground: Vec::new(), marks, ..Default::default() }
    }
}

/// A workflow's tasks, states and channels, as the web's WorkflowDiagram.
#[derive(IntoElement)]
pub struct WorkflowDiagram {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    data: WorkflowData,
    direction: DiagramDirection,
    selected: Option<SharedString>,
    focused: Option<SharedString>,
    interactive: bool,
    playing: bool,
    size: VisualizationSize,
    on_selected_change: Option<SelectedChange>,
}

impl WorkflowDiagram {
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>, label: impl Into<SharedString>, data: WorkflowData) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            data,
            direction: DiagramDirection::Right,
            selected: None,
            focused: None,
            interactive: false,
            playing: false,
            size: VisualizationSize::Md,
            on_selected_change: None,
        }
    }

    /// Which way the work goes; to the right by default.
    pub fn direction(mut self, direction: DiagramDirection) -> Self {
        self.direction = direction;
        self
    }

    /// The selected task or channel; the application keeps the selection.
    pub fn selected(mut self, id: impl Into<SharedString>) -> Self {
        self.selected = Some(id.into());
        self
    }

    /// Aims the camera at this task. Omitted, the workflow is whole.
    pub fn focused(mut self, id: impl Into<SharedString>) -> Self {
        self.focused = Some(id.into());
        self
    }

    /// Selects with the pointer and the keyboard; `false` by default.
    pub fn interactive(mut self, interactive: bool) -> Self {
        self.interactive = interactive;
        self
    }

    /// Moves a packet along each active channel; `false` by default. Reduced motion stops it.
    pub fn playing(mut self, playing: bool) -> Self {
        self.playing = playing;
        self
    }

    /// The viewport's height in md controls, relative to Density; `Md` by default.
    pub fn size(mut self, size: VisualizationSize) -> Self {
        self.size = size;
        self
    }

    /// Reports the task or channel a click or a key selects.
    pub fn on_selected_change(mut self, change: impl Fn(SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_selected_change = Some(Rc::new(change));
        self
    }
}

impl RenderOnce for WorkflowDiagram {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = self.appearance.for_app(cx);
        let s = a.spatial();
        let layout = match Layout::new(&self.data, self.direction, s.control_height_md().as_f32().round()) {
            Ok(layout) => layout,
            Err(reason) => return refusal(&a, self.id, self.label, reason),
        };
        let (data, selected, interactive) = (Rc::new(self.data), self.selected, self.interactive);
        let select = self.on_selected_change.filter(|_| interactive);
        let focus = self
            .focused
            .and_then(|id| data.nodes.iter().position(|node| node.id == id))
            .map(|task| layout.around(task));
        let size = (layout.width, layout.height);
        let moves = self.playing && data.edges.iter().any(|edge| edge.active);

        let choice = if interactive {
            Choice::Interactive { selected: selected.clone(), select: select.clone() }
        } else {
            Choice::Fixed
        };
        let lists = || {
            let tasks = data.nodes.iter().map(|node| Listed {
                id: node.id.clone(),
                label: node.label.clone(),
                detail: match node.progress {
                    Some(progress) => div().child(format!("{}, {progress}%", node.state)),
                    None => div().child(node.state.clone()),
                }
                .into_any_element(),
            });
            let mut lists = vec![rows(&a, &self.id, format!("{} tasks", self.label), tasks.collect(), &choice)];
            if !data.edges.is_empty() {
                let name = |id: &SharedString| {
                    data.nodes.iter().find(|node| node.id == *id).map_or_else(|| id.clone(), |node| node.label.clone())
                };
                let channels = data.edges.iter().map(|edge| Listed {
                    id: edge.id.clone(),
                    label: edge.label.clone(),
                    detail: div()
                        .flex()
                        .items_center()
                        .child(format!("{} ", name(&edge.source)))
                        .child(crate::text_arrow(&a, TextRole::Caption))
                        .child(format!(" {}", name(&edge.target)))
                        .into_any_element(),
                });
                lists.push(rows(&a, &self.id, format!("{} channels", self.label), channels.collect(), &choice));
            }
            lists
        };
        let title = format!("Explore data ({})", data.nodes.len() + data.edges.len());
        let explore = disclosure(&a, &self.id, title, lists, window, cx).mt(s.gap_md());

        let drawing = {
            let ports = data.nodes.iter().flat_map(|node| &node.ports).map(|port| port.label.clone());
            let names = layout.ports.iter().flatten().copied().zip(ports).collect();
            let (a, data, chosen) = (a.clone(), data.clone(), selected.clone());
            Drawing {
                scene: Rc::new(move |scale, phase| (layout.scene(&a, &data, chosen.as_ref(), interactive, phase), scale)),
                selected: selected.unwrap_or_default(),
                select,
                playing: moves.then_some(2.),
                names,
            }
        };
        div()
            .id(self.id.clone())
            .test_support()
            .relative()
            .min_w_0()
            .w_full()
            .child(
                a.text(TextRole::Body)
                    .mb(s.gap_md())
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(a.palette().ink.gpui())
                    .child(self.label.clone()),
            )
            .child(SceneViewport::drawing(&a, (self.id, "scene"), self.label, size, drawing).focus(focus).size(self.size))
            .child(explore)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data(edges: Vec<WorkflowEdge>) -> WorkflowData {
        WorkflowData::new(
            [WorkflowNode::new("a", "Extract", "complete"), WorkflowNode::new("b", "Load", "running").progress(40.4)],
            edges,
        )
    }

    #[test]
    fn tasks_follow_their_channels_and_a_channel_back_goes_around() {
        let forth = WorkflowEdge::new("ab", "Rows", "a", "b");
        let layout = Layout::new(&data(vec![forth.clone()]), DiagramDirection::Right, 32.).unwrap();
        assert_eq!((layout.width, layout.height), (640., 240.));
        assert_eq!(layout.nodes, [(64., 64.), (352., 64.)]);
        assert_eq!(layout.channels[0].line.along(0.), (288., 120.));
        assert_eq!(layout.channels[0].line.along(1.), (352., 120.));
        let both = Layout::new(&data(vec![forth, WorkflowEdge::new("ba", "Retry", "b", "a")]), DiagramDirection::Right, 32.).unwrap();
        // A cycle keeps its tasks apart; the way back runs over them.
        assert_eq!(both.nodes, [(64., 64.), (352., 64.)]);
        assert_eq!(both.channels[1].line.along(0.5).1, 88.);
    }

    #[test]
    fn a_bus_spreads_its_channels_inside_the_corridor() {
        let edges = (0..5).map(|index| WorkflowEdge::new(format!("e{index}"), "Rows", "a", "b").bus("events")).collect();
        let layout = Layout::new(&data(edges), DiagramDirection::Down, 32.).unwrap();
        let middles: Vec<f32> = layout.channels.iter().map(|channel| channel.index as f32).collect();
        assert_eq!(middles, [0., 1., 2., 3., 4.]);
        assert_eq!((layout.width, layout.height), (352., 416.));
    }

    #[test]
    fn a_channel_to_nowhere_and_a_missing_port_are_refused() {
        assert!(Layout::new(&data(vec![WorkflowEdge::new("e", "Rows", "a", "c")]), DiagramDirection::Right, 32.).is_err());
        let port = WorkflowEdge::new("e", "Rows", "a", "b").source_port("errors");
        assert!(Layout::new(&data(vec![port]), DiagramDirection::Right, 32.).is_err());
        assert_eq!(data(vec![]).nodes[1].name(), "Load, running, 40%");
    }
}
