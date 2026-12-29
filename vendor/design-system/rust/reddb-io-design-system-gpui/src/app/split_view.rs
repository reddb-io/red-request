use gpui_kit::base::ResizeHandleState;
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, AppContext, Axis, Bounds, Context, Div, Element, ElementId, Entity,
    FocusHandle, GlobalElementId, Hitbox, HitboxBehavior, InspectorElementId, InteractiveElement,
    Interactivity, IntoElement, LayoutId, MouseButton, MouseDownEvent, MouseExitEvent,
    MouseMoveEvent, MouseUpEvent, ParentElement, Pixels, Point, Render, Role, SharedString,
    Stateful, StatefulInteractiveElement, StyleRefinement, Styled, TestSupportExt, Window,
    accesskit::Orientation, div, px,
};
use crate::Appearance;
use crate::base::motion::{rubber_band, rubber_band_reach, snap_back};
use std::cell::{Cell, RefCell};
use std::ops::RangeInclusive;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Instant;

struct SplitDrag(ElementId);

/// The divider's thickness, the web's `w-1`/`h-1`. It is a width, which the
/// Density axis has no role for, so it stays the same at every stop.
const DIVIDER: Pixels = px(4.);

/// How far the drag band reaches past the bar on either side: the web's
/// `before:-inset-x-2.5`. The band is 24px across (WCAG 2.2 SC 2.5.8).
const BAND_REACH: Pixels = px(10.);

/// The focus outline's reach past the bar: the web's `outline-offset-2` plus its
/// 2px `outline-2`. The root clips it at the panes' ends, as the web's does.
const FOCUS_REACH: Pixels = px(4.);

/// How far an arrow key moves the divider, as a fraction of the container: the
/// web's `SPLIT_STEP`.
const STEP: f32 = 0.02;

/// What a drag that only moves an edge shows under the pointer.
pub(super) struct InvisibleDrag;

impl Render for InvisibleDrag {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

/// Two panes with a controlled divider. The caller stores the first pane's extent
/// and supplies limits appropriate to its current viewport.
///
/// The divider is the web's: a 4px bar inside a transparent band 24px across
/// that takes the pointer. The band covers 10px of each pane's edge and takes
/// the pointer there, so a control or a scrollbar in those 10px cannot be
/// pressed through it; the web makes the same trade. Anything the application
/// floats over the band, a popover or a menu, still blocks it.
pub struct SplitView {
    id: ElementId,
    label: SharedString,
    axis: Axis,
    extent: Pixels,
    limits: RangeInclusive<Pixels>,
    focus: FocusHandle,
    reset_extent: Option<Pixels>,
    appearance: Option<Appearance>,
}

impl SplitView {
    /// `Axis::Horizontal` places the panes side by side.
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        axis: Axis,
        extent: Pixels,
        limits: RangeInclusive<Pixels>,
        focus: FocusHandle,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            axis,
            extent,
            limits,
            focus,
            reset_extent: None,
            appearance: None,
        }
    }

    /// The appearance the divider moves in. A drag held past a limit then draws
    /// the divider past it with growing resistance, up to the Density's reach
    /// (half at Tiny), and lets it spring back on `snappy` when released, as the
    /// web's SplitView. Without it, or at calm and under reduced motion, the
    /// divider stops hard at its limits.
    pub fn appearance(mut self, appearance: &Appearance) -> Self {
        self.appearance = Some(appearance.clone());
        self
    }

    /// Let Enter, Space or a double-click restore the original pane size.
    pub fn reset_extent(mut self, extent: Pixels) -> Self {
        self.reset_extent = Some(extent);
        self
    }

    /// Renders two persistent `Entity` panes automatically wrapped in
    /// [`super::cached_view`] Blink-style containment under `gpui-fast`.
    pub fn render_views<A: Render + 'static, B: Render + 'static>(
        self,
        first: Entity<A>,
        second: Entity<B>,
        on_resize: impl Fn(Pixels, &mut Window, &mut App) + 'static,
    ) -> Stateful<Div> {
        self.render(
            super::cached_view(first),
            super::cached_view(second),
            on_resize,
        )
    }

    /// Renders the panes. Dragging, or arrows, Home or End, reports a clamped
    /// extent through `on_resize`. An arrow moves the divider 2% of the
    /// container, as the web's does.
    pub fn render(
        self,
        first: impl IntoElement,
        second: impl IntoElement,
        on_resize: impl Fn(Pixels, &mut Window, &mut App) + 'static,
    ) -> Stateful<Div> {
        let min = *self.limits.start();
        let max = (*self.limits.end()).max(min);
        let extent = self.extent.clamp(min, max);
        let horizontal = self.axis == Axis::Horizontal;
        let along = move |point: Point<Pixels>| if horizontal { point.x } else { point.y };
        let id = self.id.clone();
        let resize = Rc::new(move |target: Pixels, window: &mut Window, cx: &mut App| {
            let target = target.clamp(min, max).round();
            if target != extent {
                on_resize(target, window, cx);
            }
        });
        let on_drag = resize.clone();
        let reset = self.reset_extent;
        let on_reset = resize.clone();
        // The container's extent along the axis, measured as this frame lays
        // the panes out, for the keyboard step.
        let container = Rc::new(Cell::new(px(0.)));
        let measured = container.clone();
        let click_focus = self.focus.clone();
        let paint_focus = self.focus.clone();
        // The bar is the web's (split-view.variants.ts): the muted fill at rest,
        // the control edge under the pointer and the accent while it is held.
        // Keyboard focus keeps that fill and adds the web's focus outline, 2px
        // wide and 2px off the bar; a press focuses it without the ring, as
        // `focus-visible` does.
        // A drag held past a limit draws the bar past it by `stretch`, a relative
        // offset that moves nothing else, as the web's `translate`.
        let bar = move |state: ResizeHandleState, stretch: Pixels, window: &mut Window, cx: &mut App| {
            #[cfg(test)]
            tests::PAINTED.with(|painted| painted.borrow_mut().push(state));
            #[cfg(test)]
            tests::STRETCHED.with(|stretched| stretched.borrow_mut().push(stretch.as_f32()));
            let theme = cx.theme();
            let fill = match state {
                ResizeHandleState::Idle => theme.muted,
                ResizeHandleState::Hovered => theme.input,
                _ => theme.primary,
            };
            let focus_visible = paint_focus.is_focused(window) && window.last_input_was_keyboard();
            let ring = theme.ring;
            div()
                .relative()
                .flex_none()
                .bg(fill)
                .map(|bar| {
                    if horizontal {
                        bar.w(DIVIDER).h_full()
                    } else {
                        bar.h(DIVIDER).w_full()
                    }
                })
                .when(stretch != px(0.), |bar| if horizontal { bar.left(stretch) } else { bar.top(stretch) })
                .when(focus_visible, |bar| {
                    bar.child(
                        div()
                            .absolute()
                            .top(-FOCUS_REACH)
                            .bottom(-FOCUS_REACH)
                            .left(-FOCUS_REACH)
                            .right(-FOCUS_REACH)
                            .border_2()
                            .border_color(ring),
                    )
                })
                .into_any_element()
        };
        // The band is the root's last child, so it lies over both panes' edges,
        // as the web's positioned `before:` band does, and under anything the
        // application floats above the split.
        let rubber: Rc<RefCell<Option<Rubber>>> = Rc::default();
        let stretch = rubber.clone();
        let motion = self.appearance.clone();
        let band = SplitBand::new("drag-handle", self.axis, SplitDrag(self.id.clone()), bar)
            .rubber(rubber, self.appearance.clone())
            .absolute()
            .map(|band| {
                if horizontal {
                    band.top_0().h_full().w(DIVIDER + BAND_REACH * 2.).left(extent - BAND_REACH)
                } else {
                    band.left_0().w_full().h(DIVIDER + BAND_REACH * 2.).top(extent - BAND_REACH)
                }
            })
            .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                click_focus.focus(window, cx);
                if let Some(size) = reset.filter(|_| event.click_count == 2) {
                    on_reset(size, window, cx);
                }
            })
            .on_drag_move::<SplitDrag>(move |event, window, cx| {
                if event.drag(cx).0 == id {
                    // The band is centred on the bar, so the bar's centre
                    // follows the pointer.
                    let delta = along(event.event.position) - along(event.bounds.center());
                    let target = extent + delta;
                    // Past a limit, the bar follows with growing resistance.
                    let reach = motion.as_ref().map_or(0., |a| rubber_band_reach(&a.for_app(cx)));
                    let over = (target - target.clamp(min, max)).as_f32();
                    if let Some(rubber) = stretch.borrow().as_ref()
                        && rubber.stretch.replace(rubber_band(over, reach)) != rubber.stretch.get()
                    {
                        window.refresh();
                    }
                    on_drag(target, window, cx);
                }
            });
        let divider = div()
            .id(Self::divider_id(self.id.clone()))
            .flex_none()
            .test_support()
            .role(Role::Splitter)
            .aria_label(self.label)
            .aria_orientation(if horizontal {
                Orientation::Vertical
            } else {
                Orientation::Horizontal
            })
            .aria_min_numeric_value(f64::from(min.as_f32()))
            .aria_max_numeric_value(f64::from(max.as_f32()))
            .aria_numeric_value(f64::from(extent.as_f32()))
            .track_focus(&self.focus.clone().tab_index(0).tab_stop(true))
            .on_key_down(move |event, window, cx| {
                let step = (container.get() * STEP).max(px(1.));
                let target = match (horizontal, event.keystroke.key.as_str()) {
                    (true, "left") | (false, "up") => extent - step,
                    (true, "right") | (false, "down") => extent + step,
                    (_, "enter" | "space") => match reset {
                        Some(size) => size,
                        None => return,
                    },
                    (_, "home") => min,
                    (_, "end") => max,
                    _ => return,
                };
                cx.stop_propagation();
                resize(target, window, cx);
            })
            .map(|divider| {
                if horizontal {
                    // Stretched, not a share of the height, which a split as tall as its panes has not set.
                    divider.w(DIVIDER)
                } else {
                    divider.h(DIVIDER).w_full()
                }
            });
        let pane = || {
            div()
                .min_h_0()
                .min_w_0()
                .flex()
                .flex_col()
                .overflow_hidden()
        };
        div()
            .on_children_prepainted(move |children, _, _| {
                // First pane, divider, second pane: their span is the container.
                if let (Some(first), Some(second)) = (children.first(), children.get(2)) {
                    let span = if horizontal {
                        second.right() - first.left()
                    } else {
                        second.bottom() - first.top()
                    };
                    measured.set(span);
                }
            })
            .id(self.id)
            .relative()
            .size_full()
            .min_w_0()
            .min_h_0()
            .overflow_hidden()
            .flex()
            .when(!horizontal, |split| split.flex_col())
            .child(
                pane()
                    .flex_none()
                    .map(|pane| {
                        if horizontal {
                            pane.w(extent)
                        } else {
                            pane.h(extent)
                        }
                    })
                    .child(first),
            )
            .child(divider)
            .child(pane().flex_1().child(second))
            .child(band)
    }

    pub fn divider_id(id: impl Into<ElementId>) -> ElementId {
        ElementId::NamedChild(Arc::new(id.into()), "divider".into())
    }
}

type BandAppearance = Box<dyn Fn(ResizeHandleState, Pixels, &mut Window, &mut App) -> AnyElement>;

/// A drag's stretch past the divider's limit, shared between the band's element
/// state and the drag listener: the stretch while held, and where it was let go.
#[derive(Default)]
struct RubberState {
    stretch: Cell<f32>,
    release: Cell<Option<(f32, Instant)>>,
}

type Rubber = Rc<RubberState>;

impl RubberState {
    /// The drag ended: a stretch springs back from where it is drawn.
    fn let_go(&self) {
        let stretch = self.stretch.replace(0.);
        if stretch != 0. {
            self.release.set(Some((stretch, Instant::now())));
        }
    }
}

/// The divider's drag band, gpui-base's `resize_handle` at the web's 24px.
///
/// Its band there is a fixed 9px, so SplitView keeps its own. The progression
/// is base's: hover is read from the band's hitbox, so anything painted over
/// the band takes the pointer from it; a press holds the band until the button
/// comes up, wherever the pointer has gone, and a move with no button down or
/// the pointer leaving the window lets it go.
struct SplitBand {
    id: ElementId,
    axis: Axis,
    drag: Option<SplitDrag>,
    appearance: BandAppearance,
    /// Filled with the band's stretch state as it lays out, for the drag listener.
    rubber: Rc<RefCell<Option<Rubber>>>,
    motion: Option<Appearance>,
    /// The band itself: the listeners and the placement a caller gives the band
    /// land here.
    base: Div,
}

impl SplitBand {
    fn new(
        id: impl Into<ElementId>,
        axis: Axis,
        drag: SplitDrag,
        appearance: impl Fn(ResizeHandleState, Pixels, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            axis,
            drag: Some(drag),
            appearance: Box::new(appearance),
            rubber: Rc::default(),
            motion: None,
            base: div(),
        }
    }

    /// Shares the band's stretch state through `slot` and springs a released
    /// stretch back in `motion`.
    fn rubber(mut self, slot: Rc<RefCell<Option<Rubber>>>, motion: Option<Appearance>) -> Self {
        self.rubber = slot;
        self.motion = motion;
        self
    }
}

impl InteractiveElement for SplitBand {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.base.interactivity()
    }
}

impl Styled for SplitBand {
    fn style(&mut self) -> &mut StyleRefinement {
        self.base.style()
    }
}

/// One band's state, shared between the element and its mouse listeners. The
/// `Rc` matters: `with_element_state` hands back a clone, and a bare `Cell`
/// would clone by value.
#[derive(Default, Clone)]
struct BandState(Rc<Cell<ResizeHandleState>>, Rubber);

impl BandState {
    fn get(&self) -> ResizeHandleState {
        self.0.get()
    }

    /// Whether the state changed, so a listener repaints only when it did.
    /// A press clears any stretch still springing back.
    fn set(&self, state: ResizeHandleState) -> bool {
        if state == ResizeHandleState::Pressed {
            self.1.release.set(None);
        }
        self.0.replace(state) != state
    }
}

impl Element for SplitBand {
    type RequestLayoutState = AnyElement;
    type PrepaintState = Hitbox;

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let horizontal = self.axis == Axis::Horizontal;
        let base = std::mem::replace(&mut self.base, div());
        let drag = self.drag.take();
        window.with_element_state(id.unwrap(), |state: Option<BandState>, window| {
            let state = state.unwrap_or_default();
            self.rubber.replace(Some(state.1.clone()));
            // Held, the bar is drawn at its stretch; let go, it springs back.
            let stretch = if state.get().is_active() {
                state.1.stretch.get()
            } else {
                let drawn = state.1.release.get().and_then(|(from, at)| {
                    let motion = self.motion.as_ref()?.for_app(cx);
                    snap_back(&motion, from, at.elapsed())
                });
                if drawn.is_some() {
                    window.request_animation_frame();
                } else {
                    state.1.release.set(None);
                }
                drawn.unwrap_or(0.)
            };
            let mut band = base
                .id(self.id.clone())
                .occlude()
                .flex()
                .justify_center()
                .map(|band| {
                    if horizontal {
                        band.cursor_col_resize()
                    } else {
                        band.flex_col().cursor_row_resize()
                    }
                })
                .when_some(drag, |band, value| {
                    band.on_drag(value, |_, _, _, cx| cx.new(|_| InvisibleDrag))
                })
                .child((self.appearance)(state.get(), px(stretch), window, cx))
                .into_any_element();
            let layout = band.request_layout(window, cx);
            ((layout, band), state)
        })
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        band: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        band.prepaint(window, cx);
        // After the band's own occluding div, so this hitbox sits on top of it
        // and under whatever is painted later, which is what hover answers from.
        window.insert_hitbox(bounds, HitboxBehavior::Normal)
    }

    fn paint(
        &mut self,
        id: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        band: &mut Self::RequestLayoutState,
        hitbox: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        band.paint(window, cx);
        let hitbox = hitbox.clone();
        window.with_element_state(id.unwrap(), |state: Option<BandState>, window| {
            let state = state.unwrap_or_default();
            window.on_mouse_event({
                let state = state.clone();
                let hitbox = hitbox.clone();
                move |event: &MouseDownEvent, phase, window, _| {
                    if phase.bubble()
                        && event.button == MouseButton::Left
                        && hitbox.is_hovered_at(event.position, window)
                        && state.set(ResizeHandleState::Pressed)
                    {
                        window.refresh();
                    }
                }
            });
            window.on_mouse_event({
                let state = state.clone();
                let hitbox = hitbox.clone();
                move |event: &MouseMoveEvent, phase, window, cx| {
                    // A button that came up out of sight ends the drag.
                    if phase.capture()
                        && event.pressed_button != Some(MouseButton::Left)
                        && state.get().is_active()
                    {
                        state.set(ResizeHandleState::Idle);
                        state.1.let_go();
                        cx.stop_active_drag(window);
                        window.refresh();
                    }
                    if !phase.bubble() {
                        return;
                    }
                    // A press that moves is a drag until the button comes up,
                    // wherever the pointer goes.
                    let next = match state.get() {
                        held if held.is_active() => ResizeHandleState::Dragging,
                        _ if hitbox.is_hovered_at(event.position, window) => {
                            ResizeHandleState::Hovered
                        }
                        _ => ResizeHandleState::Idle,
                    };
                    if state.set(next) {
                        window.refresh();
                    }
                }
            });
            window.on_mouse_event({
                let state = state.clone();
                move |_: &MouseExitEvent, phase, window, cx| {
                    if phase.capture() && state.get().is_active() {
                        state.set(ResizeHandleState::Idle);
                        state.1.let_go();
                        cx.stop_active_drag(window);
                        window.refresh();
                    }
                }
            });
            window.on_mouse_event({
                let state = state.clone();
                move |event: &MouseUpEvent, _, window, _| {
                    if !state.get().is_active() {
                        return;
                    }
                    state.1.let_go();
                    window.refresh();
                    // Released over the band it stays hovered, with no idle
                    // frame under a pointer that never left.
                    let next = if hitbox.is_hovered_at(event.position, window) {
                        ResizeHandleState::Hovered
                    } else {
                        ResizeHandleState::Idle
                    };
                    if state.set(next) {
                        window.refresh();
                    }
                }
            });
            ((), state)
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_kit::{Modifiers, TestAppContext, VisualTestContext, deferred, point};
    use std::cell::RefCell;

    thread_local! {
        /// Every state a band was drawn in, in order.
        pub(super) static PAINTED: RefCell<Vec<ResizeHandleState>> = const { RefCell::new(Vec::new()) };
        /// Every stretch a bar was drawn at, in order.
        pub(super) static STRETCHED: RefCell<Vec<f32>> = const { RefCell::new(Vec::new()) };
    }

    /// A split `width` wide and 100 tall at the window's origin, its first pane
    /// half of it, and optionally something floating over the divider.
    struct Host {
        extent: Pixels,
        width: Pixels,
        focus: FocusHandle,
        overlay: bool,
        /// The divider's furthest extent; the split's width by default.
        max: Option<Pixels>,
        appearance: Option<Appearance>,
    }

    impl Render for Host {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let host = cx.entity().downgrade();
            let split = SplitView::new(
                "split",
                "Panes",
                Axis::Horizontal,
                self.extent,
                px(0.)..=self.max.unwrap_or(self.width),
                self.focus.clone(),
            );
            let split = match &self.appearance {
                Some(a) => split.appearance(a),
                None => split,
            };
            div()
                .relative()
                .w(self.width)
                .h(px(100.))
                .child(
                    split
                    .render(div(), div(), move |extent, _, cx| {
                        host.update(cx, |host, cx| {
                            host.extent = extent;
                            cx.notify();
                        })
                        .ok();
                    }),
                )
                .when(self.overlay, |host| {
                    // A popover over the divider: deferred, so it paints last.
                    host.child(deferred(
                        div()
                            .id("popover")
                            .occlude()
                            .absolute()
                            .top_0()
                            .left(self.extent - px(24.))
                            .w(px(56.))
                            .h(px(100.)),
                    ))
                })
        }
    }

    fn open(cx: &mut TestAppContext, width: f32, overlay: bool) -> (Entity<Host>, &mut VisualTestContext) {
        cx.update(gpui_kit::init);
        let (host, cx) = cx.add_window_view(move |_, cx| Host {
            extent: px(width / 2.),
            width: px(width),
            focus: cx.focus_handle(),
            overlay,
            max: None,
            appearance: None,
        });
        draw(cx);
        (host, cx)
    }

    fn draw(cx: &mut VisualTestContext) {
        cx.update(|window, cx| window.draw(cx).clear(cx));
    }

    /// Presses at `from` on the split's middle line, drags to `to` and lets go.
    fn drag(cx: &mut VisualTestContext, from: f32, to: f32) {
        let at = |x: f32| point(px(x), px(50.));
        cx.simulate_mouse_move(at(from), None, Modifiers::default());
        draw(cx);
        cx.simulate_event(MouseDownEvent {
            position: at(from),
            modifiers: Modifiers::default(),
            button: MouseButton::Left,
            click_count: 1,
            first_mouse: false,
        });
        draw(cx);
        for step in 1..=4 {
            let x = from + (to - from) * step as f32 / 4.;
            cx.simulate_mouse_move(at(x), Some(MouseButton::Left), Modifiers::default());
            draw(cx);
        }
        cx.simulate_event(MouseUpEvent {
            position: at(to),
            modifiers: Modifiers::default(),
            button: MouseButton::Left,
            click_count: 1,
        });
        draw(cx);
    }

    fn extent(host: &Entity<Host>, cx: &mut VisualTestContext) -> Pixels {
        cx.update(|_, cx| host.read(cx).extent)
    }

    /// A split 600 wide whose divider may go no further than 400, in `motion`.
    fn open_bounded(cx: &mut TestAppContext, motion: crate::MotionLevel) -> (Entity<Host>, &mut VisualTestContext) {
        let appearance = cx.update(|cx| {
            let a = Appearance::initialize(cx, crate::Scheme::Light);
            cx.set_reduce_motion(false);
            a.for_app(cx).with_motion(motion).region(Some(crate::Density::Comfortable))
        });
        let (host, cx) = cx.add_window_view(move |_, cx| Host {
            extent: px(300.),
            width: px(600.),
            focus: cx.focus_handle(),
            overlay: false,
            max: Some(px(400.)),
            appearance: Some(appearance),
        });
        draw(cx);
        (host, cx)
    }

    fn last_stretch() -> f32 {
        STRETCHED.with(|stretched| stretched.borrow().last().copied().unwrap_or(0.))
    }

    /// Held past its limit, the bar follows with growing resistance while the
    /// extent stays at the limit; let go, it springs back to the limit.
    #[gpui_kit::test]
    fn a_divider_held_past_its_limit_stretches_and_springs_back(cx: &mut TestAppContext) {
        let (host, cx) = open_bounded(cx, crate::MotionLevel::Tactile);
        let at = |x: f32| point(px(x), px(50.));
        cx.simulate_mouse_move(at(302.), None, Modifiers::default());
        draw(cx);
        cx.simulate_event(MouseDownEvent { position: at(302.), modifiers: Modifiers::default(), button: MouseButton::Left, click_count: 1, first_mouse: false });
        draw(cx);
        for x in [350., 400., 450., 502.] {
            cx.simulate_mouse_move(at(x), Some(MouseButton::Left), Modifiers::default());
            draw(cx);
        }
        assert_eq!(extent(&host, cx), px(400.));
        // The bar's centre would be at 500: 100 past the limit, drawn about 20px past it.
        let held = last_stretch();
        assert!((held - crate::base::motion::rubber_band(100., 32.)).abs() < 0.5, "{held}");
        cx.simulate_event(MouseUpEvent { position: at(502.), modifiers: Modifiers::default(), button: MouseButton::Left, click_count: 1 });
        draw(cx);
        let released = last_stretch();
        assert!(released > 0. && released <= held, "{released} after {held}");
        std::thread::sleep(std::time::Duration::from_millis(400));
        draw(cx);
        assert_eq!(last_stretch(), 0.);
        assert_eq!(extent(&host, cx), px(400.));
    }

    /// Calm (and reduced motion, which resolves to it) stops hard at the limit.
    #[gpui_kit::test]
    fn a_calm_divider_stops_hard_at_its_limit(cx: &mut TestAppContext) {
        let (host, cx) = open_bounded(cx, crate::MotionLevel::Calm);
        drag(cx, 302., 502.);
        assert_eq!(extent(&host, cx), px(400.));
        STRETCHED.with(|stretched| assert!(stretched.borrow().iter().all(|stretch| *stretch == 0.)));
    }

    /// The bar spans 300..304; a press 10px off it, on the band's edge, takes
    /// the divider, which gpui-base's 9px band could not.
    #[gpui_kit::test]
    fn a_press_ten_pixels_off_the_bar_drags_it(cx: &mut TestAppContext) {
        let (host, cx) = open(cx, 600., false);
        drag(cx, 290., 400.);
        // The bar's centre follows the pointer: 400 - 2.
        assert_eq!(extent(&host, cx), px(398.));
        PAINTED.with(|painted| {
            let painted = painted.borrow();
            for state in [ResizeHandleState::Hovered, ResizeHandleState::Pressed, ResizeHandleState::Dragging] {
                assert!(painted.contains(&state), "{state:?} in {painted:?}");
            }
        });
    }

    /// A popover over the band takes the pointer: no hover, no press, no drag.
    #[gpui_kit::test]
    fn something_floating_over_the_band_blocks_it(cx: &mut TestAppContext) {
        let (host, cx) = open(cx, 600., true);
        drag(cx, 296., 400.);
        assert_eq!(extent(&host, cx), px(300.));
        PAINTED.with(|painted| {
            assert!(painted.borrow().iter().all(|state| *state == ResizeHandleState::Idle));
        });
    }

    /// An arrow moves the divider 2% of the container, whatever its width.
    #[gpui_kit::test]
    fn an_arrow_steps_two_percent_of_the_container(cx: &mut TestAppContext) {
        for (width, stepped) in [(500., 260.), (1000., 520.)] {
            let (host, cx) = open(cx, width, false);
            cx.update(|window, cx| {
                let focus = host.read(cx).focus.clone();
                focus.focus(window, cx);
            });
            cx.simulate_keystrokes("right");
            draw(cx);
            assert_eq!(extent(&host, cx), px(stepped));
        }
    }
}
