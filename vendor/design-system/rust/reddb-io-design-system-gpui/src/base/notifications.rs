use super::{Button, ButtonVariant, SnackbarPosition, Tone, feedback, typography::Text};
use crate::{Appearance, ControlSize, TextRole, specs::notification as notification_spec};
use gpui_kit::{
    AnyElement, App, ClickEvent, ElementId, InteractiveElement as _, IntoElement,
    ParentElement, RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _,
    TestSupportExt as _, Window, div, px,
};
use std::rc::Rc;

/// Structured notification card with tone, title, description, and optional dismiss/action.
#[derive(IntoElement)]
pub struct Notification {
    appearance: Appearance,
    id: ElementId,
    title: SharedString,
    description: Option<SharedString>,
    tone: Tone,
    on_dismiss: Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>>,
}

impl Notification {
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            title: title.into(),
            description: None,
            tone: Tone::Neutral,
            on_dismiss: None,
        }
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    pub fn on_dismiss(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_dismiss = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Notification {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // A hint inside reads this surface's plane.
        // The web Notification is an Alert with a dismiss control: a toned
        // surface in every tone, so a hint inside reads it as Alert's does.
        let plane = crate::Plane::Tinted;
        crate::on_plane(plane, self.render_on_plane(window, cx))
    }
}

impl Notification {
    fn render_on_plane(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance.for_app(cx);
        // One card, as the web's: the Spec owns its geometry and type roles,
        // Alert's `md` frame, and the tone colours it as Alert does. A neutral
        // card is ink on the muted surface with a transparent edge.
        let slots = notification_spec::resolve(notification_spec::Props {});
        let c = feedback::colors(a, self.tone);
        let neutral = matches!(self.tone, Tone::Neutral);
        let ink = c.foreground.gpui();
        // A description takes the tone's foreground on a toned card, never
        // neutral grey on a coloured ground, and `ink-muted` on the neutral one.
        let quiet = if neutral { a.palette().muted.gpui() } else { ink };

        // The copy is the announcement; the dismiss control sits beside it,
        // outside, so it is never announced.
        let mut copy = slots
            .copy
            .apply(div(), a)
            .id((self.id.clone(), "announcement"))
            .test_support()
            .role(if matches!(self.tone, Tone::Danger) {
                Role::Alert
            } else {
                Role::Status
            })
            .aria_label(self.title.clone())
            .child(slots.title.apply_text(div(), a).text_color(ink).child(self.title));
        if let Some(desc) = self.description {
            copy = copy.child(slots.description.apply_text(div(), a).text_color(quiet).child(desc));
        }

        let mut card = slots
            .root
            .apply(div(), a)
            .id(self.id.clone())
            .test_support()
            // At most the `sm` container wide, as the web's `max-w-sm`.
            .max_w(a.container(crate::ContainerStep::Sm))
            .bg(c.surface.gpui())
            .border_color(if neutral { gpui_kit::transparent_black() } else { c.border.gpui() })
            .child(copy);

        if let Some(dismiss) = self.on_dismiss {
            card = card.child(
                slots.dismiss.apply(div(), a).child(
                    Button::new(a, (self.id.clone(), "dismiss"), "Dismiss")
                        .variant(ButtonVariant::Ghost)
                        .size(ControlSize::Sm)
                        .on_click(move |ev, win, cx| dismiss(ev, win, cx)),
                ),
            );
        }
        super::motion::slide_reveal(card, (self.id, "enter"), a, px(0.), px(10.))
    }
}

/// Positioned viewport stack of active toast notifications.
#[derive(IntoElement)]
pub struct Toaster {
    appearance: Appearance,
    position: SnackbarPosition,
    children: crate::Children,
}

impl Toaster {
    pub fn new(appearance: &Appearance) -> Self {
        Self {
            appearance: appearance.clone(),
            position: SnackbarPosition::BottomEnd,
            children: crate::Children::new(),
        }
    }

    pub fn position(mut self, position: SnackbarPosition) -> Self {
        self.position = position;
        self
    }
}

impl ParentElement for Toaster {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Toaster {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let inset = self.appearance.spatial().inset_md();
        let gap = self.appearance.spatial().gap_sm();
        if matches!(self.position, SnackbarPosition::Inline) {
            return div()
                .flex()
                .flex_col()
                .gap(gap)
                .children(self.children);
        }
        let stack = div()
            .absolute()
            .p(inset)
            .flex()
            .flex_col()
            .gap(gap)
            .children(self.children);
        match self.position {
            SnackbarPosition::Inline => stack,
            SnackbarPosition::TopStart => stack.top_0().left_0(),
            SnackbarPosition::TopCenter => stack.top_0().left_0().right_0().items_center(),
            SnackbarPosition::TopEnd => stack.top_0().right_0(),
            SnackbarPosition::BottomStart => stack.bottom_0().left_0(),
            SnackbarPosition::BottomCenter => stack.bottom_0().left_0().right_0().items_center(),
            SnackbarPosition::BottomEnd => stack.bottom_0().right_0(),
        }
    }
}

/// Confirmation dialog pairing title, message, and explicit cancel/confirm actions.
#[derive(IntoElement)]
pub struct AlertDialog {
    appearance: Appearance,
    id: ElementId,
    title: SharedString,
    description: SharedString,
    tone: Tone,
    confirm_label: SharedString,
    cancel_label: SharedString,
    on_confirm: Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>>,
    on_cancel: Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>>,
}

impl AlertDialog {
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        description: impl Into<SharedString>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            title: title.into(),
            description: description.into(),
            tone: Tone::Danger,
            confirm_label: "Confirm".into(),
            cancel_label: "Cancel".into(),
            on_confirm: None,
            on_cancel: None,
        }
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    pub fn confirm_label(mut self, label: impl Into<SharedString>) -> Self {
        self.confirm_label = label.into();
        self
    }

    pub fn cancel_label(mut self, label: impl Into<SharedString>) -> Self {
        self.cancel_label = label.into();
        self
    }

    pub fn on_confirm(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_confirm = Some(Rc::new(handler));
        self
    }

    pub fn on_cancel(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_cancel = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for AlertDialog {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // A hint inside reads this surface's plane.
        let plane = crate::Plane::Overlay;
        crate::on_plane(plane, self.render_on_plane(window, cx))
    }
}

impl AlertDialog {
    fn render_on_plane(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let s = a.spatial();
        let p = a.palette();
        let mut cancel_btn = Button::new(a, (self.id.clone(), "cancel"), self.cancel_label)
            .variant(ButtonVariant::Secondary);
        if let Some(cancel) = self.on_cancel {
            cancel_btn = cancel_btn.on_click(move |ev, win, cx| cancel(ev, win, cx));
        }
        let mut confirm_btn = Button::new(a, (self.id.clone(), "confirm"), self.confirm_label)
            .variant(ButtonVariant::Primary)
            .tone(self.tone);
        if let Some(confirm) = self.on_confirm {
            confirm_btn = confirm_btn.on_click(move |ev, win, cx| confirm(ev, win, cx));
        }

        div()
            .id(self.id)
            .test_support()
            .role(Role::AlertDialog)
            .aria_label(self.title.clone())
            .w_full()
            .min_w_0()
            .p(s.inset_lg())
            .rounded(a.panel_radius())
            .border_1()
            // The web AlertDialog is a Dialog: the overlay plane and its edge.
            .border_color(p.overlay_border().gpui())
            .bg(p.overlay().gpui())
            .flex()
            .flex_col()
            .gap(s.layout_gap_sm())
            .child(
                a.text(TextRole::Heading)
                    .text_color(p.ink.gpui())
                    .child(self.title),
            )
            .child(Text::new(a, self.description).muted(true))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .justify_end()
                    .gap(s.gap_sm())
                    .child(cancel_btn)
                    .child(confirm_btn),
            )
    }
}

#[cfg(test)]
mod tests {
    use crate::specs::{SpecAlign, SpecGap, SpecPadding, SpecRadius, SpecTypeRole, notification as notification_spec};

    /// One card on Alert's `md` frame, as the web's: `inset-md` across, `inset-sm`
    /// down, radius `md`, the dismiss control top-aligned beside the copy, and a
    /// caption-size description under a body title.
    #[test]
    fn a_notification_is_one_card_on_alerts_md_frame() {
        let slots = notification_spec::resolve(notification_spec::Props {});
        assert_eq!(slots.root.padding_x, Some(SpecPadding::Md));
        assert_eq!(slots.root.padding_y, Some(SpecPadding::Sm));
        assert_eq!(slots.root.radius, Some(SpecRadius::Md));
        assert_eq!(slots.root.align, Some(SpecAlign::Start));
        assert_eq!(slots.root.gap, Some(SpecGap::Md));
        assert_eq!(slots.copy.grow, Some(true));
        assert_eq!(slots.dismiss.shrink, Some(false));
        assert_eq!(slots.title.type_role, Some(SpecTypeRole::Body));
        assert_eq!(slots.description.type_role, Some(SpecTypeRole::Caption));
    }
}
