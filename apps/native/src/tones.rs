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
    /// Header band of a table, the DS `sunken` surface.
    pub sunken: Hsla,
    pub control: Hsla,
    pub border: Hsla,
    pub ink: Hsla,
    pub muted: Hsla,
    pub faint: Hsla,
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
            sunken: palette.sunken.gpui(),
            control: palette.selected.gpui(),
            border: palette.border.gpui(),
            ink: palette.ink.gpui(),
            muted,
            faint: muted.opacity(0.72),
            sp: appearance.spatial(),
            caption: appearance.text_size(TextRole::Caption),
        }
    }

    /// Height of a standard control at the current density.
    pub fn control_height(self) -> Pixels {
        px(self.sp.control_height_md)
    }

    /// Height of every pane header (sidebar, request, response): one standard
    /// control plus the small inset above and below, so the three headers align.
    pub fn pane_header(self) -> Pixels {
        px(self.sp.control_height_md + 2. * self.sp.inset_sm)
    }

    /// Height of a table row or a strip holding controls: the DS `row-md` role.
    /// Borders are inside it, so the pitch is exactly this value.
    pub fn row(self) -> Pixels {
        px(self.sp.row_md)
    }

    /// Width of a narrow column that holds one small control.
    pub fn slot(self) -> Pixels {
        px(self.sp.target_min)
    }
}

/// The DS series colour for an HTTP method tag; `None` keeps the neutral badge.
pub fn method_series(method: &str) -> Option<SeriesRole> {
    Some(match method {
        "GET" => SeriesRole::Three,
        "POST" => SeriesRole::Two,
        "PUT" => SeriesRole::One,
        "PATCH" => SeriesRole::Four,
        "DELETE" => SeriesRole::Highlight,
        "HEAD" => SeriesRole::Five,
        "OPTIONS" => SeriesRole::Six,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::method_series;

    #[test]
    fn standard_methods_get_distinct_series_and_others_stay_neutral() {
        let methods = ["GET", "POST", "PUT", "PATCH", "DELETE", "HEAD", "OPTIONS"];
        let series: Vec<_> = methods
            .iter()
            .map(|method| method_series(method).expect("standard method"))
            .collect();
        for (index, role) in series.iter().enumerate() {
            assert!(
                !series[..index].contains(role),
                "{} reuses a colour",
                methods[index]
            );
        }
        assert!(method_series("PROPFIND").is_none());
    }
}
