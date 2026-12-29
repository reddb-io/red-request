//! VectorExplorer: the web's `vector-explorer.ts`: vectors with their metadata, their
//! coordinates and their scores, and a search the application runs.
use super::explorer::{Frame, clear, input, quiet};
use super::visualization::marker;
use super::DataColumn;
use crate::Appearance;
use crate::base::{Button, FieldSize, Input, motion};
use gpui_kit::component::input::InputState;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    App, AppContext as _, Context, ElementId, Entity, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _, Subscription, Task, TestSupportExt as _,
    Window, div, relative,
};
use serde_json::Value;
use std::rc::Rc;

/// The coordinates drawn at once. A longer vector says how many it leaves out.
const COORDINATES: usize = 256;

/// A vector of a result, with what the database said about it.
#[derive(Clone, Debug, PartialEq)]
pub struct VectorRow {
    index: usize,
    id: SharedString,
    vector: Rc<[f64]>,
    dimension: usize,
    column: Option<SharedString>,
    scalar_column: Option<SharedString>,
    scalar: Option<f64>,
    metadata: Rc<[(SharedString, Value)]>,
}

impl VectorRow {
    /// A row at `index` of the result with its coordinates, or none when the database only
    /// said how many there are ([`VectorRow::dimension`]).
    pub fn new(index: usize, id: impl Into<SharedString>, vector: impl Into<Rc<[f64]>>) -> Self {
        let vector = vector.into();
        Self {
            index,
            id: id.into(),
            dimension: vector.len(),
            vector,
            column: None,
            scalar_column: None,
            scalar: None,
            metadata: Rc::new([]),
        }
    }

    /// How many coordinates it has, when they were not returned.
    pub fn dimension(mut self, dimension: usize) -> Self {
        self.dimension = dimension;
        self
    }

    /// The column the coordinates came from.
    pub fn column(mut self, column: impl Into<SharedString>) -> Self {
        self.column = Some(column.into());
        self
    }

    /// Its score, distance or norm, and the column that holds it. The name of the column
    /// says which of them it is.
    pub fn scalar(mut self, column: impl Into<SharedString>, value: impl Into<Option<f64>>) -> Self {
        self.scalar_column = Some(column.into());
        self.scalar = value.into();
        self
    }

    /// The other columns of the row, in order.
    pub fn metadata(mut self, metadata: impl IntoIterator<Item = (impl Into<SharedString>, impl Into<Value>)>) -> Self {
        self.metadata = metadata.into_iter().map(|(key, value)| (key.into(), value.into())).collect();
        self
    }

    fn magnitude(&self) -> f64 {
        self.vector.iter().map(|value| value * value).sum::<f64>().sqrt()
    }

    /// `scalarLabel`: what the number means, by the name of its column.
    fn metric(&self) -> String {
        let Some(column) = &self.scalar_column else { return "ranking metric".into() };
        let name = column.to_lowercase();
        let has = |words: &[&str]| words.iter().any(|word| name.contains(word));
        let kind = if has(&["distance"]) {
            "search distance"
        } else if has(&["similarity"]) {
            "similarity score"
        } else if has(&["score"]) {
            "score"
        } else if has(&["turbovec", "scalar"]) {
            "scalar projection"
        } else if has(&["magnitude", "norm"]) {
            "vector magnitude"
        } else {
            "ranking metric"
        };
        format!("{kind} · {column}")
    }

    fn holds(&self, term: &str) -> bool {
        term.is_empty()
            || self.id.to_lowercase().contains(term)
            || self.metadata.iter().any(|(_, value)| compact(value).to_lowercase().contains(term))
    }

    /// `vectorCoordinatePercent`: the size of a coordinate against the longest, or against one.
    fn shares(&self) -> impl Iterator<Item = f64> + '_ {
        let most = self.vector.iter().fold(1., |most: f64, value| most.max(value.abs()));
        self.vector.iter().map(move |value| value.abs() / most * 100.)
    }
}

/// `compactValue`: a value on one line.
fn compact(value: &Value) -> String {
    match value {
        Value::Null => "NULL".into(),
        Value::String(text) => text.clone(),
        value => value.to_string(),
    }
}

/// What to look for.
#[derive(Clone, Debug, PartialEq)]
pub enum VectorQuery {
    Text(SharedString),
    Vector(Vec<f64>),
}

/// A search the person asked for.
#[derive(Clone, Debug, PartialEq)]
pub struct VectorSearchRequest {
    pub query: VectorQuery,
    /// How many rows to return, 1 to 200.
    pub limit: usize,
}

/// What a search found.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VectorSearchResponse {
    rows: Rc<[VectorRow]>,
    note: Option<SharedString>,
}

impl VectorSearchResponse {
    pub fn new(rows: impl Into<Rc<[VectorRow]>>) -> Self {
        Self { rows: rows.into(), note: None }
    }

    /// Something to know about the results, such as the index that answered.
    pub fn note(mut self, note: impl Into<SharedString>) -> Self {
        self.note = Some(note.into());
        self
    }
}

/// `parseVectorInput`: numbers between commas or spaces, with or without brackets.
fn numbers(text: &str) -> Result<Vec<f64>, &'static str> {
    let parts = text.split(|char: char| char.is_whitespace() || ",[]".contains(char)).filter(|part| !part.is_empty());
    let numbers: Vec<_> = parts.map(|part| part.parse::<f64>().ok().filter(|number| number.is_finite())).collect();
    if numbers.is_empty() {
        return Err("Paste a numeric vector first.");
    }
    numbers.into_iter().collect::<Option<_>>().ok_or("Vector contains a non-numeric value.")
}

/// `vectorSearchRequest`.
fn request(by_vector: bool, text: &str, limit: &str) -> Result<VectorSearchRequest, &'static str> {
    let limit = limit.trim().parse::<f64>().ok().filter(|limit| *limit != 0. && !limit.is_nan()).unwrap_or(20.);
    let limit = limit.floor().clamp(1., 200.) as usize;
    let query = match (by_vector, text.trim()) {
        (true, text) => VectorQuery::Vector(numbers(text)?),
        (false, "") => return Err("Enter text to search."),
        (false, text) => VectorQuery::Text(text.to_owned().into()),
    };
    Ok(VectorSearchRequest { query, limit })
}

type Search = Rc<dyn Fn(VectorSearchRequest, &mut Window, &mut App) -> Task<Result<VectorSearchResponse, SharedString>>>;

/// What the explorer keeps: what it shows, what is being searched and what came back.
struct Held {
    searching: bool,
    mode: &'static str,
    by_vector: bool,
    /// Whether every coordinate is written out.
    full: bool,
    text: Entity<InputState>,
    vector: Entity<InputState>,
    limit: Entity<InputState>,
    selected: Option<usize>,
    of: (Option<SharedString>, Rc<[VectorRow]>),
    response: Option<VectorSearchResponse>,
    failure: Option<SharedString>,
    /// The search under way. Letting go of it drops its answer.
    running: Option<Task<()>>,
    _typed: [Subscription; 3],
}

impl Held {
    fn new(of: (Option<SharedString>, Rc<[VectorRow]>), window: &mut Window, cx: &mut Context<Self>) -> Self {
        let text = cx.new(|cx| InputState::new(window, cx));
        let vector = cx.new(|cx| InputState::new(window, cx));
        let limit = cx.new(|cx| InputState::new(window, cx).default_value("20"));
        Self {
            searching: false,
            mode: "metadata",
            by_vector: false,
            full: false,
            _typed: [&text, &vector, &limit].map(|input| cx.observe(input, |_, _, cx| cx.notify())),
            text,
            vector,
            limit,
            selected: None,
            of,
            response: None,
            failure: None,
            running: None,
        }
    }

    /// Other rows: what was searched belonged to the last ones.
    fn turn_to(&mut self, context: &Option<SharedString>, rows: &Rc<[VectorRow]>) {
        if self.of.0 != *context || (!Rc::ptr_eq(&self.of.1, rows) && self.of.1 != *rows) {
            (self.running, self.response, self.failure, self.selected) = (None, None, None, None);
        }
        self.of = (context.clone(), rows.clone());
    }

    fn search(&mut self, search: &Search, window: &mut Window, cx: &mut Context<Self>) {
        let text = if self.by_vector { &self.vector } else { &self.text }.read(cx).value();
        let limit = self.limit.read(cx).value();
        self.running = None;
        self.failure = None;
        match request(self.by_vector, &text, &limit) {
            Err(failure) => self.failure = Some(failure.into()),
            Ok(request) => {
                let answer = search(request, window, cx);
                self.running = Some(cx.spawn_in(window, async move |held, cx| {
                    let answer = answer.await;
                    let _ = held.update(cx, |held, cx| {
                        held.running = None;
                        match answer {
                            Ok(response) => {
                                held.response = Some(response);
                                held.selected = None;
                                held.mode = "metadata";
                            }
                            Err(failure) => held.failure = Some(failure),
                        }
                        cx.notify();
                    });
                }));
            }
        }
        cx.notify();
    }
}

/// Vectors to browse and to search, with their metadata, coordinates and scores.
#[derive(IntoElement)]
pub struct VectorExplorer {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    rows: Rc<[VectorRow]>,
    context: Option<SharedString>,
    results: Option<VectorSearchResponse>,
    on_search: Option<Search>,
    size: FieldSize,
}

impl VectorExplorer {
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        rows: impl Into<Rc<[VectorRow]>>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            rows: rows.into(),
            context: None,
            results: None,
            on_search: None,
            size: FieldSize::default(),
        }
    }

    /// The bars, the rows, the detail and every control inside, together, relative to Density.
    /// Defaults to `Md`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    /// The dataset the rows belong to. Another one drops the search under way.
    pub fn context(mut self, context: impl Into<SharedString>) -> Self {
        self.context = Some(context.into());
        self
    }

    /// Results the application already has, until the person searches.
    pub fn search_results(mut self, results: VectorSearchResponse) -> Self {
        self.results = Some(results);
        self
    }

    /// Runs a search. A failure keeps what the person wrote and says why.
    pub fn on_search(
        mut self,
        search: impl Fn(VectorSearchRequest, &mut Window, &mut App) -> Task<Result<VectorSearchResponse, SharedString>>
        + 'static,
    ) -> Self {
        self.on_search = Some(Rc::new(search));
        self
    }
}

impl RenderOnce for VectorExplorer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let frame = Frame::new(&self.appearance.for_app(cx), self.size);
        let a = &frame.a;
        let s = a.spatial();
        let p = a.palette();
        let id = self.id;
        let held = window.use_keyed_state((id.clone(), "held"), cx, |window, cx| {
            Held::new((self.context.clone(), self.rows.clone()), window, cx)
        });
        held.update(cx, |held, _| held.turn_to(&self.context, &self.rows));
        let query = input(&id, window, cx);
        let typed = query.read(cx).value();
        let term = typed.trim().to_lowercase();

        let state = held.read(cx);
        let (searching, mode, by_vector, full) = (state.searching, state.mode, state.by_vector, state.full);
        let incoming = state.response.clone().or(self.results);
        let source = match (searching, &incoming) {
            (false, _) => self.rows.clone(),
            (true, Some(response)) => response.rows.clone(),
            (true, None) => Rc::new([]),
        };
        let found: Vec<&VectorRow> = source.iter().filter(|row| row.holds(&term)).collect();
        let active = found.iter().find(|row| Some(row.index) == state.selected).or(found.first()).copied();

        let change = |to: Rc<dyn Fn(&mut Held)>| {
            let held = held.clone();
            move |_: &mut Window, cx: &mut App| {
                held.update(cx, |held, cx| {
                    to(held);
                    cx.notify();
                })
            }
        };
        let choice = |label: &'static str, on: bool, to: Rc<dyn Fn(&mut Held)>| {
            frame.command((id.clone(), label), label, Some(on), change(to))
        };
        let mut about = format!("{}d", self.rows.iter().find(|row| row.dimension > 0).map_or(0, |row| row.dimension));
        if let Some(context) = &self.context {
            about = format!("{about} · {context}");
        }
        let view = frame.root(id.clone(), self.label).child(
            frame
                .toolbar()
                .children([("browse", false), ("search", true)].map(|(label, on)| {
                    choice(label, searching == on, Rc::new(move |held| (held.searching, held.selected) = (on, None)))
                }))
                .child(about),
        );

        let view = view.when(searching, |view| {
            let state = held.read(cx);
            let busy = state.running.is_some();
            let (name, typed) = if by_vector { ("Query vector", &state.vector) } else { ("Search text", &state.text) };
            let search = self.on_search.clone();
            let target = held.clone();
            let form = frame
                .toolbar()
                .children([("text", false), ("vector", true)].map(|(label, on)| {
                    let key = (id.clone(), format!("by-{label}"));
                    frame.command(key, label, Some(by_vector == on), change(Rc::new(move |held| held.by_vector = on)))
                }))
                .child(frame.labelled(name, frame.input_width(), Input::new(a, (id.clone(), name), typed, name)))
                .child(frame.labelled(
                    "Limit",
                    frame.number_width(3),
                    Input::new(a, (id.clone(), "limit"), &state.limit, "Limit"),
                ))
                .child(
                    Button::new(a, (id.clone(), "run"), if busy { "Searching…" } else { "Run search" })
                        .disabled(busy || search.is_none())
                        .on_click(move |_, window, cx| {
                            if let Some(search) = &search {
                                target.update(cx, |held, cx| held.search(search, window, cx));
                            }
                        }),
                )
                .when(busy, |form| {
                    let stop = change(Rc::new(|held| held.running = None));
                    form.child(
                        Button::new(a, (id.clone(), "stop"), "Cancel search").on_click(move |_, window, cx| stop(window, cx)),
                    )
                })
                .when(self.on_search.is_none(), |form| form.child("Search is not available for this dataset."));
            view.child(form)
                .children(state.failure.clone().map(|failure| {
                    frame.message(failure).id((id.clone(), "failure")).test_support().role(Role::Alert)
                }))
                .children(incoming.as_ref().and_then(|response| response.note.clone()).map(|note| frame.message(note)))
        });

        let bar = frame
            .toolbar()
            .children(
                ["metadata", "vector", "scores"]
                    .map(|label| choice(label, mode == label, Rc::new(move |held| held.mode = label))),
            )
            .child(frame.labelled(
                "Filter vectors",
                frame.input_width(),
                Input::new(a, (id.clone(), "filter"), &query, "Filter vectors"),
            ))
            .when(!typed.is_empty(), |bar| {
                let clear = clear(&query);
                bar.child(
                    Button::new(a, (id.clone(), "clear"), "Clear filter").on_click(move |_, window, cx| clear(window, cx)),
                )
            })
            .child(format!("{} rows", found.len()));
        let view = view.child(bar);

        let Some(active) = active else {
            let why = if !typed.is_empty() {
                "No vectors match the filter."
            } else if searching && incoming.is_none() {
                "No vector search has been run."
            } else {
                "No vector rows returned."
            };
            return view.child(frame.message(why));
        };
        if mode == "scores" {
            let columns = || {
                vec![
                    DataColumn::new("id"),
                    DataColumn::new("ranking metric").numeric(),
                    DataColumn::new("metric type"),
                    DataColumn::new("magnitude").numeric(),
                ]
            };
            let rows = found.iter().map(|row| {
                vec![
                    row.id.clone(),
                    row.scalar.map_or("n/a".into(), |scalar| format!("{scalar:.6}")).into(),
                    row.metric().into(),
                    format!("{:.6}", row.magnitude()).into(),
                ]
            });
            let scores = frame.table(&id, "Vector scores".into(), columns, rows.collect(), Some(80), window, cx);
            return view.child(scores.min_h_0());
        }

        // A vector a filter brings back was here all along; those of a search are another list.
        let all = source.iter().map(|row| (searching, row.id.clone()));
        let arriving = motion::row_arrivals(id.clone(), all, a, window, cx);
        let turned = frame.turned(&id, &active.id, window, cx);
        let list = div()
            .id((id.clone(), "vectors"))
            .test_support()
            .role(Role::Region)
            .aria_label("Vectors")
            .min_w_0()
            .children(found.iter().map(|row| {
                let index = row.index;
                let some: Vec<_> =
                    row.metadata.iter().take(3).map(|(key, value)| format!("{key}={}", compact(value))).collect();
                let pick = change(Rc::new(move |held| held.selected = Some(index)));
                let arrival = arriving.get(&(searching, row.id.clone())).copied();
                frame
                    .row((id.clone(), format!("row-{index}")), row.id.clone(), index == active.index, arrival, pick)
                    .child(row.id.clone())
                    .child(format!("{}d", row.dimension))
                    .child(some.join(" · "))
            }));

        let returned = !active.vector.is_empty();
        let magnitude = if returned { format!("{:.6}", active.magnitude()) } else { "n/a".into() };
        let body = frame
            .detail(&id, "Vector details", turned)
            .child(format!("{} · {}d · magnitude {magnitude}", active.id, active.dimension));
        let body = if mode == "metadata" {
            let mut coordinates = format!("coordinates: {}", if returned { "returned" } else { "not returned" });
            if let Some(column) = &active.column {
                coordinates = format!("{coordinates} · {column}");
            }
            body.child(coordinates)
                .when(active.scalar_column.is_some(), |body| {
                    let value = active.scalar.map_or("n/a".into(), |scalar| scalar.to_string());
                    body.child(format!("{}: {value}", active.metric()))
                })
                .child(div().children(active.metadata.iter().map(|(key, value)| {
                    div().child(div().text_color(p.muted.gpui()).child(key.clone())).child(frame.value(compact(value)))
                })))
        } else if !returned {
            body.child(format!(
                "This result reports a {}d vector, but the coordinate array was not returned.",
                active.dimension
            ))
        } else {
            let (track, bar) = (p.border_muted().gpui(), p.primary.gpui());
            // A bar moves to the coordinate that takes its place; the figures change at once.
            let shares: Vec<_> = active.shares().take(COORDINATES).collect();
            let lengths = shares.iter().map(|share| *share as f32 / 100.).collect();
            let lengths = motion::follow((id.clone(), "coordinates"), lengths, a, window, cx);
            let bars = active.vector.iter().zip(shares).zip(lengths).enumerate();
            body.child(format!("{} dimensions", active.vector.len()))
                .children(bars.map(|(index, ((value, share), length))| {
                    div()
                        .flex()
                        .items_center()
                        .gap(s.gap_md())
                        .child(index.to_string())
                        .child(
                            div()
                                .id((id.clone(), format!("coordinate-{index}")))
                                .role(Role::Meter)
                                .aria_label(format!("Coordinate {index} magnitude"))
                                .aria_min_numeric_value(0.)
                                .aria_max_numeric_value(100.)
                                .aria_numeric_value(share)
                                .flex_1()
                                .h(s.inset_sm())
                                .overflow_hidden()
                                .rounded(a.choice_radius())
                                .bg(track)
                                .child(div().h_full().w(relative(length)).bg(bar)),
                        )
                        .child(format!("{value:.5}"))
                }))
                .when(active.vector.len() > COORDINATES, |body| body.child(format!("Showing first {COORDINATES} dimensions.")))
                .child({
                    let name = "Full coordinates";
                    let every = active.vector.iter().map(f64::to_string).collect::<Vec<_>>().join(",");
                    let toggle = quiet(a, (id.clone(), "full"), name, None, change(Rc::new(|held| held.full = !held.full)))
                        .aria_expanded(full)
                        .text_color(p.ink.gpui())
                        .flex()
                        .items_center()
                        .child(marker(a.text_size(frame.role()), p.ink.gpui(), full))
                        .child(name);
                    div().child(toggle).when(full, |all| {
                        all.child(frame.value(format!("[{every}]")).id((id.clone(), "coordinates")).test_support())
                    })
                })
        };
        view.child(frame.split(&id, list, body, window, cx))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_request_is_read_as_the_webs() {
        assert_eq!(numbers("[1, -0.5 2e1]"), Ok(vec![1., -0.5, 20.]));
        assert_eq!(numbers(" [] "), Err("Paste a numeric vector first."));
        assert_eq!(numbers("1, x"), Err("Vector contains a non-numeric value."));
        let limits = ["", "0", "-3", "7.9", "900", "x"].map(|limit| request(false, "cloud", limit).unwrap().limit);
        assert_eq!(limits, [20, 20, 1, 7, 200, 20]);
        assert_eq!(request(false, "  ", "20"), Err("Enter text to search."));
        assert_eq!(request(true, "1 2", "20").unwrap().query, VectorQuery::Vector(vec![1., 2.]));
    }

    #[test]
    fn a_row_names_its_metric_and_measures_its_coordinates() {
        let row = VectorRow::new(0, "Cloud", vec![3., -4.]).metadata([("city", json!("Rio")), ("tags", json!(["a"]))]);
        assert_eq!(row.magnitude(), 5.);
        assert_eq!(row.shares().collect::<Vec<_>>(), [75., 100.]);
        assert_eq!(VectorRow::new(0, "small", vec![0.5]).shares().collect::<Vec<_>>(), [50.]);
        assert!(row.holds("rio") && row.holds("[\"a\"]") && row.holds("clo") && !row.holds("city"));
        let metric = |column: &str| row.clone().scalar(column, 1.).metric();
        assert_eq!(row.metric(), "ranking metric");
        assert_eq!(metric("cosine_distance"), "search distance · cosine_distance");
        assert_eq!(metric("bm25_score"), "score · bm25_score");
        assert_eq!(metric("l2_norm"), "vector magnitude · l2_norm");
        assert_eq!(metric("rank"), "ranking metric · rank");
    }
}
