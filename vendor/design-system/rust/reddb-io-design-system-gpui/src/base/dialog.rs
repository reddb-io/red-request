use super::{
    IconButton, IconSize,
    motion::{exit_progress, exit_run, without_hits},
    overlays::overlay,
};
use crate::{Appearance, ButtonStyle, ControlSize, IconName, specs::dialog as dialog_spec};
use gpui_kit::{
    Animation, AnimationExt as _, AnyElement, App, ElementId, FocusHandle,
    InteractiveElement as _, IntoElement, ParentElement as _, Pixels, RenderOnce, SharedString,
    StatefulInteractiveElement as _, Styled as _, Subscription, TestSupportExt as _, WeakEntity,
    WeakFocusHandle, Window, anchored,
    base::{Dialog as KitDialog, DialogBackdrop, DialogPopup},
    deferred, div, point,
    prelude::FluentBuilder as _,
    px,
};
use std::{
    rc::Rc,
    time::{Duration, Instant},
};

type OpenChange = Rc<dyn Fn(&bool, &mut Window, &mut App)>;
type Actions = Box<dyn FnOnce(DialogPanel, &mut Window, &mut App) -> AnyElement>;

/// Maximum width of a centered dialog.
#[derive(Clone, Copy, Default)]
pub enum DialogSize {
    Small,
    #[default]
    Medium,
    Large,
    Wide,
}

impl DialogSize {
    fn width(self) -> f32 {
        match self {
            Self::Small => 384.,
            Self::Medium => 512.,
            Self::Large => 672.,
            Self::Wide => 1052.,
        }
    }
}

/// Physical window edge where a drawer opens.
#[derive(Clone, Copy, Default)]
pub enum DrawerSide {
    Top,
    #[default]
    Right,
    Bottom,
    Left,
}

impl DrawerSide {
    fn vertical(self) -> bool {
        matches!(self, Self::Left | Self::Right)
    }
}

/// Requests dismissal from a dialog or drawer action.
#[derive(Clone)]
pub struct DialogPanel {
    state: WeakEntity<ModalState>,
    generation: u64,
    controlled: bool,
    change: Option<OpenChange>,
}

impl DialogPanel {
    /// Closes an uncontrolled modal or requests a new value from a controlled consumer.
    pub fn dismiss(&self, window: &mut Window, cx: &mut App) {
        self.request(false, window, cx);
    }

    fn request(&self, open: bool, window: &mut Window, cx: &mut App) {
        let changed = self.state.update(cx, |state, cx| {
            if state.generation != self.generation || state.open == open {
                return false;
            }
            if !self.controlled {
                state.sync(open, window, cx);
                cx.notify();
            }
            true
        });
        if matches!(changed, Ok(true)) {
            if let Some(change) = &self.change {
                change(&open, window, cx);
            }
        }
    }
}

struct ModalState {
    open: bool,
    generation: u64,
    trap: FocusHandle,
    surface: FocusHandle,
    trigger: FocusHandle,
    /// The standard close control's, so it takes and reports focus as a tab stop.
    close: FocusHandle,
    previous: Option<WeakFocusHandle>,
    /// When it last closed. Until its exit runs out, the closed modal still
    /// draws as it leaves, out of reach of the pointer and the keyboard.
    closed_at: Option<Instant>,
    /// Holds the leaving copy, for the keyboard guard to tell where focus is.
    /// Not a tab stop.
    leaving: FocusHandle,
    /// Walks focus out of the leaving copy while it draws.
    guard: Option<Subscription>,
}

impl ModalState {
    fn sync(&mut self, open: bool, window: &mut Window, cx: &mut App) {
        if self.open == open {
            return;
        }
        self.open = open;
        self.generation = self.generation.wrapping_add(1);
        self.closed_at = (!open).then(|| cx.background_executor().now());
        self.guard = None;
        if open {
            self.previous = window.focused(cx).map(|focus| focus.downgrade());
            self.surface.focus(window, cx);
        } else if self.trap.contains_focused(window, cx) || self.surface.is_focused(window) {
            if let Some(previous) = self
                .previous
                .take()
                .and_then(|focus| focus.upgrade())
                .filter(|focus| focus.is_rendered(window))
            {
                previous.focus(window, cx);
            } else {
                window.blur(cx);
            }
        } else {
            self.previous = None;
        }
    }
}

/// A named modal using the native GPUI Kit window root and focus trap.
#[derive(IntoElement)]
pub struct Dialog {
    appearance: Appearance,
    id: ElementId,
    title: SharedString,
    trigger: Option<SharedString>,
    description: Option<SharedString>,
    content: Option<AnyElement>,
    actions: Option<Actions>,
    close_label: Option<SharedString>,
    width: Pixels,
    dismissible: bool,
    open: Option<bool>,
    on_open_change: Option<OpenChange>,
}

impl Dialog {
    /// Creates a closed dialog. Use `gpui::open_window` for native Tab traversal.
    /// The standard controls have IDs `(id, "trigger")` and `(id, "close")`.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            title: title.into(),
            trigger: None,
            description: None,
            content: None,
            actions: None,
            close_label: Some("Close".into()),
            width: px(DialogSize::Medium.width()),
            dismissible: true,
            open: None,
            on_open_change: None,
        }
    }

    /// Renders a standard RedDB control to open the modal.
    pub fn trigger(mut self, label: impl Into<SharedString>) -> Self {
        self.trigger = Some(label.into());
        self
    }

    /// Shows supporting text below the title.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Supplies the application content.
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    /// Builds the footer when the modal opens. Use its handle to dismiss after an action.
    pub fn actions<E: IntoElement>(
        mut self,
        actions: impl FnOnce(DialogPanel, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.actions = Some(Box::new(move |panel, window, cx| {
            actions(panel, window, cx).into_any_element()
        }));
        self
    }

    /// Sets the translated close label or removes the standard close control with `None`.
    pub fn close_label(mut self, label: Option<SharedString>) -> Self {
        self.close_label = label;
        self
    }

    /// Limits the width of a centered dialog.
    pub fn size(mut self, size: DialogSize) -> Self {
        self.width = px(size.width());
        self
    }

    /// Sets whether pressing outside the modal dismisses it. Escape still closes it.
    pub fn dismissible(mut self, dismissible: bool) -> Self {
        self.dismissible = dismissible;
        self
    }

    /// Supplies the controlled open value. Omitting this uses internal state.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Reports requests from the trigger, close control, Escape, backdrop or footer.
    pub fn on_open_change(
        mut self,
        on_change: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(on_change));
        self
    }

    fn render_modal(
        self,
        side: Option<DrawerSide>,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let state =
            window.use_keyed_state((self.id.clone(), "modal-state"), cx, |_, cx| ModalState {
                open: false,
                generation: 0,
                trap: cx.focus_handle(),
                surface: cx.focus_handle(),
                trigger: cx.focus_handle(),
                close: cx.focus_handle(),
                previous: None,
                closed_at: None,
                leaving: cx.focus_handle(),
                guard: None,
            });
        if let Some(open) = self.open {
            state.update(cx, |state, cx| state.sync(open, window, cx));
        }
        let modal = state.read(cx);
        let open = modal.open;
        let closed_at = modal.closed_at;
        let trigger_focus = modal.trigger.clone();
        let trap_focus = modal.trap.clone();
        let surface_focus = modal.surface.clone();
        let leaving_focus = modal.leaving.clone();
        let close_focus = modal.close.clone();
        let handle = DialogPanel {
            state: state.downgrade(),
            generation: modal.generation,
            controlled: self.open.is_some(),
            change: self.on_open_change,
        };
        let appearance = &self.appearance.for_app(cx);
        // The web trigger is a secondary Button at `sm`.
        let trigger = self.trigger.map(|label| {
            appearance
                .with_control_size(ControlSize::Sm)
                .button(
                    (self.id.clone(), "trigger"),
                    label,
                    ButtonStyle::Outline,
                    None,
                )
                .track_focus(&trigger_focus)
                .aria_expanded(open)
                .on_click({
                    let handle = handle.clone();
                    move |_, window, cx| {
                        trigger_focus.focus(window, cx);
                        handle.request(true, window, cx);
                    }
                })
        });
        let mut root = div().id(self.id.clone()).children(trigger);
        // Nothing waits on an exit: focus is back and the page takes input
        // the moment the modal closes. What is left only draws as it leaves.
        let exit = if open {
            None
        } else {
            let now = cx.background_executor().now();
            let left = closed_at.zip(exit_run(appearance)).and_then(|(at, run)| {
                let elapsed = now.saturating_duration_since(at);
                (elapsed < run).then(|| exit_progress(appearance, elapsed, run))
            });
            match left {
                Some(progress) => {
                    window.request_animation_frame();
                    if state.read(cx).guard.is_none() {
                        let guard = keyboard_guard(leaving_focus.clone(), window, cx);
                        state.update(cx, |state, _| state.guard = Some(guard));
                    }
                    Some(progress)
                }
                None => {
                    if closed_at.is_some() {
                        state.update(cx, |state, _| {
                            state.closed_at = None;
                            state.guard = None;
                        });
                    }
                    return root;
                }
            }
        };
        let live = exit.is_none();

        let viewport = window.viewport_size();
        let spacing = appearance.spatial();
        let margin = if side.is_some() {
            px(0.)
        } else {
            spacing.layout_gap_sm()
        };
        let available_width = (viewport.width - margin * 2.).max(px(1.));
        let available_height = (viewport.height - margin * 2.).max(px(1.));
        let width = match side {
            Some(DrawerSide::Top | DrawerSide::Bottom) => available_width,
            Some(_) => px(448.).min(available_width),
            None => self.width.min(available_width),
        };
        let full_height = side.is_some_and(DrawerSide::vertical);
        let slots = dialog_spec::resolve(dialog_spec::Props {});
        // The web's X: an icon-only ghost control pinned to the top trailing corner,
        // its glyph the Icon's `lg`, outside the column the Spec's gaps space.
        let close = self.close_label.map(|label| {
            let control = IconButton::new(appearance, (self.id.clone(), "close"), label, IconName::X)
                .size(ControlSize::Sm)
                .glyph_size(IconSize::Lg)
                .managed_focus(&close_focus, live);
            div()
                .absolute()
                .top(spacing.inset_sm())
                .right(spacing.inset_sm())
                .child(if live {
                    let handle = handle.clone();
                    control.on_click(move |_, window, cx| handle.dismiss(window, cx))
                } else {
                    control
                })
        });
        let title = slots
            .title
            .apply_text(div(), appearance)
            .min_w_0()
            .when(close.is_some(), |title| title.pr(spacing.control_height_md()))
            .child(self.title.clone());
        let description = self
            .description
            .map(|description| slots.description.apply_text(div(), appearance).child(description));
        let head = slots.header.apply(div(), appearance).child(title).children(description);
        let actions = self.actions.map(|actions| {
            slots.actions.apply(div(), appearance).child(actions(handle.clone(), window, cx))
        });
        let content = self.content.map(|content| slots.body.apply(div(), appearance).flex_col().child(content));
        let panel = slots
            .root
            .apply_styled(overlay(appearance, cx).id((self.id.clone(), "panel")), appearance)
            .test_support()
            .when(live, |panel| {
                panel.track_focus(&surface_focus).tab_group().on_key_down({
                    let handle = handle.clone();
                    move |event, window, cx| {
                        if event.keystroke.key == "escape"
                            && !event.keystroke.modifiers.modified()
                        {
                            cx.stop_propagation();
                            handle.dismiss(window, cx);
                        }
                    }
                })
            })
            .w(width)
            .when(full_height, |panel| panel.h(available_height))
            .max_h(available_height)
            .flex_col()
            // A drawer meets its edge square.
            .when(side.is_some(), |panel| panel.rounded(px(0.)))
            .overflow_y_scroll()
            // The web's order: heading, close, body, actions.
            .child(head)
            .children(close)
            .children(content)
            .children(actions);
        let palette = appearance.palette();
        let scrim = palette.scrim.unwrap_or(palette.ink).gpui();
        if let Some(gone) = exit {
            // The web's closed `dialog`: the panel falls 10px as it fades, a
            // drawer slides back out of its edge, and the scrim clears, all on
            // the exit curve.
            let panel = match side {
                Some(DrawerSide::Right) => panel.relative().left(width * gone),
                Some(DrawerSide::Left) => panel.relative().left(-width * gone),
                Some(DrawerSide::Top) => panel.relative().top(px(-240.) * gone),
                Some(DrawerSide::Bottom) => panel.relative().top(px(240.) * gone),
                None => panel.relative().top(px(10.) * gone).opacity(1. - gone),
            };
            let viewport = window.viewport_size();
            let host = div()
                .id((self.id.clone(), "leaving"))
                .test_support()
                .track_focus(&leaving_focus)
                .absolute()
                .top_0()
                .left_0()
                .w(viewport.width)
                .h(viewport.height)
                .flex()
                .items_center()
                .justify_center()
                .map(|host| match side {
                    Some(DrawerSide::Top) => host.items_start(),
                    Some(DrawerSide::Right) => host.justify_end(),
                    Some(DrawerSide::Bottom) => host.items_end(),
                    Some(DrawerSide::Left) => host.justify_start(),
                    None => host,
                })
                .child(
                    div()
                        .absolute()
                        .inset_0()
                        .child(div().size_full().bg(scrim.opacity(0.6 * (1. - gone)))),
                )
                .child(div().child(panel));
            // Under any modal still open, which draws at 10 or above.
            return root.child(
                deferred(anchored().position(point(px(0.), px(0.))).child(without_hits(host)))
                    .with_priority(9),
            );
        }
        let scrim = scrim.opacity(0.6);
        let slide_ms = appearance.motion_spec().slide_duration_ms;
        let animated_panel: AnyElement = if slide_ms == 0 {
            panel.into_any_element()
        } else {
            let panel_width = width;
            panel
                .with_animation(
                    (self.id.clone(), "motion-enter"),
                    Animation::new(Duration::from_millis(u64::from(slide_ms))),
                    move |el, progress| {
                        let remaining = (1.0 - progress).powi(3);
                        match side {
                            Some(DrawerSide::Right) => {
                                el.relative().left(panel_width * remaining)
                            }
                            Some(DrawerSide::Left) => {
                                el.relative().left(-panel_width * remaining)
                            }
                            Some(DrawerSide::Top) => {
                                el.relative().top(px(-240.) * remaining)
                            }
                            Some(DrawerSide::Bottom) => {
                                el.relative().top(px(240.) * remaining)
                            }
                            None => el
                                .relative()
                                .top(px(10.) * remaining)
                                .opacity((1.0 - remaining).clamp(0.0, 1.0)),
                        }
                    },
                )
                .into_any_element()
        };
        let native = KitDialog::new(cx)
            .accessibility_label(self.title)
            .focus_handle(trap_focus)
            // Enter belongs to the currently focused control. The panel handles Escape alone.
            .close_on_escape(false)
            .close_on_backdrop_press(self.dismissible)
            .on_open_change(move |open, _, window, cx| {
                if !open {
                    handle.dismiss(window, cx);
                }
            })
            .backdrop(DialogBackdrop::new().size_full().bg(scrim))
            .popup(DialogPopup::new().child(animated_panel));
        root = root.child(match side {
            Some(DrawerSide::Top) => native.items_start(),
            Some(DrawerSide::Right) => native.justify_end(),
            Some(DrawerSide::Bottom) => native.items_end(),
            Some(DrawerSide::Left) => native.justify_start(),
            None => native,
        });
        root
    }
}

impl RenderOnce for Dialog {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // A hint inside reads the overlay plane.
        crate::on_plane(crate::Plane::Overlay, self.render_modal(None, window, cx))
    }
}

/// Keeps the keyboard out of a leaving modal: if Tab or Shift-Tab lands on a
/// control in the copy still drawing, focus walks on the same way until it is
/// back in the page. The copy takes no pointer input at all.
fn keyboard_guard(leaving: FocusHandle, window: &mut Window, cx: &mut App) -> Subscription {
    let home = window.window_handle();
    cx.observe_keystrokes(move |event, window, cx| {
        if window.window_handle() != home || !leaving.contains_focused(window, cx) {
            return;
        }
        let back = event.keystroke.modifiers.shift
            || event.action.as_ref().is_some_and(|action| action.name().ends_with("TabPrev"));
        let advance = if back { Window::focus_prev } else { Window::focus_next };
        let mut visited = Vec::new();
        while leaving.contains_focused(window, cx) {
            let focused = window.focused(cx);
            if visited.contains(&focused) {
                window.blur(cx);
                break;
            }
            visited.push(focused);
            advance(window, cx);
        }
    })
}

/// Presents a Dialog as a window-edge panel with the same modal controls and lifecycle.
#[derive(IntoElement)]
pub struct Drawer {
    dialog: Dialog,
    side: DrawerSide,
}

impl Drawer {
    /// Places the supplied dialog configuration on the chosen edge.
    pub fn new(dialog: Dialog, side: DrawerSide) -> Self {
        let mut dialog = dialog;
        dialog.appearance = dialog.appearance.form_controls();
        Self { dialog, side }
    }

    /// Build footer commands with the drawer's own standard size and close handle.
    pub fn actions_with<E: IntoElement>(
        mut self,
        build: impl FnOnce(&Appearance, DialogPanel, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        let a = self.dialog.appearance.clone();
        self.dialog = self.dialog.actions(move |panel, window, cx| build(&a, panel, window, cx));
        self
    }
}

impl RenderOnce for Drawer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        crate::on_plane(crate::Plane::Overlay, self.dialog.render_modal(Some(self.side), window, cx))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{MotionLevel, Scheme};
    use gpui_kit::{
        AppContext as _, Bounds, Context, Entity, HeadlessAppContext, Render, WindowBounds,
        WindowOptions, open_window, platform, size, test::TestWindowExt as _,
    };
    use std::sync::Arc;

    struct Page {
        appearance: Appearance,
        under: usize,
        inside: usize,
    }

    impl Render for Page {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let a = &self.appearance;
            a.canvas()
                .size_full()
                .flex()
                .flex_col()
                .items_start()
                .p(px(8.))
                .gap(px(8.))
                // A page control as wide and tall as most of the window: the
                // leaving dialog draws over it.
                .child(
                    a.button("under", "Under the dialog", ButtonStyle::Outline, None)
                        .w(px(600.))
                        .h(px(360.))
                        .on_click(cx.listener(|page, _, _, cx| {
                            page.under += 1;
                            cx.notify();
                        })),
                )
                .child(
                    Dialog::new(a, "report", "Review report").trigger("Open review").content(
                        a.button("inside", "Inside the dialog", ButtonStyle::Outline, None)
                            .on_click(cx.listener(|page, _, _, cx| {
                                page.inside += 1;
                                cx.notify();
                            })),
                    ),
                )
        }
    }

    fn page(app: &mut HeadlessAppContext, motion: MotionLevel) -> (gpui_kit::AnyWindowHandle, Entity<Page>, Option<Duration>) {
        app.update(|cx| {
            let appearance = Appearance::initialize(cx, Scheme::Light);
            // Installing the Kit reads the host's reduced motion (Windows with
            // animation effects off reads as reduced). Motion is what is under test.
            cx.set_reduce_motion(false);
            let appearance = appearance.for_app(cx).with_motion(motion);
            let run = exit_run(&appearance);
            let (handle, view) = open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds {
                        origin: point(px(0.), px(0.)),
                        size: size(px(640.), px(480.)),
                    })),
                    focus: false,
                    show: false,
                    ..Default::default()
                },
                cx,
                |_, cx| cx.new(|_| Page { appearance, under: 0, inside: 0 }),
            )
            .unwrap();
            (handle, view, run)
        })
    }

    #[test]
    fn a_closing_dialog_draws_as_it_leaves_but_the_page_takes_the_pointer_and_the_keyboard_at_once() {
        let text = platform::current_platform(true).text_system();
        let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
        let (handle, view, run) = page(&mut app, MotionLevel::Tactile);
        let run = run.expect("tactile has an exit");
        let trigger = (ElementId::from("report"), "trigger");
        let panel = (ElementId::from("report"), "panel");
        app.update_window(handle, |_, window, cx| {
            window.click(trigger.clone(), cx);
            window.render_frame(cx);
            window.press("escape", cx);
            window.render_frame(cx);
            // Focus is back on the trigger the moment it closes...
            assert_eq!(window.find(trigger.clone()).focused(), Some(true));
            // ...while the panel still draws, leaving.
            assert!(window.try_find(panel.clone()).is_some(), "the panel draws as it leaves");
            // Tab from the trigger goes on in the page, not into the leaving
            // panel's controls, which come after it in the tab order.
            window.press("tab", cx);
            window.render_frame(cx);
            assert_eq!(window.find("under").focused(), Some(true));
            window.press("shift-tab", cx);
            window.render_frame(cx);
            assert_eq!(window.find(trigger.clone()).focused(), Some(true));
            window.press("tab", cx);
            window.render_frame(cx);
            assert_eq!(window.find("under").focused(), Some(true));
            // A press where the leaving panel's control is reaches the page beneath.
            window.click("inside", cx);
            window.render_frame(cx);
        })
        .unwrap();
        let page = view.read_with(&app, |page, _| (page.under, page.inside));
        assert_eq!(page, (1, 0), "the press went to the page, not the leaving panel");
        // Once the exit has run, nothing is left.
        app.advance_clock(run + Duration::from_millis(40));
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            window.render_frame(cx);
            assert!(window.try_find(panel.clone()).is_none(), "gone after the exit");
        })
        .unwrap();
    }

    #[test]
    fn the_close_is_the_webs_x_in_the_top_trailing_inset() {
        let text = platform::current_platform(true).text_system();
        let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
        let (handle, view, _) = page(&mut app, MotionLevel::Calm);
        let inset = view.read_with(&app, |page, _| page.appearance.spatial().inset_sm());
        let close = (ElementId::from("report"), "close");
        let panel = (ElementId::from("report"), "panel");
        app.update_window(handle, |_, window, cx| {
            window.click((ElementId::from("report"), "trigger"), cx);
            window.render_frame(cx);
            let (outer, x) = (window.find(panel.clone()).bounds(), window.find(close.clone()).bounds());
            // Inside the 1px overlay edge, as an absolute box sits on the web.
            let corner = inset + px(1.);
            assert_eq!((x.top() - outer.top(), outer.right() - x.right()), (corner, corner));
            window.click(close.clone(), cx);
            window.render_frame(cx);
            assert!(window.try_find(panel.clone()).is_none(), "the X closes it");
        })
        .unwrap();
    }

    #[test]
    fn calm_closes_at_once() {
        let text = platform::current_platform(true).text_system();
        let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
        let (handle, _, run) = page(&mut app, MotionLevel::Calm);
        assert_eq!(run, None);
        app.update_window(handle, |_, window, cx| {
            window.click((ElementId::from("report"), "trigger"), cx);
            window.render_frame(cx);
            window.press("escape", cx);
            window.render_frame(cx);
            assert!(window.try_find((ElementId::from("report"), "panel")).is_none());
        })
        .unwrap();
    }
}
