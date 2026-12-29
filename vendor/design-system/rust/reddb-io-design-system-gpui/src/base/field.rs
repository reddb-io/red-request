use super::motion::{arriving, message_frames, shaken};
use crate::{Appearance, ControlSize, specs::field as spec};
use gpui_kit::{
    AnyElement, App, ElementId, Entity, FocusHandle, Focusable,
    InteractiveElement as _,
    IntoElement, ParentElement as _, Pixels, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    Styled as _, TestSupportExt as _, Window, component::input::InputState, div,
    prelude::FluentBuilder as _, px,
};

/// Label placement matching Web `FIELD_LAYOUTS = ["stacked", "inline"]`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum FieldLayout {
    #[default]
    Stacked,
    Inline,
}

/// Size of the text around a control relative to Density, matching Web `FIELD_SIZES`: a
/// [`Field`]'s label, help and error, and a Fieldset's legend and rhythm. Progress, Meter,
/// RadialProgress, Rating, Steps, Accordion, Disclosure, Callout, Blockquote, InlineEdit, SecretValue, Form, Tooltip,
/// LinkPreview and a Popover's panel take the same five steps, and a Dialog, an AlertDialog and a Drawer read on them.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum FieldSize {
    Xs,
    Sm,
    #[default]
    Md,
    Lg,
    Xl,
}

impl FieldSize {
    /// The size that sits with a group's controls, as the web's `resolveFieldSize`: `sm` and
    /// `md` groups read at `md`, the default.
    pub(crate) fn under(group: ControlSize) -> Self {
        match group {
            ControlSize::ThreeXs | ControlSize::TwoXs | ControlSize::Xs => Self::Xs,
            ControlSize::Sm | ControlSize::Md => Self::Md,
            ControlSize::Lg => Self::Lg,
            ControlSize::Xl | ControlSize::TwoXl => Self::Xl,
        }
    }

    /// The size of the control inside a Field or a Fieldset that names its own.
    pub(crate) fn controls(self) -> ControlSize {
        match self {
            Self::Xs => ControlSize::Xs,
            Self::Sm => ControlSize::Sm,
            Self::Md => ControlSize::Md,
            Self::Lg => ControlSize::Lg,
            Self::Xl => ControlSize::Xl,
        }
    }

    /// The step a part that draws `xs` to `xl` takes in a control, as the web's `fieldControlSize`.
    pub(crate) fn within(control: ControlSize) -> Self {
        match control {
            ControlSize::ThreeXs | ControlSize::TwoXs | ControlSize::Xs => Self::Xs,
            ControlSize::Sm => Self::Sm,
            ControlSize::Md => Self::Md,
            ControlSize::Lg => Self::Lg,
            ControlSize::Xl | ControlSize::TwoXl => Self::Xl,
        }
    }

    /// The control one step up: the width of a window button and of a compact AudioMeter.
    pub(crate) fn above(self) -> ControlSize {
        match self {
            Self::Xs => ControlSize::Sm,
            Self::Sm => ControlSize::Md,
            Self::Md => ControlSize::Lg,
            Self::Lg => ControlSize::Xl,
            Self::Xl => ControlSize::TwoXl,
        }
    }

    /// The Button step of a section's header and of the action beside a saved value, one step
    /// quieter than the size, as the web's `HEADER_CONTROL_SIZES`.
    pub(crate) fn header(self) -> ControlSize {
        match self {
            Self::Xs => ControlSize::TwoXs,
            Self::Sm => ControlSize::Xs,
            Self::Md => ControlSize::Sm,
            Self::Lg => ControlSize::Md,
            Self::Xl => ControlSize::Lg,
        }
    }

    pub(crate) fn slots(self, layout: FieldLayout) -> spec::Slots {
        spec::resolve(spec::Props {
            layout: match layout {
                FieldLayout::Stacked => spec::Layout::Stacked,
                FieldLayout::Inline => spec::Layout::Inline,
            },
            size: match self {
                Self::Xs => spec::Size::Xs,
                Self::Sm => spec::Size::Sm,
                Self::Md => spec::Size::Md,
                Self::Lg => spec::Size::Lg,
                Self::Xl => spec::Size::Xl,
            },
        })
    }

    /// Between a control and the label beside it: the web's inline `gap-x`.
    pub(crate) fn inline_gap(self, a: &Appearance) -> Pixels {
        match self {
            Self::Xs | Self::Sm | Self::Md => a.spatial().gap_md(),
            Self::Lg | Self::Xl => a.spatial().gap_lg(),
        }
    }
}

/// A labeled control and feedback. The host owns the value and validation.
pub struct Field {
    pub(super) appearance: Appearance,
    pub(super) id: ElementId,
    label: SharedString,
    help: Option<SharedString>,
    error: Option<SharedString>,
    required: Option<SharedString>,
    disabled: bool,
    layout: FieldLayout,
    size: Option<FieldSize>,
    label_hidden: bool,
}

impl Field {
    pub fn new(a: &Appearance, id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            appearance: a.clone(),
            id: id.into(),
            label: label.into(),
            help: None,
            error: None,
            required: None,
            disabled: false,
            layout: FieldLayout::Stacked,
            size: None,
            label_hidden: false,
        }
    }

    /// Size of the label, the help and the error relative to Density, which a control this Field
    /// builds takes too. Defaults to the enclosing group's. A control passed to
    /// [`control`](Self::control) names its own.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.appearance = self.appearance.with_control_size(size.controls());
        self.size = Some(size);
        self
    }

    /// Sets the text for a control that names its own size, which already sizes itself.
    pub(crate) fn around(mut self, control: ControlSize) -> Self {
        self.size = Some(FieldSize::under(control));
        self
    }

    /// Leaves the label to assistive technology, for a control whose name already shows beside it.
    pub(crate) fn label_hidden(mut self, hidden: bool) -> Self {
        self.label_hidden = hidden;
        self
    }

    fn resolved_size(&self) -> FieldSize {
        self.size
            .unwrap_or_else(|| FieldSize::under(self.appearance.control_size()))
    }

    /// Chooses stacked (label above control) or inline (control beside label) layout.
    pub fn layout(mut self, layout: FieldLayout) -> Self {
        self.layout = layout;
        self
    }

    /// Supporting text that remains visible when validation adds an error.
    pub fn help(mut self, help: impl Into<SharedString>) -> Self {
        self.help = nonempty(help.into());
        self
    }

    /// An application-supplied validation message, exposed as an accessibility alert.
    pub fn error(mut self, error: impl Into<SharedString>) -> Self {
        self.error = nonempty(error.into());
        self
    }

    /// Marks the label with an asterisk and supplies its localized spoken equivalent.
    pub fn required(mut self, announcement: impl Into<SharedString>) -> Self {
        self.required = nonempty(announcement.into());
        self
    }

    /// Steps the label down with its control, which is disabled on its own: the web's label sees
    /// it, and a native one has to be told.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The visible label, without requirement or feedback.
    pub(super) fn label(&self) -> &SharedString {
        &self.label
    }

    /// True while the application supplies a nonempty validation error.
    pub fn is_invalid(&self) -> bool {
        self.error.is_some()
    }

    pub(super) fn border_color(&self) -> crate::Color {
        if self.is_invalid() {
            self.appearance.palette().danger
        } else {
            self.appearance.workspace_colors().edge
        }
    }

    /// Renders an editable text input using the existing state and appearance.
    pub fn text_input(self, state: &Entity<InputState>, cx: &App) -> AnyElement {
        let input = super::Input::new(&self.appearance, self.id.clone(), state, self.control_label())
            .invalid(self.is_invalid());
        self.control(state.focus_handle(cx), input)
    }

    /// Name for controls whose native adapter only accepts an accessibility label.
    /// Includes requirement and feedback so they are available on keyboard focus.
    pub fn control_label(&self) -> SharedString {
        std::iter::once(&self.label)
            .chain(self.required.iter())
            .chain(self.help.iter())
            .chain(self.error.iter())
            .map(SharedString::as_str)
            .collect::<Vec<_>>()
            .join("\n")
            .into()
    }

    /// Composes a custom control. Give it control_label() and pass its real focus handle.
    pub fn control(
        self,
        focus: impl Into<Option<FocusHandle>>,
        control: impl IntoElement,
    ) -> AnyElement {
        FieldView { field: self, control: control.into_any_element(), shape: FieldShape::Control(focus.into()) }
            .into_any_element()
    }
}

impl Field {
    /// The label as a choice draws it beside its control: the text, then the
    /// web's required `*` a `gap-sm` after it. A disabled choice takes its label down with it.
    pub(crate) fn choice_label(&self, disabled: bool) -> AnyElement {
        let a = &self.appearance;
        self.resolved_size()
            .slots(FieldLayout::Inline)
            .label
            .apply(div(), a)
            .when(disabled, |label| label.text_color(a.palette().muted.gpui()))
            .flex_row()
            .min_w_0()
            .child(self.label.clone())
            .when(self.required.is_some(), |label| {
                label.child(div().ml(a.spatial().gap_sm()).child("*"))
            })
            .into_any_element()
    }

    /// Composes a Checkbox or Switch row that draws its own label, so a click
    /// on the label toggles it as the web's native `<label>` does. As the web's
    /// inline grid, help and error sit under the label: `indent` is the
    /// control's width plus the row's gap.
    pub(crate) fn choice(self, row: impl IntoElement, indent: gpui_kit::Pixels) -> AnyElement {
        FieldView { field: self, control: row.into_any_element(), shape: FieldShape::Choice(indent) }.into_any_element()
    }
}

/// What a [`FieldView`] draws beside its messages.
enum FieldShape {
    /// The label and a control, which takes the focus a click on the label gives.
    Control(Option<FocusHandle>),
    /// A row that draws its own label, with the messages this far in, under that label.
    Choice(Pixels),
}

/// A [`Field`] on screen. A message that shows up after its first render comes out from under the
/// control, and an error shakes that control at expressive and playful, as the web's Field.
#[derive(IntoElement)]
struct FieldView {
    field: Field,
    control: AnyElement,
    shape: FieldShape,
}

impl RenderOnce for FieldView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let field = self.field;
        let a = &field.appearance.for_app(cx);
        let frames = message_frames(field.id.clone(), field.help.is_some(), field.error.is_some(), a, window, cx);
        let control = shaken(self.control, frames.shake);
        let size = field.resolved_size();
        let (slots, indent) = match &self.shape {
            FieldShape::Control(_) => (size.slots(field.layout), px(0.)),
            FieldShape::Choice(indent) => (size.slots(FieldLayout::Inline), *indent),
        };
        let feedback_text = |part: &'static str, slot: &crate::specs::SpecSlot, text: SharedString, role, frame| {
            let message = slot
                .apply_text(div(), a)
                .id((field.id.clone(), part))
                .test_support()
                .role(role)
                .aria_label(text.clone())
                .ml(indent)
                .child(text)
                .into_any_element();
            arriving(message, frame)
        };
        // Beside an `md` label, the label's size in the regular weight; in the hint's ink.
        let help = field.help.clone().map(|text| feedback_text("help", &slots.help, text, Role::Label, frames.help));
        let error = field.error.clone().map(|text| feedback_text("error", &slots.error, text, Role::Alert, frames.error));
        let root = slots
            .root
            .apply(div(), a)
            .id((field.id.clone(), "field"))
            .test_support()
            .role(Role::Group)
            .aria_label(field.label.clone());
        let root = match self.shape {
            FieldShape::Choice(_) => root.child(control),
            FieldShape::Control(focus) => {
                let description = field
                    .help
                    .iter()
                    .chain(field.error.iter())
                    .map(SharedString::as_str)
                    .collect::<Vec<_>>()
                    .join("\n");
                let label = slots
                    .label
                    .apply_text(div(), a)
                    .id((field.id.clone(), "label"))
                    .test_support()
                    .child(if field.required.is_some() {
                        format!("{} *", field.label).into()
                    } else {
                        field.label.clone()
                    })
                    .when(field.disabled, |label| label.text_color(a.palette().muted.gpui()))
                    .when_some(focus, |label, focus| {
                        label.on_click(move |_, window, cx| focus.focus(window, cx))
                    });
                let root = root.when(!description.is_empty(), |el| el.aria_description(description));
                match field.layout {
                    FieldLayout::Stacked if field.label_hidden => root.child(control),
                    FieldLayout::Stacked => root.child(label).child(control),
                    FieldLayout::Inline => root.child(
                        div()
                            .min_w_0()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(size.inline_gap(a))
                            .child(control)
                            .child(label),
                    ),
                }
            }
        };
        root.children(help).children(error)
    }
}

pub(super) fn nonempty(text: SharedString) -> Option<SharedString> {
    (!text.trim().is_empty()).then_some(text)
}
