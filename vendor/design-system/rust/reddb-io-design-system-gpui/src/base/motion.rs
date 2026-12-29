use crate::{Appearance, MotionSpec, SpringSpec};
use gpui_kit::{
    Animation, AnimationExt as _, AnyElement, App, BoxShadow, Bounds, Div, ElementId, InteractiveElement,
    IntoElement, MouseButton, ParentElement, Pixels, StatefulInteractiveElement, Styled, Window,
    div, linear_color_stop, linear_gradient, point, px, relative, size, white,
};
use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, HashSet},
    hash::Hash,
    rc::Rc,
    time::{Duration, Instant},
};

/// How far the scroll shadow under a sticky header has come in: 0 at rest,
/// 1 once `range` (one row) has passed under it. As the web's
/// `scrollProgress`, it follows the scroll position, so calm and reduced
/// motion keep it.
pub(crate) fn scroll_progress(top: f32, range: f32) -> f32 {
    if top <= 0. {
        0.
    } else if range > 0. {
        (top / range).min(1.)
    } else {
        1.
    }
}

/// The scroll shadow under a sticky header `progress` of the way in: the
/// small shadow, its colour at `progress` of its opacity. None at rest.
pub(crate) fn scroll_shadow(appearance: &Appearance, progress: f32) -> Vec<BoxShadow> {
    if progress <= 0. {
        return Vec::new();
    }
    vec![appearance.shadow_token(crate::ShadowStep::Sm).box_shadow(progress)]
}

/// The scroll shadow cast over a scroll region from an edge `top` down its
/// box: a strip that shows only what falls below the edge, as the web's box
/// shadow under a sticky header or a region's top edge. Paint it after the
/// rows, in a relative parent. None at rest.
pub(crate) fn scroll_shade(appearance: &Appearance, progress: f32, top: Pixels) -> Option<AnyElement> {
    use gpui_kit::TestSupportExt as _;
    (progress > 0.).then(|| {
        let reach = px(8.);
        div()
            .id("scroll-shadow")
            .test_support()
            .absolute()
            .top(top)
            .left_0()
            .w_full()
            .h(reach)
            .overflow_hidden()
            .child(div().absolute().top(-reach).left(-reach).right(-reach).h(reach).shadow(scroll_shadow(appearance, progress)))
            .into_any_element()
    })
}

/// How far a scroll region's top edge shadow has come in: `handle`'s offset
/// over one row of `range`.
pub(crate) fn scroll_handle_progress(handle: &gpui_kit::ScrollHandle, range: Pixels) -> f32 {
    scroll_progress(-f32::from(handle.offset().y), f32::from(range))
}

/// A zero-blur spread shadow fills transparent controls on the WebGL
/// backend. Use the same two-pixel stroke as the tab strip there.
pub(crate) fn focus_ring<S: Styled>(style: S, color: gpui_kit::Hsla) -> S {
    #[cfg(target_family = "wasm")]
    return style.border_2().border_color(color);
    #[cfg(not(target_family = "wasm"))]
    style.shadow(vec![
        BoxShadow::new(px(0.), px(0.), color).spread_radius(px(2.)),
    ])
}

const DEFAULT_CURVE: [f32; 4] = [0.2, 0., 0., 1.];

/// CSS cubic-bezier uses elapsed time as x. Invert x before evaluating y.
pub(crate) fn eased(time: f32, [x1, y1, x2, y2]: [f32; 4]) -> f32 {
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
    let curve = appearance.system.tokens.press_easing.unwrap_or(DEFAULT_CURVE);
    transition_on(id, checked, ms, curve, window, cx)
}

/// The elapsed share of a binary transition, uneased, for a caller that plays
/// its own keyframes over it, as a web `@keyframes` eases each step.
pub(crate) fn transition_time(
    id: ElementId,
    checked: bool,
    ms: u32,
    window: &mut Window,
    cx: &mut App,
) -> f32 {
    transition_on(id, checked, ms, [0., 0., 1., 1.], window, cx)
}

fn transition_on(
    id: ElementId,
    checked: bool,
    ms: u32,
    curve: [f32; 4],
    window: &mut Window,
    cx: &mut App,
) -> f32 {
    let now = cx.background_executor().now();
    let state = window.use_keyed_state((id, "transition-progress"), cx, |_, _| {
        (now, Cell::new(Transition::resting(checked)))
    });
    let (epoch, transition) = state.read(cx);
    let mut next = transition.get();
    if next.sample(checked, now.duration_since(*epoch), ms, curve) {
        window.request_animation_frame();
    }
    transition.set(next);
    next.value
}

/// A binary position that settles on one of the motion level's springs (the
/// travel spring for a part that moves, the pop spring for one that changes in
/// place): a hint of give at tactile, more bounce at each level after. A reversal starts from the last painted value.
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

/// Like [`settle_progress`], on the motion level's pop spring: for an
/// in-place change (a scale, an opacity) rather than a part that travels.
/// Calm and reduced motion land at once.
pub(super) fn pop_progress(
    id: ElementId,
    target: bool,
    disabled: bool,
    appearance: &Appearance,
    window: &mut Window,
    cx: &mut App,
) -> f32 {
    let now = cx.background_executor().now();
    let state = window.use_keyed_state((id, "pop-progress"), cx, |_, _| {
        (now, Cell::new(Settle::resting(target)))
    });
    let (epoch, pop) = state.read(cx);
    let mut next = pop.get();
    let spring = if disabled { None } else { appearance.pop() };
    if next.sample(target, now.duration_since(*epoch), spring) {
        window.request_animation_frame();
    }
    pop.set(next);
    next.value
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

/// How far past its limit a drag may be drawn, in px, by Density (Tiny,
/// Compact, Comfortable, Spacious): half at Tiny. The web's `RUBBER_BAND_REACH`
/// (`kits/base/src/core/rubber-band.ts`).
pub(crate) const RUBBER_BAND_REACH: [f32; 4] = [16., 32., 32., 32.];

/// How much of the pointer's first pixels past the limit the drawn stretch
/// follows: the web's `RUBBER_BAND_GIVE`.
pub(crate) const RUBBER_BAND_GIVE: f32 = 0.55;

/// The stretch drawn for a drag `over` px past its limit (signed), as the
/// web's `rubberBand`: it follows at `RUBBER_BAND_GIVE` at first, then gives
/// less and less, approaching `reach`.
pub(crate) fn rubber_band(over: f32, reach: f32) -> f32 {
    if reach <= 0. || !over.is_finite() || over == 0. {
        return 0.;
    }
    over.signum() * reach * (1. - 1. / (RUBBER_BAND_GIVE * over.abs() / reach + 1.))
}

/// The reach a drag stretches by at this Density, as the web's
/// `rubberBandReach`: 0 at calm and under reduced motion, where it stops hard.
pub(crate) fn rubber_band_reach(appearance: &Appearance) -> f32 {
    if appearance.settle().is_none() {
        return 0.;
    }
    match appearance.density() {
        crate::Density::Tiny => RUBBER_BAND_REACH[0],
        crate::Density::Compact => RUBBER_BAND_REACH[1],
        crate::Density::Comfortable => RUBBER_BAND_REACH[2],
        crate::Density::Spacious => RUBBER_BAND_REACH[3],
    }
}

/// What is left of a stretch of `from` px let go `elapsed` ago, springing back
/// on `snappy` × the Density tempo, as the web's `snapBack`; `None` once it has
/// landed, and at once at calm and under reduced motion.
pub(crate) fn snap_back(appearance: &Appearance, from: f32, elapsed: Duration) -> Option<f32> {
    appearance.settle()?;
    let spring = appearance.spring(crate::SpringName::Snappy);
    let tempo = appearance.motion_tempo();
    let run = spring.settle_ms as f32 * tempo / 1000.;
    let seconds = elapsed.as_secs_f32();
    if from == 0. || seconds >= run {
        return None;
    }
    Some(from * (1. - spring.position(seconds / tempo)))
}

/// Stagger steps in one arrival: rows past the last step enter with it. The
/// web `ARRIVAL_STEPS` and the tokens' `STAGGER_STEPS`.
pub(crate) const ARRIVAL_STEPS: usize = 8;

/// How long an arrival is remembered, as the web `ARRIVAL_MEMORY_MS`: the
/// longest travel spring (springy, 590ms) plus every stagger step at the
/// slowest level (56ms × 7), rounded up. A row drawn later than this (a
/// virtualized row scrolled into view) does not move.
pub(crate) const ARRIVAL_MEMORY: Duration = Duration::from_millis(1000);

/// Which rows of a live collection just arrived, so they can enter on the
/// motion level's settle spring one stagger step apart: the web
/// `ArrivalTracker` (`kits/base/src/core/arrivals.ts`). Nothing arrives on
/// the first load, or when every key changed at once (a new result).
pub(crate) struct Arrivals<K> {
    seen: Option<HashSet<K>>,
    arrived: HashMap<K, (usize, Instant)>,
}

impl<K> Default for Arrivals<K> {
    fn default() -> Self {
        Self { seen: None, arrived: HashMap::new() }
    }
}

impl<K: Eq + Hash + Clone> Arrivals<K> {
    /// Reads the collection's keys in display order at `now`.
    pub(crate) fn update(&mut self, keys: impl IntoIterator<Item = K>, now: Instant) {
        let keys: Vec<K> = keys.into_iter().collect();
        let mut fresh = Vec::new();
        let mut kept = 0;
        if let Some(seen) = self.seen.as_ref().filter(|seen| !seen.is_empty()) {
            for key in &keys {
                if seen.contains(key) {
                    kept += 1;
                } else {
                    fresh.push(key.clone());
                }
            }
        }
        let seen: HashSet<K> = keys.into_iter().collect();
        self.arrived
            .retain(|key, (_, at)| seen.contains(key) && now.saturating_duration_since(*at) < ARRIVAL_MEMORY);
        if kept > 0 {
            for (step, key) in fresh.into_iter().enumerate() {
                self.arrived.insert(key, (step.min(ARRIVAL_STEPS - 1), now));
            }
        }
        self.seen = Some(seen);
    }

    /// [`Self::update`] for a list that says itself which of its rows were `here`, as a tree does
    /// for the rows a filter gives back.
    pub(crate) fn update_from(&mut self, here: HashSet<K>, keys: impl IntoIterator<Item = K>, now: Instant) {
        self.seen = Some(here);
        self.update(keys, now);
    }

    /// Has one row come in again, where it was put.
    pub(crate) fn land(&mut self, key: K, now: Instant) {
        self.arrived.insert(key, (0, now));
    }

    /// Forgets the collection, so the next update is a first load.
    pub(crate) fn reset(&mut self) {
        self.seen = None;
        self.arrived.clear();
    }

    /// Each row still arriving at `now`, with where it is on its way in.
    pub(crate) fn frames(&self, appearance: &Appearance, now: Instant) -> HashMap<K, ArrivalFrame> {
        self.arrived
            .iter()
            .filter_map(|(key, (step, at))| {
                arrival_frame(appearance, *step, now.saturating_duration_since(*at)).map(|frame| (key.clone(), frame))
            })
            .collect()
    }
}

/// Where the rows of a short list whose rows all stay drawn are on their way in, each by its
/// key, as the web's `EntryArrivals`. It draws on until they have landed. A list that is not
/// drawn for a frame starts over.
pub(crate) fn row_arrivals<K: Eq + Hash + Clone + 'static>(
    id: ElementId,
    keys: impl IntoIterator<Item = K>,
    appearance: &Appearance,
    window: &mut Window,
    cx: &mut App,
) -> HashMap<K, ArrivalFrame> {
    let now = cx.background_executor().now();
    let state = window.use_keyed_state((id, "arrivals"), cx, |_, _| RefCell::new(Arrivals::<K>::default()));
    let frames = {
        let mut arrivals = state.read(cx).borrow_mut();
        arrivals.update(keys, now);
        arrivals.frames(appearance, now)
    };
    if !frames.is_empty() {
        window.request_animation_frame();
    }
    frames
}

/// An arriving row's opacity and how far below its place it still sits.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ArrivalFrame {
    pub opacity: f32,
    pub offset: Pixels,
}

/// Where a row that arrived `elapsed` ago is, as the web `reddb-row-arrive`:
/// it waits unseen for its stagger step, then rises the level's arrival rise
/// (`MotionSpec::arrival_rise_px`: 4px, 4px, 6px) and fades in on the travel
/// (settle) spring, all on the Density's tempo. `None` once
/// it has landed, and at once at calm or with reduced motion.
pub(crate) fn arrival_frame(appearance: &Appearance, step: usize, elapsed: Duration) -> Option<ArrivalFrame> {
    arrival_frame_at(appearance, step as f32, elapsed)
}

/// `arrival_frame` at a fractional stagger step, as a ripple's eased steps.
pub(crate) fn arrival_frame_at(appearance: &Appearance, step: f32, elapsed: Duration) -> Option<ArrivalFrame> {
    let (spring, run) = appearance.settle().filter(|(_, run)| !run.is_zero())?;
    let spec = appearance.motion_spec();
    let delay = Duration::from_secs_f32(spec.stagger_ms as f32 * step.max(0.) * appearance.motion_tempo() / 1000.);
    if elapsed >= delay + run {
        return None;
    }
    let progress = if elapsed < delay {
        0.
    } else {
        let t = (elapsed - delay).as_secs_f32() / run.as_secs_f32();
        spring.position(t * spring.settle_ms as f32 / 1000.)
    };
    Some(ArrivalFrame {
        opacity: progress.clamp(0., 1.),
        offset: px(spec.arrival_rise_px() * (1. - progress)),
    })
}

/// The ripple's easing over distance, as the web `rippleEase`: the wave
/// leaves the origin quickly and slows as it spreads (quadratic ease-out).
pub(crate) fn ripple_ease(share: f32) -> f32 {
    let x = share.clamp(0., 1.);
    1. - (1. - x) * (1. - x)
}

/// Each changed cell's stagger step, 0 to `ARRIVAL_STEPS - 1` and fractional,
/// as the web `rippleSteps`: its distance from the origin's centre over the
/// farthest cell's, eased. The origin is the cell named, or else the first
/// changed cell. A cell with no centre (one that just arrived) takes the last
/// step. Steps are rounded to hundredths so web and GPUI agree.
pub(crate) fn ripple_steps<K: Eq + Hash + Clone>(
    centres: &HashMap<K, (f32, f32)>,
    changed: &[K],
    origin: Option<&K>,
) -> HashMap<K, f32> {
    let last = (ARRIVAL_STEPS - 1) as f32;
    let from = origin
        .and_then(|key| centres.get(key))
        .or_else(|| changed.iter().find_map(|key| centres.get(key)))
        .copied();
    let distance = |(x, y): (f32, f32), (fx, fy): (f32, f32)| (x - fx).hypot(y - fy);
    let farthest = from.map_or(0., |from| centres.values().fold(0f32, |far, &point| far.max(distance(point, from))));
    changed
        .iter()
        .map(|key| {
            let step = match (centres.get(key), from) {
                (Some(&point), Some(from)) => {
                    let share = if farthest > 0. { distance(point, from) / farthest } else { 0. };
                    (ripple_ease(share) * last * 100.).round() / 100.
                }
                _ => last,
            };
            (key.clone(), step)
        })
        .collect()
}

/// Cells that change together re-enter one after another, outward from an
/// origin cell by their distance from it: the web `RippleTracker` and `ripple`
/// (`kits/data/src/core/ripple.ts`). Each re-enters as an arriving row does
/// (`arrival_frame_at`). Nothing ripples on the first render or when no cell
/// stayed (a new grid); calm and reduced motion have no entrance.
pub(crate) struct Ripple<K, S> {
    states: Option<HashMap<K, S>>,
    /// Each cell's centre as last drawn, recorded after every prepaint.
    pub(crate) centres: HashMap<K, (f32, f32)>,
    marked: HashMap<K, (f32, Instant)>,
}

impl<K, S> Default for Ripple<K, S> {
    fn default() -> Self {
        Self { states: None, centres: HashMap::new(), marked: HashMap::new() }
    }
}

impl<K: Eq + Hash + Clone, S: PartialEq> Ripple<K, S> {
    /// Reads the cells and their states in display order at `now`; the cells
    /// that changed start their entrance, outward from `origin`.
    pub(crate) fn update(&mut self, cells: Vec<(K, S)>, origin: Option<&K>, now: Instant) {
        let mut changed = Vec::new();
        let mut arrived = HashSet::new();
        let mut kept = 0;
        if let Some(before) = self.states.as_ref().filter(|states| !states.is_empty()) {
            for (key, state) in &cells {
                match before.get(key) {
                    None => {
                        changed.push(key.clone());
                        arrived.insert(key.clone());
                    }
                    Some(old) => {
                        kept += 1;
                        if old != state {
                            changed.push(key.clone());
                        }
                    }
                }
            }
        }
        let states: HashMap<K, S> = cells.into_iter().collect();
        if kept > 0 && !changed.is_empty() {
            let centres: HashMap<K, (f32, f32)> = self
                .centres
                .iter()
                .filter(|(key, _)| states.contains_key(*key) && !arrived.contains(*key))
                .map(|(key, point)| (key.clone(), *point))
                .collect();
            for (key, step) in ripple_steps(&centres, &changed, origin) {
                self.marked.insert(key, (step, now));
            }
        }
        self.marked
            .retain(|key, (_, at)| states.contains_key(key) && now.saturating_duration_since(*at) < ARRIVAL_MEMORY);
        self.states = Some(states);
    }

    /// Each cell still re-entering at `now`, with where it is on its way in.
    pub(crate) fn frames(&self, appearance: &Appearance, now: Instant) -> HashMap<K, ArrivalFrame> {
        self.marked
            .iter()
            .filter_map(|(key, (step, at))| {
                arrival_frame_at(appearance, *step, now.saturating_duration_since(*at)).map(|frame| (key.clone(), frame))
            })
            .collect()
    }
}

/// Which cells of a live table just took a new value, so each shows a write
/// receipt: the web `ReceiptTracker` (`kits/data/src/core/receipts.ts`). A
/// cell counts only when it was already shown: a first load, a new row or a
/// new column is not a write.
pub(crate) struct Receipts<K> {
    values: Option<HashMap<K, gpui_kit::SharedString>>,
    marked: HashMap<K, Instant>,
}

impl<K> Default for Receipts<K> {
    fn default() -> Self {
        Self { values: None, marked: HashMap::new() }
    }
}

impl<K: Eq + Hash + Clone> Receipts<K> {
    /// Reads the shown cells and their values at `now`.
    pub(crate) fn update(&mut self, cells: impl IntoIterator<Item = (K, gpui_kit::SharedString)>, now: Instant) {
        let values: HashMap<K, gpui_kit::SharedString> = cells.into_iter().collect();
        if let Some(before) = &self.values {
            for (key, value) in &values {
                if before.get(key).is_some_and(|old| old != value) {
                    self.marked.insert(key.clone(), now);
                }
            }
        }
        self.marked
            .retain(|key, at| values.contains_key(key) && now.saturating_duration_since(*at) < RECEIPT_MEMORY);
        self.values = Some(values);
    }

    /// Forgets the table, so the next update is a first load.
    pub(crate) fn reset(&mut self) {
        self.values = None;
        self.marked.clear();
    }

    /// How strong each receipt's wash is at `now`, 0 to 1.
    pub(crate) fn frames(&self, appearance: &Appearance, now: Instant) -> HashMap<K, f32> {
        self.marked
            .iter()
            .filter_map(|(key, at)| receipt_frame(appearance, now.saturating_duration_since(*at)).map(|wash| (key.clone(), wash)))
            .collect()
    }
}

/// How long a receipt is remembered, as the web `RECEIPT_MEMORY_MS`.
pub(crate) const RECEIPT_MEMORY: Duration = Duration::from_millis(1000);

/// The strength of a write receipt's success wash `elapsed` after the write, as
/// the web `reddb-cell-receipt`: it runs 1.6 × the gentle spring's settle time
/// on the Density's tempo, holds full for the first 37.5% and then fades on the
/// gentle spring. Calm and reduced motion hold it, then clear it at once.
pub(crate) fn receipt_frame(appearance: &Appearance, elapsed: Duration) -> Option<f32> {
    let gentle = appearance.spring(crate::SpringName::Gentle);
    let fade = gentle.settle_ms as f32 / 1000. * appearance.motion_tempo();
    let total = fade * 1.6;
    let t = elapsed.as_secs_f32();
    if t >= total {
        return None;
    }
    let hold = total - fade;
    if t < hold || appearance.settle().is_none() {
        return Some(1.);
    }
    let progress = gentle.position((t - hold) / fade * gentle.settle_ms as f32 / 1000.);
    Some((1. - progress).clamp(0., 1.))
}

/// A selection edge moving between siblings, as the web Tabs indicator: the
/// box it last drew, carried to the selected sibling's box by translate and
/// scale on the motion level's settle spring, overshooting where the spring
/// does. A move mid-slide starts from the box drawn at that moment, with the
/// speed it had (the web `carriedVelocity`), so quick changes read as one movement.
#[derive(Clone, Copy, Debug, PartialEq)]
struct EdgeRun {
    index: usize,
    from: Option<Bounds<Pixels>>,
    /// The box this run carries the edge to, as last measured.
    target: Option<Bounds<Pixels>>,
    drawn: Option<Bounds<Pixels>>,
    start: Duration,
    /// The velocity this run started with, in whole distances per spring second.
    velocity: f32,
}

/// The greatest speed a retarget carries, in whole distances per second, as the web's.
const MAX_CARRIED_VELOCITY: f32 = 40.;

impl EdgeRun {
    fn resting(index: usize) -> Self {
        Self { index, from: None, target: None, drawn: None, start: Duration::ZERO, velocity: 0. }
    }

    /// Spring seconds `now` into this run, and how long it runs from its velocity, in spring seconds.
    fn clock(&self, now: Duration, spring: SpringSpec, run: Duration) -> (f32, f32) {
        let tempo = run.as_secs_f32() / (spring.settle_ms as f32 / 1000.);
        let span = if self.velocity == 0. { spring.settle_ms as f32 / 1000. } else { spring.settle_seconds(self.velocity) };
        (now.saturating_sub(self.start).as_secs_f32() / tempo, span)
    }

    /// The velocity a new run from `start` to `end` keeps from this one at `now`,
    /// along the new move's longer axis; a move under a pixel starts at rest.
    fn carried(&self, now: Duration, spring: SpringSpec, run: Duration, start: Bounds<Pixels>, end: Bounds<Pixels>) -> f32 {
        let (Some(from), Some(to)) = (self.from, self.target) else { return 0. };
        let (t, span) = self.clock(now, spring, run);
        if t >= span {
            return 0.;
        }
        let velocity = spring.state(t, self.velocity).1;
        let (dx, dy) = (f32::from(end.origin.x - start.origin.x), f32::from(end.origin.y - start.origin.y));
        let (travel, along) = if dx.abs() >= dy.abs() {
            (dx, f32::from(to.origin.x - from.origin.x))
        } else {
            (dy, f32::from(to.origin.y - from.origin.y))
        };
        if travel.abs() < 1. {
            return 0.;
        }
        (along * velocity / travel).clamp(-MAX_CARRIED_VELOCITY, MAX_CARRIED_VELOCITY)
    }

    /// The box to draw for sibling `index`, whose own box is `to`, and whether it still moves.
    /// A change of sibling glides from the box drawn last only when `seen`; otherwise it lands at once.
    fn sample(
        &mut self,
        index: usize,
        to: Option<Bounds<Pixels>>,
        now: Duration,
        spring: Option<(SpringSpec, Duration)>,
        seen: bool,
    ) -> (Option<Bounds<Pixels>>, bool) {
        let spring = spring.filter(|(_, run)| !run.is_zero());
        if index != self.index {
            // A selection that left a sibling out of sight lands at once, from rest.
            let from = self.drawn.filter(|_| seen);
            self.velocity = match (spring, from, to) {
                (Some((spring, run)), Some(start), Some(end)) => self.carried(now, spring, run, start, end),
                _ => 0.,
            };
            self.from = from;
            self.index = index;
            self.start = now;
        }
        if to.is_some() {
            self.target = to;
        }
        // How much of the way back to the box it left the edge still sits: 1 at the change, 0 at rest.
        let remaining = match spring {
            Some((spring, run)) => {
                let (t, span) = self.clock(now, spring, run);
                if t >= span { 0. } else { 1. - spring.state(t, self.velocity).0 }
            }
            None => 0.,
        };
        let drawn = match (self.from, to) {
            (Some(from), Some(to)) if remaining != 0. => Some(Bounds {
                origin: point(
                    to.origin.x + (from.origin.x - to.origin.x) * remaining,
                    to.origin.y + (from.origin.y - to.origin.y) * remaining,
                ),
                size: size(
                    to.size.width + (from.size.width - to.size.width) * remaining,
                    to.size.height + (from.size.height - to.size.height) * remaining,
                ),
            }),
            _ => to,
        };
        if drawn.is_some() {
            self.drawn = drawn;
        }
        (drawn, remaining != 0. && self.from.is_some() && to.is_some())
    }
}

/// The box a selection edge draws for sibling `index`, whose own box is `to`
/// (as measured last frame): the box it left while it settles, then `to`.
/// Calm and reduced motion land at once.
pub(super) fn settle_edge(
    id: ElementId,
    index: usize,
    to: Option<Bounds<Pixels>>,
    appearance: &Appearance,
    window: &mut Window,
    cx: &mut App,
) -> Option<Bounds<Pixels>> {
    settle_edge_seen(id, index, to, true, appearance, window, cx)
}

/// `settle_edge`, for a selection whose previous sibling may be out of sight:
/// when the selection changes while `seen` is false (the sibling it left lies
/// outside its scrolling region, or is gone), it lands at once.
pub(crate) fn settle_edge_seen(
    id: ElementId,
    index: usize,
    to: Option<Bounds<Pixels>>,
    seen: bool,
    appearance: &Appearance,
    window: &mut Window,
    cx: &mut App,
) -> Option<Bounds<Pixels>> {
    let now = cx.background_executor().now();
    let state = window.use_keyed_state((id, "settle-edge"), cx, |_, _| {
        (now, Cell::new(EdgeRun::resting(index)))
    });
    let (epoch, run) = state.read(cx);
    let mut next = run.get();
    let (drawn, moving) = next.sample(index, to, now.duration_since(*epoch), appearance.settle(), seen);
    if moving {
        window.request_animation_frame();
    }
    run.set(next);
    drawn
}

/// How far a tab panel starts from its place along the list's axis, as the
/// web `TABS_PANEL_SHIFT`.
pub(super) const TABS_PANEL_SHIFT: f32 = 8.;
/// The opacity a tab panel starts from at most, as the web `TABS_PANEL_FADE`.
pub(super) const TABS_PANEL_FADE: f32 = 0.6;

/// A tab panel following the selection edge, as the web `tabsPanelMotion`:
/// it enters from the side the edge moved toward, `TABS_PANEL_SHIFT` away and
/// at `TABS_PANEL_FADE`, and settles in place on the motion level's settle
/// spring. Snappy (Tactile) settles flush, never past its place; the bouncier
/// springs overshoot as they do. A switch mid-slide starts from what is drawn,
/// so quick switches never stack offsets or leave a panel half-faded.
#[derive(Clone, Copy, Debug, PartialEq)]
struct PanelRun {
    index: usize,
    /// The selected tab's position along the list's axis, when measured.
    along: Option<f32>,
    from: (f32, f32),
    drawn: (f32, f32),
    /// When the last switch began; `None` until the first, so a panel shown at rest stays still.
    start: Option<Duration>,
}

impl PanelRun {
    fn resting(index: usize, along: Option<f32>) -> Self {
        Self { index, along, from: (0., 1.), drawn: (0., 1.), start: None }
    }

    /// The panel's offset along the axis and its opacity, and whether it still moves.
    /// `along` is the selected tab's position; unmeasured, index order gives the side.
    fn sample(
        &mut self,
        index: usize,
        along: Option<f32>,
        now: Duration,
        spring: Option<(SpringSpec, Duration)>,
        flush: bool,
    ) -> (f32, f32, bool) {
        if index != self.index {
            let direction = match (self.along, along) {
                (Some(from), Some(to)) if to != from => (to - from).signum(),
                _ if index > self.index => 1.,
                _ => -1.,
            };
            let (offset, opacity) = self.drawn;
            self.from = (
                (offset + direction * TABS_PANEL_SHIFT).clamp(-TABS_PANEL_SHIFT, TABS_PANEL_SHIFT),
                opacity.min(TABS_PANEL_FADE),
            );
            self.index = index;
            self.start = Some(now);
        }
        if along.is_some() {
            self.along = along;
        }
        // How much of the way from the start the panel still has to go: 1 at the switch, 0 at rest.
        let remaining = match (spring.filter(|(_, run)| !run.is_zero()), self.start) {
            (Some((spring, run)), Some(start)) => {
                let t = now.saturating_sub(start).as_secs_f32() / run.as_secs_f32();
                if t >= 1. {
                    0.
                } else {
                    let eased = spring.position(t * spring.settle_ms as f32 / 1000.);
                    1. - if flush { eased.min(1.) } else { eased }
                }
            }
            _ => 0.,
        };
        let drawn = (self.from.0 * remaining, (1. - (1. - self.from.1) * remaining).clamp(0., 1.));
        self.drawn = drawn;
        (drawn.0, drawn.1, remaining != 0.)
    }
}

/// The offset along the list's axis and the opacity a tab panel draws at for
/// tab `index`, whose position along the axis is `along` (as measured last
/// frame). Calm and reduced motion draw it in place at once.
pub(super) fn settle_panel(
    id: ElementId,
    index: usize,
    along: Option<f32>,
    appearance: &Appearance,
    window: &mut Window,
    cx: &mut App,
) -> (Pixels, f32) {
    let now = cx.background_executor().now();
    let state = window.use_keyed_state((id, "settle-panel"), cx, |_, _| {
        (now, Cell::new(PanelRun::resting(index, along)))
    });
    let (epoch, run) = state.read(cx);
    let mut next = run.get();
    let flush = appearance.motion_spec().settle_spring == Some(crate::SpringName::Snappy);
    let (offset, opacity, moving) =
        next.sample(index, along, now.duration_since(*epoch), appearance.settle(), flush);
    if moving {
        window.request_animation_frame();
    }
    run.set(next);
    (px(offset), opacity)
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
    // Flourish: a released Button springs past its size on the pop spring and
    // back, as the web `[data-flourish="release"]`. Only after a press (a
    // resting press has never started), only where the level overshoots, and
    // never at calm or under reduced motion, which have no pop spring.
    let release = (lift && ms > 0 && !press.target && press.start > Duration::ZERO)
        .then(|| appearance.pop())
        .flatten()
        .and_then(|(spring, run)| {
            release_scale(spec, press.from, spring, run, time.saturating_sub(press.start))
        });
    if release.is_some() {
        window.request_animation_frame();
    }
    let frame = ControlFrame {
        hovered: current.hover,
        pressed,
        hover: hover.value,
        press: press.value,
        scale: release.unwrap_or(1. - (1. - spec.press_scale) * press.value),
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

/// Flourishes: small in-place answers to a change, as the web's
/// `[data-flourish]` (`kits/base/src/core/flourish.ts`). The share (0 to 1) of
/// a flourish `run` long since `key` last changed. `None` at rest, on the
/// first render (a value drawn as it was mounted never flourishes), and when
/// the level has no flourish (`run` is `None` or zero: calm, reduced motion,
/// or an amount of 0).
pub(crate) fn flourish_time(
    id: ElementId,
    key: u64,
    run: Option<Duration>,
    window: &mut Window,
    cx: &mut App,
) -> Option<f32> {
    let now = cx.background_executor().now();
    let state = window.use_keyed_state((id, "flourish"), cx, |_, _| {
        (now, Cell::new((key, None::<Duration>)))
    });
    let (epoch, changed) = state.read(cx);
    let time = now.duration_since(*epoch);
    let (last, start) = changed.get();
    let start = if last == key { start } else { Some(time) };
    changed.set((key, start));
    let run = run.filter(|run| !run.is_zero())?;
    let t = time.saturating_sub(start?).as_secs_f32() / run.as_secs_f32();
    if t >= 1. {
        return None;
    }
    window.request_animation_frame();
    Some(t)
}

/// How long a flourish whose amount is `amount` runs: the pop spring's run at
/// this Density, as the web's `--reddb-motion-pop-duration` × tempo. `None`
/// when the amount is 0 or the level has no pop spring (calm, reduced motion).
pub(crate) fn flourish_run(appearance: &Appearance, amount: f32) -> Option<Duration> {
    if amount <= 0. {
        return None;
    }
    appearance.pop().map(|(_, run)| run)
}

/// Interpolates keyframes `(offset, value)` at `t`, easing each step on
/// ease-in-out, as CSS eases every keyframe.
fn keyframes(frames: &[(f32, f32)], t: f32) -> f32 {
    const EASE_IN_OUT: [f32; 4] = [0.42, 0., 0.58, 1.];
    let t = t.clamp(0., 1.);
    for pair in frames.windows(2) {
        let ((a, from), (b, to)) = (pair[0], pair[1]);
        if t <= b {
            let share = if b > a { (t - a) / (b - a) } else { 1. };
            return from + (to - from) * eased(share, EASE_IN_OUT);
        }
    }
    frames.last().map_or(0., |frame| frame.1)
}

/// The wiggle at `t` (0 to 1) for a level that rocks `deg` each way, as the
/// web `reddb-flourish-wiggle`: (rotation in degrees, width scale, height
/// scale). GPUI rotates only an SVG, so a round thumb or dot (and the box)
/// show the squash, which grows with `deg` (6% at 6°).
pub(crate) fn wiggle_frame(t: f32, deg: f32) -> (f32, f32, f32) {
    let squash = deg / 100.;
    let rotate = keyframes(&[(0., 0.), (0.22, deg), (0.52, -deg), (0.78, deg * 0.3), (1., 0.)], t);
    let width = keyframes(&[(0., 1.), (0.22, 1. + squash), (0.52, 1. - squash * 2. / 3.), (0.78, 1.), (1., 1.)], t);
    let height = keyframes(&[(0., 1.), (0.22, 1. - squash), (0.52, 1. + squash * 2. / 3.), (0.78, 1.), (1., 1.)], t);
    (rotate, width, height)
}

/// A newly selected label's opacity at `t` (0 to 1) of its blink, as the web
/// `reddb-flourish-blink`: it dims to 1 − `depth` at 35% and brightens back.
pub(crate) fn blink_opacity(t: f32, depth: f32) -> f32 {
    keyframes(&[(0., 1.), (0.35, 1. - depth), (1., 1.)], t)
}

/// Flourish: a Tab, toggle or segment selected after it was drawn blinks
/// once over the pop spring's run, at expressive and playful (the level's
/// `blink_opacity`): its opacity now. `None` at rest, for an item that was
/// not just selected, at calm, at tactile and under reduced motion.
pub(crate) fn blink(
    appearance: &Appearance,
    id: ElementId,
    selected: bool,
    window: &mut Window,
    cx: &mut App,
) -> Option<f32> {
    let depth = appearance.motion_spec().blink_opacity;
    let run = flourish_run(appearance, depth);
    let t = flourish_time(ElementId::from((id, "blink")), u64::from(selected), run, window, cx)?;
    selected.then(|| blink_opacity(t, depth))
}

/// Flourish: a Badge whose label (`key`) changed after it was drawn pops its
/// box, at expressive and playful (the level's `jump_scale`): its scale now,
/// over the pop spring's run × 1.2, as the web `[data-flourish="jump"]`.
/// `None` at rest, at calm, at tactile and under reduced motion.
pub(crate) fn jump(
    appearance: &Appearance,
    id: ElementId,
    key: u64,
    window: &mut Window,
    cx: &mut App,
) -> Option<f32> {
    let amount = appearance.motion_spec().jump_scale;
    let (spring, run) = appearance.pop().filter(|_| amount > 0.)?;
    let t = flourish_time(ElementId::from((id, "jump")), key, Some(run.mul_f32(1.2)), window, cx)?;
    Some(jump_scale(t, amount, spring))
}

/// A popped box's scale at `t` (0 to 1) of its run, as the web
/// `reddb-flourish-pop` from 1: it rises to 1 + `amount` over the first sixth
/// (a fifth of the pop spring's run), then springs back to 1 on `spring`.
/// The run is the pop spring's run × 1.2.
pub(crate) fn jump_scale(t: f32, amount: f32, spring: SpringSpec) -> f32 {
    const RISE: f32 = 1. / 6.;
    let t = t.clamp(0., 1.);
    let peak = 1. + amount;
    if t < RISE {
        1. + (peak - 1.) * eased(t / RISE, DEFAULT_CURVE)
    } else {
        let p = spring.position((t - RISE) / (1. - RISE) * spring.settle_ms as f32 / 1000.);
        peak + (1. - peak) * p
    }
}

/// The scale of a control released `elapsed` ago, as the web
/// `reddb-flourish-pop` keyframes: from where its press had reached
/// (`pressed`, 0 to 1) it rises to 1 + the level's release overshoot over a
/// fifth of the pop spring's run, then springs back to 1 on the pop spring.
/// `None` once it has settled, or where the level has no overshoot.
pub(super) fn release_scale(
    spec: MotionSpec,
    pressed: f32,
    spring: SpringSpec,
    run: Duration,
    elapsed: Duration,
) -> Option<f32> {
    let run = run.as_secs_f32();
    if spec.release_overshoot <= 0. || run <= 0. {
        return None;
    }
    let rise = run * 0.2;
    let t = elapsed.as_secs_f32();
    if t >= rise + run {
        return None;
    }
    let from = 1. - (1. - spec.press_scale) * pressed;
    let peak = 1. + spec.release_overshoot;
    Some(if t < rise {
        from + (peak - from) * eased(t / rise, DEFAULT_CURVE)
    } else {
        let p = spring.position((t - rise) / run * spring.settle_ms as f32 / 1000.);
        peak + (1. - peak) * p
    })
}

/// How much a range thumb grows under the pointer, as the web `rangeScale`:
/// 1 + depth × 2.5 on hover and 1 + depth × 4 while held, rounded to
/// thousandths, where depth is the level's press depth: 1.075 / 1.12 at
/// tactile, 1.1 / 1.16 at expressive, 1.125 / 1.2 at playful. Calm never
/// grows. The slider feeds it hover and press on the pop spring.
pub(super) fn range_scale(spec: &MotionSpec, hover: f32, press: f32) -> f32 {
    if spec.press_duration_ms == 0 {
        return 1.;
    }
    let depth = 1. - spec.press_scale;
    let grow = |factor: f32| ((1. + depth * factor) * 1000.).round() / 1000. - 1.;
    1. + grow(2.5) * hover * (1. - press) + grow(4.) * press
}

impl ControlFrame {
    /// A tab or toggle can change its painted bounds without disturbing
    /// neighbouring segments or their keyboard focus targets.
    pub(super) fn selection_face(&self, a: &Appearance, selected: bool) -> Div {
        self.selection_face_shaped(a, selected, div().rounded(a.radius()))
    }

    /// The selection face on a caller's shape: a group's segment rounds only
    /// the group's outer corners, so its fill stays square against a neighbour.
    pub(super) fn selection_face_shaped(&self, a: &Appearance, selected: bool, shape: Div) -> Div {
        let palette = a.palette();
        let mut face = shape;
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

/// The group a lifting surface's still shell names ([`hover_lift_shell`]).
///
/// GPUI hit-tests an element where layout put it, offsets included, so a
/// surface lifted by `top` took its hitbox up with it: a pointer near its
/// bottom edge fell out, the hover dropped, the lift with it, and the hover
/// came back. The surface lifts on its shell's hover instead, and the shell
/// stays where layout put it, as the web's `.reddb-lift-reach` keeps the box a
/// lifted control left. A control's press and lift (`control_motion`) never
/// had this: its target stays still and only the painted face moves.
pub(crate) const HOVER_LIFT_GROUP: &str = "reddb-hover-lift";

/// The still box a surface given [`with_hover_lift`] sits in: it owns the
/// hover the surface lifts on. Without it the surface does not lift.
pub(crate) fn hover_lift_shell(surface: impl IntoElement) -> Div {
    div().group(HOVER_LIFT_GROUP).w_full().min_w_0().child(surface)
}

/// Applies card/surface hover lift and ambient glow driven by `Appearance::motion_spec()`,
/// on the hover of the [`hover_lift_shell`] the surface sits in.
/// - `Calm`: static (no lift, no glow)
/// - `Tactile`: subtle ambient hover shadow (`glow_opacity: 0.14`)
/// - `Expressive` / `Playful`: the level's small lift (1px / 2px) + stronger ambient shadow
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
    el.relative().group_hover(HOVER_LIFT_GROUP, move |style| {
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

/// Animates a panel, notification, or tab reveal gliding in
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

/// Whether a panel unfolds, as the web `UnfoldTracker`
/// (`kits/base/src/core/unfold.ts`): only one opened after it was seen
/// closed. A panel open on its first render appears in its final state.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Unfolds {
    was_open: bool,
    closed_once: bool,
    /// When the current opening began; `None` for a panel that appears as it is.
    start: Option<Duration>,
}

impl Unfolds {
    fn first(open: bool) -> Self {
        Self { was_open: open, closed_once: !open, start: None }
    }

    /// Reads the open state `now`; returns when the unfolding began.
    fn read(&mut self, open: bool, now: Duration) -> Option<Duration> {
        if !open {
            self.closed_once = true;
            self.start = None;
        } else if !self.was_open && self.closed_once {
            self.start = Some(now);
        }
        self.was_open = open;
        self.start
    }
}

/// How far an opening panel has unfolded `elapsed` after it opened, as the
/// web's `reddb-unfold` keyframes: the gentle spring (no overshoot) over its
/// settle time × the Density tempo. 1 at rest, and at once when motion is
/// calm or reduced (the web `--reddb-motion-unfold-duration: 0ms`).
pub(crate) fn unfold_frame(appearance: &Appearance, elapsed: Duration) -> f32 {
    if appearance.settle().is_none() {
        return 1.;
    }
    let spring = appearance.spring(crate::SpringName::Gentle);
    let run = spring.settle_ms as f32 * appearance.motion_tempo() / 1000.;
    let t = elapsed.as_secs_f32() / run;
    if run <= 0. || t >= 1. {
        return 1.;
    }
    spring.position(t * spring.settle_ms as f32 / 1000.).clamp(0., 1.)
}

/// How far the panel `id` has unfolded: see [`unfold`].
pub(crate) fn unfold_progress(
    id: impl Into<ElementId>,
    open: bool,
    appearance: &Appearance,
    window: &mut Window,
    cx: &mut App,
) -> f32 {
    let now = cx.background_executor().now();
    let state = window.use_keyed_state((id.into(), "unfold"), cx, |_, _| (now, Cell::new(Unfolds::first(open))));
    let (epoch, unfolds) = state.read(cx);
    let mut next = unfolds.get();
    let since = now.duration_since(*epoch);
    let progress = next.read(open, since).map_or(1., |start| unfold_frame(appearance, since.saturating_sub(start)));
    unfolds.set(next);
    if progress < 1. {
        window.request_animation_frame();
    }
    progress
}

/// The lengths a set of values is drawn at while they move to new ones.
struct Following {
    from: Vec<f32>,
    to: Vec<f32>,
    start: Instant,
}

impl Following {
    /// The lengths `progress` of the way there.
    fn at(&self, progress: f32) -> Vec<f32> {
        if progress >= 1. {
            return self.to.clone();
        }
        self.from.iter().zip(&self.to).map(|(from, to)| from + (to - from) * progress).collect()
    }
}

/// How far a length that stands for a value has moved `elapsed` after the value changed, as a web
/// width that transitions on `--reddb-spring-gentle` over `--reddb-motion-slide-duration`: it
/// never passes a length that was true. 1 at rest, at calm and under reduced motion.
pub(crate) fn follow_frame(appearance: &Appearance, elapsed: Duration) -> f32 {
    let run = Duration::from_millis(u64::from(appearance.motion_spec().slide_duration_ms));
    if appearance.settle().is_none() || elapsed >= run {
        return 1.;
    }
    let spring = appearance.spring(crate::SpringName::Gentle);
    let t = elapsed.as_secs_f32() / run.as_secs_f32();
    spring.position(t * spring.settle_ms as f32 / 1000.).clamp(0., 1.)
}

/// The lengths to draw now for `targets`, each on its way from where it was drawn: see
/// [`follow_frame`]. One that was not there before is simply there, as all are on the first render.
pub(crate) fn follow(
    id: impl Into<ElementId>,
    targets: Vec<f32>,
    appearance: &Appearance,
    window: &mut Window,
    cx: &mut App,
) -> Vec<f32> {
    let now = cx.background_executor().now();
    let state = window.use_keyed_state((id.into(), "follow"), cx, |_, _| {
        RefCell::new(Following { from: targets.clone(), to: targets.clone(), start: now })
    });
    let (drawn, moving) = {
        let mut lengths = state.read(cx).borrow_mut();
        let progress = |start: Instant| follow_frame(appearance, now.saturating_duration_since(start));
        if lengths.to != targets {
            let drawn = lengths.at(progress(lengths.start));
            let from = targets.iter().enumerate().map(|(at, to)| drawn.get(at).copied().unwrap_or(*to)).collect();
            *lengths = Following { from, to: targets, start: now };
        }
        let progress = progress(lengths.start);
        (lengths.at(progress), progress < 1. && lengths.from != lengths.to)
    };
    if moving {
        window.request_animation_frame();
    }
    drawn
}

/// Where a field's help and error are on their way in, and how far its control
/// is off its place, as the web's `[data-message-arriving]`. All `None` at rest.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct MessageFrames {
    pub help: Option<ArrivalFrame>,
    pub error: Option<ArrivalFrame>,
    pub shake: Option<Pixels>,
}

/// Which of the field `id`'s messages arrive, as the web `MessageArrivals`
/// (`kits/base/src/core/message-arrival.ts`): only one that shows up after the
/// field was drawn without it. One shown on its first render is simply there.
pub(crate) fn message_frames(
    id: ElementId,
    help: bool,
    error: bool,
    appearance: &Appearance,
    window: &mut Window,
    cx: &mut App,
) -> MessageFrames {
    let now = cx.background_executor().now();
    let state = window.use_keyed_state((id, "messages"), cx, |_, _| {
        (now, Cell::new((Unfolds::first(help), Unfolds::first(error))))
    });
    let (epoch, seen) = state.read(cx);
    let since = now.duration_since(*epoch);
    let (mut helps, mut errors) = seen.get();
    let help_for = helps.read(help, since).map(|start| since.saturating_sub(start));
    let error_for = errors.read(error, since).map(|start| since.saturating_sub(start));
    seen.set((helps, errors));
    let frames = MessageFrames {
        help: help_for.and_then(|elapsed| arrival_frame(appearance, 0, elapsed)),
        error: error_for.and_then(|elapsed| arrival_frame(appearance, 0, elapsed)),
        shake: error_for.and_then(|elapsed| refused_offset(appearance, elapsed)),
    };
    if frames != MessageFrames::default() {
        window.request_animation_frame();
    }
    frames
}

/// Flourish: how far the control beside an error that arrived `elapsed` ago is
/// off its place, as the web `reddb-refuse`: it shakes its head once over the
/// pop spring's run, by the level's release overshoot × 100px (2px at
/// expressive, 5px at playful). `None` at calm, at tactile, under reduced
/// motion and once it is still.
pub(crate) fn refused_offset(appearance: &Appearance, elapsed: Duration) -> Option<Pixels> {
    let reach = appearance.motion_spec().release_overshoot * 100.;
    let run = flourish_run(appearance, reach)?;
    let t = elapsed.as_secs_f32() / run.as_secs_f32();
    let frames = [(0., 0.), (0.2, -reach), (0.4, reach * 0.75), (0.6, -reach * 0.5), (0.8, reach * 0.25), (1., 0.)];
    (t < 1.).then(|| px(keyframes(&frames, t)))
}

/// A field's message on its way out from under its control, or in its place.
pub(crate) fn arriving(message: AnyElement, frame: Option<ArrivalFrame>) -> AnyElement {
    match frame {
        Some(frame) => div()
            .relative()
            .top(-frame.offset)
            .opacity(frame.opacity)
            .flex()
            .flex_col()
            .min_w_0()
            .child(message)
            .into_any_element(),
        None => message,
    }
}

/// A field's control, `shake` off its place while it shakes its head.
pub(super) fn shaken(control: AnyElement, shake: Option<Pixels>) -> AnyElement {
    match shake {
        Some(shake) => div().relative().left(shake).flex().flex_col().min_w_0().child(control).into_any_element(),
        None => control,
    }
}

/// A code cell's scale `elapsed` after it took its character, `step` cells into
/// a paste, as the web `[data-flourish="fill"]`: it waits for its stagger step,
/// then pops as a checked box does, by the press depth × 2.4. `None` once it
/// has settled, at calm and under reduced motion.
pub(super) fn filled_scale(appearance: &Appearance, step: usize, elapsed: Duration) -> Option<f32> {
    let (spring, run) = appearance.pop()?;
    let spec = appearance.motion_spec();
    let step = step.min(ARRIVAL_STEPS - 1) as f32;
    let delay = spec.stagger_ms as f32 * step * appearance.motion_tempo() / 1000.;
    let t = (elapsed.as_secs_f32() - delay).max(0.) / (run.as_secs_f32() * 1.2);
    (t < 1.).then(|| jump_scale(t, (1. - spec.press_scale) * 2.4, spring))
}

/// Where a text that changed after it was first drawn is on its way in, as an
/// arriving row. `None` at rest, on the first render, at calm and under
/// reduced motion.
pub(crate) fn text_arrival(
    id: ElementId,
    text: &str,
    appearance: &Appearance,
    window: &mut Window,
    cx: &mut App,
) -> Option<ArrivalFrame> {
    let run = appearance.settle().map(|(_, run)| run);
    let t = flourish_time(id, text_key(text), run, window, cx)?;
    arrival_frame(appearance, 0, run?.mul_f32(t))
}

/// What tells one text from another across frames.
fn text_key(text: &str) -> u64 {
    use std::hash::Hasher as _;
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    text.hash(&mut hasher);
    hasher.finish()
}

/// How visible a reading is after it changed while it was watched, as the web's
/// `valuePresentation`: it dims at once and comes back over 180 ms. `None` at rest, on the first
/// render, at calm and under reduced motion.
pub(super) fn refreshed(appearance: &Appearance, id: ElementId, text: &str, window: &mut Window, cx: &mut App) -> Option<f32> {
    let run = appearance.settle().map(|_| Duration::from_millis(180));
    let t = flourish_time(ElementId::from((id, "refreshed")), text_key(text), run, window, cx)?;
    Some(0.45 + 0.55 * eased(t, [0., 0., 0.58, 1.]))
}

/// Where a page that took another's place in the same box is on its way in, as the web's
/// `[data-page-turning]`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PageFrame {
    pub opacity: f32,
    /// How far from its place it is, to the right when positive.
    pub shift: Pixels,
}

/// Where the `page` now drawn, any number that grows with the pages, is on its way in, as the web
/// `PageTurns` (`kits/base/src/core/flourish.ts`): it fades in from the side it was turned to by
/// twice the arrival rise, on the travel spring. `None` at rest, on the first render, at calm and
/// under reduced motion.
pub(crate) fn page_turn(
    id: ElementId,
    page: i64,
    rtl: bool,
    appearance: &Appearance,
    window: &mut Window,
    cx: &mut App,
) -> Option<PageFrame> {
    let now = cx.background_executor().now();
    let state = window.use_keyed_state((id, "page"), cx, |_, _| (now, Cell::new((page, 1_f32, None::<Duration>))));
    let (epoch, turns) = state.read(cx);
    let since = now.duration_since(*epoch);
    let (last, mut side, mut start) = turns.get();
    if last != page {
        side = if (page > last) == rtl { -1. } else { 1. };
        start = Some(since);
    }
    turns.set((page, side, start));
    let frame = arrival_frame(appearance, 0, since.saturating_sub(start?))?;
    window.request_animation_frame();
    Some(PageFrame { opacity: frame.opacity, shift: frame.offset * 2. * side })
}

/// Flourish: how thick a bar is drawn after it reached its end while it was
/// watched, as the web `[data-bar-finished]`: once the fill gets there
/// (`slide`), it swells across its length by the level's release overshoot ×
/// 20 (1.4 at expressive, 2 at playful) and springs back. `None` at rest, for a
/// bar already full when first drawn, at calm, at tactile and under reduced motion.
pub(super) fn bar_finished(
    appearance: &Appearance,
    id: ElementId,
    full: bool,
    slide: Duration,
    window: &mut Window,
    cx: &mut App,
) -> Option<f32> {
    bar_swell(appearance, ElementId::from((id, "finished")), u64::from(full), slide, window, cx).filter(|_| full)
}

/// The swell of [`bar_finished`] each time `key` changes, as the web `swellBar`: a Meter's
/// bar answers with it as its reading crosses into another tone.
pub(super) fn bar_swell(
    appearance: &Appearance,
    id: ElementId,
    key: u64,
    slide: Duration,
    window: &mut Window,
    cx: &mut App,
) -> Option<f32> {
    let amount = appearance.motion_spec().release_overshoot * 20.;
    let (spring, run) = appearance.pop().filter(|_| amount > 0.)?;
    let run = run.mul_f32(1.2);
    let whole = slide + run;
    let t = flourish_time(id, key, Some(whole), window, cx)?;
    let since = whole.mul_f32(t).saturating_sub(slide);
    Some(jump_scale(since.as_secs_f32() / run.as_secs_f32(), amount, spring))
}

/// The scale of a mark whose meaning (`key`) changed after it was drawn, as the web
/// `popFilled`: it pops as a checked box does, by the press depth × 2.4. 1 at rest, on the
/// first render, at calm and under reduced motion.
pub(crate) fn changed_scale(appearance: &Appearance, id: ElementId, key: u64, window: &mut Window, cx: &mut App) -> f32 {
    let pop = appearance.pop();
    let run = pop.as_ref().map(|(_, run)| run.mul_f32(1.2));
    match (flourish_time(id, key, run, window, cx), pop) {
        (Some(t), Some((spring, _))) => jump_scale(t, (1. - appearance.motion_spec().press_scale) * 2.4, spring),
        _ => 1.,
    }
}

/// The scale of a mark that turned on after it was drawn, as the web
/// `reddb-check-pop`: 1 + the press depth × 2.4, easing back on the pop spring.
/// 1 at rest, while it is off, at calm and under reduced motion.
pub(super) fn check_scale(
    appearance: &Appearance,
    id: ElementId,
    on: bool,
    window: &mut Window,
    cx: &mut App,
) -> f32 {
    let settled = pop_progress(id, on, false, appearance, window, cx);
    if on { 1. + (1. - appearance.motion_spec().press_scale) * 2.4 * (1. - settled) } else { 1. }
}

/// Height to auto, as the web `[data-unfold]`: the panel takes its full
/// height at once, so nothing below it moves per frame, and draws only the
/// top `progress` of itself, its edge wiping down from the header. The clip
/// reaches past its other three sides, so a focus ring is never cut, and
/// hit-testing follows what is drawn.
pub(crate) fn unfold(child: impl IntoElement, progress: f32) -> AnyElement {
    if progress >= 1. {
        return child.into_any_element();
    }
    Unfold { child: child.into_any_element(), progress }.into_any_element()
}

/// See [`unfold`].
struct Unfold {
    child: AnyElement,
    progress: f32,
}

impl Unfold {
    fn mask(&self, bounds: Bounds<Pixels>) -> gpui_kit::ContentMask<Pixels> {
        let reach = px(10_000.);
        gpui_kit::ContentMask {
            bounds: Bounds {
                origin: point(bounds.origin.x - reach, bounds.origin.y - reach),
                size: size(bounds.size.width + reach * 2., reach + bounds.size.height * self.progress.max(0.)),
            },
        }
    }
}

impl gpui_kit::Element for Unfold {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&gpui_kit::GlobalElementId>,
        _: Option<&gpui_kit::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (gpui_kit::LayoutId, ()) {
        (self.child.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&gpui_kit::GlobalElementId>,
        _: Option<&gpui_kit::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let mask = self.mask(bounds);
        let child = &mut self.child;
        window.with_content_mask(Some(mask), |window| child.prepaint(window, cx));
    }

    fn paint(
        &mut self,
        _: Option<&gpui_kit::GlobalElementId>,
        _: Option<&gpui_kit::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let mask = self.mask(bounds);
        let child = &mut self.child;
        window.with_content_mask(Some(mask), |window| child.paint(window, cx));
    }
}

/// The stagger steps one change spreads its moves over, as the web `LAYOUT_STAGGER_STEPS`.
pub(crate) const LAYOUT_STAGGER_STEPS: usize = 8;

/// One keyed item's slide to its new box.
#[derive(Clone, Copy, Debug, PartialEq)]
struct FlipRun {
    /// How far from its box it starts, in pixels.
    dx: f32,
    dy: f32,
    /// When it leaves its stagger wait.
    start: Instant,
    /// Whole distances per spring second.
    velocity: f32,
    /// How long it runs, in spring seconds, from that velocity.
    span: f32,
}

impl FlipRun {
    /// How far it still sits from its box at `now`, and whether it still moves.
    fn left(&self, now: Instant, spring: SpringSpec, tempo: f32) -> (f32, f32, bool) {
        let Some(elapsed) = now.checked_duration_since(self.start) else {
            return (self.dx, self.dy, true);
        };
        let t = elapsed.as_secs_f32() / tempo;
        if t >= self.span {
            return (0., 0., false);
        }
        let left = 1. - spring.state(t, self.velocity).0;
        (self.dx * left, self.dy * left, true)
    }

    /// The velocity a new move of `(dx, dy)` keeps from this run at `now`,
    /// along the new move's longer axis, as the web `carriedVelocity`.
    fn carried(&self, now: Instant, spring: SpringSpec, tempo: f32, dx: f32, dy: f32) -> f32 {
        let t = now.saturating_duration_since(self.start).as_secs_f32() / tempo;
        if t >= self.span {
            return 0.;
        }
        let velocity = spring.state(t, self.velocity).1;
        let (travel, along) = if dx.abs() >= dy.abs() { (-dx, -self.dx) } else { (-dy, -self.dy) };
        if travel.abs() < 1. {
            return 0.;
        }
        (along * velocity / travel).clamp(-MAX_CARRIED_VELOCITY, MAX_CARRIED_VELOCITY)
    }
}

/// FLIP for insert, remove and reorder, as the web `layoutFlip`
/// (`kits/base/src/core/layout-flip.ts`). When a keyed collection's keys
/// change, every item that stays slides from the box it was drawn in last
/// frame to its new one, on the motion level's settle spring × the Density
/// tempo, siblings one stagger step apart. Its layout box takes the new place
/// at once; the slide is an offset on what it draws.
///
/// Nothing moves on the first frame or on a resize; a new result set (fewer
/// than half the keys stay) lands at once; a change mid-slide starts from what
/// is drawn with the speed it had. Calm and reduced motion land at once.
#[derive(Debug, Default)]
pub(crate) struct LayoutFlip {
    order: Option<Vec<gpui_kit::SharedString>>,
    /// Each item's layout origin, as drawn last frame (without its slide).
    layout: HashMap<gpui_kit::SharedString, gpui_kit::Point<Pixels>>,
    runs: HashMap<gpui_kit::SharedString, FlipRun>,
    /// Whether this frame follows a change of keys.
    changing: bool,
    /// Moves planned so far this frame, for their stagger steps.
    steps: usize,
}

impl LayoutFlip {
    /// Reads the keys in display order at the start of a frame.
    pub(crate) fn begin(&mut self, keys: &[gpui_kit::SharedString]) {
        self.changing = match &self.order {
            Some(old) if old.as_slice() != keys => {
                let kept = keys.iter().filter(|key| old.contains(key)).count();
                let moves = kept > 0 && kept * 2 >= old.len().max(keys.len());
                if !moves {
                    self.runs.clear();
                }
                moves
            }
            _ => false,
        };
        self.layout.retain(|key, _| keys.contains(key));
        self.runs.retain(|key, _| keys.contains(key));
        self.order = Some(keys.to_vec());
        self.steps = 0;
    }

    /// The offset to draw `key` at, whose layout box now starts at `origin`,
    /// and whether it still moves. `spring` is `None` when motion is calm or reduced.
    pub(crate) fn place(
        &mut self,
        key: &gpui_kit::SharedString,
        origin: gpui_kit::Point<Pixels>,
        now: Instant,
        spring: Option<SpringSpec>,
        tempo: f32,
        stagger: Duration,
    ) -> (gpui_kit::Point<Pixels>, bool) {
        let Some(spring) = spring else {
            self.runs.clear();
            self.layout.insert(key.clone(), origin);
            return (point(px(0.), px(0.)), false);
        };
        let previous = self.layout.insert(key.clone(), origin);
        if self.changing
            && let Some(previous) = previous
        {
            let was = self.runs.get(key).copied();
            let (ox, oy, _) = was.map_or((0., 0., false), |run| run.left(now, spring, tempo));
            let dx = f32::from(previous.x - origin.x) + ox;
            let dy = f32::from(previous.y - origin.y) + oy;
            if dx.abs() >= 0.5 || dy.abs() >= 0.5 {
                let step = self.steps.min(LAYOUT_STAGGER_STEPS - 1);
                self.steps += 1;
                let velocity = was.map_or(0., |run| run.carried(now, spring, tempo, dx, dy));
                // An item already sliding keeps going; only a fresh move waits its stagger step.
                let delay = if was.is_some() { Duration::ZERO } else { stagger * step as u32 };
                let span = if velocity == 0. { spring.settle_ms as f32 / 1000. } else { spring.settle_seconds(velocity) };
                self.runs.insert(key.clone(), FlipRun { dx, dy, start: now + delay, velocity, span });
            } else {
                self.runs.remove(key);
            }
        }
        let Some(run) = self.runs.get(key) else {
            return (point(px(0.), px(0.)), false);
        };
        let (x, y, moving) = run.left(now, spring, tempo);
        if !moving {
            self.runs.remove(key);
        }
        (point(px(x), px(y)), moving)
    }
}

/// Draws `child`, keyed `key` in the collection `flip`, sliding from where it
/// was drawn when the collection's keys change. See [`LayoutFlip`].
pub(crate) fn layout_flip_item(
    flip: gpui_kit::Entity<LayoutFlip>,
    key: gpui_kit::SharedString,
    appearance: &Appearance,
    child: AnyElement,
) -> AnyElement {
    let tempo = appearance.motion_tempo();
    let spring = appearance.settle().map(|(spring, _)| spring);
    let stagger = Duration::from_secs_f32(appearance.motion_spec().stagger_ms as f32 * tempo / 1000.);
    FlipItem { flip, key, spring, tempo, stagger, child }.into_any_element()
}

/// See [`layout_flip_item`].
struct FlipItem {
    flip: gpui_kit::Entity<LayoutFlip>,
    key: gpui_kit::SharedString,
    spring: Option<SpringSpec>,
    tempo: f32,
    stagger: Duration,
    child: AnyElement,
}

impl gpui_kit::Element for FlipItem {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&gpui_kit::GlobalElementId>,
        _: Option<&gpui_kit::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (gpui_kit::LayoutId, ()) {
        (self.child.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&gpui_kit::GlobalElementId>,
        _: Option<&gpui_kit::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let now = cx.background_executor().now();
        let (key, spring, tempo, stagger) = (self.key.clone(), self.spring, self.tempo, self.stagger);
        let (offset, moving) = self
            .flip
            .update(cx, |flip, _| flip.place(&key, bounds.origin, now, spring, tempo, stagger));
        if moving {
            window.request_animation_frame();
        }
        let child = &mut self.child;
        window.with_element_offset(offset, |window| child.prepaint(window, cx));
    }

    fn paint(
        &mut self,
        _: Option<&gpui_kit::GlobalElementId>,
        _: Option<&gpui_kit::InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
    }
}

/// How far past the destination's edges a morph's clip opens by its end, the
/// web `MORPH_REACH`: the surface's shadow is never cut when it lands.
pub(crate) const MORPH_REACH: f32 = 64.;

/// The share of a morph's travel over which the destination fades in, the web `MORPH_FADE`.
pub(crate) const MORPH_FADE: f32 = 0.25;

/// One frame of a shared-element morph: see [`morph_frame`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct MorphGeometry {
    /// Where the destination is drawn from its own place.
    pub(crate) offset: gpui_kit::Point<Pixels>,
    /// What of it is drawn, in window pixels.
    pub(crate) visible: Bounds<Pixels>,
    pub(crate) opacity: f32,
}

/// The web `morphFrame`: the frame at spring position `p` of a surface
/// morphing out of `from` into its own place `to`. What is drawn runs from
/// `from`'s top-left at as much of its size as `to` has, to `to` widened by
/// [`MORPH_REACH`]; the move and the clip are straight lines in `p`, which may
/// pass 1 while the spring overshoots. Nothing is scaled, so text stays crisp.
pub(crate) fn morph_frame(from: Bounds<Pixels>, to: Bounds<Pixels>, p: f32) -> MorphGeometry {
    let width = from.size.width.min(to.size.width);
    let height = from.size.height.min(to.size.height);
    let lerp = |a: Pixels, b: Pixels| a + (b - a) * p;
    let reach = px(MORPH_REACH);
    let left = lerp(from.origin.x, to.origin.x - reach);
    let top = lerp(from.origin.y, to.origin.y - reach);
    let right = lerp(from.origin.x + width, to.right() + reach);
    let bottom = lerp(from.origin.y + height, to.bottom() + reach);
    MorphGeometry {
        offset: point((from.origin.x - to.origin.x) * (1. - p), (from.origin.y - to.origin.y) * (1. - p)),
        visible: Bounds { origin: point(left, top), size: size((right - left).max(px(0.)), (bottom - top).max(px(0.))) },
        opacity: morph_opacity(p),
    }
}

/// How far in a morphing surface has faded at spring position `p`.
pub(crate) fn morph_opacity(p: f32) -> f32 {
    (p / MORPH_FADE).clamp(0., 1.)
}

/// The spring position `elapsed` into a morph on the settle spring `spring`
/// run over `run` (its settle time × the Density's tempo), as the web's
/// `linear()` easing; `None` once it has landed.
pub(crate) fn morph_position(spring: SpringSpec, run: Duration, elapsed: Duration) -> Option<f32> {
    if run.is_zero() || elapsed >= run {
        return None;
    }
    let t = elapsed.as_secs_f32() / run.as_secs_f32();
    Some(spring.position(t * spring.settle_ms as f32 / 1000.))
}

/// Where each morph source was last drawn, by window and key.
#[derive(Default)]
pub(crate) struct MorphSources(pub(crate) HashMap<(gpui_kit::WindowId, gpui_kit::SharedString), Bounds<Pixels>>);

impl gpui_kit::Global for MorphSources {}

/// Where the morph source `key` was last drawn in this window.
pub(crate) fn morph_source(key: &gpui_kit::SharedString, window: &Window, cx: &App) -> Option<Bounds<Pixels>> {
    cx.try_global::<MorphSources>()?.0.get(&(window.window_handle().window_id(), key.clone())).copied()
}

/// Draws `child` (laid out in its own place) as frame `p` of a morph out of
/// `from`: moved and clipped, as the web's translate and `clip-path`.
/// Hit-testing follows what is drawn. Fade it with [`morph_opacity`].
pub(crate) fn morph(child: impl IntoElement, from: Bounds<Pixels>, p: f32) -> AnyElement {
    Morph { child: child.into_any_element(), from, p }.into_any_element()
}

/// See [`morph`].
struct Morph {
    child: AnyElement,
    from: Bounds<Pixels>,
    p: f32,
}

impl gpui_kit::Element for Morph {
    type RequestLayoutState = ();
    type PrepaintState = gpui_kit::ContentMask<Pixels>;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&gpui_kit::GlobalElementId>,
        _: Option<&gpui_kit::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (gpui_kit::LayoutId, ()) {
        (self.child.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&gpui_kit::GlobalElementId>,
        _: Option<&gpui_kit::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> gpui_kit::ContentMask<Pixels> {
        let frame = morph_frame(self.from, bounds, self.p);
        let mask = gpui_kit::ContentMask { bounds: frame.visible };
        let child = &mut self.child;
        window.with_element_offset(frame.offset, |window| {
            window.with_content_mask(Some(mask.clone()), |window| child.prepaint(window, cx))
        });
        mask
    }

    fn paint(
        &mut self,
        _: Option<&gpui_kit::GlobalElementId>,
        _: Option<&gpui_kit::InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        mask: &mut gpui_kit::ContentMask<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let child = &mut self.child;
        window.with_content_mask(Some(mask.clone()), |window| child.paint(window, cx));
    }
}

/// The web `--reddb-easing-exit`, for a theme without one: a leaving surface
/// speeds up as it goes.
const EXIT_CURVE: [f32; 4] = [0.4, 0., 1., 1.];

/// How long a closed surface keeps drawing as it leaves, as the web's
/// `--reddb-motion-settle-feel` × tempo: the settle spring's `feel_ms` at this
/// Density. `None` when motion is calm or reduced: it goes at once.
pub(super) fn exit_run(appearance: &Appearance) -> Option<Duration> {
    let (spring, _) = appearance.settle()?;
    let ms = spring.feel_ms * appearance.motion_tempo();
    (ms > 0.).then(|| Duration::from_secs_f32(ms / 1000.))
}

/// How far an exit of `run` has gone `elapsed` after the close, on the exit
/// curve: 0 where it closed, 1 once it is gone.
pub(super) fn exit_progress(appearance: &Appearance, elapsed: Duration, run: Duration) -> f32 {
    if run.is_zero() {
        return 1.;
    }
    let curve = appearance.system.tokens.exit_easing.unwrap_or(EXIT_CURVE);
    eased((elapsed.as_secs_f32() / run.as_secs_f32()).min(1.), curve)
}

/// Paints `child` as it is but leaves it nothing to hit: a leaving surface
/// that a press or a hover passes through to whatever lies beneath, as the
/// web's closed `dialog` with `pointer-events: none`.
///
/// GPUI hit-tests a hitbox inside the content mask it was inserted under, so
/// the child prepaints under an empty mask: every hitbox it inserts is empty,
/// and none is hovered or blocks the ones below. It paints under the window's
/// own mask, so it draws as it would anywhere else.
pub(super) fn without_hits(child: impl IntoElement) -> WithoutHits {
    WithoutHits { child: child.into_any_element() }
}

/// See [`without_hits`].
pub(super) struct WithoutHits {
    child: AnyElement,
}

impl gpui_kit::Element for WithoutHits {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&gpui_kit::GlobalElementId>,
        _: Option<&gpui_kit::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (gpui_kit::LayoutId, ()) {
        (self.child.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&gpui_kit::GlobalElementId>,
        _: Option<&gpui_kit::InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let nothing = gpui_kit::ContentMask { bounds: Bounds::default() };
        let child = &mut self.child;
        window.with_content_mask(Some(nothing), |window| child.prepaint(window, cx));
    }

    fn paint(
        &mut self,
        _: Option<&gpui_kit::GlobalElementId>,
        _: Option<&gpui_kit::InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::MotionLevel;

    #[test]
    fn a_keyed_item_slides_from_where_it_was_drawn_when_the_keys_change() {
        use crate::SpringName;
        use gpui_kit::SharedString;
        let spring = Some(SpringSpec::default_for(SpringName::Snappy));
        let stagger = Duration::from_millis(24);
        let keys = |names: &[&str]| names.iter().map(|n| SharedString::from(n.to_string())).collect::<Vec<_>>();
        let at = |y: f32| point(px(0.), px(y));
        let key = |n: &str| SharedString::from(n.to_string());
        let t0 = Instant::now();
        let mut flip = LayoutFlip::default();
        // First frame: everything is drawn in place.
        flip.begin(&keys(&["a", "b", "c"]));
        for (n, y) in [("a", 0.), ("b", 100.), ("c", 200.)] {
            assert_eq!(flip.place(&key(n), at(y), t0, spring, 1., stagger), (at(0.), false));
        }
        // A resize moves boxes without a change of keys: nothing slides.
        flip.begin(&keys(&["a", "b", "c"]));
        for (n, y) in [("a", 0.), ("b", 110.), ("c", 220.)] {
            assert_eq!(flip.place(&key(n), at(y), t0, spring, 1., stagger), (at(0.), false));
        }
        // `c` moves to the front: it starts where it was drawn (220 → 0), the
        // others shift down, one stagger step after the other.
        let t1 = t0 + Duration::from_millis(500);
        flip.begin(&keys(&["c", "a", "b"]));
        assert_eq!(flip.place(&key("c"), at(0.), t1, spring, 1., stagger), (at(220.), true));
        assert_eq!(flip.place(&key("a"), at(100.), t1, spring, 1., stagger), (at(-100.), true));
        assert_eq!(flip.place(&key("b"), at(200.), t1, spring, 1., stagger), (at(-90.), true));
        // Later frames carry on without a change of keys; `b` is still waiting its two steps at 30ms.
        let t2 = t1 + Duration::from_millis(30);
        flip.begin(&keys(&["c", "a", "b"]));
        let (c, _) = flip.place(&key("c"), at(0.), t2, spring, 1., stagger);
        assert!(c.y < px(220.) && c.y > px(0.));
        let (b, _) = flip.place(&key("b"), at(200.), t2, spring, 1., stagger);
        assert_eq!(b.y, px(-90.));
        // Changed back mid-slide: `c` starts from what is drawn (no jump), keeping its speed.
        let drawn = f32::from(c.y);
        let t3 = t2;
        flip.begin(&keys(&["a", "b", "c"]));
        let (back, moving) = flip.place(&key("c"), at(200.), t3, spring, 1., stagger);
        assert!(moving);
        assert!((f32::from(back.y) - (drawn - 200.)).abs() < 0.01, "{back:?} vs {drawn}");
        assert!(flip.runs[&key("c")].velocity != 0.);
        // Settled once the spring has run: at rest in its box.
        let late = t3 + Duration::from_secs(2);
        flip.begin(&keys(&["a", "b", "c"]));
        assert_eq!(flip.place(&key("c"), at(200.), late, spring, 1., stagger), (at(0.), false));
        // A new result set (fewer than half the keys stay) lands at once.
        flip.begin(&keys(&["x", "y", "a"]));
        assert_eq!(flip.place(&key("a"), at(0.), late, spring, 1., stagger), (at(0.), false));
        flip.place(&key("x"), at(100.), late, spring, 1., stagger);
        flip.place(&key("y"), at(200.), late, spring, 1., stagger);
        // Calm and reduced motion land at once.
        flip.begin(&keys(&["y", "x", "a"]));
        assert_eq!(flip.place(&key("y"), at(0.), late, None, 1., stagger), (at(0.), false));
    }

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
        // The web `rangeScale`: 1 + depth × 2.5 hovered, 1 + depth × 4 held.
        assert!((hover(MotionLevel::Tactile) - 1.075).abs() < 1e-5);
        assert!((held(MotionLevel::Tactile) - 1.12).abs() < 1e-5);
        assert!((hover(MotionLevel::Expressive) - 1.1).abs() < 1e-5);
        assert!((held(MotionLevel::Expressive) - 1.16).abs() < 1e-5);
        assert!((hover(MotionLevel::Playful) - 1.125).abs() < 1e-5);
        assert!((held(MotionLevel::Playful) - 1.2).abs() < 1e-5);
        assert!(held(MotionLevel::Expressive) > held(MotionLevel::Tactile));
    }

    #[test]
    fn a_released_button_springs_past_its_size_on_the_pop_spring_at_expressive_and_playful() {
        use crate::{SpringName, SpringSpec};
        let ms = |ms: f32| Duration::from_secs_f32(ms / 1000.);
        let wild = SpringSpec::default_for(SpringName::PopWild);
        let run = ms(wild.settle_ms as f32);
        let playful = MotionSpec::default_for(MotionLevel::Playful);
        // From the full press it rises to 1 + the overshoot over a fifth of the run...
        assert!((release_scale(playful, 1., wild, run, Duration::ZERO).unwrap() - 0.95).abs() < 1e-5);
        let peak = release_scale(playful, 1., wild, run, ms(0.2 * 840.)).unwrap();
        assert!((peak - 1.05).abs() < 1e-4, "{peak}");
        // ...then rings back through 1 on pop-wild (down to about 0.985) and settles.
        let least = (168..1008)
            .map(|t| release_scale(playful, 1., wild, run, ms(t as f32)).unwrap_or(1.))
            .fold(f32::MAX, f32::min);
        assert!(least < 0.99 && least > 0.984, "{least}");
        assert_eq!(release_scale(playful, 1., wild, run, ms(1.2 * 840. + 1.)), None);
        // Expressive overshoots half as far; tactile and calm have no release.
        let pop = SpringSpec::default_for(SpringName::Pop);
        let expressive = MotionSpec::default_for(MotionLevel::Expressive);
        let peak = release_scale(expressive, 1., pop, ms(460.), ms(92.)).unwrap();
        assert!((peak - 1.02).abs() < 1e-4, "{peak}");
        for level in [MotionLevel::Calm, MotionLevel::Tactile] {
            let spec = MotionSpec::default_for(level);
            assert_eq!(release_scale(spec, 1., pop, ms(460.), ms(92.)), None);
        }
    }

    #[test]
    fn flourishes_follow_the_web_keyframes() {
        use crate::{SpringName, SpringSpec};
        // Wiggle: +6° at 22%, −6° at 52%, a third back at 78%, at rest at both ends.
        assert_eq!(wiggle_frame(0., 6.), (0., 1., 1.));
        let (rotate, width, height) = wiggle_frame(0.22, 6.);
        assert!((rotate - 6.).abs() < 1e-4 && (width - 1.06).abs() < 1e-4 && (height - 0.94).abs() < 1e-4);
        assert!((wiggle_frame(0.52, 6.).0 + 6.).abs() < 1e-4);
        let (rotate, width, height) = wiggle_frame(1., 6.);
        assert!(rotate.abs() < 1e-4 && (width - 1.).abs() < 1e-4 && (height - 1.).abs() < 1e-4);
        // No amount, no wiggle.
        assert_eq!(wiggle_frame(0.22, 0.), (0., 1., 1.));
        // Blink: dims to 1 − depth at 35% and brightens back.
        assert!((blink_opacity(0.35, 0.6) - 0.4).abs() < 1e-4);
        assert_eq!(blink_opacity(0., 0.6), 1.);
        assert!((blink_opacity(1., 0.6) - 1.).abs() < 1e-4);
        // Jump: up to 1 + the amount at a sixth, then pop-wild rings it back (to about 0.95).
        let wild = SpringSpec::default_for(SpringName::PopWild);
        assert!((jump_scale(1. / 6., 0.16, wild) - 1.16).abs() < 1e-4);
        let least = (17..100).map(|t| jump_scale(t as f32 / 100., 0.16, wild)).fold(f32::MAX, f32::min);
        assert!(least < 0.96 && least > 0.95, "{least}");
        assert!((jump_scale(1., 0.16, wild) - 1.).abs() < 0.005 * 0.16 + 1e-5);
    }

    #[test]
    fn springs_settle_with_the_web_tokens() {
        use crate::{SpringName, SpringSpec};
        // `--reddb-spring-*-duration` in packages/tokens/dist/tokens.css.
        assert_eq!(SpringName::ALL.map(|n| SpringSpec::default_for(n).settle_ms), [360, 440, 590, 570, 290, 460, 840]);
        let bouncy = SpringSpec::default_for(SpringName::Bouncy);
        assert!((0..44).any(|ms| bouncy.position(ms as f32 / 100.) > 1.));
        assert!((bouncy.position(0.44) - 1.).abs() <= 0.005);
        // The travel springs overshoot only a little: about 1.5%, 3.8% and 7.3%.
        let top = |name| (0..100).map(|ms| SpringSpec::default_for(name).position(ms as f32 / 100.)).fold(0., f32::max);
        assert!(top(SpringName::Springy) < 1.08);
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
    fn a_tab_panel_enters_from_the_side_the_edge_moved_toward_and_settles() {
        use crate::{SpringName, SpringSpec};
        let ms = |ms: u64| Duration::from_millis(ms);
        let snappy = Some((SpringSpec::default_for(SpringName::Snappy), ms(360)));
        let springy = Some((SpringSpec::default_for(SpringName::Springy), ms(590)));
        // From the first tab (at 0) to the third (at 141): it starts 8px toward the third, at 0.6.
        let mut run = PanelRun::resting(0, Some(0.));
        assert_eq!(run.sample(0, Some(0.), ms(0), snappy, true), (0., 1., false));
        assert_eq!(run.sample(2, Some(141.), ms(0), snappy, true), (TABS_PANEL_SHIFT, TABS_PANEL_FADE, true));
        // Tactile settles flush: never past its place, never above full opacity, and at
        // rest (asking for no more frames) once the spring reaches its place.
        let mut last = TABS_PANEL_SHIFT;
        for t in (10..360).step_by(10) {
            let (offset, opacity, moving) = run.sample(2, Some(141.), ms(t), snappy, true);
            assert!(offset >= 0. && offset <= last && opacity <= 1.);
            assert_eq!(moving, offset != 0.);
            last = offset;
        }
        assert_eq!(run.sample(2, Some(141.), ms(360), snappy, true), (0., 1., false));
        // Playful settles a little past its place (7% of the shift, about 0.58px) and back.
        let mut bouncy = PanelRun::resting(0, Some(0.));
        bouncy.sample(2, Some(141.), ms(0), springy, false);
        let least = (0..590).step_by(10).map(|t| bouncy.sample(2, Some(141.), ms(t), springy, false).0).fold(f32::MAX, f32::min);
        assert!(least < -0.5 && least > -0.65, "{least}");
        // Back the other way mid-slide: it starts from what is drawn, one shift back, never two.
        let mut quick = PanelRun::resting(0, Some(0.));
        quick.sample(2, Some(141.), ms(0), snappy, true);
        let (drawn, faded, _) = quick.sample(2, Some(141.), ms(60), snappy, true);
        let (offset, opacity, _) = quick.sample(1, Some(78.), ms(60), snappy, true);
        assert!((offset - (drawn - TABS_PANEL_SHIFT)).abs() < 1e-5);
        assert_eq!(opacity, faded.min(TABS_PANEL_FADE));
        // The same way again, quickly: the offset never stacks past one shift.
        let (again, _, _) = quick.sample(2, Some(141.), ms(70), snappy, true);
        assert!(again <= TABS_PANEL_SHIFT);
        assert_eq!(quick.sample(2, Some(141.), ms(400), snappy, true), (0., 1., false));
        // Calm and reduced motion swap at once.
        let mut calm = PanelRun::resting(0, Some(0.));
        assert_eq!(calm.sample(2, Some(141.), ms(0), None, true), (0., 1., false));
    }

    #[test]
    fn a_tab_edge_carries_the_box_it_left_to_the_new_tab_and_settles() {
        use crate::{SpringName, SpringSpec};
        use gpui_kit::{Bounds, point, px, size};
        let spring = Some((SpringSpec::default_for(SpringName::Bouncy), Duration::from_millis(520)));
        let tab = |x: f32, w: f32| Bounds { origin: point(px(x), px(0.)), size: size(px(w), px(32.)) };
        // A wide first tab and a narrow third one: the edge keeps the box it left, as the web's
        // translate and scale do, rather than counting tabs in the new tab's width.
        let (wide, narrow, middle) = (tab(0., 120.), tab(200., 40.), tab(120., 80.));
        let mut run = EdgeRun::resting(0);
        assert_eq!(run.sample(0, Some(wide), Duration::ZERO, spring, true), (Some(wide), false));
        let (start, moving) = run.sample(2, Some(narrow), Duration::ZERO, spring, true);
        assert_eq!((start, moving), (Some(wide), true));
        let (mid, _) = run.sample(2, Some(narrow), Duration::from_millis(100), spring, true);
        let mid = mid.unwrap();
        assert!(mid.origin.x > px(0.) && mid.origin.x < px(200.));
        assert!(mid.size.width < px(120.) && mid.size.width > px(40.));
        // Turning back mid-slide starts from the box drawn at that moment.
        assert_eq!(run.sample(1, Some(middle), Duration::from_millis(100), spring, true).0, Some(mid));
        // Carrying the speed it had, the turn runs a little past a run from rest, then lands.
        assert_eq!(run.sample(1, Some(middle), Duration::from_millis(1600), spring, true), (Some(middle), false));
        // Calm and reduced motion land at once.
        let mut calm = EdgeRun::resting(0);
        calm.sample(0, Some(wide), Duration::ZERO, None, true);
        assert_eq!(calm.sample(2, Some(narrow), Duration::ZERO, None, true), (Some(narrow), false));
        // A selection that left a sibling out of sight lands at once, then glides again once seen.
        let mut unseen = EdgeRun::resting(0);
        unseen.sample(0, Some(wide), Duration::ZERO, spring, true);
        assert_eq!(unseen.sample(2, Some(narrow), Duration::ZERO, spring, false), (Some(narrow), false));
        assert_eq!(unseen.sample(1, Some(middle), Duration::from_millis(10), spring, true), (Some(narrow), true));
    }

    #[test]
    fn an_interrupted_edge_keeps_the_speed_it_had_as_the_web_carried_velocity() {
        use crate::{SpringName, SpringSpec};
        use gpui_kit::{Bounds, point, px, size};
        let snappy = SpringSpec::default_for(SpringName::Snappy);
        let spring = Some((snappy, Duration::from_millis(u64::from(snappy.settle_ms))));
        let tab = |x: f32| Bounds { origin: point(px(x), px(0.)), size: size(px(80.), px(2.)) };
        let ms = Duration::from_millis;
        // The web's numbers: the closed form at rest is the shipped spring, and its velocity is its slope.
        assert_eq!(snappy.state(0., 4.), (0., 4.));
        assert!((snappy.settle_seconds(0.) * 1000. - snappy.settle_ms as f32).abs() < 1e-3);
        let h = 1e-3;
        let slope = (snappy.state(0.05 + h, 0.).0 - snappy.state(0.05 - h, 0.).0) / (2. * h);
        assert!((snappy.state(0.05, 0.).1 - slope).abs() < 1e-2, "{slope}");
        // 40ms into a slide from 0 to 100, a further tab carries the edge on at speed...
        let mut onward = EdgeRun::resting(0);
        onward.sample(0, Some(tab(0.)), ms(0), spring, true);
        onward.sample(1, Some(tab(100.)), ms(0), spring, true);
        let (at, _) = onward.sample(1, Some(tab(100.)), ms(40), spring, true);
        onward.sample(2, Some(tab(200.)), ms(40), spring, true);
        assert!(onward.velocity > 0., "{onward:?}");
        // ...so 10ms later it is further on than a fresh start from the same box.
        let mut fresh = EdgeRun::resting(0);
        fresh.drawn = at;
        fresh.sample(2, Some(tab(200.)), ms(40), spring, true);
        let ahead = onward.sample(2, Some(tab(200.)), ms(50), spring, true).0.unwrap().origin.x;
        let rest = fresh.sample(2, Some(tab(200.)), ms(50), spring, true).0.unwrap().origin.x;
        assert!(ahead > rest, "{ahead:?} vs {rest:?}");
        // Turning back carries the same speed, against the new move.
        let mut back = EdgeRun::resting(0);
        back.sample(0, Some(tab(0.)), ms(0), spring, true);
        back.sample(1, Some(tab(100.)), ms(0), spring, true);
        back.sample(1, Some(tab(100.)), ms(40), spring, true);
        back.sample(0, Some(tab(0.)), ms(40), spring, true);
        assert!(back.velocity < 0.);
        // A settled edge has nothing to carry, and calm carries nothing at all.
        let mut settled = EdgeRun::resting(0);
        settled.sample(0, Some(tab(0.)), ms(0), spring, true);
        settled.sample(1, Some(tab(100.)), ms(0), spring, true);
        settled.sample(1, Some(tab(100.)), ms(2000), spring, true);
        settled.sample(2, Some(tab(200.)), ms(2000), spring, true);
        assert_eq!(settled.velocity, 0.);
        let mut calm = EdgeRun::resting(0);
        calm.sample(1, Some(tab(100.)), ms(0), None, true);
        calm.sample(2, Some(tab(200.)), ms(10), None, true);
        assert_eq!(calm.velocity, 0.);
    }

    #[test]
    fn a_ripple_spreads_from_its_origin_by_eased_distance_as_the_web() {
        // The web's fixture (kits/data/test/ripple.test.ts): a 4 x 2 grid of cells
        // 100 wide and 40 tall, rippling out from the second cell of the second row.
        let mut centres = HashMap::new();
        for row in 0..2 {
            for column in 0..4 {
                centres.insert(format!("{row}{column}"), (50. + 100. * column as f32, 20. + 40. * row as f32));
            }
        }
        let mut keys: Vec<String> = centres.keys().cloned().collect();
        keys.sort();
        let steps = ripple_steps(&centres, &keys, Some(&"11".to_string()));
        let expected = [("00", 5.44), ("01", 2.48), ("02", 5.44), ("03", 7.), ("10", 5.18), ("11", 0.), ("12", 5.18), ("13", 7.)];
        for (key, step) in expected {
            assert_eq!(steps[key], step, "{key}");
        }
        // Without an origin it starts at the first changed cell; a cell with no centre waits the last step.
        let steps = ripple_steps(&centres, &["13".to_string(), "new".to_string()], None);
        assert_eq!((steps["13"], steps["new"]), (0., 7.));
    }

    #[test]
    fn cells_ripple_only_when_their_state_changes_in_a_grid_already_shown() {
        use crate::Scheme;
        use gpui_kit::{HeadlessAppContext, platform};
        let text = platform::current_platform(true).text_system();
        let mut app = HeadlessAppContext::with_asset_source(text, std::sync::Arc::new(crate::Assets));
        let a = app.update(|cx| {
            let appearance = Appearance::initialize(cx, Scheme::Light);
            cx.set_reduce_motion(false);
            appearance.for_app(cx).with_motion(MotionLevel::Tactile)
        });
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        let mut ripple = Ripple::<&'static str, u8>::default();
        ripple.update(vec![("a", 0), ("b", 0), ("c", 0)], None, at(0));
        assert!(ripple.frames(&a, at(0)).is_empty(), "a first render does not ripple");
        ripple.centres = HashMap::from([("a", (0., 0.)), ("b", (100., 0.)), ("c", (200., 0.))]);
        ripple.update(vec![("a", 1), ("b", 1), ("c", 0)], Some(&"b"), at(10));
        let frames = ripple.frames(&a, at(10));
        let mut keys: Vec<_> = frames.keys().copied().collect();
        keys.sort();
        assert_eq!(keys, ["a", "b"]);
        // The origin rises in at once; "a" (as far as any cell) waits the last step unseen.
        assert_eq!(frames["a"].opacity, 0.);
        let wait = (30. * 7. * a.motion_tempo()) as u64;
        assert!(ripple.frames(&a, at(10 + wait - 2)).get("a").is_some_and(|frame| frame.opacity == 0.));
        assert!(ripple.frames(&a, at(10 + wait + 20)).get("a").is_some_and(|frame| frame.opacity > 0.));
        assert!(ripple.frames(&a, at(10 + 2000)).is_empty());
        // A new grid (no cell stayed) lands at once; calm and reduced motion have no entrance.
        ripple.update(vec![("x", 0), ("y", 0)], None, at(3000));
        assert!(ripple.frames(&a, at(3000)).is_empty());
        let mut calm = Ripple::<&'static str, u8>::default();
        calm.update(vec![("a", 0)], None, at(0));
        calm.update(vec![("a", 1)], None, at(10));
        assert!(calm.frames(&a.with_motion(MotionLevel::Calm), at(10)).is_empty());
    }

    #[test]
    fn a_drag_past_its_limit_gives_less_and_less_up_to_the_reach_as_the_web() {
        // The web's fixture (kits/base/test/rubber-band.test.ts).
        assert_eq!(rubber_band(0., 32.), 0.);
        assert_eq!(rubber_band(40., 0.), 0.);
        for (over, reach, stretch) in [(10., 32., 4.6933), (100., 32., 20.2299), (-100., 16., -12.3944)] {
            assert!((rubber_band(over, reach) - stretch).abs() < 1e-3, "{over} {reach}");
        }
        // It never reaches the reach, and gives less per pixel the further it goes.
        assert!(rubber_band(1e6, 32.) < 32.);
        assert!(rubber_band(20., 32.) - rubber_band(10., 32.) < rubber_band(10., 32.));
        assert_eq!(RUBBER_BAND_REACH, [16., 32., 32., 32.]);
    }

    #[test]
    fn rows_arrive_only_into_a_collection_already_shown_as_the_web_tracker() {
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        let steps = |arrivals: &Arrivals<&'static str>| {
            let mut marked: Vec<(&'static str, usize)> =
                arrivals.arrived.iter().map(|(key, (step, _))| (*key, *step)).collect();
            marked.sort();
            marked
        };
        let mut arrivals = Arrivals::default();
        // The first load is already there.
        arrivals.update(["a", "b"], at(0));
        assert!(steps(&arrivals).is_empty());
        arrivals.update(["c", "a", "b", "d"], at(10));
        assert_eq!(steps(&arrivals), [("c", 0), ("d", 1)]);
        // A row that left is forgotten; an arrival is forgotten once it has settled.
        arrivals.update(["a", "b", "d"], at(20));
        assert_eq!(steps(&arrivals), [("d", 1)]);
        arrivals.update(["a", "b", "d"], at(10) + ARRIVAL_MEMORY);
        assert!(steps(&arrivals).is_empty());
        // A whole new result replaces the rows; it does not arrive.
        arrivals.update(["x", "y"], at(2000));
        assert!(steps(&arrivals).is_empty());
        // Past the last stagger step, rows enter with it.
        let many: Vec<String> = (0..12).map(|i| format!("n{i}")).collect();
        let mut wide = Arrivals::default();
        wide.update(["a".to_string()], at(0));
        wide.update(std::iter::once("a".to_string()).chain(many.iter().cloned()), at(1));
        assert_eq!(wide.arrived.values().map(|(step, _)| *step).max(), Some(ARRIVAL_STEPS - 1));
    }

    #[test]
    fn an_arriving_row_waits_its_step_then_rises_on_the_settle_spring() {
        use crate::{Appearance, Scheme};
        use gpui_kit::{HeadlessAppContext, platform};
        let text = platform::current_platform(true).text_system();
        let mut app = HeadlessAppContext::with_asset_source(text, std::sync::Arc::new(crate::Assets));
        // Installing the Kit reads the host's reduced motion (Windows with
        // animation effects off reads as reduced). Motion is what is under test.
        let appearance = app.update(|cx| {
            let appearance = Appearance::initialize(cx, Scheme::Light);
            cx.set_reduce_motion(false);
            appearance.for_app(cx)
        });
        let tactile = appearance.with_motion(MotionLevel::Tactile);
        let (_, run) = tactile.settle().expect("tactile settles");
        let ms = |ms: f32| Duration::from_secs_f32(ms / 1000.);
        let stagger = ms(30. * tactile.motion_tempo());
        // Unseen and the level's 4px rise below its place until its step comes.
        let waiting = arrival_frame(&tactile, 1, stagger / 2).expect("still arriving");
        assert_eq!((waiting.opacity, waiting.offset), (0., px(4.)));
        let rising = arrival_frame(&tactile, 1, stagger + run / 4).expect("still arriving");
        assert!(rising.opacity > 0. && rising.offset < px(4.));
        assert_eq!(arrival_frame(&tactile, 1, stagger + run), None);
        // Distances stay small: 4px at expressive, 6px at playful.
        let expressive = appearance.with_motion(MotionLevel::Expressive);
        assert_eq!(arrival_frame(&expressive, 0, Duration::ZERO).map(|frame| frame.offset), Some(px(4.)));
        let playful = appearance.with_motion(MotionLevel::Playful);
        assert_eq!(arrival_frame(&playful, 0, Duration::ZERO).map(|frame| frame.offset), Some(px(6.)));
        // The memory outlasts the slowest arrival: the longest travel spring
        // and seven stagger steps at playful.
        let slowest = 590 + 7 * MotionSpec::default_for(MotionLevel::Playful).stagger_ms;
        assert!(Duration::from_millis(u64::from(slowest)) < ARRIVAL_MEMORY);
        // Calm is simply there.
        assert_eq!(arrival_frame(&appearance.with_motion(MotionLevel::Calm), 0, Duration::ZERO), None);
    }

    #[test]
    fn a_write_receipt_holds_the_wash_then_fades_it_on_the_gentle_spring() {
        use crate::{Appearance, Scheme};
        use gpui_kit::{HeadlessAppContext, platform};
        let text = platform::current_platform(true).text_system();
        let mut app = HeadlessAppContext::with_asset_source(text, std::sync::Arc::new(crate::Assets));
        // Installing the Kit reads the host's reduced motion (Windows with
        // animation effects off reads as reduced). Motion is what is under test.
        let appearance = app.update(|cx| {
            let appearance = Appearance::initialize(cx, Scheme::Light);
            cx.set_reduce_motion(false);
            appearance.for_app(cx)
        });
        let ms = |ms: f32| Duration::from_secs_f32(ms / 1000.);
        // 1.6 × the gentle spring's 570ms at this Density: a 342ms hold, then a 570ms fade.
        let tempo = appearance.motion_tempo();
        let (hold, total) = (342. * tempo, 912. * tempo);
        for level in [MotionLevel::Tactile, MotionLevel::Playful] {
            let a = appearance.with_motion(level);
            assert_eq!(receipt_frame(&a, ms(hold - 10.)), Some(1.));
            let fading = receipt_frame(&a, ms(hold + 120. * tempo)).expect("still fading");
            assert!(fading > 0. && fading < 1.);
            assert_eq!(receipt_frame(&a, ms(total + 1.)), None);
        }
        // Calm holds the highlight, then clears it at once.
        let calm = appearance.with_motion(MotionLevel::Calm);
        assert_eq!(receipt_frame(&calm, ms(total - 10.)), Some(1.));
        assert_eq!(receipt_frame(&calm, ms(total + 1.)), None);
        assert!(Duration::from_secs_f32(total / 1000.) < RECEIPT_MEMORY);
    }

    #[test]
    fn a_filled_cell_pops_in_its_turn_and_a_refused_control_shakes_where_the_level_does() {
        use crate::{Appearance, MotionLevel, Scheme};
        use gpui_kit::{HeadlessAppContext, platform};
        let text = platform::current_platform(true).text_system();
        let mut app = HeadlessAppContext::with_asset_source(text, std::sync::Arc::new(crate::Assets));
        let appearance = app.update(|cx| {
            let appearance = Appearance::initialize(cx, Scheme::Light);
            cx.set_reduce_motion(false);
            appearance.for_app(cx)
        });
        let tactile = appearance.with_motion(MotionLevel::Tactile);
        let (_, run) = tactile.pop().expect("tactile pops");
        // The first cell is at its largest a sixth of the way in: 1 + 0.03 × 2.4.
        let peak = filled_scale(&tactile, 0, run.mul_f32(0.2)).expect("popping");
        assert!((peak - 1.072).abs() < 0.002, "{peak}");
        // The third waits for two stagger steps at its own size.
        let step = Duration::from_secs_f32(0.030 * tactile.motion_tempo());
        assert_eq!(filled_scale(&tactile, 2, step), Some(1.));
        assert!(filled_scale(&tactile, 2, step * 2 + run.mul_f32(0.2)).expect("popping") > 1.07);
        assert_eq!(filled_scale(&tactile, 0, run.mul_f32(1.21)), None);
        // Tactile refuses without a shake; playful shakes 5px each way.
        assert_eq!(refused_offset(&tactile, Duration::ZERO), None);
        let playful = appearance.with_motion(MotionLevel::Playful);
        let (_, run) = playful.pop().expect("playful pops");
        let left = refused_offset(&playful, run.mul_f32(0.2)).expect("shaking");
        assert!((f32::from(left) + 5.).abs() < 0.05, "{left:?}");
        assert_eq!(refused_offset(&playful, run), None);
        let calm = appearance.with_motion(MotionLevel::Calm);
        assert_eq!(filled_scale(&calm, 0, Duration::ZERO), None);
        assert_eq!(refused_offset(&calm, Duration::ZERO), None);
    }

    #[test]
    fn only_a_panel_opened_after_it_was_seen_closed_unfolds() {
        let ms = Duration::from_millis;
        // Open on its first render: it appears as it is, and stays so while open.
        let mut first = Unfolds::first(true);
        assert_eq!(first.read(true, ms(0)), None);
        assert_eq!(first.read(true, ms(50)), None);
        // Closed, then opened: it unfolds from the moment it opened.
        assert_eq!(first.read(false, ms(100)), None);
        assert_eq!(first.read(true, ms(120)), Some(ms(120)));
        assert_eq!(first.read(true, ms(300)), Some(ms(120)));
        // Closed on its first render: its first opening unfolds.
        let mut closed = Unfolds::first(false);
        assert_eq!(closed.read(false, ms(0)), None);
        assert_eq!(closed.read(true, ms(40)), Some(ms(40)));
    }

    #[test]
    fn an_opening_panel_unfolds_on_the_gentle_spring_at_the_density_tempo() {
        use crate::{Appearance, Density, Scheme};
        use gpui_kit::{HeadlessAppContext, platform};
        let text = platform::current_platform(true).text_system();
        let mut app = HeadlessAppContext::with_asset_source(text, std::sync::Arc::new(crate::Assets));
        // Installing the Kit reads the host's reduced motion (Windows with
        // animation effects off reads as reduced). Motion is what is under test.
        let appearance = app.update(|cx| {
            let appearance = Appearance::initialize(cx, Scheme::Light);
            cx.set_reduce_motion(false);
            appearance.for_app(cx)
        });
        let ms = |ms: f32| Duration::from_secs_f32(ms / 1000.);
        let gentle = SpringSpec::default_for(crate::SpringName::Gentle);
        for level in [MotionLevel::Tactile, MotionLevel::Expressive, MotionLevel::Playful] {
            for density in [Density::Tiny, Density::Comfortable] {
                let a = appearance.with_motion(level).region(Some(density));
                let run = 570. * a.motion_tempo();
                assert_eq!(unfold_frame(&a, Duration::ZERO), 0.);
                // The gentle spring itself, on the Density's clock, whatever the level's settle spring.
                let quarter = unfold_frame(&a, ms(run / 4.));
                assert!((quarter - gentle.position(0.57 / 4.)).abs() < 1e-4, "{quarter}");
                let mut last = 0.;
                for step in 0..=20 {
                    let p = unfold_frame(&a, ms(run * step as f32 / 20.));
                    assert!((last..=1.).contains(&p), "no overshoot, never back: {p}");
                    last = p;
                }
                assert_eq!(unfold_frame(&a, ms(run + 1.)), 1.);
            }
        }
        // Calm shows it at once.
        assert_eq!(unfold_frame(&appearance.with_motion(MotionLevel::Calm), Duration::ZERO), 1.);
    }

    #[test]
    fn only_a_shown_cell_that_takes_a_new_value_gets_a_receipt() {
        let start = Instant::now();
        let cells = |values: &[(&'static str, &'static str)]| {
            values.iter().map(|(key, value)| (*key, gpui_kit::SharedString::from(*value))).collect::<Vec<_>>()
        };
        let mut receipts = Receipts::default();
        receipts.update(cells(&[("a", "queued")]), start);
        assert!(receipts.marked.is_empty());
        receipts.update(cells(&[("a", "done"), ("b", "queued")]), start);
        assert_eq!(receipts.marked.keys().copied().collect::<Vec<_>>(), ["a"]);
        receipts.update(cells(&[("a", "done"), ("b", "queued")]), start + RECEIPT_MEMORY);
        assert!(receipts.marked.is_empty());
    }

    #[test]
    fn the_scroll_shadow_comes_in_over_one_row_and_holds() {
        assert_eq!(scroll_progress(0., 28.), 0.);
        assert_eq!(scroll_progress(-4., 28.), 0.);
        assert_eq!(scroll_progress(14., 28.), 0.5);
        assert_eq!(scroll_progress(28., 28.), 1.);
        assert_eq!(scroll_progress(900., 28.), 1.);
        // Without a row height it is there as soon as anything has scrolled.
        assert_eq!(scroll_progress(1., 0.), 1.);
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
