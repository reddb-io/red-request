use super::field::{FieldLayout, FieldSize};
use super::motion::{arriving, message_frames, shaken};
use crate::{Appearance, specs::fieldset as fieldset_spec};
use gpui_kit::{
    AnyElement, App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _,
    TestSupportExt as _, Window, component::group_box::GroupBox, div, prelude::FluentBuilder as _,
};

/// State a Fieldset supplies when building its controls.
#[derive(Clone)]
pub struct FieldsetContext {
    appearance: Appearance,
    disabled: bool,
    has_error: bool,
    description: Option<SharedString>,
}

impl FieldsetContext {
    /// The group's appearance, carrying the size a sized Fieldset gives its controls.
    pub fn appearance(&self) -> &Appearance {
        &self.appearance
    }

    /// Passes the group-disabled state to a native control.
    pub fn disabled(&self) -> bool {
        self.disabled
    }

    /// Reports that the group has a validation error.
    pub fn has_error(&self) -> bool {
        self.has_error
    }

    /// Supplies the combined help and error to controls that accept a description.
    pub fn description(&self) -> Option<&SharedString> {
        self.description.as_ref()
    }
}

type Controls = Box<dyn FnOnce(FieldsetContext) -> Vec<AnyElement>>;

/// A named group for related controls, with a visible legend and optional feedback.
#[derive(IntoElement)]
pub struct Fieldset {
    appearance: Appearance,
    id: ElementId,
    legend: SharedString,
    help: Option<SharedString>,
    error: Option<SharedString>,
    disabled: bool,
    size: Option<FieldSize>,
    controls: Option<Controls>,
}

impl Fieldset {
    /// Creates a group whose visible legend is also its accessible name.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        legend: impl Into<SharedString>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            legend: legend.into(),
            help: None,
            error: None,
            disabled: false,
            size: None,
            controls: None,
        }
    }

    /// Size of the legend, the rhythm, the help and the error relative to Density. Defaults to
    /// the enclosing group's. The controls take it too when they are built with
    /// [`FieldsetContext::appearance`].
    pub fn size(mut self, size: FieldSize) -> Self {
        self.appearance = self.appearance.with_control_size(size.controls());
        self.size = Some(size);
        self
    }

    /// Shows supplemental help below the controls and includes it in the group description.
    pub fn help(mut self, help: impl Into<SharedString>) -> Self {
        self.help = nonempty(help.into());
        self
    }

    /// Shows a danger-colored validation message with the accessible Alert role.
    pub fn error(mut self, error: impl Into<SharedString>) -> Self {
        self.error = nonempty(error.into());
        self
    }

    /// Dims the legend and passes the disabled state to the control builder.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Builds controls in order. The Fieldset spaces them using the current Density.
    /// Use the provided state to disable or describe each applicable control.
    pub fn controls<E: IntoElement, I: IntoIterator<Item = E>>(
        mut self,
        controls: impl FnOnce(FieldsetContext) -> I + 'static,
    ) -> Self {
        self.controls = Some(Box::new(move |context| {
            controls(context)
                .into_iter()
                .map(IntoElement::into_any_element)
                .collect()
        }));
        self
    }
}

impl RenderOnce for Fieldset {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let appearance = &self.appearance;
        // A message that shows up after the first render comes out from under the controls.
        let motion = appearance.for_app(cx);
        let frames = message_frames(self.id.clone(), self.help.is_some(), self.error.is_some(), &motion, window, cx);
        let palette = appearance.palette();
        // The Spec owns the legend's role and ink and the group's rhythm at each size, the same
        // as the web recipe.
        let size = self
            .size
            .unwrap_or_else(|| FieldSize::under(appearance.control_size()));
        let slots = slots(size);
        let gap = slots
            .root
            .resolve_gap(appearance)
            .unwrap_or_else(|| appearance.spatial().layout_gap_sm());
        let description = match (&self.help, &self.error) {
            (Some(help), Some(error)) => Some(format!("{help}\n{error}").into()),
            (help, error) => help.clone().or_else(|| error.clone()),
        };
        let context = FieldsetContext {
            appearance: appearance.clone(),
            disabled: self.disabled,
            has_error: self.error.is_some(),
            description: description.clone(),
        };
        let legend = slots
            .legend
            .apply_styled(div(), appearance)
            .text_color(
                if self.disabled {
                    palette.muted
                } else {
                    palette.ink
                }
                .gpui(),
            )
            .child(self.legend.clone());
        let body = div()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(gap)
            .children(
                self.controls
                    .map_or_else(Vec::new, |controls| controls(context))
                    .into_iter()
                    .map(|control| shaken(control, frames.shake)),
            )
            .children(self.help.map(|help| arriving(help_text(appearance, &self.id, size, help), frames.help)))
            .children(
                self.error
                    .map(|error| arriving(error_text(appearance, &self.id, size, error), frames.error)),
            );
        div()
            .id(self.id)
            .test_support()
            .role(Role::Group)
            .aria_label(self.legend)
            .when_some(description, |group, text| group.aria_description(text))
            .w_full()
            .min_w_0()
            .font_family(appearance.sans_family())
            .child(GroupBox::new().min_w_0().gap(gap).title(legend).child(body))
    }
}

/// The Fieldset Spec's parts at a size, which a RadioGroup's own legend reads too.
pub(crate) fn slots(size: FieldSize) -> fieldset_spec::Slots {
    fieldset_spec::resolve(fieldset_spec::Props {
        size: match size {
            FieldSize::Xs => fieldset_spec::Size::Xs,
            FieldSize::Sm => fieldset_spec::Size::Sm,
            FieldSize::Md => fieldset_spec::Size::Md,
            FieldSize::Lg => fieldset_spec::Size::Lg,
            FieldSize::Xl => fieldset_spec::Size::Xl,
        },
    })
}

/// A group's help under its controls: Field's help slot at the group's size, as the web's
/// `field({ size }).help()`.
pub(crate) fn help_text(
    appearance: &Appearance,
    id: &ElementId,
    size: FieldSize,
    help: SharedString,
) -> AnyElement {
    feedback(
        appearance,
        id,
        "help",
        &size.slots(FieldLayout::Stacked).help,
        help,
        Role::Label,
    )
}

/// A group's validation message under its controls: Field's error slot (the
/// label role in danger ink), as the web's `field().error()`, announced as an
/// alert.
pub(crate) fn error_text(
    appearance: &Appearance,
    id: &ElementId,
    size: FieldSize,
    error: SharedString,
) -> AnyElement {
    feedback(
        appearance,
        id,
        "error",
        &size.slots(FieldLayout::Stacked).error,
        error,
        Role::Alert,
    )
}

fn feedback(
    appearance: &Appearance,
    id: &ElementId,
    part: &'static str,
    slot: &crate::specs::SpecSlot,
    text: SharedString,
    role: Role,
) -> AnyElement {
    slot.apply_text(div(), appearance)
        .id((id.clone(), part))
        .test_support()
        .role(role)
        .aria_label(text.clone())
        .child(text)
        .into_any_element()
}

pub(crate) fn nonempty(text: SharedString) -> Option<SharedString> {
    (!text.trim().is_empty()).then_some(text)
}
