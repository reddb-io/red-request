use super::geometry::span_on_track;
use crate::base::{Badge, Card, StatusIndicator, Text, Tone, feedback};
use crate::{Appearance, TextRole, TypeRole as _};
use gpui_kit::{
    AnyElement, App, ElementId, InteractiveElement as _, IntoElement, ParentElement, RenderOnce,
    Role, SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window,
    div, px, relative,
};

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

/// Dense structured event log viewer with level badges and timestamps.
#[derive(IntoElement)]
pub struct EventLog {
    appearance: Appearance,
    id: ElementId,
    entries: Vec<(SharedString, SharedString, Tone, SharedString)>,
}

impl EventLog {
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        entries: Vec<(SharedString, SharedString, Tone, SharedString)>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            entries,
        }
    }
}

impl RenderOnce for EventLog {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let s = a.spatial();
        let mut col = div().w_full().flex().flex_col().gap(px(4.));
        for (idx, (ts, level, tone, msg)) in self.entries.into_iter().enumerate() {
            col = col.child(
                div()
                    .w_full()
                    .py(px(3.))
                    .border_b_1()
                    .border_color(a.palette().border.gpui())
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(s.gap_sm())
                    .child(Text::new(a, ts).role(TextRole::Code).muted(true))
                    .child(Badge::new(a, (self.id.clone(), SharedString::from(idx.to_string())), level).tone(tone))
                    .child(div().flex_1().min_w_0().child(Text::new(a, msg).role(TextRole::Code))),
            );
        }
        Card::new(a).child(col)
    }
}

/// Binary hex + ASCII gutter inspector displaying 16-byte aligned rows.
#[derive(IntoElement)]
pub struct HexViewer {
    appearance: Appearance,
    bytes: Vec<u8>,
    virtualized: bool,
}

impl HexViewer {
    pub fn new(appearance: &Appearance, bytes: Vec<u8>) -> Self {
        Self {
            appearance: appearance.clone(),
            bytes,
            virtualized: false,
        }
    }

    /// Draws only the rows in view, for a large body. The viewer then fills its
    /// parent's height and scrolls, so give it a bounded parent such as a
    /// `flex_1().min_h_0()` pane.
    pub fn virtualized(mut self, virtualized: bool) -> Self {
        self.virtualized = virtualized;
        self
    }
}

/// One 16-byte row: offset, hex bytes and the ASCII gutter.
fn hex_row(a: &Appearance, bytes: &[u8], row_idx: usize) -> gpui_kit::Div {
    let chunk = &bytes[row_idx * 16..bytes.len().min(row_idx * 16 + 16)];
    let offset = format!("{:08x}", row_idx * 16);
    let hex_part: String = chunk
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<Vec<_>>()
        .join(" ");
    let ascii_part: String = chunk
        .iter()
        .map(|&b| if matches!(b, 0x20..=0x7e) { b as char } else { '.' })
        .collect();
    div()
        .w_full()
        .flex()
        .flex_row()
        .gap(a.spatial().gap_md())
        .child(Text::new(a, offset).role(TextRole::Code).muted(true))
        .child(div().flex_1().child(Text::new(a, hex_part).role(TextRole::Code)))
        .child(Text::new(a, ascii_part).role(TextRole::Code).muted(true))
}

impl RenderOnce for HexViewer {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let rows = self.bytes.len().div_ceil(16);
        if self.virtualized {
            // A uniform list needs rows of one height, so the 2px rhythm between
            // rows becomes 1px above and below each, and the frame is the web's
            // bordered panel rather than a Card, which cannot fill a pane.
            let bytes = std::rc::Rc::new(self.bytes);
            let appearance = a.clone();
            return div()
                .size_full()
                .min_h_0()
                .flex()
                .flex_col()
                .rounded(a.panel_radius())
                .border_1()
                .border_color(a.palette().border.gpui())
                .p(a.spatial().inset_md())
                .child(
                    gpui_kit::uniform_list("hex-rows", rows, move |range, _, _| {
                        range
                            .map(|index| hex_row(&appearance, &bytes, index).py(px(1.)))
                            .collect::<Vec<_>>()
                    })
                    .flex_1()
                    .min_h_0(),
                )
                .into_any_element();
        }
        let mut col = div().w_full().flex().flex_col().gap(px(2.));
        for row_idx in 0..rows {
            col = col.child(hex_row(a, &self.bytes, row_idx));
        }
        Card::new(a).child(col).into_any_element()
    }
}

/// Dense fleet/shard health state grid using semantic feedback tones.
#[derive(IntoElement)]
pub struct StateGrid {
    appearance: Appearance,
    cells: Vec<(SharedString, Tone)>,
}

impl StateGrid {
    pub fn new(appearance: &Appearance, cells: Vec<(SharedString, Tone)>) -> Self {
        Self {
            appearance: appearance.clone(),
            cells,
        }
    }
}

impl RenderOnce for StateGrid {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let s = a.spatial();
        let mut grid = div().w_full().flex().flex_row().flex_wrap().gap(px(4.));
        for (label, tone) in self.cells {
            let c = feedback::colors(a, tone);
            grid = grid.child(
                div()
                    .px(s.inset_sm())
                    .py(px(4.))
                    .rounded(a.radius())
                    .border_1()
                    .border_color(c.border.gpui())
                    .bg(c.surface.gpui())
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
