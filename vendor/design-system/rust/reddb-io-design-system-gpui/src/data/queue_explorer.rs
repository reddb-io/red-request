//! QueueExplorer: the web's `queue-explorer.ts`: a queue's messages, the events they carry,
//! the commands that act on it, and a form that inserts one through the application.
use super::explorer::{Frame, clear, compare, input};
use super::DataColumn;
use super::charts::time_axes::iso;
use crate::Appearance;
use crate::base::{
    Button, EmptyState, FieldSize, Input, StateIllustration, Textarea, ToggleButton, ToggleGroup, ToggleOption,
    illustrations, motion,
};
use gpui_kit::component::input::TextareaState;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    App, AppContext as _, Context, ElementId, Entity, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _, Subscription, Task, TestSupportExt as _,
    Window, div,
};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::rc::Rc;

/// A message in the queue and how its delivery stands.
#[derive(Clone, Debug, PartialEq)]
pub struct QueueMessage {
    index: usize,
    id: SharedString,
    message: Value,
    state: SharedString,
    consumer: Option<SharedString>,
    dlc: Option<SharedString>,
    values: Value,
}

impl QueueMessage {
    /// A message at `index` of the result, with its payload and its state, such as "pending".
    pub fn new(index: usize, id: impl Into<SharedString>, message: impl Into<Value>, state: impl Into<SharedString>) -> Self {
        Self {
            index,
            id: id.into(),
            message: message.into(),
            state: state.into(),
            consumer: None,
            dlc: None,
            values: Value::Object(Default::default()),
        }
    }

    /// Who is working on it.
    pub fn consumer(mut self, consumer: impl Into<SharedString>) -> Self {
        self.consumer = Some(consumer.into());
        self
    }

    /// The dead-letter collection it goes to.
    pub fn dlc(mut self, dlc: impl Into<SharedString>) -> Self {
        self.dlc = Some(dlc.into());
        self
    }

    /// The whole row, for the JSON view.
    pub fn values(mut self, values: Value) -> Self {
        self.values = values;
        self
    }

    fn holds(&self, term: &str) -> bool {
        term.is_empty()
            || self.id.to_lowercase().contains(term)
            || self.state.to_lowercase().contains(term)
            || shown(&self.message).to_lowercase().contains(term)
    }
}

/// A change the queue carries, taken out of a message by the application.
#[derive(Clone, Debug, PartialEq)]
pub struct QueueEvent {
    message: SharedString,
    collection: SharedString,
    op: SharedString,
    entity: SharedString,
    lsn: Option<u64>,
    time: Option<i64>,
    after: Value,
}

impl QueueEvent {
    /// An event of the message `message`: `op`, such as "insert", on `entity` of `collection`.
    pub fn new(
        message: impl Into<SharedString>,
        collection: impl Into<SharedString>,
        op: impl Into<SharedString>,
        entity: impl Into<SharedString>,
    ) -> Self {
        Self {
            message: message.into(),
            collection: collection.into(),
            op: op.into(),
            entity: entity.into(),
            lsn: None,
            time: None,
            after: Value::Null,
        }
    }

    /// Its position in the log.
    pub fn lsn(mut self, lsn: u64) -> Self {
        self.lsn = Some(lsn);
        self
    }

    /// When it happened, in milliseconds since 1970.
    pub fn time(mut self, time: i64) -> Self {
        self.time = Some(time);
        self
    }

    /// What the entity became.
    pub fn after(mut self, after: impl Into<Value>) -> Self {
        self.after = after.into();
        self
    }
}

/// A command that acts on the queue, to read and copy. The explorer never runs it.
#[derive(Clone, Debug, PartialEq)]
pub struct QueueCommand {
    label: SharedString,
    query: SharedString,
    mutates: bool,
    note: SharedString,
}

impl QueueCommand {
    pub fn new(
        label: impl Into<SharedString>,
        query: impl Into<SharedString>,
        mutates: bool,
        note: impl Into<SharedString>,
    ) -> Self {
        Self { label: label.into(), query: query.into(), mutates, note: note.into() }
    }
}

/// `displayQueueValue`: a string as it is, anything else as JSON on one line.
fn shown(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        value => value.to_string(),
    }
}

/// `queuePayload`: JSON when it is JSON, otherwise the text.
fn payload(text: &str) -> Value {
    serde_json::from_str(text.trim()).unwrap_or_else(|_| text.trim().into())
}

#[derive(Debug, Default, PartialEq)]
struct Summary {
    consumers: usize,
    counts: Vec<(String, usize)>,
    sources: Vec<String>,
    dlcs: Vec<SharedString>,
}

/// `queueSummary`: the states in the order they appear, then the operations by name.
fn summary(messages: &[QueueMessage]) -> Summary {
    let (mut active, mut sources, mut operations) = (HashSet::new(), BTreeSet::new(), BTreeMap::<&str, usize>::new());
    let mut found = Summary::default();
    for message in messages {
        match found.counts.iter_mut().find(|(state, _)| *state == message.state.as_ref()) {
            Some((_, count)) => *count += 1,
            None => found.counts.push((message.state.to_string(), 1)),
        }
        let state = message.state.to_lowercase();
        if let Some(consumer) = &message.consumer
            && ["active", "leased", "processing", "running"].iter().any(|word| state.contains(word))
        {
            active.insert(consumer);
        }
        if let Some(dlc) = &message.dlc
            && !found.dlcs.contains(dlc)
        {
            found.dlcs.push(dlc.clone());
        }
        if let Some(op) = message.message.get("op").and_then(Value::as_str) {
            *operations.entry(op).or_default() += 1;
        }
        if let Some(source) = message.message.get("collection").and_then(Value::as_str) {
            sources.insert(source.to_owned());
        }
    }
    let mut operations: Vec<_> = operations.into_iter().map(|(op, count)| (op.to_owned(), count)).collect();
    operations.sort_by(|a, b| compare(&a.0, &b.0));
    found.counts.extend(operations);
    found.consumers = active.len();
    found.sources = sources.into_iter().collect();
    found
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Reason {
    Empty,
    Filtered,
    Unsupported,
}

impl Reason {
    /// `queueEmptyReason`.
    fn of(total: usize, found: usize, events: usize, mode: &str) -> Option<Self> {
        match mode {
            "commands" => None,
            _ if total == 0 => Some(Self::Empty),
            _ if found == 0 => Some(Self::Filtered),
            "events" if events == 0 => Some(Self::Unsupported),
            _ => None,
        }
    }

    fn words(self) -> (&'static str, &'static str) {
        match self {
            Self::Empty => (
                "No queue messages returned",
                "This result contains no messages. The queue may be empty or the query may exclude available messages.",
            ),
            Self::Filtered => {
                ("No messages match this filter", "Clear the search to show the returned queue messages.")
            }
            Self::Unsupported => (
                "No event envelopes in these messages",
                "Messages were returned without event envelopes. Inspect their message payloads instead.",
            ),
        }
    }
}

type Enqueue = Rc<dyn Fn(Value, &mut Window, &mut App) -> Task<Result<(), SharedString>>>;

/// What the explorer keeps: its view, the chosen message and the message being written.
struct Held {
    mode: SharedString,
    selected: Option<usize>,
    composing: bool,
    context: Option<SharedString>,
    draft: Entity<TextareaState>,
    failure: Option<SharedString>,
    inserted: usize,
    /// The insertion under way. Letting go of it drops its answer.
    running: Option<Task<()>>,
    _typed: Subscription,
}

impl Held {
    fn new(context: Option<SharedString>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let draft = cx.new(|cx| TextareaState::new(window, cx));
        Self {
            mode: "events".into(),
            selected: None,
            composing: false,
            context,
            _typed: cx.observe(&draft, |_, _, cx| cx.notify()),
            draft,
            failure: None,
            inserted: 0,
            running: None,
        }
    }

    /// Another queue: what was being written and sent belonged to the last one.
    fn turn_to(&mut self, context: &Option<SharedString>, window: &mut Window, cx: &mut Context<Self>) {
        if self.context == *context {
            return;
        }
        self.context = context.clone();
        (self.running, self.failure, self.inserted, self.selected) = (None, None, 0, None);
        self.draft.update(cx, |draft, cx| draft.set_value("", window, cx));
    }

    fn send(&mut self, enqueue: &Enqueue, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.draft.read(cx).value();
        if text.trim().is_empty() || self.running.is_some() {
            return;
        }
        self.failure = None;
        let answer = enqueue(payload(&text), window, cx);
        self.running = Some(cx.spawn_in(window, async move |held, cx| {
            let answer = answer.await;
            let _ = held.update_in(cx, |held, window, cx| {
                held.running = None;
                match answer {
                    Ok(()) => {
                        held.inserted += 1;
                        held.draft.update(cx, |draft, cx| draft.set_value("", window, cx));
                    }
                    Err(failure) => held.failure = Some(failure),
                }
                cx.notify();
            });
        }));
        cx.notify();
    }
}

/// A queue's messages, its events, its commands and the messages as JSON.
#[derive(IntoElement)]
pub struct QueueExplorer {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    messages: Rc<[QueueMessage]>,
    events: Rc<[QueueEvent]>,
    commands: Rc<[QueueCommand]>,
    context: Option<SharedString>,
    error: Option<SharedString>,
    on_enqueue: Option<Enqueue>,
    size: FieldSize,
}

impl QueueExplorer {
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        messages: impl Into<Rc<[QueueMessage]>>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            messages: messages.into(),
            events: Rc::new([]),
            commands: Rc::new([]),
            context: None,
            error: None,
            on_enqueue: None,
            size: FieldSize::default(),
        }
    }

    /// The bars, the rows, the detail and every control inside, together, relative to Density.
    /// Defaults to `Md`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    /// The changes the messages carry.
    pub fn events(mut self, events: impl Into<Rc<[QueueEvent]>>) -> Self {
        self.events = events.into();
        self
    }

    /// The commands to show. The explorer never runs one.
    pub fn commands(mut self, commands: impl Into<Rc<[QueueCommand]>>) -> Self {
        self.commands = commands.into();
        self
    }

    /// The collection the queue belongs to. Another one drops the message being written.
    pub fn context(mut self, context: impl Into<SharedString>) -> Self {
        self.context = Some(context.into());
        self
    }

    /// Why the query failed, in place of its messages.
    pub fn error(mut self, error: impl Into<SharedString>) -> Self {
        self.error = Some(error.into());
        self
    }

    /// Inserts a message: JSON when the person wrote JSON, otherwise text. A failure keeps
    /// what they wrote. Without this the queue is only read.
    pub fn on_enqueue(
        mut self,
        enqueue: impl Fn(Value, &mut Window, &mut App) -> Task<Result<(), SharedString>> + 'static,
    ) -> Self {
        self.on_enqueue = Some(Rc::new(enqueue));
        self
    }
}

impl RenderOnce for QueueExplorer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let appearance = self.appearance.for_app(cx);
        let frame = Frame::new(&appearance, self.size);
        let a = &frame.a;
        let id = self.id;
        let view = frame.root(id.clone(), self.label);
        if let Some(error) = self.error {
            return view.child(frame.message(error).id((id, "error")).role(Role::Alert));
        }
        let held = window.use_keyed_state((id.clone(), "held"), cx, |window, cx| Held::new(self.context.clone(), window, cx));
        held.update(cx, |held, cx| held.turn_to(&self.context, window, cx));
        let query = input(&id, window, cx);
        let typed = query.read(cx).value();
        let term = typed.trim().to_lowercase();
        let found: Vec<&QueueMessage> = self.messages.iter().filter(|message| message.holds(&term)).collect();
        let ids: HashSet<&SharedString> = found.iter().map(|message| &message.id).collect();
        let events: Vec<&QueueEvent> = self.events.iter().filter(|event| ids.contains(&event.message)).collect();
        let summary = summary(&self.messages);

        let show = |mode: SharedString| {
            let held = held.clone();
            move |_: &mut Window, cx: &mut App| {
                held.update(cx, |held, cx| {
                    held.mode = mode.clone();
                    cx.notify();
                })
            }
        };
        let modes = ["events", "messages", "commands", "json"].map(|mode| ToggleOption::new(mode, mode));
        let mut count = format!("{} messages · {} events · {} active consumers", found.len(), events.len(), summary.consumers);
        if let Some(context) = &self.context {
            count = format!("{count} · {context}");
        }
        let forget = {
            let (held, clear) = (held.clone(), clear(&query));
            move |window: &mut Window, cx: &mut App| {
                held.update(cx, |held, _| held.selected = None);
                clear(window, cx);
            }
        };
        let (mode, composing) = (held.read(cx).mode.clone(), held.read(cx).composing);
        let bar = frame
            .toolbar()
            .child({
                let held = held.clone();
                ToggleGroup::new(a, (id.clone(), "modes"), "Queue view", modes)
                    .label_hidden(true)
                    .value(mode.clone())
                    .on_change(move |mode, _, cx| {
                        held.update(cx, |held, cx| {
                            held.mode = mode.clone();
                            cx.notify();
                        })
                    })
            })
            .child({
                let held = held.clone();
                ToggleButton::new(a, (id.clone(), "insert"), "insert", composing)
                    .disabled(self.on_enqueue.is_none())
                    .on_change(move |pressed, _, cx| {
                        held.update(cx, |held, cx| {
                            held.composing = *pressed;
                            cx.notify();
                        })
                    })
            })
            .child(frame.labelled(
                "Filter queue messages",
                frame.input_width(),
                Input::new(a, (id.clone(), "filter"), &query, "Filter queue messages"),
            ))
            .when(!typed.is_empty(), |bar| {
                let forget = forget.clone();
                bar.child(
                    Button::new(a, (id.clone(), "clear"), "Clear queue filter")
                        .on_click(move |_, window, cx| forget(window, cx)),
                )
            })
            .child(count)
            .when(!summary.sources.is_empty(), |bar| bar.child(format!("from {}", summary.sources.join(", "))))
            .when(!summary.dlcs.is_empty(), |bar| bar.child(format!("dlc {}", summary.dlcs.join(", "))));

        let composer = composing.then(|| {
            let state = held.read(cx);
            let (busy, ready) = (state.running.is_some(), !state.draft.read(cx).value().trim().is_empty());
            let answer = match (&state.failure, state.inserted) {
                (Some(failure), _) => Some((Role::Alert, failure.clone())),
                (None, 0) => None,
                (None, count) => {
                    let said = format!("{count} inserted. Refresh the collection to reload messages.");
                    Some((Role::Status, said.into()))
                }
            };
            let send = self.on_enqueue.clone();
            let target = held.clone();
            frame
                .toolbar()
                .id((id.clone(), "composer"))
                .test_support()
                .child(frame.labelled(
                    "Message payload",
                    frame.text_area_width(),
                    Textarea::new(a, (id.clone(), "payload"), &state.draft, "Message payload"),
                ))
                .child(
                    Button::new(a, (id.clone(), "send"), if busy { "Inserting…" } else { "Insert message" })
                        .disabled(busy || !ready || send.is_none())
                        .on_click(move |_, window, cx| {
                            if let Some(send) = &send {
                                target.update(cx, |held, cx| held.send(send, window, cx));
                            }
                        }),
                )
                .children(answer.map(|(role, text)| div().id((id.clone(), "answer")).test_support().role(role).child(text)))
        });

        let reason = Reason::of(self.messages.len(), found.len(), events.len(), &mode);
        let body = if let Some(reason) = reason {
            let (title, description) = reason.words();
            let art = if reason == Reason::Filtered { &illustrations::SEARCH_EMPTY } else { &illustrations::QUEUE_EMPTY_COMPACT };
            let go = |label: &'static str, mode: &'static str| {
                let show = show(mode.into());
                Button::new(a, (id.clone(), "way-out"), label).on_click(move |_, window, cx| show(window, cx))
            };
            let action = match reason {
                Reason::Filtered => Some(
                    Button::new(a, (id.clone(), "way-out"), "Clear queue filter")
                        .on_click(move |_, window, cx| forget(window, cx)),
                ),
                Reason::Unsupported => Some(go("View messages", "messages")),
                Reason::Empty if !self.commands.is_empty() => Some(go("View queue commands", "commands")),
                Reason::Empty => None,
            };
            let empty = EmptyState::new(&appearance, (id.clone(), "empty"), title)
                .size(self.size)
                .description(description)
                .bordered(false)
                .media(StateIllustration::new(a, art).size(frame.art()));
            div()
                .p(frame.inset())
                .child(action.into_iter().fold(empty, EmptyState::action))
                .into_any_element()
        } else {
            match mode.as_ref() {
                "events" => {
                    let caption = self.context.as_ref().map_or("Queue events".into(), |context| format!("{context} events"));
                    let columns = || {
                        vec![
                            DataColumn::new("time"),
                            DataColumn::new("source"),
                            DataColumn::new("op"),
                            DataColumn::new("entity"),
                            DataColumn::new("lsn").numeric(),
                            DataColumn::new("after"),
                        ]
                    };
                    let rows = events.iter().map(|event| {
                        vec![
                            event.time.map_or("-".into(), |time| iso(time).replace('T', " ").chars().take(19).collect::<String>()).into(),
                            event.collection.clone(),
                            event.op.clone(),
                            event.entity.clone(),
                            event.lsn.map_or("-".into(), |lsn| lsn.to_string()).into(),
                            shown(&event.after).into(),
                        ]
                    });
                    frame.table(&id, caption.into(), columns, rows.collect(), Some(80), window, cx).min_h_0().into_any_element()
                }
                "commands" => {
                    let commands = self.commands.iter().map(|command| {
                        let kind = if command.mutates { "mutates" } else { "read-only" };
                        div()
                            .flex()
                            .flex_col()
                            .child(format!("{} · {kind}", command.label))
                            .child(frame.value(command.query.clone()))
                            .child(command.note.clone())
                    });
                    frame
                        .detail(&id, "Queue commands", None)
                        .children(commands)
                        .when(self.commands.is_empty(), |list| list.child("No queue commands provided."))
                        .into_any_element()
                }
                "json" => {
                    let all = Value::Array(found.iter().map(|message| message.values.clone()).collect());
                    frame.raw(&id, serde_json::to_string_pretty(&all).unwrap_or_default()).into_any_element()
                }
                _ => {
                    let selected = held.read(cx).selected;
                    let active = found.iter().find(|message| Some(message.index) == selected).copied();
                    // A message a filter brings back was here all along.
                    let all = self.messages.iter().map(|message| message.id.clone());
                    let arriving = motion::row_arrivals(id.clone(), all, a, window, cx);
                    let turned = frame.turned(&id, active.map_or("", |active| active.id.as_str()), window, cx);
                    let list = div()
                        .id((id.clone(), "messages"))
                        .test_support()
                        .role(Role::Region)
                        .aria_label("Messages")
                        .min_w_0()
                        .children(found.iter().map(|message| {
                            let (held, index) = (held.clone(), message.index);
                            let name = format!("{} {}", message.id, message.state);
                            let key = (id.clone(), format!("message-{index}"));
                            let chosen = active.is_some_and(|active| active.index == index);
                            let pick = move |_: &mut Window, cx: &mut App| {
                                held.update(cx, |held, cx| {
                                    held.selected = Some(index);
                                    cx.notify();
                                })
                            };
                            frame
                                .row(key, name, chosen, arriving.get(&message.id).copied(), pick)
                                .child(message.id.clone())
                                .child(message.state.clone())
                                .child(message.consumer.clone().unwrap_or_default())
                                .child(div().min_w_0().truncate().child(shown(&message.message)))
                        }));
                    let body = frame.detail(&id, "Message details", turned).map(|body| match active {
                        Some(active) => {
                            let name = |value: &Option<SharedString>| value.clone().unwrap_or("none".into());
                            body.child(format!("{} · {}", active.id, active.state))
                                .child(format!("consumer {} · dlc {}", name(&active.consumer), name(&active.dlc)))
                                .child(frame.value(shown(&active.message)))
                        }
                        None => body.child("Select a message to inspect payload, delivery state, consumer, and DLC link."),
                    });
                    frame.split(&id, list, body, window, cx)
                }
            }
        };
        let counts = frame.toolbar().children(summary.counts.into_iter().map(|(name, count)| div().child(format!("{name} {count}"))));
        view.child(bar).children(composer).child(body).child(counts)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_queue_is_counted_and_filtered_as_the_webs() {
        let messages = [
            QueueMessage::new(0, "a", json!({ "op": "update", "collection": "orders" }), "leased").consumer("w1").dlc("dead"),
            QueueMessage::new(1, "b", json!({ "op": "insert", "collection": "cities" }), "pending").consumer("w2"),
            QueueMessage::new(2, "c", "Plain", "leased").consumer("w1").dlc("dead"),
        ];
        let found = summary(&messages);
        assert_eq!(found.consumers, 1);
        assert_eq!(found.counts, [("leased", 2), ("pending", 1), ("insert", 1), ("update", 1)].map(|(n, c)| (n.into(), c)));
        assert_eq!(found.sources, ["cities", "orders"]);
        assert_eq!(found.dlcs, ["dead"]);
        let holding = |term: &str| messages.iter().filter(|message| message.holds(term)).count();
        assert_eq!(["", "pend", "plain", "orders", "z"].map(holding), [3, 1, 1, 1, 0]);
    }

    #[test]
    fn an_empty_view_says_why_and_a_payload_is_json_when_it_can_be() {
        assert_eq!(Reason::of(0, 0, 0, "events"), Some(Reason::Empty));
        assert_eq!(Reason::of(3, 0, 0, "messages"), Some(Reason::Filtered));
        assert_eq!(Reason::of(3, 3, 0, "events"), Some(Reason::Unsupported));
        assert_eq!(Reason::of(3, 3, 0, "messages"), None);
        assert_eq!(Reason::of(0, 0, 0, "commands"), None);
        assert_eq!(payload(" {\"a\": 1} "), json!({ "a": 1 }));
        assert_eq!(payload(" hello "), json!("hello"));
    }
}
