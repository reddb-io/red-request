use super::{
    Button, ButtonVariant, Dialog, DialogSize, FieldSize, SnackbarPosition, ToastQueue, Tone, feedback, layer,
    motion::{LayoutFlip, layout_flip_item, text_arrival},
    spec_sizes::field_step,
};
use crate::{Appearance, ContainerStep, ControlSize, specs::notification as notification_spec};
use gpui_kit::{
    AnyElement, App, ClickEvent, Context, Div, ElementId, Entity, FocusHandle, InteractiveElement as _, IntoElement,
    MouseButton, ParentElement, RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _,
    Subscription, TestSupportExt as _, Window, div, prelude::FluentBuilder as _, px,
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
    size: FieldSize,
    dismiss_label: SharedString,
    children: crate::Children,
    on_dismiss: Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>>,
}

/// How wide a toast of each size is at most, the web's `max-w-2xs` to `max-w-lg`.
fn reach(size: FieldSize) -> ContainerStep {
    match size {
        FieldSize::Xs => ContainerStep::TwoXs,
        FieldSize::Sm => ContainerStep::Xs,
        FieldSize::Md => ContainerStep::Sm,
        FieldSize::Lg => ContainerStep::Md,
        FieldSize::Xl => ContainerStep::Lg,
    }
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
            size: FieldSize::Md,
            dismiss_label: "Dismiss".into(),
            children: crate::Children::new(),
            on_dismiss: None,
        }
    }

    /// The size of the card, its text and its dismissal control, relative to Density. Defaults
    /// to `Md`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    /// What the dismissal control says and is called.
    pub fn dismiss_label(mut self, label: impl Into<SharedString>) -> Self {
        self.dismiss_label = label.into();
        self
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

/// The detail under the title and the description, such as an action.
impl ParentElement for Notification {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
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
    fn render_on_plane(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance.for_app(cx);
        // One card, as the web's: the Spec owns each size's geometry and type
        // roles, Alert's frame, and the tone colours it as Alert does. A neutral
        // card is ink on the muted surface with a transparent edge.
        let slots = notification_spec::resolve(notification_spec::Props { size: field_step!(notification_spec, self.size) });
        let c = feedback::colors(a, self.tone);
        let neutral = matches!(self.tone, Tone::Neutral);
        let ink = c.foreground.gpui();
        // A description takes the tone's foreground on a toned card, never
        // neutral grey on a coloured ground, and `ink-muted` on the neutral one.
        let quiet = if neutral { a.palette().muted.gpui() } else { ink };

        // Words that change while the card is up ("Uploading" turned "Uploaded") come in as an
        // arriving row does; the card around them keeps still.
        let said = text_arrival((self.id.clone(), "title-text").into(), &self.title, a, window, cx);
        let detail = self.description.as_deref().unwrap_or_default();
        let detailed = text_arrival((self.id.clone(), "description-text").into(), detail, a, window, cx);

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
            .child(
                slots
                    .title
                    .apply_text(div(), a)
                    .text_color(ink)
                    .when_some(said, |title, frame| title.relative().top(frame.offset).opacity(frame.opacity))
                    .child(self.title),
            );
        if let Some(desc) = self.description {
            copy = copy.child(
                slots
                    .description
                    .apply_text(div(), a)
                    .text_color(quiet)
                    .when_some(detailed, |detail, frame| detail.relative().top(frame.offset).opacity(frame.opacity))
                    .child(desc),
            );
        }
        if !self.children.is_empty() {
            copy = copy.child(slots.description.apply(div(), a).flex_col().items_start().text_color(quiet).children(self.children));
        }

        let mut card = slots
            .root
            .apply(div(), a)
            .id(self.id.clone())
            .test_support()
            .max_w(a.container(reach(self.size)))
            .bg(c.surface.gpui())
            .border_color(if neutral { gpui_kit::transparent_black() } else { c.border.gpui() })
            .child(copy);

        if let Some(dismiss) = self.on_dismiss {
            card = card.child(
                slots.dismiss.apply(div(), a).child(
                    Button::new(a, (self.id.clone(), "dismiss"), self.dismiss_label)
                        .variant(ButtonVariant::Ghost)
                        .size(self.size.header())
                        .on_click(move |ev, win, cx| dismiss(ev, win, cx)),
                ),
            );
        }
        super::motion::slide_reveal(card, (self.id, "enter"), a, px(0.), px(10.))
    }
}

/// The one region where toasts appear: those of a [`ToastQueue`], and any `child` it is given.
///
/// The toasts of a queue that stay slide to their new places as one joins or leaves, and their
/// clocks stop while the pointer or the keyboard is on them, or the window is not in front.
/// A positioned stack is drawn over everything the window opens, a Dialog and an expanded
/// panel included, as the web's. Place it in the element that fills the window.
#[derive(IntoElement)]
pub struct Toaster {
    appearance: Appearance,
    queue: Option<Entity<ToastQueue>>,
    label: SharedString,
    dismiss_label: SharedString,
    size: FieldSize,
    position: SnackbarPosition,
    children: crate::Children,
}

/// What the region keeps between frames: who is on it, and the queue it hears.
struct Region {
    parts: FocusHandle,
    /// The toast the pointer is on.
    hovered: Option<SharedString>,
    /// The toasts drawn last.
    shown: Vec<SharedString>,
    was_active: bool,
    _heard: Subscription,
}

impl Region {
    fn of(queue: &Entity<ToastQueue>, window: &mut Window, cx: &mut App) -> Entity<Self> {
        let heard = queue.clone();
        window.use_keyed_state(("toaster", queue.entity_id()), cx, move |_, cx: &mut Context<Self>| Self {
            parts: cx.focus_handle(),
            hovered: None,
            shown: Vec::new(),
            was_active: false,
            _heard: cx.observe(&heard, |_, _, cx| cx.notify()),
        })
    }

    /// Whether a person reads or acts: the pointer or the focus is on a toast, or the window
    /// they were in is no longer in front.
    fn held(&mut self, shown: &[SharedString], window: &mut Window, cx: &App) -> bool {
        if self.shown != shown {
            self.shown = shown.to_vec();
            // The focus is read from the frame drawn last, where a toast that just left still
            // is: look again once this one is drawn.
            window.request_animation_frame();
        }
        let active = window.is_window_active();
        let focused = self.parts.contains_focused(window, cx) && !self.parts.is_focused(window);
        let hovered = self.hovered.as_ref().is_some_and(|id| shown.contains(id));
        let away = self.was_active && !active;
        self.was_active |= active;
        hovered || focused || away
    }

    /// The pointer came onto the toast `id`, or left it.
    fn hover(&mut self, id: &SharedString, inside: bool, cx: &mut Context<Self>) {
        if inside {
            self.hovered = Some(id.clone());
        } else if self.hovered.as_ref() == Some(id) {
            self.hovered = None;
        }
        cx.notify();
    }
}

impl Toaster {
    pub fn new(appearance: &Appearance) -> Self {
        Self {
            appearance: appearance.clone(),
            queue: None,
            label: "Notifications".into(),
            dismiss_label: "Dismiss".into(),
            size: FieldSize::Md,
            position: SnackbarPosition::BottomEnd,
            children: crate::Children::new(),
        }
    }

    /// The queue whose toasts the region shows.
    pub fn queue(mut self, queue: &Entity<ToastQueue>) -> Self {
        self.queue = Some(queue.clone());
        self
    }

    /// The region's name for assistive technology.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// What the dismissal control of the queue's toasts says and is called.
    pub fn dismiss_label(mut self, label: impl Into<SharedString>) -> Self {
        self.dismiss_label = label.into();
        self
    }

    /// The size of the queue's toasts and how wide the region is, relative to Density. Defaults
    /// to `Md`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    /// The queue's toasts, each drawn where it slides to.
    fn queued(
        &self,
        a: &Appearance,
        queue: &Entity<ToastQueue>,
        region: &Entity<Region>,
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<AnyElement> {
        let shown = queue.read(cx).shown();
        let keys: Vec<SharedString> = shown.iter().map(|(id, _)| id.clone()).collect();
        let held = region.update(cx, |region, cx| region.held(&keys, window, cx));
        queue.update(cx, |queue, cx| if held { queue.pause(cx) } else { queue.resume(cx) });
        let flip = window.use_keyed_state(("toaster-slide", queue.entity_id()), cx, |_, _| LayoutFlip::default());
        flip.update(cx, |flip, _| flip.begin(&keys));
        shown
            .into_iter()
            .map(|(id, toast)| {
                let leave = |queue: Entity<ToastQueue>, id: SharedString| {
                    move |cx: &mut App| queue.update(cx, |queue, cx| queue.dismiss(&id, cx))
                };
                let dismiss = leave(queue.clone(), id.clone());
                let acted = leave(queue.clone(), id.clone());
                let card = Notification::new(a, id.clone(), toast.title)
                    .tone(toast.tone)
                    .size(self.size)
                    .dismiss_label(self.dismiss_label.clone())
                    .when_some(toast.description, |card, words| card.description(words))
                    .when_some(toast.action, |card, (label, act)| {
                        card.child(
                            Button::new(a, (ElementId::from(id.clone()), "action"), label)
                                .variant(ButtonVariant::Secondary)
                                .size(self.size.header())
                                .on_click(move |_, window, cx| {
                                    act(window, cx);
                                    acted(cx);
                                }),
                        )
                    })
                    .on_dismiss(move |_, _, cx| dismiss(cx));
                let (region, over) = (region.clone(), id.clone());
                let toast = toast_box()
                    .id((ElementId::from(id.clone()), "toast"))
                    .on_hover(move |inside, _, cx| region.update(cx, |region, cx| region.hover(&over, *inside, cx)))
                    .child(card);
                layout_flip_item(flip.clone(), id, a, toast.into_any_element())
            })
            .collect()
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

/// What a toast stands in: a click on it is the toast's, never the backdrop's under it, and it
/// leaves the focus where the person works.
fn toast_box() -> Div {
    div().occlude().on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
}

impl RenderOnce for Toaster {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance.for_app(cx);
        let inset = a.spatial().inset_md();
        let own = std::mem::take(&mut self.children);
        let mut stack = div()
            .id("toaster")
            .test_support()
            .role(Role::Region)
            .aria_label(self.label.clone())
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(a.spatial().gap_md())
            .children(own.into_iter().map(|toast| toast_box().child(toast)));
        if let Some(queue) = &self.queue {
            let region = Region::of(queue, window, cx);
            let toasts = self.queued(a, queue, &region, window, cx);
            stack = stack.track_focus(&region.read(cx).parts).children(toasts);
        }
        if matches!(self.position, SnackbarPosition::Inline) {
            return stack.into_any_element();
        }
        // The region holds its own inset, as the web's: a toast is a card of its size less that.
        let row = div()
            .absolute()
            .left_0()
            .right_0()
            .p(inset)
            .flex()
            .child(stack.max_w(a.container(reach(self.size)) - inset * 2.));
        let row = match self.position {
            SnackbarPosition::TopStart | SnackbarPosition::BottomStart => row.justify_start(),
            SnackbarPosition::TopEnd | SnackbarPosition::BottomEnd => row.justify_end(),
            _ => row.justify_center(),
        };
        let row = match self.position {
            SnackbarPosition::TopStart | SnackbarPosition::TopCenter | SnackbarPosition::TopEnd => row.top_0(),
            _ => row.bottom_0(),
        };
        layer::toasts(row).into_any_element()
    }
}

/// The web's AlertDialog: a Dialog narrowed for one decision. It opens from its
/// trigger as a modal `alertdialog`, without a close control or dismissal from
/// outside, and ends on Cancel and the confirming action.
#[derive(IntoElement)]
pub struct AlertDialog {
    appearance: Appearance,
    id: ElementId,
    dialog: Dialog,
    tone: Tone,
    confirm_label: SharedString,
    cancel_label: SharedString,
    on_confirm: Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>>,
    on_cancel: Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>>,
}

impl AlertDialog {
    /// Creates a closed alert. An empty `description` shows none, as the web's optional one.
    /// Its controls have IDs `(id, "trigger")`, `(id, "cancel")` and `(id, "confirm")`.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        description: impl Into<SharedString>,
    ) -> Self {
        let id = id.into();
        let description = description.into();
        let dialog = Dialog::new(appearance, id.clone(), title).alert();
        let dialog = if description.is_empty() { dialog } else { dialog.description(description) };
        Self {
            appearance: appearance.clone(),
            id,
            dialog,
            tone: Tone::Danger,
            confirm_label: "Confirm".into(),
            cancel_label: "Cancel".into(),
            on_confirm: None,
            on_cancel: None,
        }
    }

    /// The confirming action's tone. `Danger` by default, as the web.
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

    /// Runs on the confirming action, which then closes the alert.
    pub fn on_confirm(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_confirm = Some(Rc::new(handler));
        self
    }

    /// Runs on Cancel, which then closes the alert.
    pub fn on_cancel(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_cancel = Some(Rc::new(handler));
        self
    }

    /// Renders the secondary `sm` Button that opens the alert, as the web's `triggerLabel`.
    pub fn trigger(mut self, label: impl Into<SharedString>) -> Self {
        self.dialog = self.dialog.trigger(label);
        self
    }

    /// Body content between the heading and the actions.
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.dialog = self.dialog.content(content);
        self
    }

    /// Supplies the controlled open value. Omitting this uses internal state.
    pub fn open(mut self, open: bool) -> Self {
        self.dialog = self.dialog.open(open);
        self
    }

    /// Reports requests from the trigger, Escape and the two actions.
    pub fn on_open_change(
        mut self,
        on_change: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.dialog = self.dialog.on_open_change(on_change);
        self
    }

    /// Limits the alert's width, on a narrower measure than a Dialog's from `Medium` (448px, the
    /// default) up.
    pub fn size(mut self, size: impl Into<DialogSize>) -> Self {
        self.dialog = self.dialog.size(size);
        self
    }

    /// Opens out of the [MorphSource](crate::base::MorphSource) drawn under key, as the
    /// web's `morphFrom`: a row's Delete into the alert that confirms it. The alert grows
    /// from the source's box on the settle spring × the Density's tempo, moved and
    /// clipped, never scaled. At calm, under reduced motion, or with no source drawn, it
    /// enters as it always does.
    pub fn morph_from(mut self, key: impl Into<SharedString>) -> Self {
        self.dialog = self.dialog.morph_from(key);
        self
    }
}

impl RenderOnce for AlertDialog {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = self.appearance;
        let id = self.id;
        let (tone, cancel_label, confirm_label) = (self.tone, self.cancel_label, self.confirm_label);
        let (on_cancel, on_confirm) = (self.on_cancel, self.on_confirm);
        self.dialog.actions(move |panel, _, _| {
            let cancel = {
                let panel = panel.clone();
                move |event: &ClickEvent, window: &mut Window, cx: &mut App| {
                    if let Some(cancel) = &on_cancel {
                        cancel(event, window, cx);
                    }
                    panel.dismiss(window, cx);
                }
            };
            let confirm = move |event: &ClickEvent, window: &mut Window, cx: &mut App| {
                if let Some(confirm) = &on_confirm {
                    confirm(event, window, cx);
                }
                panel.dismiss(window, cx);
            };
            // The web's decision row: Cancel, then the confirming action, both `sm`.
            div()
                .flex()
                .flex_wrap()
                .justify_end()
                .gap(a.spatial().gap_md())
                .child(
                    Button::new(&a, (id.clone(), "cancel"), cancel_label)
                        .variant(ButtonVariant::Secondary)
                        .size(ControlSize::Sm)
                        .on_click(cancel),
                )
                .child(
                    Button::new(&a, (id.clone(), "confirm"), confirm_label)
                        .variant(ButtonVariant::Primary)
                        .tone(tone)
                        .size(ControlSize::Sm)
                        .on_click(confirm),
                )
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::specs::{SpecAlign, SpecGap, SpecPadding, SpecRadius, SpecTypeRole, notification as notification_spec};

    /// One card on Alert's `md` frame by default, as the web's: `inset-md` across,
    /// `inset-sm` down, radius `md`, the dismiss control top-aligned beside the copy,
    /// and a caption-size description under a body title.
    #[test]
    fn a_notification_is_one_card_on_alerts_md_frame() {
        let slots = notification_spec::resolve(notification_spec::Props::default());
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
