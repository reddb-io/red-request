//! One row of joined controls, such as an address bar: a leading Select, the
//! Input that takes the rest of the row and a trailing Button. Each part keeps
//! its own frame at the group's size; neighbours share one edge, as on the web.

use super::{Button, Input, InputSize, SelectSize, SelectionField};
use crate::{Appearance, ControlSize, specs::input_group as spec};
use gpui_kit::{
    App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, Role,
    SharedString, StatefulInteractiveElement as _, Styled, TestSupportExt as _, Window, div,
    prelude::FluentBuilder as _, px,
};

/// An InputGroup's size, relative to Density: `Xs`, `Sm`, `Md`, `Lg` or `Xl`. Every
/// part takes it unless it names its own; the Button stops at `Sm` and takes
/// the field's height at `Xs`.
pub type InputGroupSize = spec::Size;

impl From<ControlSize> for InputGroupSize {
    fn from(size: ControlSize) -> Self {
        // InputGroup draws `xs`–`xl`: smaller steps take `xs`, larger take `xl`.
        match size {
            ControlSize::ThreeXs | ControlSize::TwoXs | ControlSize::Xs => Self::Xs,
            ControlSize::Sm => Self::Sm,
            ControlSize::Md => Self::Md,
            ControlSize::Lg => Self::Lg,
            ControlSize::Xl | ControlSize::TwoXl => Self::Xl,
        }
    }
}

/// Which sides of a part meet a neighbour: those corners square off, and a
/// part with a neighbour before it overlaps that neighbour's edge.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct Join {
    pub start: bool,
    pub end: bool,
}

impl Join {
    pub(crate) fn apply<E: Styled>(self, mut el: E) -> E {
        let zero = || Some(px(0.).into());
        let style = el.style();
        if self.start {
            style.corner_radii.top_left = zero();
            style.corner_radii.bottom_left = zero();
        }
        if self.end {
            style.corner_radii.top_right = zero();
            style.corner_radii.bottom_right = zero();
        }
        if self.start { el.ml(px(-1.)) } else { el }
    }
}

/// One row of joined controls with one accessible name, such as `Request`.
#[derive(IntoElement)]
pub struct InputGroup {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    size: Option<InputGroupSize>,
    mono: bool,
    addon: Option<SelectionField>,
    field: Option<Input>,
    action: Option<Button>,
}

impl InputGroup {
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            size: None,
            mono: false,
            addon: None,
            field: None,
            action: None,
        }
    }

    /// Sets the size: `Xs`, `Sm`, `Md`, `Lg` or `Xl`. A `ControlSize` converts; unset follows the region's control size.
    pub fn size(mut self, size: impl Into<InputGroupSize>) -> Self {
        self.size = Some(size.into());
        self
    }

    /// Writes the field in the Code role's family, for a URL or a query; the field's own
    /// `Input::mono` wins.
    pub fn mono(mut self, mono: bool) -> Self {
        self.mono = mono;
        self
    }

    /// The leading Select, such as the request method. It draws without its visible label.
    pub fn addon(mut self, select: SelectionField) -> Self {
        self.addon = Some(select);
        self
    }

    /// The Input that takes the rest of the row, such as the URL.
    pub fn field(mut self, input: Input) -> Self {
        self.field = Some(input);
        self
    }

    /// The trailing Button, such as Send.
    pub fn action(mut self, button: Button) -> Self {
        self.action = Some(button);
        self
    }
}

impl RenderOnce for InputGroup {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let size = self.size.unwrap_or_else(|| a.control_size().into());
        let slots = spec::resolve(spec::Props { size });
        let (has_addon, has_field, has_action) =
            (self.addon.is_some(), self.field.is_some(), self.action.is_some());
        let (field_size, select_size, button_size) = match size {
            InputGroupSize::Xs => (InputSize::Xs, SelectSize::Xs, ControlSize::Sm),
            InputGroupSize::Sm => (InputSize::Sm, SelectSize::Sm, ControlSize::Sm),
            InputGroupSize::Md => (InputSize::Md, SelectSize::Md, ControlSize::Md),
            InputGroupSize::Lg => (InputSize::Lg, SelectSize::Lg, ControlSize::Lg),
            InputGroupSize::Xl => (InputSize::Xl, SelectSize::Xl, ControlSize::Xl),
        };
        let addon = self.addon.map(|select| {
            let select = select
                .default_size(select_size)
                .inline(true)
                .join(Join { start: false, end: has_field || has_action });
            slots.addon.apply(div(), a).flex_none().child(select)
        });
        let field = self.field.map(|input| {
            input
                .default_size(field_size)
                .default_mono(self.mono)
                .group_part(slots.field, Join { start: has_addon, end: has_action })
        });
        let action = self.action.map(|button| {
            let button = slots.action.apply_styled(button.default_size(button_size), a).flex_none();
            let button = Join { start: has_addon || has_field, end: false }.apply(button);
            // Button stops at `Sm`; at `Xs` it takes the field's height.
            button.when(size == InputGroupSize::Xs, |button| {
                button.h(a.spatial().control_height_xs())
            })
        });
        slots
            .root
            .apply(div(), a)
            .id(self.id)
            .test_support()
            .role(Role::Group)
            .aria_label(self.label)
            .children(addon)
            .children(field)
            .children(action)
    }
}
