use crate::base::motion::{ArrivalFrame, Arrivals, Ripple};
use crate::base::{Button, ButtonVariant, CollectionFeedback, CollectionState, FieldSize, StatusIndicator, Text, Tone, feedback, status_dot};
use crate::specs::event_log as event_log_spec;
use crate::{Appearance, ControlSize, TextRole};
use gpui_kit::{
    FontWeight, TextRun, accesskit::Toggled, base::ElementExt as _, font,
    AnyElement, App, ClickEvent, ElementId, FocusHandle, InteractiveElement as _, IntoElement, ParentElement,
    Pixels, RenderOnce, Role, ScrollStrategy, SharedString, StatefulInteractiveElement as _, Styled as _,
    TestSupportExt as _, UniformListScrollHandle, Window, div, prelude::FluentBuilder as _, px, relative,
};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Instant;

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
    /// reads (`time Â· source Â· message â€¦ duration`). The stacked layout always leads with it.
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

    /// The row rhythm: `Xs` on row-2xs, `Sm` on row-xs, `Md` (default), `Lg` or `Xl` on a control height.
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

    /// The retained tail before filtering, clamped to 1â€“10000.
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
            line = line.child(slots.summary.apply_text(div(), a).truncate().child(event.message.clone()));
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
                .child(slots.message.apply_text(div(), a).truncate().text_color(ink.gpui()).child(event.message.clone()))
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
            // A log's rows are a list's one step down, as the web's placeholder.
            .size(match self.size {
                EventLogSize::Xs | EventLogSize::Sm => FieldSize::Xs,
                EventLogSize::Md => FieldSize::Sm,
                EventLogSize::Lg => FieldSize::Md,
                EventLogSize::Xl => FieldSize::Lg,
            })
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
    size: HexViewerSize,
}

/// The row height on the Density row roles, from the shared Spec: `Xs` (the default)
/// a code line, `Sm` row-2xs, `Md` row-xs, `Lg` row-sm, `Xl` row-md. The web's `size`.
pub type HexViewerSize = crate::specs::hex_viewer::Size;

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
            size: HexViewerSize::default(),
        }
    }

    /// The row height on the Density row roles. The web's `size`.
    pub fn size(mut self, size: HexViewerSize) -> Self {
        self.size = size;
        self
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

/// The row's height: the size's row role from the Spec, a code line at `Xs`.
fn hex_row_height(a: &Appearance, size: HexViewerSize) -> gpui_kit::Pixels {
    let slots = crate::specs::hex_viewer::resolve(crate::specs::hex_viewer::Props { size });
    slots.row.resolve_min_height(a).unwrap_or_else(|| a.spatial().row_code())
}

/// One row: offset, hex bytes and the ASCII gutter on one `line`, the size's row
/// role, the hover fill across the whole row as the web's `hover:bg-state-hover`.
fn hex_row(a: &Appearance, bytes: &[u8], columns: HexColumns, row_idx: usize, line: gpui_kit::Pixels) -> impl IntoElement + use<> {
    let start = row_idx * columns.per_row;
    let chunk = &bytes[start..bytes.len().min(start + columns.per_row)];
    let offset = format!("{start:0width$x}", width = columns.offset);
    // A short last row keeps the full column widths, as the web pads them.
    let hex_part = chunk.iter().map(|b| format!("{b:02x}")).collect::<Vec<_>>().join(" ");
    let ascii_part: String = chunk
        .iter()
        .map(|&b| if matches!(b, 0x20..=0x7e) { b as char } else { '.' })
        .collect();
    let hover = a.palette().hover.gpui();
    hex_line(a)
        .id(("hex-row", row_idx))
        .test_support()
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
        let line = hex_row_height(a, self.size);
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
            // Every row is exactly one line of the size's row role, so the uniform
            // list's pitch is that line; the list measures the widest row and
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
                        range.map(|index| hex_row(&appearance, &bytes, columns, index, line)).collect::<Vec<_>>()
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
                    .children((0..rows).map(|index| hex_row(a, &self.bytes, columns, index, line))),
            );
        root.w_full().flex().overflow_x_scroll().child(table).into_any_element()
    }
}

/// One entity in a [`StateGrid`], as the web's `StateCell`: its state is the
/// caller's and is always written out, so colour never carries it alone.
#[derive(Clone, Debug, PartialEq)]
pub struct StateCell {
    /// Stable, unique id: what selection and the ripple follow.
    pub id: SharedString,
    /// The entity's name, the cell's title.
    pub label: SharedString,
    /// The categorical state, read out by the cell's StatusIndicator.
    pub state: SharedString,
    /// Optional supporting line under the state.
    pub description: Option<SharedString>,
    /// The StatusIndicator's Feedback tone; neutral by default.
    pub tone: Tone,
    /// An interactive cell that cannot be selected.
    pub disabled: bool,
}

impl StateCell {
    /// An entity with its stable `id`, its `label` and its `state`.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>, state: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            state: state.into(),
            description: None,
            tone: Tone::Neutral,
            disabled: false,
        }
    }

    /// The supporting line under the state.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// The StatusIndicator's Feedback tone.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// Whether an interactive cell refuses selection.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// The web's `stateCellWidth`: the minimum cell width in characters, 8 to 40, 12 when unset.
pub(crate) fn state_cell_width(value: f32) -> f32 {
    if value.is_finite() { value.clamp(8., 40.) } else { 12. }
}

/// The columns the web's `repeat(auto-fit, minmax(min(100%, <cell>), 1fr))` draws in
/// `width` with `gap` between tracks: as many `cell`-wide tracks as fit, the empty
/// ones collapsed, so `count` cells never spread over more than `count` columns.
pub(crate) fn state_grid_columns(width: f32, cell: f32, gap: f32, count: usize) -> usize {
    let track = cell.min(width).max(1.);
    // A hundredth of a pixel of slack: a track that fits exactly on the web fits here.
    let fit = ((width + gap + 0.01) / (track + gap)).floor().max(1.) as usize;
    fit.min(count.max(1))
}

/// A StateGrid's size, relative to Density: the cell's inset and rhythm (state-grid.spec.json).
pub type StateGridSize = crate::specs::state_grid::Size;

/// Dense fleet or shard health: one cell per entity, with its title, its state as a
/// StatusIndicator and an optional description, in equal columns that wrap within the
/// grid's own width, as the web's StateGrid. Cells that change state together ripple
/// out from the selected cell.
#[derive(IntoElement)]
pub struct StateGrid {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    items: Vec<StateCell>,
    cell_width: f32,
    selected: Option<SharedString>,
    interactive: bool,
    on_change: Option<Rc<dyn Fn(&SharedString, &mut Window, &mut App)>>,
    empty_label: SharedString,
    size: StateGridSize,
}

impl StateGrid {
    /// A grid named `label` for assistive technology, over `items` in their reading order.
    /// Ids must be non-empty and unique, as on the web.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        items: Vec<StateCell>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            items,
            cell_width: 12.,
            selected: None,
            interactive: false,
            on_change: None,
            empty_label: "No entities".into(),
            size: StateGridSize::Md,
        }
    }

    /// The cell's inset and rhythm, relative to Density: `Xs` the densest tile on the sm
    /// gap, `Sm` a tile on the md gap, `Md` (default) the sm inset, `Lg` the md inset and gap.
    pub fn size(mut self, size: StateGridSize) -> Self {
        self.size = size;
        self
    }

    /// The minimum cell width in characters of the body face, 8 to 40 (12 by default);
    /// the grid wraps within its own width.
    pub fn cell_width(mut self, characters: f32) -> Self {
        self.cell_width = state_cell_width(characters);
        self
    }

    /// The caller-controlled selected entity, by id: drawn selected, and where a ripple starts.
    pub fn selected(mut self, id: Option<impl Into<SharedString>>) -> Self {
        self.selected = id.map(Into::into);
        self
    }

    /// Cells become buttons that report a selection; otherwise the grid is a static list.
    pub fn interactive(mut self, interactive: bool) -> Self {
        self.interactive = interactive;
        self
    }

    /// Reports the id of a cell the user selects, without changing `selected` itself.
    pub fn on_change(mut self, handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// The text shown when there are no items.
    pub fn empty_label(mut self, label: impl Into<SharedString>) -> Self {
        self.empty_label = label.into();
        self
    }
}

impl RenderOnce for StateGrid {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let palette = a.palette();
        let slots = crate::specs::state_grid::resolve(crate::specs::state_grid::Props { size: self.size });
        // A text slot in its own role's face, as the web's type roles set it.
        let text = |slot: &crate::specs::SpecSlot| {
            let role = slot.resolve_role(a).unwrap_or(TextRole::Body);
            slot.apply_text(div().font_family(a.text_family(role)), a)
        };
        let mut ids = std::collections::HashSet::new();
        assert!(
            self.items.iter().all(|item| !item.id.is_empty() && ids.insert(item.id.clone())),
            "StateGrid: ids must be non-empty and unique"
        );
        let root = div().id(self.id.clone()).test_support().w_full().min_w_0().text_color(palette.ink.gpui());
        if self.items.is_empty() {
            return root
                .child(
                    text(&slots.description)
                        .id((self.id.clone(), "empty"))
                        .test_support()
                        .role(Role::Group)
                        .aria_label(self.label)
                        .child(self.empty_label),
                )
                .into_any_element();
        }

        // Cells that change state together re-enter outward from the selected cell, by the
        // centres they were drawn at; calm and reduced motion have no entrance.
        let ripple = window.use_keyed_state((self.id.clone(), "ripple"), cx, |_, _| {
            Rc::new(RefCell::new(Ripple::<SharedString, SharedString>::default()))
        });
        let frames = {
            let now = Instant::now();
            let ripple = ripple.read(cx).clone();
            let mut ripple = ripple.borrow_mut();
            ripple.update(
                self.items.iter().map(|item| (item.id.clone(), item.state.clone())).collect(),
                self.selected.as_ref(),
                now,
            );
            ripple.frames(a, now)
        };
        if !frames.is_empty() {
            window.request_animation_frame();
        }

        // The web's auto-fit tracks: as many cells of `cell_width` characters of the body
        // face as fit the grid's own width, read from its last layout.
        let width = window.use_keyed_state((self.id.clone(), "width"), cx, |_, _| None::<Pixels>);
        let ch = {
            let face = font(a.text_family(TextRole::Body));
            let run = TextRun { len: 1, font: face, ..Default::default() };
            window.text_system().shape_line("0".into(), a.text_size(TextRole::Body), &[run], None).width.as_f32()
        };
        // The web cell's subgrid takes the cell's gap and the grid the grid's; the Spec keeps
        // them equal at every size, so here one grid gap serves both.
        let gap = slots.grid.resolve_gap(a).unwrap_or(a.spatial().gap_sm());
        let count = self.items.len();
        let columns = width
            .read(cx)
            .map_or(count, |w| state_grid_columns(w.as_f32(), self.cell_width * ch, gap.as_f32(), count));

        // The web cell spans three rows of the grid's subgrid (title, state, description),
        // so titles, indicators and descriptions line up across a row. Each part is its own
        // grid item here, on the cell's rows, over a frame that spans all three; the frame's
        // padding and edge sit on the first and last parts.
        let inset = crate::specs::SpecSlot { padding_x: slots.cell.padding, ..Default::default() }.resolve_padding_x(a);
        let edge = inset + px(1.);
        let frame_slot = crate::specs::SpecSlot {
            radius: slots.cell.radius,
            surface: slots.cell.surface,
            border: slots.cell.border,
            ..Default::default()
        };
        let focus_color = a.workspace_colors().focus.gpui();
        let selected_ink = palette.ink.gpui();
        let ids: Vec<SharedString> = self.items.iter().map(|item| item.id.clone()).collect();
        let ripple_state = ripple.read(cx).clone();
        let mut grid = div()
            .w_full()
            .grid()
            .grid_cols(columns as u16)
            .gap(gap)
            // Every fourth child is a cell's frame: the ripple measures from its centre.
            .on_children_prepainted(move |bounds, _, _| {
                ripple_state.borrow_mut().centres = ids
                    .iter()
                    .zip(bounds.iter().step_by(4))
                    .map(|(id, b)| {
                        let centre = (
                            f32::from(b.origin.x) + f32::from(b.size.width) / 2.,
                            f32::from(b.origin.y) + f32::from(b.size.height) / 2.,
                        );
                        (id.clone(), centre)
                    })
                    .collect();
            })
            .id((self.id.clone(), "cells"))
            .role(Role::List)
            .aria_label(self.label.clone());
        for (index, item) in self.items.into_iter().enumerate() {
            let column = (index % columns) as i16 + 1;
            let row = (index / columns) as i16 * 3 + 1;
            let selected = self.selected.as_ref() == Some(&item.id);
            let frame = frames.get(&item.id).copied();
            let cell_id = ElementId::from((self.id.clone(), item.id.clone()));
            let place = |part: &'static str, row: i16| {
                div()
                    .id((cell_id.clone(), part))
                    .test_support()
                    .col_start(column)
                    .col_end(column + 1)
                    .row_start(row)
                    .row_end(row + 1)
                    .min_w_0()
                    .px(edge)
                    .when_some(frame, |part, frame| part.relative().top(frame.offset).opacity(frame.opacity))
            };
            let mut cell = frame_slot
                .apply(div(), a)
                .id(cell_id.clone())
                .test_support()
                .col_start(column)
                .col_end(column + 1)
                .row_start(row)
                .row_end(row + 3)
                // The web's selected cell: the selection wash and medium weight.
                .when(selected, |cell| cell.bg(palette.selected.gpui()))
                .relative()
                .when_some(frame, |cell, frame| cell.top(frame.offset).opacity(frame.opacity))
                // The web's selected cell: a 2px ink outline 2px off its border edge. A ring, not
                // a shadow: a shadow fills under the cell and would show through the selected wash.
                .when(selected, |cell| {
                    cell.child(
                        div()
                            .absolute()
                            .top(px(-5.))
                            .left(px(-5.))
                            .right(px(-5.))
                            .bottom(px(-5.))
                            .rounded(a.radius() + px(4.))
                            .border_2()
                            .border_color(selected_ink),
                    )
                });
            let text_opacity = if self.interactive && item.disabled { 0.5 } else { 1. };
            if self.interactive {
                let name: SharedString = match &item.description {
                    Some(description) => format!("{} {} {}", item.label, item.state, description).into(),
                    None => format!("{} {}", item.label, item.state).into(),
                };
                cell = cell.role(Role::Button).aria_label(name).aria_toggled(if selected { Toggled::True } else { Toggled::False });
                if item.disabled {
                    cell = cell.opacity(0.5).cursor_not_allowed();
                } else {
                    let focus = window
                        .use_keyed_state((ElementId::from((self.id.clone(), item.id.clone())), "focus"), cx, |_, cx| {
                            cx.focus_handle().tab_index(0).tab_stop(true)
                        })
                        .read(cx)
                        .clone();
                    let hover = palette.hover.gpui();
                    cell = cell
                        .track_focus(&focus)
                        .cursor_pointer()
                        .when(!selected, |cell| cell.hover(move |style| style.bg(hover)))
                        .focus_visible(move |style| crate::base::motion::focus_ring(style, focus_color));
                    if let Some(on_change) = self.on_change.clone() {
                        // A focused cell's Enter and Space arrive as keyboard clicks.
                        let id = item.id.clone();
                        cell = cell.on_click(move |_, window, cx| on_change(&id, window, cx));
                    }
                }
            }
            grid = grid
                .child(cell)
                .child(
                    place("title", row).pt(edge).opacity(text_opacity).child(text(&slots.title).child(item.label)),
                )
                .child(
                    place("state", row + 1)
                        .opacity(text_opacity)
                        .child(StatusIndicator::new(a, item.state).tone(item.tone)),
                )
                .child(place("description", row + 2).pb(edge).opacity(text_opacity).children(item.description.map(
                    |description| {
                        text(&slots.description)
                            .when(selected, |part| part.font_weight(FontWeight::MEDIUM))
                            .child(description)
                    },
                )));
        }
        let tracked = width.clone();
        root.on_prepaint(move |bounds, _, cx| {
            if *tracked.read(cx) != Some(bounds.size.width) {
                tracked.update(cx, |width, cx| {
                    *width = Some(bounds.size.width);
                    cx.notify();
                });
            }
        })
        .child(grid)
        .into_any_element()
    }
}

/// A VirtualList's five sizes, each relative to Density (`virtual-list.spec.json`): the Density
/// role one row unit is. `Xs` row-xs, `Sm` row-sm, `Md` (default) the md control, `Lg` the lg
/// control, `Xl` the xl control.
pub type VirtualListSize = crate::specs::virtual_list::Size;

/// The Density role one row unit is, over the size: the only way to the row-2xs unit.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum VirtualListUnit {
    Row2xs,
    RowXs,
    RowSm,
    ControlHeightMd,
    ControlHeightLg,
    ControlHeightXl,
}

impl VirtualListUnit {
    /// The unit each size takes, as the web's `VIRTUAL_LIST_SIZE_UNIT`.
    pub fn for_size(size: VirtualListSize) -> Self {
        match size {
            VirtualListSize::Xs => Self::RowXs,
            VirtualListSize::Sm => Self::RowSm,
            VirtualListSize::Md => Self::ControlHeightMd,
            VirtualListSize::Lg => Self::ControlHeightLg,
            VirtualListSize::Xl => Self::ControlHeightXl,
        }
    }

    fn height(self, a: &Appearance) -> Pixels {
        let s = a.spatial();
        match self {
            Self::Row2xs => s.row_2xs(),
            Self::RowXs => s.row_xs(),
            Self::RowSm => s.row_sm(),
            Self::ControlHeightMd => s.control_height_md(),
            Self::ControlHeightLg => s.control_height_lg(),
            Self::ControlHeightXl => s.control_height_xl(),
        }
    }
}

type VirtualRow = Rc<dyn Fn(usize, &mut Window, &mut App) -> AnyElement>;
type VirtualKey = Rc<dyn Fn(usize) -> SharedString>;

/// A keyboard-scrollable region that draws only the fixed-height rows in view, as the web's
/// VirtualList: every row is `row_units` units tall, and the region is `visible_rows` rows
/// tall or fills its parent.
#[derive(IntoElement)]
pub struct VirtualList {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    items: usize,
    children: VirtualRow,
    row_key: Option<VirtualKey>,
    size: VirtualListSize,
    unit: Option<VirtualListUnit>,
    row_units: f32,
    visible_rows: f32,
    fill: bool,
    scroll_shadow: bool,
    empty_label: SharedString,
    state: CollectionState,
    error_message: SharedString,
    retry_label: SharedString,
    loading_rows: usize,
    on_retry: Option<RetryHandler>,
}

impl VirtualList {
    /// A list of `items` rows; `children` draws the row at an index, within its fixed height.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        items: usize,
        children: impl Fn(usize, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            items,
            children: Rc::new(children),
            row_key: None,
            size: VirtualListSize::default(),
            unit: None,
            row_units: 2.,
            visible_rows: 6.,
            fill: false,
            scroll_shadow: false,
            empty_label: "No items.".into(),
            state: CollectionState::Ready,
            error_message: "Could not load items.".into(),
            retry_label: "Retry".into(),
            loading_rows: 5,
            on_retry: None,
        }
    }

    /// A stable identity per row, so a row keeps its element state when items move.
    pub fn row_key(mut self, key: impl Fn(usize) -> SharedString + 'static) -> Self {
        self.row_key = Some(Rc::new(key));
        self
    }

    /// One row unit, relative to Density: `Xs`, `Sm`, `Md` (default) or `Lg`.
    pub fn size(mut self, size: VirtualListSize) -> Self {
        self.size = size;
        self
    }

    /// The Density role one row unit is, over the size.
    pub fn unit(mut self, unit: VirtualListUnit) -> Self {
        self.unit = Some(unit);
        self
    }

    /// A row's fixed height in units. Defaults to 2.
    pub fn row_units(mut self, units: f32) -> Self {
        self.row_units = units.max(f32::EPSILON);
        self
    }

    /// The rows that fit in the region. Defaults to 6.
    pub fn visible_rows(mut self, rows: f32) -> Self {
        self.visible_rows = rows.max(1.);
        self
    }

    /// Fill the parent's height instead of `visible_rows` rows.
    pub fn fill(mut self, fill: bool) -> Self {
        self.fill = fill;
        self
    }

    /// Cast the scroll shadow from the region's top edge once one row has passed under it.
    pub fn scroll_shadow(mut self, cast: bool) -> Self {
        self.scroll_shadow = cast;
        self
    }

    /// The message an empty list shows. Defaults to "No items.".
    pub fn empty_label(mut self, label: impl Into<SharedString>) -> Self {
        self.empty_label = label.into();
        self
    }

    /// The collection's load state.
    pub fn state(mut self, state: CollectionState) -> Self {
        self.state = state;
        self
    }

    /// The message for a failed load. Defaults to "Could not load items.".
    pub fn error_message(mut self, message: impl Into<SharedString>) -> Self {
        self.error_message = message.into();
        self
    }

    /// The retry control's words. Defaults to "Retry".
    pub fn retry_label(mut self, label: impl Into<SharedString>) -> Self {
        self.retry_label = label.into();
        self
    }

    /// Placeholder rows while the first load runs. Defaults to 5.
    pub fn loading_rows(mut self, rows: usize) -> Self {
        self.loading_rows = rows.clamp(1, 20);
        self
    }

    /// Called when the person retries after a failed load.
    pub fn on_retry(mut self, retry: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_retry = Some(Rc::new(retry));
        self
    }

    fn retry(&self, id: &'static str) -> Option<Button> {
        let retry = self.on_retry.clone()?;
        Some(
            Button::new(&self.appearance, (self.id.clone(), id), self.retry_label.clone())
                .size(ControlSize::Sm)
                .variant(ButtonVariant::Secondary)
                .on_click(move |event, window, cx| retry(event, window, cx)),
        )
    }
}

impl RenderOnce for VirtualList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = self.appearance.clone();
        let slots = crate::specs::virtual_list::resolve(crate::specs::virtual_list::Props { size: self.size });
        let unit = self.unit.unwrap_or(VirtualListUnit::for_size(self.size)).height(&a);
        let row_height = unit * self.row_units;
        let view = self.state.view(self.items);
        let message = match &self.state {
            CollectionState::Error(message) if !message.is_empty() => message.clone(),
            _ => self.error_message.clone(),
        };
        let scroll = window
            .use_keyed_state((self.id.clone(), "scroll"), cx, |_, _| UniformListScrollHandle::new())
            .read(cx)
            .clone();
        let focus = window
            .use_keyed_state((self.id.clone(), "focus"), cx, |_, cx| cx.focus_handle().tab_index(0).tab_stop(true))
            .read(cx)
            .clone();

        // Only the rows in view are drawn, each at the one fixed pitch.
        let body: AnyElement = match view.placeholder {
            Some(crate::base::ContentStateKind::Loading) => div()
                .px(a.spatial().inset_sm())
                .child(
                    crate::base::Skeleton::new(&a, "loading-rows")
                        .shape(crate::base::SkeletonShape::List)
                        .size(match self.size {
                            VirtualListSize::Xs => FieldSize::Xs,
                            VirtualListSize::Sm => FieldSize::Sm,
                            VirtualListSize::Md => FieldSize::Md,
                            VirtualListSize::Lg => FieldSize::Lg,
                            VirtualListSize::Xl => FieldSize::Xl,
                        })
                        .rows(self.loading_rows),
                )
                .into_any_element(),
            Some(crate::base::ContentStateKind::Error(_)) => div()
                .flex()
                .flex_col()
                .items_start()
                .gap(a.spatial().gap_sm())
                .p(a.spatial().inset_md())
                .child(crate::base::ContentState::new(&a, "failure", crate::base::ContentStateKind::Error(message.clone())))
                .children(self.retry("retry-empty"))
                .into_any_element(),
            Some(crate::base::ContentStateKind::Empty) => {
                slots.empty.apply(div(), &a).child(self.empty_label.clone()).into_any_element()
            }
            _ => {
                let row = self.children.clone();
                let key = self.row_key.clone();
                let row_slot = slots.row;
                let pitch = row_height;
                let appearance = a.clone();
                gpui_kit::uniform_list((self.id.clone(), "rows"), self.items, move |range, window, cx| {
                    range
                        .map(|index| {
                            let id: ElementId = match &key {
                                Some(key) => key(index).into(),
                                None => ("row", index).into(),
                            };
                            row_slot
                                .apply(div(), &appearance)
                                .id(id)
                                .test_support()
                                .h(pitch)
                                .w_full()
                                .child(row(index, window, cx))
                        })
                        .collect::<Vec<_>>()
                })
                .track_scroll(&scroll)
                .size_full()
                .into_any_element()
            }
        };

        // A refresh floats its indicator over the first row without moving the rows.
        let refreshing = (matches!(self.state, CollectionState::Refreshing) && view.placeholder.is_none()).then(|| {
            div().absolute().top_0().right_0().p(a.spatial().gap_sm()).child(
                div().rounded(a.radius()).bg(a.palette().canvas.gpui()).child(
                    crate::base::LoadingIndicator::new(&a, (self.id.clone(), "refreshing"), "Refreshing")
                        .size(crate::base::LoadingIndicatorSize::Small),
                ),
            )
        });
        let shade = self
            .scroll_shadow
            .then(|| {
                crate::base::motion::scroll_shade(
                    &a,
                    crate::base::motion::scroll_handle_progress(&scroll.0.borrow().base_handle, row_height),
                    px(0.),
                )
            })
            .flatten();

        let items = self.items;
        let keys = scroll.clone();
        let ring = a.workspace_colors().focus.gpui();
        let region = slots
            .root
            .apply(div(), &a)
            .id(self.id.clone())
            .test_support()
            .role(Role::Region)
            .aria_label(self.label.clone())
            .relative()
            .overflow_hidden()
            .bg(a.palette().canvas.gpui())
            .when(self.fill, |region| region.flex_1().min_h_0())
            .when(!self.fill, |region| region.h(unit * (self.row_units * self.visible_rows)))
            .track_focus(&focus)
            .focus_visible(move |style| style.border_color(ring))
            // The region scrolls from the keyboard, a row or a page at a time.
            .on_key_down(move |event, window, cx| {
                if event.keystroke.modifiers.modified() || items == 0 {
                    return;
                }
                let base = keys.0.borrow().base_handle.clone();
                let viewport = base.bounds().size.height;
                let first = (-f32::from(base.offset().y) / f32::from(row_height)).floor().max(0.) as usize;
                let page = ((f32::from(viewport) / f32::from(row_height)).floor() as usize).max(1);
                let last = items - 1;
                let target = match event.keystroke.key.as_str() {
                    "down" => (first + 1).min(last),
                    "up" => first.saturating_sub(1),
                    "pagedown" => (first + page).min(last),
                    "pageup" => first.saturating_sub(page),
                    "home" => 0,
                    "end" => last,
                    _ => return,
                };
                cx.stop_propagation();
                keys.scroll_to_item(target, if target == last { ScrollStrategy::Bottom } else { ScrollStrategy::Top });
                window.refresh();
            })
            .child(body)
            .children(shade)
            .children(refreshing);

        let stale = view.stale.then(|| {
            div()
                .flex()
                .items_center()
                .gap(a.spatial().gap_sm())
                .child(crate::base::Alert::new(&a, (self.id.clone(), "stale"), message.clone()).tone(Tone::Danger))
                .children(self.retry("retry-stale"))
        });
        div()
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(a.spatial().gap_sm())
            .when(self.fill, |list| list.flex_1().min_h_0())
            .children(stale)
            .child(region)
    }
}

#[cfg(test)]
mod state_grid_tests {
    use super::*;
    use crate::{Density, Scheme};
    use gpui_kit::test::TestWindowExt as _;
    use gpui_kit::{
        AppContext as _, Bounds, Context, HeadlessAppContext, Render, WindowBounds, WindowOptions, open_window,
        platform, point, size,
    };
    use std::cell::Cell;
    use std::sync::Arc;

    struct Grid {
        appearance: Appearance,
        width: f32,
        items: Vec<StateCell>,
        selected: Option<&'static str>,
        size: StateGridSize,
        chosen: Rc<RefCell<Vec<SharedString>>>,
    }

    impl Render for Grid {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let chosen = self.chosen.clone();
            div().w(px(self.width)).child(
                StateGrid::new(&self.appearance, "fleet", "Fleet", self.items.clone())
                    .selected(self.selected)
                    .size(self.size)
                    .interactive(true)
                    .on_change(move |id, _, _| chosen.borrow_mut().push(id.clone())),
            )
        }
    }

    fn partitions() -> Vec<StateCell> {
        vec![
            StateCell::new("p1", "Partition 1", "Healthy").tone(Tone::Success).description("12 ms"),
            StateCell::new("p2", "Partition 2", "Healthy").tone(Tone::Success),
            StateCell::new("p3", "Partition 3", "Degraded").tone(Tone::Warning).description("Replica lag"),
            StateCell::new("p4", "Partition 4", "Healthy").tone(Tone::Success),
            StateCell::new("p5", "Partition 5", "Offline").tone(Tone::Danger).disabled(true),
        ]
    }

    fn open(
        app: &mut HeadlessAppContext,
        density: Density,
        width: f32,
        items: Vec<StateCell>,
    ) -> (gpui_kit::AnyWindowHandle, Appearance, Rc<RefCell<Vec<SharedString>>>) {
        open_sized(app, density, width, items, StateGridSize::Md)
    }

    fn open_sized(
        app: &mut HeadlessAppContext,
        density: Density,
        width: f32,
        items: Vec<StateCell>,
        grid_size: StateGridSize,
    ) -> (gpui_kit::AnyWindowHandle, Appearance, Rc<RefCell<Vec<SharedString>>>) {
        let chosen = Rc::new(RefCell::new(Vec::new()));
        let sink = chosen.clone();
        app.update(|cx| {
            let a = Appearance::initialize(cx, Scheme::Light).region(Some(density));
            let a2 = a.clone();
            let handle = open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds {
                        origin: point(px(0.), px(0.)),
                        size: size(px(width + 40.), px(600.)),
                    })),
                    focus: true,
                    show: false,
                    ..Default::default()
                },
                cx,
                move |_, cx| {
                    cx.new(|_| Grid { appearance: a2, width, items, selected: Some("p3"), size: grid_size, chosen: sink })
                },
            )
            .unwrap()
            .0;
            (handle, a, chosen)
        })
    }

    fn part(cell: &str, part: &'static str) -> ElementId {
        (ElementId::from((ElementId::from("fleet"), SharedString::from(cell.to_string()))), part).into()
    }

    fn cell(cell: &str) -> ElementId {
        ElementId::from((ElementId::from("fleet"), SharedString::from(cell.to_string())))
    }

    #[test]
    fn a_cell_width_is_clamped_to_the_webs_range() {
        assert_eq!(state_cell_width(4.), 8.);
        assert_eq!(state_cell_width(16.), 16.);
        assert_eq!(state_cell_width(90.), 40.);
        assert_eq!(state_cell_width(f32::NAN), 12.);
    }

    #[test]
    fn columns_are_the_webs_auto_fit_tracks() {
        // 100px cells with a 10px gap: 3 fit in 320, the 4th needs 430.
        assert_eq!(state_grid_columns(320., 100., 10., 9), 3);
        assert_eq!(state_grid_columns(429., 100., 10., 9), 3);
        assert_eq!(state_grid_columns(430., 100., 10., 9), 4);
        // Empty tracks collapse: two cells never spread over more than two columns.
        assert_eq!(state_grid_columns(900., 100., 10., 2), 2);
        // A grid narrower than one cell is one full-width column (`min(100%, cell)`).
        assert_eq!(state_grid_columns(60., 100., 10., 5), 1);
    }

    /// The web's subgrid: titles, indicators and descriptions share rows, so a row lines
    /// up across cells, a cell without a description is as tall as its neighbours, and
    /// columns are equal tracks that wrap within the grid's own width.
    #[test]
    fn cells_share_their_rows_and_wrap_in_equal_columns() {
        let text = platform::current_platform(true).text_system();
        let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
        for density in Density::ALL {
            let (handle, a, _) = open(&mut app, density, 320., partitions());
            app.update_window(handle, |_, window, cx| {
                // The first frame learns the width; the second lays out the columns.
                window.render_frame(cx);
                window.render_frame(cx);
                let gap = a.spatial().gap_sm();
                let edge = a.spatial().inset_sm() + px(1.);
                let cells: Vec<_> = ["p1", "p2", "p3", "p4", "p5"].iter().map(|id| window.find(cell(id)).bounds()).collect();
                let columns = cells.iter().take_while(|b| b.top() == cells[0].top()).count();
                assert!(columns > 1 && columns < 5, "{density:?}: {columns} columns in 320px");
                // Tracks are equal to the pixel the layout snaps them to.
                for b in &cells[1..columns] {
                    assert!((b.size.width - cells[0].size.width).abs() <= px(1.), "{density:?}: equal tracks");
                    assert_eq!(b.size.height, cells[0].size.height, "{density:?}: shared rows");
                }
                assert!((cells[1].left() - cells[0].right() - gap).abs() <= px(1.), "{density:?}: gap-sm between columns");
                assert_eq!(cells[columns].top() - cells[0].bottom(), gap, "{density:?}: gap-sm between rows");
                assert_eq!(cells[columns].left(), cells[0].left(), "{density:?}: the next row starts under the first");
                for id in ["p1", "p2"] {
                    let title = window.find(part(id, "title")).bounds();
                    let state = window.find(part(id, "state")).bounds();
                    let description = window.find(part(id, "description")).bounds();
                    let frame = window.find(cell(id)).bounds();
                    assert_eq!(title.top(), frame.top(), "{density:?} {id}");
                    assert_eq!(state.top() - title.bottom(), gap, "{density:?} {id}: gap-sm between parts");
                    assert_eq!(description.bottom(), frame.bottom(), "{density:?} {id}");
                    // A title may wrap in a narrow track; the inset is always under the edge.
                    assert!(title.size.height >= a.text_line_height(TextRole::Body) + edge, "{density:?} {id}: inset-sm under the edge");
                }
                assert_eq!(
                    window.find(part("p1", "state")).bounds().top(),
                    window.find(part("p2", "state")).bounds().top(),
                    "{density:?}: indicators line up across a row"
                );
            })
            .unwrap();
        }
    }

    /// The Spec's sizes step the cell's inset (and at `Lg` its rhythm) at every Density.
    #[test]
    fn sizes_step_the_cell_inset_and_rhythm() {
        let text = platform::current_platform(true).text_system();
        let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
        for density in Density::ALL {
            let mut last = px(0.);
            for (size, inset, gap) in [
                (StateGridSize::Xs, "gap_sm", "gap_sm"),
                (StateGridSize::Sm, "gap_md", "gap_sm"),
                (StateGridSize::Md, "inset_sm", "gap_sm"),
                (StateGridSize::Lg, "inset_md", "gap_md"),
            ] {
                let short = vec![
                    StateCell::new("p1", "Alpha", "Ready").tone(Tone::Success).description("ok"),
                    StateCell::new("p2", "Beta", "Idle"),
                ];
                let (handle, a, _) = open_sized(&mut app, density, 320., short, size);
                let s = a.spatial();
                let pick = |role: &str| match role {
                    "gap_sm" => s.gap_sm(),
                    "gap_md" => s.gap_md(),
                    "inset_sm" => s.inset_sm(),
                    _ => s.inset_md(),
                };
                let (inset, gap) = (pick(inset), pick(gap));
                app.update_window(handle, |_, window, cx| {
                    window.render_frame(cx);
                    window.render_frame(cx);
                    let frame = window.find(cell("p1")).bounds();
                    let title = window.find(part("p1", "title")).bounds();
                    let state = window.find(part("p1", "state")).bounds();
                    assert_eq!(title.size.height - a.text_line_height(TextRole::Body), inset + px(1.), "{density:?} {size:?}");
                    assert_eq!(state.top() - title.bottom(), gap, "{density:?} {size:?}");
                    assert!(frame.size.height > last, "{density:?} {size:?}: each size is taller than the last");
                    last = frame.size.height;
                })
                .unwrap();
            }
        }
    }

    #[test]
    fn a_narrow_grid_is_one_full_width_column() {
        let text = platform::current_platform(true).text_system();
        let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
        let (handle, _, _) = open(&mut app, Density::Comfortable, 80., partitions());
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            window.render_frame(cx);
            let grid = window.find("fleet").bounds();
            for id in ["p1", "p2", "p5"] {
                let b = window.find(cell(id)).bounds();
                assert_eq!((b.left(), b.size.width), (grid.left(), grid.size.width), "{id}");
            }
        })
        .unwrap();
    }

    /// Selection is the caller's: a click or Enter reports the id; a disabled cell reports nothing.
    #[test]
    fn a_cell_reports_its_selection_and_a_disabled_one_does_not() {
        let text = platform::current_platform(true).text_system();
        let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
        let (handle, _, chosen) = open(&mut app, Density::Comfortable, 520., partitions());
        let pressed = Cell::new(false);
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            window.render_frame(cx);
            window.click(cell("p1"), cx);
            window.click(cell("p5"), cx);
            window.render_frame(cx);
            window.press("enter", cx);
            pressed.set(true);
        })
        .unwrap();
        assert!(pressed.get());
        let chosen = chosen.borrow();
        assert_eq!(chosen.first().map(|id| id.as_ref()), Some("p1"));
        assert!(!chosen.iter().any(|id| id.as_ref() == "p5"), "a disabled cell refuses selection");
        assert_eq!(chosen.len(), 2, "Enter on the focused cell reports it again: {chosen:?}");
    }

    struct Empty(Appearance);

    impl Render for Empty {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().w(px(320.)).child(StateGrid::new(&self.0, "fleet", "Fleet", Vec::new()).empty_label("No shards"))
        }
    }

    #[test]
    fn an_empty_grid_says_so() {
        let text = platform::current_platform(true).text_system();
        let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
        let (handle, line) = app.update(|cx| {
            let a = Appearance::initialize(cx, Scheme::Light);
            let line = a.text_line_height(TextRole::Caption);
            let handle = open_window(WindowOptions { show: false, focus: false, ..Default::default() }, cx, move |_, cx| {
                cx.new(|_| Empty(a))
            })
            .unwrap()
            .0;
            (handle, line)
        });
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            let empty = window.find(ElementId::from((ElementId::from("fleet"), "empty"))).bounds();
            assert_eq!(empty.size.height, line);
        })
        .unwrap();
    }
}
