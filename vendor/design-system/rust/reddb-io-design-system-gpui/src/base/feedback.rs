use super::Tone;
use crate::{Appearance, SeriesRole, TextRole, specs::alert as alert_spec, specs::badge as badge_spec, tokens::FeedbackColors, TypeRole as _};
use gpui::{
    App, ElementId, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _,
    TestSupportExt as _, Window, div, prelude::FluentBuilder as _,
    transparent_black,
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

/// An Alert's size, relative to Density: `Xs`, `Sm`, `Md` (default) or `Lg`.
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
        }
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
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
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
            .child(self.message)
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
fn readable(hue: gpui::Hsla, ink: gpui::Hsla, ground: gpui::Hsla) -> gpui::Hsla {
    (0..=10)
        .map(|step| mix(hue, ink, step as f32 / 10.))
        .find(|candidate| contrast(*candidate, ground) >= TEXT_CONTRAST)
        .unwrap_or(ink)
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
    variant: BadgeVariant,
    size: BadgeSize,
    series: Option<SeriesRole>,
    mono: bool,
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
            variant: BadgeVariant::Tinted,
            size: BadgeSize::Sm,
            series: None,
            mono: false,
        }
    }

    /// Sets the size: `Xs`, `Sm` (default), `Md` or `Lg`.
    pub fn size(mut self, size: BadgeSize) -> Self {
        self.size = size;
        self
    }

    /// Draws the badge in a categorical series colour instead of its tone's,
    /// for a badge that names a kind (an HTTP method) rather than a status.
    /// Sets the label in the code family, for a token such as an HTTP method.
    pub fn mono(mut self, mono: bool) -> Self {
        self.mono = mono;
        self
    }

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
        self.variant = variant;
        self
    }
}

impl RenderOnce for Badge {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let appearance = &self.appearance;
        let palette = appearance.palette();
        // The quiet fill every `Neutral` badge shares, whatever its tone.
        let muted = colors(appearance, Tone::Neutral).surface.gpui();
        let colors = colors(appearance, self.tone);
        let foreground = colors.foreground.gpui();
        let transparent = transparent_black();
        let (surface, ink, border) = match (self.series, self.variant) {
            (Some(series), variant) => {
                let hue = appearance.series_color(series).gpui();
                let canvas = palette.canvas.gpui();
                let ink = palette.ink.gpui();
                match variant {
                    BadgeVariant::Tinted => {
                        let mut tint = hue;
                        tint.a *= SERIES_TINT;
                        // Series hues are drawn for >=3:1 marks, not text: the
                        // label steps toward the ink until it reads on the tint.
                        let ground = mix(canvas, hue, SERIES_TINT);
                        (tint, readable(hue, ink, ground), transparent)
                    }
                    BadgeVariant::Filled => (hue, palette.canvas.gpui(), transparent),
                    BadgeVariant::Outline => (transparent, readable(hue, ink, canvas), hue),
                    BadgeVariant::Neutral => (muted, readable(hue, ink, muted), transparent),
                    BadgeVariant::Text => (transparent, readable(hue, ink, canvas), transparent),
                }
            }
            (None, BadgeVariant::Tinted) => (colors.surface.gpui(), foreground, transparent),
            (None, BadgeVariant::Filled) => {
                let on_fill = if matches!(self.tone, Tone::Neutral) {
                    palette.canvas
                } else {
                    palette
                        .feedback
                        .as_ref()
                        .map_or(palette.canvas, |feedback| feedback.on_fill)
                };
                (foreground, on_fill.gpui(), transparent)
            }
            (None, BadgeVariant::Outline) => (transparent, foreground, colors.border.gpui()),
            (None, BadgeVariant::Neutral) => (muted, foreground, transparent),
            (None, BadgeVariant::Text) => (transparent, foreground, transparent),
        };
        // The Spec owns the row, the edge, the radius, the type role and every
        // size's height and inline padding, the same as the web recipe.
        let slots = badge_spec::resolve(badge_spec::Props {
            size: self.size,
            variant: match self.variant {
                BadgeVariant::Tinted => badge_spec::Variant::Tinted,
                BadgeVariant::Filled => badge_spec::Variant::Filled,
                BadgeVariant::Outline => badge_spec::Variant::Outline,
                BadgeVariant::Neutral => badge_spec::Variant::Neutral,
                BadgeVariant::Text => badge_spec::Variant::Text,
            },
        });
        let role = match self.size {
            BadgeSize::Md | BadgeSize::Lg => appearance.label_role(),
            BadgeSize::Sm | BadgeSize::Xs => TextRole::Caption,
        };
        slots
            .root
            .apply(div(), appearance)
            .id(self.id)
            .test_support()
            .role(Role::Label)
            .aria_label(self.label.clone())
            .flex_none()
            .border_color(border)
            .bg(surface)
            .text_color(ink)
            .font_family(if self.mono { appearance.mono_family() } else { appearance.sans_family() })
            .type_role_tight(appearance, role)
            .font_weight(FontWeight::MEDIUM)
            .whitespace_nowrap()
            .child(self.label)
    }
}

#[cfg(test)]
mod tests {
    use super::{SERIES_TINT, TEXT_CONTRAST, contrast, mix, readable};
    use crate::{Scheme, SeriesRole, design_system::DesignSystemBundle};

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
                let tinted = contrast(readable(hue, ink, tint), tint);
                let outline = contrast(readable(hue, ink, canvas), canvas);
                assert!(tinted >= TEXT_CONTRAST, "{scheme:?} {role:?} tinted {tinted:.2}");
                assert!(outline >= TEXT_CONTRAST, "{scheme:?} {role:?} outline {outline:.2}");
            }
        }
    }
}
