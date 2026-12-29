//! GraphExplorer: the web's `graph-explorer.ts`: a network with its filters, its queries, its
//! nodes and links as tables, and what is known about the selected one.
use super::explorer::{Frame, Listing, clear, compare, input};
use super::graph_model::Network;
use super::{DataColumn, Graph, GraphData, GraphEdge, GraphInteraction, GraphNode, GraphPart};
use crate::base::{
    Button, Checkbox, CheckboxState, EmptyState, FieldSize, Input, Link, StateIllustration, Textarea, ToggleButton,
    ToggleGroup, ToggleOption, illustrations,
};
use crate::Appearance;
use gpui_kit::component::input::{InputEvent, InputState, TextareaState};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, AppContext as _, Context, ElementId, Entity, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _, Subscription, Task,
    TestSupportExt as _, Window, div,
};
use serde_json::Value;
use std::cell::OnceCell;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::rc::Rc;

/// The most nodes drawn at once.
const MOST: usize = 25_000;

/// What a person asks about a network. The application answers with another one.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GraphQuery {
    /// In the database's own language.
    Text(SharedString),
    /// Around the node with this name.
    Neighborhood(SharedString),
    Centrality,
    /// The shortest way between two names.
    Path { from: SharedString, to: SharedString },
}

/// Why a network is empty: nothing matched, or the result holds no network.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum GraphEmptyReason {
    #[default]
    Empty,
    Unsupported,
}

/// `String(value)`.
fn plain(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        value => value.to_string(),
    }
}

/// A field of the application's own data, when it has one.
fn field<'a>(data: &'a Option<Value>, name: &str) -> Option<&'a Value> {
    data.as_ref()?.get(name).filter(|value| !value.is_null())
}

/// `graphExplorerNodeType`.
fn kind(node: &GraphNode) -> String {
    field(&node.metadata, "node_type").or_else(|| field(&node.metadata, "type")).map_or("node".into(), plain)
}

/// What a node's own data says, or its `metadata`'s.
fn said<T>(node: &GraphNode, read: impl Fn(&Value) -> Option<T>) -> Option<T> {
    let data = node.metadata.as_ref()?;
    read(data).or_else(|| data.get("metadata").filter(|inner| inner.is_object()).and_then(&read))
}

fn description(node: &GraphNode) -> Option<SharedString> {
    said(node, |data| {
        let mut texts = ["description", "summary", "content"].iter().filter_map(|name| data.get(name)?.as_str());
        texts.find(|text| !text.trim().is_empty()).map(|text| text.to_owned().into())
    })
}

fn exports(node: &GraphNode) -> Vec<String> {
    let list = |data: &Value| {
        let items = data.get("exports")?.as_array()?.iter().filter(|item| item.is_string() || item.is_number());
        let names: Vec<_> = items.map(|item| plain(item).trim().to_owned()).filter(|name| !name.is_empty()).collect();
        Some(names).filter(|names| !names.is_empty())
    };
    said(node, list).unwrap_or_default()
}

/// Nothing leads to the node: its data says so, or no link does.
fn orphan(node: &GraphNode, standing: Standing) -> bool {
    let flag = |data: &Value| {
        ["orphan", "is_orphan", "isOrphan", "dead_code", "deadCode"].iter().find_map(|name| match data.get(name)? {
            Value::Bool(flag) => Some(*flag),
            Value::String(text) => match text.trim().to_lowercase().as_str() {
                "true" | "yes" | "1" => Some(true),
                "false" | "no" | "0" => Some(false),
                _ => None,
            },
            _ => None,
        })
    };
    said(node, flag).unwrap_or(standing.entering == 0)
}

/// How a node stands in the whole network.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Standing {
    degree: usize,
    entering: usize,
    score: f64,
}

/// `graphNodeCentrality`: the score its data has, or how many links it has.
fn standings(data: &GraphData) -> HashMap<SharedString, Standing> {
    const FIELDS: [&str; 9] = [
        "centrality_score", "centrality", "pagerank", "page_rank", "betweenness", "closeness", "eigenvector", "degree", "score",
    ];
    let mut found: HashMap<_, _> = data.nodes.iter().map(|node| (node.id.clone(), Standing::default())).collect();
    for edge in data.edges.iter() {
        if let Some(source) = found.get_mut(&edge.source) {
            source.degree += 1;
        }
        if let Some(target) = found.get_mut(&edge.target) {
            target.degree += 1;
            target.entering += 1;
        }
    }
    let number = |value: &Value| match value {
        Value::String(text) => text.trim().parse().ok().filter(|number: &f64| number.is_finite()),
        value => value.as_f64(),
    };
    for node in data.nodes.iter() {
        let given = FIELDS.iter().find_map(|name| number(field(&node.metadata, name)?));
        if let Some(standing) = found.get_mut(&node.id) {
            standing.score = given.unwrap_or(standing.degree as f64);
        }
    }
    found
}

/// `graphNodeIncomingSizeScales`: larger the more links lead to it, against the others.
fn scales(entering: &[usize]) -> Vec<f64> {
    let mut sorted = entering.to_vec();
    sorted.sort_unstable();
    let alike = sorted.first() == sorted.last();
    let scale = |count: usize| {
        let share = sorted.partition_point(|other| *other <= count) as f64 / sorted.len() as f64;
        match share {
            _ if alike || count == 0 => 1.,
            share if share > 0.95 => 2.,
            share if share > 0.8 => 1.5,
            share if share > 0.5 => 1.25,
            _ => 1.,
        }
    };
    entering.iter().map(|count| scale(*count)).collect()
}

/// `filterExplorerGraph`: the nodes that match, up to a limit, and the links between them. A
/// link keeps the id it has in the whole network.
fn filtered(data: &GraphData, term: &str, hidden: &HashSet<SharedString>, limit: usize) -> GraphData {
    let matches = |node: &&GraphNode| {
        let holds = |text: &str| text.to_lowercase().contains(term);
        (term.is_empty() || holds(node.name()) || holds(&node.id)) && (hidden.is_empty() || !hidden.contains(kind(node).as_str()))
    };
    let nodes: Vec<_> = data.nodes.iter().filter(matches).take(limit).cloned().collect();
    let ids: HashSet<_> = nodes.iter().map(|node| &node.id).collect();
    let within = |edge: &GraphEdge| ids.contains(&edge.source) && ids.contains(&edge.target);
    let edges = data.edges.iter().enumerate().filter(|(_, edge)| within(edge));
    let edges: Vec<_> = edges.map(|(index, edge)| edge.clone().id(edge.key(index))).collect();
    GraphData::new(nodes, edges)
}

/// `explorerGraphData`: the community its data names, and a size by the links that lead to it.
fn sized(data: &GraphData) -> GraphData {
    let standing = standings(data);
    let entering: Vec<_> = data.nodes.iter().map(|node| standing[&node.id].entering).collect();
    let nodes = data.nodes.iter().zip(scales(&entering)).map(|(node, scale)| {
        let sized = node.clone().size(6. * scale);
        match field(&node.metadata, "community") {
            Some(community) => sized.community(plain(community)),
            None => sized,
        }
    });
    GraphData::new(nodes.collect::<Vec<_>>(), data.edges.clone())
}

/// A link of a node, by its other end.
#[derive(Clone, Debug, PartialEq)]
struct Relation {
    kind: &'static str,
    entering: bool,
    node: SharedString,
    name: SharedString,
}

/// `graphNodeDetail`'s relations: those that lead to the node, then those that leave it.
fn relations(node: &SharedString, data: &GraphData) -> Vec<Relation> {
    let kind = |edge: &GraphEdge| {
        let given = match field(&edge.metadata, "kind").or_else(|| field(&edge.metadata, "type")) {
            Some(value) => value.as_str(),
            None => edge.label.as_deref(),
        };
        match given.unwrap_or_default().to_lowercase().as_str() {
            "imports" | "import" | "imports_from" => "imports",
            "defines" | "defined_in" | "contains" => "defines",
            _ => "references",
        }
    };
    let touching = data.edges.iter().filter(|edge| edge.source == *node || edge.target == *node);
    let mut found: Vec<_> = touching
        .map(|edge| {
            let entering = edge.source != *node;
            let other = if entering { &edge.source } else { &edge.target };
            let name = data.nodes.iter().find(|node| node.id == *other).map_or(other, GraphNode::name);
            Relation { kind: kind(edge), entering, node: other.clone(), name: name.clone() }
        })
        .collect();
    found.sort_by(|a, b| {
        let order = b.entering.cmp(&a.entering).then(a.kind.cmp(b.kind));
        order.then_with(|| compare(&a.name, &b.name)).then_with(|| compare(&a.node, &b.node))
    });
    found
}

/// What the filters leave of a network, and what the whole of it says about each node.
struct Shown {
    data: GraphData,
    term: String,
    hidden: HashSet<SharedString>,
    limit: usize,
    types: Vec<SharedString>,
    standing: HashMap<SharedString, Standing>,
    found: GraphData,
    drawing: GraphData,
    communities: OnceCell<Vec<SharedString>>,
}

impl Shown {
    fn new(data: GraphData, term: String, hidden: HashSet<SharedString>, limit: usize) -> Self {
        let types: BTreeSet<_> = data.nodes.iter().map(kind).collect();
        let found = filtered(&data, &term, &hidden, limit);
        Self {
            types: types.into_iter().map(Into::into).collect(),
            standing: standings(&data),
            drawing: sized(&found),
            communities: OnceCell::new(),
            data,
            term,
            hidden,
            limit,
            found,
        }
    }

    /// Each drawn node's community, found as the drawing finds it.
    fn communities(&self) -> &[SharedString] {
        self.communities.get_or_init(|| {
            let network = Network::new(&self.drawing.nodes, &self.drawing.edges).map(|network| network.grouped(0));
            network.map_or_else(|_| Vec::new(), |network| network.nodes.into_iter().map(|node| node.community).collect())
        })
    }

    /// The community of a node that is not alone in it.
    fn shared_community(&self, node: &SharedString) -> Option<SharedString> {
        let place = self.drawing.nodes.iter().position(|each| each.id == *node)?;
        let community = self.communities().get(place)?;
        (self.communities().iter().filter(|each| *each == community).count() > 1).then(|| community.clone())
    }
}

type Ask = Rc<dyn Fn(GraphQuery, &mut Window, &mut App) -> Task<Result<GraphData, SharedString>>>;
type Href = Rc<dyn Fn(&GraphNode) -> Option<SharedString>>;
type Act = Rc<dyn Fn(&mut Window, &mut App)>;

/// What the explorer keeps: its filters, the selected part, and the query being written.
struct Held {
    view: SharedString,
    hidden: HashSet<SharedString>,
    limit: Entity<InputState>,
    grouped: bool,
    bundled: bool,
    collapsed: Vec<SharedString>,
    selected: Option<(GraphPart, SharedString)>,
    focus: Option<SharedString>,
    asking: bool,
    draft: Entity<TextareaState>,
    from: Entity<InputState>,
    to: Entity<InputState>,
    of: (Option<SharedString>, GraphData),
    /// What the last query returned, in place of the network given.
    answer: Option<GraphData>,
    failure: Option<SharedString>,
    ask: Option<Ask>,
    /// The query under way. Letting go of it drops its answer.
    running: Option<Task<()>>,
    shown: Option<Rc<Shown>>,
    _typed: [Subscription; 6],
}

impl Held {
    fn new(view: &'static str, of: (Option<SharedString>, GraphData), window: &mut Window, cx: &mut Context<Self>) -> Self {
        let limit = cx.new(|cx| InputState::new(window, cx).default_value(MOST.to_string()));
        let draft = cx.new(|cx| TextareaState::new(window, cx));
        let [from, to] = [(); 2].map(|()| cx.new(|cx| InputState::new(window, cx)));
        let enter = |held: &mut Self, _: &Entity<InputState>, event: &InputEvent, window: &mut Window, cx: &mut Context<Self>| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                held.path(window, cx);
            }
        };
        Self {
            view: view.into(),
            hidden: HashSet::new(),
            grouped: false,
            bundled: false,
            collapsed: Vec::new(),
            selected: None,
            focus: None,
            asking: false,
            _typed: [
                cx.observe(&limit, |_, _, cx| cx.notify()),
                cx.observe(&draft, |_, _, cx| cx.notify()),
                cx.observe(&from, |_, _, cx| cx.notify()),
                cx.observe(&to, |_, _, cx| cx.notify()),
                cx.subscribe_in(&from, window, enter),
                cx.subscribe_in(&to, window, enter),
            ],
            limit,
            draft,
            from,
            to,
            of,
            answer: None,
            failure: None,
            ask: None,
            running: None,
            shown: None,
        }
    }

    /// Lets go of what belonged to the last network.
    fn leave(&mut self) {
        (self.running, self.answer, self.failure) = (None, None, None);
        self.collapsed.clear();
        self.deselect();
    }

    fn deselect(&mut self) {
        (self.selected, self.focus) = (None, None);
    }

    fn turn_to(&mut self, context: &Option<SharedString>, data: &GraphData) {
        if self.of.0 != *context || self.of.1 != *data {
            self.leave();
            self.of = (context.clone(), data.clone());
        }
    }

    fn shown(&mut self, term: String, limit: usize) -> Rc<Shown> {
        let data = self.answer.as_ref().unwrap_or(&self.of.1);
        let kept = self.shown.as_ref().filter(|shown| {
            shown.term == term && shown.limit == limit && shown.hidden == self.hidden && shown.data == *data
        });
        if let Some(shown) = kept {
            return shown.clone();
        }
        let shown = Rc::new(Shown::new(data.clone(), term, self.hidden.clone(), limit));
        self.shown = Some(shown.clone());
        shown
    }

    fn select(&mut self, part: GraphPart, id: SharedString) {
        if part == GraphPart::Node {
            self.focus = Some(id.clone());
        }
        self.selected = Some((part, id));
    }

    fn collapse(&mut self, community: &SharedString) {
        if !self.collapsed.contains(community) {
            self.collapsed.push(community.clone());
        }
    }

    fn ask(&mut self, query: GraphQuery, window: &mut Window, cx: &mut Context<Self>) {
        let Some(ask) = self.ask.clone().filter(|_| self.running.is_none()) else { return };
        self.failure = None;
        let answer = ask(query, window, cx);
        self.running = Some(cx.spawn_in(window, async move |held, cx| {
            let answer = answer.await;
            let _ = held.update(cx, |held, cx| {
                held.running = None;
                match answer {
                    Ok(data) => {
                        held.leave();
                        held.answer = Some(data);
                    }
                    Err(failure) => held.failure = Some(failure),
                }
                cx.notify();
            });
        }));
        cx.notify();
    }

    fn path(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let [from, to] = [&self.from, &self.to].map(|input| input.read(cx).value());
        if !from.trim().is_empty() && !to.trim().is_empty() {
            self.ask(GraphQuery::Path { from, to }, window, cx);
        }
    }
}

/// A network to look at, to filter and to ask about.
#[derive(IntoElement)]
pub struct GraphExplorer {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    data: GraphData,
    context: Option<SharedString>,
    error: Option<SharedString>,
    empty: GraphEmptyReason,
    recovery: Option<(SharedString, SharedString)>,
    table: bool,
    on_query: Option<Ask>,
    href: Option<Href>,
    size: FieldSize,
}

impl GraphExplorer {
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>, label: impl Into<SharedString>, data: GraphData) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            data,
            context: None,
            error: None,
            empty: GraphEmptyReason::default(),
            recovery: None,
            table: false,
            on_query: None,
            href: None,
            size: FieldSize::default(),
        }
    }

    /// The bars, the tables, the detail and every control inside, together, relative to Density.
    /// Defaults to `Md`. The drawing keeps its own size, as on the web.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    /// The dataset the network belongs to. Another one drops the query under way.
    pub fn context(mut self, context: impl Into<SharedString>) -> Self {
        self.context = Some(context.into());
        self
    }

    /// Why there is no network to show.
    pub fn error(mut self, error: impl Into<SharedString>) -> Self {
        self.error = Some(error.into());
        self
    }

    /// Whether an empty network is a valid answer or a result of another kind.
    pub fn empty_reason(mut self, reason: GraphEmptyReason) -> Self {
        self.empty = reason;
        self
    }

    /// Where to look at an empty result another way, such as "Inspect data" and its address.
    pub fn recovery(mut self, label: impl Into<SharedString>, href: impl Into<SharedString>) -> Self {
        self.recovery = Some((label.into(), href.into()));
        self
    }

    /// Starts with the tables instead of the drawing.
    pub fn initial_table(mut self, table: bool) -> Self {
        self.table = table;
        self
    }

    /// Answers a query with another network. A failure keeps the one shown and says why.
    pub fn on_query(
        mut self,
        ask: impl Fn(GraphQuery, &mut Window, &mut App) -> Task<Result<GraphData, SharedString>> + 'static,
    ) -> Self {
        self.on_query = Some(Rc::new(ask));
        self
    }

    /// The address of a node's own page, when it has one.
    pub fn node_href(mut self, href: impl Fn(&GraphNode) -> Option<SharedString> + 'static) -> Self {
        self.href = Some(Rc::new(href));
        self
    }
}

impl RenderOnce for GraphExplorer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let appearance = self.appearance.for_app(cx);
        let frame = Frame::new(&appearance, self.size);
        let a = &frame.a;
        let id = self.id;
        let part = |name: &str| ElementId::from((id.clone(), SharedString::from(name.to_owned())));
        // The web's `detail` classes: a column on its own inset.
        let column = || frame.column().flex_none();
        let view = frame.root(id.clone(), self.label.clone());
        if let Some(error) = self.error {
            return view.child(column().id(part("error")).test_support().role(Role::Alert).child(error));
        }

        let first = if self.table { "table" } else { "canvas" };
        let held = window.use_keyed_state(part("held"), cx, |window, cx| {
            Held::new(first, (self.context.clone(), self.data.clone()), window, cx)
        });
        let query = input(&id, window, cx);
        let typed = query.read(cx).value();
        let limit = held.read(cx).limit.read(cx).value();
        let limit = limit.trim().parse().ok().filter(|limit: &f64| limit.is_finite()).unwrap_or(MOST as f64);
        let limit = limit.floor().clamp(1., MOST as f64) as usize;
        let shown = held.update(cx, |held, _| {
            held.ask = self.on_query.clone();
            held.turn_to(&self.context, &self.data);
            held.shown(typed.trim().to_lowercase(), limit)
        });
        let (active, found) = (&shown.data, &shown.found);
        let entry = match &held.read(cx).selected {
            Some((GraphPart::Node, id)) if found.nodes.iter().any(|node| node.id == *id) => id.clone(),
            Some((GraphPart::Edge, id)) if found.edges.iter().any(|edge| edge.id.as_ref() == Some(id)) => id.clone(),
            _ => SharedString::default(),
        };
        let turned = frame.turned(&id, &entry, window, cx);
        let state = held.read(cx);
        let node = match &state.selected {
            Some((GraphPart::Node, id)) => found.nodes.iter().find(|node| node.id == *id),
            _ => None,
        };
        let edge = match &state.selected {
            Some((GraphPart::Edge, id)) => found.edges.iter().find(|edge| edge.id.as_ref() == Some(id)),
            _ => None,
        };

        let change = |to: Rc<dyn Fn(&mut Held)>| -> Act {
            let held = held.clone();
            Rc::new(move |_, cx| {
                held.update(cx, |held, cx| {
                    to(held);
                    cx.notify();
                })
            })
        };
        let button = |name: &str, label: SharedString, disabled: bool, act: Act| {
            Button::new(a, part(name), label).disabled(disabled).on_click(move |_, window, cx| act(window, cx))
        };
        let toggle = |label: &'static str, on: bool, to: Rc<dyn Fn(&mut Held, bool)>| {
            let held = held.clone();
            ToggleButton::new(a, part(label), label, on).on_change(move |on, _, cx| {
                held.update(cx, |held, cx| {
                    to(held, *on);
                    cx.notify();
                })
            })
        };
        let forget: Act = {
            let (empty, show) = (clear(&query), change(Rc::new(|held| held.hidden.clear())));
            Rc::new(move |window, cx| {
                empty(window, cx);
                show(window, cx);
            })
        };

        let mut count = format!("{} of {} nodes · {} edges", found.nodes.len(), active.nodes.len(), found.edges.len());
        if let Some(context) = &self.context {
            count = format!("{count} · {context}");
        }
        let bar = frame
            .toolbar()
            .child({
                let held = held.clone();
                ToggleGroup::new(a, part("view"), "Graph view", ["canvas", "table"].map(|view| ToggleOption::new(view, view)))
                    .value(state.view.clone())
                    .label_hidden(true)
                    .on_change(move |view, _, cx| {
                        held.update(cx, |held, cx| {
                            held.view = view.clone();
                            cx.notify();
                        })
                    })
            })
            .child(frame.labelled(
                "Filter graph",
                frame.input_width(),
                Input::new(a, part("filter"), &query, "Filter graph"),
            ))
            .child(frame.labelled(
                "Node limit",
                frame.number_width(5),
                Input::new(a, part("limit"), &state.limit, "Node limit"),
            ))
            .when(!typed.is_empty() || !state.hidden.is_empty(), |bar| {
                bar.child(button("clear", "Clear graph filters".into(), false, forget.clone()))
            })
            .child(toggle("Group communities", state.grouped, Rc::new(|held, on| held.grouped = on)))
            .child(toggle("Bundle edges", state.bundled, Rc::new(|held, on| held.bundled = on)))
            .child({
                let closed = !state.collapsed.is_empty();
                let shown = shown.clone();
                let to = Rc::new(move |held: &mut Held, on: bool| {
                    held.collapsed.clear();
                    if on {
                        shown.communities().iter().for_each(|community| held.collapse(community));
                    }
                });
                toggle(if closed { "Expand communities" } else { "Collapse communities" }, closed, to)
            })
            .when(self.on_query.is_some(), |bar| {
                bar.child(toggle("Query graph", state.asking, Rc::new(|held, on| held.asking = on)))
            })
            .when(state.answer.is_some(), |bar| {
                let held = held.clone();
                let reset = move |window: &mut Window, cx: &mut App| {
                    held.update(cx, |held, cx| {
                        held.leave();
                        held.draft.update(cx, |draft, cx| draft.set_value("", window, cx));
                        cx.notify();
                    })
                };
                bar.child(button("reset", "Reset graph".into(), false, Rc::new(reset)))
            })
            .child(count);

        let types = (shown.types.len() > 1).then(|| {
            frame.toolbar().children(shown.types.iter().map(|kind| {
                let (held, name) = (held.clone(), kind.clone());
                let on = if state.hidden.contains(kind) { CheckboxState::Unchecked } else { CheckboxState::Checked };
                Checkbox::new(a, part(&format!("type-{kind}")), kind.clone(), on).on_change(move |to, _, cx| {
                    held.update(cx, |held, cx| {
                        if *to == CheckboxState::Checked {
                            held.hidden.remove(&name);
                        } else {
                            held.hidden.insert(name.clone());
                        }
                        cx.notify();
                    })
                })
            }))
        });

        let asking = (state.asking && self.on_query.is_some()).then(|| {
            let busy = state.running.is_some();
            let draft = state.draft.read(cx).value();
            let blank = |input: &Entity<InputState>| input.read(cx).value().trim().is_empty();
            let name = node.map(|node| node.name().clone()).unwrap_or_default();
            let send = |query: GraphQuery| -> Act {
                let held = held.clone();
                Rc::new(move |window, cx| held.update(cx, |held, cx| held.ask(query.clone(), window, cx)))
            };
            let take = |input: &Entity<InputState>| -> Act {
                let (input, name) = (input.clone(), name.clone());
                Rc::new(move |window, cx| input.update(cx, |input, cx| input.set_value(name.clone(), window, cx)))
            };
            let field = |name: &'static str, input: &Entity<InputState>| {
                frame.labelled(name, frame.input_width(), Input::new(a, part(name), input, name))
            };
            let path: Act = {
                let held = held.clone();
                Rc::new(move |window, cx| held.update(cx, |held, cx| held.path(window, cx)))
            };
            let query = Textarea::new(a, part("draft"), &state.draft, "Graph query");
            column()
                .child(
                    frame
                        .toolbar()
                        .child(frame.labelled("Graph query", frame.text_area_width(), query))
                        .child(button("run", "Run query".into(), busy || draft.trim().is_empty(), send(GraphQuery::Text(draft))))
                        .child(button(
                            "near",
                            "Neighborhood".into(),
                            busy || node.is_none(),
                            send(GraphQuery::Neighborhood(name.clone())),
                        ))
                        .child(button("central", "Centrality".into(), busy, send(GraphQuery::Centrality))),
                )
                .child(
                    frame
                        .toolbar()
                        .child(field("Path from", &state.from))
                        .child(button("start", "Use selected as start".into(), node.is_none(), take(&state.from)))
                        .child(field("Path to", &state.to))
                        .child(button("end", "Use selected as end".into(), node.is_none(), take(&state.to)))
                        .child(button("path", "Shortest path".into(), busy || blank(&state.from) || blank(&state.to), path)),
                )
                .when(busy, |form| {
                    let stop = change(Rc::new(|held| held.running = None));
                    form.child(button("stop", "Cancel graph query".into(), false, stop))
                })
                .children(state.failure.clone().map(|failure| {
                    div().id(part("failure")).test_support().role(Role::Alert).child(failure)
                }))
        });

        let details = (node.is_some() || edge.is_some()).then(|| {
            let about = |name: SharedString| {
                let leave = change(Rc::new(Held::deselect));
                let title = frame
                    .toolbar()
                    .child(div().font_weight(FontWeight::BOLD).child(name))
                    .child(button("deselect", "Clear selection".into(), false, leave));
                frame.detail(&id, "Graph details", turned).flex_none().child(title)
            };
            let json = |data: &Option<Value>| {
                frame.value(data.as_ref().map_or("{}".into(), |data| serde_json::to_string_pretty(data).unwrap_or_default()))
            };
            let node = node.map(|node| {
                let standing = shown.standing.get(&node.id).copied().unwrap_or_default();
                let collapse = shown.shared_community(&node.id).map(|community| {
                    let close = change(Rc::new(move |held| {
                        held.collapse(&community);
                        held.deselect();
                    }));
                    button("collapse", "Collapse selected community".into(), false, close)
                });
                let exports = exports(node);
                let kind = if orphan(node, standing) { "Orphan node" } else { "Connected node" };
                let related = relations(&node.id, active).into_iter().enumerate().map(|(index, relation)| {
                    let way = if relation.entering { "incoming" } else { "outgoing" };
                    let go = change(Rc::new(move |held| held.select(GraphPart::Node, relation.node.clone())));
                    button(&format!("relation-{index}"), format!("{way}: {}", relation.name).into(), false, go)
                });
                about(node.name().clone())
                    .children(collapse)
                    .child(description(node).unwrap_or_else(|| node.id.clone()))
                    .child(format!("{kind} · degree {} · centrality {}", standing.degree, standing.score))
                    .children(self.href.as_ref().and_then(|href| href(node)).map(|href| {
                        let open = |href: &str, _: &_, _: &mut Window, cx: &mut App| cx.open_url(href);
                        div().flex().child(Link::new(a, part("resource"), "Open node resource", href, open))
                    }))
                    .when(!exports.is_empty(), |body| body.child(format!("Exports: {}", exports.join(", "))))
                    .child(frame.toolbar().children(related))
                    .child(json(&node.metadata))
            });
            node.or_else(|| {
                edge.map(|edge| {
                    let ends = div().flex().flex_wrap().items_center().gap(a.text_size(frame.role()) * 0.25);
                    let ends = ends.child(edge.source.clone()).child(crate::text_arrow(a, frame.role()));
                    about(edge.label.clone().or(edge.id.clone()).unwrap_or_default())
                        .child(ends.child(edge.target.clone()))
                        .child(json(&edge.metadata))
                })
            })
        });

        let summary = active.summary.clone().map(|summary| {
            column().id(part("summary")).test_support().role(Role::Status).child(summary)
        });
        let (table, grouped, bundled) = (state.view == "table", state.grouped, state.bundled);
        let (collapsed, focus) = (state.collapsed.clone(), state.focus.clone());
        let content: AnyElement = if found.nodes.is_empty() {
            let filtered = !active.nodes.is_empty();
            let (title, about) = match self.empty {
                _ if filtered => ("No nodes match these filters", "Clear graph filters to show the returned network."),
                GraphEmptyReason::Empty => {
                    ("No graph data returned", "Run a graph query to inspect its nodes and relationships.")
                }
                GraphEmptyReason::Unsupported => (
                    "No graph data in this result",
                    "The returned records do not contain graph nodes. Inspect the source data or run a graph query.",
                ),
            };
            let art = if filtered { &illustrations::SEARCH_EMPTY } else { &illustrations::GRAPH_EMPTY_COMPACT };
            let way_out = if filtered {
                Some(button("way-out", "Clear graph filters".into(), false, forget))
            } else {
                self.recovery.map(|(label, href)| button("way-out", label, false, Rc::new(move |_, cx| cx.open_url(&href))))
            };
            let empty = EmptyState::new(&appearance, part("empty"), title)
                .size(self.size)
                .description(about)
                .bordered(false)
                .media(StateIllustration::new(a, art).size(frame.art()));
            column().child(way_out.into_iter().fold(empty, EmptyState::action)).into_any_element()
        } else if table {
            let select = |part: GraphPart| -> Rc<dyn Fn(usize, &mut Window, &mut App)> {
                let (held, shown) = (held.clone(), shown.clone());
                Rc::new(move |row, _, cx| {
                    let id = match part {
                        GraphPart::Node => shown.found.nodes.get(row).map(|node| node.id.clone()),
                        GraphPart::Edge => shown.found.edges.get(row).and_then(|edge| edge.id.clone()),
                    };
                    if let Some(id) = id {
                        held.update(cx, |held, cx| {
                            held.select(part, id);
                            cx.notify();
                        })
                    }
                })
            };
            let nodes = found.nodes.iter().map(|node| {
                let standing = shown.standing.get(&node.id).copied().unwrap_or_default();
                let (degree, score) = (standing.degree.to_string().into(), standing.score.to_string().into());
                vec![node.id.clone(), node.name().clone(), kind(node).into(), degree, score]
            });
            let edges = found.edges.iter().map(|edge| {
                vec![edge.source.clone(), edge.target.clone(), edge.label.clone().unwrap_or_default()]
            });
            let nodes = Listing {
                label: self.label.clone(),
                caption: false,
                columns: ["id", "label", "type", "degree", "centrality"].map(DataColumn::new).into(),
                rows: nodes.collect(),
                page_size: Some(80),
                on_row: Some(select(GraphPart::Node)),
            };
            let edges = Listing {
                label: format!("{} relationships", self.label).into(),
                caption: true,
                columns: ["source", "target", "relationship"].map(DataColumn::new).into(),
                rows: edges.collect(),
                page_size: Some(80),
                on_row: Some(select(GraphPart::Edge)),
            };
            let nodes = frame.listing(&part("nodes"), nodes, window, cx);
            let edges = frame.listing(&part("relationships"), edges, window, cx);
            div().flex_none().w_full().child(nodes).child(edges).into_any_element()
        } else {
            let (selecting, turning, opening) = (held.clone(), held.clone(), held.clone());
            let graph = Graph::new(&appearance, part("graph"), shown.drawing.clone())
                .label(self.label.clone())
                .searchable(false)
                .controls(true)
                .grouped(grouped)
                .bundled(bundled)
                .focused_node(focus)
                .collapsed_communities(collapsed)
                .on_interaction(move |GraphInteraction { part, id, .. }, _, cx| {
                    selecting.update(cx, |held, cx| {
                        held.select(*part, id.clone());
                        cx.notify();
                    })
                })
                .on_focused_node_change(move |focus, _, cx| {
                    turning.update(cx, |held, cx| {
                        held.focus = focus;
                        cx.notify();
                    })
                })
                .on_collapsed_communities_change(move |closed, _, cx| {
                    let closed = closed.to_vec();
                    opening.update(cx, |held, cx| {
                        held.collapsed = closed;
                        cx.notify();
                    })
                });
            div().flex_none().w_full().child(graph).into_any_element()
        };

        view.child(
            div()
                .id(part("content"))
                .flex_1()
                .min_h_0()
                .w_full()
                .flex()
                .flex_col()
                .overflow_y_scroll()
                .children(summary)
                .child(bar)
                .children(types)
                .children(asking)
                .child(content)
                .children(details.flatten()),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn data() -> GraphData {
        let node = |id: &'static str, metadata: Value| GraphNode::new(id).metadata(metadata);
        GraphData::new(
            [
                node("api", json!({ "type": "service", "exports": [" run ", 2, null, ""], "metadata": { "summary": "Front door" } })).label("API"),
                node("sql", json!({ "node_type": "store", "type": "x", "pagerank": "0.75", "community": 7 })).label("SQL"),
                node("log", json!({ "content": " ", "orphan": "No" })),
            ],
            [
                GraphEdge::new("api", "sql").label("Imports"),
                GraphEdge::new("log", "sql").metadata(json!({ "kind": "contains" })),
                GraphEdge::new("api", "log").id("writes"),
            ],
        )
    }

    #[test]
    fn a_node_says_what_the_webs_does() {
        let data = data();
        let standing = standings(&data);
        let read = |index: usize| {
            let node = &data.nodes[index];
            (kind(node), description(node).map(|text| text.to_string()), exports(node), orphan(node, standing[&node.id]))
        };
        assert_eq!(read(0), ("service".into(), Some("Front door".into()), vec!["run".into(), "2".into()], true));
        assert_eq!(read(1), ("store".into(), None, vec![], false));
        assert_eq!(read(2), ("node".into(), None, vec![], false));
        assert_eq!(standing["sql"], Standing { degree: 2, entering: 2, score: 0.75 });
        assert_eq!(standing["api"], Standing { degree: 2, entering: 0, score: 2. });
        let related: Vec<_> = relations(&"sql".into(), &data).into_iter().map(|each| (each.kind, each.name.to_string())).collect();
        assert_eq!(related, [("defines", "log".into()), ("imports", "API".into())]);
        let ways: Vec<_> = relations(&"log".into(), &data).into_iter().map(|each| (each.entering, each.node.to_string())).collect();
        assert_eq!(ways, [(true, "api".into()), (false, "sql".into())]);
    }

    #[test]
    fn filters_keep_the_links_between_what_is_left() {
        let data = data();
        let found = filtered(&data, "l", &HashSet::new(), 10);
        assert_eq!(found.nodes.iter().map(|node| node.id.as_ref()).collect::<Vec<_>>(), ["sql", "log"]);
        assert_eq!(found.edges.iter().filter_map(|edge| edge.id.as_deref()).collect::<Vec<_>>(), ["log→sql:1"]);
        assert_eq!(filtered(&data, "", &HashSet::from(["store".into()]), 10).nodes.len(), 2);
        assert_eq!(filtered(&data, "", &HashSet::new(), 1).nodes[0].id, "api");
        assert_eq!(scales(&[0, 1, 1, 2, 3, 9]), [1., 1., 1., 1.25, 1.5, 2.]);
        assert_eq!(scales(&[2, 2]), [1., 1.]);
        assert_eq!(sized(&data).nodes[1], data.nodes[1].clone().size(12.).community("7"));
    }
}
