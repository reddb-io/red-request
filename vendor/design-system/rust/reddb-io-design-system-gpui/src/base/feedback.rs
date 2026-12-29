use super::Tone;
use crate::{Appearance, SeriesRole, TextRole, specs::alert as alert_spec, specs::badge as badge_spec, tokens::FeedbackColors, TypeRole as _};
use gpui::{
    App, ElementId, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _,
    TestSupportExt as _, Window, div, prelude::FluentBuilder as _,
    px, transparent_black,
};
use gpui_kit as gpui;

pub(crate) fn colors(appearance: &Appearance, tone: Tone) -> FeedbackColors {
    let palette = appearance.palette();
    let measurements = appearance.system.tokens.measure_colors(appearance.scheme());
    let neutral = FeedbackColors {
        fill: None,
        fill_active: None,
        on_fill: None,
        foreground: palette.ink,
        surface: measurements.muted_surface,
        border: measurements.muted_surface,
    };
    if let Some(feedback) = &palette.feedback {
        return match tone {
            Tone::Neutral => neutral,
            Tone::Info => feedback.info,
            Tone::Success => feedback.success,
            Tone::Warning => feedback.warning,
            Tone::Danger => feedback.danger,
        };
    }
    // Custom token documents from before feedback projection still load.
    let (foreground, surface) = match tone {
        Tone::Neutral => return neutral,
        Tone::Info => (measurements.info, palette.canvas),
        Tone::Success => (palette.success, palette.success_surface),
        Tone::Warning => (measurements.warning, palette.canvas),
        Tone::Danger => (palette.danger, palette.danger_surface),
    };
    FeedbackColors {
        fill: None,
        fill_active: None,
        on_fill: None,
        foreground,
        surface,
        border: palette.border,
    }
}

/// An Alert's size, relative to Density: `Xs`, `Sm`, `Md` (default), `Lg` or `Xl`.
/// The shared Spec owns each size's inset and type role.
pub type AlertSize = alert_spec::Size;

/// A styled feedback message. Danger is an alert; other tones are status updates.
#[derive(IntoElement)]
pub struct Alert {
    appearance: Appearance,
    id: ElementId,
    message: SharedString,
    title: Option<SharedString>,
    tone: Tone,
    size: AlertSize,
    action: Option<gpui::AnyElement>,
    inline: bool,
}

impl Alert {
    /// Creates a neutral message whose visible text also names it for assistive technology.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        message: impl Into<SharedString>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            message: message.into(),
            title: None,
            tone: Tone::Neutral,
            size: AlertSize::Md,
            action: None,
            inline: false,
        }
    }

    /// A control under the message, such as a retry.
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
        self
    }

    /// Sets the control after the message, on its line while both fit.
    pub(crate) fn inline(mut self) -> Self {
        self.inline = true;
        self
    }

    /// Sets the size: the inset and type role, each relative to Density.
    pub fn size(mut self, size: AlertSize) -> Self {
        self.size = size;
        self
    }

    /// Adds a visible heading and uses the message as its accessible description.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Sets the semantic tone and its announcement role.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
}

impl RenderOnce for Alert {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // A hint inside reads this surface's plane.
        let plane = crate::Plane::Tinted;
        crate::on_plane(plane, self.render_on_plane(window, cx))
    }
}

impl Alert {
    fn render_on_plane(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let appearance = &self.appearance;
        let colors = colors(appearance, self.tone);
        let border = if matches!(self.tone, Tone::Neutral) {
            transparent_black()
        } else {
            colors.border.gpui()
        };
        // The Spec owns the radius, the edge and the size's inset and type
        // role, the same as the web recipe; the tone colours them.
        let slots = alert_spec::resolve(alert_spec::Props { size: self.size });
        slots
            .root
            .apply(div(), appearance)
            .font_family(appearance.sans_family())
            .id(self.id)
            .test_support()
            .role(if matches!(self.tone, Tone::Danger) {
                Role::Alert
            } else {
                Role::Status
            })
            .aria_label(self.title.clone().unwrap_or_else(|| self.message.clone()))
            .flex()
            .flex_col()
            .gap(appearance.spatial().gap_sm())
            .border_color(border)
            .bg(colors.surface.gpui())
            .text_color(colors.foreground.gpui())
            .when_some(self.title, |root, title| {
                root.aria_description(self.message.clone())
                    .child(div().font_weight(FontWeight::MEDIUM).child(title))
            })
            .map(|root| {
                let action = self.action.map(|action| div().flex().flex_none().child(action));
                if self.inline {
                    // A space apart, as text sets them.
                    let line = div().flex().flex_wrap().items_center().gap_x(px(4.)).gap_y(appearance.spatial().gap_sm());
                    root.child(line.child(div().min_w_0().child(self.message)).children(action))
                } else {
                    root.child(self.message).children(action)
                }
            })
    }
}

/// The alpha of a tinted series Badge's surface.
const SERIES_TINT: f32 = 0.15;
/// WCAG 2 contrast for small text, the size a Badge label is drawn at.
const TEXT_CONTRAST: f32 = 4.5;

/// `a` moved toward `b` by `t`, in sRGB, opaque.
fn mix(a: gpui::Hsla, b: gpui::Hsla, t: f32) -> gpui::Hsla {
    let (a, b): (gpui::Rgba, gpui::Rgba) = (a.into(), b.into());
    gpui::Rgba { r: a.r + (b.r - a.r) * t, g: a.g + (b.g - a.g) * t, b: a.b + (b.b - a.b) * t, a: 1. }.into()
}

fn luminance(c: gpui::Hsla) -> f32 {
    let c: gpui::Rgba = c.into();
    let f = |v: f32| if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) };
    0.2126 * f(c.r) + 0.7152 * f(c.g) + 0.0722 * f(c.b)
}

/// WCAG 2 contrast ratio between two opaque colours.
pub(crate) fn contrast(a: gpui::Hsla, b: gpui::Hsla) -> f32 {
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// `hue` as text on `ground`: itself when it reads, else the first tenth-step toward `ink` that does.
pub(crate) fn readable(hue: gpui::Hsla, ink: gpui::Hsla, ground: gpui::Hsla) -> gpui::Hsla {
    (0..=10)
        .map(|step| mix(hue, ink, step as f32 / 10.))
        .find(|candidate| contrast(*candidate, ground) >= TEXT_CONTRAST)
        .unwrap_or(ink)
}

/// The ground, the ink and the edge of a tone at one emphasis, as the web Badge and Pill draw it.
pub(crate) fn toned(appearance: &Appearance, tone: Tone, variant: BadgeVariant) -> (gpui::Hsla, gpui::Hsla, gpui::Hsla) {
    let palette = appearance.palette();
    let colors = colors(appearance, tone);
    let (ink, clear) = (colors.foreground.gpui(), transparent_black());
    match variant {
        BadgeVariant::Tinted => (colors.surface.gpui(), ink, clear),
        BadgeVariant::Filled => {
            let on_fill = match (&palette.feedback, tone) {
                (Some(feedback), Tone::Info | Tone::Success | Tone::Warning | Tone::Danger) => feedback.on_fill,
                _ => palette.canvas,
            };
            (ink, on_fill.gpui(), clear)
        }
        BadgeVariant::Outline => (clear, ink, colors.border.gpui()),
        // The quiet fill every `Neutral` badge shares, whatever its tone.
        BadgeVariant::Neutral => (self::colors(appearance, Tone::Neutral).surface.gpui(), ink, clear),
        BadgeVariant::Text => (clear, ink, clear),
    }
}

/// Grows a chip's box to `scale` around its label. GPUI cannot scale a subtree, so the box takes
/// the same outset on every side, its padding what a negative margin gives back: the label and
/// the row around the chip stay where they are.
pub(crate) fn swelled(chip: super::parts::Block, slot: &crate::specs::SpecSlot, appearance: &Appearance, scale: f32) -> super::parts::Block {
    let fixed = slot.resolve_height(appearance);
    let height = fixed.or_else(|| slot.resolve_min_height(appearance)).unwrap_or(px(20.));
    let out = height * ((scale - 1.) / 2.);
    chip.px((slot.resolve_padding_x(appearance) + out).max(px(0.)))
        .py((slot.resolve_padding_y(appearance) + out).max(px(0.)))
        .mx(-out)
        .my(-out)
        .when_some(fixed, |chip, height| chip.h(height + out * 2.))
}

/// What a chip says, as the key its jump answers.
pub(crate) fn label_key(label: &SharedString) -> u64 {
    use std::hash::{Hash as _, Hasher as _};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    label.hash(&mut hasher);
    hasher.finish()
}

/// The emphasis of a Badge, independent of its semantic tone.
#[derive(Clone, Copy, Default)]
pub enum BadgeVariant {
    /// Tone ink on a tinted surface.
    #[default]
    Tinted,
    /// Inverse text on the tone's fill.
    Filled,
    /// Tone ink and border on the containing surface.
    Outline,
    /// Tone ink on the muted surface, so a row of statuses shares one quiet fill.
    Neutral,
    /// Tone ink alone: no fill, edge or inline inset.
    Text,
}

/// A Badge's size, relative to Density: `Sm` is the everyday chip, `Xs` a
/// dense inline tag (an HTTP method in a request list), `Md` and `Lg` sit
/// beside controls of the same size. The shared Spec owns their geometry.
pub type BadgeSize = badge_spec::Size;

/// A compact, non-interactive text chip with RedDB feedback roles.
#[derive(IntoElement)]
pub struct Badge {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    tone: Tone,
    variant: Option<BadgeVariant>,
    size: BadgeSize,
    series: Option<SeriesRole>,
    mono: bool,
    round: Option<gpui_kit::Pixels>,
    said: Option<SharedString>,
}

impl Badge {
    /// Creates a neutral, tinted badge with a visible and accessible label.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            tone: Tone::Neutral,
            variant: None,
            size: BadgeSize::TwoXs,
            series: None,
            mono: false,
            round: None,
            said: None,
        }
    }

    /// What assistive technology hears in place of the label, such as a count in full.
    pub(crate) fn announced(mut self, said: impl Into<SharedString>) -> Self {
        self.said = Some(said.into());
        self
    }

    /// A count beside a glyph: a disc `side` across that widens only for longer text.
    pub(crate) fn round(mut self, side: gpui_kit::Pixels) -> Self {
        self.round = Some(side);
        self
    }

    /// Sets the size, `ThreeXs` to `TwoXl`, each the matching control height; `TwoXs`
    /// (default) is the compact chip.
    pub fn size(mut self, size: BadgeSize) -> Self {
        self.size = size;
        self
    }

    /// Sets the label in the code family, for a token such as an HTTP method.
    pub fn mono(mut self, mono: bool) -> Self {
        self.mono = mono;
        self
    }

    /// Draws the badge in a categorical series colour instead of its tone's,
    /// for a badge that names a kind (an HTTP method) rather than a status.
    pub fn series(mut self, series: SeriesRole) -> Self {
        self.series = Some(series);
        self
    }

    /// Sets what the message means.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// Sets how strongly the badge is drawn.
    pub fn variant(mut self, variant: BadgeVariant) -> Self {
        self.variant = Some(variant);
        self
    }
}

impl RenderOnce for Badge {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // Flourish: a label that changed after the Badge was drawn pops its
        // box at expressive and playful, as the web's `jump`; the label itself
        // stays put. Under reduced motion the level is calm and nothing jumps.
        let jump = super::motion::jump(
            &self.appearance.for_app(cx),
            ElementId::from((self.id.clone(), "badge")),
            label_key(&self.label),
            window,
            cx,
        );
        let appearance = &self.appearance;
        let palette = appearance.palette();
        // Quiet by default at Tiny in the Application Theme: a toned or series
        // badge keeps its ink on the shared muted fill (a method tag reads as a
        // pill, not as bare colour), a neutral one is its ink alone.
        let quiet = appearance.quiet_defaults();
        let variant = self.variant.unwrap_or(match (quiet, self.tone, self.series) {
            (false, _, _) => BadgeVariant::Tinted,
            (true, Tone::Neutral, None) => BadgeVariant::Text,
            (true, _, _) => BadgeVariant::Neutral,
        });
        // A small mono badge in a quiet region is a tag: the tag role, the
        // Brand mono at 500 and 10px at Tiny, as the web's `tag`.
        let tag = quiet
            && self.mono
            && matches!(self.size, BadgeSize::ThreeXs | BadgeSize::TwoXs | BadgeSize::Xs);
        // The quiet fill every `Neutral` badge shares, whatever its tone.
        let muted = colors(appearance, Tone::Neutral).surface.gpui();
        let transparent = transparent_black();
        let (surface, ink, border) = match (self.series, variant) {
            (Some(series), variant) => {
                let hue = appearance.series_color(series).gpui();
                let canvas = palette.canvas.gpui();
                let ink = palette.ink.gpui();
                // Series hues are drawn for >=3:1 marks, not text. The Theme's
                // series text holds 4.5:1 on the tint, and the web draws every
                // emphasis that sets series-coloured copy on a quiet ground
                // (tinted, neutral, text) in it; an older export steps the hue
                // toward the ink on that ground instead.
                let series_text = |ground| {
                    appearance
                        .series_text_color(series)
                        .map_or_else(|| readable(hue, ink, ground), |text| text.gpui())
                };
                match variant {
                    BadgeVariant::Tinted => {
                        let mut tint = hue;
                        tint.a *= SERIES_TINT;
                        (tint, series_text(mix(canvas, hue, SERIES_TINT)), transparent)
                    }
                    BadgeVariant::Filled => (hue, palette.canvas.gpui(), transparent),
                    BadgeVariant::Outline => (transparent, readable(hue, ink, canvas), hue),
                    BadgeVariant::Neutral => (muted, series_text(muted), transparent),
                    BadgeVariant::Text => (transparent, series_text(canvas), transparent),
                }
            }
            (None, variant) => toned(appearance, self.tone, variant),
        };
        // The Spec owns the row, the edge, the radius, the type role and every
        // size's height and inline padding, the same as the web recipe.
        let slots = badge_spec::resolve(badge_spec::Props {
            size: self.size,
            variant: match variant {
                BadgeVariant::Tinted => badge_spec::Variant::Tinted,
                BadgeVariant::Filled => badge_spec::Variant::Filled,
                BadgeVariant::Outline => badge_spec::Variant::Outline,
                BadgeVariant::Neutral => badge_spec::Variant::Neutral,
                BadgeVariant::Text => badge_spec::Variant::Text,
            },
        });
        let role = match self.size {
            BadgeSize::Md | BadgeSize::Lg | BadgeSize::Xl | BadgeSize::TwoXl => appearance.label_role(),
            BadgeSize::ThreeXs | BadgeSize::TwoXs | BadgeSize::Xs | BadgeSize::Sm => TextRole::Caption,
        };
        let badge = slots
            .root
            .apply(div(), appearance)
            .id(self.id)
            .test_support()
            .role(Role::Label)
            .aria_label(self.said.unwrap_or_else(|| self.label.clone()))
            .flex_none()
            // A tag is a pill, as the web's `tag`.
            .when(tag, |badge| badge.rounded_full())
            .border_color(border)
            .bg(surface)
            .text_color(ink)
            .font_family(if self.mono { appearance.mono_family() } else { appearance.sans_family() })
            .type_role_tight(appearance, role)
            .font_weight(FontWeight::MEDIUM)
            .whitespace_nowrap();
        let badge = if tag { badge.type_role_tight(appearance, TextRole::Tag) } else { badge };
        let badge = badge.when_some(jump, |badge, scale| swelled(badge, &slots.root, appearance, scale));
        let badge = badge.when_some(self.round, |badge, side| {
            badge.h(side).min_h(side).min_w(side).p_0().justify_center().rounded_full().font_features(crate::tabular_figures())
        });
        badge.child(self.label)
    }
}

#[cfg(test)]
mod tests {
    use super::{SERIES_TINT, TEXT_CONTRAST, contrast, mix, readable};
    use crate::{Scheme, SeriesRole, design_system::DesignSystemBundle};

    /// A `text` badge has no inline inset and no edge at any size, so its first
    /// glyph starts where its neighbours' text does, as the web's.
    #[test]
    fn a_text_badge_has_no_inset_and_no_edge() {
        use crate::specs::{SpecBorder, SpecPadding, badge as badge_spec};
        for size in [badge_spec::Size::ThreeXs, badge_spec::Size::TwoXs, badge_spec::Size::Sm, badge_spec::Size::Md, badge_spec::Size::TwoXl] {
            let slots = badge_spec::resolve(badge_spec::Props { size, variant: badge_spec::Variant::Text });
            assert_eq!(slots.root.padding_x, Some(SpecPadding::None), "{size:?}");
            assert_eq!(slots.root.border, Some(SpecBorder::None), "{size:?}");
        }
    }

    #[test]
    fn tinted_and_outline_series_labels_read_for_every_role_in_both_schemes() {
        let bundle = DesignSystemBundle::bundled();
        let tokens = &bundle.primary.tokens;
        for scheme in [Scheme::Light, Scheme::Dark] {
            let palette = tokens.palette(scheme);
            let (canvas, ink) = (palette.canvas.gpui(), palette.ink.gpui());
            for role in [
                SeriesRole::One,
                SeriesRole::Two,
                SeriesRole::Three,
                SeriesRole::Four,
                SeriesRole::Five,
                SeriesRole::Six,
                SeriesRole::Highlight,
            ] {
                let hue = tokens.series_color(scheme, role).gpui();
                let tint = mix(canvas, hue, SERIES_TINT);
                let label = tokens
                    .series_text_color(scheme, role)
                    .map_or_else(|| readable(hue, ink, tint), |text| text.gpui());
                let tinted = contrast(label, tint);
                let outline = contrast(readable(hue, ink, canvas), canvas);
                assert!(tinted >= TEXT_CONTRAST, "{scheme:?} {role:?} tinted {tinted:.2}");
                assert!(outline >= TEXT_CONTRAST, "{scheme:?} {role:?} outline {outline:.2}");
                // A `Text` badge (a method tag in a sidebar) sets the series copy on
                // whatever pane holds it, not only the canvas: the DELETE tag on
                // the Highlight measured 4.31:1 on a raised pane before the
                // Theme's `series-highlight-text`.
                if let Some(text) = tokens.series_text_color(scheme, role) {
                    for (ground, colour) in [("canvas", palette.canvas), ("raised", palette.raised), ("sunken", palette.sunken)] {
                        let bare = contrast(text.gpui(), colour.gpui());
                        assert!(bare >= TEXT_CONTRAST, "{scheme:?} {role:?} text on {ground} {bare:.2}");
                    }
                }
            }
        }
    }
}
