use gpui_kit::{Hsla, Pixels, px, rgba};
use serde::Deserialize;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Scheme {
    Light,
    Dark,
}

impl Scheme {
    pub const ALL: [Self; 2] = [Self::Light, Self::Dark];

    pub fn label(self) -> &'static str {
        match self {
            Self::Light => "Claro",
            Self::Dark => "Escuro",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Density {
    Tiny,
    Compact,
    Comfortable,
    Spacious,
}

impl Density {
    pub const ALL: [Self; 4] = [Self::Tiny, Self::Compact, Self::Comfortable, Self::Spacious];

    pub fn label(self) -> &'static str {
        match self {
            Self::Tiny => "Mínima",
            Self::Compact => "Compacta",
            Self::Comfortable => "Confortável",
            Self::Spacious => "Espaçosa",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::Tiny => "tiny",
            Self::Compact => "compact",
            Self::Comfortable => "comfortable",
            Self::Spacious => "spacious",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Color(u32);

impl Color {
    #[inline]
    pub fn gpui(self) -> Hsla {
        rgba(self.0).into()
    }

    /// The colour let through this much, as the web's `/60` on a class.
    pub(crate) fn alpha(self, share: f32) -> Self {
        let [red, green, blue, alpha] = self.0.to_be_bytes();
        Self(u32::from_be_bytes([red, green, blue, (f32::from(alpha) * share).round() as u8]))
    }

    /// This much of the colour over an opaque one, as CSS's `color-mix(in srgb, …)`.
    pub(crate) fn mix(self, share: f32, under: Color) -> Self {
        let over = self.0.to_be_bytes();
        let under = under.0.to_be_bytes();
        let share = share * f32::from(over[3]) / 255.;
        let mut mixed = [255; 4];
        for channel in 0..3 {
            let (over, under) = (f32::from(over[channel]), f32::from(under[channel]));
            mixed[channel] = (under + (over - under) * share).round() as u8;
        }
        Self(u32::from_be_bytes(mixed))
    }

    pub(crate) fn from_hex(value: &str) -> Option<Self> {
        let hex = value.strip_prefix('#')?;
        if !hex.bytes().all(|character| character.is_ascii_hexdigit()) {
            return None;
        }
        let packed = u32::from_str_radix(hex, 16).ok()?;
        match hex.len() {
            6 => Some(Self((packed << 8) | 255)),
            8 => Some(Self(packed)),
            _ => None,
        }
    }
}

impl<'de> Deserialize<'de> for Color {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Self::from_hex(&value)
            .ok_or_else(|| serde::de::Error::custom("expected #RRGGBB or #RRGGBBAA"))
    }
}

/// A semantic categorical series color from the current Color Scheme.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SeriesRole {
    #[default]
    One,
    Two,
    Three,
    Four,
    Five,
    Six,
    /// Emphasizes a RedDB series in a comparison.
    Highlight,
}

impl SeriesRole {
    /// The six categorical roles in their default order.
    pub const CATEGORICAL: [Self; 6] = [
        Self::One, Self::Two, Self::Three, Self::Four, Self::Five, Self::Six,
    ];
}

#[derive(Clone, Copy, Deserialize)]
pub struct Palette {
    pub canvas: Color,
    pub ink: Color,
    pub muted: Color,
    pub border: Color,
    pub raised: Color,
    pub sunken: Color,
    pub navigation: Color,
    pub hover: Color,
    pub selected: Color,
    pub primary: Color,
    pub(crate) primary_active: Option<Color>,
    pub on_primary: Color,
    pub success: Color,
    pub success_surface: Color,
    pub danger: Color,
    pub danger_surface: Color,
    pub(crate) icon_action: Option<IconActionColors>,
    pub(crate) scrim: Option<Color>,
    pub(crate) feedback: Option<FeedbackPalette>,
    // The text ladder around `ink` and `muted`. An export from before the
    // ladder omits them; the accessors below fall back to the nearest rung.
    pub(crate) ink_strong: Option<Color>,
    pub(crate) ink_secondary: Option<Color>,
    pub(crate) ink_subtle: Option<Color>,
    pub(crate) ink_faint: Option<Color>,
    pub(crate) ink_disabled: Option<Color>,
    // The web's `state-subtle` and `muted` roles. An export from before them omits both;
    // the accessors fall back to the nearest role.
    pub(crate) state_subtle: Option<Color>,
    pub(crate) border_muted: Option<Color>,
    // The web's overlay plane; an export from before it omits it.
    pub(crate) overlay: Option<Color>,
    pub(crate) overlay_border: Option<Color>,
    // RedDB's own red and its hover step, whatever the Theme's primary is.
    pub(crate) brand: Option<Color>,
    pub(crate) brand_hover: Option<Color>,
}

impl Palette {
    /// RedDB's red, the web's `--reddb-color-brand-primary`.
    pub fn brand(&self) -> Color {
        self.brand.unwrap_or(self.primary)
    }

    /// The red a step darker, the web's `--reddb-color-brand-hover`.
    pub fn brand_hover(&self) -> Color {
        self.brand_hover.unwrap_or(self.brand())
    }

    /// Text that must lead (a title): above `ink`.
    pub fn ink_strong(&self) -> Color {
        self.ink_strong.unwrap_or(self.ink)
    }

    /// Supporting copy a step under `ink`, at least 4.5:1 on every surface.
    pub fn ink_secondary(&self) -> Color {
        self.ink_secondary.unwrap_or(self.muted)
    }

    /// A section label or an eyebrow: a step under `muted` that still holds
    /// 4.5:1 on the page, sunken and base surfaces.
    pub fn ink_subtle(&self) -> Color {
        self.ink_subtle.unwrap_or(self.muted)
    }

    /// A gutter or a placeholder: at least 3:1 on the base and raised surfaces.
    pub fn ink_faint(&self) -> Color {
        self.ink_faint.unwrap_or(self.muted)
    }

    /// A disabled label, exempt from contrast (WCAG 1.4.3).
    pub fn ink_disabled(&self) -> Color {
        self.ink_disabled.unwrap_or(self.muted)
    }

    /// The quiet fill under a tag or tile, the web's `bg-state-subtle`: the ink at 5%.
    pub fn state_subtle(&self) -> Color {
        self.state_subtle.unwrap_or(self.hover)
    }

    /// The shared muted edge: the web's `muted` role, the ink at 8%, behind `border-muted`
    /// (an outline Card, a quiet tile, a divider). The web paints `bg-muted` with the same role.
    pub fn border_muted(&self) -> Color {
        self.border_muted.unwrap_or(self.border)
    }

    /// The overlay plane a Dialog or an AlertDialog sits on, the web's
    /// `bg-elevation-overlay-surface`: a step above `raised` in dark, the same as it in light.
    pub fn overlay(&self) -> Color {
        self.overlay.unwrap_or(self.raised)
    }

    /// The overlay plane's edge, the web's `border-elevation-overlay-border`.
    pub fn overlay_border(&self) -> Color {
        self.overlay_border.unwrap_or(self.border)
    }
}

#[derive(Clone, Copy, Deserialize)]
pub(crate) struct IconActionColors {
    pub background: Color,
    pub foreground: Color,
    pub active: Color,
}

#[derive(Clone, Copy, Deserialize)]
pub(crate) struct FeedbackColors {
    pub fill: Option<Color>,
    pub fill_active: Option<Color>,
    pub on_fill: Option<Color>,
    pub foreground: Color,
    pub surface: Color,
    pub border: Color,
}

#[derive(Clone, Copy, Deserialize)]
pub(crate) struct FeedbackPalette {
    pub info: FeedbackColors,
    pub success: FeedbackColors,
    pub warning: FeedbackColors,
    pub danger: FeedbackColors,
    pub on_fill: Color,
}

#[derive(Deserialize)]
pub struct Type {
    pub body: f32,
    pub caption: f32,
    pub code: f32,
    pub heading: f32,
    pub title: f32,
    /// The display role's size. Absent in an export older than the role, where
    /// display reads the title's.
    pub(crate) display: Option<f32>,
    pub radius: f32,
    pub panel_radius: f32,
    pub(crate) label: Option<f32>,
    pub(crate) choice_radius: Option<f32>,
    pub(crate) loading_glyphs: Option<[GlyphSpacing; 3]>,
    pub(crate) line_heights: Option<TypeLineHeights>,
    pub(crate) weights: Option<TypeWeights>,
    /// The family each sans role reads: the role's letter spacing picks a
    /// tracked face of the sans, because GPUI has no letter-spacing. Absent in
    /// an export older than tracking.
    pub(crate) families: Option<TypeFamilies>,
    /// The sans once per letter spacing, for text that tracks apart from its role.
    /// Absent in an export older than them.
    pub(crate) tracked_families: Option<TrackedFamilies>,
}

#[derive(Clone, Deserialize)]
pub(crate) struct TrackedFamilies {
    pub tight: String,
    pub tighter: String,
    pub wide: String,
}

#[derive(Clone, Deserialize)]
pub(crate) struct TypeFamilies {
    pub body: String,
    pub caption: String,
    pub label: String,
    pub heading: String,
    pub title: String,
    /// Absent in an export older than the display role.
    pub display: Option<String>,
    pub eyebrow: String,
}

#[derive(Clone, Copy, Deserialize)]
pub(crate) struct TypeLineHeights {
    pub body: f32,
    pub caption: f32,
    pub code: f32,
    pub heading: f32,
    pub title: f32,
    /// Absent in an export older than the display role.
    pub display: Option<f32>,
    /// Absent in an export older than the label role.
    pub label: Option<f32>,
    /// One line inside a chip, a key or a menu row.
    pub tight: Option<f32>,
}

#[derive(Clone, Copy, Deserialize)]
pub(crate) struct TypeWeights {
    pub body: f32,
    pub caption: f32,
    pub code: f32,
    pub heading: f32,
    pub title: f32,
    pub label: f32,
    /// Absent in an export older than the display role.
    #[serde(default)]
    pub display: Option<f32>,
    /// The DS-local step between medium and bold. Absent in an older export.
    #[serde(default)]
    pub semibold: Option<f32>,
}

#[derive(Clone, Copy, Deserialize)]
pub(crate) struct GlyphSpacing {
    pub size: f32,
    pub gap: f32,
}

#[derive(Clone, Copy, Deserialize)]
pub(crate) struct ChoiceSpacing {
    pub target: f32,
    pub glyph: f32,
    pub gap: f32,
    pub switch_track: f32,
    pub switch_thumb: f32,
}

/// All 23 canonical Density-driven spatial roles,
/// resolved 1:1 with Web CSS (`tokens-ir.json`) in logical pixels.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
pub struct SpatialRoles {
    /// The xs size step: a painted height for tags and dense inline parts, not a pointer target.
    /// A delivery older than the role reads 0 and takes its introduced size.
    #[serde(default)]
    pub control_height_xs: f32,
    /// The 3xs step: an inline tag. Older deliveries read 0 and take the introduced size.
    #[serde(default)]
    pub control_height_3xs: f32,
    /// The 2xs step: a badge or chip.
    #[serde(default)]
    pub control_height_2xs: f32,
    /// The xl step: a pane header or title bar.
    #[serde(default)]
    pub control_height_xl: f32,
    /// The 2xl step.
    #[serde(default)]
    pub control_height_2xl: f32,
    /// Row roles, a row's height by what it holds: a code line, a tree or inspector row,
    /// a header/log/key-value readout, a list or navigation row, a data table row.
    #[serde(default)]
    pub row_code: f32,
    #[serde(default)]
    pub row_2xs: f32,
    #[serde(default)]
    pub row_xs: f32,
    #[serde(default)]
    pub row_sm: f32,
    #[serde(default)]
    pub row_md: f32,
    /// A table row with room for two lines.
    #[serde(default)]
    pub row_lg: f32,
    pub control_height_sm: f32,
    pub control_height_md: f32,
    pub control_height_lg: f32,
    pub gap_sm: f32,
    pub gap_md: f32,
    pub gap_lg: f32,
    pub inset_sm: f32,
    pub inset_md: f32,
    pub inset_lg: f32,
    pub layout_gap_sm: f32,
    pub layout_gap_md: f32,
    pub layout_gap_lg: f32,
    pub section_inset: f32,
    pub section_gap: f32,
    pub icon_size_sm: f32,
    pub icon_size_md: f32,
    pub icon_size_lg: f32,
    /// The rail glyph, one size above a control's.
    pub icon_size_xl: f32,
    pub target_min: f32,
    pub switch_track_height: f32,
    pub switch_thumb_size: f32,
    /// Block padding of a table cell.
    pub table_inset: f32,
    /// Height of a one-line table row.
    pub table_row: f32,
}

impl SpatialRoles {
    #[inline] pub fn control_height_xs(self) -> Pixels { px(self.control_height_xs) }
    #[inline] pub fn control_height_3xs(self) -> Pixels { px(self.control_height_3xs) }
    #[inline] pub fn control_height_2xs(self) -> Pixels { px(self.control_height_2xs) }
    #[inline] pub fn control_height_xl(self) -> Pixels { px(self.control_height_xl) }
    #[inline] pub fn control_height_2xl(self) -> Pixels { px(self.control_height_2xl) }
    #[inline] pub fn row_code(self) -> Pixels { px(self.row_code) }
    #[inline] pub fn row_2xs(self) -> Pixels { px(self.row_2xs) }
    #[inline] pub fn row_xs(self) -> Pixels { px(self.row_xs) }
    #[inline] pub fn row_sm(self) -> Pixels { px(self.row_sm) }
    #[inline] pub fn row_md(self) -> Pixels { px(self.row_md) }
    #[inline] pub fn row_lg(self) -> Pixels { px(self.row_lg) }
    #[inline] pub fn control_height_sm(self) -> Pixels { px(self.control_height_sm) }
    #[inline] pub fn control_height_md(self) -> Pixels { px(self.control_height_md) }
    #[inline] pub fn control_height_lg(self) -> Pixels { px(self.control_height_lg) }
    #[inline] pub fn gap_sm(self) -> Pixels { px(self.gap_sm) }
    #[inline] pub fn gap_md(self) -> Pixels { px(self.gap_md) }
    #[inline] pub fn gap_lg(self) -> Pixels { px(self.gap_lg) }
    #[inline] pub fn inset_sm(self) -> Pixels { px(self.inset_sm) }
    #[inline] pub fn inset_md(self) -> Pixels { px(self.inset_md) }
    #[inline] pub fn inset_lg(self) -> Pixels { px(self.inset_lg) }
    #[inline] pub fn layout_gap_sm(self) -> Pixels { px(self.layout_gap_sm) }
    #[inline] pub fn layout_gap_md(self) -> Pixels { px(self.layout_gap_md) }
    #[inline] pub fn layout_gap_lg(self) -> Pixels { px(self.layout_gap_lg) }
    #[inline] pub fn section_inset(self) -> Pixels { px(self.section_inset) }
    #[inline] pub fn section_gap(self) -> Pixels { px(self.section_gap) }
    #[inline] pub fn icon_size_sm(self) -> Pixels { px(self.icon_size_sm) }
    #[inline] pub fn icon_size_md(self) -> Pixels { px(self.icon_size_md) }
    #[inline] pub fn icon_size_lg(self) -> Pixels { px(self.icon_size_lg) }
    #[inline] pub fn icon_size_xl(self) -> Pixels { px(self.icon_size_xl) }
    #[inline] pub fn target_min(self) -> Pixels { px(self.target_min) }
    #[inline] pub fn switch_track_height(self) -> Pixels { px(self.switch_track_height) }
    #[inline] pub fn switch_thumb_size(self) -> Pixels { px(self.switch_thumb_size) }
    #[inline] pub fn table_inset(self) -> Pixels { px(self.table_inset) }
    #[inline] pub fn table_row(self) -> Pixels { px(self.table_row) }
}

#[derive(Clone, Copy, Deserialize)]
pub struct Spacing {
    pub row: f32,
    pub cell_inset: f32,
    pub gap: f32,
    pub layout_gap: f32,
    pub section_inset: f32,
}

impl Spacing {
    pub fn row(self) -> Pixels {
        px(self.row)
    }
    pub fn cell_inset(self) -> Pixels {
        px(self.cell_inset)
    }
    pub fn gap(self) -> Pixels {
        px(self.gap)
    }
    pub fn layout_gap(self) -> Pixels {
        px(self.layout_gap)
    }
    pub fn section_inset(self) -> Pixels {
        px(self.section_inset)
    }
}

#[derive(Deserialize)]
struct Palettes {
    light: Palette,
    dark: Palette,
}

#[derive(Deserialize)]
struct SeriesColors {
    light: [Color; 7],
    dark: [Color; 7],
}

/// The web's categorical chart positions, `--reddb-color-chart-1..40`, per Color Scheme.
#[derive(Deserialize)]
struct ChartColors {
    light: Vec<Color>,
    dark: Vec<Color>,
}

/// Copy on a categorical tint, one per categorical position (not Highlight).
#[derive(Deserialize)]
struct SeriesTextColors {
    light: [Color; 6],
    dark: [Color; 6],
}

/// The highlight's copy (a DELETE method tag), held to 4.5:1 like the six.
#[derive(Deserialize)]
struct SeriesHighlightTextColors {
    light: Color,
    dark: Color,
}

#[derive(Clone, Copy, Deserialize)]
pub(crate) struct MeasureColors {
    pub muted_surface: Color,
    pub info: Color,
    pub warning: Color,
    pub primary_text: Option<Color>,
}

#[derive(Deserialize)]
struct MeasurePalettes {
    light: MeasureColors,
    dark: MeasureColors,
}

/// A container step, the web's `--reddb-container-*`: the own widths a block's layout steps at,
/// as the web's container queries do.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ContainerStep {
    ThreeXs,
    TwoXs,
    Xs,
    Sm,
    Md,
    Lg,
    Xl,
    TwoXl,
    ThreeXl,
    FourXl,
    FiveXl,
    SixXl,
    SevenXl,
}

impl ContainerStep {
    /// The token's rem value at 16px to the rem, for an export from before containers.
    fn fallback(self) -> f32 {
        16. * match self {
            Self::ThreeXs => 16.,
            Self::TwoXs => 18.,
            Self::Xs => 20.,
            Self::Sm => 24.,
            Self::Md => 28.,
            Self::Lg => 32.,
            Self::Xl => 36.,
            Self::TwoXl => 42.,
            Self::ThreeXl => 48.,
            Self::FourXl => 56.,
            Self::FiveXl => 64.,
            Self::SixXl => 72.,
            Self::SevenXl => 80.,
        }
    }
}

#[derive(Clone, Copy, Deserialize)]
struct Containers {
    // The narrow steps came after the rest: an export without them keeps their rem value.
    #[serde(default, rename = "3xs")]
    three_xs: Option<f32>,
    #[serde(default, rename = "2xs")]
    two_xs: Option<f32>,
    #[serde(default)]
    xs: Option<f32>,
    sm: f32,
    md: f32,
    lg: f32,
    xl: f32,
    #[serde(rename = "2xl")]
    two_xl: f32,
    #[serde(rename = "3xl")]
    three_xl: f32,
    #[serde(rename = "4xl")]
    four_xl: f32,
    #[serde(rename = "5xl")]
    five_xl: f32,
    #[serde(rename = "6xl")]
    six_xl: f32,
    #[serde(rename = "7xl")]
    seven_xl: f32,
}

impl Containers {
    fn get(&self, step: ContainerStep) -> f32 {
        match step {
            ContainerStep::ThreeXs => self.three_xs.unwrap_or_else(|| step.fallback()),
            ContainerStep::TwoXs => self.two_xs.unwrap_or_else(|| step.fallback()),
            ContainerStep::Xs => self.xs.unwrap_or_else(|| step.fallback()),
            ContainerStep::Sm => self.sm,
            ContainerStep::Md => self.md,
            ContainerStep::Lg => self.lg,
            ContainerStep::Xl => self.xl,
            ContainerStep::TwoXl => self.two_xl,
            ContainerStep::ThreeXl => self.three_xl,
            ContainerStep::FourXl => self.four_xl,
            ContainerStep::FiveXl => self.five_xl,
            ContainerStep::SixXl => self.six_xl,
            ContainerStep::SevenXl => self.seven_xl,
        }
    }
}

#[derive(Clone, Copy, Deserialize)]
struct ContentControlHeights {
    small: f32,
    large: f32,
}

#[derive(Deserialize)]
struct Densities<T> {
    tiny: T,
    compact: T,
    comfortable: T,
    spacious: T,
}

impl<T: Copy> Densities<T> {
    fn get(&self, density: Density) -> T {
        match density {
            Density::Tiny => self.tiny,
            Density::Compact => self.compact,
            Density::Comfortable => self.comfortable,
            Density::Spacious => self.spacious,
        }
    }
}

/// Global motion expressiveness axis.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum MotionLevel {
    /// Reduced motion / zero displacement (fades and subtle ring only).
    Calm,
    /// Tactile press compression and smooth spatial slides for applications (default).
    #[default]
    Tactile,
    /// Expressive hover lift, sheen, and radial bursts for marketing & onboarding.
    Expressive,
    /// Playful overshoot springs and milestone celebrations for games & achievements.
    Playful,
}

impl MotionLevel {
    pub const ALL: [Self; 4] = [Self::Calm, Self::Tactile, Self::Expressive, Self::Playful];

    /// Respect the platform preference even for an explicitly scoped level.
    pub const fn resolve(self, reduced: bool) -> Self {
        if reduced { Self::Calm } else { self }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::Calm => "calm",
            Self::Tactile => "tactile",
            Self::Expressive => "expressive",
            Self::Playful => "playful",
        }
    }
}

/// How a loop that shows activity (a loader, an indeterminate sweep) moves.
/// It never stops: a frozen loader hides that work is happening.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LoopMotion {
    /// Tactile, expressive and playful: each loader's own hop, stretch and easing.
    Lively,
    /// Calm: one constant linear speed, with no travel. Dots and bars only step
    /// their opacity; a sweep crosses at one speed. The web's
    /// `--reddb-motion-loop-ease: linear` and `--reddb-motion-loop-travel: 0`.
    Steady,
    /// Reduced motion: the resting shape in one slow opacity pulse.
    Pulse,
}

impl LoopMotion {
    pub const fn resolve(level: MotionLevel, reduced: bool) -> Self {
        match (reduced, level) {
            (true, _) => Self::Pulse,
            (false, MotionLevel::Calm) => Self::Steady,
            _ => Self::Lively,
        }
    }

    /// The pulse's opacity `phase` (0..1) into its 2s cycle, as Tailwind's
    /// `animate-pulse`: 1 at either end, 0.5 halfway.
    pub fn pulse_opacity(phase: f32) -> f32 {
        0.75 + 0.25 * (std::f32::consts::TAU * phase).cos()
    }
}

/// Numeric motion parameters projected 1:1 from `tokens-ir.json`.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
pub struct MotionSpec {
    pub press_scale: f32,
    pub hover_lift_px: f32,
    pub sheen_opacity: f32,
    pub glow_opacity: f32,
    pub press_duration_ms: u32,
    pub slide_duration_ms: u32,
    /// The level's press and hover curve, the web `--reddb-easing-spring`:
    /// it overshoots a little more at each level.
    #[serde(default, deserialize_with = "cubic_bezier")]
    pub spring_easing: Option<[f32; 4]>,
    /// The bounce of the level's travel (settle) spring; 0 when nothing settles.
    pub spring_overshoot: f32,
    pub celebration_particles: usize,
    /// The travel spring: what a part that moves from A to B settles on (a tab
    /// edge, a selection, a bubble following a thumb, an arriving row, a
    /// panel); `None` moves nothing.
    #[serde(default)]
    pub settle_spring: Option<SpringName>,
    /// The pop spring: what an in-place change springs on (a press released, a
    /// check mark, a thumb's stretch, a badge's jump); `None` pops nothing.
    /// A document older than it reads the level's default (`Motions::get`).
    #[serde(default)]
    pub pop_spring: Option<SpringName>,
    /// Delay between siblings that enter as one sequence.
    #[serde(default)]
    pub stagger_ms: u32,
    /// Flourish: how far a released Button or Card springs past its size on the
    /// pop spring (peak scale − 1). 0 is off.
    #[serde(default)]
    pub release_overshoot: f32,
    /// Flourish: how far a Checkbox, Radio or Switch mark rocks each way, in
    /// degrees, when its value changes. 0 is off.
    #[serde(default)]
    pub wiggle_deg: f32,
    /// Flourish: how far a newly selected Tab, ToggleGroup or segment label dims
    /// and brightens back, once (opacity). 0 is off.
    #[serde(default)]
    pub blink_opacity: f32,
    /// Flourish: how far a Badge pops (peak scale − 1) when its label changes. 0 is off.
    #[serde(default)]
    pub jump_scale: f32,
    /// Flourish: whether a Button's `done` and a copy confirmation fire the spark burst.
    #[serde(default)]
    pub success_burst: bool,
}

impl MotionSpec {
    /// How far an arriving row rises into place, in px: 2 + 2 × the hover lift,
    /// so 4 at tactile and expressive and 6 at playful; 0 when nothing settles.
    /// The web `arrivalRise` (`--reddb-motion-arrival-rise`).
    pub fn arrival_rise_px(&self) -> f32 {
        if self.settle_spring.is_some() { 2. + 2. * self.hover_lift_px } else { 0. }
    }

    /// A level read from a document older than the pop spring (it names a
    /// settle spring but no pop spring) takes the pop spring and the
    /// flourishes of the level's built-in defaults.
    fn upgraded(mut self, level: MotionLevel) -> Self {
        if self.settle_spring.is_some() && self.pop_spring.is_none() {
            let d = Self::default_for(level);
            self.pop_spring = d.pop_spring;
            self.release_overshoot = d.release_overshoot;
            self.wiggle_deg = d.wiggle_deg;
            self.blink_opacity = d.blink_opacity;
            self.jump_scale = d.jump_scale;
            self.success_burst = d.success_burst;
        }
        self
    }
}

/// The spring presets shared with the web (`--reddb-spring-*`). Each level
/// that moves has two: a travel spring, snappy (tactile), bouncy (expressive)
/// and springy (playful), that overshoots only a little, and a pop spring for
/// in-place changes, pop-soft, pop and pop-wild, that may bounce visibly
/// because nothing moves. Gentle never overshoots.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SpringName {
    Snappy,
    Bouncy,
    Springy,
    Gentle,
    PopSoft,
    Pop,
    PopWild,
}

impl SpringName {
    pub const ALL: [Self; 7] =
        [Self::Snappy, Self::Bouncy, Self::Springy, Self::Gentle, Self::PopSoft, Self::Pop, Self::PopWild];
}

/// A spring named by the duration it feels like and its bounce, with the
/// derived physics. The web samples the same closed form into a CSS `linear()`.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
pub struct SpringSpec {
    pub feel_ms: f32,
    pub bounce: f32,
    pub stiffness: f32,
    pub damping: f32,
    pub settle_ms: u32,
}

/// Distance left to the target, as a share, at which a spring counts as settled.
const SPRING_REST: f64 = 0.005;

impl SpringSpec {
    /// Derive the physics exactly as `packages/tokens/src/motion.ts` does.
    pub fn new(feel_ms: f32, bounce: f32) -> Self {
        let omega = std::f64::consts::TAU / (1.2 * f64::from(feel_ms) / 1000.);
        let stiffness = omega * omega;
        let damping = 2. * (1. - f64::from(bounce)) * stiffness.sqrt();
        let mut last: u32 = 0;
        for ms in 0..=5000 {
            if (1. - position(stiffness, damping, f64::from(ms) / 1000.)).abs() > SPRING_REST {
                last = ms + 1;
            }
        }
        Self {
            feel_ms,
            bounce,
            stiffness: stiffness as f32,
            damping: damping as f32,
            settle_ms: last.div_ceil(10) * 10,
        }
    }

    pub fn default_for(name: SpringName) -> Self {
        match name {
            SpringName::Snappy => Self::new(260., 0.2),
            SpringName::Bouncy => Self::new(320., 0.28),
            SpringName::Springy => Self::new(360., 0.36),
            SpringName::Gentle => Self::new(400., 0.),
            SpringName::PopSoft => Self::new(220., 0.35),
            SpringName::Pop => Self::new(260., 0.5),
            SpringName::PopWild => Self::new(300., 0.65),
        }
    }

    /// Position from 0 toward 1, `seconds` after release. Overshoots past 1
    /// when the spring bounces.
    pub fn position(&self, seconds: f32) -> f32 {
        position(f64::from(self.stiffness), f64::from(self.damping), f64::from(seconds)) as f32
    }

    /// Position and velocity, `seconds` after release from 0 toward 1 with
    /// `velocity` (whole distances per second), as the web `springState`. An
    /// interrupted movement retargets with the speed it had.
    pub fn state(&self, seconds: f32, velocity: f32) -> (f32, f32) {
        let (p, v) = state(f64::from(self.stiffness), f64::from(self.damping), f64::from(seconds), f64::from(velocity));
        (p as f32, v as f32)
    }

    /// Seconds until a release with `velocity` stays within the rest band,
    /// rounded up to 10ms; at rest it is `settle_ms`.
    pub fn settle_seconds(&self, velocity: f32) -> f32 {
        let (k, c, v) = (f64::from(self.stiffness), f64::from(self.damping), f64::from(velocity));
        let mut last: u32 = 0;
        for ms in 0..=5000 {
            if (1. - state(k, c, f64::from(ms) / 1000., v).0).abs() > SPRING_REST {
                last = ms + 1;
            }
        }
        last.div_ceil(10) as f32 / 100.
    }
}

fn state(stiffness: f64, damping: f64, t: f64, v0: f64) -> (f64, f64) {
    let w0 = stiffness.sqrt();
    let zeta = damping / (2. * w0);
    if zeta < 1. {
        let a = zeta * w0;
        let wd = w0 * (1. - zeta * zeta).sqrt();
        let b = (a - v0) / wd;
        let envelope = (-a * t).exp();
        let (sin, cos) = (wd * t).sin_cos();
        (1. - envelope * (cos + b * sin), envelope * ((a - b * wd) * cos + (a * b + wd) * sin))
    } else {
        let c = w0 - v0;
        let envelope = (-w0 * t).exp();
        (1. - envelope * (1. + c * t), envelope * (w0 - c + w0 * c * t))
    }
}

fn position(stiffness: f64, damping: f64, t: f64) -> f64 {
    let w0 = stiffness.sqrt();
    let zeta = damping / (2. * w0);
    if zeta < 1. {
        let wd = w0 * (1. - zeta * zeta).sqrt();
        1. - (-zeta * w0 * t).exp() * ((wd * t).cos() + zeta * w0 / wd * (wd * t).sin())
    } else {
        1. - (-w0 * t).exp() * (1. + w0 * t)
    }
}

#[derive(Clone, Copy, Deserialize)]
struct Springs {
    snappy: SpringSpec,
    bouncy: SpringSpec,
    /// Token documents older than the playful spring fall back to the default.
    #[serde(default = "springy_default")]
    springy: SpringSpec,
    gentle: SpringSpec,
    /// Token documents older than the pop springs fall back to the defaults.
    #[serde(rename = "pop-soft", default = "pop_soft_default")]
    pop_soft: SpringSpec,
    #[serde(default = "pop_default")]
    pop: SpringSpec,
    #[serde(rename = "pop-wild", default = "pop_wild_default")]
    pop_wild: SpringSpec,
}

fn springy_default() -> SpringSpec {
    SpringSpec::default_for(SpringName::Springy)
}

fn pop_soft_default() -> SpringSpec {
    SpringSpec::default_for(SpringName::PopSoft)
}

fn pop_default() -> SpringSpec {
    SpringSpec::default_for(SpringName::Pop)
}

fn pop_wild_default() -> SpringSpec {
    SpringSpec::default_for(SpringName::PopWild)
}

impl Springs {
    fn get(&self, name: SpringName) -> SpringSpec {
        match name {
            SpringName::Snappy => self.snappy,
            SpringName::Bouncy => self.bouncy,
            SpringName::Springy => self.springy,
            SpringName::Gentle => self.gentle,
            SpringName::PopSoft => self.pop_soft,
            SpringName::Pop => self.pop,
            SpringName::PopWild => self.pop_wild,
        }
    }
}

impl MotionSpec {
    pub fn default_for(level: MotionLevel) -> Self {
        match level {
            MotionLevel::Calm => Self {
                press_scale: 1.0,
                hover_lift_px: 0.0,
                sheen_opacity: 0.0,
                glow_opacity: 0.0,
                press_duration_ms: 0,
                slide_duration_ms: 0,
                spring_easing: Some([0.2, 0.0, 0.0, 1.0]),
                spring_overshoot: 0.0,
                celebration_particles: 0,
                settle_spring: None,
                pop_spring: None,
                stagger_ms: 0,
                release_overshoot: 0.0,
                wiggle_deg: 0.0,
                blink_opacity: 0.0,
                jump_scale: 0.0,
                success_burst: false,
            },
            // Distances stay small at every level; the levels differ in bounce
            // and character: the travel spring, the pop spring and the flourishes.
            MotionLevel::Tactile => Self {
                press_scale: 0.97,
                hover_lift_px: 1.0,
                sheen_opacity: 0.2,
                glow_opacity: 0.14,
                press_duration_ms: 120,
                slide_duration_ms: 200,
                spring_easing: Some([0.22, 1.2, 0.36, 1.0]),
                spring_overshoot: 0.2,
                celebration_particles: 14,
                settle_spring: Some(SpringName::Snappy),
                pop_spring: Some(SpringName::PopSoft),
                stagger_ms: 30,
                release_overshoot: 0.0,
                wiggle_deg: 0.0,
                blink_opacity: 0.0,
                jump_scale: 0.0,
                success_burst: false,
            },
            MotionLevel::Expressive => Self {
                press_scale: 0.96,
                hover_lift_px: 1.0,
                sheen_opacity: 0.38,
                glow_opacity: 0.32,
                press_duration_ms: 140,
                slide_duration_ms: 220,
                spring_easing: Some([0.25, 1.35, 0.4, 1.0]),
                spring_overshoot: 0.28,
                celebration_particles: 36,
                settle_spring: Some(SpringName::Bouncy),
                pop_spring: Some(SpringName::Pop),
                stagger_ms: 40,
                release_overshoot: 0.02,
                wiggle_deg: 0.0,
                blink_opacity: 0.3,
                jump_scale: 0.08,
                success_burst: true,
            },
            MotionLevel::Playful => Self {
                press_scale: 0.95,
                hover_lift_px: 2.0,
                sheen_opacity: 0.6,
                glow_opacity: 0.55,
                press_duration_ms: 160,
                slide_duration_ms: 240,
                spring_easing: Some([0.3, 1.5, 0.45, 1.0]),
                spring_overshoot: 0.36,
                celebration_particles: 90,
                settle_spring: Some(SpringName::Springy),
                pop_spring: Some(SpringName::PopWild),
                stagger_ms: 56,
                release_overshoot: 0.05,
                wiggle_deg: 6.0,
                blink_opacity: 0.6,
                jump_scale: 0.16,
                success_burst: true,
            },
        }
    }
}

/// A CSS box shadow as GPUI draws it, from a web `--reddb-shadow-*`: offset,
/// blur and spread in px, and the colour as `rgba(r, g, b, a)`.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
pub(crate) struct ShadowToken {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) blur: f32,
    pub(crate) spread: f32,
    pub(crate) rgba: [f32; 4],
}

/// The web `--reddb-shadow-sm` to `--reddb-shadow-xl`.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
pub(crate) struct ShadowSteps {
    pub(crate) sm: ShadowToken,
    pub(crate) md: ShadowToken,
    pub(crate) lg: ShadowToken,
    pub(crate) xl: ShadowToken,
}

/// The shadow each elevation casts, `--reddb-theme-elevation-<level>-shadow-<scheme>`.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
pub(crate) struct ElevationShadows {
    pub(crate) sunken: ShadowToken,
    pub(crate) base: ShadowToken,
    pub(crate) raised: ShadowToken,
    pub(crate) overlay: ShadowToken,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
pub(crate) struct ElevationShadowSchemes {
    pub(crate) light: ElevationShadows,
    pub(crate) dark: ElevationShadows,
}

/// A step of the web's shadow scale, `--reddb-shadow-<step>`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ShadowStep {
    Sm,
    Md,
    Lg,
    Xl,
}

/// A surface's elevation, as the web's `shadow-elevation-<level>`: `Sunken`
/// under the page, `Base` on it, `Raised` above it (a raised Card or slide), and
/// `Overlay` floating over it (a popover, a tooltip).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Elevation {
    Sunken,
    Base,
    Raised,
    Overlay,
}

const INK: [f32; 3] = [7., 8., 10.];
const fn step(y: f32, blur: f32, alpha: f32) -> ShadowToken {
    ShadowToken { x: 0., y, blur, spread: 0., rgba: [INK[0], INK[1], INK[2], alpha] }
}

/// The Tokens Layer's steps, for an export older than the shadow tokens.
const STEPS: [ShadowToken; 4] = [step(1., 2., 0.12), step(2., 8., 0.16), step(8., 24., 0.2), step(16., 48., 0.24)];

impl ShadowStep {
    pub(crate) fn fallback(self) -> ShadowToken {
        STEPS[self as usize]
    }
}

impl Elevation {
    /// The Base Theme's mapping, for an export older than the elevation shadows.
    pub(crate) fn fallback(self) -> ShadowStep {
        match self {
            Elevation::Sunken => ShadowStep::Sm,
            Elevation::Base => ShadowStep::Md,
            Elevation::Raised => ShadowStep::Lg,
            Elevation::Overlay => ShadowStep::Xl,
        }
    }
}

impl ShadowToken {
    /// The shadow as GPUI draws it, its colour at `strength` of its opacity.
    ///
    /// CSS blurs a shadow with a Gaussian of half its blur radius; GPUI's shader
    /// takes the radius it is given as that deviation, so it gets half the token's.
    pub(crate) fn box_shadow(self, strength: f32) -> gpui_kit::BoxShadow {
        let [r, g, b, a] = self.rgba;
        let color: gpui_kit::Hsla = gpui_kit::Rgba { r: r / 255., g: g / 255., b: b / 255., a: a * strength.clamp(0., 1.) }.into();
        gpui_kit::BoxShadow::new(px(self.x), px(self.y), color).blur_radius(px(self.blur / 2.)).spread_radius(px(self.spread))
    }
}

#[cfg(test)]
mod shadow_tests {
    use super::*;

    // The fallbacks are the Tokens Layer's steps and the Base Theme's mapping.
    #[test]
    fn the_fallback_steps_and_elevations_are_the_webs() {
        assert_eq!(ShadowStep::Lg.fallback(), ShadowToken { x: 0., y: 8., blur: 24., spread: 0., rgba: [7., 8., 10., 0.2] });
        assert_eq!(Elevation::Raised.fallback(), ShadowStep::Lg);
        assert_eq!(Elevation::Overlay.fallback(), ShadowStep::Xl);
    }

    // CSS's 24px blur is a Gaussian of 12px; GPUI takes the deviation itself.
    #[test]
    fn a_token_shadow_reaches_gpui_with_the_webs_gaussian() {
        let shadow = ShadowStep::Lg.fallback().box_shadow(0.5);
        assert_eq!((shadow.offset.y, shadow.blur_radius, shadow.spread_radius), (px(8.), px(12.), px(0.)));
        assert!((shadow.color.a - 0.1).abs() < 1e-6, "the strength scales the opacity");
    }
}

/// Reads a CSS `cubic-bezier(x1, y1, x2, y2)`; any other easing is `None`.
pub(crate) fn parse_cubic_bezier(value: &str) -> Option<[f32; 4]> {
    let inner = value.trim().strip_prefix("cubic-bezier(")?.strip_suffix(')')?;
    let mut parts = inner.split(',').map(|part| part.trim().parse::<f32>().ok());
    let curve = [parts.next()??, parts.next()??, parts.next()??, parts.next()??];
    parts.next().is_none().then_some(curve)
}

fn cubic_bezier<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<[f32; 4]>, D::Error> {
    Ok(Option::<String>::deserialize(d)?.as_deref().and_then(parse_cubic_bezier))
}

#[derive(Deserialize)]
struct Motions {
    calm: MotionSpec,
    tactile: MotionSpec,
    expressive: MotionSpec,
    playful: MotionSpec,
}

impl Motions {
    /// A level as delivered; one from a document older than the pop spring
    /// takes the pop spring and flourishes of the built-in defaults.
    fn get(&self, level: MotionLevel) -> MotionSpec {
        match level {
            MotionLevel::Calm => self.calm,
            MotionLevel::Tactile => self.tactile,
            MotionLevel::Expressive => self.expressive,
            MotionLevel::Playful => self.playful,
        }
        .upgraded(level)
    }
}

#[derive(Deserialize)]
pub(crate) struct Tokens {
    #[serde(rename = "type")]
    typography: Type,
    palettes: Palettes,
    measure_colors: Option<MeasurePalettes>,
    series_colors: Option<SeriesColors>,
    #[serde(default)]
    chart_colors: Option<ChartColors>,
    #[serde(default)]
    series_text_colors: Option<SeriesTextColors>,
    #[serde(default)]
    series_highlight_text_colors: Option<SeriesHighlightTextColors>,
    #[serde(default)]
    accent_copy_colors: Option<SeriesHighlightTextColors>,
    spacing: Densities<Spacing>,
    spatial_roles: Option<Densities<SpatialRoles>>,
    motion: Option<Motions>,
    springs: Option<Springs>,
    motion_tempo: Option<Densities<f32>>,
    pub(crate) press_easing: Option<[f32; 4]>,
    pub(crate) sheen_easing: Option<[f32; 4]>,
    /// The web `--reddb-shadow-sm`: the scroll shadow under a sticky header.
    #[serde(default)]
    pub(crate) shadow_sm: Option<ShadowToken>,
    /// The web `--reddb-shadow-*` steps.
    #[serde(default)]
    pub(crate) shadows: Option<ShadowSteps>,
    /// The shadow each elevation casts in each Color Scheme.
    #[serde(default)]
    pub(crate) elevation_shadows: Option<ElevationShadowSchemes>,
    /// The web `--reddb-easing-exit`: the curve a leaving surface takes.
    #[serde(default)]
    pub(crate) exit_easing: Option<[f32; 4]>,
    pub(crate) sheen_duration_ms: Option<u32>,
    choice_spacing: Option<Densities<ChoiceSpacing>>,
    loading_icons: Option<Densities<[f32; 3]>>,
    content_control_heights: Option<Densities<ContentControlHeights>>,
    control_insets: Densities<f32>,
    trail_gaps: Option<Densities<f32>>,
    description_list_breakpoint: Option<f32>,
    containers: Option<Containers>,
}

impl Tokens {
    pub(crate) fn validate(&self) -> Result<(), String> {
        let t = self.typography();
        if ![t.body, t.caption, t.code, t.heading, t.title]
            .into_iter()
            .all(|size| size.is_finite() && size > 0.)
            || ![t.radius, t.panel_radius]
                .into_iter()
                .all(|radius| radius.is_finite() && radius >= 0.)
            || t.label.is_some_and(|size| !size.is_finite() || size <= 0.)
            || t.line_heights.is_some_and(|height| {
                [
                    height.body,
                    height.caption,
                    height.code,
                    height.heading,
                    height.title,
                    height.label.unwrap_or(1.5),
                    height.tight.unwrap_or(1.1),
                ]
                .into_iter()
                .any(|value| !value.is_finite() || value <= 0.)
            })
            || t.weights.is_some_and(|weight| {
                [
                    weight.body,
                    weight.caption,
                    weight.code,
                    weight.heading,
                    weight.title,
                    weight.label,
                ]
                .into_iter()
                .any(|value| !(100. ..=900.).contains(&value))
            })
            || t.choice_radius
                .is_some_and(|radius| !radius.is_finite() || radius < 0.)
            || t.loading_glyphs.is_some_and(|glyphs| {
                glyphs.iter().any(|glyph| {
                    !glyph.size.is_finite()
                        || glyph.size <= 0.
                        || !glyph.gap.is_finite()
                        || glyph.gap < 0.
                })
            })
        {
            return Err("type contains invalid font sizes or radii".into());
        }
        if self.description_list_breakpoint.is_some_and(|width| !width.is_finite() || width <= 0.) {
            return Err("description list breakpoint must be positive and finite".into());
        }
        for density in Density::ALL {
            let s = self.spacing(density);
            let control = self.control_insets.get(density);
            let choice = self.choice_spacing(density);
            let (small, large) = self.content_control_heights(density);
            if ![
                s.row,
                s.cell_inset,
                s.gap,
                s.layout_gap,
                s.section_inset,
                control,
                self.trail_gap(density).as_f32(),
            ]
            .into_iter()
            .all(|size| size.is_finite() && size >= 0.)
                || s.row == 0.
                || !self
                    .loading_icons(density)
                    .into_iter()
                    .all(|size| size.is_finite() && size > 0.)
                || ![small, large]
                    .into_iter()
                    .all(|size| size > px(0.) && size < px(f32::INFINITY))
                || control < s.gap / 2.
                || ![
                    choice.target,
                    choice.glyph,
                    choice.switch_track,
                    choice.switch_thumb,
                ]
                .into_iter()
                .all(|size| size.is_finite() && size > 0.)
                || !choice.gap.is_finite()
                || choice.gap < 0.
                || choice.glyph > choice.target
                || choice.switch_track > choice.target
                || choice.switch_thumb >= choice.switch_track
            {
                return Err(format!(
                    "invalid spacing or control inset at density {}",
                    density.key()
                ));
            }
        }
        Ok(())
    }

    pub(crate) fn choice_spacing(&self, density: Density) -> ChoiceSpacing {
        if let Some(spacing) = &self.choice_spacing {
            return spacing.get(density);
        }
        let spacing = self.spacing(density);
        ChoiceSpacing {
            target: spacing.row,
            glyph: spacing.row / 2.,
            gap: spacing.gap / 2.,
            switch_track: spacing.row * 0.75,
            switch_thumb: spacing.row / 2.,
        }
    }

    pub(crate) fn trail_gap(&self, density: Density) -> Pixels {
        self.trail_gaps
            .as_ref()
            .map_or_else(|| self.spacing(density).gap(), |gaps| px(gaps.get(density)))
    }

    pub(crate) fn description_list_breakpoint(&self) -> Pixels {
        px(self.description_list_breakpoint.unwrap_or(448.))
    }

    pub(crate) fn container(&self, step: ContainerStep) -> Pixels {
        px(self.containers.map_or_else(|| step.fallback(), |containers| containers.get(step)))
    }

    pub(crate) fn spring(&self, name: SpringName) -> SpringSpec {
        self.springs
            .as_ref()
            .map_or_else(|| SpringSpec::default_for(name), |s| s.get(name))
    }

    /// Duration multiplier at a Density stop: a dense tool finishes sooner.
    pub(crate) fn motion_tempo(&self, density: Density) -> f32 {
        self.motion_tempo.as_ref().map_or(
            match density {
                Density::Tiny => 0.75,
                Density::Compact => 0.9,
                Density::Comfortable | Density::Spacious => 1.,
            },
            |tempo| tempo.get(density),
        )
    }

    pub(crate) fn motion_spec(&self, level: MotionLevel) -> MotionSpec {
        self.motion
            .as_ref()
            .map_or_else(|| MotionSpec::default_for(level), |m| m.get(level))
    }

    pub fn typography(&self) -> &Type {
        &self.typography
    }

    pub(crate) fn loading_icons(&self, density: Density) -> [f32; 3] {
        self.loading_icons.as_ref().map_or_else(
            || [self.choice_spacing(density).glyph; 3],
            |icons| icons.get(density),
        )
    }

    pub(crate) fn content_control_heights(&self, density: Density) -> (Pixels, Pixels) {
        self.content_control_heights.as_ref().map_or_else(
            || (self.spacing(density).row(), self.spacing(density).row()),
            |heights| {
                let sizes = heights.get(density);
                (px(sizes.small), px(sizes.large))
            },
        )
    }

    pub fn palette(&self, scheme: Scheme) -> &Palette {
        match scheme {
            Scheme::Light => &self.palettes.light,
            Scheme::Dark => &self.palettes.dark,
        }
    }

    pub(crate) fn measure_colors(&self, scheme: Scheme) -> MeasureColors {
        if let Some(colors) = &self.measure_colors {
            return match scheme {
                Scheme::Light => colors.light,
                Scheme::Dark => colors.dark,
            };
        }
        let palette = self.palette(scheme);
        MeasureColors {
            muted_surface: palette.border,
            info: palette.ink,
            warning: palette.ink,
            primary_text: None,
        }
    }

    pub(crate) fn series_color(&self, scheme: Scheme, role: SeriesRole) -> Color {
        self.series_colors.as_ref().map_or_else(
            || self.palette(scheme).ink,
            |colors| {
                let palette = match scheme {
                    Scheme::Light => &colors.light,
                    Scheme::Dark => &colors.dark,
                };
                palette[role as usize]
            },
        )
    }

    /// The web's `chartPaletteFor(count)[position]`: the first ten chart positions for up to
    /// ten competing identities, all forty above that, repeating past the end. An export
    /// without the chart palette falls back to the six categorical Series Roles.
    pub(crate) fn chart_color(&self, scheme: Scheme, position: usize, count: usize) -> Color {
        let colors = self.chart_colors.as_ref().map(|colors| match scheme {
            Scheme::Light => &colors.light,
            Scheme::Dark => &colors.dark,
        });
        match colors.filter(|colors| !colors.is_empty()) {
            Some(colors) => {
                let length = if count <= 10 { colors.len().min(10) } else { colors.len() };
                colors[position % length]
            }
            None => {
                let roles = SeriesRole::CATEGORICAL;
                self.series_color(scheme, roles[position % roles.len()])
            }
        }
    }

    /// Copy on a series role's tint, held to 4.5:1 on it over every ground.
    /// `None` in an export older than the role.
    pub(crate) fn series_text_color(&self, scheme: Scheme, role: SeriesRole) -> Option<Color> {
        if matches!(role, SeriesRole::Highlight) {
            return self.series_highlight_text_colors.as_ref().map(|colors| match scheme {
                Scheme::Light => colors.light,
                Scheme::Dark => colors.dark,
            });
        }
        self.series_text_colors.as_ref().map(|colors| {
            let palette = match scheme {
                Scheme::Light => &colors.light,
                Scheme::Dark => &colors.dark,
            };
            palette[role as usize]
        })
    }

    /// The quiet Tabs strip's active label and Text's highlight tone: the house red
    /// held on every ground. An export older than the role falls back to the
    /// highlight's series text.
    pub(crate) fn accent_copy_color(&self, scheme: Scheme) -> Option<Color> {
        self.accent_copy_colors
            .as_ref()
            .map(|colors| match scheme {
                Scheme::Light => colors.light,
                Scheme::Dark => colors.dark,
            })
            .or_else(|| self.series_text_color(scheme, SeriesRole::Highlight))
    }

    pub fn spacing(&self, density: Density) -> Spacing {
        self.spacing.get(density)
    }

    /// All 20 canonical Density spatial roles, 1:1 with Web CSS.
    pub fn spatial_roles(&self, density: Density) -> SpatialRoles {
        if let Some(roles) = &self.spatial_roles {
            let mut roles = roles.get(density);
            if roles.control_height_xs == 0. {
                roles.control_height_xs = introduced_control_height_xs(density);
            }
            fill_introduced_steps(&mut roles, density);
            return roles;
        }
        let s = self.spacing(density);
        let choice = self.choice_spacing(density);
        let (small, large) = self.content_control_heights(density);
        let [icon_sm, icon_md, icon_lg] = self.loading_icons(density);
        // A delivery older than these roles gets the sizes they were introduced with.
        let (icon_size_xl, table_inset, table_row) = match density {
            Density::Tiny => (20., 2., 28.),
            Density::Compact => (20., 4., 32.),
            Density::Comfortable => (24., 8., 40.),
            Density::Spacious => (28., 12., 48.),
        };
        SpatialRoles {
            control_height_xs: introduced_control_height_xs(density),
            control_height_sm: small.as_f32(),
            control_height_md: s.row,
            control_height_lg: large.as_f32(),
            gap_sm: choice.gap,
            gap_md: s.gap,
            gap_lg: self.trail_gap(density).as_f32(),
            inset_sm: self.control_insets.get(density),
            inset_md: s.cell_inset,
            inset_lg: s.cell_inset * 1.5,
            layout_gap_sm: s.layout_gap,
            layout_gap_md: s.section_inset,
            layout_gap_lg: s.section_inset + s.gap,
            section_inset: s.section_inset * 2.,
            section_gap: s.section_inset * 2. + s.layout_gap,
            icon_size_sm: icon_sm,
            icon_size_md: icon_md,
            icon_size_lg: icon_lg,
            icon_size_xl,
            target_min: choice.target,
            switch_track_height: choice.switch_track,
            switch_thumb_size: choice.switch_thumb,
            table_inset,
            table_row,
            control_height_3xs: 0.,
            control_height_2xs: 0.,
            control_height_xl: 0.,
            control_height_2xl: 0.,
            row_code: 0.,
            row_2xs: 0.,
            row_xs: 0.,
            row_sm: 0.,
            row_md: 0.,
            row_lg: 0.,
        }
        .with_introduced_steps(density)
    }

    pub fn control_inset(&self, density: Density) -> Pixels {
        px(self.control_insets.get(density))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::DesignSystemBundle;

    #[test]
    fn legacy_motion_defaults_match_the_bundled_specifications() {
        let tokens = DesignSystemBundle::bundled().primary.tokens;
        let motion = tokens.motion.as_ref().expect("bundled motion specifications");
        for level in MotionLevel::ALL {
            assert_eq!(motion.get(level), MotionSpec::default_for(level), "{level:?}");
        }
    }

    #[test]
    fn the_four_levels_are_a_progression() {
        let specs = MotionLevel::ALL.map(MotionSpec::default_for);
        let settle = |s: &MotionSpec| s.settle_spring.map_or(0, |n| SpringSpec::default_for(n).settle_ms);
        let pop = |s: &MotionSpec| s.pop_spring.map_or(0., |n| SpringSpec::default_for(n).bounce);
        for pair in specs.windows(2) {
            let (lower, higher) = (&pair[0], &pair[1]);
            assert!(higher.press_scale < lower.press_scale);
            // Distances stay small: the lift is the same at tactile and
            // expressive, so it only never shrinks.
            assert!(higher.hover_lift_px >= lower.hover_lift_px);
            assert!(higher.arrival_rise_px() >= lower.arrival_rise_px());
            assert!(higher.sheen_opacity > lower.sheen_opacity);
            assert!(higher.glow_opacity > lower.glow_opacity);
            assert!(higher.press_duration_ms > lower.press_duration_ms);
            assert!(higher.slide_duration_ms > lower.slide_duration_ms);
            assert!(higher.spring_overshoot > lower.spring_overshoot);
            assert!(higher.celebration_particles > lower.celebration_particles);
            assert!(higher.stagger_ms > lower.stagger_ms);
            assert!(settle(higher) > settle(lower));
            assert!(pop(higher) > pop(lower));
            // The press curve's overshoot handle rises with the level, as on the web.
            assert!(higher.spring_easing.unwrap()[1] > lower.spring_easing.unwrap()[1]);
            // Flourishes start at expressive or playful: off below, so they
            // only never shrink.
            assert!(higher.release_overshoot >= lower.release_overshoot);
            assert!(higher.wiggle_deg >= lower.wiggle_deg);
            assert!(higher.blink_opacity >= lower.blink_opacity);
            assert!(higher.jump_scale >= lower.jump_scale);
            assert!(higher.success_burst >= lower.success_burst);
        }
        assert_eq!(specs[0].settle_spring, None);
        assert_eq!(specs.map(|s| s.arrival_rise_px()), [0., 4., 4., 6.]);
        // The overshoot is the travel spring's bounce.
        for spec in &specs[1..] {
            assert_eq!(spec.spring_overshoot, SpringSpec::default_for(spec.settle_spring.unwrap()).bounce);
        }
    }

    #[test]
    fn each_level_that_moves_pops_on_a_spring_of_its_own_and_calm_on_none() {
        let pops = MotionLevel::ALL.map(|level| MotionSpec::default_for(level).pop_spring);
        assert_eq!(
            pops,
            [None, Some(SpringName::PopSoft), Some(SpringName::Pop), Some(SpringName::PopWild)]
        );
        let peak = |name: SpringName| {
            let spring = SpringSpec::default_for(name);
            (0..=spring.settle_ms).map(|ms| spring.position(ms as f32 / 1000.)).fold(0., f32::max)
        };
        // Each pop rings more than the last and more than its level's travel spring.
        assert!(peak(SpringName::PopSoft) < peak(SpringName::Pop));
        assert!(peak(SpringName::Pop) < peak(SpringName::PopWild));
        for level in [MotionLevel::Tactile, MotionLevel::Expressive, MotionLevel::Playful] {
            let spec = MotionSpec::default_for(level);
            assert!(peak(spec.pop_spring.unwrap()) > peak(spec.settle_spring.unwrap()), "{level:?}");
        }
        // The solver's settle times, as the web's `--reddb-spring-<name>-duration`.
        assert_eq!(
            SpringName::ALL.map(|name| SpringSpec::default_for(name).settle_ms),
            [360, 440, 590, 570, 290, 460, 840]
        );
    }

    #[test]
    fn flourishes_are_off_at_calm_and_under_reduced_motion() {
        for level in MotionLevel::ALL {
            let spec = MotionSpec::default_for(level.resolve(true));
            assert_eq!(spec.pop_spring, None);
            assert_eq!(
                (spec.release_overshoot, spec.wiggle_deg, spec.blink_opacity, spec.jump_scale, spec.success_burst),
                (0., 0., 0., 0., false)
            );
        }
        let tactile = MotionSpec::default_for(MotionLevel::Tactile);
        assert_eq!((tactile.release_overshoot, tactile.wiggle_deg, tactile.blink_opacity), (0., 0., 0.));
        // Expressive has the softer subset; only playful wiggles.
        let expressive = MotionSpec::default_for(MotionLevel::Expressive);
        assert_eq!(expressive.wiggle_deg, 0.);
        assert!(expressive.release_overshoot > 0. && expressive.success_burst);
        assert_eq!(MotionSpec::default_for(MotionLevel::Playful).wiggle_deg, 6.);
    }

    #[test]
    fn a_document_older_than_the_pop_spring_reads_the_level_defaults() {
        let level = r#"{"press_scale":0.84,"hover_lift_px":8,"sheen_opacity":0.6,"glow_opacity":0.55,
            "press_duration_ms":220,"slide_duration_ms":340,"spring_easing":"cubic-bezier(0.3, 2.2, 0.45, 1)",
            "spring_overshoot":0.62,"celebration_particles":90,"settle_spring":"springy","stagger_ms":80}"#;
        let calm = r#"{"press_scale":1,"hover_lift_px":0,"sheen_opacity":0,"glow_opacity":0,
            "press_duration_ms":0,"slide_duration_ms":0,"spring_easing":"cubic-bezier(0.2, 0, 0, 1)",
            "spring_overshoot":0,"celebration_particles":0,"settle_spring":null,"stagger_ms":0}"#;
        let json = format!(r#"{{"calm":{calm},"tactile":{level},"expressive":{level},"playful":{level}}}"#);
        let motions: Motions = serde_json::from_str(&json).expect("an older motion document");
        let playful = motions.get(MotionLevel::Playful);
        // What it delivered stays; what it lacks comes from the defaults.
        assert_eq!(playful.press_scale, 0.84);
        assert_eq!(playful.pop_spring, Some(SpringName::PopWild));
        assert_eq!(playful.wiggle_deg, 6.);
        assert_eq!(motions.get(MotionLevel::Expressive).pop_spring, Some(SpringName::Pop));
        assert_eq!(motions.get(MotionLevel::Calm).pop_spring, None);
        let springs: Springs = serde_json::from_str(
            r#"{"snappy":{"feel_ms":260,"bounce":0.25,"stiffness":405.556,"damping":30.208,"settle_ms":360},
                "bouncy":{"feel_ms":420,"bounce":0.42,"stiffness":155.417,"damping":14.461,"settle_ms":740},
                "gentle":{"feel_ms":400,"bounce":0,"stiffness":171.347,"damping":26.18,"settle_ms":570}}"#,
        )
        .expect("an older springs document");
        assert_eq!(springs.get(SpringName::PopWild), SpringSpec::default_for(SpringName::PopWild));
        assert_eq!(springs.get(SpringName::Pop).settle_ms, 460);
    }

    #[test]
    fn reads_the_level_press_curve_from_css() {
        assert_eq!(
            parse_cubic_bezier("cubic-bezier(0.34, 1.56, 0.64, 1)"),
            Some([0.34, 1.56, 0.64, 1.])
        );
        assert_eq!(parse_cubic_bezier("linear(0, 1)"), None);
        assert_eq!(parse_cubic_bezier("cubic-bezier(0.2, 0, 1)"), None);
    }

    #[test]
    fn loaders_never_rest_steady_at_calm_and_pulse_when_reduced() {
        assert_eq!(LoopMotion::resolve(MotionLevel::Calm, false), LoopMotion::Steady);
        for level in MotionLevel::ALL {
            assert_eq!(LoopMotion::resolve(level, true), LoopMotion::Pulse);
        }
        for level in [MotionLevel::Tactile, MotionLevel::Expressive, MotionLevel::Playful] {
            assert_eq!(LoopMotion::resolve(level, false), LoopMotion::Lively);
        }
        assert_eq!(LoopMotion::pulse_opacity(0.), 1.);
        assert!((LoopMotion::pulse_opacity(0.5) - 0.5).abs() < 1e-6);
    }

    #[test]
    fn reduced_motion_overrides_each_level_without_losing_the_request() {
        for level in MotionLevel::ALL {
            assert_eq!(level.resolve(true), MotionLevel::Calm);
            assert_eq!(level.resolve(false), level);
        }
    }

    #[test]
    fn exports_both_schemes_with_the_requested_palette() {
        let bundle = DesignSystemBundle::bundled().primary;
        let tokens = bundle.tokens;
        assert!(!bundle.themes[0].mode.is_dark());
        assert!(bundle.themes[1].mode.is_dark());
        let (light, dark) = match bundle.source.direction {
            crate::ThemeDirection::Application => (0xffffffff, 0x141417ff),
            crate::ThemeDirection::Marketing => (0xf4f5f7ff, 0x07080aff),
            crate::ThemeDirection::Article => (0xf4f5f7ff, 0x141417ff),
        };
        assert_eq!(tokens.palette(Scheme::Light).canvas.0, light);
        assert_eq!(tokens.palette(Scheme::Dark).canvas.0, dark);
        assert_eq!(
            tokens.palette(Scheme::Light).primary.0,
            tokens.palette(Scheme::Dark).primary.0
        );
    }

    #[test]
    fn all_four_local_densities_resolve_to_distinct_tokenized_geometry() {
        let tokens = DesignSystemBundle::bundled().primary.tokens;
        assert_eq!(
            Density::ALL.map(|density| tokens.spacing(density).row),
            [24., 28., 32., 40.]
        );
        assert_eq!(
            Density::ALL.map(|density| tokens.spacing(density).cell_inset),
            [12., 14., 16., 20.]
        );
        assert_eq!(
            Density::ALL.map(|density| tokens.spatial_roles(density).gap_sm),
            [2., 4., 4., 8.]
        );
        assert_eq!(
            Density::ALL.map(|density| tokens.spatial_roles(density).table_row),
            [28., 32., 40., 48.]
        );
        assert_eq!(
            Density::ALL.map(|density| tokens.spatial_roles(density).icon_size_xl),
            [20., 20., 24., 28.]
        );
        assert_eq!(
            Density::ALL.map(|density| tokens.spatial_roles(density).section_gap),
            [40., 48., 64., 96.]
        );
    }
}

/// The size steps and row roles each stop shipped with (#1027), for a delivery older
/// than them: a field a delivery does not carry reads 0 and takes its value here.
fn fill_introduced_steps(roles: &mut SpatialRoles, density: Density) {
    let i = match density {
        Density::Tiny => 0,
        Density::Compact => 1,
        Density::Comfortable => 2,
        Density::Spacious => 3,
    };
    let fill = |value: &mut f32, steps: [f32; 4]| {
        if *value == 0. {
            *value = steps[i];
        }
    };
    fill(&mut roles.control_height_3xs, [14., 16., 16., 20.]);
    fill(&mut roles.control_height_2xs, [16., 18., 18., 22.]);
    fill(&mut roles.control_height_xl, [32., 40., 44., 56.]);
    fill(&mut roles.control_height_2xl, [36., 44., 48., 64.]);
    fill(&mut roles.row_code, [18., 20., 22., 24.]);
    fill(&mut roles.row_2xs, [20., 22., 24., 28.]);
    fill(&mut roles.row_xs, [22., 24., 28., 32.]);
    fill(&mut roles.row_sm, [24., 28., 32., 40.]);
    fill(&mut roles.row_md, [28., 32., 40., 48.]);
    fill(&mut roles.row_lg, [40., 48., 56., 72.]);
}

impl SpatialRoles {
    fn with_introduced_steps(mut self, density: Density) -> Self {
        fill_introduced_steps(&mut self, density);
        self
    }
}

/// The xs control height each stop shipped with, for a delivery older than the role.
fn introduced_control_height_xs(density: Density) -> f32 {
    match density {
        Density::Tiny => 16.,
        Density::Compact => 18.,
        Density::Comfortable => 20.,
        Density::Spacious => 24.,
    }
}
