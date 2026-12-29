use super::{FieldSize, overlays::{overlay, surface_width}, spec_sizes::field_step};
use crate::{Appearance, TextRole, TypeRole as _, specs::popover as popover_spec};
use gpui_kit::{
    Anchor, AnyElement, App, ClickEvent, ElementId, FocusHandle, FontWeight,
    InteractiveElement as _, IntoElement, KeyboardButton, ParentElement as _, RenderOnce, Role,
    SharedString, StatefulInteractiveElement as _, Styled as _, Subscription, TestSupportExt as _,
    UnderlineStyle, Window,
    base::{Button, HoverCard},
    div,
    prelude::FluentBuilder as _,
    px,
};
use std::{rc::Rc, time::Duration};

type Open = Box<dyn Fn(&str, &ClickEvent, &mut Window, &mut App)>;
pub(super) type Navigate = Rc<dyn Fn(&str, &ClickEvent, &mut Window, &mut App)>;

/// A link's name, state and destination, for a part that draws it its own way.
pub(super) struct Destination {
    pub(super) id: ElementId,
    pub(super) label: SharedString,
    pub(super) disabled: bool,
    pub(super) current: bool,
    visit: Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>,
}

impl Destination {
    /// The link as a control without a look. `then` runs after a visit: a menu that closes.
    pub(super) fn control(&self, then: Option<Rc<dyn Fn(&mut Window, &mut App)>>) -> Button {
        let visit = self.visit.clone();
        Button::new(self.id.clone())
            .role(Role::Link)
            .accessibility_label(self.label.clone())
            .disabled(self.disabled)
            .aria_selected(self.current)
            .on_click(move |event, window, cx| {
                if spacebar(event) {
                    return;
                }
                visit(event, window, cx);
                if let Some(then) = &then {
                    then(window, cx);
                }
            })
    }
}

/// A link answers to Enter, not to Space.
fn spacebar(event: &ClickEvent) -> bool {
    matches!(event, ClickEvent::Keyboard(key) if key.button == KeyboardButton::Space)
}

/// A named RedDB link with a product-owned navigation strategy.
#[derive(IntoElement)]
pub struct Link {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    href: SharedString,
    open: Open,
    disabled: bool,
    current: bool,
    content: Option<AnyElement>,
    caption: bool,
    role: Option<TextRole>,
    weight: Option<FontWeight>,
}

impl Link {
    /// Creates a link. Activation passes the destination to the app's navigation handler.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        href: impl Into<SharedString>,
        open: impl Fn(&str, &ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            href: href.into(),
            open: Box::new(open),
            disabled: false,
            current: false,
            content: None,
            caption: false,
            role: None,
            weight: None,
        }
    }

    /// Disables pointer, keyboard and accessibility activation.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Marks the place the person is at, as the web's `aria-current`. A [`super::Navbar`] draws it
    /// selected, over an underline that slides there from the one it left.
    pub fn current(mut self, current: bool) -> Self {
        self.current = current;
        self
    }

    pub(super) fn destination(self) -> Destination {
        let (href, open) = (self.href, self.open);
        Destination {
            id: self.id,
            label: self.label,
            disabled: self.disabled,
            current: self.current,
            visit: Rc::new(move |event, window, cx| open(&href, event, window, cx)),
        }
    }

    /// Shows this in place of the label, which keeps naming the link.
    pub(crate) fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    /// Reads as the text it stands for, such as a card's heading, where the web's link inherits it.
    pub(crate) fn role(mut self, role: TextRole) -> Self {
        self.role = Some(role);
        self
    }

    /// The weight of the text it stands for, over its role's own.
    pub(crate) fn weight(mut self, weight: FontWeight) -> Self {
        self.weight = Some(weight);
        self
    }

    /// In muted ink until it is pointed at, at the caption's size unless it has a role.
    pub(crate) fn caption(mut self) -> Self {
        self.caption = true;
        self
    }

    fn native(self, scale: f32) -> Button {
        let appearance = &self.appearance;
        let palette = appearance.palette();
        let focus = appearance.workspace_colors().focus.gpui();
        let caption = self.caption;
        // The Spec's ink: the foreground copy colour, not the accent.
        let ink = crate::specs::link::resolve(crate::specs::link::Props {})
            .root
            .text
            .map_or(palette.ink.gpui(), |text| text.color(appearance));
        let role = self.role.unwrap_or(if caption { TextRole::Caption } else { TextRole::Body });
        let family = self.role.map_or_else(|| appearance.sans_family(), |role| appearance.text_family(role));
        // As on the web, the link keeps its line box and its pointer target reaches the
        // target floor around it: padding grows the hit area, an equal negative margin
        // keeps the layout on the line.
        let target = appearance.spatial().target_min();
        let extra = ((target - appearance.text_line_height(role)).max(px(0.)) * scale).ceil();
        let above = (extra / 2.).ceil() / scale;
        let below = (extra / 2.).floor() / scale;
        Button::new(self.id)
            .role(Role::Link)
            .accessibility_label(self.label.clone())
            .disabled(self.disabled)
            .when(self.current, |link| link.aria_selected(true))
            .pt(above)
            .pb(below)
            .mt(-above)
            .mb(-below)
            .min_w(target)
            // A web link's words start at the line's start, even where its box stretches.
            .justify_start()
            .rounded(appearance.radius())
            .font_family(family)
            .type_role(appearance, role)
            .when_some(self.weight, |link, weight| link.font_weight(weight))
            .text_color(if caption { palette.muted.gpui() } else { ink })
            .when(caption, |link| link.max_w_full())
            .underline()
            .styles(|style| style.disabled(|style| style.text_color(palette.muted.gpui())))
            .when(!self.disabled, |link| {
                link.cursor_pointer()
                    .hover(move |mut style| {
                        if caption {
                            style.text_style().color = Some(ink);
                        }
                        style.text_style().underline = Some(UnderlineStyle {
                            thickness: px(2.),
                            ..Default::default()
                        });
                        style
                    })
                    .focus_visible(move |mut style| {
                        if caption {
                            style.text_style().color = Some(ink);
                        }
                        super::motion::focus_ring(style, focus)
                    })
            })
            .on_click(move |event, window, cx| {
                if !spacebar(event) {
                    (self.open)(&self.href, event, window, cx);
                }
            })
            .child(self.content.unwrap_or_else(|| self.label.into_any_element()))
    }
}

impl RenderOnce for Link {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        self.native(window.scale_factor())
    }
}

/// Adds an anchored desktop hover preview to a link without changing its destination.
#[derive(IntoElement)]
pub struct LinkPreview {
    id: ElementId,
    link: Link,
    label: SharedString,
    content: AnyElement,
    size: FieldSize,
    anchor: Anchor,
    open_delay: Duration,
    close_delay: Duration,
}

impl LinkPreview {
    /// Gives the supplemental panel an accessible name. Its identity is `(id, "panel")`.
    /// Supply noninteractive preview content. The wrapped link keeps its own ID.
    pub fn new(
        id: impl Into<ElementId>,
        link: Link,
        label: impl Into<SharedString>,
        content: impl IntoElement,
    ) -> Self {
        Self {
            id: id.into(),
            link,
            label: label.into(),
            content: content.into_any_element(),
            size: FieldSize::default(),
            anchor: Anchor::BottomCenter,
            open_delay: Duration::from_millis(700),
            close_delay: Duration::from_millis(300),
        }
    }

    /// The preview's size, its width and inset: from `Xs` (192px) to `Xl` (512px), `Md` (320px) by
    /// default. The inset follows Density.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    /// Sets the GPUI Kit anchor. The default attaches the bottom of the panel above the link.
    pub fn anchor(mut self, anchor: Anchor) -> Self {
        self.anchor = anchor;
        self
    }

    /// Overrides the desktop hover timings, which default to 700 ms and 300 ms.
    pub fn delays(mut self, open: Duration, close: Duration) -> Self {
        self.open_delay = open;
        self.close_delay = close;
        self
    }
}

struct PreviewState {
    focus: FocusHandle,
    open: bool,
    hovering_trigger: bool,
    dismissed: bool,
    generation: usize,
    _escape: Subscription,
}

impl RenderOnce for LinkPreview {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        if self.link.disabled || gpui_kit::base::is_mobile() {
            return self.link.into_any_element();
        }
        let state = window.use_keyed_state((self.id.clone(), "preview-state"), cx, |window, cx| {
            let window_id = window.window_handle();
            let escape =
                cx.observe_keystrokes(move |state: &mut PreviewState, event, window, cx| {
                    if window.window_handle() == window_id
                        && state.open
                        && event.keystroke.key == "escape"
                    {
                        state.open = false;
                        state.dismissed = state.hovering_trigger;
                        state.generation += 1;
                        cx.notify();
                    }
                });
            PreviewState {
                focus: cx.focus_handle(),
                open: false,
                hovering_trigger: false,
                dismissed: false,
                generation: 0,
                _escape: escape,
            }
        });
        let appearance = self.link.appearance.for_app(cx);
        let panel_id = (self.id.clone(), "panel");
        let surface_id = (self.id.clone(), "surface");
        let preview = state.read(cx);
        let generation = preview.generation;
        let trigger = self.link.native(window.scale_factor()).track_focus(&preview.focus);
        let reset = state.clone();
        // Remount the hover state after Escape so a pointer left in the
        // removed panel cannot keep the next preview open.
        let content = if preview.dismissed {
            trigger.into_any_element()
        } else {
            HoverCard::new(("hover-card", generation))
                .anchor(self.anchor)
                .open_delay(self.open_delay)
                .close_delay(self.close_delay)
                .on_open_change(move |open, _, cx| {
                    state.update(cx, |state, _| {
                        if state.generation == generation {
                            state.open = *open;
                        }
                    });
                })
                .trigger(trigger)
                .content(move |_, window, cx| {
                    // The Popover's own panel: its surface, edge, radius and each size's inset.
                    let panel = popover_spec::resolve(popover_spec::Props { size: field_step!(popover_spec, self.size) })
                        .root
                        .apply_styled(overlay(&appearance, cx), &appearance)
                        .flex_col();
                    let margin = appearance.spatial().gap_md();
                    let viewport = window.viewport_size();
                    let pop_id: ElementId = (panel_id.0.clone(), "panel-pop").into();
                    div().id(surface_id).child(super::motion::surface_pop(
                        panel
                            .id(panel_id)
                            .test_support()
                            .role(Role::Dialog)
                            .aria_label(self.label)
                            .w(surface_width(self.size).min((viewport.width - 2. * margin).max(px(1.))))
                            .max_h((viewport.height - 2. * margin).max(px(1.)))
                            .overflow_y_scroll()
                            .child(self.content),
                        pop_id,
                        &appearance,
                    ))
                })
                .into_any_element()
        };
        div()
            .id(self.id)
            .flex_none()
            .on_hover(move |hovered, _, cx| {
                reset.update(cx, |state, cx| {
                    state.hovering_trigger = *hovered;
                    if !hovered && state.dismissed {
                        state.dismissed = false;
                        cx.notify();
                    }
                });
            })
            .child(content)
            .into_any_element()
    }
}
