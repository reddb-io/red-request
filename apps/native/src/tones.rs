use reddb_design_system_gpui::gpui::{Hsla, Pixels, px};
use reddb_design_system_gpui::{Appearance, SeriesRole, SpatialRoles, TextRole};

/// Design-system values for the workspace, read from the active `Appearance`.
///
/// Holds the palette colours, the spatial roles and the caption size of the current
/// density, so views never hardcode a colour, a spacing or a font size. Copy it by
/// value into render closures.
#[derive(Clone, Copy)]
pub struct Tones {
    pub canvas: Hsla,
    pub pane: Hsla,
    pub control: Hsla,
    pub border: Hsla,
    pub ink: Hsla,
    pub muted: Hsla,
    pub faint: Hsla,
    pub positive: Hsla,
    pub caution: Hsla,
    pub info: Hsla,
    pub danger: Hsla,
    /// Spacing, insets, control heights and icon sizes of the current density.
    pub sp: SpatialRoles,
    pub caption: Pixels,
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
            positive: palette.success.gpui(),
            caution: appearance.series_color(SeriesRole::Two).gpui(),
            info: appearance.series_color(SeriesRole::One).gpui(),
            danger: palette.danger.gpui(),
            sp: appearance.spatial(),
            caption: appearance.text_size(TextRole::Caption),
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

    /// Height of a standard control at the current density.
    pub fn control_height(self) -> Pixels {
        px(self.sp.control_height_md)
    }

    /// Width of a narrow column that holds one small control.
    pub fn slot(self) -> Pixels {
        px(self.sp.target_min)
    }
}
