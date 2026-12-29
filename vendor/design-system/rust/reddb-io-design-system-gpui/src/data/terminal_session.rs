//! TerminalSession: the web's frame around a terminal the application owns: its name, its
//! screen, its state and a transcript that stays readable when the engine does not load.
use super::explorer::{digit, quiet};
use super::visualization::marker;
use crate::base::{Button, ButtonVariant, FieldSize, Tone, feedback, motion::text_arrival, spec_sizes::field_step};
use crate::{Appearance, SeriesRole, TextRole, TypeRole as _, specs::terminal_session as spec};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, Bounds, Context, ElementId, ElementInputHandler, EntityInputHandler, FocusHandle, Hsla,
    InteractiveElement as _, IntoElement, Keystroke, ParentElement as _, Pixels, RenderOnce, Role, SharedString,
    StatefulInteractiveElement as _, Styled as _, Subscription, TestSupportExt as _, UTF16Selection, Window,
    base::ElementExt as _, canvas, div,
};
use std::ops::Range;
use std::rc::Rc;

/// Where the application's engine is.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TerminalPhase {
    #[default]
    Loading,
    Ready,
    Error,
}

/// What the person did, for the application's transport. The terminal runs nothing.
#[derive(Clone, Debug, PartialEq)]
pub enum TerminalInteraction {
    /// Bytes for the program: text, or the sequence of a key.
    Data(String),
    /// The cells that fit now.
    Resize { columns: usize, rows: usize },
}

/// Modes a program turns on with an escape sequence, which change what the keys send.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct TerminalModes {
    /// Arrows, Home and End as application keys (DECCKM).
    pub application_cursor: bool,
    /// Pasted text between its own marks, so the program does not run it.
    pub bracketed_paste: bool,
}

/// What an engine needs to draw its cells like the rest of the interface.
#[derive(Clone, Debug, PartialEq)]
pub struct TerminalScreen {
    pub background: Hsla,
    pub foreground: Hsla,
    pub font_family: SharedString,
    pub font_size: Pixels,
    pub line_height: Pixels,
    pub cell_width: Pixels,
    /// Black, red, green, yellow, blue, magenta, cyan and white.
    pub palette: [Hsla; 8],
    /// The cells that fit, once the screen has been laid out.
    pub columns: usize,
    pub rows: usize,
    /// Whether the terminal has the keyboard.
    pub focused: bool,
    pub read_only: bool,
}

/// The bytes a terminal sends for a key that is not text.
fn sequence(key: &Keystroke, modes: TerminalModes) -> Option<String> {
    let held = key.modifiers;
    if held.platform || held.function {
        return None;
    }
    let modifier = 1 + u8::from(held.shift) + 2 * u8::from(held.alt) + 4 * u8::from(held.control);
    let letter = |end: char| match modifier {
        1 if modes.application_cursor => format!("\x1bO{end}"),
        1 => format!("\x1b[{end}"),
        _ => format!("\x1b[1;{modifier}{end}"),
    };
    let code = |code: u8| if modifier == 1 { format!("\x1b[{code}~") } else { format!("\x1b[{code};{modifier}~") };
    let function = |end: char| if modifier == 1 { format!("\x1bO{end}") } else { format!("\x1b[1;{modifier}{end}") };
    let meta = |text: &str| if held.alt { format!("\x1b{text}") } else { text.to_owned() };
    Some(match key.key.as_str() {
        "enter" => meta("\r"),
        "backspace" => meta(if held.control { "\x08" } else { "\x7f" }),
        "tab" if held.control || held.alt => return None,
        "tab" => if held.shift { "\x1b[Z" } else { "\t" }.into(),
        "escape" => meta("\x1b"),
        "up" => letter('A'),
        "down" => letter('B'),
        "right" => letter('C'),
        "left" => letter('D'),
        "home" => letter('H'),
        "end" => letter('F'),
        "insert" => code(2),
        "delete" => code(3),
        "pageup" => code(5),
        "pagedown" => code(6),
        "f1" => function('P'),
        "f2" => function('Q'),
        "f3" => function('R'),
        "f4" => function('S'),
        "f5" => code(15),
        "f6" => code(17),
        "f7" => code(18),
        "f8" => code(19),
        "f9" => code(20),
        "f10" => code(21),
        "f11" => code(23),
        "f12" => code(24),
        "space" if held.control && !held.alt => "\0".into(),
        // Control and Alt together are AltGr, which types text.
        name => {
            let mut letters = name.chars();
            let letter = letters.next().filter(|_| letters.next().is_none())?;
            match (held.control, held.alt) {
                (true, false) if matches!(letter, 'a'..='z' | '[' | '\\' | ']' | '^' | '_') => {
                    char::from(letter.to_ascii_uppercase() as u8 & 0x1f).into()
                }
                // Option types text on a Mac.
                (false, true) if !cfg!(target_os = "macos") => {
                    format!("\x1b{}", if held.shift { letter.to_ascii_uppercase() } else { letter })
                }
                _ => return None,
            }
        }
    })
}

/// Pasted text as the program expects it: lines end with a return, and it cannot close its
/// own marks.
fn pasted(text: &str, modes: TerminalModes) -> String {
    let text = text.replace("\r\n", "\r").replace('\n', "\r");
    if modes.bracketed_paste { format!("\x1b[200~{}\x1b[201~", text.replace('\x1b', "\u{241b}")) } else { text }
}

fn pastes(key: &Keystroke) -> bool {
    let held = key.modifiers;
    match key.key.as_str() {
        "v" => (held.control && held.shift) || (held.platform && !held.control),
        "insert" => held.shift && !held.control && !held.alt,
        _ => false,
    }
}

type Interact = Rc<dyn Fn(TerminalInteraction, &mut Window, &mut App)>;

/// The keyboard and the size of one terminal.
struct Session {
    focus: FocusHandle,
    /// Where keys go. Nowhere while the engine is not ready or only reads.
    input: Option<Interact>,
    modes: TerminalModes,
    /// Text a person is composing, such as an accent before its letter.
    composing: String,
    grid: Option<(usize, usize)>,
    told: Option<(usize, usize)>,
    /// A retry had the keyboard, so the new screen gets it.
    returns: bool,
    transcript_open: bool,
    _keys: Subscription,
}

impl Session {
    fn new(cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        let session = cx.weak_entity();
        // Before the bindings of the application: Tab and Control-C are the program's here.
        let keys = cx.intercept_keystrokes(move |event, window, cx| {
            let Some(session) = session.upgrade() else { return };
            let session = session.read(cx);
            if !session.focus.is_focused(window) || !session.composing.is_empty() {
                return;
            }
            let (Some(input), modes) = (session.input.clone(), session.modes) else { return };
            let data = if pastes(&event.keystroke) {
                cx.read_from_clipboard().and_then(|item| item.text()).map(|text| pasted(&text, modes))
            } else {
                sequence(&event.keystroke, modes)
            };
            if let Some(data) = data {
                cx.stop_propagation();
                input(TerminalInteraction::Data(data), window, cx);
            }
        });
        Self {
            focus,
            input: None,
            modes: TerminalModes::default(),
            composing: String::new(),
            grid: None,
            told: None,
            returns: false,
            transcript_open: false,
            _keys: keys,
        }
    }
}

impl EntityInputHandler for Session {
    fn text_for_range(
        &mut self,
        _: Range<usize>,
        _: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        None
    }

    fn selected_text_range(&mut self, _: bool, _: &mut Window, _: &mut Context<Self>) -> Option<UTF16Selection> {
        Some(UTF16Selection { range: 0..0, reversed: false })
    }

    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        (!self.composing.is_empty()).then(|| 0..self.composing.encode_utf16().count())
    }

    fn unmark_text(&mut self, _: &mut Window, _: &mut Context<Self>) {
        self.composing.clear();
    }

    fn replace_text_in_range(&mut self, _: Option<Range<usize>>, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.composing.clear();
        if let Some(input) = self.input.clone().filter(|_| !text.is_empty()) {
            let data = TerminalInteraction::Data(text.to_owned());
            window.defer(cx, move |window, cx| input(data, window, cx));
        }
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        _: Option<Range<usize>>,
        text: &str,
        _: Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) {
        self.composing = text.to_owned();
    }

    fn bounds_for_range(
        &mut self,
        _: Range<usize>,
        bounds: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        Some(bounds)
    }

    fn character_index_for_point(
        &mut self,
        _: gpui_kit::Point<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        None
    }
}

type Draw = Box<dyn FnOnce(&TerminalScreen, &mut Window, &mut App) -> AnyElement>;

/// A terminal in a named frame. The application supplies the engine that draws the cells
/// and carries what the person types to its program.
#[derive(IntoElement)]
pub struct TerminalSession {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    phase: TerminalPhase,
    screen: Draw,
    transcript: SharedString,
    rows: f32,
    read_only: bool,
    modes: TerminalModes,
    actions: Option<AnyElement>,
    loading_label: SharedString,
    ready_label: SharedString,
    error_label: SharedString,
    retry_label: SharedString,
    transcript_label: SharedString,
    size: FieldSize,
    on_interaction: Option<Interact>,
    on_retry: Option<Rc<dyn Fn(&mut Window, &mut App)>>,
}

impl TerminalSession {
    /// `screen` draws the engine's cells once `phase` is `Ready`.
    pub fn new<E: IntoElement>(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        phase: TerminalPhase,
        screen: impl FnOnce(&TerminalScreen, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            phase,
            screen: Box::new(move |look, window, cx| screen(look, window, cx).into_any_element()),
            transcript: SharedString::default(),
            rows: 10.,
            read_only: false,
            modes: TerminalModes::default(),
            actions: None,
            loading_label: "Loading terminal…".into(),
            ready_label: "Terminal ready".into(),
            error_label: "The terminal could not be loaded. Your transcript is still available.".into(),
            retry_label: "Retry terminal".into(),
            transcript_label: "Session transcript".into(),
            size: FieldSize::default(),
            on_interaction: None,
            on_retry: None,
        }
    }

    /// Plain text that shows until the engine is ready, and stays to be read after.
    pub fn transcript(mut self, transcript: impl Into<SharedString>) -> Self {
        self.transcript = transcript.into();
        self
    }

    /// The height, in controls of the session's size, from 3 to 40. By default 10.
    pub fn rows(mut self, rows: f32) -> Self {
        self.rows = if rows.is_finite() { rows.clamp(3., 40.) } else { 10. };
        self
    }

    /// Sends nothing the person types.
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    /// The modes the program turned on.
    pub fn modes(mut self, modes: TerminalModes) -> Self {
        self.modes = modes;
        self
    }

    /// The size of the frame, its type and the engine's cells together, relative to Density. `Md`
    /// by default.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    /// Controls in the header. The web's stand one step below the session.
    pub fn actions(mut self, actions: impl IntoElement) -> Self {
        self.actions = Some(actions.into_any_element());
        self
    }

    /// The state shown while the engine loads.
    pub fn loading_label(mut self, label: impl Into<SharedString>) -> Self {
        self.loading_label = label.into();
        self
    }

    /// The state shown when the engine is ready.
    pub fn ready_label(mut self, label: impl Into<SharedString>) -> Self {
        self.ready_label = label.into();
        self
    }

    /// The state shown when the engine did not load.
    pub fn error_label(mut self, label: impl Into<SharedString>) -> Self {
        self.error_label = label.into();
        self
    }

    /// The name of the retry.
    pub fn retry_label(mut self, label: impl Into<SharedString>) -> Self {
        self.retry_label = label.into();
        self
    }

    /// The name of the transcript.
    pub fn transcript_label(mut self, label: impl Into<SharedString>) -> Self {
        self.transcript_label = label.into();
        self
    }

    /// Called with what the person types, and with the cells that fit when that changes.
    pub fn on_interaction(mut self, interact: impl Fn(TerminalInteraction, &mut Window, &mut App) + 'static) -> Self {
        self.on_interaction = Some(Rc::new(interact));
        self
    }

    /// Called when the person asks to load the engine again. Without it there is no retry.
    pub fn on_retry(mut self, retry: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_retry = Some(Rc::new(retry));
        self
    }
}

impl RenderOnce for TerminalSession {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance.for_app(cx);
        let slots = spec::resolve(spec::Props { size: field_step!(spec, self.size) });
        let p = a.palette();
        let id = self.id;
        let (line, ink, ground) = (p.border_muted().gpui(), p.ink.gpui(), p.canvas.gpui());
        let focus_color = a.workspace_colors().focus.gpui();
        let ready = self.phase == TerminalPhase::Ready;
        let session = window.use_keyed_state((id.clone(), "session"), cx, |_, cx| Session::new(cx));
        let input = self.on_interaction.clone().filter(|_| ready && !self.read_only);
        session.update(cx, |session, _| {
            session.input = input;
            session.modes = self.modes;
            if !ready {
                session.told = None;
            }
        });
        let (focus, returns, open, grid) = {
            let session = session.read(cx);
            (session.focus.clone(), session.returns, session.transcript_open, session.grid.unwrap_or_default())
        };
        if ready && returns {
            session.update(cx, |session, _| session.returns = false);
            // A person who moved on while it loaded keeps their place.
            if window.focused(cx).is_none() {
                focus.focus(window, cx);
            }
        }
        let focused = focus.is_focused(window);

        let screen = || slots.screen.apply_text(div(), a).min_w_0();
        let role = slots.screen.resolve_role(a).unwrap_or(TextRole::Caption);
        let font_size = a.text_size(role);
        let line_height = slots.screen.resolve_line_height(a).unwrap_or_else(|| a.text_line_height(role));
        let cell_width = digit(a.mono_family(), font_size, window);
        let height = a.control_height(Some(self.size.controls())) * self.rows;
        let body: AnyElement = if ready {
            let tone = |tone: Tone| feedback::colors(a, tone).foreground.gpui();
            let look = TerminalScreen {
                background: ground,
                foreground: ink,
                font_family: a.mono_family(),
                font_size,
                line_height,
                cell_width,
                palette: [
                    p.muted.gpui(),
                    tone(Tone::Danger),
                    tone(Tone::Success),
                    tone(Tone::Warning),
                    tone(Tone::Info),
                    a.series_color(SeriesRole::Four).gpui(),
                    a.series_color(SeriesRole::Three).gpui(),
                    ink,
                ],
                columns: grid.0,
                rows: grid.1,
                focused,
                read_only: self.read_only,
            };
            let (measured, writes) = (session.clone(), session.clone());
            let (interact, takes) = (self.on_interaction, focus.clone());
            let cells = div()
                .size_full()
                .min_w_0()
                .overflow_hidden()
                .on_prepaint(move |bounds: Bounds<Pixels>, window, cx| {
                    let cells = |room: Pixels, cell: Pixels| ((room / cell).floor() as usize).max(1);
                    let grid = (cells(bounds.size.width, cell_width), cells(bounds.size.height, line_height));
                    let session = measured.read(cx);
                    if session.grid == Some(grid) && session.told == Some(grid) {
                        return;
                    }
                    measured.update(cx, |session, cx| {
                        session.grid = Some(grid);
                        session.told = Some(grid);
                        cx.notify();
                    });
                    if let Some(interact) = interact.clone() {
                        let now = TerminalInteraction::Resize { columns: grid.0, rows: grid.1 };
                        window.defer(cx, move |window, cx| interact(now, window, cx));
                    }
                })
                .child((self.screen)(&look, window, cx));
            let typed = canvas(
                |_, _, _| {},
                move |bounds, (), window, cx| window.handle_input(&takes, ElementInputHandler::new(bounds, writes), cx),
            );
            screen()
                .id((id.clone(), "screen"))
                .test_support()
                .role(Role::Terminal)
                .aria_label(self.label.clone())
                .track_focus(&focus)
                .tab_index(0)
                .cursor_text()
                .size_full()
                .overflow_hidden()
                .child(typed.absolute().size_0())
                .child(cells)
                .when(focused, |screen| {
                    screen.child(div().absolute().inset_0().border_2().border_color(focus_color))
                })
                .into_any_element()
        } else {
            screen()
                .id((id.clone(), "fallback"))
                .test_support()
                .role(Role::Region)
                .aria_label(self.transcript_label.clone())
                .tab_index(0)
                .size_full()
                .overflow_y_scroll()
                .focus_visible(move |style| crate::base::motion::focus_ring(style, focus_color))
                .child(self.transcript.clone())
                .into_any_element()
        };
        let status = match self.phase {
            TerminalPhase::Loading => self.loading_label,
            TerminalPhase::Ready => self.ready_label,
            TerminalPhase::Error => self.error_label,
        };
        // It comes in as a new row does when it changes while the session is watched.
        let said = text_arrival((id.clone(), "status-in").into(), &status, a, window, cx);
        let retry = self.on_retry.filter(|_| self.phase == TerminalPhase::Error).map(|retry| {
            let session = session.clone();
            Button::new(a, (id.clone(), "retry"), self.retry_label)
                .size(self.size.header())
                .variant(ButtonVariant::Secondary)
                .on_click(move |_, window, cx| {
                    session.update(cx, |session, _| session.returns = true);
                    window.blur(cx);
                    retry(window, cx);
                })
        });
        let transcript = (ready && !self.transcript.is_empty()).then(|| {
            let name = self.transcript_label;
            let summary = slots.summary.resolve_role(a).unwrap_or(TextRole::Caption);
            let toggle = quiet(a, (id.clone(), "toggle"), name.clone(), None, move |_, cx| {
                session.update(cx, |session, cx| {
                    session.transcript_open = !session.transcript_open;
                    cx.notify();
                })
            })
            .aria_expanded(open)
            .type_role(a, summary)
            .p(slots.summary.resolve_inset(a))
            .flex()
            .items_center()
            .child(marker(a.text_size(summary), p.muted.gpui(), open))
            .child(name);
            div().child(toggle).when(open, |disclosure| {
                disclosure.child(
                    screen().id((id.clone(), "transcript")).test_support().child(self.transcript),
                )
            })
        });
        let status = div()
            .id((id.clone(), "status"))
            .test_support()
            .role(Role::Status)
            .when_some(said, |status, frame| status.relative().top(frame.offset).opacity(frame.opacity))
            .child(status);
        slots
            .root
            .apply_text(div(), a)
            .id(id.clone())
            .test_support()
            .role(Role::Region)
            .aria_label(self.label.clone())
            .bg(ground)
            .child(
                slots
                    .header
                    .apply(div(), a)
                    .id((id.clone(), "header"))
                    .test_support()
                    .child(slots.title.apply_text(div(), a).min_w_0().child(self.label))
                    .children(self.actions.map(|actions| slots.actions.apply(div(), a).child(actions))),
            )
            .child(div().id((id.clone(), "body")).test_support().relative().min_w_0().h(height).child(body))
            .child(slots.footer.apply(div(), a).border_t_1().border_color(line).child(status).children(retry))
            .children(transcript)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_send_what_a_terminal_sends() {
        let send = |key: &'static str| sequence(&Keystroke::parse(key).unwrap(), TerminalModes::default());
        let sent = ["enter", "backspace", "tab", "shift-tab", "up", "ctrl-right", "delete", "f5", "ctrl-c", "ctrl-space"].map(send);
        let bytes = ["\r", "\x7f", "\t", "\x1b[Z", "\x1b[A", "\x1b[1;5C", "\x1b[3~", "\x1b[15~", "\x03", "\0"];
        assert_eq!(sent, bytes.map(|bytes| Some(bytes.to_owned())));
        assert_eq!(["a", "ctrl-alt-q", "ctrl-tab", "cmd-k"].map(send), [None, None, None, None]);
        let program = TerminalModes { application_cursor: true, bracketed_paste: true };
        assert_eq!(sequence(&Keystroke::parse("up").unwrap(), program).as_deref(), Some("\x1bOA"));
        assert_eq!(pasted("ls\r\npwd\n", TerminalModes::default()), "ls\rpwd\r");
        assert_eq!(pasted("a\x1b[201~b", program), "\x1b[200~a\u{241b}[201~b\x1b[201~");
        assert!(["ctrl-shift-v", "shift-insert", "cmd-v"].iter().all(|key| pastes(&Keystroke::parse(key).unwrap())));
        assert!(!pastes(&Keystroke::parse("ctrl-v").unwrap()));
    }
}
