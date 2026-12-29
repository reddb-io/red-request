use super::{ToggleButton, motion};
use crate::{Appearance, ControlSize, TextRole};
use gpui_kit::{
    AnyElement, App, ClickEvent, ElementId, InteractiveElement as _, IntoElement,
    ParentElement, RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _,
    TestSupportExt as _, Window, div, prelude::FluentBuilder as _,
};
use std::rc::Rc;

/// Accessible named navigation landmark scoping a group of navigation controls.
#[derive(IntoElement)]
pub struct NavigationScope {
    id: ElementId,
    label: SharedString,
    children: crate::Children,
}

impl NavigationScope {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            children: crate::Children::new(),
        }
    }
}

impl ParentElement for NavigationScope {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for NavigationScope {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .id(self.id)
            .test_support()
            .role(Role::Navigation)
            .aria_label(self.label)
            .min_w_0()
            .flex()
            .flex_col()
            .children(self.children)
    }
}

/// Keyboard-reachable skip-to-main-content action.
#[derive(IntoElement)]
pub struct SkipLink {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    on_activate: Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>>,
}

impl SkipLink {
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: "Skip to main content".into(),
            on_activate: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    pub fn on_activate(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_activate = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for SkipLink {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let mut el = a
            .text(TextRole::Body)
            .id(self.id)
            .test_support()
            .role(Role::Link)
            .aria_label(self.label.clone())
            .px(a.spatial().inset_sm())
            .min_h(a.spatial().target_min())
            .flex()
            .items_center()
            .text_color(a.palette().ink.gpui())
            .child(self.label);
        if let Some(handler) = self.on_activate {
            el = el.on_click(move |ev, win, cx| handler(ev, win, cx));
        }
        el
    }
}

/// A pressed-state control with two faces, one drawn at rest and one pressed, as the web's Swap.
/// The name stays the same whichever face is drawn, so a face that shows words shows words of it.
#[derive(IntoElement)]
pub struct Swap {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    button: ToggleButton,
    off: Option<AnyElement>,
    on: Option<AnyElement>,
}

impl Swap {
    /// Creates a named control showing its second face when `swapped`. With `None` it keeps its
    /// own state, starting from [`Self::default_swapped`].
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        swapped: impl Into<Option<bool>>,
    ) -> Self {
        let (id, label) = (id.into(), label.into());
        Self {
            appearance: appearance.clone(),
            button: ToggleButton::new(appearance, id.clone(), label.clone(), swapped),
            id,
            label,
            off: None,
            on: None,
        }
    }

    /// The face at rest. The label by default.
    pub fn off(mut self, face: impl IntoElement) -> Self {
        self.off = Some(face.into_any_element());
        self
    }

    /// The face when swapped. The label by default.
    pub fn on(mut self, face: impl IntoElement) -> Self {
        self.on = Some(face.into_any_element());
        self
    }

    /// The face it starts with when the application does not hold it. A later change does not
    /// replace what a person chose.
    pub fn default_swapped(mut self, swapped: bool) -> Self {
        self.button = self.button.default_pressed(swapped);
        self
    }

    /// The control's step, `ThreeXs` to `TwoXl`, relative to Density. Unset, the appearance's.
    pub fn size(mut self, size: ControlSize) -> Self {
        self.button = self.button.size(size);
        self
    }

    /// Prevents pointer, keyboard and assistive technology activation.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.button = self.button.disabled(disabled);
        self
    }

    /// Requests the other face. Store it in the owning view and redraw, unless the control keeps
    /// its own.
    pub fn on_change(mut self, change: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.button = self.button.on_change(change);
        self
    }

    /// Hears every activation, after [`Self::on_change`].
    pub fn on_click(mut self, click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.button = self.button.on_click(click);
        self
    }
}

impl RenderOnce for Swap {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance.for_app(cx);
        let button = self.button.hold(window, cx);
        let on = button.is_pressed();
        // The face a person asked for enters as a value changed in place does.
        let entering = motion::text_arrival((self.id, "face").into(), if on { "on" } else { "off" }, a, window, cx);
        let face = if on { self.on } else { self.off };
        let face = div()
            .flex()
            .items_center()
            .justify_center()
            .gap(a.spatial().gap_md())
            .when_some(entering, |face, frame| face.relative().top(frame.offset).opacity(frame.opacity))
            .child(face.unwrap_or_else(|| self.label.into_any_element()));
        button.swap(face.into_any_element())
    }
}
