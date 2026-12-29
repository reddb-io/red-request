//! Graph: the web's `Graph` as its SVG draws it: a network arranged by what is linked, with its
//! communities, a search, and a node in focus. `graph_model` says where everything goes.
use super::chart_paint::Anchor;
use super::explorer::pre;
use super::graph_model::{self as model, Field, Focus, Forest, GraphColor, GraphData, Network, Overlay};
use super::scene::{Label, Mark, Pen, Scene, Shape, Stroke, Trail, View};
use super::visualization::{SelectedChange, mark_targets, refusal};
use crate::base::motion::eased;
use crate::base::{Button, Input, ToggleButton};
use crate::{Appearance, TextRole};
use gpui_kit::component::input::InputState;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    App, Bounds, Context, Div, ElementId, FontWeight, Hsla, InteractiveElement as _, IntoElement, MouseButton,
    MouseDownEvent, MouseExitEvent, MouseMoveEvent, ParentElement as _, Pixels, Point, RenderOnce, Role,
    SharedString, StatefulInteractiveElement as _, Styled as _, Task, TestSupportExt as _, Window, canvas, div, point, px,
};
use serde_json::Value;
use std::cell::Cell;
use std::collections::HashSet;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Nodes and links that are arranged before the frame is drawn. More are arranged beside it.
const AT_ONCE: usize = 1_000;
/// Marks that all take the keyboard. In a larger network only the named nodes and the search do.
const REACHED: usize = 500;
/// Search results shown at once.
const RESULTS: usize = 60;
/// How long the edge of a node that takes the focus swells, as the web's.
const PULSE: Duration = Duration::from_millis(420);

/// A part of a network.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GraphPart {
    Node,
    Edge,
}

/// What a person did to it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GraphAction {
    Click,
    Focus,
}

/// A person pressed a part of the network, or reached it with the keyboard.
#[derive(Clone, Debug, PartialEq)]
pub struct GraphInteraction {
    pub part: GraphPart,
    pub action: GraphAction,
    pub id: SharedString,
    /// The application's own data for that part.
    pub metadata: Option<Value>,
}

/// What a drawing is made from. The same order gives the same drawing.
#[derive(Clone)]
struct Order {
    data: GraphData,
    seed: i64,
    hubs: Option<usize>,
    field: Field,
    closed: Vec<SharedString>,
    open: HashSet<SharedString>,
    grouped: bool,
    bundled: bool,
}

impl Order {
    /// Every node stays where it is: only what is shown of it may change.
    fn arranges_as(&self, other: &Self) -> bool {
        (self.seed, self.hubs, self.field) == (other.seed, other.hubs, other.field)
            && self.closed == other.closed
            && self.data == other.data
    }

    fn draws_as(&self, other: &Self) -> bool {
        (self.grouped, self.bundled) == (other.grouped, other.bundled) && self.open == other.open && self.arranges_as(other)
    }
}

/// Where every node goes, before the deep branches of a large network close.
struct Arranged {
    communities: Vec<(SharedString, GraphColor)>,
    network: Network,
    forest: Forest,
}

struct Prepared {
    arranged: Arc<Arranged>,
    network: Network,
    overlay: Overlay,
}

impl Prepared {
    fn new(order: &Order, arranged: Option<Arc<Arranged>>) -> Result<Self, SharedString> {
        let arranged = match arranged {
            Some(arranged) => arranged,
            None => {
                let network = Network::new(&order.data.nodes, &order.data.edges)?.grouped(order.seed);
                let named = |group: model::Community| (format!("{} ({})", group.label, group.members.len()).into(), group.color);
                let communities = network.communities().into_iter().map(named).collect();
                let (network, forest) = network.close(&order.closed).arrange(order.seed, order.hubs, order.field);
                Arc::new(Arranged { communities, network, forest })
            }
        };
        let network = arranged.network.detailed(&arranged.forest, &order.open, order.field);
        let overlay = Overlay::new(&network, order.grouped, order.bundled);
        Ok(Self { arranged, network, overlay })
    }

    /// The part a mark stands for.
    fn part(&self, mark: &str) -> Option<(GraphPart, usize)> {
        let (part, id) = mark.split_once(':')?;
        match part {
            "node" => self.network.place(id).map(|index| (GraphPart::Node, index)),
            _ => self.network.edges.iter().position(|edge| edge.id == id).map(|index| (GraphPart::Edge, index)),
        }
    }
}

/// How the network looks around the node in focus.
struct Look {
    active: Option<SharedString>,
    shown: Option<SharedString>,
    focus: Focus,
    labels: Vec<model::Label>,
}

/// What part of the drawing is in sight, as the web's `viewBox`: how much of it, and how far
/// from its middle.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Sight {
    ratio: f32,
    x: f32,
    y: f32,
}

impl Default for Sight {
    fn default() -> Self {
        Self { ratio: 1., x: 0., y: 0. }
    }
}

impl Sight {
    fn zoom(self, factor: f32) -> Self {
        Self { ratio: (self.ratio * factor).clamp(0.125, 2.), ..self }
    }

    /// The drawing of `size` in a stage, whole and in its middle at the usual zoom.
    fn view(self, size: (f32, f32), stage: Bounds<Pixels>) -> View {
        let room = (stage.size.width.as_f32(), stage.size.height.as_f32());
        let scale = (room.0 / (size.0 * self.ratio)).min(room.1 / (size.1 * self.ratio)).max(f32::EPSILON);
        let x = room.0 / 2. - (size.0 / 2. + self.x) * scale;
        let y = room.1 / 2. - (size.1 / 2. + self.y) * scale;
        View { origin: stage.origin + point(px(x), px(y)), scale }
    }
}

/// A press that moves the drawing: where the pointer was, and whether it moved.
type Drag = Rc<Cell<Option<(Point<Pixels>, bool)>>>;

struct Held {
    given: Vec<SharedString>,
    closed: Vec<SharedString>,
    open: HashSet<SharedString>,
    focus: Option<SharedString>,
    /// The mark under the pointer.
    over: Option<SharedString>,
    /// The mark the keyboard is on, already reported.
    reached: Option<SharedString>,
    sight: Sight,
    stage: Bounds<Pixels>,
    drag: Drag,
    last: Option<GraphInteraction>,
    pulse: Option<Instant>,
    order: Option<Order>,
    prepared: Option<Result<Rc<Prepared>, SharedString>>,
    /// The arrangement under way. Letting go of it drops its answer.
    arranging: Option<Task<()>>,
    look: Option<Rc<Look>>,
}

impl Held {
    fn new(closed: Vec<SharedString>) -> Self {
        Self {
            given: closed.clone(),
            closed,
            open: HashSet::new(),
            focus: None,
            over: None,
            reached: None,
            sight: Sight::default(),
            stage: Bounds::default(),
            drag: Rc::default(),
            last: None,
            pulse: None,
            order: None,
            prepared: None,
            arranging: None,
            look: None,
        }
    }

    /// Arranges the network again when something about it changed.
    fn prepare(&mut self, order: Order, window: &Window, cx: &mut Context<Self>) {
        if self.order.as_ref().is_some_and(|last| last.draws_as(&order)) {
            return;
        }
        let kept = match (&self.order, &self.prepared) {
            (Some(last), Some(Ok(prepared))) if self.arranging.is_none() && last.arranges_as(&order) => {
                Some(prepared.arranged.clone())
            }
            _ => None,
        };
        self.order = Some(order.clone());
        if kept.is_some() || order.data.nodes.len() + order.data.edges.len() <= AT_ONCE {
            self.arranging = None;
            return self.show(Prepared::new(&order, kept));
        }
        let work = cx.background_executor().spawn(async move { Prepared::new(&order, None) });
        self.arranging = Some(cx.spawn_in(window, async move |held, cx| {
            let prepared = work.await;
            let _ = held.update(cx, |held, cx| {
                held.arranging = None;
                held.show(prepared);
                cx.notify();
            });
        }));
    }

    fn show(&mut self, prepared: Result<Prepared, SharedString>) {
        self.prepared = Some(prepared.map(Rc::new));
        (self.look, self.over) = (None, None);
    }

    fn look(&mut self, prepared: &Prepared, active: Option<SharedString>, field: Field) -> Rc<Look> {
        let under = self.over.as_ref().and_then(|over| over.strip_prefix("node:")).map(|id| SharedString::from(id.to_owned()));
        let shown = active.clone().or(under);
        if let Some(look) = self.look.as_ref().filter(|look| look.active == active && look.shown == shown) {
            return look.clone();
        }
        let focus = prepared.network.focus(shown.as_deref(), field);
        let labels = prepared.network.labels(&focus, active.as_deref(), field);
        let look = Rc::new(Look { active, shown, focus, labels });
        self.look = Some(look.clone());
        look
    }
}

type FocusChange = Rc<dyn Fn(Option<SharedString>, &mut Window, &mut App)>;
type ClosedChange = Rc<dyn Fn(&[SharedString], &mut Window, &mut App)>;
type Interact = Rc<dyn Fn(&GraphInteraction, &mut Window, &mut App)>;

/// A network of nodes and links, with its communities, a search and a node in focus.
#[derive(IntoElement)]
pub struct Graph {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    data: GraphData,
    width: f32,
    height: f32,
    grouped: bool,
    bundled: bool,
    controls: bool,
    searchable: bool,
    show_details: bool,
    focused: Option<Option<SharedString>>,
    collapsed: Vec<SharedString>,
    seed: i64,
    hubs: Option<usize>,
    on_focus: Option<FocusChange>,
    on_collapse: Option<ClosedChange>,
    on_interaction: Option<Interact>,
}

impl Graph {
    /// Creates a network. A node without a community joins the one its links put it in.
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>, data: GraphData) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: "Network graph".into(),
            data,
            width: 640.,
            height: 400.,
            grouped: false,
            bundled: false,
            controls: false,
            searchable: true,
            show_details: false,
            focused: None,
            collapsed: Vec::new(),
            seed: 0,
            hubs: None,
            on_focus: None,
            on_collapse: None,
            on_interaction: None,
        }
    }

    /// The network's accessible name, "Network graph" unless given.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// The width it is arranged for, 640 unless given. It still takes the width it has.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// The height of the drawing, 400 pixels unless given.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// Draws a box around each community, and the links between the boxes.
    pub fn grouped(mut self, grouped: bool) -> Self {
        self.grouped = grouped;
        self
    }

    /// Draws links that run together as one path, up to 1,500 of them.
    pub fn bundled(mut self, bundled: bool) -> Self {
        self.bundled = bundled;
        self
    }

    /// Shows buttons that zoom and fit the drawing.
    pub fn controls(mut self, controls: bool) -> Self {
        self.controls = controls;
        self
    }

    /// Shows the search over the drawing, as it does unless told otherwise.
    pub fn searchable(mut self, searchable: bool) -> Self {
        self.searchable = searchable;
        self
    }

    /// The node in focus, or `None` for none. Without it the graph keeps its own.
    pub fn focused_node(mut self, focused: Option<impl Into<SharedString>>) -> Self {
        self.focused = Some(focused.map(Into::into));
        self
    }

    /// The communities drawn as one node each, sized by their members.
    pub fn collapsed_communities(mut self, communities: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.collapsed = communities.into_iter().map(Into::into).collect();
        self
    }

    /// Another arrangement of the same network. The same seed always gives the same one.
    pub fn layout_seed(mut self, seed: i64) -> Self {
        self.seed = seed;
        self
    }

    /// How many of the main nodes to keep apart, instead of one for each community.
    pub fn hub_count(mut self, hubs: usize) -> Self {
        self.hubs = Some(hubs);
        self
    }

    /// Shows the last part a person used and its data under the drawing.
    pub fn show_details(mut self, details: bool) -> Self {
        self.show_details = details;
        self
    }

    /// Reports the node that takes the focus, or `None` when it is left.
    pub fn on_focused_node_change(mut self, change: impl Fn(Option<SharedString>, &mut Window, &mut App) + 'static) -> Self {
        self.on_focus = Some(Rc::new(change));
        self
    }

    /// Reports the communities that are still closed when one opens.
    pub fn on_collapsed_communities_change(mut self, change: impl Fn(&[SharedString], &mut Window, &mut App) + 'static) -> Self {
        self.on_collapse = Some(Rc::new(change));
        self
    }

    /// Reports what a person presses or reaches with the keyboard.
    pub fn on_interaction(mut self, interact: impl Fn(&GraphInteraction, &mut Window, &mut App) + 'static) -> Self {
        self.on_interaction = Some(Rc::new(interact));
        self
    }
}

/// The drawing, and the names over it.
fn scene(a: &Appearance, prepared: &Prepared, look: &Look, field: Field, swell: f32) -> (Scene, Scene) {
    let p = a.palette();
    let (ink, canvas) = (p.ink.gpui(), p.canvas.gpui());
    let paint = |color: GraphColor| -> Hsla {
        match color {
            GraphColor::Series(role) => a.series_color(role),
            GraphColor::Edge => a.workspace_colors().edge,
            GraphColor::Muted => p.muted,
        }
        .gpui()
    };
    let place = |(x, y): (f64, f64)| {
        let (x, y) = field.place(x, y);
        (x as f32, y as f32)
    };
    let (network, overlay) = (&prepared.network, &prepared.overlay);
    let at = |index: usize| place((network.nodes[index].x, network.nodes[index].y));
    let ground = overlay.groups.iter().map(|group| {
        let (from, to, color) = (place(group.min), place(group.max), paint(group.color));
        Shape::Rect {
            at: from,
            size: (to.0 - from.0, to.1 - from.1),
            radius: 0.,
            fill: Some(color.opacity(0.08)),
            stroke: Some(Stroke::new(color.opacity(0.5), 1.)),
        }
    });
    let edges = network.edges.iter().enumerate().map(|(index, edge)| {
        let (from, to) = (&network.nodes[edge.source], &network.nodes[edge.target]);
        let straight = [at(edge.source), at(edge.target)];
        let bent = overlay.paths.get(&index).map(|points| points.iter().copied().map(place).collect::<Vec<_>>());
        let points = bent.as_deref().unwrap_or(&straight);
        let trail = points[1..].iter().fold(Trail::new(points[0].0, points[0].1), |trail, (x, y)| trail.l(*x, *y));
        let name = edge.label.clone().unwrap_or_else(|| format!("{} to {}", from.label, to.label).into());
        let stroke = Stroke::new(paint(look.focus.edges[index].color), edge.weight.max(1.) as f32);
        Mark::new(format!("edge:{}", edge.id), name, vec![trail.reach(), trail.stroke(stroke)])
    });
    let nodes = network.nodes.iter().zip(&look.focus.nodes).enumerate().map(|(index, (node, shown))| {
        let active = look.active.as_ref() == Some(&node.id);
        let circle = Shape::Circle {
            at: at(index),
            radius: shown.radius as f32,
            fill: Some(paint(shown.color)),
            stroke: Some(if active { Stroke::new(ink, 3. + swell) } else { Stroke::new(canvas, 1.) }),
        };
        Mark::new(format!("node:{}", node.id), format!("{}, community {}", node.label, node.community), vec![circle])
    });
    let names = look.labels.iter().map(|label| {
        Shape::Text(Label::new(label.text.clone(), (label.x as f32, label.y as f32), ink).anchor(Anchor::Middle))
    });
    let drawing = Scene { ground: ground.collect(), marks: edges.chain(nodes).collect(), ..Default::default() };
    (drawing, Scene { ground: names.collect(), marks: Vec::new(), ..Default::default() })
}

/// The marks the keyboard reaches: all of them, or in a large network the named nodes.
fn reachable(scene: &Scene, look: &Look) -> Option<Scene> {
    (scene.marks.len() > REACHED).then(|| {
        let nodes = &scene.marks[look.focus.edges.len()..];
        let named = nodes.iter().zip(&look.focus.nodes).filter(|(_, node)| node.named).map(|(mark, _)| mark.clone());
        Scene { ground: Vec::new(), marks: named.collect(), ..Default::default() }
    })
}

impl RenderOnce for Graph {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance.for_app(cx);
        let s = a.spatial();
        let p = a.palette();
        let (ink, muted, line) = (p.ink.gpui(), p.muted.gpui(), p.border_muted().gpui());
        let part = |name: &'static str| ElementId::from((self.id.clone(), name));
        let size = (self.width, self.height);
        if ![self.width, self.height].iter().all(|side| side.is_finite() && *side > 0.) {
            return refusal(a, self.id, self.label, "A graph needs a width and a height.");
        }
        let field = Field { width: self.width.into(), height: self.height.into(), margin: s.gap_sm().as_f32().into() };
        let held = window.use_keyed_state(part("held"), cx, |_, _| Held::new(self.collapsed.clone()));
        held.update(cx, |held, cx| {
            if held.given != self.collapsed {
                (held.given, held.closed) = (self.collapsed.clone(), self.collapsed.clone());
            }
            let order = Order {
                data: self.data.clone(),
                seed: self.seed,
                hubs: self.hubs,
                field,
                closed: held.closed.clone(),
                open: held.open.clone(),
                grouped: self.grouped,
                bundled: self.bundled,
            };
            held.prepare(order, window, cx);
        });
        let query = window.use_keyed_state(part("query"), cx, |window, cx| InputState::new(window, cx).placeholder("Search nodes"));
        let typed = query.read(cx).value();

        let prepared = match held.read(cx).prepared.clone() {
            Some(Err(reason)) => return refusal(a, self.id, self.label, reason),
            Some(Ok(prepared)) => Some(prepared),
            None => None,
        };
        let active = self.focused.clone().unwrap_or_else(|| held.read(cx).focus.clone());

        let turn_to: FocusChange = {
            let (held, change) = (held.clone(), self.on_focus.clone());
            Rc::new(move |id, window, cx| {
                held.update(cx, |held, cx| {
                    held.pulse = id.as_ref().filter(|_| !cx.reduce_motion()).map(|_| Instant::now());
                    held.focus = id.clone();
                    cx.notify();
                });
                if let Some(change) = &change {
                    change(id, window, cx);
                }
            })
        };
        // What a person did, told to the application and kept for the details.
        let report: Rc<dyn Fn(&Prepared, (GraphPart, usize), GraphAction, &mut Window, &mut App)> = {
            let (held, interact) = (held.clone(), self.on_interaction.clone());
            Rc::new(move |prepared, (part, index), action, window, cx| {
                let network = &prepared.network;
                let (id, metadata) = match part {
                    GraphPart::Node => (&network.nodes[index].id, &network.nodes[index].metadata),
                    GraphPart::Edge => (&network.edges[index].id, &network.edges[index].metadata),
                };
                let interaction = GraphInteraction { part, action, id: id.clone(), metadata: metadata.clone() };
                if let Some(interact) = &interact {
                    interact(&interaction, window, cx);
                }
                held.update(cx, |held, cx| {
                    held.last = Some(interaction);
                    cx.notify();
                });
            })
        };
        let press: Option<SelectedChange> = prepared.clone().map(|prepared| {
            let (held, report, turn_to, change) = (held.clone(), report.clone(), turn_to.clone(), self.on_collapse.clone());
            Rc::new(move |mark: SharedString, window: &mut Window, cx: &mut App| {
                let Some((part, index)) = prepared.part(&mark) else { return };
                report(&prepared, (part, index), GraphAction::Click, window, cx);
                let Some(node) = prepared.network.nodes.get(index).filter(|_| part == GraphPart::Node) else { return };
                if let Some(branch) = &node.branch {
                    held.update(cx, |held, cx| {
                        held.open.insert(branch.clone());
                        cx.notify();
                    });
                } else if let Some(community) = &node.closed {
                    let closed = held.update(cx, |held, cx| {
                        held.closed.retain(|closed| closed != community);
                        cx.notify();
                        held.closed.clone()
                    });
                    if let Some(change) = &change {
                        change(&closed, window, cx);
                    }
                } else {
                    turn_to(Some(node.id.clone()), window, cx);
                }
            }) as SelectedChange
        });

        let search = (self.searchable).then(|| {
            let mut found = prepared.as_ref().filter(|_| !typed.is_empty()).map_or_else(Vec::new, |prepared| {
                let found = prepared.network.search(&typed);
                found.into_iter().map(|index| &prepared.network.nodes[index]).collect::<Vec<_>>()
            });
            let more = found.len().saturating_sub(RESULTS);
            found.truncate(RESULTS);
            let results = (!typed.is_empty()).then(|| {
                let note = |text: String| a.text(TextRole::Body).text_color(muted).child(text);
                div()
                    .id(part("results"))
                    .mt(s.gap_sm())
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(s.gap_sm())
                    .when(found.is_empty(), |results| results.child(note("No matching nodes.".into())))
                    .children(found.iter().zip(std::iter::repeat(press.clone())).filter_map(|(node, press)| {
                        let (press, mark) = (press?, SharedString::from(format!("node:{}", node.id)));
                        let key = (self.id.clone(), format!("result-{}", node.id));
                        let button = ToggleButton::new(a, key, node.label.clone(), active.as_ref() == Some(&node.id));
                        Some(button.on_change(move |_, window, cx| press(mark.clone(), window, cx)))
                    }))
                    .when(more > 0, |results| results.child(note(format!("{more} more"))))
            });
            let field = Input::new(a, part("search"), &query, format!("Search {}", self.label));
            div().border_b_1().border_color(line).p(s.inset_sm()).child(field).children(results)
        });

        let controls = self.controls.then(|| {
            let button = |name: &'static str, to: fn(Sight) -> Sight| {
                let held = held.clone();
                Button::new(a, part(name), name).on_click(move |_, _, cx| {
                    held.update(cx, |held, cx| {
                        held.sight = to(held.sight);
                        cx.notify();
                    })
                })
            };
            div()
                .flex()
                .flex_wrap()
                .gap(s.gap_sm())
                .p(s.inset_sm())
                .child(button("Zoom in", |sight| sight.zoom(1. / 1.4)))
                .child(button("Zoom out", |sight| sight.zoom(1.4)))
                .child(button("Fit graph", |_| Sight::default()))
        });

        let status = |name: &'static str, text: String| {
            div().id(part(name)).test_support().role(Role::Status).p(s.inset_sm()).text_color(muted).child(text)
        };
        let skipped = prepared.as_ref().is_some_and(|prepared| prepared.overlay.skipped).then(|| {
            status("unbundled", "Bundling is available for up to 1,500 edges. Showing individual edges.".into())
        });
        let arranging = held.read(cx).arranging.is_some().then(|| {
            status("arranging", format!("Arranging {} nodes…", self.data.nodes.len())).absolute().top_0().left_0()
        });

        let room = super::room::offered();
        let stage = div()
            .id(part("stage"))
            .test_support()
            .role(Role::Group)
            .aria_label(self.label.clone())
            .relative()
            .w_full()
            .map(|stage| if room.is_some() { stage.flex_1().min_h(px(self.height)) } else { stage.h(px(self.height)) })
            .overflow_hidden()
            .bg(p.canvas.gpui());
        let stage = match prepared.clone().zip(press) {
            None => stage,
            Some((prepared, press)) => {
                let look = held.update(cx, |held, _| held.look(&prepared, active.clone(), field));
                let state = held.read(cx);
                let (sight, room, drag, over, reached) =
                    (state.sight, state.stage, state.drag.clone(), state.over.clone(), state.reached.clone());
                // The web's own keyframes: the edge swells from three units to five and back.
                let swell = state.pulse.map(|from| from.elapsed()).filter(|gone| *gone < PULSE && active.is_some()).map(|gone| {
                    let share = eased(gone.as_secs_f32() / PULSE.as_secs_f32(), [0., 0., 0.58, 1.]);
                    2. * (1. - (2. * share - 1.).abs())
                });
                let (drawing, names) = scene(a, &prepared, &look, field, swell.unwrap_or(0.));
                let pen = Pen::new(a);
                let view = sight.view(size, room);
                let within = view.origin - room.origin;
                let few = reachable(&drawing, &look);
                let selected = active.as_ref().map_or(SharedString::default(), |id| format!("node:{id}").into());
                let (targets, focused) = mark_targets(
                    a,
                    &self.id,
                    few.as_ref().unwrap_or(&drawing),
                    &pen,
                    view.scale,
                    &selected,
                    &Some(press.clone()),
                    window,
                    cx,
                );
                let now = focused.as_ref().map(|(mark, _)| mark.clone());
                if now != reached {
                    held.update(cx, |held, _| held.reached = now.clone());
                    let (held, report, prepared) = (held.clone(), report.clone(), prepared.clone());
                    window.defer(cx, move |window, cx| {
                        let Some((mark, [left, top, right, bottom])) = focused else { return };
                        let Some(part) = prepared.part(&mark) else { return };
                        report(&prepared, part, GraphAction::Focus, window, cx);
                        // The keyboard brings the mark it reaches into sight.
                        let (x, y) = ((left + right) / 2., (top + bottom) / 2.);
                        let hidden = |at: f32, from: Pixels, room: Pixels| !(0. ..=room.as_f32()).contains(&(at + from.as_f32()));
                        if hidden(x, within.x, room.size.width) || hidden(y, within.y, room.size.height) {
                            held.update(cx, |held, cx| {
                                held.sight.x = x / view.scale - size.0 / 2.;
                                held.sight.y = y / view.scale - size.1 / 2.;
                                cx.notify();
                            });
                        }
                    });
                }

                let drawing = Rc::new(drawing);
                let find: Rc<dyn Fn(Point<Pixels>, &App) -> Option<SharedString>> = {
                    let (drawing, pen, held) = (drawing.clone(), pen.clone(), held.clone());
                    Rc::new(move |at, cx| {
                        let state = held.read(cx);
                        let view = state.sight.view(size, state.stage);
                        let at = at - view.origin;
                        drawing.hit((at.x.as_f32() / view.scale, at.y.as_f32() / view.scale), view.scale, &pen).map(|mark| mark.id.clone())
                    })
                };
                let paint = {
                    let (held, drag) = (held.clone(), drag.clone());
                    canvas(
                        {
                            let held = held.clone();
                            move |now, window, cx| {
                                if held.read(cx).stage != now {
                                    held.update(cx, |held, _| held.stage = now);
                                    window.defer(cx, move |_, cx| held.update(cx, |_, cx| cx.notify()));
                                }
                            }
                        },
                        move |bounds, (), window, _| {
                            if swell.is_some() {
                                window.request_animation_frame();
                            }
                            let view = sight.view(size, bounds);
                            drawing.paint(&view, &pen, window, |_| 1.);
                            names.paint(&view, &pen, window, |_| 1.);
                            // A drag goes on outside the drawing, until the button comes up.
                            window.on_mouse_event({
                                let drag = drag.clone();
                                move |event: &MouseMoveEvent, phase, _, cx| {
                                    let Some((last, moved)) = drag.get().filter(|_| phase.capture()) else { return };
                                    if event.pressed_button != Some(MouseButton::Left) {
                                        return drag.set(None);
                                    }
                                    let by = event.position - last;
                                    if by == Point::default() || !moved && by.x.abs().max(by.y.abs()) < px(3.) {
                                        return;
                                    }
                                    drag.set(Some((event.position, true)));
                                    held.update(cx, |held, cx| {
                                        held.sight.x -= by.x.as_f32() / view.scale;
                                        held.sight.y -= by.y.as_f32() / view.scale;
                                        cx.notify();
                                    });
                                }
                            });
                            window.on_mouse_event(move |_: &MouseExitEvent, _, _, _| drag.set(None));
                        },
                    )
                    .absolute()
                    .inset_0()
                };
                let hover = {
                    let held = held.clone();
                    move |next: Option<SharedString>, cx: &mut App| {
                        if held.read(cx).over != next {
                            held.update(cx, |held, cx| {
                                held.over = next;
                                cx.notify();
                            });
                        }
                    }
                };
                stage
                    .child(paint)
                    .child(div().absolute().left(within.x).top(within.y).size_0().children(targets))
                    .when(over.is_some(), |stage| stage.cursor_pointer())
                    .on_mouse_down(MouseButton::Left, {
                        let (find, drag) = (find.clone(), drag.clone());
                        move |event: &MouseDownEvent, _, cx| {
                            // A mark keeps its own click.
                            drag.set(find(event.position, cx).is_none().then_some((event.position, false)));
                        }
                    })
                    .on_mouse_move({
                        let (find, hover, drag) = (find.clone(), hover.clone(), drag.clone());
                        move |event, _, cx| {
                            if drag.get().is_none() {
                                hover(find(event.position, cx), cx);
                            }
                        }
                    })
                    .on_hover(move |over, _, cx| {
                        if !*over {
                            hover(None, cx);
                        }
                    })
                    .on_scroll({
                        let held = held.clone();
                        move |event, _, cx| {
                            let by = event.delta.pixel_delta(px(20.)).y;
                            if by != px(0.) {
                                cx.stop_propagation();
                                held.update(cx, |held, cx| {
                                    held.sight = held.sight.zoom(if by < px(0.) { 1.15 } else { 1. / 1.15 });
                                    cx.notify();
                                });
                            }
                        }
                    })
                    .on_pinch({
                        let held = held.clone();
                        move |event, _, cx| {
                            cx.stop_propagation();
                            held.update(cx, |held, cx| {
                                held.sight = held.sight.zoom(1. / (1. + event.delta).max(0.01));
                                cx.notify();
                            });
                        }
                    })
                    .on_click(move |event, window, cx| {
                        let dragged = drag.take().is_some_and(|(_, moved)| moved);
                        match find(event.position(), cx) {
                            _ if dragged => {}
                            Some(mark) => press(mark, window, cx),
                            None if active.is_some() => turn_to(None, window, cx),
                            None => {}
                        }
                    })
            }
        }
        .children(arranging);

        let communities = prepared.iter().flat_map(|prepared| &prepared.arranged.communities).map(|(name, color)| {
            let color = match color {
                GraphColor::Series(role) => a.series_color(*role),
                GraphColor::Edge => a.workspace_colors().edge,
                GraphColor::Muted => p.muted,
            };
            let dot = div().flex_none().size(px(8.)).rounded_full().bg(color.gpui());
            div().flex().items_center().gap(s.gap_sm()).child(dot).child(name.clone())
        });
        let communities = div()
            .id(part("communities"))
            .test_support()
            .role(Role::List)
            .aria_label("Graph communities")
            .flex()
            .flex_wrap()
            .gap(s.gap_md())
            .border_t_1()
            .border_color(line)
            .p(s.inset_sm())
            .children(communities);

        let details = held.read(cx).last.clone().filter(|_| self.show_details).map(|last| {
            let kind = if last.part == GraphPart::Node { "Node" } else { "Edge" };
            let name = div().font_weight(FontWeight::BOLD).child(format!("{kind} {}", last.id));
            let details = div().id(part("details")).test_support().role(Role::Complementary).aria_label("Graph details");
            let details = details.border_t_1().border_color(line).p(s.inset_sm());
            match &last.metadata {
                Some(metadata) => {
                    let text = serde_json::to_string_pretty(metadata).unwrap_or_default();
                    details.child(name).child(pre(a, text).text_size(a.text_size(TextRole::Caption)).mt(s.gap_sm()))
                }
                None => details.flex().child(name).child(div().ml(s.gap_sm()).text_color(muted).child("No metadata")),
            }
        });

        let body: Div = a.text(TextRole::Body);
        body.text_color(ink)
            .id(self.id.clone())
            .test_support()
            .role(Role::Region)
            .aria_label(self.label.clone())
            .relative()
            .w_full()
            .when_some(room, |body, room| body.flex().flex_col().flex_1().min_h(room))
            .min_w_0()
            .overflow_hidden()
            .rounded(a.radius())
            .border_1()
            .border_color(line)
            .children(search)
            .children(controls)
            .children(skipped)
            .child(stage)
            .child(communities)
            .children(details)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sight_is_the_webs_view_box() {
        let stage = Bounds::new(point(px(10.), px(20.)), gpui_kit::size(px(960.), px(400.)));
        let whole = Sight::default().view((640., 400.), stage);
        assert_eq!(whole, View { origin: point(px(170.), px(20.)), scale: 1. });
        let near = Sight { ratio: 0.5, x: 32., y: -20. }.view((640., 400.), stage);
        assert_eq!(near, View { origin: point(px(490. - 704.), px(220. - 360.)), scale: 2. });
        let ratios = [1.4, 1.4, 1.4].iter().fold(Sight::default(), |sight, by| sight.zoom(*by)).ratio;
        assert_eq!((ratios, Sight::default().zoom(0.01).ratio), (2., 0.125));
    }
}
