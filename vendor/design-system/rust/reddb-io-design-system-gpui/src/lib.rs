//! RedDB tokens, brand assets and application components for GPUI.

/// Scoped observation and input for opted-in GPUI windows.
#[cfg(feature = "test-support")]
pub mod automation;
/// Semantic controls and typography used by the App and Data kits.
pub mod base;
use base::focus::KitFocusRing as _;
mod design_system;
mod plane;
include!("kits.rs");
/// Generated renderer-agnostic Component Specs.
pub mod specs;
mod tokens;

pub use design_system::{
    BrandAssets, DESIGN_SYSTEM_SCHEMA_VERSION, DesignSystemBundle, DesignSystemError, ThemeDirection,
    DesignSystemSource, WorkspaceColors,
};
/// GPUI and GPUI Kit types at the version used by this crate.
pub use gpui_kit as gpui;
pub use plane::{Plane, PlaneScope, on_plane};
pub use tokens::{
    Color, ContainerStep, Density, Elevation, LoopMotion, MotionLevel, MotionSpec, Palette, Scheme, SeriesRole,
    ShadowStep, Spacing, SpatialRoles, SpringName, SpringSpec,
};

use gpui_kit::component::{
    Icon, Selectable, Sizable, Size, WindowExt,
    button::{Button, ButtonRounded, ButtonVariants},
    input::{Editor, EditorState, GutterStyle, Input, InputState},
    theme::{Theme, ThemeConfig},
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, AssetSource, Div, ElementId, Entity, Focusable, FontWeight, Global,
    InteractiveElement, IntoElement, ObjectFit, ParentElement, Pixels, RenderImage, Result as GpuiResult,
    SharedString, StatefulInteractiveElement as _, Styled, StyledImage, TestSupportExt, Window,
    div, img, px, transparent_black,
};
use std::{borrow::Cow, cell::Cell, rc::Rc, sync::Arc};

/// Inline-buffered child list avoiding heap allocation for containers with <= 4 children.
pub(crate) type Children = smallvec::SmallVec<[AnyElement; 4]>;

const BUNDLED_ICONS: &[(&str, &[u8])] = &[
    ("reddb/icons/arrow-left-from-line.svg", include_bytes!("../assets/icons/arrow-left-from-line.svg")),
    ("reddb/icons/arrow-right-from-line.svg", include_bytes!("../assets/icons/arrow-right-from-line.svg")),
    ("reddb/icons/check.svg", include_bytes!("../assets/icons/check.svg")),
    ("reddb/icons/chevron-down.svg", include_bytes!("../assets/icons/chevron-down.svg")),
    ("reddb/icons/chevron-left.svg", include_bytes!("../assets/icons/chevron-left.svg")),
    ("reddb/icons/chevron-right.svg", include_bytes!("../assets/icons/chevron-right.svg")),
    ("reddb/icons/chevron-up.svg", include_bytes!("../assets/icons/chevron-up.svg")),
    ("reddb/icons/code.svg", include_bytes!("../assets/icons/code.svg")),
    ("reddb/icons/copy.svg", include_bytes!("../assets/icons/copy.svg")),
    ("reddb/icons/database.svg", include_bytes!("../assets/icons/database.svg")),
    ("reddb/icons/external-link.svg", include_bytes!("../assets/icons/external-link.svg")),
    ("reddb/icons/eye.svg", include_bytes!("../assets/icons/eye.svg")),
    ("reddb/icons/folder.svg", include_bytes!("../assets/icons/folder.svg")),
    ("reddb/icons/funnel.svg", include_bytes!("../assets/icons/funnel.svg")),
    ("reddb/icons/funnel-x.svg", include_bytes!("../assets/icons/funnel-x.svg")),
    ("reddb/icons/home.svg", include_bytes!("../assets/icons/home.svg")),
    ("reddb/icons/loader.svg", include_bytes!("../assets/icons/loader.svg")),
    ("reddb/icons/reddb-field.svg", include_bytes!("../assets/icons/reddb-field.svg")),
    ("reddb/icons/reddb-field-outline.svg", include_bytes!("../assets/icons/reddb-field-outline.svg")),
    ("reddb/icons/maximize.svg", include_bytes!("../assets/icons/maximize.svg")),
    ("reddb/icons/menu.svg", include_bytes!("../assets/icons/menu.svg")),
    ("reddb/icons/mic.svg", include_bytes!("../assets/icons/mic.svg")),
    ("reddb/icons/pencil.svg", include_bytes!("../assets/icons/pencil.svg")),
    ("reddb/icons/play.svg", include_bytes!("../assets/icons/play.svg")),
    ("reddb/icons/plug.svg", include_bytes!("../assets/icons/plug.svg")),
    ("reddb/icons/plus.svg", include_bytes!("../assets/icons/plus.svg")),
    ("reddb/icons/refresh.svg", include_bytes!("../assets/icons/refresh.svg")),
    ("reddb/icons/restore.svg", include_bytes!("../assets/icons/restore.svg")),
    ("reddb/icons/search.svg", include_bytes!("../assets/icons/search.svg")),
    ("reddb/icons/send.svg", include_bytes!("../assets/icons/send.svg")),
    ("reddb/icons/settings.svg", include_bytes!("../assets/icons/settings.svg")),
    ("reddb/icons/sliders-horizontal.svg", include_bytes!("../assets/icons/sliders-horizontal.svg")),
    ("reddb/icons/info.svg", include_bytes!("../assets/icons/info.svg")),
    ("reddb/icons/triangle-alert.svg", include_bytes!("../assets/icons/triangle-alert.svg")),
    ("reddb/icons/circle-alert.svg", include_bytes!("../assets/icons/circle-alert.svg")),
    ("reddb/icons/star.svg", include_bytes!("../assets/icons/star.svg")),
    ("reddb/icons/star-filled.svg", include_bytes!("../assets/icons/star-filled.svg")),
    ("reddb/icons/ellipsis.svg", include_bytes!("../assets/icons/ellipsis.svg")),
    ("reddb/icons/grip-vertical.svg", include_bytes!("../assets/icons/grip-vertical.svg")),
    ("reddb/icons/arrow-right.svg", include_bytes!("../assets/icons/arrow-right.svg")),
    ("reddb/icons/arrow-up.svg", include_bytes!("../assets/icons/arrow-up.svg")),
    ("reddb/icons/arrow-down.svg", include_bytes!("../assets/icons/arrow-down.svg")),
    ("reddb/icons/table.svg", include_bytes!("../assets/icons/table.svg")),
    ("reddb/icons/trash.svg", include_bytes!("../assets/icons/trash.svg")),
    ("reddb/icons/window-maximize.svg", include_bytes!("../assets/icons/window-maximize.svg")),
    ("reddb/icons/window-minimize.svg", include_bytes!("../assets/icons/window-minimize.svg")),
    ("reddb/icons/window-restore.svg", include_bytes!("../assets/icons/window-restore.svg")),
    ("reddb/icons/x.svg", include_bytes!("../assets/icons/x.svg")),
];

/// Zero-allocation static `AssetSource` serving the RedDB Design System's bundled
/// icons (`reddb/icons/*.svg`) and delegating other paths to GPUI Kit on desktop.
///
/// Always prefer registering `reddb_design_system_gpui::Assets` (or wrapping your own
/// application icons with [`Assets::with_custom`]) over `Icon::default().data(bytes)`,
/// which copies bytes into an `Arc` and hashes the payload on every frame.
#[derive(Clone, Copy, Debug, Default)]
pub struct Assets;

impl Assets {
    /// Composes an application's own static `AssetSource` ahead of the Design System
    /// and GPUI Kit icons so every icon resolves via cached static paths.
    pub fn with_custom<A: AssetSource>(custom: A) -> CompositeAssets<A> {
        CompositeAssets { custom }
    }
}

impl AssetSource for Assets {
    fn load(&self, path: &str) -> GpuiResult<Option<Cow<'static, [u8]>>> {
        if let Some((_, bytes)) = BUNDLED_ICONS.iter().find(|(key, _)| *key == path) {
            return Ok(Some(Cow::Borrowed(bytes)));
        }
        // The kit's web fallback fetches loose icons over HTTP. The guide is a
        // self-contained build. Additional assets can still be supplied via with_custom.
        #[cfg(target_family = "wasm")]
        return Ok(None);
        #[cfg(not(target_family = "wasm"))]
        gpui::assets::Assets.load(path)
    }

    fn list(&self, path: &str) -> GpuiResult<Vec<SharedString>> {
        let out: Vec<SharedString> = BUNDLED_ICONS
            .iter()
            .filter_map(|(key, _)| key.starts_with(path).then(|| SharedString::from(*key)))
            .collect();
        #[cfg(not(target_family = "wasm"))]
        let mut out = out;
        #[cfg(not(target_family = "wasm"))]
        if let Ok(mut kit) = gpui::assets::Assets.list(path) {
            out.append(&mut kit);
        }
        Ok(out)
    }
}

/// An `AssetSource` that resolves application-provided assets first, then falls back
/// to [`Assets`] (RedDB bundled icons + GPUI Kit icons).
pub struct CompositeAssets<A: AssetSource> {
    custom: A,
}

impl<A: AssetSource> AssetSource for CompositeAssets<A> {
    fn load(&self, path: &str) -> GpuiResult<Option<Cow<'static, [u8]>>> {
        if let Ok(Some(bytes)) = self.custom.load(path) {
            return Ok(Some(bytes));
        }
        Assets.load(path)
    }

    fn list(&self, path: &str) -> GpuiResult<Vec<SharedString>> {
        let mut out = self.custom.list(path).unwrap_or_default();
        if let Ok(mut ds) = Assets.list(path) {
            out.append(&mut ds);
        }
        Ok(out)
    }
}

/// Runs a desktop application with the bundled Design System and GPUI Kit assets.
///
/// The launch callback receives the installed appearance before opening windows.
/// Use [Appearance::initialize] with a custom GPUI application builder when the
/// application supplies its own asset source (wrap it with [`Assets::with_custom`]).
#[cfg(not(any(target_os = "ios", target_os = "android")))]
pub fn run(initial_scheme: Scheme, launch: impl FnOnce(&mut App, Appearance) + 'static) {
    gpui::application()
        .with_assets(Assets)
        .run(move |cx| {
            let appearance = Appearance::initialize(cx, initial_scheme);
            launch(cx, appearance);
        });
}

struct DesignSystem {
    scheme: Cell<Scheme>,
    direction: Cell<ThemeDirection>,
    primary: design_system::ThemeProjection,
    alternates: Vec<design_system::ThemeProjection>,
    marks: [Arc<RenderImage>; 2],
    symbols: Option<[Arc<RenderImage>; 2]>,
}

// Retained controls and regional Appearance clones share the same selector.
// Both projections live for the whole application, including across a repaint.
impl std::ops::Deref for DesignSystem {
    type Target = design_system::ThemeProjection;
    fn deref(&self) -> &Self::Target {
        self.alternates
            .iter()
            .find(|theme| theme.source.direction == self.direction.get())
            .unwrap_or(&self.primary)
    }
}

struct InstalledAppearance(Appearance);

impl Global for InstalledAppearance {}

/// Region chrome treatment for composed children.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Chrome {
    /// Standalone component with its default outer boundary and inset.
    #[default]
    Default,
    /// Embedded inside a parent container (popover, card, toolbar) without duplicate outer chrome.
    Bare,
}

/// Surrounding elevation surface declared by an enclosing region.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Surface {
    #[default]
    Base,
    Raised,
    Sunken,
    Overlay,
}

/// Inheritable control height step for controls composed inside a group or
/// toolbar: eight steps relative to Density, `ThreeXs` (the web's `3xs`) to `TwoXl`
/// (`2xl`). At Tiny they are 14, 16, 20, 22, 24, 28, 32 and 36px.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ControlSize {
    ThreeXs,
    TwoXs,
    Xs,
    Sm,
    #[default]
    Md,
    Lg,
    Xl,
    TwoXl,
}

/// An application-wide color scheme paired with density and composition context
/// scoped to the surface.
///
/// Clone it for another window, or use [Self::region] to override density for a
/// subtree. Every clone observes changes to the application color scheme.
#[derive(Clone)]
pub struct Appearance {
    system: Rc<DesignSystem>,
    /// The declared density. `None` follows the direction's starting density.
    density: Option<Density>,
    motion: MotionLevel,
    reduced_motion: bool,
    chrome: Chrome,
    surface: Surface,
    control_size: ControlSize,
    filter_controls: bool,
    /// The size of the settings part around, which a Card or a Toolbar inside does not change.
    settings_size: Option<base::FieldSize>,
}

/// The Brand's letter spacing (`--reddb-letter-spacing-*`), as the web's `tracking-*`.
/// GPUI has no letter-spacing: each one is a face of the sans whose advances carry it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LetterSpacing {
    Normal,
    Tight,
    Tighter,
    Wide,
}

/// What a piece of text is. A role carries its size, line height, weight and family.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TextRole {
    Body,
    Caption,
    /// Names a control or a reading.
    Label,
    Code,
    Heading,
    Title,
    /// The largest reading: a hero headline or a headline metric, tracked
    /// tighter than the title in the Marketing Theme.
    Display,
    /// A tag or a counter: an HTTP method, a status code, a count. The Brand
    /// mono at 500, 10px at Tiny and the caption's 12px elsewhere.
    Tag,
    /// The micro-label above a section or a title: the caption's size at 500,
    /// tracked wide.
    Eyebrow,
}

/// Applies a text role whole, so a size never travels without its line height.
/// `tests/foundation.rs` refuses a bare `.text_size()` in a component.
pub(crate) trait TypeRole: Styled + Sized {
    fn type_role(self, appearance: &Appearance, role: TextRole) -> Self {
        let mut el = self
            .text_size(appearance.text_size(role))
            .line_height(appearance.text_line_height(role));
        if let Some(weight) = appearance.text_weight(role) {
            el = el.font_weight(weight);
        }
        el.font_family(appearance.text_family(role))
            .font_features(kerned())
    }

    /// The role on one line inside a chip, a key or a menu row, as the web's `leading-tight`.
    fn type_role_tight(self, appearance: &Appearance, role: TextRole) -> Self {
        self.type_role(appearance, role)
            .line_height(Appearance::whole_line(appearance.text_size(role), appearance.tight_line_height()))
    }

    /// A supporting line a pixel under the caption, on a snug line, as the web's compact KpiCard
    /// sets its description: two of them stand beside a label and its figure.
    fn note_role(self, appearance: &Appearance) -> Self {
        let (size, line) = appearance.note_text();
        self.type_role(appearance, TextRole::Caption).text_size(size).line_height(line)
    }
}

impl<T: Styled> TypeRole for T {}

/// An arrow in sans copy, drawn, because Space Grotesk carries no `→`: the web's inline
/// `arrow-right` Icon at one em of `role`, in the ink its parent sets. Code-role text
/// keeps the glyph, which JetBrains Mono carries.
pub(crate) fn text_arrow(appearance: &Appearance, role: TextRole) -> gpui_kit::Div {
    div().flex().flex_none().child(IconName::ArrowRight.render(appearance.text_size(role)))
}

/// The face's own kerning, which the web applies by default (`font-kerning: auto`).
/// GPUI's DirectWrite shaper asks for ligatures only, so without it every pair the
/// font kerns, such as `Wa` or `AV`, sets wider than in the browser. Text inherits it
/// from the role that sets its family.
pub(crate) fn kerned() -> gpui_kit::FontFeatures {
    static KERN: std::sync::LazyLock<gpui_kit::FontFeatures> = std::sync::LazyLock::new(|| {
        gpui_kit::FontFeatures(Arc::new(vec![("kern".into(), 1)]))
    });
    KERN.clone()
}

/// The web's `numeric`: tabular, lining figures, so a column of readings or a delta
/// keeps its width as the digits change. A feature set replaces the one it inherits,
/// so it carries the face's kerning too.
pub(crate) fn tabular_figures() -> gpui_kit::FontFeatures {
    static TABULAR: std::sync::LazyLock<gpui_kit::FontFeatures> = std::sync::LazyLock::new(|| {
        gpui_kit::FontFeatures(Arc::new(vec![("kern".into(), 1), ("tnum".into(), 1), ("lnum".into(), 1)]))
    });
    TABULAR.clone()
}

#[derive(Clone, Copy)]
pub enum ButtonStyle {
    Primary,
    Outline,
    Segment { selected: bool },
}

/// The Design System's one icon vocabulary: every glyph the web `Icon` draws by
/// name (`BUILTIN_ICON_NAMES`), from the same Lucide geometry. It converts into
/// GPUI Kit's `Icon`, so any part that takes an icon takes an `IconName`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum IconName {
    Menu,
    ChevronDown,
    ArrowLeftFromLine,
    ArrowRightFromLine,
    X,
    Maximize,
    Restore,
    Mic,
    Eye,
    Pencil,
    Check,
    Copy,
    Trash,
    Plus,
    Refresh,
    ExternalLink,
    Search,
    Funnel,
    FunnelX,
    WindowMinimize,
    WindowMaximize,
    WindowRestore,
    Send,
    Home,
    Folder,
    Settings,
    ChevronLeft,
    ChevronRight,
    ChevronUp,
    Code,
    Database,
    Play,
    Plug,
    Loader,
    SlidersHorizontal,
    Info,
    TriangleAlert,
    CircleAlert,
    Star,
    StarFilled,
    Ellipsis,
    GripVertical,
    ArrowRight,
    ArrowUp,
    ArrowDown,
    Table,
}

impl IconName {
    /// Every glyph, in the web's `BUILTIN_ICON_NAMES` order.
    pub const ALL: [Self; 46] = [
        Self::Menu,
        Self::ChevronDown,
        Self::ArrowLeftFromLine,
        Self::ArrowRightFromLine,
        Self::X,
        Self::Maximize,
        Self::Restore,
        Self::Mic,
        Self::Eye,
        Self::Pencil,
        Self::Check,
        Self::Copy,
        Self::Trash,
        Self::Plus,
        Self::Refresh,
        Self::ExternalLink,
        Self::Search,
        Self::Funnel,
        Self::FunnelX,
        Self::WindowMinimize,
        Self::WindowMaximize,
        Self::WindowRestore,
        Self::Send,
        Self::Home,
        Self::Folder,
        Self::Settings,
        Self::ChevronLeft,
        Self::ChevronRight,
        Self::ChevronUp,
        Self::Code,
        Self::Database,
        Self::Play,
        Self::Plug,
        Self::Loader,
        Self::SlidersHorizontal,
        Self::Info,
        Self::TriangleAlert,
        Self::CircleAlert,
        Self::Star,
        Self::StarFilled,
        Self::Ellipsis,
        Self::GripVertical,
        Self::ArrowRight,
        Self::ArrowUp,
        Self::ArrowDown,
        Self::Table,
    ];

    pub(crate) fn check(size: Pixels) -> Icon {
        Self::Check.render(size)
    }

    pub(crate) fn eye() -> Icon {
        Self::Eye.into()
    }

    /// The glyph's web name, as `<Icon icon="…">` spells it.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Menu => "menu",
            Self::ChevronDown => "chevron-down",
            Self::ArrowLeftFromLine => "arrow-left-from-line",
            Self::ArrowRightFromLine => "arrow-right-from-line",
            Self::X => "x",
            Self::Maximize => "maximize",
            Self::Restore => "restore",
            Self::Mic => "mic",
            Self::Eye => "eye",
            Self::Pencil => "pencil",
            Self::Check => "check",
            Self::Copy => "copy",
            Self::Trash => "trash",
            Self::Plus => "plus",
            Self::Refresh => "refresh",
            Self::ExternalLink => "external-link",
            Self::Search => "search",
            Self::Funnel => "funnel",
            Self::FunnelX => "funnel-x",
            Self::WindowMinimize => "window-minimize",
            Self::WindowMaximize => "window-maximize",
            Self::WindowRestore => "window-restore",
            Self::Send => "send",
            Self::Home => "home",
            Self::Folder => "folder",
            Self::Settings => "settings",
            Self::ChevronLeft => "chevron-left",
            Self::ChevronRight => "chevron-right",
            Self::ChevronUp => "chevron-up",
            Self::Code => "code",
            Self::Database => "database",
            Self::Play => "play",
            Self::Plug => "plug",
            Self::Loader => "loader",
            Self::SlidersHorizontal => "sliders-horizontal",
            Self::Info => "info",
            Self::TriangleAlert => "triangle-alert",
            Self::CircleAlert => "circle-alert",
            Self::Star => "star",
            Self::StarFilled => "star-filled",
            Self::Ellipsis => "ellipsis",
            Self::GripVertical => "grip-vertical",
            Self::ArrowRight => "arrow-right",
            Self::ArrowUp => "arrow-up",
            Self::ArrowDown => "arrow-down",
            Self::Table => "table",
        }
    }

    /// Static asset path registered by [`Assets`].
    pub const fn path(self) -> &'static str {
        match self {
            Self::Menu => "reddb/icons/menu.svg",
            Self::ChevronDown => "reddb/icons/chevron-down.svg",
            Self::ArrowLeftFromLine => "reddb/icons/arrow-left-from-line.svg",
            Self::ArrowRightFromLine => "reddb/icons/arrow-right-from-line.svg",
            Self::X => "reddb/icons/x.svg",
            Self::Maximize => "reddb/icons/maximize.svg",
            Self::Restore => "reddb/icons/restore.svg",
            Self::Mic => "reddb/icons/mic.svg",
            Self::Eye => "reddb/icons/eye.svg",
            Self::Pencil => "reddb/icons/pencil.svg",
            Self::Check => "reddb/icons/check.svg",
            Self::Copy => "reddb/icons/copy.svg",
            Self::Trash => "reddb/icons/trash.svg",
            Self::Plus => "reddb/icons/plus.svg",
            Self::Refresh => "reddb/icons/refresh.svg",
            Self::ExternalLink => "reddb/icons/external-link.svg",
            Self::Search => "reddb/icons/search.svg",
            Self::Funnel => "reddb/icons/funnel.svg",
            Self::FunnelX => "reddb/icons/funnel-x.svg",
            Self::WindowMinimize => "reddb/icons/window-minimize.svg",
            Self::WindowMaximize => "reddb/icons/window-maximize.svg",
            Self::WindowRestore => "reddb/icons/window-restore.svg",
            Self::Send => "reddb/icons/send.svg",
            Self::Home => "reddb/icons/home.svg",
            Self::Folder => "reddb/icons/folder.svg",
            Self::Settings => "reddb/icons/settings.svg",
            Self::ChevronLeft => "reddb/icons/chevron-left.svg",
            Self::ChevronRight => "reddb/icons/chevron-right.svg",
            Self::ChevronUp => "reddb/icons/chevron-up.svg",
            Self::Code => "reddb/icons/code.svg",
            Self::Database => "reddb/icons/database.svg",
            Self::Play => "reddb/icons/play.svg",
            Self::Plug => "reddb/icons/plug.svg",
            Self::Loader => "reddb/icons/loader.svg",
            Self::SlidersHorizontal => "reddb/icons/sliders-horizontal.svg",
            Self::Info => "reddb/icons/info.svg",
            Self::TriangleAlert => "reddb/icons/triangle-alert.svg",
            Self::CircleAlert => "reddb/icons/circle-alert.svg",
            Self::Star => "reddb/icons/star.svg",
            Self::StarFilled => "reddb/icons/star-filled.svg",
            Self::Ellipsis => "reddb/icons/ellipsis.svg",
            Self::GripVertical => "reddb/icons/grip-vertical.svg",
            Self::ArrowRight => "reddb/icons/arrow-right.svg",
            Self::ArrowUp => "reddb/icons/arrow-up.svg",
            Self::ArrowDown => "reddb/icons/arrow-down.svg",
            Self::Table => "reddb/icons/table.svg",
        }
    }

    pub fn render(self, size: Pixels) -> Icon {
        Icon::default().path(self.path()).with_size(size)
    }
}

impl From<IconName> for Icon {
    fn from(name: IconName) -> Self {
        Icon::default().path(name.path())
    }
}

impl Appearance {
    /// Installs GPUI Kit and the bundled Brand fonts before the first window.
    /// Subsequent calls return the existing application appearance.
    pub fn initialize(cx: &mut App, initial_scheme: Scheme) -> Self {
        if let Some(installed) = cx.try_global::<InstalledAppearance>() {
            return installed.0.for_app(cx);
        }
        Self::install(cx, initial_scheme, DesignSystemBundle::bundled())
            .expect("install embedded RedDB Design System")
    }

    /// Installs a selected export, GPUI Kit and the corresponding Brand assets.
    /// Call once before opening the first window. Use [Self::set_scheme] to change
    /// schemes and [Self::region] to change density while the app is running.
    pub fn install(
        cx: &mut App,
        initial_scheme: Scheme,
        bundle: DesignSystemBundle,
    ) -> Result<Self, DesignSystemError> {
        if cx.try_global::<InstalledAppearance>().is_some() {
            return Err(DesignSystemError::AlreadyInstalled);
        }
        let DesignSystemBundle { primary, alternates, brand } = bundle;
        let design_system::InstalledMarks { marks, symbols } = brand.install(cx)?;
        gpui_kit::init(cx);
        // The crate's own tests only: `REDDB_TEST_REDUCE_MOTION=1` installs as a host
        // with reduced motion does (Windows with animation effects off), so CI can
        // prove that no test relies on the machine it runs on.
        #[cfg(test)]
        if std::env::var_os("REDDB_TEST_REDUCE_MOTION").is_some_and(|value| value == "1") {
            cx.set_reduce_motion(true);
        }
        let system = Rc::new(DesignSystem {
            scheme: Cell::new(initial_scheme),
            direction: Cell::new(primary.source.direction),
            primary,
            alternates,
            marks,
            symbols,
        });
        let appearance = Self {
            system,
            density: None,
            motion: MotionLevel::Tactile,
            reduced_motion: cx.reduce_motion(),
            chrome: Chrome::Default,
            surface: Surface::Base,
            control_size: ControlSize::Md,
            filter_controls: false,
            settings_size: None,
        };
        appearance.apply_theme(cx);
        cx.set_global(InstalledAppearance(appearance.clone()));
        Ok(appearance)
    }

    pub fn source(&self) -> &DesignSystemSource {
        &self.system.source
    }

    /// The direction selected for all controls in this application.
    pub fn theme(&self) -> ThemeDirection {
        self.system.direction.get()
    }

    /// Switch direction without rebuilding the window or discarding input state.
    /// A direction excluded from the delivery leaves the active theme unchanged.
    pub fn set_theme(&self, direction: ThemeDirection, cx: &mut App) -> Result<(), DesignSystemError> {
        if self.theme() == direction {
            return Ok(());
        }
        let delivered = self.system.primary.source.direction == direction
            || self
                .system
                .alternates
                .iter()
                .any(|theme| theme.source.direction == direction);
        if !delivered {
            return Err(DesignSystemError::InvalidContract(
                format!("{direction:?} was not included in the GPUI delivery"),
            ));
        }
        self.system.direction.set(direction);
        self.apply_theme(cx);
        Ok(())
    }

    /// Updates the color scheme of the application and its GPUI Kit controls.
    pub fn set_scheme(&self, scheme: Scheme, cx: &mut App) {
        if self.system.scheme.replace(scheme) != scheme {
            self.apply_theme(cx);
        }
    }

    fn apply_theme(&self, cx: &mut App) {
        Theme::update(cx, |theme| theme.apply_config(self.config()));
    }

    fn config(&self) -> &Rc<ThemeConfig> {
        match self.scheme() {
            Scheme::Light => &self.system.themes[0],
            Scheme::Dark => &self.system.themes[1],
        }
    }

    pub fn scheme(&self) -> Scheme {
        self.system.scheme.get()
    }

    /// Whether a control with no emphasis set draws its quiet form: Tiny in the
    /// Application Theme, as the web's `AppearanceRegion` resolves it. Tabs are
    /// `Text`, a ToggleGroup and an Input `Filled`, a Disclosure `Flush`, a
    /// toned Badge `Neutral` (a neutral one `Text`), and a Button at `Xs` and
    /// below `Soft`. An explicit variant always wins.
    pub fn quiet_defaults(&self) -> bool {
        self.theme() == ThemeDirection::Application && self.density() == Density::Tiny
    }

    /// The density of this region: the nearest declared one, or the density the
    /// direction starts at ([`ThemeDirection::default_density`]).
    pub fn density(&self) -> Density {
        self.density
            .unwrap_or_else(|| self.theme().default_density())
    }

    /// Pass this appearance to a child region. `None` inherits the current density.
    /// A declared density stays when the direction changes.
    pub fn region(&self, density: Option<Density>) -> Self {
        Self {
            density: density.or(self.density),
            ..self.clone()
        }
    }

    /// Declares whether children are rendered standalone or embedded without outer chrome.
    pub fn with_chrome(&self, chrome: Chrome) -> Self {
        Self {
            chrome,
            ..self.clone()
        }
    }

    /// Shorthand for `with_chrome(Chrome::Bare)` when embedding controls or charts inside a container.
    pub fn embedded(&self) -> Self {
        self.with_chrome(Chrome::Bare)
    }

    pub fn chrome(&self) -> Chrome {
        self.chrome
    }

    /// Declares the surrounding elevation surface for composed children.
    pub fn with_surface(&self, surface: Surface) -> Self {
        Self {
            surface,
            ..self.clone()
        }
    }

    pub fn surface(&self) -> Surface {
        self.surface
    }

    /// Declares the inherited control size for controls inside a toolbar or group.
    pub fn with_control_size(&self, control_size: ControlSize) -> Self {
        Self {
            control_size,
            ..self.clone()
        }
    }

    /// Gives a settings part's size to the parts and the controls inside it.
    pub(crate) fn with_settings_size(&self, size: base::FieldSize) -> Self {
        Self { control_size: size.controls(), settings_size: Some(size), ..self.clone() }
    }

    /// The size of the settings part around, if one of them names its own.
    pub(crate) fn settings_size(&self) -> Option<base::FieldSize> {
        self.settings_size
    }

    /// Filter fields share the caption role and small geometry in every density.
    pub fn filter_controls(&self) -> Self {
        Self { control_size: ControlSize::Sm, filter_controls: true, ..self.clone() }
    }

    /// The same, for a FilterPanel of `size`: its fields stand one step below it and read in the
    /// caption role up to `Md`, as the web's.
    pub fn filter_controls_at(&self, size: base::FieldSize) -> Self {
        let caption = matches!(size, base::FieldSize::Xs | base::FieldSize::Sm | base::FieldSize::Md);
        Self { control_size: size.header(), filter_controls: caption, ..self.clone() }
    }

    /// Start a standard form or page action group inside a compact region.
    pub fn form_controls(&self) -> Self {
        Self { control_size: ControlSize::Md, filter_controls: false, ..self.clone() }
    }

    pub(crate) fn field_role(&self) -> TextRole {
        if self.filter_controls { TextRole::Caption } else { TextRole::Body }
    }

    pub fn control_size(&self) -> ControlSize {
        self.control_size
    }

    /// Declares the global motion expressiveness level for a window or subtree.
    pub fn with_motion(&self, motion: MotionLevel) -> Self {
        Self {
            motion,
            ..self.clone()
        }
    }

    /// Refresh the platform preference when rendering a retained appearance.
    /// Child regions preserve it while keeping their requested motion level.
    pub fn for_app(&self, cx: &App) -> Self {
        Self {
            reduced_motion: cx.reduce_motion(),
            ..self.clone()
        }
    }

    pub fn motion(&self) -> MotionLevel {
        self.motion.resolve(self.reduced_motion)
    }

    /// How a loader shows that work is happening: it never rests. Calm runs
    /// it at a steady linear pace; reduced motion swaps it for a slow pulse.
    pub fn loop_motion(&self) -> LoopMotion {
        LoopMotion::resolve(self.motion, self.reduced_motion)
    }

    #[inline]
    pub fn motion_spec(&self) -> MotionSpec {
        self.system.tokens.motion_spec(self.motion())
    }

    /// A spring preset, shared with the web `--reddb-spring-*` tokens.
    pub fn spring(&self, name: SpringName) -> SpringSpec {
        self.system.tokens.spring(name)
    }

    /// The spring a moving part settles on at this motion level, and how long
    /// it runs at this Density. `None` when motion is calm or reduced.
    pub fn settle(&self) -> Option<(SpringSpec, std::time::Duration)> {
        let spring = self.spring(self.motion_spec().settle_spring?);
        let ms = spring.settle_ms as f32 * self.motion_tempo();
        Some((spring, std::time::Duration::from_secs_f32(ms / 1000.)))
    }

    /// The spring an in-place change (a scale, an opacity, a rotation) pops on
    /// at this motion level, and how long it runs at this Density: the web
    /// `--reddb-motion-pop`. `None` when motion is calm or reduced.
    pub fn pop(&self) -> Option<(SpringSpec, std::time::Duration)> {
        let spring = self.spring(self.motion_spec().pop_spring?);
        let ms = spring.settle_ms as f32 * self.motion_tempo();
        Some((spring, std::time::Duration::from_secs_f32(ms / 1000.)))
    }

    /// Duration multiplier for this Density: Tiny finishes sooner.
    pub fn motion_tempo(&self) -> f32 {
        self.system.tokens.motion_tempo(self.density())
    }

    /// Compatibility shim for callers older than the composition protocol.
    /// Density's type scale already applies through `text_size`.
    #[deprecated(note = "Returns the same Appearance: text_size already applies the Density type scale. Use the Appearance as it is.")]
    #[inline]
    pub fn with_density_typography(&self) -> Self {
        self.clone()
    }

    #[inline]
    pub fn palette(&self) -> &Palette {
        self.system.tokens.palette(self.scheme())
    }

    /// Resolves a categorical series role against this appearance's Color Scheme, or against
    /// the palette of the dashboard being laid out around it (`DashboardGrid::palette`).
    #[inline]
    pub fn series_color(&self, role: SeriesRole) -> Color {
        base::scope::series(role).unwrap_or_else(|| self.system.tokens.series_color(self.scheme(), role))
    }

    /// The automatic chart color at `position` among `count` competing identities: the
    /// web's `--reddb-color-chart-<position + 1>`, from its ten-position palette for up to ten
    /// identities and its forty-position palette above that.
    #[inline]
    pub fn chart_color(&self, position: usize, count: usize) -> Color {
        self.system.tokens.chart_color(self.scheme(), position, count)
    }

    /// Copy on a series role's tint (a tinted Badge), from the Theme's
    /// `series-<n>-text` or `series-highlight-text`. `None` for an export without the role.
    #[inline]
    pub fn series_text_color(&self, role: SeriesRole) -> Option<Color> {
        self.system.tokens.series_text_color(self.scheme(), role)
    }

    /// The one red copy mark a view keeps: a quiet Tabs strip's active label
    /// and Text's highlight tone. It holds 4.5:1 on every ground.
    pub(crate) fn accent_copy_color(&self) -> Option<Color> {
        self.system.tokens.accent_copy_color(self.scheme())
    }

    /// The DS-local semibold weight (600), between the Label's medium and a
    /// heading's bold.
    pub fn semibold_weight(&self) -> FontWeight {
        FontWeight(
            self.system
                .tokens
                .typography()
                .weights
                .and_then(|weights| weights.semibold)
                .unwrap_or(FontWeight::SEMIBOLD.0),
        )
    }

    #[inline]
    pub fn workspace_colors(&self) -> &WorkspaceColors {
        match self.scheme() {
            Scheme::Light => &self.system.workspace.light,
            Scheme::Dark => &self.system.workspace.dark,
        }
    }

    /// Five older names for roles that [`Self::spatial`] already has, at the same values.
    #[deprecated(note = "Use spatial(): row is control_height_md, cell_inset is inset_md, gap is gap_md, layout_gap is layout_gap_sm and section_inset is layout_gap_md.")]
    #[inline]
    pub fn spacing(&self) -> Spacing {
        self.system.tokens.spacing(self.density())
    }

    /// All 23 canonical Density spatial roles, 1:1 with Web CSS.
    #[inline]
    pub fn spatial(&self) -> SpatialRoles {
        self.system.tokens.spatial_roles(self.density())
    }

    /// Control height resolved for `size` (or the inherited `control_size()` when `None`).
    pub fn control_height(&self, size: Option<ControlSize>) -> Pixels {
        let s = self.spatial();
        match size.unwrap_or(self.control_size) {
            ControlSize::ThreeXs => s.control_height_3xs(),
            ControlSize::TwoXs => s.control_height_2xs(),
            ControlSize::Xs => s.control_height_xs(),
            ControlSize::Sm => s.control_height_sm(),
            ControlSize::Md => s.control_height_md(),
            ControlSize::Lg => s.control_height_lg(),
            ControlSize::Xl => s.control_height_xl(),
            ControlSize::TwoXl => s.control_height_2xl(),
        }
    }

    /// Horizontal inset resolved for `size` (or the inherited `control_size()` when `None`).
    pub fn inset_for(&self, size: Option<ControlSize>) -> Pixels {
        let s = self.spatial();
        // The Spec's inline inset per step: the steps below `sm` keep a gap's
        // width, and the steps above `lg` keep `lg`'s.
        match size.unwrap_or(self.control_size) {
            ControlSize::ThreeXs | ControlSize::TwoXs => s.gap_sm(),
            ControlSize::Xs => s.gap_md(),
            ControlSize::Sm => s.inset_sm(),
            ControlSize::Md => s.inset_md(),
            ControlSize::Lg | ControlSize::Xl | ControlSize::TwoXl => s.inset_lg(),
        }
    }

    /// Horizontal inset for a control in this region.
    pub fn control_inset(&self) -> Pixels {
        self.system.tokens.control_inset(self.density())
    }

    /// The small gap role for this region.
    pub fn small_gap(&self) -> Pixels {
        px(self.system.tokens.choice_spacing(self.density()).gap)
    }

    pub fn radius(&self) -> Pixels {
        px(self.system.tokens.typography().radius)
    }

    /// The small corner of a checkbox, a mark or a tab.
    pub(crate) fn choice_radius(&self) -> Pixels {
        self.system.tokens.typography().choice_radius.map_or(px(2.), px)
    }

    pub fn panel_radius(&self) -> Pixels {
        px(self.system.tokens.typography().panel_radius)
    }

    /// A container step's width, `--reddb-container-*`: where a block's own-width layout steps.
    pub fn container(&self, step: ContainerStep) -> Pixels {
        self.system.tokens.container(step)
    }

    pub fn text_size(&self, role: TextRole) -> Pixels {
        let typography = self.system.tokens.typography();
        let size = match role {
            TextRole::Body => typography.body,
            TextRole::Caption | TextRole::Eyebrow => typography.caption,
            TextRole::Label => typography.label.unwrap_or(typography.body),
            TextRole::Code => typography.code,
            TextRole::Heading => typography.heading,
            TextRole::Title => typography.title,
            TextRole::Display => typography.display.unwrap_or(typography.title),
            // The tag size is the Density stop's own, `--reddb-density-type-tag`.
            TextRole::Tag => return px(self.density_type_tag(typography.caption)),
        };
        // Every role scales with the stop, rounded to a whole pixel and never
        // below the stop's floor. Same rule as the web type roles.
        px((size * self.density_type_scale()).round().max(self.density_type_floor()))
    }

    /// The Density stop's type factor, `DENSITY_TYPE_SCALE` in the tokens:
    /// Tiny reads one step smaller, the other stops at full size.
    fn density_type_scale(&self) -> f32 {
        match self.density() {
            Density::Tiny => 0.875,
            _ => 1.,
        }
    }

    /// The smallest size a scaled role reaches, `DENSITY_TYPE_FLOOR` in the
    /// tokens: 11px at Tiny, so a 12px caption or eyebrow steps down with the
    /// ladder; the Brand's 12px at every other stop.
    fn density_type_floor(&self) -> f32 {
        match self.density() {
            Density::Tiny => 11.,
            _ => 12.,
        }
    }

    /// The tag and counter size, `DENSITY_TYPE_TAG` in the tokens: 10px at
    /// Tiny, the caption elsewhere.
    fn density_type_tag(&self, caption: f32) -> f32 {
        match self.density() {
            Density::Tiny => 10.,
            _ => caption,
        }
    }

    /// Resolves the Theme's line-height ratio against the current size of the text role.
    pub fn text_line_height(&self, role: TextRole) -> Pixels {
        let heights = self.system.tokens.typography().line_heights;
        let ratio = match role {
            TextRole::Body => heights.map_or(1.5, |heights| heights.body),
            TextRole::Caption | TextRole::Eyebrow => heights.map_or(1.5, |heights| heights.caption),
            TextRole::Label => {
                heights.map_or(1.5, |heights| heights.label.unwrap_or(heights.body))
            }
            TextRole::Code => heights.map_or(1.5, |heights| heights.code),
            TextRole::Heading => heights.map_or(1.25, |heights| heights.heading),
            TextRole::Title => heights.map_or(1.25, |heights| heights.title),
            TextRole::Display => heights.map_or(1.25, |heights| heights.display.unwrap_or(heights.title)),
            TextRole::Tag => heights.and_then(|heights| heights.tight).unwrap_or(1.1),
        };
        Self::whole_line(self.text_size(role), ratio)
    }

    /// The size and the line of [`TypeRole::note_role`].
    pub(crate) fn note_text(&self) -> (Pixels, Pixels) {
        let size = self.text_size(TextRole::Caption) - px(1.);
        (size, Self::whole_line(size, 1.25))
    }

    /// A line height as the web sets it: the ratio times the size, on a whole
    /// pixel, a half rounding up (CSS `round(nearest)`, `wholePixelLineHeight`
    /// in the Theme). A 13px caption at 1.5 is 20px, an 11px eyebrow set snug
    /// 14px. On a fractional line GPUI snaps the glyphs toward zero and Chrome
    /// lays them out on the fraction, a pixel apart; on a whole pixel they agree.
    pub fn whole_line(size: Pixels, ratio: f32) -> Pixels {
        px((f32::from(size) * ratio + 0.5).floor())
    }

    /// The top padding that keeps one line of `role`, centred in a control
    /// `height` tall, on the web's pixel. When the line and the control differ
    /// by an odd number of pixels the glyphs centre on a half pixel; GPUI
    /// rounds that tie toward zero (`round_half_toward_zero` in `paint_glyph`)
    /// and Chrome away from it, so the line read 1px higher than on the web.
    /// One pixel of top padding moves the centre half a pixel down, onto the
    /// same row Chrome draws. Every other control height needs none.
    ///
    /// The patched layer snaps that tie down the page itself (patches/README.md,
    /// "Blink layout snapping"); a build on it enables `blink-layout` and gets
    /// none, or an icon beside the line would move a pixel past the web's.
    pub(crate) fn centred_line_inset(&self, height: Pixels, role: TextRole) -> Pixels {
        self.centred_inset(height, self.text_line_height(role))
    }

    /// [`centred_line_inset`](Self::centred_line_inset) for a line of a given height.
    pub(crate) fn centred_inset(&self, height: Pixels, line: Pixels) -> Pixels {
        if cfg!(feature = "blink-layout") {
            return px(0.);
        }
        let gap = f32::from(height - line);
        let whole = gap.round();
        if (gap - whole).abs() < 0.01 && (whole as i32).rem_euclid(2) == 1 { px(1.) } else { px(0.) }
    }

    pub(crate) fn tight_line_height(&self) -> f32 {
        let heights = self.system.tokens.typography().line_heights;
        heights.and_then(|heights| heights.tight).unwrap_or(1.1)
    }

    /// The weight a role sets. A regular role sets none and inherits it, so a
    /// component can weigh a group of readings at once.
    pub fn text_weight(&self, role: TextRole) -> Option<FontWeight> {
        let weight = match (self.system.tokens.typography().weights, role) {
            (Some(weights), TextRole::Body) => weights.body,
            (Some(weights), TextRole::Caption) => weights.caption,
            (Some(weights), TextRole::Label) => weights.label,
            (Some(weights), TextRole::Code) => weights.code,
            (Some(weights), TextRole::Heading) => weights.heading,
            (Some(weights), TextRole::Title) => weights.title,
            (Some(weights), TextRole::Display) => weights.display.unwrap_or(weights.title),
            (_, TextRole::Tag | TextRole::Eyebrow) => FontWeight::MEDIUM.0,
            (None, TextRole::Heading | TextRole::Title | TextRole::Display) => FontWeight::BOLD.0,
            (None, TextRole::Label) => FontWeight::MEDIUM.0,
            (None, _) => FontWeight::NORMAL.0,
        };
        (weight > FontWeight::NORMAL.0).then_some(FontWeight(weight))
    }

    /// The role of a control's label: a filter region writes it as a caption.
    pub(crate) fn label_role(&self) -> TextRole {
        if self.filter_controls { TextRole::Caption } else { TextRole::Label }
    }

    pub fn sans_family(&self) -> SharedString {
        self.config().font_family.clone().expect("RedDB sans font")
    }

    /// The family a role reads. A sans role whose letter spacing is not normal
    /// reads a tracked face of the sans ("Space Grotesk Tight"), because GPUI
    /// has no letter-spacing: the face's advances carry it.
    pub fn text_family(&self, role: TextRole) -> SharedString {
        let families = self.system.tokens.typography().families.as_ref();
        let family = match (families, role) {
            (_, TextRole::Code | TextRole::Tag) => return self.mono_family(),
            (None, _) => return self.sans_family(),
            (Some(f), TextRole::Body) => &f.body,
            (Some(f), TextRole::Caption) => &f.caption,
            (Some(f), TextRole::Label) => &f.label,
            (Some(f), TextRole::Heading) => &f.heading,
            (Some(f), TextRole::Title) => &f.title,
            (Some(f), TextRole::Display) => f.display.as_ref().unwrap_or(&f.title),
            (Some(f), TextRole::Eyebrow) => &f.eyebrow,
        };
        SharedString::from(family.clone())
    }

    /// The sans at a letter spacing, as text set apart from its role tracks: an
    /// uppercase table heading reads `Wide`. An export older than the tracked faces
    /// reads the sans.
    pub fn tracked_sans_family(&self, spacing: LetterSpacing) -> SharedString {
        let faces = self.system.tokens.typography().tracked_families.as_ref();
        match (faces, spacing) {
            (Some(f), LetterSpacing::Tight) => SharedString::from(f.tight.clone()),
            (Some(f), LetterSpacing::Tighter) => SharedString::from(f.tighter.clone()),
            (Some(f), LetterSpacing::Wide) => SharedString::from(f.wide.clone()),
            _ => self.sans_family(),
        }
    }

    /// The sans's wide-tracked face, the web's `tracking-wide`. The face is
    /// named "<sans> Spaced": DirectWrite reads "Wide" in a family name as a stretch.
    pub fn wide_family(&self) -> SharedString {
        self.tracked_sans_family(LetterSpacing::Wide)
    }

    pub fn mono_family(&self) -> SharedString {
        self.config()
            .mono_font_family
            .clone()
            .expect("RedDB mono font")
    }

    pub fn text(&self, role: TextRole) -> Div {
        div().type_role(self, role)
    }

    pub fn canvas(&self) -> Div {
        self.text(TextRole::Body)
            .tab_group()
            .bg(self.palette().canvas.gpui())
            .text_color(self.palette().ink.gpui())
            .font_family(self.sans_family())
    }

    /// Renders the horizontal mark for the active scheme at its standard 64 × 16 size.
    pub fn brand_mark(&self) -> impl IntoElement {
        self.brand_mark_at(px(16.))
    }

    pub(crate) fn brand_mark_at(&self, symbol: Pixels) -> impl IntoElement {
        let mark = self.system.marks[usize::from(self.scheme() == Scheme::Dark)].clone();
        // The lockup at its own aspect, `symbol` tall, as the web's `markWidth`.
        let size = mark.size(0);
        let aspect = if size.height.0 > 0 { size.width.0 as f32 / size.height.0 as f32 } else { 4. };
        img(mark)
            .w(symbol * aspect)
            .h(symbol)
            .object_fit(ObjectFit::Contain)
    }

    /// The symbol-only Mark, `symbol` tall and square, for the active scheme: black on
    /// light, white on dark. A compact title bar pairs it with a product name, never
    /// with the RedDB wordmark. Without [design_system::BrandAssets::symbol_marks] it
    /// reserves the same space and draws nothing.
    pub fn brand_symbol_at(&self, symbol: Pixels) -> AnyElement {
        match &self.system.symbols {
            Some(symbols) => img(symbols[usize::from(self.scheme() == Scheme::Dark)].clone())
                .w(symbol)
                .h(symbol)
                .object_fit(ObjectFit::Contain)
                .into_any_element(),
            None => div().w(symbol).h(symbol).into_any_element(),
        }
    }

    pub fn panel(&self) -> Div {
        div()
            .flex()
            .flex_col()
            .overflow_hidden()
            .border_1()
            .border_color(self.palette().border.gpui())
            .rounded(self.panel_radius())
            .bg(self.palette().raised.gpui())
    }

    pub fn segments(&self) -> Div {
        div()
            .mt(px(1.))
            .flex()
            .items_center()
            .overflow_hidden()
            .border_1()
            .border_color(self.workspace_colors().edge.gpui())
            .rounded(self.panel_radius())
            .bg(self.palette().canvas.gpui())
    }

    pub fn button(
        &self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        variant: ButtonStyle,
        icon: Option<Icon>,
    ) -> Button {
        self.button_showing(id, label, None, variant, icon)
    }

    /// A button that shows `content` where one is given, and keeps `label` as its name.
    pub(crate) fn button_showing(
        &self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        content: Option<AnyElement>,
        variant: ButtonStyle,
        icon: Option<Icon>,
    ) -> Button {
        let palette = self.palette();
        let label = label.into();
        let shown = content.unwrap_or_else(|| label.clone().into_any_element());
        let s = self.spatial();
        let height = self.control_height(None);
        let inset = self.control_inset();
        // As `base::Button`: the caption runs up to `sm`.
        let role = match self.control_size {
            ControlSize::ThreeXs | ControlSize::TwoXs | ControlSize::Xs | ControlSize::Sm => TextRole::Caption,
            ControlSize::Md | ControlSize::Lg | ControlSize::Xl | ControlSize::TwoXl => TextRole::Label,
        };
        let motion = self.motion_spec();
        let tactile = motion.press_scale < 0.999;
        // Supply one content row aligned 1:1 with `base::Button` so GPUI Kit's default
        // label and icon sizing cannot drift from the Design System geometry.
        let content = div()
            .id("workspace-button-content")
            .test_support()
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .gap(s.gap_sm())
            .when(tactile, |row| row.active(|style| style.top(px(1.))))
            .when(matches!(variant, ButtonStyle::Primary), |row| row.w_full())
            .when_some(icon, |row, icon| {
                row.child(
                    div()
                        .id("workspace-button-icon")
                        .test_support()
                        .flex_none()
                        .child(icon),
                )
            })
            .child(
                div()
                    .font_family(self.sans_family())
                    .type_role_tight(self, role)
                    // Medium in every style, like `base::Button` and the web's Button and ToggleGroup.
                    .font_weight(FontWeight::MEDIUM)
                    .child(shown),
            );
        // GPUI Kit rings its Button on any focus; the Design System's ring shows after keyboard input only.
        let button = Button::new(id)
            .accessibility_label(label)
            .keyboard_focus_ring(self.workspace_colors().focus.gpui())
            .relative()
            .with_size(Size::Size(height))
            .h(height)
            .min_w(s.target_min())
            .px(inset)
            .rounded(self.radius())
            .child(content);
        match variant {
            ButtonStyle::Primary => button
                .primary()
                .border_1()
                .border_color(palette.primary.gpui())
                .bg(palette.primary.gpui())
                .text_color(palette.on_primary.gpui()),
            ButtonStyle::Outline => button
                .outline()
                .border_1()
                .bg(transparent_black())
                .border_color(self.workspace_colors().edge.gpui())
                .text_color(palette.ink.gpui()),
            ButtonStyle::Segment { selected } => button
                .ghost()
                .selected(selected)
                .toggled(selected)
                .rounded(ButtonRounded::None)
                .px((inset - s.gap_sm()).max(px(4.)))
                .border_b_2()
                .border_color(if selected {
                    palette.ink.gpui()
                } else {
                    transparent_black()
                })
                .when(selected, |button| button.bg(palette.selected.gpui())),
        }
    }

    pub fn field(
        &self,
        id: impl Into<ElementId>,
        state: &Entity<InputState>,
        label: impl Into<SharedString>,
    ) -> Input {
        let height = self.spatial().control_height_md();
        let field = Input::new(state)
            .id(id)
            .aria_label(label)
            .with_size(Size::Size(height))
            .w_full()
            .px(self.control_inset())
            .py_0()
            .font_family(self.mono_family())
            .type_role(self, TextRole::Caption)
            .bg(self.palette().canvas.gpui())
            .border_color(self.workspace_colors().edge.gpui())
            .rounded(self.radius());
        // The Input builder's own h() only sets height on multiline fields.
        Styled::h(field, height)
    }

    pub fn code_editor(
        &self,
        id: impl Into<ElementId>,
        state: &Entity<EditorState>,
        label: impl Into<SharedString>,
        height: Pixels,
        window: &Window,
        cx: &App,
    ) -> AnyElement {
        let palette = self.palette();
        let focused = state.read(cx).focus_handle(cx).is_focused(window);
        let outline = if focused {
            self.workspace_colors().focus.gpui()
        } else {
            self.workspace_colors().edge.gpui()
        };
        div()
            .id(id)
            .test_support()
            .overflow_hidden()
            .rounded(self.radius())
            .border_1()
            .border_color(outline)
            .bg(palette.canvas.gpui())
            .child(
                Editor::new(state)
                    .with_size(Size::Small)
                    .pl(px(3.))
                    .pr(px(1.))
                    .py(px(5.))
                    .aria_label(label)
                    .h(height)
                    .appearance(false)
                    .bordered(false)
                    .type_role(self, TextRole::Code)
                    .text_color(palette.ink.gpui())
                    .gutter_style(
                        GutterStyle::default()
                            .with_gap(px(0.))
                            .with_line_number_color(palette.muted.gpui())
                            .with_active_line_number_color(palette.ink.gpui()),
                    ),
            )
            .into_any_element()
    }

    pub fn open_dialog<E: IntoElement>(
        &self,
        window: &mut Window,
        cx: &mut App,
        title: impl Into<SharedString>,
        content: impl Fn(&Appearance) -> E + 'static,
    ) {
        let appearance = self.clone();
        let title = title.into();
        window.open_dialog(cx, move |dialog, _, _| {
            dialog
                .p(appearance.spatial().layout_gap_md())
                .rounded(appearance.panel_radius())
                .title(appearance.text(TextRole::Heading).child(title.clone()))
                .child(content(&appearance))
        });
    }
}

/// The web's shadows, read from one place: the `--reddb-shadow-*` steps and the
/// shadow each elevation takes in each Color Scheme.
impl Appearance {
    /// The web's `--reddb-shadow-<step>`.
    pub fn shadow(&self, step: ShadowStep) -> Vec<gpui_kit::BoxShadow> {
        vec![self.shadow_token(step).box_shadow(1.)]
    }

    /// The shadow a surface at `elevation` casts in this Color Scheme, as the
    /// web's `shadow-elevation-<level>`.
    pub fn elevation_shadow(&self, elevation: Elevation) -> Vec<gpui_kit::BoxShadow> {
        vec![self.elevation_shadow_token(elevation).box_shadow(1.)]
    }

    pub(crate) fn shadow_token(&self, step: ShadowStep) -> tokens::ShadowToken {
        let tokens = &self.system.tokens;
        let exported = tokens.shadows.as_ref().map(|shadows| match step {
            ShadowStep::Sm => shadows.sm,
            ShadowStep::Md => shadows.md,
            ShadowStep::Lg => shadows.lg,
            ShadowStep::Xl => shadows.xl,
        });
        let exported = exported.or(match step {
            ShadowStep::Sm => tokens.shadow_sm,
            _ => None,
        });
        exported.unwrap_or_else(|| step.fallback())
    }

    pub(crate) fn elevation_shadow_token(&self, elevation: Elevation) -> tokens::ShadowToken {
        let scheme = self.system.tokens.elevation_shadows.as_ref().map(|schemes| match self.scheme() {
            Scheme::Light => &schemes.light,
            Scheme::Dark => &schemes.dark,
        });
        scheme
            .map(|levels| match elevation {
                Elevation::Sunken => levels.sunken,
                Elevation::Base => levels.base,
                Elevation::Raised => levels.raised,
                Elevation::Overlay => levels.overlay,
            })
            .unwrap_or_else(|| self.shadow_token(elevation.fallback()))
    }
}
