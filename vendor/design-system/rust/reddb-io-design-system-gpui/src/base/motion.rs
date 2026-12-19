use crate::{Appearance, MotionSpec, SpringSpec};
use gpui_kit::{
    Animation, AnimationExt as _, AnyElement, App, BoxShadow, Div, ElementId, InteractiveElement,
    IntoElement, MouseButton, ParentElement, Pixels, StatefulInteractiveElement, Styled, Window,
    div, linear_color_stop, linear_gradient, px, relative, white,
};
use std::{cell::Cell, rc::Rc, time::Duration};

/// A zero-blur spread shadow fills transparent controls on the WebGL
/// backend. Use the same two-pixel stroke as the tab strip there.
pub(super) fn focus_ring(
    style: gpui_kit::StyleRefinement,
    color: gpui_kit::Hsla,
) -> gpui_kit::StyleRefinement {
    #[cfg(target_family = "wasm")]
    return style.border_2().border_color(color);
    #[cfg(not(target_family = "wasm"))]
    style.shadow(vec![
        BoxShadow::new(px(0.), px(0.), color).spread_radius(px(2.)),
    ])
}

const DEFAULT_CURVE: [f32; 4] = [0.2, 0., 0., 1.];

/// CSS cubic-bezier uses elapsed time as x. Invert x before evaluating y.
fn eased(time: f32, [x1, y1, x2, y2]: [f32; 4]) -> f32 {
    if time <= 0. || time >= 1. {
        return time.clamp(0., 1.);
    }
    let cubic = |t: f32, a: f32, b: f32| {
        let s = 1. - t;
        3. * s * s * t * a + 3. * s * t * t * b + t * t * t
    };
    let (mut lo, mut hi) = (0., 1.);
    for _ in 0..12 {
        let mid = (lo + hi) * 0.5;
        if cubic(mid, x1, x2) < time {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    cubic((lo + hi) * 0.5, y1, y2)
}

/// A newly mounted switch starts at its real position. When the user reverses
/// a transition, the next segment starts at the last painted value.
#[derive(Clone, Copy)]
struct Transition {
    target: bool,
    from: f32,
    value: f32,
    start: Duration,
}

impl Transition {
    fn resting(target: bool) -> Self {
        let value = if target { 1. } else { 0. };
        Self {
            target,
            from: value,
            value,
            start: Duration::ZERO,
        }
    }

    fn sample(&mut self, target: bool, now: Duration, ms: u32, curve: [f32; 4]) -> bool {
        if ms == 0 {
            *self = Self::resting(target);
            return false;
        }
        if target != self.target {
            self.start = now;
            self.target = target;
            self.from = self.value;
        }
        let end = if target { 1. } else { 0. };
        if self.from == end || self.value == end {
            return false;
        }
        let t = (now.saturating_sub(self.start).as_secs_f32() * 1000. / ms as f32).min(1.);
        self.value = if t == 1. {
            end
        } else {
            self.from + (end - self.from) * eased(t, curve)
        };
        t < 1.
    }
}

/// Animate a binary transition, including interrupted reversals.
pub(super) fn transition_progress(
    id: ElementId,
    checked: bool,
    ms: u32,
    appearance: &Appearance,
    window: &mut Window,
    cx: &mut App,
) -> f32 {
    let now = cx.background_executor().now();
    let state = window.use_keyed_state((id, "transition-progress"), cx, |_, _| {
        (now, Cell::new(Transition::resting(checked)))
    });
    let (epoch, transition) = state.read(cx);
    let mut next = transition.get();
    if next.sample(
        checked,
        now.duration_since(*epoch),
        ms,
        appearance
            .system
            .tokens
            .press_easing
            .unwrap_or(DEFAULT_CURVE),
    ) {
        window.request_animation_frame();
    }
    transition.set(next);
    next.value
}

/// A binary position that settles on the motion level's spring: a hint of
/// give at tactile, a bounce at expressive and a ring at playful. A reversal starts from the last painted value.
#[derive(Clone, Copy)]
struct Settle {
    target: bool,
    from: f32,
    value: f32,
    start: Duration,
}

impl Settle {
    fn resting(target: bool) -> Self {
        let value = if target { 1. } else { 0. };
        Self { target, from: value, value, start: Duration::ZERO }
    }

    /// `run` is the settle time at this Density; the spring's own clock is
    /// scaled to it so a Tiny region finishes sooner on the same curve.
    fn sample(&mut self, target: bool, now: Duration, spring: Option<(SpringSpec, Duration)>) -> bool {
        let Some((spring, run)) = spring.filter(|(_, run)| !run.is_zero()) else {
            *self = Self::resting(target);
            return false;
        };
        if target != self.target {
            self.start = now;
            self.target = target;
            self.from = self.value;
        }
        let end = if target { 1. } else { 0. };
        if self.from == end {
            self.value = end;
            return false;
        }
        let t = now.saturating_sub(self.start).as_secs_f32() / run.as_secs_f32();
        if t >= 1. {
            self.value = end;
            return false;
        }
        let seconds = t * spring.settle_ms as f32 / 1000.;
        self.value = self.from + (end - self.from) * spring.position(seconds);
        true
    }
}

/// Like [`transition_progress`], on the motion level's settle spring. The
/// value may pass 1 or 0 briefly while it overshoots; `None` settles at once.
pub(super) fn settle_progress(
    id: ElementId,
    target: bool,
    disabled: bool,
    appearance: &Appearance,
    window: &mut Window,
    cx: &mut App,
) -> f32 {
    let now = cx.background_executor().now();
    let state = window.use_keyed_state((id, "settle-progress"), cx, |_, _| {
        (now, Cell::new(Settle::resting(target)))
    });
    let (epoch, settle) = state.read(cx);
    let mut next = settle.get();
    let spring = if disabled { None } else { appearance.settle() };
    if next.sample(target, now.duration_since(*epoch), spring) {
        window.request_animation_frame();
    }
    settle.set(next);
    next.value
}

/// A selection edge moving between siblings, as the web Tabs indicator: its
/// offset from the selected sibling, in sibling sizes, settling to 0 on the
/// motion level's spring. A move mid-slide starts from where the edge is.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Slide {
    index: usize,
    from: f32,
    offset: f32,
    start: Duration,
}

impl Slide {
    fn resting(index: usize) -> Self {
        Self { index, from: 0., offset: 0., start: Duration::ZERO }
    }

    fn sample(&mut self, index: usize, now: Duration, spring: Option<(SpringSpec, Duration)>) -> f32 {
        if index != self.index {
            self.from = self.offset + self.index as f32 - index as f32;
            self.index = index;
            self.start = now;
        }
        self.offset = match spring.filter(|(_, run)| !run.is_zero()) {
            Some((spring, run)) => {
                let t = now.saturating_sub(self.start).as_secs_f32() / run.as_secs_f32();
                if t >= 1. {
                    0.
                } else {
                    self.from * (1. - spring.position(t * spring.settle_ms as f32 / 1000.))
                }
            }
            None => 0.,
        };
        self.offset
    }
}

/// How far, in sibling sizes, a selection edge still sits from sibling
/// `index`: negative while it arrives from an earlier sibling. Calm and
/// reduced motion land at once.
pub(super) fn settle_offset(
    id: ElementId,
    index: usize,
    appearance: &Appearance,
    window: &mut Window,
    cx: &mut App,
) -> f32 {
    let now = cx.background_executor().now();
    let state = window.use_keyed_state((id, "settle-offset"), cx, |_, _| {
        (now, Cell::new(Slide::resting(index)))
    });
    let (epoch, slide) = state.read(cx);
    let mut next = slide.get();
    let offset = next.sample(index, now.duration_since(*epoch), appearance.settle());
    if offset != 0. {
        window.request_animation_frame();
    }
    slide.set(next);
    offset
}

/// A count toward a target that keeps its speed when the target moves, as
/// the web `valueTicker` does: the offset follows a cubic Hermite with
/// x(0) = x0, x'(0) = v0 and x(T) = x'(T) = 0.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Ticker {
    target: f64,
    x0: f64,
    v0: f64,
    start: Duration,
    run: Duration,
}

impl Ticker {
    pub(super) fn resting(target: f64) -> Self {
        Self { target, x0: 0., v0: 0., start: Duration::ZERO, run: Duration::ZERO }
    }

    /// Value and velocity (units per second) at `now`, and whether it is still moving.
    pub(super) fn sample(&self, now: Duration) -> (f64, f64, bool) {
        let total = self.run.as_secs_f64();
        let t = now.saturating_sub(self.start).as_secs_f64().min(total);
        if total <= 0. || t >= total {
            return (self.target, 0., false);
        }
        let a = -(3. * self.x0 + 2. * self.v0 * total) / (total * total);
        let b = (2. * self.x0 + self.v0 * total) / (total * total * total);
        (
            self.target + self.x0 + self.v0 * t + a * t * t + b * t * t * t,
            self.v0 + 2. * a * t + 3. * b * t * t,
            true,
        )
    }

    /// Head for a new target from wherever the count is, keeping its velocity.
    pub(super) fn retarget(&self, target: f64, now: Duration, run: Duration) -> Self {
        let (value, velocity, _) = self.sample(now);
        Self { target, x0: value - target, v0: velocity, start: now, run }
    }
}

/// The current reading of a count toward `target`. A leg runs twice the
/// level's settle time at this Density; calm and reduced motion jump.
pub(super) fn count_toward(
    id: ElementId,
    target: f64,
    appearance: &Appearance,
    window: &mut Window,
    cx: &mut App,
) -> f64 {
    let now = cx.background_executor().now();
    let state = window.use_keyed_state((id, "count-toward"), cx, |_, _| {
        (now, Cell::new(Ticker::resting(target)))
    });
    let (epoch, ticker) = state.read(cx);
    let time = now.duration_since(*epoch);
    let mut current = ticker.get();
    if current.target != target {
        current = match appearance.settle() {
            Some((_, run)) => current.retarget(target, time, run * 2),
            None => Ticker::resting(target),
        };
        ticker.set(current);
    }
    let (value, _, moving) = current.sample(time);
    if moving {
        window.request_animation_frame();
    }
    value
}

#[derive(Clone, Copy, Default, PartialEq)]
struct Interaction {
    hover: bool,
    pointer: bool,
    keyboard: bool,
}

#[derive(Clone, Copy)]
pub(super) struct ControlFrame {
    pub hovered: bool,
    pub pressed: bool,
    /// How far the hover has eased in, 0 to 1 (only where the control lifts).
    pub hover: f32,
    /// How far the press has eased in, 0 to 1.
    pub press: f32,
    pub scale: f32,
    pub lift: Pixels,
    pub glow: f32,
    pub sweep: Option<f32>,
}

/// Selection controls compress in place, without a button's lift or sheen.
pub(super) fn selection_motion<E: Styled + StatefulInteractiveElement>(
    el: E,
    id: ElementId,
    appearance: &Appearance,
    disabled: bool,
    window: &mut Window,
    cx: &mut App,
) -> (E, ControlFrame) {
    interaction(el, id, appearance, disabled, false, window, cx)
}

/// Keep the input target stationary. Only the painted surface moves.
/// Key and pointer listeners observe the native control without handling activation.
pub(super) fn control_motion<E: Styled + StatefulInteractiveElement>(
    el: E,
    id: ElementId,
    appearance: &Appearance,
    disabled: bool,
    window: &mut Window,
    cx: &mut App,
) -> (E, ControlFrame) {
    interaction(el, id, appearance, disabled, true, window, cx)
}

fn interaction<E: Styled + StatefulInteractiveElement>(
    el: E,
    id: ElementId,
    appearance: &Appearance,
    disabled: bool,
    lift: bool,
    window: &mut Window,
    cx: &mut App,
) -> (E, ControlFrame) {
    let spec = appearance.motion_spec();
    let now = cx.background_executor().now();
    let state = window.use_keyed_state((id, "control-motion"), cx, |_, _| {
        (
            now,
            Rc::new(Cell::new(Interaction::default())),
            Cell::new((Transition::resting(false), Transition::resting(false))),
        )
    });
    let (epoch, input, animation) = state.read(cx);
    let time = now.duration_since(*epoch);
    if disabled {
        input.set(Interaction::default());
    }
    let current = input.get();
    let pressed = current.keyboard || current.pointer;
    let (mut hover, mut press) = animation.get();
    let ms = if disabled { 0 } else { spec.press_duration_ms };
    // The level's own curve, as the web's `--reddb-easing-spring`.
    let curve = spec
        .spring_easing
        .or(appearance.system.tokens.press_easing)
        .unwrap_or(DEFAULT_CURVE);
    let animate_hover = hover.sample(current.hover && lift, time, ms, curve);
    let animate_press = press.sample(pressed, time, ms, curve);
    // The sweep uses the same slow-duration multiplier as .reddb-sheen.
    let sweep_ms = appearance.system.tokens.sheen_duration_ms.unwrap_or(580);
    let progress = time.saturating_sub(hover.start).as_secs_f32() * 1000. / sweep_ms.max(1) as f32;
    let sweep =
        (lift && ms > 0 && current.hover && !pressed && spec.sheen_opacity > 0. && progress < 1.)
            .then(|| {
                eased(
                    progress,
                    appearance
                        .system
                        .tokens
                        .sheen_easing
                        .unwrap_or(DEFAULT_CURVE),
                )
            });
    if animate_hover || animate_press || sweep.is_some() {
        window.request_animation_frame();
    }
    animation.set((hover, press));
    let frame = ControlFrame {
        hovered: current.hover,
        pressed,
        hover: hover.value,
        press: press.value,
        scale: 1. - (1. - spec.press_scale) * press.value,
        lift: px(spec.hover_lift_px * hover.value * (1. - press.value)),
        glow: spec.glow_opacity * hover.value,
        sweep,
    };
    if disabled {
        return (el, frame);
    }
    let change = |apply: fn(&mut Interaction, bool)| {
        let input = input.clone();
        move |next: bool, window: &mut Window| {
            let mut flags = input.get();
            apply(&mut flags, next);
            if flags != input.replace(flags) {
                window.refresh();
            }
        }
    };
    let over = change(|flags, on| {
        flags.hover = on;
        if !on {
            flags.pointer = false;
        }
    });
    let down = change(|flags, on| flags.pointer = on);
    let up = down.clone();
    let outside = down.clone();
    let key_down = change(|flags, on| flags.keyboard = on);
    let key_up = key_down.clone();
    let el = el
        .on_hover(move |active, window, _| over(*active, window))
        // Capture phase: a native part that stops the press, such as a slider
        // thumb starting a drag, still shows it.
        .capture_any_mouse_down(move |event, window, _| {
            if event.button == MouseButton::Left {
                down(true, window);
            }
        })
        .on_mouse_up(MouseButton::Left, move |_, window, _| up(false, window))
        .on_mouse_up_out(MouseButton::Left, move |_, window, _| {
            outside(false, window)
        })
        .on_key_down(move |e, window, _| {
            key_down(
                matches!(e.keystroke.key.as_str(), "space" | "enter"),
                window,
            );
        })
        .on_key_up(move |e, window, _| {
            if matches!(e.keystroke.key.as_str(), "space" | "enter") {
                key_up(false, window);
            }
        });
    (el, frame)
}

/// How much a range thumb grows under the pointer, as the web `rangeScale`:
/// 1 + depth × 3.5 on hover and 1 + depth × 5.5 while held, rounded to
/// hundredths, where depth is the level's press depth. Calm never grows.
pub(super) fn range_scale(spec: &MotionSpec, hover: f32, press: f32) -> f32 {
    if spec.press_duration_ms == 0 {
        return 1.;
    }
    let depth = 1. - spec.press_scale;
    let grow = |factor: f32| ((1. + depth * factor) * 100.).round() / 100. - 1.;
    1. + grow(3.5) * hover * (1. - press) + grow(5.5) * press
}

impl ControlFrame {
    /// A tab or toggle can change its painted bounds without disturbing
    /// neighbouring segments or their keyboard focus targets.
    pub(super) fn selection_face(&self, a: &Appearance, selected: bool) -> Div {
        let palette = a.palette();
        let mut face = div().rounded(a.radius());
        if selected {
            face = face.bg(palette.selected.gpui());
        } else if self.hovered || self.pressed {
            face = face.bg(palette.hover.gpui());
        }
        self.face(a, face, false)
    }

    /// GPUI doesn't scale a DOM subtree. Center the painted face inside
    /// the original bounds so a press can never reflow adjacent controls.
    pub(super) fn face(&self, a: &Appearance, face: Div, sheen: bool) -> Div {
        let mut face = face
            .relative()
            .w(relative(self.scale))
            .h(relative(self.scale));
        if sheen && self.glow > 0. {
            let glow = a
                .palette()
                .primary
                .gpui()
                .opacity((self.glow * 1.8).min(1.));
            face = face.shadow(vec![
                BoxShadow::new(px(0.), px(6.), glow)
                    .blur_radius(px(20.))
                    .spread_radius(px(-4.)),
            ]);
        }
        if sheen && let Some(t) = self.sweep {
            let opacity = (t.min(1. - t) * 5.).min(1.) * a.motion_spec().sheen_opacity * 1.4;
            let clear = linear_color_stop(white().opacity(0.), 0.);
            let peak = linear_color_stop(white().opacity(opacity), 1.);
            let stripe = div()
                .absolute()
                .left(relative(-1.4 + 3.8 * t))
                .size_full()
                .flex()
                .child(
                    div()
                        .flex_1()
                        .h_full()
                        .bg(linear_gradient(110., clear, peak)),
                )
                .child(
                    div()
                        .flex_1()
                        .h_full()
                        .bg(linear_gradient(290., clear, peak)),
                );
            face = face.overflow_hidden().child(stripe);
        }
        div()
            .absolute()
            .left_0()
            .top(-self.lift)
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .child(face)
    }
}

/// Applies card/surface hover lift and ambient glow driven by `Appearance::motion_spec()`.
/// - `Calm`: static (no lift, no glow)
/// - `Tactile`: subtle ambient hover shadow (`glow_opacity: 0.08`)
/// - `Expressive` / `Playful`: `-2px` / `-3px` lift + stronger ambient shadow
pub(crate) fn with_hover_lift<E: Styled + InteractiveElement>(
    el: E,
    appearance: &Appearance,
    disabled: bool,
) -> E {
    if disabled {
        return el;
    }
    let motion = appearance.motion_spec();
    let lift = motion.hover_lift_px;
    let glow_alpha = (motion.glow_opacity * 0.65).min(0.35);
    if lift <= 0.0 && glow_alpha <= 0.0 {
        return el;
    }
    let shadow_color = appearance.palette().ink.gpui().opacity(glow_alpha);
    el.relative().hover(move |style| {
        let style = if lift > 0.0 {
            style.top(px(-lift))
        } else {
            style
        };
        if glow_alpha > 0.0 {
            style.shadow(vec![
                BoxShadow::new(px(0.), px(6.), shadow_color).blur_radius(px(16.)),
            ])
        } else {
            style
        }
    })
}

/// Animates a floating overlay surface (Popover, Tooltip, LinkPreview, Menu)
/// popping into place over `press_duration_ms` with cubic ease-out (`0ms` static on `Calm`).
pub(crate) fn surface_pop<E: Styled + IntoElement + 'static>(
    el: E,
    id: impl Into<ElementId>,
    appearance: &Appearance,
) -> AnyElement {
    let ms = appearance.motion_spec().press_duration_ms;
    if ms == 0 {
        return el.into_any_element();
    }
    el.with_animation(
        id,
        Animation::new(Duration::from_millis(u64::from(ms))),
        move |el, progress| {
            let remaining = (1.0 - progress).powi(3);
            el.relative()
                .top(px(-4.) * remaining)
                .opacity((1.0 - remaining).clamp(0.0, 1.0))
        },
    )
    .into_any_element()
}

/// Animates a panel, notification, disclosure, accordion, or tab reveal gliding in
/// from `(dx, dy)` over `slide_duration_ms` with cubic ease-out (`0ms` static on `Calm`).
pub(crate) fn slide_reveal<E: Styled + IntoElement + 'static>(
    el: E,
    id: impl Into<ElementId>,
    appearance: &Appearance,
    dx: Pixels,
    dy: Pixels,
) -> AnyElement {
    let ms = appearance.motion_spec().slide_duration_ms;
    if ms == 0 {
        return el.into_any_element();
    }
    el.with_animation(
        id,
        Animation::new(Duration::from_millis(u64::from(ms))),
        move |el, progress| {
            let remaining = (1.0 - progress).powi(3);
            el.relative()
                .left(dx * remaining)
                .top(dy * remaining)
                .opacity((1.0 - remaining).clamp(0.0, 1.0))
        },
    )
    .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::MotionLevel;

    #[test]
    fn a_range_thumb_grows_by_the_level_like_the_web() {
        let at = |level| MotionSpec::default_for(level);
        let rest = |level| range_scale(&at(level), 0., 0.);
        let hover = |level| range_scale(&at(level), 1., 0.);
        let held = |level| range_scale(&at(level), 1., 1.);
        for level in MotionLevel::ALL {
            assert_eq!(rest(level), 1.);
        }
        assert_eq!(hover(MotionLevel::Calm), 1.);
        assert_eq!(held(MotionLevel::Calm), 1.);
        assert!((hover(MotionLevel::Tactile) - 1.09).abs() < 1e-5);
        assert!((held(MotionLevel::Tactile) - 1.14).abs() < 1e-5);
        assert!((hover(MotionLevel::Playful) - 1.25).abs() < 1e-5);
        assert!((held(MotionLevel::Playful) - 1.39).abs() < 1e-5);
        assert!(held(MotionLevel::Expressive) > held(MotionLevel::Tactile));
    }

    #[test]
    fn springs_settle_with_the_web_tokens() {
        use crate::{SpringName, SpringSpec};
        let names = [SpringName::Snappy, SpringName::Bouncy, SpringName::Springy, SpringName::Gentle];
        // `--reddb-spring-*-duration` in packages/tokens/dist/tokens.css.
        assert_eq!(names.map(|n| SpringSpec::default_for(n).settle_ms), [320, 540, 780, 570]);
        let bouncy = SpringSpec::default_for(SpringName::Bouncy);
        assert!((0..54).any(|ms| bouncy.position(ms as f32 / 100.) > 1.));
        assert!((bouncy.position(0.54) - 1.).abs() <= 0.005);
        // Each level that moves is springier than the one before it.
        let peak = |name| (0..100).map(|ms| SpringSpec::default_for(name).position(ms as f32 / 100.)).fold(0., f32::max);
        assert!(peak(SpringName::Snappy) < peak(SpringName::Bouncy));
        assert!(peak(SpringName::Bouncy) < peak(SpringName::Springy));
        let gentle = SpringSpec::default_for(SpringName::Gentle);
        assert!((0..100).all(|ms| gentle.position(ms as f32 / 100.) <= 1.));
    }

    #[test]
    fn a_count_keeps_its_speed_when_the_target_moves() {
        let run = Duration::from_millis(600);
        let leg = Ticker::resting(0.).retarget(100., Duration::ZERO, run);
        let mid = Duration::from_millis(200);
        let (value, velocity, moving) = leg.sample(mid);
        assert!(moving && value > 0. && value < 100. && velocity > 0.);
        let turned = leg.retarget(40., mid, run);
        let (again, kept, _) = turned.sample(mid);
        assert!((again - value).abs() < 1e-9 && (kept - velocity).abs() < 1e-9);
        assert_eq!(turned.sample(mid + run), (40., 0., false));
    }

    #[test]
    fn a_tab_edge_slides_from_the_last_tab_and_settles() {
        use crate::{SpringName, SpringSpec};
        let spring = Some((SpringSpec::default_for(SpringName::Bouncy), Duration::from_millis(520)));
        let mut slide = Slide::resting(0);
        // From the first tab to the third: the edge starts two tabs back.
        assert!((slide.sample(2, Duration::ZERO, spring) + 2.).abs() < 1e-6);
        let mid = slide.sample(2, Duration::from_millis(100), spring);
        assert!(mid > -2. && mid < 0.);
        // Turning back mid-slide starts from where the edge is, not from a tab.
        assert!((slide.sample(1, Duration::from_millis(100), spring) - (mid + 1.)).abs() < 1e-5);
        assert_eq!(slide.sample(1, Duration::from_millis(620), spring), 0.);
        // Calm and reduced motion land at once.
        assert_eq!(Slide::resting(0).sample(3, Duration::ZERO, None), 0.);
    }

    #[test]
    fn css_curve_is_solved_at_elapsed_time() {
        // At parameter 0.5 the control curve passes through (0.2, 0.5).
        assert!((eased(0.2, DEFAULT_CURVE) - 0.5).abs() < 0.001);
    }

    #[test]
    fn transitions_reverse_in_place_and_settle_immediately_when_motion_is_off() {
        let mut thumb = Transition::resting(true);
        assert!(!thumb.sample(true, Duration::ZERO, 200, DEFAULT_CURVE));
        assert_eq!(thumb.value, 1.);
        assert!(thumb.sample(false, Duration::ZERO, 200, DEFAULT_CURVE));
        let halfway = Duration::from_millis(100);
        assert!(thumb.sample(false, halfway, 200, DEFAULT_CURVE));
        let at_reversal = thumb.value;
        assert!(at_reversal > 0. && at_reversal < 1.);
        assert!(thumb.sample(true, halfway, 200, DEFAULT_CURVE));
        assert_eq!(thumb.value, at_reversal);
        assert!(!thumb.sample(true, halfway, 0, DEFAULT_CURVE));
        assert_eq!(thumb.value, 1.);
        assert!(!thumb.sample(false, halfway, 0, DEFAULT_CURVE));
        assert_eq!(thumb.value, 0.);
    }
}
