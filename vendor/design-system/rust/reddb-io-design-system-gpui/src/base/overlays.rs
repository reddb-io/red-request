use super::{motion::{surface_pop, text_arrival}, navigation::nav_control, spec_sizes::field_step};
use super::{ButtonVariant, FieldSize, layer};
use crate::{Appearance, ControlSize, TypeRole as _, specs::popover as popover_spec, specs::tooltip as tooltip_spec};
use gpui_kit::{
    AnyElement, App, Bounds, ClickEvent, ElementId, Entity, FocusHandle, Focusable as _,
    FontWeight, HitboxBehavior, InteractiveElement as _, IntoElement, KeyDownEvent, MouseMoveEvent, ParentElement as _,
    Pixels, RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _,
    Subscription, TestSupportExt as _, WeakEntity, Window,
    base::{
        Align, Button, ElementExt as _, FocusTrapElement as _, POPUP_PRIORITY,
        Placement, PopoverState, Positioner,
    },
    canvas,
    component::{ActiveTheme as _, ThemeStyled as _},
    deferred, div,
    prelude::FluentBuilder as _,
    px,
};
use std::{cell::Cell, rc::Rc};

type OpenChange = Rc<dyn Fn(&bool, &mut Window, &mut App)>;
type Surface = Box<dyn FnOnce(PopoverPanel, &mut Window, &mut App) -> AnyElement>;
type Click = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// A handle for a control inside a popover to dismiss that popover.
#[derive(Clone)]
pub struct PopoverPanel(WeakEntity<PopoverState>);

impl PopoverPanel {
    /// Dismisses the current panel and restores the previous focus when focus is inside.
    pub fn dismiss(&self, window: &mut Window, cx: &mut App) {
        let _ = self.0.update(cx, |state, cx| state.dismiss(window, cx));
    }
}

/// The width of an anchored panel at each size, as the web's Popover and LinkPreview.
pub(super) fn surface_width(size: FieldSize) -> Pixels {
    px(match size {
        FieldSize::Xs => 192.,
        FieldSize::Sm => 256.,
        FieldSize::Md => 320.,
        FieldSize::Lg => 384.,
        FieldSize::Xl => 512.,
    })
}

/// An anchored, labeled dialog with a RedDB Button trigger.
#[derive(IntoElement)]
pub struct Popover {
    appearance: Appearance,
    id: ElementId,
    trigger_label: SharedString,
    trigger_icon: Option<gpui_kit::component::Icon>,
    content_label: SharedString,
    content: Option<Surface>,
    field: Option<AnyElement>,
    content_size: FieldSize,
    width: Option<Pixels>,
    hugs: bool,
    inset: Option<Pixels>,
    open: Option<bool>,
    disabled: bool,
    placement: Placement,
    align: Align,
    side_offset: Option<Pixels>,
    collision_padding: Option<Pixels>,
    trap_focus: bool,
    variant: Option<ButtonVariant>,
    size: Option<ControlSize>,
    outside_closes: bool,
    on_open_change: Option<OpenChange>,
}

impl Popover {
    /// Creates a popover. The observed trigger and panel use the IDs
    /// `(id, "trigger")` and `(id, "panel")`, respectively.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        trigger_label: impl Into<SharedString>,
        content_label: impl Into<SharedString>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            trigger_label: trigger_label.into(),
            trigger_icon: None,
            content_label: content_label.into(),
            content: None,
            field: None,
            content_size: FieldSize::default(),
            width: None,
            hugs: false,
            inset: None,
            open: None,
            disabled: false,
            placement: Placement::Bottom,
            align: Align::Start,
            side_offset: None,
            collision_padding: None,
            trap_focus: true,
            variant: None,
            size: None,
            outside_closes: true,
            on_open_change: None,
        }
    }

    /// Use a compact icon button while keeping the accessible trigger name.
    pub fn trigger_icon(mut self, icon: gpui_kit::component::Icon) -> Self {
        self.trigger_icon = Some(icon);
        self
    }

    /// Uses an existing field as the anchor. The field controls opening and focus.
    pub(crate) fn anchored_to(mut self, field: impl IntoElement, width: Pixels) -> Self {
        self.field = Some(field.into_any_element());
        self.width = Some(width);
        self
    }

    /// The panel's width, at most the window's, in place of its size's own.
    pub(crate) fn panel_width(mut self, width: Pixels) -> Self {
        self.width = Some(width);
        self
    }

    /// The panel is as wide as what it holds, up to the web Popover's limit.
    pub(crate) fn panel_hugs(mut self) -> Self {
        self.hugs = true;
        self
    }

    /// The room inside the panel's edge, in place of its size's own.
    pub(crate) fn panel_inset(mut self, inset: Pixels) -> Self {
        self.inset = Some(inset);
        self
    }

    /// Builds application-owned content on views of the open panel.
    pub fn content<E: IntoElement>(
        mut self,
        content: impl FnOnce(PopoverPanel, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.content = Some(Box::new(move |panel, window, cx| {
            content(panel, window, cx).into_any_element()
        }));
        self
    }

    /// Supplies the controlled open value. Omitting this uses local open state.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Disables the trigger. A controlled consumer may still open the panel.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Prefers a side of the trigger and an alignment along that side.
    pub fn placement(mut self, placement: Placement, align: Align) -> Self {
        self.placement = placement;
        self.align = align;
        self
    }

    /// Prefers a side of the trigger; collision handling may flip it. `Bottom` by default.
    pub fn side(mut self, side: Placement) -> Self {
        self.placement = side;
        self
    }

    /// Aligns the panel along its side. `Start` by default.
    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    /// Distance from the trigger. The region's `gap-md` by default.
    pub fn side_offset(mut self, offset: Pixels) -> Self {
        self.side_offset = Some(offset);
        self
    }

    /// Safe distance from the window's edges. The region's `gap-md` by default.
    pub fn collision_padding(mut self, padding: Pixels) -> Self {
        self.collision_padding = Some(padding);
        self
    }

    /// Keeps Tab inside the open panel. `true` by default; set false for page filters.
    pub fn trap_focus(mut self, trap: bool) -> Self {
        self.trap_focus = trap;
        self
    }

    /// The trigger Button's emphasis. `Secondary` by default, as the web.
    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = Some(variant);
        self
    }

    /// The trigger Button's size. The region's control size by default.
    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = Some(size);
        self
    }

    /// The opened panel's size, its width and inset: from `Xs` (192px) to `Xl` (512px), `Md`
    /// (320px) by default. The inset follows Density.
    pub fn content_size(mut self, size: FieldSize) -> Self {
        self.content_size = size;
        self
    }

    /// Sets whether presses outside the trigger and panel dismiss it.
    pub fn outside_closes(mut self, closes: bool) -> Self {
        self.outside_closes = closes;
        self
    }

    /// Reports user-triggered opening and dismissal. Store the value when controlling open state.
    pub fn on_open_change(
        mut self,
        change: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(change));
        self
    }
}

impl RenderOnce for Popover {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // A hint inside reads this surface's plane.
        let plane = crate::Plane::Overlay;
        crate::on_plane(plane, self.render_on_plane(window, cx))
    }
}

impl Popover {
    fn render_on_plane(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let appearance = &self.appearance.for_app(cx);
        let state = window.use_keyed_state((self.id.clone(), "popover-state"), cx, |_, cx| {
            PopoverState::new(false, cx)
        });
        state.update(cx, |state, cx| {
            state.set_on_open_change(self.on_open_change);
            if let Some(open) = self.open {
                state.sync_open(open, window, cx);
            }
        });
        let open = state.read(cx).is_open();
        let anchor =
            window.use_keyed_state(
                (self.id.clone(), "anchor"),
                cx,
                |_, _| None::<Bounds<Pixels>>,
            );
        let bounds = *anchor.read(cx);
        let trigger_focus = window
            .use_keyed_state((self.id.clone(), "trigger-focus"), cx, |_, cx| {
                cx.focus_handle()
            })
            .read(cx)
            .clone()
            .tab_index(0)
            .tab_stop(!self.disabled);
        let external = self.field.is_some();
        let trigger = self.field.unwrap_or_else(|| {
            let toggle = {
                let state = state.clone();
                let focus = trigger_focus.clone();
                move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                    state.update(cx, |state, cx| {
                        if !state.is_open() {
                            focus.focus(window, cx);
                        }
                        state.toggle_open(window, cx);
                    });
                }
            };
            if let Some(icon) = self.trigger_icon {
                return super::IconButton::new(
                    appearance, (self.id.clone(), "trigger"), self.trigger_label, icon,
                )
                .when_some(self.variant, |button, variant| button.variant(variant))
                .when_some(self.size, |button, size| button.size(size))
                .disabled(self.disabled)
                .held(open)
                .expanded(open)
                .managed_focus(&trigger_focus, !self.disabled)
                .on_click(toggle)
                .into_any_element();
            }
            // The web's trigger: a Button, secondary unless the caller names its emphasis.
            super::Button::new(appearance, (self.id.clone(), "trigger"), self.trigger_label)
                .variant(self.variant.unwrap_or(ButtonVariant::Secondary))
                .when_some(self.size, |button, size| button.size(size))
                .disabled(self.disabled)
                .expanded(open)
                .managed_focus(&trigger_focus)
                .on_click(toggle)
                .into_any_element()
        });
        let anchored = div()
            .relative()
            .when(external, |el| el.w_full())
            .child(trigger)
            .on_prepaint(move |bounds, _, cx| {
                if *anchor.read(cx) != Some(bounds) {
                    anchor.update(cx, |current, cx| {
                        *current = Some(bounds);
                        cx.notify();
                    });
                }
            });
        let surface = open.then_some(bounds).flatten().map(|bounds| {
            let focus = state.read(cx).focus_handle(cx);
            let panel = PopoverPanel(state.downgrade());
            let content = self.content.map(|content| content(panel, window, cx));
            let margin = self.collision_padding.unwrap_or(appearance.spatial().gap_md());
            let available = window.viewport_size();
            let room = (available.width - 2. * margin).max(px(1.));
            let widest = if self.content_size == FieldSize::Xl { FieldSize::Xl } else { FieldSize::Lg };
            let width = self.width.unwrap_or(surface_width(self.content_size)).min(room);
            // The Spec owns the surface, edge, lg radius and each size's inset; the
            // content stacks as the web panel's block flow.
            let dialog = popover_spec::resolve(popover_spec::Props { size: field_step!(popover_spec, self.content_size) })
                .root
                .apply_styled(overlay(appearance, cx), appearance)
                .flex_col()
                .id((self.id.clone(), "panel"))
                .test_support()
                .role(Role::Dialog)
                .aria_label(self.content_label)
                .when(external, |panel| {
                    panel
                        .bg(appearance.palette().sunken.gpui())
                        .border_color(appearance.palette().border.gpui())
                        .text_color(appearance.palette().ink.gpui())
                })
                .tab_group()
                .track_focus(&focus)
                .key_context("PopoverContent")
                .on_action(window.listener_for(&state, PopoverState::on_action_cancel))
                .when(self.outside_closes, |dialog| {
                    let state = state.clone();
                    dialog.on_mouse_down_out(move |event, window, cx| {
                        if !bounds.contains(&event.position) {
                            state.update(cx, |state, cx| state.dismiss(window, cx));
                        }
                    })
                })
                .map(|panel| if self.hugs { panel.max_w(surface_width(widest).min(room)) } else { panel.w(width) })
                .max_h((available.height - 2. * margin).max(px(1.)))
                .when_some(self.inset, |panel, inset| panel.p(inset))
                .when(external, |panel| {
                    panel.p(appearance.spatial().gap_md() + appearance.small_gap())
                })
                .overflow_y_scroll()
                .children(content);
            let dialog = if external || !self.trap_focus {
                dialog.into_any_element()
            } else {
                dialog
                    .focus_trap((self.id.clone(), "panel"), &focus)
                    .into_any_element()
            };
            let dialog = surface_pop(div().child(dialog), (self.id.clone(), "pop"), appearance);
            let over = layer::popup();
            deferred(
                Positioner::side(bounds)
                    .placement(self.placement)
                    .align(self.align)
                    .offset(self.side_offset.unwrap_or(appearance.spatial().gap_md()))
                    .margin(margin)
                    .occlude()
                    .child(layer::within(over, dialog)),
            )
            .with_priority(over)
        });

        div()
            .id(self.id)
            .relative()
            .flex_none()
            .when(external, |el| el.w_full())
            .child(anchored)
            .children(surface)
    }
}

/// Supplemental text shown on hover or keyboard focus of a labeled RedDB trigger.
#[derive(IntoElement)]
pub struct Tooltip {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    content: SharedString,
    size: FieldSize,
    trigger: Option<AnyElement>,
    pressed: Option<bool>,
    placement: Placement,
    disabled: bool,
    on_click: Option<Click>,
}

impl Tooltip {
    /// Creates a tooltip. Its trigger has a complete name and the supplemental
    /// `content` is available to assistive technology even while the hint is closed.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        content: impl Into<SharedString>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            content: content.into(),
            size: FieldSize::default(),
            trigger: None,
            pressed: None,
            placement: Placement::Top,
            disabled: false,
            on_click: None,
        }
    }

    /// Decorates a trigger you already have, as the web's `child`: an icon Button, a
    /// link, a table cell. Hover or focus inside it shows the hint, Escape dismisses
    /// it, and the element owns its own name; `label`, `pressed` and `on_click`
    /// then belong to it instead.
    pub fn child(mut self, trigger: impl IntoElement) -> Self {
        self.trigger = Some(trigger.into_any_element());
        self
    }

    /// The hint's size, relative to Density. `Md` by default; the trigger keeps its own.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    /// Shows and announces the pressed state when the trigger is a toggle.
    pub fn pressed(mut self, pressed: bool) -> Self {
        self.pressed = Some(pressed);
        self
    }

    /// Prefers a side of the trigger, flipping when that side has insufficient room.
    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    /// Disables the trigger and its visual hint.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Handles activation of the trigger if it also performs an application action.
    pub fn on_click(
        mut self,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(click));
        self
    }
}

struct HintState {
    focus: FocusHandle,
    trigger: Option<Bounds<Pixels>>,
    popup: Rc<Cell<Option<Bounds<Pixels>>>>,
    hovered: bool,
    keyboard_focused: bool,
    dismissed: bool,
    _subscriptions: [Subscription; 3],
}

impl HintState {
    // Focus anywhere inside the trigger counts, so a decorated `child` that holds its
    // own focus shows the hint as the DS trigger does.
    fn active(&self, window: &Window, cx: &App) -> bool {
        !self.dismissed
            && (self.hovered
                || (self.focus.contains_focused(window, cx)
                    && (self.keyboard_focused || window.last_input_was_keyboard())))
    }

    fn reset_dismissal(&mut self, window: &Window, cx: &App) {
        if !self.hovered && !self.focus.contains_focused(window, cx) {
            self.dismissed = false;
        }
    }
}

fn hint_state(id: &ElementId, window: &mut Window, cx: &mut App) -> Entity<HintState> {
    window.use_keyed_state((id.clone(), "tooltip-state"), cx, |window, cx| {
        let focus = cx.focus_handle();
        let state = cx.entity().downgrade();
        let focus_in = window.on_focus_in(&focus, cx, {
            let state = state.clone();
            move |window, cx| {
                let _ = state.update(cx, |state: &mut HintState, cx| {
                    state.keyboard_focused = window.last_input_was_keyboard();
                    cx.notify();
                });
            }
        });
        let focus_out = window.on_focus_out(&focus, cx, {
            move |_, window, cx| {
                let _ = state.update(cx, |state: &mut HintState, cx| {
                    state.keyboard_focused = false;
                    state.reset_dismissal(window, cx);
                    cx.notify();
                });
            }
        });
        let window_id = window.window_handle();
        let escape = cx.observe_keystrokes(move |state: &mut HintState, event, window, cx| {
            if window.window_handle() == window_id
                && event.keystroke.key == "escape"
                && state.active(window, cx)
            {
                state.dismissed = true;
                cx.notify();
            }
        });
        HintState {
            focus,
            trigger: None,
            popup: Rc::new(Cell::new(None)),
            hovered: false,
            keyboard_focused: false,
            dismissed: false,
            _subscriptions: [focus_in, focus_out, escape],
        }
    })
}

impl RenderOnce for Tooltip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // A hint inside reads this surface's plane.
        let plane = crate::Plane::Overlay;
        crate::on_plane(plane, self.render_on_plane(window, cx))
    }
}

impl Tooltip {
    fn render_on_plane(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let appearance = &self.appearance.for_app(cx);
        let state = hint_state(&self.id, window, cx);
        let hint = state.read(cx);
        let active = !self.disabled && !window.last_input_was_touch() && hint.active(window, cx);
        let (anchor, popup_bounds, focus) = (hint.trigger, hint.popup.clone(), hint.focus.clone());
        // A hint that changes while it is read ("Copy" turned "Copied") comes in as an arriving row
        // does; the band around it keeps its own entrance.
        let arrival = active
            .then(|| text_arrival((self.id.clone(), "hint-text").into(), &self.content, appearance, window, cx))
            .flatten();
        let surface = active.then_some(anchor).flatten().map(|bounds| {
            let max_width =
                (window.viewport_size().width - 2. * appearance.spatial().gap_md()).max(px(1.));
            deferred(
                Positioner::side(bounds)
                    .placement(self.placement)
                    .offset(appearance.spatial().gap_md())
                    .margin(appearance.spatial().gap_md())
                    .on_position(move |position| popup_bounds.set(Some(position.bounds)))
                    .child(surface_pop(
                        // The Spec owns the band, inset, surface, edge, radius and
                        // text at each size; the overlay keeps the shadow.
                        tooltip_spec::resolve(tooltip_spec::Props { size: field_step!(tooltip_spec, self.size) })
                            .root
                            .apply_styled(overlay(appearance, cx), appearance)
                            .id((self.id.clone(), "hint"))
                            .test_support()
                            .role(Role::Tooltip)
                            .aria_label(self.content.clone())
                            .max_w(max_width)
                            .child(
                                div()
                                    .id((self.id.clone(), "words"))
                                    .test_support()
                                    .min_w_0()
                                    .when_some(arrival, |words, frame| {
                                        words.relative().top(frame.offset).opacity(frame.opacity)
                                    })
                                    .child(self.content.clone()),
                            ),
                        (self.id.clone(), "hint-pop"),
                        appearance,
                    )),
            )
            .with_priority(POPUP_PRIORITY * 2)
        });
        let disabled = self.disabled;
        // Escape dismisses the open hint before the trigger hears it.
        let escape = {
            let state = state.clone();
            move |event: &KeyDownEvent, window: &mut Window, cx: &mut App| {
                if event.keystroke.key == "escape" && state.read(cx).active(window, cx) {
                    state.update(cx, |state, cx| {
                        state.dismissed = true;
                        cx.notify();
                    });
                    cx.stop_propagation();
                }
            }
        };
        let tracker = hover_tracker(state.clone(), disabled);
        let trigger = match self.trigger {
            // A decorated trigger keeps its own name and focus; the wrapper hears
            // focus inside it and the pointer over it.
            Some(child) => div()
                .id((self.id.clone(), "trigger"))
                .relative()
                .flex()
                .track_focus(&focus)
                .when(!disabled, |trigger| trigger.on_key_down(escape))
                .child(child)
                .child(tracker)
                .into_any_element(),
            None => {
                let trigger = Button::new((self.id.clone(), "trigger"))
                    .accessibility_label(self.label.clone())
                    .disabled(disabled)
                    .track_focus(&focus)
                    .aria_description(self.content);
                let trigger = trigger.when_some(self.pressed, |button, pressed| {
                    use gpui_kit::accesskit::Toggled;
                    button.aria_toggled(if pressed {
                        Toggled::True
                    } else {
                        Toggled::False
                    })
                });
                nav_control(
                    trigger,
                    appearance,
                    self.label,
                    self.pressed.unwrap_or(false),
                    disabled,
                )
                .when_some(self.on_click, |trigger, click| trigger.on_click(click))
                .when(!disabled, |trigger| trigger.on_key_down(escape))
                .child(tracker)
                .into_any_element()
            }
        };
        // Inline, as the web's `inline-flex` root: the trigger keeps its own width.
        div()
            .id(self.id)
            .flex()
            .flex_none()
            .child(trigger)
            .children(surface)
    }
}

/// Fills the trigger: records its bounds for the Positioner and keeps `hovered`
/// while the pointer is over the trigger or crossing to the open hint.
fn hover_tracker(state: Entity<HintState>, disabled: bool) -> impl IntoElement {
    canvas(
        {
            let state = state.clone();
            move |bounds, window, cx| {
                if state.read(cx).trigger != Some(bounds) {
                    state.update(cx, |state, cx| {
                        state.trigger = Some(bounds);
                        cx.notify();
                    });
                }
                window.insert_hitbox(bounds, HitboxBehavior::Normal)
            }
        },
        move |_, hitbox, window, _| {
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                if !phase.bubble() {
                    return;
                }
                let hint = state.read(cx);
                // The space between trigger and popup remains hoverable
                // so crossing the gap does not dismiss the hint.
                let reaches_popup = hint.active(window, cx)
                    && hint.trigger.zip(hint.popup.get()).is_some_and(
                        |(trigger, popup)| trigger.union(&popup).contains(&event.position),
                    );
                let hovered = !disabled
                    && !window.last_input_was_touch()
                    && (hitbox.is_hovered(window) || reaches_popup);
                if hint.hovered != hovered {
                    state.update(cx, |hint, cx| {
                        if !hint.focus.contains_focused(window, cx) {
                            hint.dismissed = false;
                        }
                        hint.hovered = hovered;
                        cx.notify();
                    });
                }
            });
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

pub(crate) fn overlay(appearance: &Appearance, cx: &App) -> gpui_kit::Div {
    div()
        .popover_style(cx)
        // The web's `shadow-elevation-overlay`, in place of gpui-component's own.
        .shadow(appearance.elevation_shadow(crate::Elevation::Overlay))
        .border_1()
        .border_color(cx.theme().list_active_border)
        .rounded(appearance.radius())
        .font_family(appearance.sans_family())
        .type_role_tight(appearance, appearance.label_role())
        .font_weight(FontWeight::NORMAL)
}
