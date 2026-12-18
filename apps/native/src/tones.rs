use reddb_design_system_gpui::gpui::Hsla;
use reddb_design_system_gpui::{Appearance, SeriesRole};

/// Semantic colours for the workspace, read from the active RedDB design-system palette.
///
/// Copy it by value into render closures. Nothing in the app hardcodes a colour, so
/// the dark and light schemes and later palette releases apply everywhere.
#[derive(Clone, Copy)]
pub struct Tones {
    pub canvas: Hsla,
    pub pane: Hsla,
    pub control: Hsla,
    pub border: Hsla,
    pub ink: Hsla,
    pub muted: Hsla,
    pub faint: Hsla,
    pub brand: Hsla,
    pub positive: Hsla,
    pub caution: Hsla,
    pub info: Hsla,
    pub danger: Hsla,
}

impl Tones {
    pub fn new(appearance: &Appearance) -> Self {
        let palette = appearance.palette();
        let muted = palette.muted.gpui();
        Self {
            canvas: palette.canvas.gpui(),
            pane: palette.raised.gpui(),
            control: palette.selected.gpui(),
            border: palette.border.gpui(),
            ink: palette.ink.gpui(),
            muted,
            faint: muted.opacity(0.72),
            brand: palette.primary.gpui(),
            positive: palette.success.gpui(),
            caution: appearance.series_color(SeriesRole::Two).gpui(),
            info: appearance.series_color(SeriesRole::One).gpui(),
            danger: palette.danger.gpui(),
        }
    }

    /// Colour for an HTTP method badge.
    pub fn method(self, method: &str) -> Hsla {
        match method {
            "GET" => self.positive,
            "POST" => self.caution,
            "PUT" | "PATCH" => self.info,
            "DELETE" => self.danger,
            _ => self.muted,
        }
    }
}

#[cfg(test)]
impl Tones {
    /// Neutral colours for tests that never paint.
    pub fn plain() -> Self {
        let black = reddb_design_system_gpui::gpui::black();
        Self {
            canvas: black,
            pane: black,
            control: black,
            border: black,
            ink: black,
            muted: black,
            faint: black,
            brand: black,
            positive: black,
            caution: black,
            info: black,
            danger: black,
        }
    }
}
