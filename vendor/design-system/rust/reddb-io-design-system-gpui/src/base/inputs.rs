use super::{Button, ButtonVariant, Date, DateRange, Field, Fieldset, ToggleGroup, ToggleOption, Tone, feedback, typography::Text};
use super::input_group::Join;
use crate::{Appearance, ContainerStep, ControlSize, Density, IconName, Scheme, TextRole, TypeRole as _, specs::SpecSlot, specs::input as input_spec, specs::textarea as textarea_spec};
use gpui_kit::{
    AnyElement, App, ClickEvent, ElementId, Entity, FontWeight, InteractiveElement as _,
    IntoElement, ParentElement, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    Styled, TestSupportExt as _, Window, base::ElementExt as _,
    component::{
        Disableable as _, Icon, Sizable as _, Size,
        button::{Button as ActionButton, ButtonVariants as _},
        input::{Input as KitInput, InputEvent, InputState, Textarea as KitTextarea, TextareaState},
    },
    div, prelude::FluentBuilder as _, px, transparent_black,
};
use std::{cell::RefCell, rc::Rc};

/// An Input's size, relative to Density: `Xs` for a dense inline field, then
/// `Sm`, `Md` and `Lg`, level with a Button of the same size. The shared Spec
/// owns each size's height and inline inset.
pub type InputSize = input_spec::Size;

/// An Input's emphasis: `Outline` (default) on the page ground, or `Filled`,
/// the quiet field for a dense tool: a muted fill and a subtle edge that
/// brightens with focus.
pub type InputVariant = input_spec::Variant;

impl From<ControlSize> for InputSize {
    fn from(size: ControlSize) -> Self {
        match size {
            ControlSize::ThreeXs => Self::ThreeXs,
            ControlSize::TwoXs => Self::TwoXs,
            ControlSize::Xs => Self::Xs,
            ControlSize::Sm => Self::Sm,
            ControlSize::Md => Self::Md,
            ControlSize::Lg => Self::Lg,
            ControlSize::Xl => Self::Xl,
            ControlSize::TwoXl => Self::TwoXl,
        }
    }
}

/// The control height a field size resolves to at the appearance's Density.
pub(crate) fn field_height(a: &Appearance, size: InputSize) -> gpui_kit::Pixels {
    let s = a.spatial();
    match size {
        InputSize::ThreeXs => s.control_height_3xs(),
        InputSize::TwoXs => s.control_height_2xs(),
        InputSize::Xs => s.control_height_xs(),
        InputSize::Sm => s.control_height_sm(),
        InputSize::Md => s.control_height_md(),
        InputSize::Lg => s.control_height_lg(),
        InputSize::Xl => s.control_height_xl(),
        InputSize::TwoXl => s.control_height_2xl(),
    }
}

/// Canonical single-line text input inheriting ControlSize and Density tokens.
#[derive(IntoElement)]
pub struct Input {
    appearance: Appearance,
    id: ElementId,
    state: Entity<InputState>,
    label: SharedString,
    size: Option<InputSize>,
    invalid: bool,
    disabled: bool,
    readonly: bool,
    leading: Option<Icon>,
    quiet: bool,
    group: Option<(SpecSlot, Join)>,
    variant: Option<InputVariant>,
    mono: Option<bool>,
    flush: bool,
    cell: Option<(SpecSlot, bool)>,
    segment: Option<gpui_kit::Pixels>,
    numeric: bool,
}

impl Input {
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        state: &Entity<InputState>,
        label: impl Into<SharedString>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            state: state.clone(),
            label: label.into(),
            size: None,
            invalid: false,
            disabled: false,
            readonly: false,
            leading: None,
            quiet: false,
            group: None,
            variant: None,
            mono: None,
            flush: false,
            cell: None,
            segment: None,
            numeric: false,
        }
    }

    /// Blocks focus and editing and dims the field, as the web's `disabled`.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Keeps the value focusable, selectable and copyable but rejects edits, as the web's `readonly`.
    pub fn readonly(mut self, readonly: bool) -> Self {
        self.readonly = readonly;
        self
    }

    /// Draws a muted glyph before the text.
    pub fn leading(mut self, icon: Icon) -> Self {
        self.leading = Some(icon);
        self
    }

    /// Drops the box, so the field reads as a line of the panel that holds it.
    pub fn quiet(mut self) -> Self {
        self.quiet = true;
        self
    }

    /// Sets the emphasis: `Outline` (default) or the quiet `Filled`.
    pub fn variant(mut self, variant: InputVariant) -> Self {
        self.variant = Some(variant);
        self
    }

    /// Sets the size: `Xs`, `Sm`, `Md` or `Lg`. A `ControlSize` converts; unset follows the region's control size.
    pub fn size(mut self, size: impl Into<InputSize>) -> Self {
        self.size = Some(size.into());
        self
    }

    /// Writes the text in the Code role's family, for a URL, a key or a query. The size
    /// keeps its height, inset and text size. In an InputGroup, unset follows the group.
    pub fn mono(mut self, mono: bool) -> Self {
        self.mono = Some(mono);
        self
    }

    /// Drops the inline inset, the edge and the ground at rest, so the text starts on its
    /// column (an editable pane title), as the web's `flush`. The hairline edge sits outside
    /// the column, and the focus ring and its edge show with focus.
    pub fn flush(mut self, flush: bool) -> Self {
        self.flush = flush;
        self
    }

    /// Takes the group's `mono` unless the caller named one.
    pub(crate) fn default_mono(mut self, mono: bool) -> Self {
        self.mono.get_or_insert(mono);
        self
    }

    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Draws the Input as one segment of a date or a time: `width` wide, no inline
    /// inset, its digits centred and tabular, as the web's segment recipe.
    pub(crate) fn segment(mut self, width: gpui_kit::Pixels) -> Self {
        self.segment = Some(width);
        self
    }

    /// Sets digits in tabular figures, as the web's `numeric` utility, for a
    /// number that is read column by column, such as a phone number.
    pub(crate) fn numeric(mut self, numeric: bool) -> Self {
        self.numeric = numeric;
        self
    }

    /// Takes `size` unless the caller named one.
    pub(crate) fn default_size(mut self, size: InputSize) -> Self {
        self.size.get_or_insert(size);
        self
    }

    /// Draws the Input as a table cell's field: the cell slot's resting fill and edge
    /// over the variant's, and the subtle control edge while `hovered`. The kit's
    /// Input has no hover style, so the table tracks the pointer and says so here.
    pub(crate) fn cell(mut self, slot: SpecSlot, hovered: bool) -> Self {
        self.cell = Some((slot, hovered));
        self
    }

    /// Draws the Input as an InputGroup's field: the group's slot, joined to its neighbours.
    pub(crate) fn group_part(mut self, slot: SpecSlot, join: Join) -> Self {
        self.group = Some((slot, join));
        self
    }
}

impl RenderOnce for Input {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let size = self.size.unwrap_or_else(|| a.control_size().into());
        let variant = self.variant.unwrap_or(if a.quiet_defaults() { InputVariant::Filled } else { InputVariant::Outline });
        // The Spec owns the row, the edge, the radius and the size's height
        // floor and inline inset, the same as the web recipe.
        let flush = if self.flush { input_spec::Flush::True } else { input_spec::Flush::False };
        let slots = input_spec::resolve(input_spec::Props { size, variant, flush });
        let filled = variant == InputVariant::Filled;
        let height = field_height(a, size);
        let border = if self.invalid {
            a.palette().danger
        } else if filled {
            // The subtle control edge at rest; the focus ring brings back the
            // bright one. (The kit's Input has no hover style to restore it.)
            a.workspace_colors().edge_subtle()
        } else {
            a.workspace_colors().edge
        };
        let input = KitInput::new(&self.state)
            .id(self.id)
            .aria_label(self.label)
            .with_size(Size::Size(height))
            .disabled(self.disabled)
            .readonly(self.readonly);
        let input = slots
            .root
            .apply_styled(input, a)
            .py_0()
            // The web's pixel for the line when the field and the line differ by
            // an odd number of pixels, as Select's value (`centred_line_inset`).
            .pt(a.centred_line_inset(height, a.field_role()))
            .type_role(a, a.field_role())
            // The Code role's family, at the field's own size, as the web's `font-code`.
            .font_family(if self.mono == Some(true) { a.mono_family() } else { a.sans_family() })
            .bg(if self.quiet || self.flush {
                transparent_black()
            } else if filled {
                super::feedback::colors(a, super::Tone::Neutral).surface.gpui()
            } else {
                a.palette().canvas.gpui()
            })
            .border_color(if (self.quiet || self.flush) && !self.invalid { transparent_black() } else { border.gpui() })
            // The kit's focus style draws a 1px edge, so a flush field keeps a transparent
            // one at rest (focus moves nothing) and pulls it outside the column.
            .when(self.flush, |input| input.mx(px(-1.)))
            .when_some(self.segment, |input, width| {
                input
                    .w(width)
                    .px_0()
                    .text_align(gpui_kit::TextAlign::Center)
                    .font_features(crate::tabular_figures())
            })
            .when_some(self.cell.filter(|_| !self.invalid), |input, (slot, hovered)| {
                slot.apply_styled(input, a)
                    .when(hovered, |input| input.border_color(a.workspace_colors().edge_subtle().gpui()))
            })
            .when(self.numeric, |input| input.font_features(crate::tabular_figures()))
            .when(self.disabled, |input| input.opacity(0.5))
            .when_some(self.leading, |input, icon| {
                input.prefix(
                    div()
                        .flex_none()
                        .text_color(a.palette().muted.gpui())
                        .child(icon.with_size(a.spatial().icon_size_sm())),
                )
            });
        let input = match self.group {
            Some((slot, join)) => join.apply(slot.apply_styled(input, a)),
            None => input,
        };
        Styled::h(input, height)
    }
}

/// Multi-line text field on the shared Textarea Spec: the edge, the radius, the
/// inline and block insets and the lg control height floor, as on the web.
///
/// The caller owns the multi-line `TextareaState`, which holds what was typed. `value` writes a
/// caller's value into it when the two differ, and `on_change` hears every edit,
/// as the web's `value` and `onvaluechange`.
#[derive(IntoElement)]
pub struct Textarea {
    appearance: Appearance,
    id: ElementId,
    state: Entity<TextareaState>,
    label: SharedString,
    rows: usize,
    invalid: bool,
    disabled: bool,
    value: Option<SharedString>,
    on_change: Option<TextHandler>,
}

type TextHandler = Rc<dyn Fn(&str, &mut Window, &mut App)>;

/// What a Textarea keeps across frames: the subscription on its state, the
/// handler from the latest frame that it calls, the caller's value as last seen,
/// and a value just written into the state, whose change event is not an edit.
struct TextareaSync {
    handler: Rc<RefCell<Option<TextHandler>>>,
    written: Rc<RefCell<Option<SharedString>>>,
    seen: Option<SharedString>,
    _subscription: gpui_kit::Subscription,
}

impl Textarea {
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        state: &Entity<TextareaState>,
        label: impl Into<SharedString>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            state: state.clone(),
            label: label.into(),
            // A native <textarea> without `rows` shows two, which is the web's.
            rows: 2,
            invalid: false,
            disabled: false,
            value: None,
            on_change: None,
        }
    }

    pub fn rows(mut self, rows: usize) -> Self {
        self.rows = rows.max(2);
        self
    }

    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The text to show; written into the state only when it differs, so the
    /// caret stays where it is while the caller echoes each edit back.
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Called with the whole text after every edit.
    pub fn on_change(mut self, handler: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Textarea {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        // One record per field across frames: the handler from the latest frame, the
        // caller's value as last seen, and a value just written into the state.
        let state = self.state.clone();
        let sync = window.use_keyed_state((self.id.clone(), "textarea-sync"), cx, move |window, cx| {
            let handler: Rc<RefCell<Option<TextHandler>>> = Rc::default();
            let written: Rc<RefCell<Option<SharedString>>> = Rc::default();
            let (heard, skip) = (handler.clone(), written.clone());
            let subscription = cx.subscribe_in(&state, window, move |_, input, event, window, cx| {
                if !matches!(event, InputEvent::Change) {
                    return;
                }
                let text = input.read(cx).value();
                // A value the caller writes is not an edit: the web's `onvaluechange`
                // hears only the user.
                if skip.borrow_mut().take().is_some_and(|written| written == text) {
                    return;
                }
                let handler = heard.borrow().clone();
                if let Some(handler) = handler {
                    handler(text.as_ref(), window, cx);
                }
            });
            TextareaSync { handler, written, seen: None, _subscription: subscription }
        });
        *sync.read(cx).handler.borrow_mut() = self.on_change;
        // The caller's value is written only when it changes, never because the
        // field ran ahead of it: a frame may draw between an edit and the caller's
        // echo of it, and rewriting the stale value would move the caret. Written
        // after the frame, and only when the field still differs.
        if let Some(value) = self.value.filter(|value| sync.read(cx).seen.as_ref() != Some(value)) {
            sync.update(cx, |sync, _| sync.seen = Some(value.clone()));
            let (state, written) = (self.state.clone(), sync.read(cx).written.clone());
            window.defer(cx, move |window, cx| {
                state.update(cx, |input, cx| {
                    if input.value() != value.as_ref() {
                        *written.borrow_mut() = Some(value.clone());
                        input.set_value(value, window, cx);
                    }
                });
            });
        }
        let slots = textarea_spec::resolve(textarea_spec::Props {});
        let line_h = a.text_line_height(a.field_role());
        // Border-box, as the web's: the rows, the Spec's block inset (sm) each side
        // and the field's 1px edge each side, so the last row is not clipped by the
        // edge. The Spec's lg control floor (`min_h`) holds it when that is less.
        let height = line_h * (self.rows as f32) + a.spatial().inset_sm() * 2. + px(2.);
        let border = if self.invalid {
            a.palette().danger
        } else {
            a.workspace_colors().edge
        };
        // The kit pads a multi-line editor inside its frame by a fixed size step;
        // `XSmall` is the least (4px inline, none on the block), and the frame
        // takes the rest of the Spec's inline inset, so the text starts where
        // the web's does at every Density.
        let editor = Size::XSmall;
        let input = KitTextarea::new(&self.state)
            .with_size(editor)
            .aria_label(self.label)
            .disabled(self.disabled);
        let input = slots
            .root
            .apply_styled(input, a)
            .px(slots.root.resolve_padding_x(a) - editor.input_px())
            .font_family(a.sans_family())
            .type_role(a, a.field_role())
            .bg(a.palette().canvas.gpui())
            .border_color(border.gpui())
            .when(self.disabled, |input| input.opacity(0.5));
        input.h(height)
    }
}

/// Editing scope for `Form` (`Field` per-field inline edit or `Form` batch edit).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum FormEditMode {
    #[default]
    Field,
    Form,
}

/// Alignment for the built-in `Form` batch-editing action bar.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum FormActionsAlign {
    Start,
    #[default]
    End,
}

/// Maximum readable width for fields inside a `Form` while keeping the action bar full-width.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum FormMeasure {
    #[default]
    Full,
    Prose,
    Content,
}

/// Vertical form container spacing rows at `layout_gap_md`.
#[derive(IntoElement)]
pub struct Form {
    appearance: Appearance,
    id: Option<ElementId>,
    edit_mode: Option<FormEditMode>,
    editing: bool,
    show_actions: bool,
    actions_align: FormActionsAlign,
    measure: FormMeasure,
    dividers: bool,
    on_edit: Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>>,
    on_save: Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>>,
    on_cancel: Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>>,
    children: crate::Children,
}

impl Form {
    /// Build fields under the form context even when the parent is a sidebar.
    pub fn fields<E: IntoElement>(self, build: impl FnOnce(&Appearance) -> E) -> Self {
        let fields = build(&self.appearance);
        self.child(fields)
    }

    pub fn new(appearance: &Appearance) -> Self {
        Self {
            appearance: appearance.form_controls(),
            id: None,
            edit_mode: None,
            editing: false,
            show_actions: true,
            actions_align: FormActionsAlign::End,
            measure: FormMeasure::Full,
            dividers: false,
            on_edit: None,
            on_save: None,
            on_cancel: None,
            children: crate::Children::new(),
        }
    }

    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn edit_mode(mut self, mode: FormEditMode) -> Self {
        self.edit_mode = Some(mode);
        self
    }

    pub fn editing(mut self, editing: bool) -> Self {
        self.editing = editing;
        self
    }

    pub fn show_actions(mut self, show: bool) -> Self {
        self.show_actions = show;
        self
    }

    pub fn actions_align(mut self, align: FormActionsAlign) -> Self {
        self.actions_align = align;
        self
    }

    pub fn measure(mut self, measure: FormMeasure) -> Self {
        self.measure = measure;
        self
    }

    pub fn dividers(mut self, dividers: bool) -> Self {
        self.dividers = dividers;
        self
    }

    pub fn on_edit(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_edit = Some(Rc::new(handler));
        self
    }

    pub fn on_save(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_save = Some(Rc::new(handler));
        self
    }

    pub fn on_cancel(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_cancel = Some(Rc::new(handler));
        self
    }
}

impl ParentElement for Form {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Form {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let s = a.spatial();
        let dividers = self.dividers;
        // The web divides the rows with the muted rule.
        let border_color = a.palette().border_muted().gpui();
        let row_pad = s.inset_md();
        let total = self.children.len();
        let rendered_children: crate::Children = if dividers {
            self.children
                .into_iter()
                .enumerate()
                .map(|(idx, child)| {
                    let mut row = div().w_full().min_w_0().child(child);
                    if idx > 0 {
                        row = row.border_t_1().border_color(border_color).pt(row_pad);
                    }
                    if idx + 1 < total {
                        row = row.pb(row_pad);
                    }
                    row.into_any_element()
                })
                .collect()
        } else {
            self.children
        };

        let field_gap = if dividers { px(0.0) } else { s.layout_gap_md() };
        let mut form = div()
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(s.layout_gap_md());

        form = match self.measure {
            FormMeasure::Full => form.child(
                div()
                    .w_full()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(field_gap)
                    .children(rendered_children),
            ),
            FormMeasure::Prose => form.child(
                div()
                    .w_full()
                    .max_w(px(624.0))
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(field_gap)
                    .children(rendered_children),
            ),
            FormMeasure::Content => form.child(
                div()
                    .w_full()
                    .max_w(px(768.0))
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(field_gap)
                    .children(rendered_children),
            ),
        };

        if self.edit_mode == Some(FormEditMode::Form) && self.show_actions {
            let base_id = self.id.clone().unwrap_or_else(|| ElementId::Name("form".into()));
            let mut bar = div()
                .w_full()
                .flex()
                .flex_row()
                .items_center()
                .gap(s.gap_sm())
                .px(s.inset_md())
                .py(s.inset_sm())
                .rounded(a.radius())
                .bg(a.palette().sunken.gpui())
                .border_1()
                .border_color(a.palette().border_muted().gpui());
            bar = match self.actions_align {
                FormActionsAlign::Start => bar.justify_start(),
                FormActionsAlign::End => bar.justify_end(),
            };
            if self.editing {
                let mut cancel = Button::new(a, (base_id.clone(), "cancel"), "Cancel")
                    .variant(ButtonVariant::Ghost)
                    .size(ControlSize::Md);
                if let Some(handler) = self.on_cancel {
                    cancel = cancel.on_click(move |ev, win, cx| handler(ev, win, cx));
                }
                let mut save = Button::new(a, (base_id, "save"), "Save changes")
                    .variant(ButtonVariant::Primary)
                    .size(ControlSize::Md);
                if let Some(handler) = self.on_save {
                    save = save.on_click(move |ev, win, cx| handler(ev, win, cx));
                }
                bar = bar.child(cancel).child(save);
            } else {
                let mut edit = Button::new(a, (base_id, "edit"), "Edit")
                    .icon(Icon::default().path("reddb/icons/pencil.svg"))
                    .variant(ButtonVariant::Secondary)
                    .size(ControlSize::Md);
                if let Some(handler) = self.on_edit {
                    edit = edit.on_click(move |ev, win, cx| handler(ev, win, cx));
                }
                bar = bar.child(edit);
            }
            form = form.child(bar);
        }

        if let Some(id) = self.id {
            form.id(id).test_support().role(Role::Form).into_any_element()
        } else {
            form.into_any_element()
        }
    }
}

/// Presentation style for `InlineEdit` (compact `Text`, `Input`, or click-to-edit closed `Field`).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum InlineEditPresentation {
    #[default]
    Text,
    Input,
    Field,
}

/// Arrangement of label/description vs value for `InlineEdit`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum InlineEditLayout {
    #[default]
    Stacked,
    Row,
}

type EditHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Confirmation button style while editing (`Text` Save/Cancel or compact `Icons` ✓/×/🗑).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum InlineEditActionStyle {
    #[default]
    Text,
    Icons,
}

/// Read-only committed value with explicit Edit mode toggle or click-to-edit closed field (DESIGN.md "Saved and editable values").
#[derive(IntoElement)]
pub struct InlineEdit {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    description: Option<SharedString>,
    value: SharedString,
    empty_label: Option<SharedString>,
    suffix: Option<SharedString>,
    presentation: InlineEditPresentation,
    layout: InlineEditLayout,
    action_style: InlineEditActionStyle,
    clearable: bool,
    editing: bool,
    on_edit: Option<EditHandler>,
    on_save: Option<EditHandler>,
    on_cancel: Option<EditHandler>,
    on_clear: Option<EditHandler>,
    editor: Option<AnyElement>,
}

impl InlineEdit {
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        value: impl Into<SharedString>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            description: None,
            value: value.into(),
            empty_label: None,
            suffix: None,
            presentation: InlineEditPresentation::Text,
            layout: InlineEditLayout::Stacked,
            action_style: InlineEditActionStyle::Text,
            clearable: false,
            editing: false,
            on_edit: None,
            on_save: None,
            on_cancel: None,
            on_clear: None,
            editor: None,
        }
    }

    pub fn action_style(mut self, style: InlineEditActionStyle) -> Self {
        self.action_style = style;
        self
    }

    pub fn clearable(mut self, clearable: bool) -> Self {
        self.clearable = clearable;
        self
    }

    pub fn on_clear(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_clear = Some(Rc::new(handler));
        self
    }

    pub fn presentation(mut self, presentation: InlineEditPresentation) -> Self {
        self.presentation = presentation;
        self
    }

    pub fn layout(mut self, layout: InlineEditLayout) -> Self {
        self.layout = layout;
        self
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn suffix(mut self, suffix: impl Into<SharedString>) -> Self {
        self.suffix = Some(suffix.into());
        self
    }

    pub fn empty_label(mut self, label: impl Into<SharedString>) -> Self {
        self.empty_label = Some(label.into());
        self
    }

    pub fn editing(mut self, editing: bool) -> Self {
        self.editing = editing;
        self
    }

    pub fn editor(mut self, editor: impl IntoElement) -> Self {
        self.editor = Some(editor.into_any_element());
        self
    }

    pub fn on_edit(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_edit = Some(Rc::new(handler));
        self
    }

    pub fn on_save(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_save = Some(Rc::new(handler));
        self
    }

    pub fn on_cancel(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_cancel = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for InlineEdit {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let s = a.spatial();
        let palette = a.palette();
        // The field trigger's edge, empty or hovered, is the web's muted rule.
        let border_color = palette.border_muted().gpui();
        let hover_bg = palette.hover.gpui();
        let muted_fg = palette.muted.gpui();
        let control = if self.editing {
            let mut row = div()
                .w_full()
                .min_w_0()
                .flex()
                .flex_row()
                .items_center()
                .gap(s.gap_sm());
            if let Some(editor) = self.editor {
                row = row.child(div().flex_1().min_w_0().child(editor));
            }
            let action = |part: &'static str, label: &'static str, glyph: &'static str, handler: Option<EditHandler>| {
                let primary = part == "save";
                let extent = s.control_height_sm().max(s.target_min());
                let mut button = ActionButton::new((self.id.clone(), part))
                    .accessibility_label(format!("{} {}", label, self.label))
                    .with_size(Size::Size(extent))
                    .h(extent)
                    .rounded(a.radius())
                    .disabled(handler.is_none());
                button = if primary {
                    button.primary().bg(palette.primary.gpui()).text_color(palette.on_primary.gpui())
                } else {
                    button.ghost().text_color(palette.ink.gpui())
                };
                button = if self.action_style == InlineEditActionStyle::Icons {
                    button.w(extent).px_0().child(
                        Icon::default().path(glyph).with_size(s.icon_size_sm()),
                    )
                } else {
                    button.px(s.inset_sm()).child(label)
                };
                if let Some(handler) = handler {
                    button = button.on_click(move |ev, win, cx| handler(ev, win, cx));
                }
                button
            };
            row = row
                .child(action("save", "Save", "reddb/icons/check.svg", self.on_save))
                .child(action("cancel", "Cancel", "reddb/icons/x.svg", self.on_cancel));
            if self.clearable {
                row = row.child(action("clear", "Clear", "reddb/icons/trash.svg", self.on_clear));
            }
            row
        } else if self.presentation == InlineEditPresentation::Field {
            let has_edit = self.on_edit.is_some();
            let is_empty = self.value.trim().is_empty();
            let display_text = if is_empty {
                self.empty_label.unwrap_or_else(|| "Not set".into())
            } else {
                self.value
            };
            let accessible = format!("{}\n{}", self.label, display_text);
            let mut trigger = div()
                .w_full()
                .min_w_0()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(s.gap_md())
                .py(s.gap_sm())
                .rounded(a.radius())
                .border_1()
                .border_color(if is_empty && has_edit {
                    border_color
                } else {
                    gpui_kit::transparent_black()
                });
            if is_empty && has_edit {
                trigger = trigger.px(s.inset_sm());
            }
            let mut value_row = div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_row()
                .items_center()
                .gap(s.gap_sm())
                .child(if is_empty {
                    div()
                        .type_role(a, TextRole::Caption)
                        .text_color(muted_fg)
                        .child(display_text)
                        .into_any_element()
                } else {
                    Text::new(a, display_text).into_any_element()
                });
            if !is_empty {
                if let Some(suffix) = self.suffix {
                    value_row = value_row.child(
                        div()
                            .type_role(a, TextRole::Caption)
                            .text_color(muted_fg)
                            .child(suffix),
                    );
                }
            }
            trigger = trigger.child(value_row);
            if has_edit {
                trigger = trigger.child(
                    Icon::default()
                        .path("reddb/icons/pencil.svg")
                        .with_size(s.icon_size_sm())
                        .text_color(muted_fg),
                );
            }
            let content = if let Some(handler) = self.on_edit {
                let focus = a.workspace_colors().focus.gpui();
                gpui_kit::base::Button::new((self.id.clone(), "trigger"))
                    .accessibility_label(accessible)
                    .w_full()
                    .min_w_0()
                    .min_h(a.control_height(None))
                    .rounded(a.radius())
                    .border_1()
                    .border_color(gpui_kit::transparent_black())
                    .cursor_pointer()
                    .hover(move |style| style.bg(hover_bg).border_color(border_color))
                    .focus_visible(move |style| style.border_color(focus))
                    .on_click(move |ev, win, cx| handler(ev, win, cx))
                    .child(trigger)
                    .into_any_element()
            } else {
                trigger.into_any_element()
            };
            div().w_full().min_w_0().child(content)
        } else {
            let mut edit = Button::new(a, (self.id.clone(), "edit"), "Edit")
                .variant(ButtonVariant::Ghost)
                .size(ControlSize::Sm);
            if let Some(handler) = self.on_edit {
                edit = edit.on_click(move |ev, win, cx| handler(ev, win, cx));
            }
            div()
                .w_full()
                .min_w_0()
                .flex()
                .flex_row()
                .items_center()
                .gap(s.gap_sm())
                .child(div().flex_1().min_w_0().child(Text::new(a, self.value)))
                .child(edit)
        };

        let mut root = div()
            .id(self.id)
            .test_support()
            .role(Role::Group)
            .aria_label(self.label.clone())
            .w_full()
            .min_w_0()
            .flex();

        if self.layout == InlineEditLayout::Row {
            let mut meta = div()
                .w(px(220.0))
                .flex_shrink_0()
                .flex()
                .flex_col()
                .gap(s.gap_sm())
                .child(
                    div()
                        .type_role(a, TextRole::Body)
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(palette.ink.gpui())
                        .child(self.label),
                );
            if let Some(desc) = self.description {
                meta = meta.child(
                    div()
                        .type_role(a, TextRole::Caption)
                        .text_color(muted_fg)
                        .child(desc),
                );
            }
            root = root
                .flex_row()
                .items_start()
                .gap(s.gap_lg())
                .child(meta)
                .child(div().flex_1().min_w_0().child(control));
        } else {
            let mut stacked = root.flex_col().gap(s.gap_sm()).child(
                div()
                    .type_role(a, TextRole::Caption)
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(muted_fg)
                    .child(self.label),
            );
            if let Some(desc) = self.description {
                stacked = stacked.child(
                    div()
                        .type_role(a, TextRole::Caption)
                        .text_color(muted_fg)
                        .child(desc),
                );
            }
            root = stacked.child(control);
        }
        root
    }
}

/// Why a SecretValue hid its value, as the web's `SecretHideReason`: the Hide
/// action, the exposure lifetime running out, the value becoming unavailable
/// (pending, an error, no value, no longer revealable), or the value changing
/// while it showed. `Visibility` is the web's page-hidden reason; GPUI does not
/// report it yet.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SecretHideReason {
    Control,
    Timeout,
    Unavailable,
    ValueChange,
    Visibility,
}

type RevealedChange = Rc<dyn Fn(bool, SecretHideReason, &mut Window, &mut App)>;

/// A sensitive value, masked until the application reveals it, as the web's
/// SecretValue: its label over the value in the code role, "••••••••" while
/// hidden whatever the secret's length, and a Reveal / Hide action when the value
/// is revealable. A reveal lasts [`SecretValue::hide_after`] (30 s by default) and
/// ends early when the value changes or becomes unavailable. A presentation, not an
/// authorization boundary: pass the plaintext only after the application has
/// retrieved it, and drop it when told the value hid.
#[derive(IntoElement)]
pub struct SecretValue {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    value: Option<SharedString>,
    revealable: bool,
    revealed: bool,
    pending: bool,
    error: Option<SharedString>,
    hide_after: std::time::Duration,
    hidden_label: SharedString,
    reveal_label: SharedString,
    hide_label: SharedString,
    on_revealed_change: Option<RevealedChange>,
}

impl SecretValue {
    /// A masked value named `label`, as the web's required `label`.
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            value: None,
            revealable: false,
            revealed: false,
            pending: false,
            error: None,
            hide_after: std::time::Duration::from_secs(30),
            hidden_label: "Hidden value".into(),
            reveal_label: "Reveal".into(),
            hide_label: "Hide".into(),
            on_revealed_change: None,
        }
    }

    /// The plaintext, only once the application has retrieved it; leave it unset while masked.
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Offers the Reveal action (with [`SecretValue::on_revealed_change`]). Off by
    /// default; it never checks authorization itself.
    pub fn revealable(mut self, revealable: bool) -> Self {
        self.revealable = revealable;
        self
    }

    /// The application approves showing the value. Off by default.
    pub fn revealed(mut self, revealed: bool) -> Self {
        self.revealed = revealed;
        self
    }

    /// The application is retrieving the value: the action shows its loading state.
    pub fn pending(mut self, pending: bool) -> Self {
        self.pending = pending;
        self
    }

    /// A caller-safe retrieval error, announced as an alert under the value.
    pub fn error(mut self, error: impl Into<SharedString>) -> Self {
        self.error = Some(error.into());
        self
    }

    /// How long a reveal lasts before the value hides again; zero never hides it.
    pub fn hide_after(mut self, lifetime: std::time::Duration) -> Self {
        self.hide_after = lifetime;
        self
    }

    /// What assistive tech reads for the masked value. "Hidden value" by default.
    pub fn hidden_label(mut self, label: impl Into<SharedString>) -> Self {
        self.hidden_label = label.into();
        self
    }

    /// The reveal action's word. "Reveal" by default.
    pub fn reveal_label(mut self, label: impl Into<SharedString>) -> Self {
        self.reveal_label = label.into();
        self
    }

    /// The hide action's word. "Hide" by default.
    pub fn hide_label(mut self, label: impl Into<SharedString>) -> Self {
        self.hide_label = label.into();
        self
    }

    /// Asked to reveal (`true`, from the Reveal action) or told the value hid
    /// (`false`, with the reason); drop the plaintext when it hides.
    pub fn on_revealed_change(
        mut self,
        handler: impl Fn(bool, SecretHideReason, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_revealed_change = Some(Rc::new(handler));
        self
    }
}

/// The web's `createSecretExposure`, kept across frames: whether the value shows,
/// whether a hide holds until the caller stops asking to reveal, and the lifetime's timer.
#[derive(Default)]
struct SecretExposure {
    visible: bool,
    blocked: bool,
    observed: bool,
    previous: Option<SharedString>,
    timer: Option<gpui_kit::Task<()>>,
}

impl SecretExposure {
    /// Hides, holding the value hidden until the caller stops asking to reveal it.
    /// Reports whether the caller is told: it was showing, or the action asked.
    fn hide(&mut self, reason: SecretHideReason) -> bool {
        self.blocked = true;
        let was = std::mem::replace(&mut self.visible, false);
        was || reason == SecretHideReason::Control
    }

    /// One frame's reading of the caller's state. Returns a hide to report, and
    /// whether a reveal begins (so its lifetime starts).
    fn sync(&mut self, revealed: bool, eligible: bool, value: &Option<SharedString>) -> (Option<SecretHideReason>, bool) {
        if !revealed {
            self.blocked = false;
        }
        if self.visible && self.previous != *value {
            self.timer = None;
            let told = self.hide(SecretHideReason::ValueChange);
            self.previous = value.clone();
            return (told.then_some(SecretHideReason::ValueChange), false);
        }
        let next = eligible && !self.blocked;
        if self.visible && !next {
            self.timer = None;
            let told = self.hide(SecretHideReason::Unavailable);
            self.previous = value.clone();
            self.observed = revealed;
            return (told.then_some(SecretHideReason::Unavailable), false);
        }
        if revealed && !self.observed {
            self.blocked = false;
        }
        self.observed = revealed;
        let begins = next && !self.visible;
        self.visible = next;
        self.previous = value.clone();
        (None, begins)
    }
}

impl RenderOnce for SecretValue {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let s = a.spatial();
        // The web's `secretIsVisible`.
        let eligible =
            self.revealable && self.revealed && !self.pending && self.error.is_none() && self.value.is_some();
        let exposure = window.use_keyed_state((self.id.clone(), "exposure"), cx, |_, _| SecretExposure::default());
        let (hidden, begins) = exposure.update(cx, |e, _| e.sync(self.revealed, eligible, &self.value));
        let report = self.on_revealed_change.clone();
        if let (Some(reason), Some(report)) = (hidden, report.clone()) {
            // After this frame: the caller's own state may be what is drawing.
            window.defer(cx, move |window, cx| report(false, reason, window, cx));
        }
        if begins && !self.hide_after.is_zero() {
            let (lifetime, state, report) = (self.hide_after, exposure.clone(), report.clone());
            let timer = window.spawn(cx, async move |cx| {
                cx.background_executor().timer(lifetime).await;
                cx.update(|window, cx| {
                    let told = state.update(cx, |e, cx| {
                        let told = e.hide(SecretHideReason::Timeout);
                        cx.notify();
                        told
                    });
                    if let (true, Some(report)) = (told, report) {
                        report(false, SecretHideReason::Timeout, window, cx);
                    }
                })
                .ok();
            });
            exposure.update(cx, |e, _| e.timer = Some(timer));
        }
        let visible = exposure.read(cx).visible;

        let code = a.text_family(TextRole::Code);
        let reading = if visible {
            a.text(TextRole::Code)
                .font_family(code.clone())
                .child(self.value.clone().unwrap_or_default())
                .into_any_element()
        } else {
            // The same mask whatever the secret's length; assistive tech reads the hidden label.
            a.text(TextRole::Code)
                .id((self.id.clone(), "masked"))
                .test_support()
                .role(Role::Label)
                .aria_label(self.hidden_label.clone())
                .font_family(code.clone())
                .child("••••••••")
                .into_any_element()
        };
        // The web's `basis-[min(100%,16ch)]`: the value keeps 16ch of the code face
        // before the action wraps onto its own line.
        let text = window.text_system();
        let ch = text
            .advance(text.resolve_font(&gpui_kit::font(code)), a.text_size(TextRole::Code), '0')
            .map_or(px(8.), |advance| advance.width);
        let value = div().min_w_0().max_w_full().flex_grow(1.).flex_basis(ch * 16.).child(reading);

        let action = (self.revealable && report.is_some()).then(|| {
            let word = if visible { self.hide_label.clone() } else { self.reveal_label.clone() };
            let (state, report, pending) = (exposure.clone(), report.clone(), self.pending);
            Button::new(a, (self.id.clone(), "toggle"), word.clone())
                .accessible_label(format!("{word} {}", self.label))
                .variant(ButtonVariant::Ghost)
                .size(ControlSize::Sm)
                .loading(self.pending)
                .on_click(move |_, window, cx| {
                    let Some(report) = &report else { return };
                    if visible {
                        state.update(cx, |e, cx| {
                            e.timer = None;
                            e.hide(SecretHideReason::Control);
                            cx.notify();
                        });
                        report(false, SecretHideReason::Control, window, cx);
                    } else if !pending {
                        report(true, SecretHideReason::Control, window, cx);
                    }
                })
        });

        let danger = feedback::colors(a, Tone::Danger).foreground.gpui();
        div()
            .id(self.id.clone())
            .test_support()
            .role(Role::Group)
            .aria_label(self.label.clone())
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(s.gap_sm())
            .text_color(a.palette().ink.gpui())
            .child(
                a.text(TextRole::Caption)
                    .font_family(a.text_family(TextRole::Caption))
                    .font_weight(FontWeight::MEDIUM)
                    .child(self.label),
            )
            .child(
                div()
                    .min_w_0()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .gap(s.gap_sm())
                    .child(value)
                    .children(action),
            )
            .children(self.error.map(|error| {
                a.text(TextRole::Caption)
                    .id((self.id, "error"))
                    .test_support()
                    .role(Role::Alert)
                    .aria_label(error.clone())
                    .font_family(a.text_family(TextRole::Caption))
                    .text_color(danger)
                    .child(error)
            }))
    }
}

/// Accessible file selection control listing chosen files.
#[derive(IntoElement)]
pub struct FileInput {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    files: Vec<SharedString>,
    on_pick: Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>>,
}

impl FileInput {
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            files: Vec::new(),
            on_pick: None,
        }
    }

    pub fn files(mut self, files: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.files = files.into_iter().map(Into::into).collect();
        self
    }

    pub fn on_pick(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_pick = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for FileInput {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let s = a.spatial();
        let mut pick = Button::new(a, (self.id.clone(), "pick"), self.label)
            .variant(ButtonVariant::Secondary);
        if let Some(handler) = self.on_pick {
            pick = pick.on_click(move |ev, win, cx| handler(ev, win, cx));
        }
        let summary: SharedString = if self.files.is_empty() {
            "No file selected".into()
        } else {
            self.files
                .iter()
                .map(SharedString::as_str)
                .collect::<Vec<_>>()
                .join(", ")
                .into()
        };
        div()
            .id(self.id)
            .test_support()
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(s.gap_sm())
            .child(
                div()
                    .w_full()
                    .min_w_0()
                    .p(s.inset_sm())
                    .rounded(a.radius())
                    .border_1()
                    .border_color(a.workspace_colors().edge.gpui())
                    .flex()
                    .child(pick),
            )
            // The chosen files read on their own line, as on the web.
            .child(Text::new(a, summary).muted(true))
    }
}

/// Segmented N-character one-time verification code input display.
#[derive(IntoElement)]
pub struct OneTimeCodeInput {
    appearance: Appearance,
    id: ElementId,
    length: usize,
    value: SharedString,
    label: Option<SharedString>,
}

impl OneTimeCodeInput {
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>, length: usize) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            length: length.clamp(4, 12),
            value: SharedString::default(),
            label: None,
        }
    }

    /// The visible name of the code's cells, a legend over them as the web's `label`.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = value.into();
        self
    }
}

impl RenderOnce for OneTimeCodeInput {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let s = a.spatial();
        let chars: Vec<char> = self.value.chars().collect();
        let mut row = div()
            .id(self.id.clone())
            .test_support()
            .when(self.label.is_none(), |row| row.role(Role::Group))
            .flex()
            .flex_row()
            .items_center()
            .gap(s.gap_sm());
        for i in 0..self.length {
            let ch = chars.get(i).map(|c| c.to_string()).unwrap_or_default();
            row = row.child(
                div()
                    .w(s.control_height_md())
                    .h(s.control_height_md())
                    .rounded(a.radius())
                    .border_1()
                    .border_color(a.workspace_colors().edge.gpui())
                    .bg(a.palette().canvas.gpui())
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(Text::new(a, ch).role(TextRole::Code).medium(true)),
            );
        }
        match self.label {
            Some(label) => Fieldset::new(a, (self.id, "fieldset"), label)
                .controls(move |_| [row])
                .into_any_element(),
            None => row.into_any_element(),
        }
    }
}

/// A civil date entered in three segments, as the web's DateField: a four-digit
/// year, then the month and the day, each its own field. Typing keeps digits, moves
/// on once a segment is full, and the arrows move between segments.
/// [`DateField::on_change`] hears each complete possible date, and `None` while the
/// segments make none. The date passed in shows when it changes, so a caller can set
/// it or keep passing the same one while the user edits.
#[derive(IntoElement)]
pub struct DateField {
    appearance: Appearance,
    id: ElementId,
    value: Option<Date>,
    label: Option<SharedString>,
    help: Option<SharedString>,
    error: Option<SharedString>,
    required: Option<SharedString>,
    disabled: bool,
    on_change: Option<Rc<dyn Fn(Option<Date>, &mut Window, &mut App)>>,
}

impl DateField {
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>, value: Option<Date>) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            value,
            label: None,
            help: None,
            error: None,
            required: None,
            disabled: false,
            on_change: None,
        }
    }

    /// The visible label over the segments, as the web's `label`; each segment is
    /// named by it and its part ("Date, year").
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Supporting text under the segments, as the web's `help`.
    pub fn help(mut self, help: impl Into<SharedString>) -> Self {
        self.help = Some(help.into());
        self
    }

    /// The current validation error, marking every segment invalid, as the web's `error`.
    pub fn error(mut self, error: impl Into<SharedString>) -> Self {
        self.error = Some(error.into());
        self
    }

    /// Marks the field required, with the announcement the Field reads, as the web's `required`.
    pub fn required(mut self, announcement: impl Into<SharedString>) -> Self {
        self.required = Some(announcement.into());
        self
    }

    /// Disables every segment, as the web's `disabled`.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Hears each complete possible date, and `None` while the segments make none,
    /// as the web's `onValueChange`.
    pub fn on_change(mut self, handler: impl Fn(Option<Date>, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for DateField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let value = self
            .value
            .map(|d| format!("{:04}-{:02}-{:02}", d.year(), d.month(), d.day()))
            .unwrap_or_default();
        super::segment_field::SegmentField {
            appearance: self.appearance,
            id: self.id,
            label: self.label,
            kind: super::segment_field::SegmentKind::Date,
            value,
            disabled: self.disabled,
            help: self.help,
            error: self.error,
            required: self.required,
            report: self.on_change.map(|handler| {
                Rc::new(move |value: &str, window: &mut Window, cx: &mut App| {
                    handler(value.parse::<Date>().ok(), window, cx)
                }) as Rc<dyn Fn(&str, &mut Window, &mut App)>
            }),
        }
        .render(window, cx)
    }
}

/// Paired start and end `DateField` for civil date ranges.
#[derive(IntoElement)]
pub struct DateRangeField {
    appearance: Appearance,
    id: ElementId,
    range: DateRange,
    labels: Option<RangeLabels>,
}

impl DateRangeField {
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>, range: DateRange) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            range,
            labels: None,
        }
    }

    /// The web's `label`, `startLabel` and `endLabel`: a legend naming the range
    /// over two labelled fields, side by side from the `md` container width.
    pub fn labels(
        mut self,
        legend: impl Into<SharedString>,
        start: impl Into<SharedString>,
        end: impl Into<SharedString>,
    ) -> Self {
        self.labels = Some(RangeLabels::new(legend, start, end));
        self
    }
}

impl RenderOnce for DateRangeField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let s = a.spatial();
        if let Some(labels) = self.labels {
            let start = DateField::new(a, (self.id.clone(), "start"), self.range.start).label(labels.start.clone());
            let end = DateField::new(a, (self.id.clone(), "end"), self.range.end).label(labels.end.clone());
            return labels.render(a, self.id, start, end, window, cx);
        }
        div()
            .id(self.id.clone())
            .test_support()
            .role(Role::Group)
            .flex()
            .flex_row()
            .items_center()
            .gap(s.gap_sm())
            .child(DateField::new(a, (self.id.clone(), "start"), self.range.start))
            .child(Text::new(a, "–").muted(true))
            .child(DateField::new(a, (self.id, "end"), self.range.end))
            .into_any_element()
    }
}

/// A time of day entered in two segments, as the web's TimeField: the hour and the
/// minute, each its own field, with up and down stepping either and, on a 12-hour
/// clock, an AM/PM toggle. [`TimeField::on_change`] hears each complete time as
/// `(hour, minute)` on the 00–23 clock, and `None` while the segments make none.
#[derive(IntoElement)]
pub struct TimeField {
    appearance: Appearance,
    id: ElementId,
    hour: u8,
    minute: u8,
    label: Option<SharedString>,
    help: Option<SharedString>,
    error: Option<SharedString>,
    required: Option<SharedString>,
    disabled: bool,
    hour_cycle: gpui_kit::component::time_field::HourCycle,
    on_change: Option<Rc<dyn Fn(Option<(u8, u8)>, &mut Window, &mut App)>>,
}

impl TimeField {
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>, hour: u8, minute: u8) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            hour: hour.min(23),
            minute: minute.min(59),
            label: None,
            help: None,
            error: None,
            required: None,
            disabled: false,
            hour_cycle: gpui_kit::component::time_field::HourCycle::H23,
            on_change: None,
        }
    }

    /// The visible label over the segments, as the web's `label`; each segment is
    /// named by it and its part ("Date, year").
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Supporting text under the segments, as the web's `help`.
    pub fn help(mut self, help: impl Into<SharedString>) -> Self {
        self.help = Some(help.into());
        self
    }

    /// The current validation error, marking every segment invalid, as the web's `error`.
    pub fn error(mut self, error: impl Into<SharedString>) -> Self {
        self.error = Some(error.into());
        self
    }

    /// Marks the field required, with the announcement the Field reads, as the web's `required`.
    pub fn required(mut self, announcement: impl Into<SharedString>) -> Self {
        self.required = Some(announcement.into());
        self
    }

    /// Disables every segment, as the web's `disabled`.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The clock the hour shows: `H23` (default) or `H12`, which adds the AM/PM
    /// toggle, as the web's `hourCycle`. The reported hour stays on the 00–23 clock.
    pub fn hour_cycle(mut self, cycle: gpui_kit::component::time_field::HourCycle) -> Self {
        self.hour_cycle = cycle;
        self
    }

    /// Hears each complete time as `(hour, minute)`, and `None` while the segments
    /// make none, as the web's `onValueChange`.
    pub fn on_change(mut self, handler: impl Fn(Option<(u8, u8)>, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for TimeField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let twelve = self.hour_cycle == gpui_kit::component::time_field::HourCycle::H12;
        super::segment_field::SegmentField {
            appearance: self.appearance,
            id: self.id,
            label: self.label,
            kind: super::segment_field::SegmentKind::Time { twelve },
            value: format!("{:02}:{:02}", self.hour, self.minute),
            disabled: self.disabled,
            help: self.help,
            error: self.error,
            required: self.required,
            report: self.on_change.map(|handler| {
                Rc::new(move |value: &str, window: &mut Window, cx: &mut App| {
                    let time = value
                        .split_once(':')
                        .and_then(|(hour, minute)| Some((hour.parse().ok()?, minute.parse().ok()?)));
                    handler(time, window, cx)
                }) as Rc<dyn Fn(&str, &mut Window, &mut App)>
            }),
        }
        .render(window, cx)
    }
}

/// Paired start and end `TimeField` for time windows.
#[derive(IntoElement)]
pub struct TimeRangeField {
    appearance: Appearance,
    id: ElementId,
    start: (u8, u8),
    end: (u8, u8),
    labels: Option<RangeLabels>,
}

impl TimeRangeField {
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        start: (u8, u8),
        end: (u8, u8),
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            start,
            end,
            labels: None,
        }
    }

    /// The web's `label`, `startLabel` and `endLabel`: a legend naming the window
    /// over two labelled fields, side by side from the `md` container width.
    pub fn labels(
        mut self,
        legend: impl Into<SharedString>,
        start: impl Into<SharedString>,
        end: impl Into<SharedString>,
    ) -> Self {
        self.labels = Some(RangeLabels::new(legend, start, end));
        self
    }
}

impl RenderOnce for TimeRangeField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let s = a.spatial();
        if let Some(labels) = self.labels {
            let start = TimeField::new(a, (self.id.clone(), "start"), self.start.0, self.start.1).label(labels.start.clone());
            let end = TimeField::new(a, (self.id.clone(), "end"), self.end.0, self.end.1).label(labels.end.clone());
            return labels.render(a, self.id, start, end, window, cx);
        }
        div()
            .id(self.id.clone())
            .test_support()
            .role(Role::Group)
            .flex()
            .flex_row()
            .items_center()
            .gap(s.gap_sm())
            .child(TimeField::new(a, (self.id.clone(), "start"), self.start.0, self.start.1))
            .child(Text::new(a, "–").muted(true))
            .child(TimeField::new(a, (self.id, "end"), self.end.0, self.end.1))
            .into_any_element()
    }
}

/// Wraps a field's control in `Field`'s stacked label when it has one, as the
/// web's labelled date, time and phone fields.
fn labelled(
    a: &Appearance,
    id: ElementId,
    label: Option<SharedString>,
    control: impl IntoElement,
) -> AnyElement {
    match label {
        Some(label) => Field::new(a, id, label).control(None, control),
        None => control.into_any_element(),
    }
}

/// A range field's legend and its two fields' labels.
struct RangeLabels {
    legend: SharedString,
    start: SharedString,
    end: SharedString,
}

impl RangeLabels {
    fn new(
        legend: impl Into<SharedString>,
        start: impl Into<SharedString>,
        end: impl Into<SharedString>,
    ) -> Self {
        Self { legend: legend.into(), start: start.into(), end: end.into() }
    }

    /// The web's range field: a Fieldset whose two fields sit side by side, a
    /// `layout-gap-sm` apart, once the group is at least the `md` container
    /// wide, and stack below it.
    fn render(
        self,
        a: &Appearance,
        id: ElementId,
        start: impl IntoElement,
        end: impl IntoElement,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let gap = a.spatial().layout_gap_sm();
        let breakpoint = a.container(ContainerStep::Md);
        let layout = window.use_keyed_state((id.clone(), "columns"), cx, |_, _| false);
        let columns = *layout.read(cx);
        let fields = div()
            .id((id.clone(), "fields"))
            .w_full()
            .min_w_0()
            .flex()
            .gap(gap)
            .when(columns, |row| row.flex_row().items_start())
            .when(!columns, |row| row.flex_col())
            .on_prepaint(move |bounds, _, cx| {
                let wide = bounds.size.width >= breakpoint;
                if *layout.read(cx) != wide {
                    layout.update(cx, |columns, cx| {
                        *columns = wide;
                        cx.notify();
                    });
                }
            })
            .child(div().flex_1().min_w_0().child(start))
            .child(div().flex_1().min_w_0().child(end));
        Fieldset::new(a, id, self.legend)
            .controls(move |_| [fields])
            .into_any_element()
    }
}

/// A 1..=max star rating, as the web's: a Fieldset whose visible legend names the
/// group, the stars, and the "n of max" readout under them.
#[derive(IntoElement)]
pub struct Rating {
    appearance: Appearance,
    id: ElementId,
    legend: SharedString,
    value: u8,
    max: u8,
    disabled: bool,
}

impl Rating {
    /// A rating named by its visible `legend`, which is also the group's accessible name.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        legend: impl Into<SharedString>,
        value: u8,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            legend: legend.into(),
            value,
            max: 5,
            disabled: false,
        }
    }

    /// The number of stops, from one to ten. Defaults to five.
    pub fn max(mut self, max: u8) -> Self {
        self.max = max.clamp(1, 10);
        self
    }

    /// Dims the legend and the stars, as a read-only score such as a Review's.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl RenderOnce for Rating {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = self.appearance.clone();
        let value = self.value.min(self.max);
        let max = self.max;
        let reading: SharedString = format!("{value} of {max}").into();
        let mut row = div()
            .id((self.id.clone(), "stars"))
            .test_support()
            .aria_label(reading.clone())
            .flex()
            .flex_row()
            .flex_wrap()
            .items_center()
            .gap(a.spatial().gap_sm());
        for i in 1..=self.max {
            // The web's mark: a control-height-sm square holding the star at the md
            // icon size, open or filled, both in the ink.
            let star = if i <= value { IconName::StarFilled } else { IconName::Star };
            row = row.child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(a.spatial().control_height_sm())
                    .text_color(a.palette().ink.gpui())
                    .when(self.disabled, |mark| mark.opacity(0.5))
                    .child(star.render(a.spatial().icon_size_md())),
            );
        }
        // The web's live `<output>`: the label's size in the regular weight, tabular,
        // in the muted ink.
        let readout = a
            .text(a.label_role())
            .id((self.id.clone(), "readout"))
            .test_support()
            .font_weight(FontWeight::NORMAL)
            .font_features(crate::tabular_figures())
            .text_color(a.palette().muted.gpui())
            .child(reading);
        super::Fieldset::new(&a, self.id, self.legend)
            .disabled(self.disabled)
            .controls(move |_| [row.into_any_element(), readout.into_any_element()])
    }
}

/// Dual-list source/target item transfer control.
#[derive(IntoElement)]
pub struct Transfer {
    appearance: Appearance,
    id: ElementId,
    source_title: SharedString,
    target_title: SharedString,
    source: Vec<SharedString>,
    target: Vec<SharedString>,
}

impl Transfer {
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        source: Vec<SharedString>,
        target: Vec<SharedString>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            source_title: "Available".into(),
            target_title: "Selected".into(),
            source,
            target,
        }
    }

    pub fn titles(
        mut self,
        source: impl Into<SharedString>,
        target: impl Into<SharedString>,
    ) -> Self {
        self.source_title = source.into();
        self.target_title = target.into();
        self
    }
}

impl RenderOnce for Transfer {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let s = a.spatial();
        let p = a.palette();
        let pane = |title: SharedString, items: Vec<SharedString>| {
            let mut list = div()
                .flex_1()
                .min_w_0()
                .rounded(a.panel_radius())
                .border_1()
                .border_color(p.border.gpui())
                .bg(p.raised.gpui())
                .p(s.inset_sm())
                .flex()
                .flex_col()
                .gap(s.gap_sm())
                .child(
                    a.text(a.label_role())
                        .font_weight(FontWeight::MEDIUM)
                        .child(title),
                );
            for item in items {
                list = list.child(Text::new(a, item).role(TextRole::Caption));
            }
            list
        };
        div()
            .id(self.id)
            .test_support()
            .role(Role::Group)
            .w_full()
            .min_w_0()
            .flex()
            .flex_row()
            .gap(s.gap_md())
            .child(pane(self.source_title, self.source))
            .child(pane(self.target_title, self.target))
    }
}

/// A live input level, as the web's: a sunken card with the label and the level
/// over a track of segments that light in success, then warning, then danger.
/// `compact` keeps only a short track of six thinner segments, for inline use
/// such as `VoiceInput`'s button.
#[derive(IntoElement)]
pub struct AudioMeter {
    appearance: Appearance,
    id: ElementId,
    level: f32,
    label: SharedString,
    compact: bool,
}

impl AudioMeter {
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>, level: f32) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            level: if level.is_finite() { level.clamp(0., 1.) } else { 0. },
            label: "Input level".into(),
            compact: false,
        }
    }

    /// The accessible name and visible label; "Input level" by default, as the web's.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// The short inline track without the card or the summary.
    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }
}

/// How many segments the web's track has, and from which segment each tone lights.
fn audio_segments(compact: bool) -> (usize, usize, usize) {
    if compact { (6, 4, 5) } else { (20, 15, 18) }
}

impl RenderOnce for AudioMeter {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let s = a.spatial();
        let p = a.palette();
        let percent = (self.level * 100.).round() as i64;
        let (count, warning, danger) = audio_segments(self.compact);
        let lit = |i: usize| self.level * count as f32 > i as f32;
        let segment_height = if self.compact { s.gap_sm() } else { s.gap_md() };
        let track = div()
            .flex()
            .flex_row()
            .items_center()
            .gap(s.gap_sm())
            .when(self.compact, |track| track.w(s.control_height_lg()))
            .when(!self.compact, |track| track.w_full())
            .children((0..count).map(|i| {
                let fill = if !lit(i) {
                    p.border_muted().gpui()
                } else {
                    let tone = if i >= danger {
                        Tone::Danger
                    } else if i >= warning {
                        Tone::Warning
                    } else {
                        Tone::Success
                    };
                    feedback::colors(a, tone).foreground.gpui()
                };
                div().flex_1().min_w_0().h(segment_height).rounded(px(2.)).bg(fill)
            }));
        let root = div()
            .id(self.id)
            .test_support()
            .role(Role::Meter)
            .aria_label(self.label.clone())
            .aria_min_numeric_value(0.)
            .aria_max_numeric_value(100.)
            .aria_numeric_value(percent as f64)
            .aria_value(SharedString::from(format!("{percent}%")))
            .min_w_0()
            .flex()
            .flex_col()
            .gap(s.gap_sm())
            .text_color(p.ink.gpui());
        if self.compact {
            return root.child(track);
        }
        root.w_full()
            .rounded(a.radius())
            .border_1()
            .border_color(a.workspace_colors().edge.gpui())
            .bg(p.sunken.gpui())
            .p(s.inset_md())
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_baseline()
                    .justify_between()
                    .gap(s.gap_md())
                    .font_family(a.sans_family())
                    .type_role(a, TextRole::Body)
                    .child(self.label)
                    .child(
                        div()
                            .font_family(a.mono_family())
                            .font_features(crate::tabular_figures())
                            .text_color(p.muted.gpui())
                            .child(format!("{percent}%")),
                    ),
            )
            .child(track)
    }
}

/// Microphone capture toggle paired with live `AudioMeter` and status text.
#[derive(IntoElement)]
pub struct VoiceInput {
    appearance: Appearance,
    id: ElementId,
    recording: bool,
    level: f32,
    on_toggle: Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>>,
}

impl VoiceInput {
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>, recording: bool) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            recording,
            level: 0.,
            on_toggle: None,
        }
    }

    pub fn level(mut self, level: f32) -> Self {
        self.level = level;
        self
    }

    pub fn on_toggle(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_toggle = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for VoiceInput {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let s = a.spatial();
        let mut toggle = Button::new(
            a,
            (self.id.clone(), "mic"),
            if self.recording { "Stop recording" } else { "Start recording" },
        )
        .variant(if self.recording {
            ButtonVariant::Primary
        } else {
            ButtonVariant::Secondary
        })
        .tone(if self.recording { Tone::Danger } else { Tone::Neutral })
        // The web toggle is a Button at `sm`.
        .size(ControlSize::Sm);
        if let Some(handler) = self.on_toggle {
            toggle = toggle.on_click(move |ev, win, cx| handler(ev, win, cx));
        }
        div()
            .id(self.id.clone())
            .test_support()
            .w_full()
            .min_w_0()
            .flex()
            .flex_row()
            .items_center()
            .gap(s.gap_md())
            .child(toggle)
            // The web shows the level only while recording, as the compact meter.
            .when(self.recording, |row| {
                row.child(AudioMeter::new(a, (self.id, "meter"), self.level).compact(true))
            })
    }
}

/// Inline Color Scheme and Density switcher bound directly to `Appearance`.
#[derive(IntoElement)]
pub struct AppearanceSwitch {
    appearance: Appearance,
    id: ElementId,
    on_scheme: Option<Rc<dyn Fn(Scheme, &mut Window, &mut App)>>,
    on_density: Option<Rc<dyn Fn(Density, &mut Window, &mut App)>>,
}

impl AppearanceSwitch {
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            on_scheme: None,
            on_density: None,
        }
    }

    pub fn on_scheme(mut self, handler: impl Fn(Scheme, &mut Window, &mut App) + 'static) -> Self {
        self.on_scheme = Some(Rc::new(handler));
        self
    }

    pub fn on_density(mut self, handler: impl Fn(Density, &mut Window, &mut App) + 'static) -> Self {
        self.on_density = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for AppearanceSwitch {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let s = a.spatial();
        let active_scheme = a.scheme();
        let active_density = a.density();

        let mut row = div()
            .id(self.id.clone())
            .test_support()
            .role(Role::Group)
            .aria_label("Appearance")
            .flex()
            .flex_wrap()
            .items_center()
            .gap(s.gap_sm());

        let mut schemes = ToggleGroup::new(
            a,
            (self.id.clone(), "scheme"),
            "Esquema de cores",
            Scheme::ALL.map(|scheme| ToggleOption::new(scheme.key(), scheme.label())),
        )
        .option_parent(self.id.clone())
        .size(ControlSize::Sm)
        .label_hidden(true)
        .value(active_scheme.key())
        .disabled(self.on_scheme.is_none());
        if let Some(change) = self.on_scheme {
            schemes = schemes.on_change(move |key, window, cx| {
                if let Some(scheme) = Scheme::ALL.into_iter().find(|s| s.key() == key.as_ref()) {
                    change(scheme, window, cx);
                }
            });
        }
        row = row.child(schemes);

        if let Some(change) = self.on_density {
            row = row.child(
                ToggleGroup::new(
                    a,
                    (self.id.clone(), "density"),
                    "Densidade",
                    Density::ALL.map(|density| ToggleOption::new(density.key(), density.label())),
                )
                .option_parent(self.id)
                .size(ControlSize::Sm)
                .label_hidden(true)
                .value(active_density.key())
                .on_change(move |key, window, cx| {
                    if let Some(density) = Density::ALL.into_iter().find(|d| d.key() == key.as_ref()) {
                        change(density, window, cx);
                    }
                }),
            );
        }
        row
    }
}

#[cfg(test)]
mod tests {
    use super::audio_segments;

    /// The web's track: twenty segments, warning from the sixteenth and danger from
    /// the nineteenth; compact keeps six, warning from the fifth and danger the sixth.
    #[test]
    fn an_audio_meter_lights_the_web_s_segments() {
        assert_eq!(audio_segments(false), (20, 15, 18));
        assert_eq!(audio_segments(true), (6, 4, 5));
    }
}
