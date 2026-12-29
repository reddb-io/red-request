//! What the explorers share at each size, as the web's `explorerClasses` and `explorerParts`
//! (`kits/data/src/diff-explorer.variants.ts`): the root column, the bars with their quiet
//! buttons, a table kept between frames, and the list beside its detail from the `lg` container.
use super::{DataColumn, DataTable, TreeViewSize};
use crate::base::{
    FieldSize, StateIllustrationSize, field_text,
    motion::{self, ArrivalFrame},
    spec_sizes::field_step,
};
pub(super) use crate::base::parts::{Request, quiet};
use crate::{
    Appearance, ContainerStep, TextRole,
    specs::{data_table::Size as TableSize, diff_explorer as spec, input as input_spec},
};
use gpui_kit::component::input::InputState;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, Div, ElementId, Entity, Font, InteractiveElement as _, IntoElement,
    ParentElement as _, Pixels, Role, SharedString, Stateful, StatefulInteractiveElement as _, Styled as _,
    TestSupportExt as _, TextRun, Window, base::{ElementExt as _, ObservedElement}, div, font, px, relative,
};
use serde_json::Value;
use std::rc::Rc;

/// A part tests can find.
pub(super) type Block = ObservedElement<Stateful<Div>>;

/// The frame an explorer draws in, at its size. The Spec owns the bars' inset and type, a view
/// command's height, the rows, the detail and the code.
pub(super) struct Frame {
    /// What the frame's own controls read: they stand one step below the explorer, as in a
    /// panel's bars, so every one in a bar is as tall as a view command.
    pub a: Appearance,
    pub size: FieldSize,
    slots: spec::Slots,
}

impl Frame {
    pub fn new(appearance: &Appearance, size: FieldSize) -> Self {
        let slots = spec::resolve(spec::Props { size: field_step!(spec, size) });
        Self { a: appearance.with_control_size(size.header()), size, slots }
    }

    /// The rows of a table inside the explorer.
    fn table_size(&self) -> TableSize {
        match self.size {
            FieldSize::Xs => TableSize::Xs,
            FieldSize::Sm => TableSize::Sm,
            FieldSize::Md => TableSize::Md,
            FieldSize::Lg => TableSize::Lg,
            FieldSize::Xl => TableSize::Xl,
        }
    }

    /// The rows of a tree inside the explorer.
    pub fn tree(&self) -> TreeViewSize {
        match self.size {
            FieldSize::Xs => TreeViewSize::TwoXs,
            FieldSize::Sm => TreeViewSize::Xs,
            FieldSize::Md => TreeViewSize::Sm,
            FieldSize::Lg => TreeViewSize::Md,
            FieldSize::Xl => TreeViewSize::Lg,
        }
    }

    /// The artwork of an empty view.
    pub fn art(&self) -> StateIllustrationSize {
        match self.size {
            FieldSize::Xs | FieldSize::Sm => StateIllustrationSize::Sm,
            FieldSize::Md | FieldSize::Lg => StateIllustrationSize::Md,
            FieldSize::Xl => StateIllustrationSize::Lg,
        }
    }

    /// The role of the explorer's text, and of the values it sets as code.
    pub fn role(&self) -> TextRole {
        self.slots.root.resolve_role(&self.a).unwrap_or(TextRole::Body)
    }

    pub fn code_role(&self) -> TextRole {
        self.slots.value.resolve_role(&self.a).unwrap_or(TextRole::Code)
    }

    /// The face of the explorer's text, for what has to measure it.
    pub fn face(&self) -> Font {
        font(match self.slots.root.tracking {
            Some(tracking) => self.a.tracked_sans_family(tracking.letter_spacing()),
            None => self.a.text_family(self.role()),
        })
    }

    /// The room between the detail's edge and what it holds.
    pub fn inset(&self) -> Pixels {
        self.slots.detail.resolve_inset(&self.a)
    }

    /// The room around a compared cell: beside it, and over and under it.
    pub fn cell(&self) -> (Pixels, Pixels) {
        (self.slots.cell.resolve_padding_x(&self.a), self.slots.cell.resolve_padding_y(&self.a))
    }

    /// The explorer's own column, in the size's text.
    pub fn root(&self, id: ElementId, label: SharedString) -> Block {
        let root = self.slots.root.apply(div(), &self.a).h_full().min_h_0();
        root.id(id).test_support().role(Role::Region).aria_label(label)
    }

    /// The controls over the content, wrapping, with a hairline under them.
    pub fn toolbar(&self) -> Div {
        self.slots.toolbar.apply(div(), &self.a).flex_none()
    }

    /// A toolbar's own quiet button, as tall as the controls beside it.
    pub fn command(
        &self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        selected: Option<bool>,
        on_click: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Block {
        let label = label.into();
        let command = quiet(&self.a, id, label.clone(), selected, on_click);
        self.slots.command.apply_styled(command, &self.a).child(label)
    }

    /// A control under its own words, as wide as a browser draws a text input: twenty characters.
    pub fn labelled(&self, label: impl Into<SharedString>, width: Pixels, control: impl IntoElement) -> Div {
        div()
            .flex()
            .flex_col()
            .min_w_0()
            .max_w_full()
            .w(width)
            .text_color(self.a.palette().ink.gpui())
            .child(label.into())
            .child(control)
    }

    /// The width of a field around `letters`, in the size of its text.
    fn field_width(&self, letters: f32) -> Pixels {
        let (a, size) = (&self.a, self.a.control_size().into());
        let field = input_spec::resolve(input_spec::Props { size, ..Default::default() });
        let text = field_text(a, size).unwrap_or_else(|| a.text_size(a.field_role()));
        text * letters + field.root.resolve_padding_x(a) * 2. + px(2.)
    }

    /// The width of `labelled` around a text input: the browser's own for an `<input>`, twenty
    /// average characters of the face.
    pub fn input_width(&self) -> Pixels {
        self.field_width(12.57)
    }

    /// The same around a number of so many digits, with the room the browser keeps for its arrows.
    pub fn number_width(&self, digits: u8) -> Pixels {
        self.field_width(0.724 + 0.592 * f32::from(digits)) + px(15.)
    }

    /// The same around a text of several lines, with the room the browser keeps for its scrollbar.
    pub fn text_area_width(&self) -> Pixels {
        self.field_width(11.93) + px(15.)
    }

    /// A line of text in place of the content, on the detail's inset.
    pub fn message(&self, text: impl Into<SharedString>) -> Div {
        self.slots.detail.apply_text(div(), &self.a).child(text.into())
    }

    /// A value as code: its own lines and spaces, wrapped.
    pub fn value(&self, text: impl Into<SharedString>) -> Div {
        self.slots.value.apply_text(div(), &self.a).child(text.into())
    }

    /// The raw view: preformatted text on the detail's inset, taking the rest of the height.
    pub fn raw(&self, id: &ElementId, text: String) -> Block {
        let raw = self.slots.raw.apply_text(div(), &self.a).child(text);
        raw.id((id.clone(), "raw")).test_support().flex_1().min_h_0().overflow_y_scroll()
    }

    /// A column on the detail's inset and rhythm.
    pub fn column(&self) -> Div {
        self.slots.detail.apply(div(), &self.a)
    }

    /// Where the detail is on its way in: once, as a new row, when it turns to another `entry`,
    /// as the web's `DetailArrival`. No entry is an empty one.
    pub fn turned(&self, id: &ElementId, entry: &str, window: &mut Window, cx: &mut App) -> Option<ArrivalFrame> {
        motion::text_arrival((id.clone(), "entry").into(), entry, &self.a, window, cx)
    }

    /// The detail column.
    pub fn detail(&self, id: &ElementId, name: &'static str, turned: Option<ArrivalFrame>) -> Block {
        let detail = self.column().id((id.clone(), "detail")).test_support().role(Role::Region).aria_label(name);
        arriving(detail, turned)
    }

    /// An entry in the list beside the detail, on its way in when it joins a list already shown.
    pub fn row(
        &self,
        id: impl Into<ElementId>,
        name: impl Into<SharedString>,
        selected: bool,
        arrival: Option<ArrivalFrame>,
        on_click: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Block {
        let row = quiet(&self.a, id, name, Some(selected), on_click);
        arriving(self.slots.row.apply_styled(row, &self.a), arrival)
    }

    /// The list beside the detail, one part to two, from the `lg` container up, and above it
    /// under that. Side by side each scrolls on its own; stacked they scroll together.
    pub fn split(&self, id: &ElementId, list: Block, detail: Block, window: &mut Window, cx: &mut App) -> AnyElement {
        split(&self.a, id, list, detail, window, cx)
    }

    /// A DataTable kept between frames, named for assistive technology alone.
    #[allow(clippy::too_many_arguments)]
    pub fn table(
        &self,
        id: &ElementId,
        label: SharedString,
        columns: impl FnOnce() -> Vec<DataColumn>,
        rows: Vec<Vec<SharedString>>,
        page_size: Option<usize>,
        window: &mut Window,
        cx: &mut App,
    ) -> Stateful<Div> {
        self.listing(id, Listing { label, caption: false, columns: columns(), rows, page_size, on_row: None }, window, cx)
    }

    /// A DataTable kept between frames.
    pub fn listing(&self, id: &ElementId, listing: Listing, window: &mut Window, cx: &mut App) -> Stateful<Div> {
        let Listing { label, caption, columns, rows, page_size, on_row } = listing;
        let key: ElementId = (id.clone(), "table").into();
        let kept = window.use_keyed_state(key.clone(), cx, |_, cx| {
            let grid = DataTable::new((key, "grid"), label, columns, rows.clone(), cx).expect("one cell per column");
            let grid = grid.caption_hidden(!caption);
            Kept { grid: page_size.into_iter().fold(grid, DataTable::with_page_size), rows: rows.clone() }
        });
        kept.update(cx, |kept, _| {
            kept.grid.set_size(self.table_size());
            if kept.rows != rows {
                kept.grid.replace_rows(rows.clone()).expect("one cell per column");
                kept.rows = rows;
            }
        });
        let (view, appearance) = (kept.clone(), self.a.clone());
        kept.read(cx).grid.render(&self.a.for_app(cx), "No rows", window, move |event, window, cx| {
            let opened = view.update(cx, |kept, cx| {
                cx.notify();
                kept.grid.handle_event_with_activation(event, &appearance)
            });
            if let Some((open, row)) = on_row.as_ref().zip(opened) {
                open(row, window, cx);
            }
        })
    }
}

/// A part on its way to its place, which stays its own.
pub(super) fn arriving(part: Block, frame: Option<ArrivalFrame>) -> Block {
    part.when_some(frame, |part, frame| part.relative().top(frame.offset).opacity(frame.opacity))
}

/// The width of a digit in a role's face, the web's `ch`.
pub(super) fn character(a: &Appearance, role: TextRole, window: &Window) -> Pixels {
    digit(a.text_family(role), a.text_size(role), window)
}

/// [`character`] in a face and at a size of its own, as code set at a heading's size.
pub(super) fn digit(family: SharedString, size: Pixels, window: &Window) -> Pixels {
    let run = TextRun { len: 1, font: font(family), ..Default::default() };
    window.text_system().shape_line("0".into(), size, &[run], None).width
}

/// The text input an explorer keeps between frames. Typing redraws the explorer.
pub(super) fn input(id: &ElementId, window: &mut Window, cx: &mut App) -> Entity<InputState> {
    window.use_keyed_state((id.clone(), "query"), cx, |window, cx| InputState::new(window, cx))
}

/// Empties the input and returns to it.
pub(super) fn clear(input: &Entity<InputState>) -> impl Fn(&mut Window, &mut App) + Clone + 'static {
    let input = input.clone();
    move |window, cx| {
        input.update(cx, |input, cx| {
            input.set_value("", window, cx);
            input.focus(window, cx);
        })
    }
}

/// Preformatted text: the Code role, its own lines and spaces, wrapped.
pub(super) fn pre(a: &Appearance, text: impl Into<SharedString>) -> Div {
    a.text(TextRole::Code).font_family(a.mono_family()).min_w_0().child(text.into())
}

/// See [`Frame::split`].
fn split(
    a: &Appearance,
    id: &ElementId,
    list: Block,
    detail: Block,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let line = a.palette().border_muted().gpui();
    let limit = a.container(ContainerStep::Lg);
    let width = window.use_keyed_state((id.clone(), "width"), cx, |_, _| None::<Pixels>);
    let wide = width.read(cx).is_none_or(|width| width >= limit);
    let content = div().id((id.clone(), "content")).flex_1().min_h_0().w_full().flex();
    let content = if wide {
        content
            .child(list.flex_none().w(relative(1. / 3.)).min_h_0().overflow_y_scroll().border_r_1().border_color(line))
            .child(detail.flex_1().min_h_0().overflow_y_scroll())
    } else {
        content
            .flex_col()
            .overflow_y_scroll()
            .child(list.flex_none().w_full().border_b_1().border_color(line))
            .child(detail.flex_none().w_full())
    };
    content
        .on_prepaint(move |bounds, _, cx| {
            let measured = Some(bounds.size.width);
            if *width.read(cx) != measured {
                width.update(cx, |width, cx| {
                    *width = measured;
                    cx.notify();
                });
            }
        })
        .into_any_element()
}

struct Kept {
    grid: DataTable,
    rows: Vec<Vec<SharedString>>,
}

/// A table over the rows as they are now.
pub(super) struct Listing {
    pub label: SharedString,
    /// Whether the label is drawn, or kept for assistive technology.
    pub caption: bool,
    pub columns: Vec<DataColumn>,
    pub rows: Vec<Vec<SharedString>>,
    pub page_size: Option<usize>,
    /// Opens a row, by its place among all of them.
    pub on_row: Option<Rc<dyn Fn(usize, &mut Window, &mut App)>>,
}

/// `formatExplorerValue`: "-" for nothing, a string as it is, and an object or a list as
/// indented JSON.
pub(super) fn value_text(value: &Value) -> String {
    match value {
        Value::Null => "-".into(),
        Value::String(text) if text.is_empty() => "-".into(),
        Value::String(text) => text.clone(),
        Value::Object(_) | Value::Array(_) => serde_json::to_string_pretty(value).unwrap_or_default(),
        _ => value.to_string(),
    }
}

/// `localeCompare`: letters by themselves first, then lower case before upper.
pub(super) fn compare(a: &str, b: &str) -> std::cmp::Ordering {
    a.to_lowercase().cmp(&b.to_lowercase()).then_with(|| b.cmp(a))
}

/// `Number.toLocaleString`: grouped thousands and at most three decimals.
pub(super) fn locale_number(value: f64) -> String {
    if !value.is_finite() {
        return if value.is_nan() { "NaN".into() } else if value > 0. { "∞".into() } else { "-∞".into() };
    }
    let text = format!("{:.3}", value.abs());
    let (whole, rest) = text.split_once('.').unwrap_or((&text, ""));
    let rest = rest.trim_end_matches('0');
    let mut out = String::from(if value < 0. { "-" } else { "" });
    for (index, digit) in whole.chars().enumerate() {
        if index > 0 && (whole.len() - index) % 3 == 0 {
            out.push(',');
        }
        out.push(digit);
    }
    if !rest.is_empty() {
        out.push('.');
        out.push_str(rest);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_group_and_values_read_as_the_webs() {
        let read = [0., 84., 1420., -1204311.5, 97.1234].map(locale_number);
        assert_eq!(read, ["0", "84", "1,420", "-1,204,311.5", "97.123"]);
        assert_eq!(value_text(&Value::Null), "-");
        assert_eq!(value_text(&serde_json::json!("")), "-");
        assert_eq!(value_text(&serde_json::json!(360)), "360");
        assert_eq!(value_text(&serde_json::json!({ "a": [1] })), "{\n  \"a\": [\n    1\n  ]\n}");
        let mut names = ["b", "B", "a", "C"];
        names.sort_by(|a, b| compare(a, b));
        assert_eq!(names, ["a", "b", "B", "C"]);
    }
}
