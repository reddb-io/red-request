use super::{Tone, feedback};
use crate::{Appearance, MotionLevel, MotionSpec, specs::celebration as spec};
use gpui_kit::{
    Animation, AnimationExt as _, AnyElement, App, ElementId, IntoElement, ParentElement,
    RenderOnce, Styled as _, Window, div, px, relative,
};
use std::time::Duration;

/// Semantic positive-feedback celebration intensity.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum CelebrationIntensity {
    /// Quiet radiant ring confirmation without spatial particles.
    Subtle,
    /// Radial burst of theme-tokenized sparks from the element origin.
    #[default]
    Spark,
    /// Milestone celebration burst for high-value completions and achievements.
    Celebrate,
}

/// Deterministic radial spark particle matching Web `computeSparks`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SparkParticle {
    pub dx: f32,
    pub dy: f32,
    pub size: f32,
    pub color_index: usize,
}

impl CelebrationIntensity {
    /// The share of the level's particle budget a burst of this intensity
    /// spends, as the web `INTENSITY_SHARE`.
    pub fn share(self) -> f32 {
        match self {
            Self::Subtle => 0.,
            Self::Spark => 0.4,
            Self::Celebrate => 1.,
        }
    }
}

/// Computes deterministic golden-angle radial spark positions respecting
/// `MotionLevel`: the level's built-in `celebration_particles` budget (14 at
/// tactile, 36 at expressive, 90 at playful, none at calm) × the intensity's
/// share. [`Celebration`] reads the budget from the loaded tokens instead,
/// through [`compute_sparks_with_budget`].
pub fn compute_sparks(
    intensity: CelebrationIntensity,
    motion: MotionLevel,
    seed: usize,
) -> Vec<SparkParticle> {
    compute_sparks_with_budget(intensity, MotionSpec::default_for(motion).celebration_particles, seed)
}

/// Computes the sparks of a burst from a particle `budget` (the level's
/// `celebration_particles`; 0 at calm): round(budget × the intensity's share),
/// as the web `computeSparks({ budget })`.
pub fn compute_sparks_with_budget(
    intensity: CelebrationIntensity,
    budget: usize,
    seed: usize,
) -> Vec<SparkParticle> {
    let count = (budget as f32 * intensity.share()).round().max(0.0) as usize;
    let radius_base = match intensity {
        CelebrationIntensity::Celebrate => 56.0_f32,
        _ => 34.0_f32,
    };
    let golden_angle = std::f32::consts::PI * (3.0 - 5.0_f32.sqrt());
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let angle = (i as f32) * golden_angle + ((seed % 7) as f32) * 0.45;
        let radial_factor = 0.65 + ((((i * 37 + seed * 13) % 100) as f32) / 100.0) * 0.55;
        let radius = radius_base * radial_factor;
        let lift = if matches!(intensity, CelebrationIntensity::Celebrate) {
            10.0
        } else {
            4.0
        };
        out.push(SparkParticle {
            dx: angle.cos() * radius,
            dy: angle.sin() * radius - lift,
            size: (4 + ((i + seed) % 3)) as f32,
            color_index: (i + seed) % 4,
        });
    }
    out
}

/// Semantic positive-feedback and milestone celebration wrapper.
#[derive(IntoElement)]
pub struct Celebration {
    appearance: Appearance,
    intensity: CelebrationIntensity,
    tone: Tone,
    active: bool,
    seed: usize,
    children: crate::Children,
}

impl Celebration {
    pub fn new(appearance: &Appearance) -> Self {
        Self {
            appearance: appearance.clone(),
            intensity: CelebrationIntensity::Spark,
            tone: Tone::Success,
            active: false,
            seed: 1,
            children: crate::Children::new(),
        }
    }

    pub fn intensity(mut self, intensity: CelebrationIntensity) -> Self {
        self.intensity = intensity;
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    pub fn seed(mut self, seed: usize) -> Self {
        self.seed = seed;
        self
    }
}

impl ParentElement for Celebration {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Celebration {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance.for_app(cx);
        let p = a.palette();
        let ring_color = feedback::colors(a, self.tone).border;
        // The Spec owns the centred wrapper and the overlay that may paint past it, as on the web.
        let slots = spec::resolve(spec::Props {});
        let mut root = slots.root.apply(div(), a).relative().children(self.children);

        if self.active && a.motion() != MotionLevel::Calm {
            let sparks = compute_sparks_with_budget(
                self.intensity,
                a.motion_spec().celebration_particles,
                self.seed,
            );
            let palette = [
                p.primary,
                feedback::colors(a, Tone::Success).foreground,
                feedback::colors(a, Tone::Info).foreground,
                feedback::colors(a, Tone::Warning).foreground,
            ];
            let duration_ms = match self.intensity {
                CelebrationIntensity::Celebrate => 680_u64,
                _ => 520_u64,
            };
            let ring = div()
                .absolute()
                .inset_0()
                .rounded(a.panel_radius())
                .border_2()
                .border_color(ring_color.gpui())
                .with_animation(
                    ("celebration-ring", self.seed),
                    Animation::new(Duration::from_millis(520)),
                    |el, progress| el.opacity((1.0 - progress).max(0.0)),
                );
            let mut overlay = slots.overlay.apply(div(), a).absolute().inset_0().child(ring);
            for (index, sp) in sparks.into_iter().enumerate() {
                let color = palette[sp.color_index % palette.len()];
                let spark = div()
                    .absolute()
                    .w(px(sp.size))
                    .h(px(sp.size))
                    .rounded_full()
                    .bg(color.gpui())
                    .with_animation(
                        ("celebration-spark", self.seed.wrapping_mul(64) + index),
                        Animation::new(Duration::from_millis(duration_ms)),
                        move |el, progress| {
                            let ease = 1.0 - (1.0 - progress).powi(3);
                            // From the centre of the content, as on the web.
                            el.left(relative(0.5))
                                .top(relative(0.5))
                                .ml(px(sp.dx * ease - sp.size / 2.0))
                                .mt(px(sp.dy * ease - sp.size / 2.0))
                                .opacity((1.0 - progress * progress).max(0.0))
                        },
                    );
                overlay = overlay.child(spark);
            }
            root = root.child(overlay);
        }
        root
    }
}

/// How long a success burst flies, in ms: short, as a spark's flight on the web.
const BURST_MS: u64 = 520;

/// Flourish: the spark burst a Button's `done` (and so a copy confirmation)
/// fires once when it turns on after the first render, at expressive (14
/// sparks) and playful (36), as the web `burst`. Paint only: an absolute
/// overlay with no listeners, gone after `BURST_MS`. `None` at rest, at calm,
/// at tactile and under reduced motion (the level's `success_burst` is off).
pub(crate) fn success_burst(
    a: &Appearance,
    id: ElementId,
    done: bool,
    window: &mut Window,
    cx: &mut App,
) -> Option<AnyElement> {
    let spec = a.motion_spec();
    let run = spec.success_burst.then_some(std::time::Duration::from_millis(BURST_MS));
    let t = super::motion::flourish_time(id, u64::from(done), run, window, cx)?;
    if !done {
        return None;
    }
    let p = a.palette();
    let palette = [
        p.primary,
        feedback::colors(a, Tone::Success).foreground,
        feedback::colors(a, Tone::Info).foreground,
        feedback::colors(a, Tone::Warning).foreground,
    ];
    let ease = 1.0 - (1.0 - t).powi(3);
    let mut overlay = div().absolute().inset_0();
    for sp in compute_sparks_with_budget(CelebrationIntensity::Spark, spec.celebration_particles, 1) {
        overlay = overlay.child(
            div()
                .absolute()
                .w(px(sp.size))
                .h(px(sp.size))
                .rounded_full()
                .bg(palette[sp.color_index % palette.len()].gpui())
                .left(relative(0.5))
                .top(relative(0.5))
                .ml(px(sp.dx * ease - sp.size / 2.0))
                .mt(px(sp.dy * ease - sp.size / 2.0))
                .opacity((1.0 - t * t).max(0.0)),
        );
    }
    Some(overlay.into_any_element())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calm_and_subtle_emit_zero_spatial_particles() {
        assert!(compute_sparks(CelebrationIntensity::Celebrate, MotionLevel::Calm, 1).is_empty());
        assert!(compute_sparks(CelebrationIntensity::Subtle, MotionLevel::Playful, 1).is_empty());
    }

    #[test]
    fn particle_budget_scales_monotonically_across_motion_levels() {
        let tactile = compute_sparks(CelebrationIntensity::Spark, MotionLevel::Tactile, 1).len();
        let expressive =
            compute_sparks(CelebrationIntensity::Spark, MotionLevel::Expressive, 1).len();
        let playful = compute_sparks(CelebrationIntensity::Spark, MotionLevel::Playful, 1).len();
        assert!(0 < tactile && tactile < expressive && expressive < playful);
    }

    #[test]
    fn the_spark_count_follows_the_level_budget() {
        let count = |intensity, motion| compute_sparks(intensity, motion, 1).len();
        let levels = [MotionLevel::Calm, MotionLevel::Tactile, MotionLevel::Expressive, MotionLevel::Playful];
        // round(budget × share): the budget is 0 / 14 / 36 / 90.
        assert_eq!(levels.map(|level| count(CelebrationIntensity::Spark, level)), [0, 6, 14, 36]);
        assert_eq!(levels.map(|level| count(CelebrationIntensity::Celebrate, level)), [0, 14, 36, 90]);
        for level in levels {
            assert_eq!(
                count(CelebrationIntensity::Celebrate, level),
                MotionSpec::default_for(level).celebration_particles
            );
        }
        assert_eq!(compute_sparks_with_budget(CelebrationIntensity::Spark, 50, 1).len(), 20);
        assert!(compute_sparks_with_budget(CelebrationIntensity::Subtle, 90, 1).is_empty());
    }

    #[test]
    fn the_success_burst_is_off_at_calm_tactile_and_under_reduced_motion() {
        for level in MotionLevel::ALL {
            let spec = MotionSpec::default_for(level);
            assert_eq!(spec.success_burst, matches!(level, MotionLevel::Expressive | MotionLevel::Playful));
            assert!(!MotionSpec::default_for(level.resolve(true)).success_burst);
        }
    }
}
