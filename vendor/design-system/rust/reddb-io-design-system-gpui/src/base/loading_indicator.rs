use crate::{Appearance, TextRole, tokens::GlyphSpacing, TypeRole as _};
use gpui::{
    Animation, AnimationExt as _, App, ElementId, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    Styled as _, TestSupportExt as _, Transformation, Window,
    component::{Icon, Sizable},
    div, percentage, px, relative,
};
use gpui_kit as gpui;

/// Sizes for the loading indicator's text and spinner.
#[derive(Clone, Copy, Default)]
pub enum LoadingIndicatorSize {
    Small,
    #[default]
    Medium,
    Large,
}

/// How the wait is drawn, matching the web `variant`.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum LoadingIndicatorVariant {
    /// The quarter arc on its track.
    #[default]
    Spinner,
    /// Three dots that ripple.
    Dots,
    /// Four bars that pulse like an equaliser.
    Bars,
    /// A dot circling the track.
    Orbit,
    /// The RedDB field, the symbol's silhouette without the R, filling with
    /// the brand red. The R is the mark, which is never animated.
    Field,
}

/// An indeterminate loading status with a reduced-motion-aware native spinner.
#[derive(IntoElement)]
pub struct LoadingIndicator {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    label_hidden: bool,
    size: LoadingIndicatorSize,
    variant: LoadingIndicatorVariant,
}

impl LoadingIndicator {
    /// Creates a medium spinner with a visible and accessible loading message.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            label_hidden: false,
            size: LoadingIndicatorSize::default(),
            variant: LoadingIndicatorVariant::default(),
        }
    }

    /// Sets how the wait is drawn. Calm and reduced motion hold every shape still.
    pub fn variant(mut self, variant: LoadingIndicatorVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Keeps the accessible message while showing only the spinner.
    pub fn label_hidden(mut self, hidden: bool) -> Self {
        self.label_hidden = hidden;
        self
    }

    /// Sets the indicator size.
    pub fn size(mut self, size: LoadingIndicatorSize) -> Self {
        self.size = size;
        self
    }
}

impl Appearance {
    // The source token order is caption, label, body. Keep the fallback for
    // consumers pinned to a token document predating the glyph roles.
    fn paired_glyphs(&self) -> [GlyphSpacing; 3] {
        self.system.tokens.typography().loading_glyphs.unwrap_or([
            GlyphSpacing { size: 12., gap: 4. },
            GlyphSpacing { size: 16., gap: 8. },
            GlyphSpacing { size: 16., gap: 8. },
        ])
    }

    pub(crate) fn caption_glyph(&self) -> GlyphSpacing {
        self.paired_glyphs()[0]
    }

    pub(crate) fn label_glyph(&self) -> GlyphSpacing {
        if self.filter_controls { self.caption_glyph() } else { self.paired_glyphs()[1] }
    }
}

pub(super) fn spinner(a: &Appearance, size: gpui::Pixels, color: gpui::Hsla) -> gpui::AnyElement {
    // The same quarter arc and track as the web Button. Bundle it here so a
    // loading control never needs an HTTP fetch for the platform's icons.
    let icon = Icon::default()
        .path("reddb/icons/loader.svg")
        .with_size(size)
        .text_color(color);
    if a.motion() == crate::MotionLevel::Calm {
        icon.into_any_element()
    } else {
        icon.with_animation(
            "loader-spin",
            Animation::new(std::time::Duration::from_secs(1)).repeat(),
            |icon, delta| icon.transform(Transformation::rotate(percentage(delta))),
        )
        .into_any_element()
    }
}

/// The web's `--reddb-duration-slow` (400ms) beats, scaled by the Density tempo.
fn beat_cycle(a: &Appearance, beats: f32) -> std::time::Duration {
    std::time::Duration::from_secs_f32(0.4 * beats * a.motion_tempo())
}

/// `dots` and `bars`: the same keyframes as `reddb-loader-dot` and
/// `reddb-loader-bar`, each beat offset by its index so the row ripples.
fn beats(
    a: &Appearance,
    variant: LoadingIndicatorVariant,
    size: gpui::Pixels,
    color: gpui::Hsla,
) -> gpui::AnyElement {
    let dots = variant == LoadingIndicatorVariant::Dots;
    let (count, cycle, offset) = if dots { (3, 3., 0.4 / 3.) } else { (4, 2.5, 0.3 / 2.5) };
    let still = a.motion() == crate::MotionLevel::Calm;
    let row = div().size(size).flex_shrink_0().flex().items_center().justify_between();
    let row = if dots { row } else { row.py(size * 0.08) };
    row.children((0..count).map(|index| {
        let beat = if dots {
            div().size(size * 0.26).rounded_full().bg(color)
        } else {
            div().w(size * 0.16).rounded_full().bg(color)
        };
        let shift = index as f32 * offset;
        let pose = move |el: gpui::Div, phase: f32| -> gpui::Div {
            // A cosine beat from 0 (rest) to 1 (peak) and back.
            let lift = (1. - (std::f32::consts::TAU * phase).cos()) / 2.;
            if dots {
                el.relative().top(size * (-0.12 * lift)).opacity(0.45 + 0.55 * lift)
            } else {
                el.h(relative(0.3 + 0.7 * lift))
            }
        };
        if still {
            return pose(beat, 0.).into_any_element();
        }
        beat.with_animation(
            ("loader-beat", index as usize),
            Animation::new(beat_cycle(a, cycle)).repeat(),
            move |el, delta| pose(el, (delta + 1. - shift).fract()),
        )
        .into_any_element()
    }))
    .into_any_element()
}

/// `orbit`: a dot circling the track once every 1.2s.
fn orbit(a: &Appearance, size: gpui::Pixels, color: gpui::Hsla) -> gpui::AnyElement {
    let radius = size * (9. / 24.);
    let dot = size * 0.25;
    let place = move |el: gpui::Div, turn: f32| -> gpui::Div {
        let angle = std::f32::consts::TAU * turn - std::f32::consts::FRAC_PI_2;
        el.absolute()
            .left(size / 2. + radius * angle.cos() - dot / 2.)
            .top(size / 2. + radius * angle.sin() - dot / 2.)
    };
    let head = div().size(dot).rounded_full().bg(color);
    let head = if a.motion() == crate::MotionLevel::Calm {
        place(head, 0.).into_any_element()
    } else {
        head.with_animation(
            "loader-orbit",
            Animation::new(beat_cycle(a, 3.)).repeat(),
            move |el, delta| place(el, delta),
        )
        .into_any_element()
    };
    div()
        .relative()
        .size(size)
        .flex_shrink_0()
        .child(
            div()
                .absolute()
                .left(size * (1.5 / 24.))
                .top(size * (1.5 / 24.))
                .size(radius * 2. + size * (3. / 24.))
                .rounded_full()
                .border_2()
                .border_color(color.opacity(0.25)),
        )
        .child(head)
        .into_any_element()
}

/// Where the `field` loop is at `phase` (0..1), as the web `reddb-field-*`
/// keyframes: the outline's opacity, how far up the red has filled, and the
/// fill's opacity. Both ends are empty, so the loop has no seam.
#[derive(Clone, Copy, Debug, PartialEq)]
struct FieldPose {
    outline: f32,
    fill: f32,
    fill_opacity: f32,
}

fn field_pose(phase: f32) -> FieldPose {
    let ramp = |from: f32, to: f32| ((phase - from) / (to - from)).clamp(0., 1.);
    // The outline arrives while it draws on the web, holds, then gives way to the red.
    let outline = ramp(0., 0.3) * (1. - ramp(0.52, 0.6));
    // The red pours in from the bottom on an ease-out, holds, then lets go.
    let pour = 1. - (1. - ramp(0.36, 0.58)).powi(3);
    FieldPose { outline, fill: pour, fill_opacity: 1. - ramp(0.85, 1.) }
}

/// `field`: the RedDB field, the symbol's silhouette without the R. Outlined
/// in the muted ink it is a file that could be RedDB but is not yet; it fills
/// with the brand red from the bottom, which means RedDB, holds, and lets go,
/// on the web's cycle. The R is the mark and is never drawn or animated here
/// (brand TRADEMARK.md and ADR 0008). Calm holds the filled field.
fn field(a: &Appearance, size: gpui::Pixels, fill: gpui::Hsla, ink: gpui::Hsla) -> gpui::AnyElement {
    let shape = |path: &'static str, color: gpui::Hsla| {
        div().size(size).flex_shrink_0().child(Icon::default().path(path).with_size(size).text_color(color))
    };
    let frame = div().relative().size(size).flex_shrink_0();
    if a.motion() == crate::MotionLevel::Calm {
        return frame.child(shape("reddb/icons/reddb-field.svg", fill)).into_any_element();
    }
    let cycle = beat_cycle(a, 6.);
    let outline = div()
        .absolute()
        .inset_0()
        .child(shape("reddb/icons/reddb-field-outline.svg", ink))
        .with_animation("loader-field-outline", Animation::new(cycle).repeat(), |el, phase| {
            el.opacity(field_pose(phase).outline)
        });
    // A bottom-anchored window rises over the still field, so the red fills it.
    let pour = div()
        .absolute()
        .left_0()
        .bottom_0()
        .w(size)
        .overflow_hidden()
        .flex()
        .flex_col()
        .justify_end()
        .child(shape("reddb/icons/reddb-field.svg", fill))
        .with_animation("loader-field-fill", Animation::new(cycle).repeat(), move |el, phase| {
            let pose = field_pose(phase);
            el.h(size * pose.fill).opacity(pose.fill_opacity)
        });
    frame.child(pour).child(outline).into_any_element()
}

impl RenderOnce for LoadingIndicator {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let appearance = &self.appearance.for_app(cx);
        let tokens = &appearance.system.tokens;
        let (index, role) = match self.size {
            LoadingIndicatorSize::Small => (0, TextRole::Caption),
            LoadingIndicatorSize::Medium => (1, appearance.label_role()),
            LoadingIndicatorSize::Large => (2, TextRole::Body),
        };
        let GlyphSpacing { size, gap } = appearance.paired_glyphs()[index];
        let glyph_size = if self.label_hidden {
            tokens.loading_icons(appearance.density())[index]
        } else {
            size
        };
        let palette = appearance.palette();
        let color = tokens
            .measure_colors(appearance.scheme())
            .primary_text
            .unwrap_or(palette.primary);
        div()
            .id(self.id)
            .test_support()
            .role(Role::Status)
            .aria_label(self.label.clone())
            .flex()
            .flex_shrink_0()
            .items_center()
            .gap(px(gap))
            .font_family(appearance.sans_family())
            .type_role_tight(appearance, role)
            .font_weight(FontWeight::NORMAL)
            .text_color(palette.muted.gpui())
            .child(match self.variant {
                LoadingIndicatorVariant::Spinner => spinner(appearance, px(glyph_size), color.gpui()),
                LoadingIndicatorVariant::Orbit => orbit(appearance, px(glyph_size), color.gpui()),
                LoadingIndicatorVariant::Field => {
                    field(appearance, px(glyph_size), palette.primary.gpui(), palette.muted.gpui())
                }
                variant => beats(appearance, variant, px(glyph_size), color.gpui()),
            })
            .children((!self.label_hidden).then_some(self.label))
    }
}

#[cfg(test)]
mod tests {
    use super::field_pose;

    #[test]
    fn the_field_loop_starts_and_ends_empty_and_rests_filled() {
        let start = field_pose(0.);
        assert_eq!((start.outline, start.fill), (0., 0.));
        assert_eq!(field_pose(1.).fill_opacity, 0.);
        // The web's calm pose, 60% of the cycle: the red has filled and the outline is gone.
        let rest = field_pose(0.6);
        assert_eq!((rest.outline, rest.fill, rest.fill_opacity), (0., 1., 1.));
    }
}
