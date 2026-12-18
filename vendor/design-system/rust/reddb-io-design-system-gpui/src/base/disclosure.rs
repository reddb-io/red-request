use super::navigation::nav_control;
use crate::{Appearance, IconName, TextRole, specs::disclosure as disclosure_spec};
use gpui_kit::{
    AnyElement, App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _,
    TestSupportExt as _, Window,
    base::{Button, Collapsible},
    div, prelude::FluentBuilder as _, px,
};
use std::rc::Rc;

type OpenChange = Rc<dyn Fn(&bool, &mut Window, &mut App)>;

/// How a Disclosure is drawn: `Framed` (default), a bordered panel under a
/// control-height header, or the quiet `Flush`, with no frame and no inset and a
/// row-height header whose title is an eyebrow.
pub type DisclosureVariant = disclosure_spec::Variant;

/// A single expandable region with a named, keyboard-operable button.
#[derive(IntoElement)]
pub struct Disclosure {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    open: Option<bool>,
    disabled: bool,
    variant: Option<DisclosureVariant>,
    content: Option<AnyElement>,
    on_open_change: Option<OpenChange>,
}

impl Disclosure {
    /// Creates a closed disclosure. The button and region use `(id, "trigger")`
    /// and `(id, "panel")` as their identities.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            open: None,
            disabled: false,
            variant: None,
            content: None,
            on_open_change: None,
        }
    }

    /// Supplies a controlled open value. Without it the button owns the open state.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Disables activation while preserving the current open value.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets how the region is drawn: `Framed` (default) or the quiet `Flush`.
    pub fn variant(mut self, variant: DisclosureVariant) -> Self {
        self.variant = Some(variant);
        self
    }

    /// Supplies the panel, which is only mounted while expanded.
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    /// Reports the next open value when the user activates the button.
    pub fn on_open_change(
        mut self,
        change: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(change));
        self
    }
}

impl RenderOnce for Disclosure {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let appearance = &self.appearance.for_app(cx);
        let local = self
            .open
            .is_none()
            .then(|| window.use_keyed_state((self.id.clone(), "open"), cx, |_, _| false));
        let open = self
            .open
            .unwrap_or_else(|| local.as_ref().is_some_and(|state| *state.read(cx)));
        let rule = appearance
            .system
            .tokens
            .measure_colors(appearance.scheme())
            .muted_surface
            .gpui();
        // The Spec owns the flush header's row height, eyebrow role, muted ink
        // and missing inset, and the panel's inset, the same as the web recipe.
        let variant = self.variant.unwrap_or(if appearance.quiet_defaults() { DisclosureVariant::Flush } else { DisclosureVariant::Framed });
        let slots = disclosure_spec::resolve(disclosure_spec::Props { variant });
        let flush = variant == DisclosureVariant::Flush;
        let ink = appearance.palette().ink.gpui();
        let icon = if open {
            IconName::ChevronUp
        } else {
            IconName::ChevronDown
        };
        let trigger = nav_control(
            Button::new((self.id.clone(), "trigger"))
                .accessibility_label(self.label.clone())
                .aria_expanded(open)
                .disabled(self.disabled),
            appearance,
            if flush { self.label.to_uppercase().into() } else { self.label.clone() },
            false,
            self.disabled,
        )
        .when(flush, |trigger| {
            // A flush header changes only its ink under a pointer.
            slots
                .trigger
                .apply_styled(trigger, appearance)
                .rounded(px(0.))
                .hover(move |style| style.text_color(ink))
        })
        .w_full()
        .justify_between()
        .gap(appearance.spatial().gap_md())
        .child(
            div()
                .flex_shrink_0()
                .text_color(appearance.palette().muted.gpui())
                .child(icon.render(appearance.text_size(appearance.label_role()))),
        )
        .on_click(move |_, window, cx| {
            let next = local.as_ref().map_or(!open, |state| {
                state.update(cx, |current, cx| {
                    *current = !*current;
                    cx.notify();
                    *current
                })
            });
            if let Some(change) = &self.on_open_change {
                change(&next, window, cx);
            }
        });
        Collapsible::new()
            .open(open)
            .flex()
            .flex_col()
            .min_w_0()
            .when(!flush, |root| {
                root.border_1().border_color(rule).rounded(appearance.radius())
            })
            .child(trigger)
            .content(super::motion::slide_reveal(
                slots
                    .content
                    .apply(appearance.text(TextRole::Body), appearance)
                    .id((self.id.clone(), "panel"))
                    .test_support()
                    .role(Role::Region)
                    .aria_label(self.label)
                    .min_w_0()
                    .flex_col()
                    .when(!flush, |panel| panel.border_t_1().border_color(rule))
                    .children(self.content),
                (self.id, "panel-reveal"),
                appearance,
                px(0.),
                px(-4.),
            ))
    }
}
