use super::geometry::span_on_track;
use crate::base::motion::{ArrivalFrame, Arrivals, Ripple};
use crate::base::{Badge, Button, ButtonVariant, Card, CollectionFeedback, CollectionState, StatusIndicator, Text, Tone, feedback, status_dot};
use crate::specs::event_log as event_log_spec;
use crate::{Appearance, ControlSize, TextRole, TypeRole as _};
use gpui_kit::{
    AnyElement, App, ClickEvent, ElementId, FocusHandle, InteractiveElement as _, IntoElement, ParentElement,
    RenderOnce, Role, ScrollStrategy, SharedString, StatefulInteractiveElement as _, Styled as _,
    TestSupportExt as _, UniformListScrollHandle, Window, div, prelude::FluentBuilder as _, px, relative,
};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Instant;

/// Timestamped activity timeline with category/actor/tone entries.
#[derive(IntoElement)]
pub struct ActivityTimeline {
    appearance: Appearance,
    events: Vec<(SharedString, SharedString, Tone)>,
}

impl ActivityTimeline {
    pub fn new(appearance: &Appearance, events: Vec<(SharedString, SharedString, Tone)>) -> Self {
        Self {
            appearance: appearance.clone(),
            events,
        }
    }
}

impl RenderOnce for ActivityTimeline {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let s = a.spatial();
        let mut col = div().w_full().flex().flex_col().gap(s.gap_sm());
        for (ts, summary, tone) in self.events {
            col = col.child(
                div()
                    .w_full()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(s.gap_sm())
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(s.gap_sm())
                            .child(StatusIndicator::new(a, summary.clone()).tone(tone))
                            .child(Text::new(a, summary).role(TextRole::Body)),
                    )
                    .child(Text::new(a, ts).role(TextRole::Code).muted(true)),
            );
        }
        Card::new(a).child(col)
    }
}

/// Monospace code input/editor field with optional language tag and line gutter.
#[derive(IntoElement)]
pub struct CodeField {
    appearance: Appearance,
    id: ElementId,
    language: Option<SharedString>,
    code: SharedString,
}

impl CodeField {
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        code: impl Into<SharedString>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            language: None,
            code: code.into(),
        }
    }

    pub fn language(mut self, language: impl Into<SharedString>) -> Self {
        self.language = Some(language.into());
        self
    }
}

impl RenderOnce for CodeField {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let s = a.spatial();
        let mut root = div()
            .id(self.id.clone())
            .test_support()
            .role(Role::TextInput)
            .w_full()
            .rounded(a.radius())
            .border_1()
            .border_color(a.palette().border.gpui())
            .bg(a.palette().sunken.gpui())
            .overflow_hidden()
            .flex()
            .flex_col();
        if let Some(lang) = self.language {
            root = root.child(
                div()
                    .w_full()
                    .px(s.inset_sm())
                    .py(px(4.))
                    .border_b_1()
                    .border_color(a.palette().border.gpui())
                    .bg(a.palette().raised.gpui())
                    .child(Badge::new(a, (self.id, "lang"), lang)),
            );
        }
        let mut lines = div().w_full().p(s.inset_sm()).flex().flex_col().gap(px(2.));
        for (idx, line) in self.code.lines().enumerate() {
            lines = lines.child(
                div()
                    .w_full()
                    .flex()
                    .flex_row()
                    .gap(s.gap_sm())
                    .child(
                        div()
                            .w(px(28.))
                            .flex_none()
                            .child(Text::new(a, format!("{:>3}", idx + 1)).role(TextRole::Code).muted(true)),
                    )
                    .child(Text::new(a, line.to_string()).role(TextRole::Code)),
            );
        }
        root.child(lines)
    }
}

/// Structured document inspector frame showing document path/title and formatted content.
#[derive(IntoElement)]
pub struct DocumentViewer {
    appearance: Appearance,
    title: SharedString,
    content: SharedString,
}

impl DocumentViewer {
    pub fn new(
        appearance: &Appearance,
        title: impl Into<SharedString>,
        content: impl Into<SharedString>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            title: title.into(),
            content: content.into(),
        }
    }
}

impl RenderOnce for DocumentViewer {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let s = a.spatial();
        Card::new(a)
            .child(Text::new(a, self.title).role(TextRole::Heading).medium(true))
            .child(
                div()
                    .w_full()
                    .p(s.inset_sm())
                    .rounded(a.radius())
                    .bg(a.palette().sunken.gpui())
                    .child(Text::new(a, self.content).role(TextRole::Code)),
            )
    }
}

/// One event in an [`EventLog`]: a stable id, its display time, an optional
/// source, the message, an optional tone for its ink and an optional duration.
#[derive(Clone, Debug)]
pub struct LogEvent {
    pub id: SharedString,
    pub time: SharedString,
    pub source: Option<SharedString>,
    pub message: SharedString,
    pub tone: Option<Tone>,
    pub duration: Option<SharedString>,
}

impl LogEvent {
    pub fn new(
        id: impl Into<SharedString>,
        time: impl Into<SharedString>,
        message: impl Into<SharedString>,
    ) -> Self {
        Self { id: id.into(), time: time.into(), source: None, message: message.into(), tone: None, duration: None }
    }

    /// Where the event came from, shown after the time.
    pub fn source(mut self, source: impl Into<SharedString>) -> Self {
        self.source = Some(source.into());
        self
    }

    /// Draws the message in the tone's feedback ink; `Neutral` keeps the foreground.
    /// In the line layout the tone colours the status dot instead.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = Some(tone);
        self
    }

    /// How long the event took, as displayed (`"38 ms"`); the line layout shows it before the time.
    pub fn duration(mut self, duration: impl Into<SharedString>) -> Self {
        self.duration = Some(duration.into());
        self
    }
}

/// An EventLog's row rhythm: each event is units of its size's row role.
pub type EventLogSize = event_log_spec::Size;

/// How an [`EventLog`] lays out each event, the same as the web's `layout`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum EventLogLayout {
    /// Two units: the muted time and source over the tone-inked message.
    #[default]
    Stacked,
    /// One unit, for developer and network logs: the tone's status dot, the
    /// source as a muted tag, the message truncating, then the duration and
    /// the time as trailing tabular figures in the code family.
    Line,
}

impl EventLogLayout {
    /// How many row-role units one event takes.
    pub fn units(self) -> f32 {
        match self {
            Self::Stacked => 2.,
            Self::Line => 1.,
        }
    }
}

type FollowHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type RetryHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// A bounded, followable log of timestamped events, the same as the web's
/// EventLog: a titled header with the follow control, then each event on two
/// lines, the muted time and source over the message.
#[derive(IntoElement)]
pub struct EventLog {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    events: Vec<LogEvent>,
    size: EventLogSize,
    layout: EventLogLayout,
    source_width: Option<gpui_kit::Pixels>,
    limit: usize,
    query: SharedString,
    following: bool,
    on_following_change: Option<FollowHandler>,
    empty_label: SharedString,
    state: CollectionState,
    error_message: SharedString,
    retry_label: SharedString,
    loading_rows: usize,
    on_retry: Option<RetryHandler>,
    selected: Option<SharedString>,
    on_select: Option<SelectHandler>,
    framed: bool,
    fill: bool,
    dividers: bool,
    time_position: EventLogTimePosition,
}

/// Where the line layout puts the time, from the shared Spec (`event-log.spec.json`).
pub use crate::specs::event_log::TimePosition as EventLogTimePosition;

type SelectHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// Events the web keeps in view at once.
const EVENT_LOG_VISIBLE_ROWS: f32 = 6.;

impl EventLog {
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        events: Vec<LogEvent>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            events,
            size: EventLogSize::Md,
            layout: EventLogLayout::Stacked,
            source_width: None,
            limit: 200,
            query: SharedString::default(),
            following: false,
            on_following_change: None,
            empty_label: "No matching events".into(),
            state: CollectionState::Ready,
            error_message: "Could not load events.".into(),
            retry_label: "Retry".into(),
            loading_rows: 5,
            on_retry: None,
            selected: None,
            on_select: None,
            framed: true,
            fill: false,
            dividers: false,
            time_position: EventLogTimePosition::Trailing,
        }
    }

    /// `true` (default) scrolls the events in a framed region: the md radius, the muted edge
    /// and the base surface. `false` draws them flush, with no edge, radius or surface, and the
    /// title as the log's accessible name alone, for a host pane that frames and names the log,
    /// such as a developer console. A follow control keeps its row.
    pub fn framed(mut self, framed: bool) -> Self {
        self.framed = framed;
        self
    }

    /// Take the parent's height: the events scroll inside it, virtualized, instead of six rows.
    pub fn fill(mut self, fill: bool) -> Self {
        self.fill = fill;
        self
    }

    /// A faint rule (the muted colour at 60%) under each event but the last, for a dense
    /// console read row by row. Off by default.
    pub fn dividers(mut self, dividers: bool) -> Self {
        self.dividers = dividers;
        self
    }

    /// Where the line layout puts the time: `Trailing` (default) after the duration, or
    /// `Leading` straight after the status dot, before the source, as a developer console
    /// reads (`time · source · message … duration`). The stacked layout always leads with it.
    pub fn time_position(mut self, position: EventLogTimePosition) -> Self {
        self.time_position = position;
        self
    }

    /// The selected event, by id: drawn in the shared selection fill, as a selected ListRow.
    pub fn selected(mut self, id: impl Into<SharedString>) -> Self {
        self.selected = Some(id.into());
        self
    }

    /// Makes each event selectable, for a detail pane: a click, the arrow keys, Home and
    /// End move the selection and report the event's id; Enter reports the selected one.
    pub fn on_select(mut self, handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    /// The row rhythm: `Xs` on row-2xs, `Sm` on row-xs, `Md` (default) or `Lg` on a control height.
    pub fn size(mut self, size: EventLogSize) -> Self {
        self.size = size;
        self
    }

    /// `Stacked` (default) puts each event on two lines, `Line` on one dense row.
    pub fn layout(mut self, layout: EventLogLayout) -> Self {
        self.layout = layout;
        self
    }

    /// A fixed width for the line layout's source column, so messages start at one x
    /// across rows whose sources differ (GET, PATCH, DELETE), as ListRow's
    /// `leading_width`. An event without a source keeps the empty column. Unset, each
    /// tag takes its own width.
    pub fn source_width(mut self, width: gpui_kit::Pixels) -> Self {
        self.source_width = Some(width);
        self
    }

    /// The retained tail before filtering, clamped to 1–10000.
    pub fn limit(mut self, limit: usize) -> Self {
        self.limit = limit;
        self
    }

    /// A case-insensitive filter over each event's source and message.
    pub fn query(mut self, query: impl Into<SharedString>) -> Self {
        self.query = query.into();
        self
    }

    /// Whether the log follows new entries; shown on the follow control.
    pub fn following(mut self, following: bool) -> Self {
        self.following = following;
        self
    }

    /// Shows the follow control and reports the person's pause or resume intent.
    pub fn on_following_change(mut self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_following_change = Some(Rc::new(handler));
        self
    }

    /// The message when no event matches.
    pub fn empty_label(mut self, label: impl Into<SharedString>) -> Self {
        self.empty_label = label.into();
        self
    }

    /// The collection's load state; only the body follows it.
    pub fn state(mut self, state: CollectionState) -> Self {
        self.state = state;
        self
    }

    /// The failure message for an error state that carries none.
    pub fn error_message(mut self, message: impl Into<SharedString>) -> Self {
        self.error_message = message.into();
        self
    }

    pub fn retry_label(mut self, label: impl Into<SharedString>) -> Self {
        self.retry_label = label.into();
        self
    }

    /// Skeleton rows while loading, one to twenty.
    pub fn loading_rows(mut self, rows: usize) -> Self {
        self.loading_rows = rows;
        self
    }

    pub fn on_retry(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_retry = Some(Rc::new(handler));
        self
    }
}

/// Draws one event at its fixed pitch, for the EventLog's uniform list.
struct EventRows {
    appearance: Appearance,
    slots: event_log_spec::Slots,
    /// The last event's slots: with dividers, the Spec drops its rule.
    last_slots: event_log_spec::Slots,
    layout: EventLogLayout,
    time_position: EventLogTimePosition,
    source_width: Option<gpui_kit::Pixels>,
    height: gpui_kit::Pixels,
    selected: Option<SharedString>,
    on_select: Option<SelectHandler>,
    focus: FocusHandle,
}

impl EventRows {
    fn row(&self, event: &LogEvent, last: bool, arrival: Option<ArrivalFrame>) -> AnyElement {
        let a = &self.appearance;
        let p = a.palette();
        let slots = if last { &self.last_slots } else { &self.slots };
        let base = if self.layout == EventLogLayout::Line {
            // One unit: the dot, the source tag, the message, then the figures.
            let leading = self.time_position == EventLogTimePosition::Leading;
            let time = || slots.figure.apply(div(), a).whitespace_nowrap().child(event.time.clone());
            let mut line = slots
                .line
                .apply(div(), a)
                .child(status_dot(a, event.tone.unwrap_or(Tone::Neutral)))
                .when(leading, |line| line.child(time()));
            if event.source.is_some() || self.source_width.is_some() {
                let mut tag = slots.tag.apply(div(), a).max_w(relative(0.4)).truncate();
                if let Some(width) = self.source_width {
                    tag = tag.w(width);
                }
                line = line.child(tag.child(event.source.clone().unwrap_or_default()));
            }
            line = line.child(slots.summary.apply(div(), a).truncate().child(event.message.clone()));
            if let Some(duration) = event.duration.clone() {
                line = line.child(slots.figure.apply(div(), a).whitespace_nowrap().child(duration));
            }
            line.when(!leading, |line| line.child(time()))
        } else {
            let ink = event
                .tone
                .filter(|tone| !matches!(tone, Tone::Neutral))
                .map_or(p.ink, |tone| feedback::colors(a, tone).foreground);
            let mut meta = slots.meta.apply(div(), a).child(event.time.clone());
            if let Some(source) = event.source.clone() {
                meta = meta.child(div().min_w_0().truncate().child(source));
            }
            slots
                .row
                .apply(div(), a)
                .child(meta)
                .child(slots.message.apply(div(), a).truncate().text_color(ink.gpui()).child(event.message.clone()))
        };
        let mut row = base
            .id(SharedString::from(format!("event-{}", event.id)))
            .test_support()
            .flex_none()
            .h(self.height)
            .overflow_hidden()
            .when_some(arrival, |row, frame| row.relative().top(frame.offset).opacity(frame.opacity));
        if let Some(select) = self.on_select.clone() {
            // The selection language a selected ListRow speaks: the shared fill and hover.
            let active = self.selected.as_ref() == Some(&event.id);
            let (id, focus) = (event.id.clone(), self.focus.clone());
            row = row
                .role(Role::Button)
                .aria_label(event.message.clone())
                .aria_selected(active)
                .cursor_pointer()
                .hover(|style| style.bg(p.hover.gpui()))
                .when(active, |row| row.bg(p.selected.gpui()))
                .on_click(move |_, window, cx| {
                    focus.focus(window, cx);
                    select(&id, window, cx);
                });
        }
        row.into_any_element()
    }
}

impl RenderOnce for EventLog {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // The platform's reduced motion, read live, as every moving component does.
        let a = &self.appearance.for_app(cx);
        let p = a.palette();
        // The Spec owns the header, the title and each event's two lines on
        // its size's row role, the same as the web recipe.
        let props = event_log_spec::Props {
            size: self.size,
            framed: if self.framed { event_log_spec::Framed::True } else { event_log_spec::Framed::False },
            fill: if self.fill { event_log_spec::Fill::True } else { event_log_spec::Fill::False },
            dividers: if self.dividers { event_log_spec::Dividers::True } else { event_log_spec::Dividers::False },
            last: event_log_spec::Last::False,
            time_position: self.time_position,
        };
        let slots = event_log_spec::resolve(props);
        let last_slots = event_log_spec::resolve(event_log_spec::Props { last: event_log_spec::Last::True, ..props });
        let unit = slots.row.resolve_min_height(a).unwrap_or(a.spatial().control_height_md());
        let event_height = unit * self.layout.units();

        // The retained tail, then the query, as the web's retainedEvents.
        let bound = self.limit.clamp(1, 10_000);
        let discarded = self.events.len().saturating_sub(bound);
        let search = self.query.to_lowercase();
        let retained: Vec<LogEvent> = self.events[discarded..]
            .iter()
            .filter(|event| {
                search.is_empty()
                    || format!("{} {}", event.source.as_deref().unwrap_or(""), event.message)
                        .to_lowercase()
                        .contains(&search)
            })
            .cloned()
            .collect();

        // Unframed, a host pane names the log: the title is the log's accessible name alone.
        let mut header = slots.header.apply(div(), a).w_full().mb(a.spatial().gap_md()).when(self.framed, |header| {
            header.child(slots.title.apply(div(), a).min_w_0().child(self.label.clone()))
        });
        if let Some(handler) = self.on_following_change.clone() {
            let following = self.following;
            header = header.child(
                Button::new(
                    a,
                    (self.id.clone(), "follow"),
                    if following { "Pause following" } else { "Follow latest" },
                )
                .variant(ButtonVariant::Ghost)
                .size(ControlSize::Sm)
                .on_click(move |_, window, cx| handler(!following, window, cx)),
            );
        }

        // Only the rows in view are drawn, as the web's VirtualList: every event is one
        // fixed pitch, units of the size's row role.
        let focus = window
            .use_keyed_state((self.id.clone(), "focus"), cx, |_, cx| cx.focus_handle().tab_index(0).tab_stop(true))
            .read(cx)
            .clone();
        let scroll = window
            .use_keyed_state((self.id.clone(), "scroll"), cx, |_, _| UniformListScrollHandle::new())
            .read(cx)
            .clone();
        // Events that arrive after the first load rise in on the settle spring, one
        // stagger step apart, as the web's `data-row-arriving`; only the rows in view
        // are drawn, so only they move.
        let now = cx.background_executor().now();
        let arrivals = window
            .use_keyed_state((self.id.clone(), "arrivals"), cx, |_, _| RefCell::new(Arrivals::<SharedString>::default()));
        let arriving = {
            let mut arrivals = arrivals.read(cx).borrow_mut();
            arrivals.update(retained.iter().map(|event| event.id.clone()), now);
            Rc::new(arrivals.frames(a, now))
        };
        if !arriving.is_empty() {
            window.request_animation_frame();
        }
        let retained = Rc::new(retained);
        let selected_index = self
            .selected
            .as_ref()
            .and_then(|id| retained.iter().position(|event| &event.id == id));
        let draw = EventRows {
            appearance: a.clone(),
            slots,
            last_slots,
            layout: self.layout,
            time_position: self.time_position,
            source_width: self.source_width,
            height: event_height,
            selected: self.selected.clone(),
            on_select: self.on_select.clone(),
            focus: focus.clone(),
        };
        let events = retained.clone();
        // Once one event has passed under the region's top edge, the edge casts the
        // scroll shadow over the rows, as the web's; at rest it draws none.
        let shade = crate::base::motion::scroll_shade(
            a,
            crate::base::motion::scroll_handle_progress(&scroll.0.borrow().base_handle, event_height),
            px(0.),
        );
        // The Spec's scroll region: framed (radius, edge, surface) or flush, six rows tall or
        // filling the log's height.
        let mut rows = slots
            .scroll
            .apply(div(), a)
            .id((self.id.clone(), "events"))
            .when(!self.fill, |rows| rows.h(event_height * EVENT_LOG_VISIBLE_ROWS))
            .relative()
            .overflow_hidden()
            .flex()
            .flex_col()
            .child(
                gpui_kit::uniform_list((self.id.clone(), "event-rows"), retained.len(), move |range, _, _| {
                    let last = events.len().saturating_sub(1);
                    range
                        .map(|index| {
                            let event = &events[index];
                            draw.row(event, index == last, arriving.get(&event.id).copied())
                        })
                        .collect::<Vec<_>>()
                })
                .track_scroll(&scroll)
                .flex_1()
                .min_h_0(),
            )
            .children(shade);
        if let Some(select) = self.on_select.clone() {
            let keys = retained.clone();
            let ring = a.workspace_colors().focus.gpui();
            rows = rows
                .track_focus(&focus)
                .focus_visible(move |style| style.border_color(ring))
                .on_key_down(move |event, window, cx| {
                    if event.keystroke.modifiers.modified() || keys.is_empty() {
                        return;
                    }
                    let last = keys.len() - 1;
                    let target = match event.keystroke.key.as_str() {
                        "down" => selected_index.map_or(0, |index| (index + 1).min(last)),
                        "up" => selected_index.map_or(last, |index| index.saturating_sub(1)),
                        "home" => 0,
                        "end" => last,
                        "enter" | "space" => selected_index.unwrap_or(0),
                        _ => return,
                    };
                    cx.stop_propagation();
                    scroll.scroll_to_item(target, ScrollStrategy::Nearest);
                    select(&keys[target].id, window, cx);
                });
        }
        let mut list = div()
            .w_full()
            .flex()
            .flex_col()
            .gap(a.spatial().gap_sm())
            .when(self.fill, |list| list.flex_1().min_h_0());
        if discarded > 0 {
            list = list.child(
                a.text(TextRole::Caption)
                    .text_color(p.muted.gpui())
                    .child(format!("{discarded} earlier events outside retention")),
            );
        }
        let list = list.child(rows);

        let state = match self.state {
            CollectionState::Error(message) if message.is_empty() => CollectionState::Error(self.error_message.clone()),
            state => state,
        };
        let mut feedback = CollectionFeedback::new((self.id.clone(), "state"), state)
            .loading_rows(self.loading_rows)
            .retry_label(self.retry_label.clone())
            .fill(self.fill);
        if let Some(retry) = self.on_retry.clone() {
            feedback = feedback.on_retry(move |event, window, cx| retry(event, window, cx));
        }
        slots
            .root
            .apply(div(), a)
            .id(self.id.clone())
            .test_support()
            .role(Role::Log)
            .aria_label(self.label.clone())
            .when(self.framed || self.on_following_change.is_some(), |root| root.child(header))
            .child(feedback.body(a, retained.len(), self.empty_label.clone(), list))
    }
}

/// Binary hex + ASCII inspector, the web's HexViewer: an Offset, Hex and
/// ASCII header over rows of `bytes_per_row` bytes in a bordered, transparent
/// panel. The columns keep their intrinsic widths and the rows scroll sideways
/// in a narrow pane, so the ASCII gutter never gives way to the hex column.
#[derive(IntoElement)]
pub struct HexViewer {
    appearance: Appearance,
    bytes: Arc<[u8]>,
    bytes_per_row: usize,
    label: SharedString,
    virtualized: bool,
}

impl HexViewer {
    /// The bytes are shared, not copied: pass an `Arc<[u8]>` to rebuild the
    /// viewer every frame over the same body; a `Vec<u8>` or `&[u8]` also works.
    pub fn new(appearance: &Appearance, bytes: impl Into<Arc<[u8]>>) -> Self {
        Self {
            appearance: appearance.clone(),
            bytes: bytes.into(),
            bytes_per_row: 16,
            label: "Hex viewer".into(),
            virtualized: false,
        }
    }

    /// How many bytes each row shows, the web's `bytesPerRow`. Defaults to 16.
    /// Zero, which the web rejects, is taken as 1.
    pub fn bytes_per_row(mut self, bytes_per_row: usize) -> Self {
        self.bytes_per_row = bytes_per_row.max(1);
        self
    }

    /// The byte table's accessible name. Defaults to "Hex viewer".
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// Draws only the rows in view, for a large body. The viewer then fills its
    /// parent's height and scrolls, so give it a bounded parent such as a
    /// `flex_1().min_h_0()` pane.
    pub fn virtualized(mut self, virtualized: bool) -> Self {
        self.virtualized = virtualized;
        self
    }
}

/// The web's `leading-relaxed`, `--reddb-line-height-relaxed`, on the code role's
/// whole pixel as the web rounds it: 20px at Tiny's 12px.
fn relaxed_line(a: &Appearance) -> gpui_kit::Pixels {
    Appearance::whole_line(a.text_size(TextRole::Code), 1.65)
}

/// The column widths, in characters, as the web's `formatHex` pads them: the
/// offset at least 8 hex digits, the hex column `bytes_per_row * 3 - 1` and the
/// ASCII gutter `bytes_per_row`.
#[derive(Clone, Copy)]
struct HexColumns {
    per_row: usize,
    offset: usize,
    /// The code face's advance, CSS's `ch`. A column is that many advances wide,
    /// a fraction of a pixel as in the browser, where a text run alone would
    /// take a whole pixel and push the next column right.
    ch: Option<gpui_kit::Pixels>,
}

impl HexColumns {
    fn new(a: &Appearance, window: &Window, len: usize, per_row: usize) -> Self {
        let last = format!("{:x}", len.saturating_sub(1));
        let text = window.text_system();
        let face = text.resolve_font(&gpui_kit::font(a.text_family(TextRole::Code)));
        let ch = text.advance(face, a.text_size(TextRole::Code), '0').ok().map(|advance| advance.width);
        Self { per_row, offset: last.len().max(8), ch }
    }

    fn hex(self) -> usize {
        self.per_row * 3 - 1
    }

    fn width(self, chars: usize) -> Option<gpui_kit::Pixels> {
        self.ch.map(|ch| ch * chars as f32)
    }
}

/// One line of the web's max-content grid: the three columns `gap_lg` apart,
/// inset `inset_md` each side.
fn hex_line(a: &Appearance) -> gpui_kit::Div {
    div()
        .flex_none()
        .flex()
        .flex_row()
        .items_center()
        .gap(a.spatial().gap_lg())
        .px(a.spatial().inset_md())
}

/// One column's text, `width` advances wide.
fn hex_cell(a: &Appearance, columns: HexColumns, text: String, width: usize, muted: bool, line: gpui_kit::Pixels) -> gpui_kit::Div {
    div().flex_none().when_some(columns.width(width), |cell, w| cell.w(w)).child(
        Text::new(a, format!("{text:<width$}"))
            .role(TextRole::Code)
            .muted(muted)
            .whitespace_nowrap()
            .line_height(line),
    )
}

/// The column headings, medium and muted on the code role's relaxed line, over
/// a `border-muted` rule.
fn hex_header(a: &Appearance, columns: HexColumns) -> impl IntoElement {
    let line = relaxed_line(a);
    let heading = |id: &'static str, text: &str, width: usize| {
        let cell = Text::new(a, format!("{text:<width$}"))
            .role(TextRole::Code)
            .muted(true)
            .medium(true)
            .whitespace_nowrap()
            .line_height(line);
        div()
            .id(id)
            .role(Role::ColumnHeader)
            .flex_none()
            .h(line)
            .when_some(columns.width(width), |c, w| c.w(w))
            .child(cell)
    };
    hex_line(a)
        .id("hex-header")
        .role(Role::Row)
        .py(a.spatial().inset_sm())
        .border_b_1()
        .border_color(a.palette().border_muted().gpui())
        .child(heading("offset", "Offset", columns.offset))
        .child(heading("hex", "Hex", columns.hex()))
        .child(heading("ascii", "ASCII", columns.per_row))
}

/// One row: offset, hex bytes and the ASCII gutter on one `row_code` line, the
/// hover fill across the whole row as the web's `hover:bg-state-hover`.
fn hex_row(a: &Appearance, bytes: &[u8], columns: HexColumns, row_idx: usize) -> gpui_kit::Stateful<gpui_kit::Div> {
    let start = row_idx * columns.per_row;
    let chunk = &bytes[start..bytes.len().min(start + columns.per_row)];
    let offset = format!("{start:0width$x}", width = columns.offset);
    // A short last row keeps the full column widths, as the web pads them.
    let hex_part = chunk.iter().map(|b| format!("{b:02x}")).collect::<Vec<_>>().join(" ");
    let ascii_part: String = chunk
        .iter()
        .map(|&b| if matches!(b, 0x20..=0x7e) { b as char } else { '.' })
        .collect();
    let line = a.spatial().row_code();
    let hover = a.palette().hover.gpui();
    hex_line(a)
        .id(("hex-row", row_idx))
        .role(Role::Row)
        .h(line)
        .hover(move |style| style.bg(hover))
        .child(hex_cell(a, columns, offset, columns.offset, true, line))
        .child(hex_cell(a, columns, hex_part, columns.hex(), false, line))
        .child(hex_cell(a, columns, ascii_part, columns.per_row, true, line))
}

impl RenderOnce for HexViewer {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let columns = HexColumns::new(a, window, self.bytes.len(), self.bytes_per_row);
        let rows = self.bytes.len().div_ceil(columns.per_row);
        // The web's panel: `rounded-lg border border-muted`, no fill, the
        // header then a body inset `inset_sm` above and below.
        let root = div()
            .id("hex-viewer")
            .test_support()
            .role(Role::Table)
            .aria_label(self.label.clone())
            .rounded(a.panel_radius())
            .border_1()
            .border_color(a.palette().border_muted().gpui())
            .text_color(a.palette().ink.gpui());
        if rows == 0 {
            let line = relaxed_line(a);
            return root
                .w_full()
                .child(hex_header(a, columns))
                .child(
                    div().py(a.spatial().inset_sm()).child(
                        div()
                            .id("hex-empty")
                            .role(Role::Row)
                            .px(a.spatial().inset_md())
                            .py(a.spatial().inset_sm())
                            .child(Text::new(a, "No bytes.").role(TextRole::Code).muted(true).line_height(line)),
                    ),
                )
                .into_any_element();
        }
        if self.virtualized {
            // Every row is exactly one `row_code` line, so the uniform list's
            // pitch is the code line's; the list measures the widest row and
            // scrolls sideways when the pane is narrower. The header stays put.
            let bytes = self.bytes.clone();
            let appearance = a.clone();
            return root
                .size_full()
                .min_h_0()
                .flex()
                .flex_col()
                .overflow_hidden()
                .child(hex_header(a, columns))
                .child(
                    gpui_kit::uniform_list("hex-rows", rows, move |range, _, _| {
                        range.map(|index| hex_row(&appearance, &bytes, columns, index)).collect::<Vec<_>>()
                    })
                    .with_horizontal_sizing_behavior(gpui_kit::ListHorizontalSizingBehavior::Unconstrained)
                    .py(a.spatial().inset_sm())
                    .flex_1()
                    .min_h_0(),
                )
                .into_any_element();
        }
        // The web's `min-w-max` table: as wide as the panel or its widest row,
        // so the header rule and the hover fill run the whole width.
        let table = div()
            .flex_none()
            .min_w(relative(1.))
            .flex()
            .flex_col()
            .child(hex_header(a, columns))
            .child(
                div()
                    .py(a.spatial().inset_sm())
                    .flex()
                    .flex_col()
                    .children((0..rows).map(|index| hex_row(a, &self.bytes, columns, index))),
            );
        root.w_full().flex().overflow_x_scroll().child(table).into_any_element()
    }
}

/// Dense fleet/shard health state grid using semantic feedback tones.
#[derive(IntoElement)]
pub struct StateGrid {
    appearance: Appearance,
    id: Option<ElementId>,
    origin: Option<SharedString>,
    cells: Vec<(SharedString, Tone)>,
}

impl StateGrid {
    pub fn new(appearance: &Appearance, cells: Vec<(SharedString, Tone)>) -> Self {
        Self {
            appearance: appearance.clone(),
            id: None,
            origin: None,
            cells,
        }
    }

    /// Remembers the cells between frames, so cells that change tone together
    /// ripple: each re-enters on the settle spring, outward from `origin` by
    /// its distance from it, as the web's StateGrid. Without an id the grid is static.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// The cell a ripple starts from, by label: the one the user acted on, as
    /// the web's `selected`. Without it, the first changed cell.
    pub fn origin(mut self, label: impl Into<SharedString>) -> Self {
        self.origin = Some(label.into());
        self
    }
}

impl RenderOnce for StateGrid {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let s = a.spatial();
        // Cells that change tone together re-enter outward from the origin, by
        // the centres they were drawn at; calm and reduced motion have no entrance.
        let ripple = self.id.as_ref().map(|id| {
            window.use_keyed_state((id.clone(), "ripple"), cx, |_, _| {
                Rc::new(RefCell::new(Ripple::<SharedString, Tone>::default()))
            })
        });
        let frames = ripple.as_ref().map_or_else(HashMap::new, |ripple| {
            let now = Instant::now();
            let ripple = ripple.read(cx).clone();
            let mut ripple = ripple.borrow_mut();
            ripple.update(self.cells.clone(), self.origin.as_ref(), now);
            ripple.frames(a, now)
        });
        if !frames.is_empty() {
            window.request_animation_frame();
        }
        let labels: Vec<SharedString> = self.cells.iter().map(|(label, _)| label.clone()).collect();
        let mut grid = div().w_full().flex().flex_row().flex_wrap().gap(px(4.));
        if let Some(ripple) = &ripple {
            let ripple = ripple.read(cx).clone();
            grid = grid.on_children_prepainted(move |bounds, _, _| {
                ripple.borrow_mut().centres = labels
                    .iter()
                    .zip(bounds)
                    .map(|(label, b)| {
                        let centre = (
                            f32::from(b.origin.x) + f32::from(b.size.width) / 2.,
                            f32::from(b.origin.y) + f32::from(b.size.height) / 2.,
                        );
                        (label.clone(), centre)
                    })
                    .collect();
            });
        }
        for (label, tone) in self.cells {
            let c = feedback::colors(a, tone);
            let frame = frames.get(&label).copied();
            grid = grid.child(
                div()
                    .px(s.inset_sm())
                    .py(px(4.))
                    .rounded(a.radius())
                    .border_1()
                    .border_color(c.border.gpui())
                    .bg(c.surface.gpui())
                    .when_some(frame, |cell, frame| cell.relative().top(frame.offset).opacity(frame.opacity))
                    .child(
                        a.text(TextRole::Code)
                            .font_family(a.mono_family())
                            .text_color(c.foreground.gpui())
                            .child(label),
                    ),
            );
        }
        Card::new(a).child(grid)
    }
}

/// Monospace terminal session transcript frame with command prompt and exit status.
#[derive(IntoElement)]
pub struct TerminalSession {
    appearance: Appearance,
    id: ElementId,
    command: SharedString,
    lines: Vec<SharedString>,
    exit_code: Option<i32>,
}

impl TerminalSession {
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        command: impl Into<SharedString>,
        lines: Vec<SharedString>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            command: command.into(),
            lines,
            exit_code: None,
        }
    }

    pub fn exit_code(mut self, code: i32) -> Self {
        self.exit_code = Some(code);
        self
    }
}

impl RenderOnce for TerminalSession {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let mut header = div()
            .w_full()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .child(Text::new(a, format!("$ {}", self.command)).role(TextRole::Code).medium(true));
        if let Some(code) = self.exit_code {
            let tone = if code == 0 { Tone::Success } else { Tone::Danger };
            header = header.child(Badge::new(a, (self.id, "exit"), format!("exit {code}")).tone(tone));
        }
        let mut body = div().w_full().flex().flex_col().gap(px(2.));
        for line in self.lines {
            body = body.child(Text::new(a, line).role(TextRole::Code).muted(true));
        }
        Card::new(a).child(header).child(body)
    }
}

/// Distributed tracing waterfall showing spans positioned across a normalized trace timeline.
#[derive(IntoElement)]
pub struct TraceWaterfall {
    appearance: Appearance,
    spans: Vec<(SharedString, f32, f32, Tone)>,
    name_width: Option<gpui_kit::Pixels>,
    duration: Option<f64>,
    format_time: std::rc::Rc<dyn Fn(f64) -> SharedString>,
}

impl TraceWaterfall {
    pub fn new(appearance: &Appearance, spans: Vec<(SharedString, f32, f32, Tone)>) -> Self {
        Self {
            appearance: appearance.clone(),
            spans,
            name_width: None,
            duration: None,
            format_time: std::rc::Rc::new(|value| trim_number(value).into()),
        }
    }

    /// Fixes the span-name column's width. Omitted, it follows the longest name
    /// as on the web: at least 128px and at most 38% of the waterfall.
    pub fn name_width(mut self, width: gpui_kit::Pixels) -> Self {
        self.name_width = Some(width);
        self
    }

    /// The trace's whole duration, in the caller's time unit. Set, the waterfall
    /// draws a time axis above the spans, labelled from the trace's start.
    pub fn duration(mut self, duration: f64) -> Self {
        self.duration = Some(duration).filter(|value| value.is_finite() && *value > 0.0);
        self
    }

    /// Formats axis times, like Web `formatTime`.
    pub fn format_time(mut self, format: impl Fn(f64) -> SharedString + 'static) -> Self {
        self.format_time = std::rc::Rc::new(format);
        self
    }
}

/// A number without trailing zeros, as the web's default formatter shows it.
fn trim_number(value: f64) -> String {
    let text = format!("{value:.2}");
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

/// Round axis steps (1, 2 or 5 times a power of ten) from zero to `total`, about four of them.
fn axis_ticks(total: f64) -> Vec<f64> {
    let raw = total / 4.0;
    let magnitude = 10f64.powf(raw.log10().floor());
    let step = [1.0, 2.0, 5.0, 10.0]
        .into_iter()
        .map(|factor| factor * magnitude)
        .find(|step| *step >= raw)
        .unwrap_or(raw);
    (0..)
        .map(|index| index as f64 * step)
        .take_while(|tick| *tick <= total * (1.0 + 1e-9))
        .collect()
}

impl RenderOnce for TraceWaterfall {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let s = a.spatial();
        // The web's label column: seven pixels a character for the longest name
        // (capped at 28 characters) plus 24, never under 128px nor over 38%.
        let longest = self.spans.iter().map(|(name, ..)| name.chars().count().min(28)).max().unwrap_or(0);
        let name_width = self.name_width.unwrap_or(px((longest as f32 * 7. + 24.).max(128.)));
        let name_column = || div().w(name_width).max_w(relative(0.38)).flex_none().min_w_0().overflow_hidden();
        let mut col = div().w_full().flex().flex_col().gap(px(4.));
        if let Some(total) = self.duration {
            let mut track = div().flex_1().h(a.text_line_height(TextRole::Caption)).relative();
            for tick in axis_ticks(total) {
                let at = (tick / total) as f32;
                let label = div()
                    .absolute()
                    .top_0()
                    .text_color(a.palette().muted.gpui())
                    .type_role(a, TextRole::Caption)
                    .font_family(a.mono_family())
                    .whitespace_nowrap()
                    .child((self.format_time)(tick));
                // A label near the end is right-aligned to its tick so it stays inside the track.
                track = track.child(if at > 0.85 { label.right(relative(1. - at)) } else { label.left(relative(at)) });
            }
            col = col.child(
                div().w_full().flex().flex_row().gap(s.gap_sm()).child(name_column()).child(track),
            );
        }
        for (name, offset_pct, dur_pct, tone) in self.spans {
            let bar = span_on_track(offset_pct.into(), dur_pct.into());
            let c = feedback::colors(a, tone);
            col = col.child(
                div()
                    .w_full()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(s.gap_sm())
                    .child(name_column().child(div().truncate().child(Text::new(a, name).role(TextRole::Code))))
                    .child(
                        div()
                            .flex_1()
                            .h(px(12.))
                            .rounded(a.radius())
                            .bg(a.palette().sunken.gpui())
                            .flex()
                            .flex_row()
                            .child(div().w(relative(bar.start)))
                            .child(
                                div()
                                    .flex_none()
                                    .h_full()
                                    .w(relative(bar.length))
                                    .min_w(px(2.))
                                    .rounded(a.radius())
                                    .bg(c.foreground.gpui()),
                            ),
                    ),
            );
        }
        Card::new(a).child(col)
    }
}

/// Windowed virtual list container rendering visible slice children and total item summary.
#[derive(IntoElement)]
pub struct VirtualList {
    appearance: Appearance,
    id: ElementId,
    total_count: usize,
    children: crate::Children,
}

impl VirtualList {
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>, total_count: usize) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            total_count,
            children: crate::Children::new(),
        }
    }
}

impl ParentElement for VirtualList {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for VirtualList {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let s = a.spatial();
        let visible = self.children.len();
        div()
            .id(self.id)
            .test_support()
            .role(Role::List)
            .w_full()
            .flex()
            .flex_col()
            .gap(s.gap_sm())
            .child(
                Text::new(a, format!("Showing {visible} of {} items", self.total_count))
                    .role(TextRole::Caption)
                    .muted(true),
            )
            .children(self.children)
    }
}

/// Structured XML/DOM tree viewer rendering indented tag nodes and attributes.
#[derive(IntoElement)]
pub struct XmlTree {
    appearance: Appearance,
    nodes: Vec<(usize, SharedString, Option<SharedString>)>,
}

impl XmlTree {
    pub fn new(
        appearance: &Appearance,
        nodes: Vec<(usize, SharedString, Option<SharedString>)>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            nodes,
        }
    }
}

impl RenderOnce for XmlTree {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let mut col = div().w_full().flex().flex_col().gap(px(2.));
        for (depth, tag, text) in self.nodes {
            let indent = px((depth as f32) * 14.0);
            let line = match text {
                Some(t) => format!("<{tag}>{t}</{tag}>"),
                None => format!("<{tag}>"),
            };
            col = col.child(div().pl(indent).child(Text::new(a, line).role(TextRole::Code)));
        }
        Card::new(a).child(col)
    }
}
