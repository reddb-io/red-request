use crate::{Color, Scheme, tokens::Tokens};
use gpui_kit::component::theme::{ThemeConfig, ThemeSet};
use gpui_kit::{App, Image, ImageFormat, RenderImage};
use serde::Deserialize;
use std::{borrow::Cow, fmt, rc::Rc, sync::Arc};

/// Schema version of the native Design System export accepted by this crate.
pub const DESIGN_SYSTEM_SCHEMA_VERSION: u64 = 1;

/// Visual direction, independent of the scheme, density and requested motion.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeDirection {
    #[default]
    Application,
    Marketing,
    /// Long-form reading: documentation and a blog. Application's palette on
    /// paper, with a document's type ramp (a 16px body under a 30px title).
    Article,
}

impl ThemeDirection {
    /// The density this direction starts at while no region declares one.
    pub fn default_density(self) -> crate::Density {
        match self {
            Self::Application => crate::Density::Compact,
            Self::Marketing | Self::Article => crate::Density::Comfortable,
        }
    }
}

/// Provenance of the palette, spacing, typography and Brand assets.
#[derive(Debug, Deserialize)]
#[non_exhaustive]
pub struct DesignSystemSource {
    pub schema_version: u64,
    #[serde(default)]
    pub direction: ThemeDirection,
    pub revision: String,
    pub brand: String,
    pub reference_width: f32,
}

#[derive(Debug)]
#[non_exhaustive]
pub enum DesignSystemError {
    InvalidJson(serde_json::Error),
    UnsupportedSchema(u64),
    InvalidContract(String),
    InvalidBrand { asset: &'static str, detail: String },
    AlreadyInstalled,
}

impl fmt::Display for DesignSystemError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidJson(error) => write!(f, "invalid Design System JSON: {error}"),
            Self::UnsupportedSchema(version) => write!(
                f,
                "Design System schema {version} is unsupported (expected {DESIGN_SYSTEM_SCHEMA_VERSION})"
            ),
            Self::InvalidContract(detail) => write!(f, "invalid Design System contract: {detail}"),
            Self::InvalidBrand { asset, detail } => {
                write!(f, "invalid Brand asset {asset}: {detail}")
            }
            Self::AlreadyInstalled => {
                f.write_str("a Design System is already installed in this app")
            }
        }
    }
}

impl std::error::Error for DesignSystemError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::InvalidJson(error) => Some(error),
            _ => None,
        }
    }
}

/// Bytes from the Brand release that produced the Design System export.
///
/// Both fonts must match the families named in the export. The horizontal PNG
/// marks use the light and dark variant respectively. Use slices to embed the
/// assets in a binary, or pass owned vectors to load them from a directory.
/// The decoded Marks an installed Design System draws. They are decoded once at
/// install, so a Logo paints on its first frame instead of after an async decode.
pub(crate) struct InstalledMarks {
    pub(crate) marks: [Arc<RenderImage>; 2],
    pub(crate) symbols: Option<[Arc<RenderImage>; 2]>,
}

pub struct BrandAssets {
    fonts: Vec<Cow<'static, [u8]>>,
    marks: [Cow<'static, [u8]>; 2],
    symbols: Option<[Cow<'static, [u8]>; 2]>,
}

impl BrandAssets {
    pub fn new(
        sans_font: impl Into<Cow<'static, [u8]>>,
        mono_font: impl Into<Cow<'static, [u8]>>,
        light_mark: impl Into<Cow<'static, [u8]>>,
        dark_mark: impl Into<Cow<'static, [u8]>>,
    ) -> Self {
        Self {
            fonts: vec![sans_font.into(), mono_font.into()],
            marks: [light_mark.into(), dark_mark.into()],
            symbols: None,
        }
    }

    /// Adds the symbol-only PNG marks, black for light and white for dark, which a
    /// compact title bar pairs with a product name. Without them
    /// [crate::Appearance::brand_symbol_at] draws only the reserved space.
    pub fn symbol_marks(
        mut self,
        light: impl Into<Cow<'static, [u8]>>,
        dark: impl Into<Cow<'static, [u8]>>,
    ) -> Self {
        self.symbols = Some([light.into(), dark.into()]);
        self
    }

    /// Adds more faces of the two families, such as static weights of a family
    /// whose variable face the platform cannot instance. A face loaded here
    /// answers its own weight; the faces passed to [Self::new] answer the rest.
    pub fn faces(mut self, faces: impl IntoIterator<Item = impl Into<Cow<'static, [u8]>>>) -> Self {
        self.fonts.extend(faces.into_iter().map(Into::into));
        self
    }

    /// The Brand files delivered with the crate.
    ///
    /// Both families load as one static face per weight the components set
    /// (400, 500, 600 and 700), each named exactly as the theme names its family.
    /// The pinned variable Space Grotesk names itself "Space Grotesk Light", so
    /// GPUI on Windows never matched it and drew every weight in the fallback face.
    /// The sans also loads once per tracking a type role uses, as its own family.
    pub fn bundled() -> Self {
        Self::new(
            include_bytes!("../assets/fonts/SpaceGrotesk-Regular.ttf").as_slice(),
            include_bytes!("../assets/fonts/JetBrainsMono-Regular.ttf").as_slice(),
            // The Brand's 128px-tall lockups, drawn downscaled, so a 32px Logo stays
            // sharp on a 2× or 4× display.
            include_bytes!("../assets/reddb-horizontal-color-h128.png").as_slice(),
            include_bytes!("../assets/reddb-horizontal-inverse-h128.png").as_slice(),
        )
        .faces([
            include_bytes!("../assets/fonts/SpaceGrotesk-Medium.ttf").as_slice(),
            include_bytes!("../assets/fonts/SpaceGrotesk-SemiBold.ttf").as_slice(),
            include_bytes!("../assets/fonts/SpaceGrotesk-Bold.ttf").as_slice(),
            include_bytes!("../assets/fonts/JetBrainsMono-Medium.ttf").as_slice(),
            include_bytes!("../assets/fonts/JetBrainsMono-SemiBold.ttf").as_slice(),
            include_bytes!("../assets/fonts/JetBrainsMono-Bold.ttf").as_slice(),
            // The sans once per tracking a type role uses ("Space Grotesk Tight",
            // "Tighter" and "Spaced"): GPUI has no letter-spacing, so the advances
            // carry it. scripts/producer/gpui-font-instances.py writes them. The
            // wide tracking is "Spaced", never "Wide": DirectWrite reads "Wide" in a
            // family name as a stretch keyword and would match no face.
            include_bytes!("../assets/fonts/SpaceGroteskTight-Regular.ttf").as_slice(),
            include_bytes!("../assets/fonts/SpaceGroteskTight-Medium.ttf").as_slice(),
            include_bytes!("../assets/fonts/SpaceGroteskTight-SemiBold.ttf").as_slice(),
            include_bytes!("../assets/fonts/SpaceGroteskTight-Bold.ttf").as_slice(),
            include_bytes!("../assets/fonts/SpaceGroteskTighter-Regular.ttf").as_slice(),
            include_bytes!("../assets/fonts/SpaceGroteskTighter-Medium.ttf").as_slice(),
            include_bytes!("../assets/fonts/SpaceGroteskTighter-SemiBold.ttf").as_slice(),
            include_bytes!("../assets/fonts/SpaceGroteskTighter-Bold.ttf").as_slice(),
            include_bytes!("../assets/fonts/SpaceGroteskSpaced-Regular.ttf").as_slice(),
            include_bytes!("../assets/fonts/SpaceGroteskSpaced-Medium.ttf").as_slice(),
            include_bytes!("../assets/fonts/SpaceGroteskSpaced-SemiBold.ttf").as_slice(),
            include_bytes!("../assets/fonts/SpaceGroteskSpaced-Bold.ttf").as_slice(),
        ])
        .symbol_marks(
            include_bytes!("../assets/reddb-symbol-black-64.png").as_slice(),
            include_bytes!("../assets/reddb-symbol-white-64.png").as_slice(),
        )
    }

    pub(crate) fn install(self, cx: &App) -> Result<InstalledMarks, DesignSystemError> {
        let decode = |bytes: Cow<'static, [u8]>, asset: &'static str| {
            Image::from_bytes(ImageFormat::Png, bytes.into_owned())
                .to_image_data(cx.svg_renderer())
                .map_err(|error| DesignSystemError::InvalidBrand {
                    asset,
                    detail: error.to_string(),
                })
        };
        let [light, dark] = self.marks;
        let marks = [decode(light, "light mark")?, decode(dark, "dark mark")?];
        let symbols = match self.symbols {
            Some([light, dark]) => Some([decode(light, "light symbol")?, decode(dark, "dark symbol")?]),
            None => None,
        };
        cx.text_system()
            .add_fonts(self.fonts)
            .map_err(|error| DesignSystemError::InvalidBrand {
                asset: "fonts",
                detail: error.to_string(),
            })?;
        Ok(InstalledMarks { marks, symbols })
    }
}

#[derive(Deserialize)]
pub struct WorkspaceColors {
    pub edge: Color,
    pub focus: Color,
    /// A control's edge at rest where its fill identifies it (a filled Input);
    /// `edge` returns under the pointer or with focus. See [Self::edge_subtle].
    #[serde(default)]
    edge_subtle: Option<Color>,
}

impl WorkspaceColors {
    /// The quiet resting edge of a filled control, or `edge` where the export has none.
    pub fn edge_subtle(&self) -> Color {
        self.edge_subtle.unwrap_or(self.edge)
    }
}

#[derive(Deserialize)]
pub(crate) struct WorkspaceRoles {
    pub(crate) light: WorkspaceColors,
    pub(crate) dark: WorkspaceColors,
}

#[derive(Deserialize)]
struct Export {
    #[serde(flatten)]
    source: DesignSystemSource,
    #[serde(flatten)]
    tokens: Tokens,
    workspace_colors: WorkspaceRoles,
    gpui_theme: ThemeSet,
}

/// A validated native export paired with its Brand assets.
/// Install it once with [crate::Appearance::install] before opening windows.
pub struct DesignSystemBundle {
    pub(crate) primary: ThemeProjection,
    /// The other directions the delivery carries, each distinct from the primary.
    pub(crate) alternates: Vec<ThemeProjection>,
    pub(crate) brand: BrandAssets,
}

pub(crate) struct ThemeProjection {
    pub(crate) source: DesignSystemSource,
    pub(crate) tokens: Tokens,
    pub(crate) themes: [Rc<ThemeConfig>; 2],
    pub(crate) workspace: WorkspaceRoles,
}

impl DesignSystemBundle {
    pub fn bundled() -> Self {
        Self::from_json(
            include_str!("../assets/tokens.json"),
            BrandAssets::bundled(),
        )
        .expect("valid embedded RedDB Design System")
    }

    /// Decode the native JSON export. Checks both themes, the four density
    /// levels and shared color roles before touching GPUI application state.
    ///
    /// The other directions arrive as `alternate_theme` (one) or
    /// `alternate_themes` (any number); an export may carry either or both.
    pub fn from_json(json: &str, brand: BrandAssets) -> Result<Self, DesignSystemError> {
        let mut document: serde_json::Value =
            serde_json::from_str(json).map_err(DesignSystemError::InvalidJson)?;
        let mut others = Vec::new();
        if let Some(map) = document.as_object_mut() {
            if let Some(one) = map.remove("alternate_theme") {
                others.push(one);
            }
            match map.remove("alternate_themes") {
                Some(serde_json::Value::Array(many)) => others.extend(many),
                Some(_) => {
                    return Err(DesignSystemError::InvalidContract(
                        "alternate_themes must be an array".into(),
                    ));
                }
                None => {}
            }
        }
        let primary = ThemeProjection::decode(document)?;
        let alternates = others
            .into_iter()
            .map(ThemeProjection::decode)
            .collect::<Result<Vec<_>, _>>()?;
        let base = &primary.source;
        for (index, other) in alternates.iter().enumerate() {
            let next = &other.source;
            let repeated = base.direction == next.direction
                || alternates[..index]
                    .iter()
                    .any(|earlier| earlier.source.direction == next.direction);
            if repeated
                || base.revision != next.revision
                || base.brand != next.brand
                || base.reference_width != next.reference_width
            {
                return Err(DesignSystemError::InvalidContract(
                    "theme directions must differ and share the same release, brand and reference width".into(),
                ));
            }
        }
        Ok(Self {
            primary,
            alternates,
            brand,
        })
    }

    /// Whether this delivery carries `direction`, as its primary or as an alternate.
    pub fn has_direction(&self, direction: ThemeDirection) -> bool {
        self.primary.source.direction == direction
            || self
                .alternates
                .iter()
                .any(|theme| theme.source.direction == direction)
    }

    pub fn source(&self) -> &DesignSystemSource {
        &self.primary.source
    }
}

impl ThemeProjection {
    fn decode(document: serde_json::Value) -> Result<Self, DesignSystemError> {
        let version = document["schema_version"].as_u64().ok_or_else(|| {
            DesignSystemError::InvalidContract("schema_version is required".into())
        })?;
        if version != DESIGN_SYSTEM_SCHEMA_VERSION {
            return Err(DesignSystemError::UnsupportedSchema(version));
        }
        let export: Export =
            serde_json::from_value(document).map_err(DesignSystemError::InvalidJson)?;
        let Export {
            source,
            tokens,
            workspace_colors: workspace,
            gpui_theme,
        } = export;
        if source.revision.trim().is_empty()
            || source.brand.trim().is_empty()
            || !source.reference_width.is_finite()
            || source.reference_width <= 0.
        {
            return Err(DesignSystemError::InvalidContract(
                "revision, brand and reference_width are required".into(),
            ));
        }
        tokens
            .validate()
            .map_err(DesignSystemError::InvalidContract)?;

        let [first, second] = gpui_theme.themes.try_into().map_err(|_| invalid_modes())?;
        let themes = match (first.mode.is_dark(), second.mode.is_dark()) {
            (false, true) => [first, second],
            (true, false) => [second, first],
            _ => return Err(invalid_modes()),
        };
        for (scheme, theme, roles) in [
            (Scheme::Light, &themes[0], &workspace.light),
            (Scheme::Dark, &themes[1], &workspace.dark),
        ] {
            validate_theme(theme, &tokens, roles, scheme)?;
        }
        Ok(Self {
            source,
            tokens,
            themes: themes.map(Rc::new),
            workspace,
        })
    }
}

fn invalid_modes() -> DesignSystemError {
    DesignSystemError::InvalidContract("gpui_theme needs one light theme and one dark theme".into())
}

fn validate_theme(
    theme: &ThemeConfig,
    tokens: &Tokens,
    roles: &WorkspaceColors,
    scheme: Scheme,
) -> Result<(), DesignSystemError> {
    let t = tokens.typography();
    if theme
        .font_family
        .as_deref()
        .is_none_or(|name| name.trim().is_empty())
        || theme
            .mono_font_family
            .as_deref()
            .is_none_or(|name| name.trim().is_empty())
        || theme.font_size != Some(t.body)
        || theme.mono_font_size != Some(t.code)
        || theme.radius.map(|radius| radius as f32) != Some(t.radius)
        || theme.radius_lg.map(|radius| radius as f32) != Some(t.panel_radius)
    {
        return Err(DesignSystemError::InvalidContract(format!(
            "font families, sizes and radii must match the {} GPUI theme",
            scheme.key()
        )));
    }
    let p = tokens.palette(scheme);
    let colors = &theme.colors;
    for (name, value, expected) in [
        ("background", colors.background.as_deref(), p.canvas),
        ("foreground", colors.foreground.as_deref(), p.ink),
        ("border", colors.border.as_deref(), p.border),
        ("input.border", colors.input.as_deref(), roles.edge),
        ("ring", colors.ring.as_deref(), roles.focus),
        ("primary.background", colors.primary.as_deref(), p.primary),
        (
            "primary.foreground",
            colors.primary_foreground.as_deref(),
            p.on_primary,
        ),
        (
            "selection.background",
            colors.selection.as_deref(),
            p.selected,
        ),
    ] {
        if value.and_then(Color::from_hex) != Some(expected) {
            return Err(DesignSystemError::InvalidContract(format!(
                "{} GPUI color {name} must match its semantic token",
                scheme.key()
            )));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_exports_and_mismatched_alternates() {
        let mut json: serde_json::Value =
            serde_json::from_str(include_str!("../assets/tokens.json")).unwrap();
        let object = json.as_object_mut().unwrap();
        // A legacy export predates every alternate: drop the single one and the list.
        object.remove("alternate_theme");
        object.remove("alternate_themes");
        object.remove("direction");
        let load = |doc: &serde_json::Value| {
            DesignSystemBundle::from_json(&doc.to_string(), BrandAssets::bundled())
        };
        let old = load(&json).unwrap();
        assert_eq!(old.source().direction, ThemeDirection::Application);
        assert!(old.alternates.is_empty());

        let single = json.clone();
        json["alternate_theme"] = single.clone();
        assert!(load(&json).is_err());
        json["alternate_theme"]["direction"] = "marketing".into();
        json["alternate_theme"]["revision"] = "mismatched".into();
        assert!(load(&json).is_err());

        // Any number of further directions, each distinct.
        let mut many = single.clone();
        let mut marketing = single.clone();
        marketing["direction"] = "marketing".into();
        let mut article = single;
        article["direction"] = "article".into();
        many["alternate_themes"] = serde_json::Value::Array(vec![marketing, article.clone()]);
        let bundle = load(&many).unwrap();
        assert_eq!(bundle.alternates.len(), 2);
        assert!(bundle.has_direction(ThemeDirection::Article));
        assert!(bundle.has_direction(ThemeDirection::Marketing));
        many["alternate_themes"] = serde_json::Value::Array(vec![article.clone(), article]);
        assert!(load(&many).is_err());
    }
}
