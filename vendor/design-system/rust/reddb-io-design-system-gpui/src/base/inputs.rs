use super::{Button, ButtonVariant, Date, DateRange, FieldSize, Fieldset, typography::Text};
use super::input_group::Join;
use super::motion::{arriving, message_frames, text_arrival};
use super::spec_sizes::field_step as size_step;
use crate::{Appearance, ContainerStep, ControlSize, TextRole, TypeRole as _, specs::SpecSlot, specs::input as input_spec, specs::secret_value as secret_spec, specs::textarea as textarea_spec};
use gpui_kit::{
    AnyElement, App, ClickEvent, ElementId, Entity, InteractiveElement as _,
    IntoElement, ParentElement, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    Styled, TestSupportExt as _, Window, base::{ElementExt as _, NumberInput},
    component::{
        Icon, Sizable as _, Size,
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
/// The group step of a field that names its own size.
impl From<InputSize> for ControlSize {
    fn from(size: InputSize) -> Self {
        match size {
            InputSize::ThreeXs => Self::ThreeXs,
            InputSize::TwoXs => Self::TwoXs,
            InputSize::Xs => Self::Xs,
            InputSize::Sm => Self::Sm,
            InputSize::Md => Self::Md,
            InputSize::Lg => Self::Lg,
            InputSize::Xl => Self::Xl,
            InputSize::TwoXl => Self::TwoXl,
        }
    }
}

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

/// The text inside a field of a size, as the web's `text-editable-*`: the field's role, a step
/// larger from `lg` (16px where the role is 14px).
pub(crate) fn field_type<E: Styled>(el: E, a: &Appearance, size: InputSize) -> E {
    let el = el.type_role(a, a.field_role());
    match field_step(a, size) {
        Some(text) => el.text_size(text).line_height(field_line(a, size)),
        None => el,
    }
}

/// The line height [`field_type`] sets.
pub(crate) fn field_line(a: &Appearance, size: InputSize) -> gpui_kit::Pixels {
    match field_step(a, size) {
        Some(text) => Appearance::whole_line(text, 1.5),
        None => a.text_line_height(a.field_role()),
    }
}

/// How tall a field's text is once wrapped to `width`, in the type [`field_type`] sets.
pub(crate) fn field_text_height(
    a: &Appearance,
    size: InputSize,
    text: &SharedString,
    width: gpui_kit::Pixels,
    window: &Window,
) -> gpui_kit::Pixels {
    let role = a.field_role();
    let letters = field_step(a, size).unwrap_or_else(|| a.text_size(role));
    super::parts::lines_height(a, role, None, (letters, field_line(a, size)), text, width, window)
}

/// The larger text of an `lg`, `xl` or `2xl` field, one step up the Brand's scale.
pub(crate) fn field_step(a: &Appearance, size: InputSize) -> Option<gpui_kit::Pixels> {
    matches!(size, InputSize::Lg | InputSize::Xl | InputSize::TwoXl)
        .then(|| px((a.text_size(a.field_role()).as_f32() * 8. / 7.).round()))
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
    trailing: Option<gpui_kit::AnyElement>,
    quiet: bool,
    group: Option<(SpecSlot, Join)>,
    variant: Option<InputVariant>,
    mono: Option<bool>,
    flush: bool,
    cell: Option<(SpecSlot, bool)>,
    segment: Option<gpui_kit::Pixels>,
    pop: Option<f32>,
    numeric: bool,
    concealed: bool,
    stepped: bool,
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
            trailing: None,
            quiet: false,
            group: None,
            variant: None,
            mono: None,
            flush: false,
            cell: None,
            segment: None,
            pop: None,
            numeric: false,
            concealed: false,
            stepped: false,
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

    /// Draws `note` after the text, such as its unit.
    pub(crate) fn trailing(mut self, note: impl IntoElement) -> Self {
        self.trailing = Some(note.into_any_element());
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

    /// Draws a segment's box at `scale` of its size around the same place, its character still.
    pub(crate) fn pop(mut self, scale: Option<f32>) -> Self {
        self.pop = scale;
        self
    }

    /// Sets digits in tabular figures, as the web's `numeric` utility, for a
    /// number that is read column by column, such as a phone number.
    pub(crate) fn numeric(mut self, numeric: bool) -> Self {
        self.numeric = numeric;
        self
    }

    /// Leaves the letters to a caller that paints them over the field, such as a CodeField.
    pub(crate) fn concealed(mut self) -> Self {
        self.concealed = true;
        self
    }

    /// Takes numbers only, and steps with Up and Down, as the web's `type="number"`.
    pub(crate) fn stepped(mut self) -> Self {
        self.stepped = true;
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
            .aria_label(self.label.clone())
            .with_size(Size::Size(height))
            .disabled(self.disabled)
            .readonly(self.readonly);
        let input = slots
            .root
            .apply_styled(input, a)
            .py_0()
            // The web's pixel for the line when the field and the line differ by
            // an odd number of pixels, as Select's value (`centred_line_inset`).
            .pt(a.centred_inset(height, field_line(a, size)));
        let input = field_type(input, a, size)
            // The Code role's family, at the field's own size, as the web's `font-code`.
            .font_family(if self.mono == Some(true) { a.mono_family() } else { a.sans_family() })
            .bg(dimmed(self.disabled, if self.quiet || self.flush {
                transparent_black()
            } else if filled {
                super::feedback::colors(a, super::Tone::Neutral).surface.gpui()
            } else {
                a.palette().canvas.gpui()
            }))
            .border_color(dimmed(self.disabled, if (self.quiet || self.flush) && !self.invalid { transparent_black() } else { border.gpui() }))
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
            .when(self.concealed, |input| input.text_color(transparent_black()))
            .when_some(self.leading, |input, icon| {
                input.prefix(
                    div()
                        .flex_none()
                        .text_color(dimmed(self.disabled, a.palette().muted.gpui()))
                        .child(icon.with_size(a.spatial().icon_size_sm())),
                )
            })
            .when_some(self.trailing, |input, note| input.suffix(note));
        let input = match self.group {
            Some((slot, join)) => join.apply(slot.apply_styled(input, a)),
            None => input,
        };
        // GPUI cannot scale a subtree, so a popping segment grows by the same outset on
        // every side and gives it back as a negative margin: its character and its
        // neighbours stay where they are.
        let input = match (self.segment, self.pop) {
            (Some(width), Some(scale)) => {
                let out = height * ((scale - 1.) / 2.);
                let input = input.w(width + out * 2.).pt(a.centred_inset(height, field_line(a, size)) + out).mx(-out).my(-out);
                Styled::h(input, height + out * 2.)
            }
            _ => Styled::h(input, height),
        };
        if !self.stepped {
            return input.into_any_element();
        }
        let number = NumberInput::new(&self.state).stepper(false).disabled(self.disabled);
        let number = number.accessibility_label(self.label).size_full().input(input);
        div().w_full().h(height).child(number).into_any_element()
    }
}

/// A disabled field's paint. The editor halves its own text, so the frame does the same by
/// itself: an opacity over both would leave the text at a quarter.
fn dimmed(disabled: bool, color: gpui_kit::Hsla) -> gpui_kit::Hsla {
    if disabled { color.opacity(0.5) } else { color }
}

/// What the kit keeps free at the end of every line of a multi-line editor.
pub(crate) const WRAP_MARGIN: gpui_kit::Pixels = px(10.);

/// Size of a Textarea, `Xs` to `Xl`: its insets and its text, level with an Input of the same
/// size, matching Web `TEXTAREA_SIZES`.
pub type TextareaSize = textarea_spec::Size;

impl From<ControlSize> for TextareaSize {
    fn from(size: ControlSize) -> Self {
        match size {
            ControlSize::ThreeXs | ControlSize::TwoXs | ControlSize::Xs => Self::Xs,
            ControlSize::Sm => Self::Sm,
            ControlSize::Md => Self::Md,
            ControlSize::Lg => Self::Lg,
            ControlSize::Xl | ControlSize::TwoXl => Self::Xl,
        }
    }
}

/// Multi-line text field on the shared Textarea Spec: the edge, the radius, and
/// each size's inline and block insets and height floor, as on the web.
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
    size: Option<TextareaSize>,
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
            size: None,
            // A native <textarea> without `rows` shows two, which is the web's.
            rows: 2,
            invalid: false,
            disabled: false,
            value: None,
            on_change: None,
        }
    }

    /// Sets the size, `Xs` to `Xl`. A `ControlSize` converts; unset follows the
    /// region's control size.
    pub fn size(mut self, size: impl Into<TextareaSize>) -> Self {
        self.size = Some(size.into());
        self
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
        let size = self.size.unwrap_or_else(|| a.control_size().into());
        let slots = textarea_spec::resolve(textarea_spec::Props { size });
        // An Input's own text at the same size.
        let text = match size {
            TextareaSize::Xs => InputSize::Xs,
            TextareaSize::Sm => InputSize::Sm,
            TextareaSize::Md => InputSize::Md,
            TextareaSize::Lg => InputSize::Lg,
            TextareaSize::Xl => InputSize::Xl,
        };
        // Border-box, as the web's: the rows, the Spec's block inset each side
        // and the field's 1px edge each side, so the last row is not clipped by the
        // edge. The Spec's height floor (`min_h`) holds it when that is less.
        let height = field_line(a, text) * (self.rows as f32) + slots.root.resolve_padding_y(a) * 2. + px(2.);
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
        let side = slots.root.resolve_padding_x(a) - editor.input_px();
        let input = slots
            .root
            .apply_styled(input, a)
            .pl(side)
            .pr((side - WRAP_MARGIN).max(px(0.)))
            .font_family(a.sans_family());
        let input = field_type(input, a, text)
            .bg(dimmed(self.disabled, a.palette().canvas.gpui()))
            .border_color(dimmed(self.disabled, border.gpui()));
        input.h(height)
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
    size: FieldSize,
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
            size: FieldSize::default(),
            on_revealed_change: None,
        }
    }

    /// Sizes the name and the value together, relative to Density. `Md` by default; the action
    /// beside them is a Button one step quieter.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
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
        let a = &self.appearance.for_app(cx);
        let s = a.spatial();
        let slots = secret_spec::resolve(secret_spec::Props { size: size_step!(secret_spec, self.size) });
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

        // A value that shows after the first frame comes in as an arriving row does; it leaves at once.
        let arrival = text_arrival((self.id.clone(), "value").into(), if visible { "shown" } else { "" }, a, window, cx)
            .filter(|_| visible);
        let code = a.mono_family();
        let role = slots.value.resolve_role(a).unwrap_or(TextRole::Code);
        let reading = if visible {
            slots
                .value
                .apply_text(div(), a)
                .when_some(arrival, |el, frame| el.relative().top(frame.offset).opacity(frame.opacity))
                .child(self.value.clone().unwrap_or_default())
                .into_any_element()
        } else {
            // The same mask whatever the secret's length; assistive tech reads the hidden label.
            slots
                .value
                .apply_text(div(), a)
                .id((self.id.clone(), "masked"))
                .test_support()
                .role(Role::Label)
                .aria_label(self.hidden_label.clone())
                .child("••••••••")
                .into_any_element()
        };
        // The web's `basis-[min(100%,16ch)]`: the value keeps 16ch of the code face
        // before the action wraps onto its own line.
        let text = window.text_system();
        let ch = text
            .advance(text.resolve_font(&gpui_kit::font(code)), a.text_size(role), '0')
            .map_or(px(8.), |advance| advance.width);
        let value = div().min_w_0().max_w_full().flex_grow(1.).flex_basis(ch * 16.).child(reading);

        let action = (self.revealable && report.is_some()).then(|| {
            let word = if visible { self.hide_label.clone() } else { self.reveal_label.clone() };
            let (state, report, pending) = (exposure.clone(), report.clone(), self.pending);
            Button::new(a, (self.id.clone(), "toggle"), word.clone())
                .accessible_label(format!("{word} {}", self.label))
                .variant(ButtonVariant::Ghost)
                .size(self.size.header())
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

        let messages = message_frames(self.id.clone(), false, self.error.is_some(), a, window, cx);
        slots
            .root
            .apply(div(), a)
            .flex_col()
            .id(self.id.clone())
            .test_support()
            .role(Role::Group)
            .aria_label(self.label.clone())
            .child(slots.label.apply_text(div(), a).child(self.label))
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
                let message = slots
                    .error
                    .apply_text(div(), a)
                    .id((self.id, "error"))
                    .test_support()
                    .role(Role::Alert)
                    .aria_label(error.clone())
                    .child(error)
                    .into_any_element();
                arriving(message, messages.error)
            }))
    }
}

/// A file control under its label, as the web's FileInput: one Input-height box with a
/// choose segment at its start and the chosen filenames after it. GPUI opens no dialog of
/// its own: [`FileInput::on_pick`] asks the application to, and [`FileInput::files`] shows
/// what it chose.
#[derive(IntoElement)]
pub struct FileInput {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    files: Vec<SharedString>,
    multiple: bool,
    choose_label: Option<SharedString>,
    empty_label: Option<SharedString>,
    help: Option<SharedString>,
    error: Option<SharedString>,
    required: Option<SharedString>,
    disabled: bool,
    on_pick: Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>>,
}

impl FileInput {
    /// A file control named by its visible `label`.
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            files: Vec::new(),
            multiple: false,
            choose_label: None,
            empty_label: None,
            help: None,
            error: None,
            required: None,
            disabled: false,
            on_pick: None,
        }
    }

    /// Size of the control, `ThreeXs` to `TwoXl`, matching Input's; the label, the help and the error step
    /// with it. A `ControlSize` converts; unset follows the region's control size.
    pub fn size(mut self, size: impl Into<InputSize>) -> Self {
        self.appearance = self.appearance.with_control_size(size.into().into());
        self
    }

    /// The names of the chosen files.
    pub fn files(mut self, files: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.files = files.into_iter().map(Into::into).collect();
        self
    }

    /// Words the control for several files, as the web's `multiple`.
    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    /// Text of the choose segment. "Choose file" by default, "Choose files" with `multiple`.
    pub fn choose_label(mut self, label: impl Into<SharedString>) -> Self {
        self.choose_label = Some(label.into());
        self
    }

    /// Text shown until a file is chosen. "No file selected" by default, "No files selected" with `multiple`.
    pub fn empty_label(mut self, label: impl Into<SharedString>) -> Self {
        self.empty_label = Some(label.into());
        self
    }

    /// Supporting text under the control, as the web's `help`.
    pub fn help(mut self, help: impl Into<SharedString>) -> Self {
        self.help = Some(help.into());
        self
    }

    /// The current validation error, which also marks the box, as the web's `error`.
    pub fn error(mut self, error: impl Into<SharedString>) -> Self {
        self.error = Some(error.into());
        self
    }

    /// Marks the field required, with the announcement the Field reads, as the web's `required`.
    pub fn required(mut self, announcement: impl Into<SharedString>) -> Self {
        self.required = Some(announcement.into());
        self
    }

    /// Blocks choosing and dims the control, as the web's `disabled`.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Asks the application to open its file dialog.
    pub fn on_pick(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_pick = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for FileInput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance.for_app(cx);
        let palette = a.palette();
        let mut field = super::Field::new(a, self.id.clone(), self.label);
        if let Some(help) = self.help {
            field = field.help(help);
        }
        let invalid = self.error.is_some();
        if let Some(error) = self.error {
            field = field.error(error);
        }
        if let Some(required) = self.required {
            field = field.required(required);
        }
        let chosen = !self.files.is_empty();
        let names: SharedString = if chosen {
            self.files.iter().map(SharedString::as_str).collect::<Vec<_>>().join(", ").into()
        } else {
            self.empty_label
                .unwrap_or(if self.multiple { "No files selected".into() } else { "No file selected".into() })
        };
        let choose = self
            .choose_label
            .unwrap_or(if self.multiple { "Choose files".into() } else { "Choose file".into() });
        // Names chosen after the first render enter as an arriving row does.
        let entering = super::motion::text_arrival(ElementId::from((self.id.clone(), "names")), names.as_str(), a, window, cx)
            .filter(|_| chosen);
        let edge = if invalid { palette.danger } else { a.workspace_colors().edge }.gpui();
        let size = InputSize::from(a.control_size());
        let inset = a.inset_for(None);
        let large = field_step(a, size);
        // An Input's own text from `lg`, the label's and the body's below it.
        let face = |role| {
            a.text(role)
                .when_some(large, |face, text| face.text_size(text).line_height(field_line(a, size)))
                .flex()
                .items_center()
                .px(inset)
        };
        let slots = input_spec::resolve(input_spec::Props {
            size,
            variant: InputVariant::Outline,
            flush: input_spec::Flush::False,
        });
        let focus = window
            .use_keyed_state((self.id.clone(), "pick-focus"), cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        let ring = a.workspace_colors().focus.gpui();
        let on_pick = self.on_pick;
        let button = gpui_kit::base::Button::new((self.id.clone(), "pick"))
            .accessibility_label(format!("{}\n{names}", field.control_label()))
            .disabled(self.disabled)
            .track_focus(&focus)
            .focus_visible(move |style| super::motion::focus_ring(style, ring))
            .map(|button| if self.disabled { button.opacity(0.5).cursor_not_allowed() } else { button.cursor_pointer() })
            .when_some(on_pick, |button, pick| button.on_click(move |event, window, cx| pick(event, window, cx)));
        let button = slots
            .root
            .apply_styled(button, a)
            .p_0()
            .justify_start()
            .items_stretch()
            .overflow_hidden()
            .border_color(edge)
            .bg(palette.canvas.gpui())
            .child(
                face(a.label_role())
                    .flex_none()
                    .border_r_1()
                    .border_color(a.workspace_colors().edge.gpui())
                    .text_color(palette.ink.gpui())
                    .child(choose),
            )
            .child(
                face(TextRole::Body)
                    .flex_1()
                    .min_w_0()
                    .text_color(if chosen { palette.ink } else { palette.muted }.gpui())
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .when_some(entering, |names, frame| names.relative().top(frame.offset).opacity(frame.opacity))
                            .child(names),
                    ),
            );
        field.control(focus, Styled::h(button, field_height(a, size)))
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

    /// Size of the segments, `ThreeXs` to `TwoXl`, matching Input's; the label, the help and the error step
    /// with it. A `ControlSize` converts; unset follows the region's control size.
    pub fn size(mut self, size: impl Into<InputSize>) -> Self {
        self.appearance = self.appearance.with_control_size(size.into().into());
        self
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

/// Two `DateField`s for the start and the end of a civil date range, as the web's
/// DateRangeField. An end before the start is an error of the pair.
#[derive(IntoElement)]
pub struct DateRangeField {
    appearance: Appearance,
    id: ElementId,
    range: DateRange,
    labels: Option<RangeLabels>,
    feedback: RangeFeedback,
    on_change: Option<Rc<dyn Fn(&DateRange, &mut Window, &mut App)>>,
}

impl DateRangeField {
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>, range: DateRange) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            range,
            labels: None,
            feedback: RangeFeedback::new("End date cannot be before start date."),
            on_change: None,
        }
    }

    /// Size of the segments, `ThreeXs` to `TwoXl`, matching Input's; the legend, the labels, the help and the error step
    /// with it. A `ControlSize` converts; unset follows the region's control size.
    pub fn size(mut self, size: impl Into<InputSize>) -> Self {
        self.appearance = self.appearance.with_control_size(size.into().into());
        self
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

    /// Takes a picker's help, errors, requirement and disabled state.
    pub(super) fn feedback(mut self, feedback: RangeFeedback) -> Self {
        self.feedback = feedback;
        self
    }

    /// Hears both ends after each edit; an end is `None` while its segments make no date.
    pub fn on_change(mut self, handler: impl Fn(&DateRange, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Supporting text under the pair, as the web's `help`. Shown under a labelled range.
    pub fn help(mut self, help: impl Into<SharedString>) -> Self {
        self.feedback.help = Some(help.into());
        self
    }

    /// What is said when the end comes before the start, as the web's `rangeError`.
    pub fn range_error(mut self, message: impl Into<SharedString>) -> Self {
        self.feedback.range_error = message.into();
        self
    }

    /// Marks both fields required, with the announcement each reads, as the web's `required`.
    pub fn required(mut self, announcement: impl Into<SharedString>) -> Self {
        self.feedback.required = Some(announcement.into());
        self
    }

    /// Disables both fields, as the web's `disabled`.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.feedback.disabled = disabled;
        self
    }
}

impl RenderOnce for DateRangeField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let draft = RangeDraft::keep(&self.id, (self.range.start, self.range.end), window, cx);
        let handler = self.on_change.map(|handler| -> Ends<Date> {
            Rc::new(move |(start, end), window, cx| handler(&DateRange { start, end }, window, cx))
        });
        let field = |part: &'static str, end: bool, label: Option<SharedString>| {
            let value = if end { draft.shown.1 } else { draft.shown.0 };
            let mut field = DateField::new(a, (self.id.clone(), part), value)
                .disabled(self.feedback.disabled)
                .on_change(draft.edit(end, handler.clone()));
            if let Some(label) = label {
                field = field.label(label);
            }
            if let Some(required) = self.feedback.required.clone() {
                field = field.required(required);
            }
            field
        };
        let names = self.labels.as_ref().map(|labels| (labels.start.clone(), labels.end.clone())).unzip();
        let (start, end) = (field("start", false, names.0), field("end", true, names.1));
        self.feedback.render(a, self.id, self.labels, draft.inverted(), start, end, window, cx)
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

    /// Size of the segments, `ThreeXs` to `TwoXl`, matching Input's; the label, the help and the error step
    /// with it. A `ControlSize` converts; unset follows the region's control size.
    pub fn size(mut self, size: impl Into<InputSize>) -> Self {
        self.appearance = self.appearance.with_control_size(size.into().into());
        self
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

/// Two `TimeField`s for the start and the end of a time window, as the web's
/// TimeRangeField. An end before the start is an error of the pair.
#[derive(IntoElement)]
pub struct TimeRangeField {
    appearance: Appearance,
    id: ElementId,
    start: (u8, u8),
    end: (u8, u8),
    labels: Option<RangeLabels>,
    feedback: RangeFeedback,
    on_change: Option<Ends<(u8, u8)>>,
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
            feedback: RangeFeedback::new("End time cannot be before start time."),
            on_change: None,
        }
    }

    /// Size of the segments, `ThreeXs` to `TwoXl`, matching Input's; the legend, the labels, the help and the error step
    /// with it. A `ControlSize` converts; unset follows the region's control size.
    pub fn size(mut self, size: impl Into<InputSize>) -> Self {
        self.appearance = self.appearance.with_control_size(size.into().into());
        self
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

    /// Hears the start and the end as `(hour, minute)` after each edit; one is `None`
    /// while its segments make no time.
    pub fn on_change(
        mut self,
        handler: impl Fn(Option<(u8, u8)>, Option<(u8, u8)>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(move |(start, end), window, cx| handler(start, end, window, cx)));
        self
    }

    /// Supporting text under the pair, as the web's `help`. Shown under a labelled range.
    pub fn help(mut self, help: impl Into<SharedString>) -> Self {
        self.feedback.help = Some(help.into());
        self
    }

    /// What is said when the end comes before the start, as the web's `rangeError`.
    pub fn range_error(mut self, message: impl Into<SharedString>) -> Self {
        self.feedback.range_error = message.into();
        self
    }

    /// Marks both fields required, with the announcement each reads, as the web's `required`.
    pub fn required(mut self, announcement: impl Into<SharedString>) -> Self {
        self.feedback.required = Some(announcement.into());
        self
    }

    /// Disables both fields, as the web's `disabled`.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.feedback.disabled = disabled;
        self
    }
}

impl RenderOnce for TimeRangeField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let draft = RangeDraft::keep(&self.id, (Some(self.start), Some(self.end)), window, cx);
        let field = |part: &'static str, end: bool, label: Option<SharedString>| {
            let (hour, minute) = if end { draft.shown.1 } else { draft.shown.0 }.unwrap_or_default();
            let mut field = TimeField::new(a, (self.id.clone(), part), hour, minute)
                .disabled(self.feedback.disabled)
                .on_change(draft.edit(end, self.on_change.clone()));
            if let Some(label) = label {
                field = field.label(label);
            }
            if let Some(required) = self.feedback.required.clone() {
                field = field.required(required);
            }
            field
        };
        let names = self.labels.as_ref().map(|labels| (labels.start.clone(), labels.end.clone())).unzip();
        let (start, end) = (field("start", false, names.0), field("end", true, names.1));
        self.feedback.render(a, self.id, self.labels, draft.inverted(), start, end, window, cx)
    }
}

/// Hears a range's two ends.
type Ends<T> = Rc<dyn Fn((Option<T>, Option<T>), &mut Window, &mut App)>;

/// A range field's two ends as the caller last passed them and as the user left them.
#[derive(Clone, Copy, PartialEq)]
struct RangeEnds<T> {
    seen: (Option<T>, Option<T>),
    now: (Option<T>, Option<T>),
    /// The last complete value of each end: what its field keeps being passed while the
    /// user types an incomplete one, so the typing is not undone.
    shown: (Option<T>, Option<T>),
}

/// [`RangeEnds`] for one frame, with the state its two fields report to.
struct RangeDraft<T: 'static> {
    state: Entity<RangeEnds<T>>,
    now: (Option<T>, Option<T>),
    shown: (Option<T>, Option<T>),
}

impl<T: Copy + PartialOrd + 'static> RangeDraft<T> {
    fn keep(id: &ElementId, passed: (Option<T>, Option<T>), window: &mut Window, cx: &mut App) -> Self {
        let state = window.use_keyed_state((id.clone(), "range-ends"), cx, |_, _| RangeEnds {
            seen: passed,
            now: passed,
            shown: passed,
        });
        if state.read(cx).seen != passed {
            state.update(cx, |ends, _| *ends = RangeEnds { seen: passed, now: passed, shown: passed });
        }
        let RangeEnds { now, shown, .. } = *state.read(cx);
        Self { state, now, shown }
    }

    fn inverted(&self) -> bool {
        matches!(self.now, (Some(start), Some(end)) if end < start)
    }

    /// Keeps one end's edit and reports the pair.
    fn edit(&self, end: bool, report: Option<Ends<T>>) -> impl Fn(Option<T>, &mut Window, &mut App) + 'static {
        let state = self.state.clone();
        move |value, window, cx| {
            state.update(cx, |ends, cx| {
                let (now, shown) =
                    if end { (&mut ends.now.1, &mut ends.shown.1) } else { (&mut ends.now.0, &mut ends.shown.0) };
                *now = value;
                if value.is_some() {
                    *shown = value;
                }
                cx.notify();
            });
            if let Some(report) = &report {
                let now = state.read(cx).now;
                report(now, window, cx);
            }
        }
    }
}

/// What a range field says around its two fields.
pub(super) struct RangeFeedback {
    pub(super) help: Option<SharedString>,
    pub(super) range_error: SharedString,
    pub(super) required: Option<SharedString>,
    pub(super) disabled: bool,
}

impl RangeFeedback {
    pub(super) fn new(range_error: &'static str) -> Self {
        Self { help: None, range_error: range_error.into(), required: None, disabled: false }
    }

    /// The labelled pair under its legend, or the two bare fields around a dash.
    #[allow(clippy::too_many_arguments)]
    fn render(
        self,
        a: &Appearance,
        id: ElementId,
        labels: Option<RangeLabels>,
        inverted: bool,
        start: impl IntoElement,
        end: impl IntoElement,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        if let Some(labels) = labels {
            return labels.render(a, id, self, inverted, start, end, window, cx);
        }
        div()
            .id(id)
            .test_support()
            .role(Role::Group)
            .when(inverted, |row| row.aria_description(self.range_error))
            .flex()
            .flex_row()
            .items_center()
            .gap(a.spatial().gap_sm())
            .child(start)
            .child(Text::new(a, "–").muted(true))
            .child(end)
            .into_any_element()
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
    #[allow(clippy::too_many_arguments)]
    fn render(
        self,
        a: &Appearance,
        id: ElementId,
        feedback: RangeFeedback,
        inverted: bool,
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
        let mut group = Fieldset::new(a, id, self.legend).disabled(feedback.disabled);
        if let Some(help) = feedback.help {
            group = group.help(help);
        }
        if inverted {
            group = group.error(feedback.range_error);
        }
        group.controls(move |_| [fields]).into_any_element()
    }
}
