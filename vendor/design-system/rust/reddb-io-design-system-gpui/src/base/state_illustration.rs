//! The web's StateIllustration (`StateIllustration.tsx`, `core/state-illustration.ts`):
//! one of the named 480 by 300 artworks, its colour roles taken from the Appearance,
//! at a Density-owned width (`state-illustration.variants.ts`).

use super::feedback;
use crate::Appearance;
use gpui_kit::{
    App, DevicePixels, Hsla, InteractiveElement as _, IntoElement, ParentElement as _, Pixels,
    RenderImage, RenderOnce, Rgba, Role, SharedString, StatefulInteractiveElement as _, Styled as _, SvgRenderer, SvgSize, TestSupportExt as _, Window, div, img,
    prelude::FluentBuilder as _,
};
use std::{cell::RefCell, collections::HashMap, sync::Arc};

/// One named artwork, generated from the web's geometry (`base/illustrations`).
/// Draw one by its constant in [`crate::base::illustrations`].
pub struct IllustrationAsset {
    /// Stable identity, the web asset's `name`.
    pub name: &'static str,
    /// Short English catalogue label, separate from application copy.
    pub label: &'static str,
    /// Meaning and suggested use, never drawn.
    pub description: &'static str,
    /// The standalone SVG, its paints naming the web's colour roles.
    pub(crate) svg: &'static str,
}

/// The artwork's width, as the web's `size`: from `Xs` to `Xl` it is three, five, eight,
/// twelve and sixteen `md` control heights, so it follows Density; `Full` fills its parent.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum StateIllustrationSize {
    Xs,
    Sm,
    #[default]
    Md,
    Lg,
    Xl,
    Full,
}

/// The artwork's own aspect, from its 480 by 300 viewBox.
const ASPECT: f32 = 480. / 300.;

fn css(color: Hsla) -> String {
    let Rgba { r, g, b, a } = color.into();
    let byte = |channel: f32| (channel.clamp(0., 1.) * 255.).round() as u8;
    format!("#{:02x}{:02x}{:02x}{:02x}", byte(r), byte(g), byte(b), byte(a))
}

/// The colour a web role names, from the Appearance. `accent` replaces `primary`,
/// as the web's `accent`.
fn role(appearance: &Appearance, name: &str, accent: Option<Hsla>) -> Hsla {
    let palette = appearance.palette();
    let danger = || feedback::colors(appearance, super::Tone::Danger);
    match name {
        "background" => palette.canvas.gpui(),
        "foreground" => palette.ink.gpui(),
        "ink-muted" => palette.muted.gpui(),
        "muted" => palette.border_muted().gpui(),
        "primary" => accent.unwrap_or(palette.primary.gpui()),
        "on-primary" => palette.on_primary.gpui(),
        "feedback-danger-fill" => danger().fill.unwrap_or(palette.danger).gpui(),
        "feedback-danger-on-fill" => danger().on_fill.unwrap_or(palette.canvas).gpui(),
        other => unreachable!("an illustration paints with an unmapped colour role: {other}"),
    }
}

/// The artwork's SVG with each `var(--reddb-color-<role>,…)` resolved.
pub(crate) fn resolved_svg(art: &IllustrationAsset, appearance: &Appearance, accent: Option<Hsla>) -> String {
    const OPEN: &str = "var(--reddb-color-";
    let mut out = String::with_capacity(art.svg.len());
    let mut rest = art.svg;
    while let Some(start) = rest.find(OPEN) {
        out.push_str(&rest[..start]);
        let after = &rest[start + OPEN.len()..];
        let name_end = after.find([',', ')']).expect("a colour role ends");
        let close = after.find(')').expect("a colour reference closes");
        out.push_str(&css(role(appearance, &after[..name_end], accent)));
        rest = &after[close + 1..];
    }
    out.push_str(rest);
    out
}

thread_local! {
    /// The artwork contains no text or linked resources, so the renderer needs no assets.
    static RENDERER: SvgRenderer = SvgRenderer::new(Arc::new(crate::Assets));
    /// Each artwork once per Appearance, accent and pixel size, so a frame reuses
    /// the image already rasterised.
    static IMAGES: RefCell<HashMap<String, Arc<RenderImage>>> = RefCell::new(HashMap::new());
}

/// Rasterises an SVG at exactly `width` by `height` device pixels: the size it
/// shows, so its thin strokes are not thinned by a downscale.
pub(crate) fn rasterise(svg: &str, width: u32, height: u32) -> Option<Arc<RenderImage>> {
    let size = gpui_kit::size(DevicePixels(width as i32), DevicePixels(height as i32));
    RENDERER.with(|renderer| {
        let parsed = renderer.parse_svg(svg.as_bytes()).ok()?;
        renderer.render_parsed(&parsed, SvgSize::ExactSize(size)).ok()
    })
}

/// The artwork rasterised now, not loaded in the background: it draws on the first
/// frame, as the web's inline SVG does, rather than a frame later.
fn image(art: &IllustrationAsset, appearance: &Appearance, accent: Option<Hsla>, width: u32, height: u32) -> Option<Arc<RenderImage>> {
    let key = format!("{width}x{height}{}", resolved_svg(art, appearance, accent));
    IMAGES.with(|images| {
        if let Some(image) = images.borrow().get(&key) {
            return Some(image.clone());
        }
        let image = rasterise(&key[key.find('<')?..], width, height)?;
        images.borrow_mut().insert(key, image.clone());
        Some(image)
    })
}

/// Passive state artwork for an empty, error, search or offline state: one of
/// the web's named artworks in [`crate::base::illustrations`], in the Appearance's
/// colours. Decorative by default; `decorative(false)` with a `label` announces it.
#[derive(IntoElement)]
pub struct StateIllustration {
    appearance: Appearance,
    art: &'static IllustrationAsset,
    size: StateIllustrationSize,
    accent: Option<Hsla>,
    decorative: bool,
    label: Option<SharedString>,
}

impl StateIllustration {
    pub fn new(appearance: &Appearance, art: &'static IllustrationAsset) -> Self {
        Self { appearance: appearance.clone(), art, size: StateIllustrationSize::default(), accent: None, decorative: true, label: None }
    }

    /// The artwork's width: `Xs` to `Xl` (`Md` by default) or `Full`, as the web's `size`.
    pub fn size(mut self, size: StateIllustrationSize) -> Self {
        self.size = size;
        self
    }

    /// The colour that replaces the primary accent, as the web's `accent`.
    pub fn accent(mut self, accent: impl Into<Hsla>) -> Self {
        self.accent = Some(accent.into());
        self
    }

    /// Hides the artwork from assistive technology (the default), for nearby text
    /// that carries its meaning, as the web's `decorative`. `false` announces it as
    /// an image named by `label`, which it then requires.
    pub fn decorative(mut self, decorative: bool) -> Self {
        self.decorative = decorative;
        self
    }

    /// The image's accessible description when `decorative(false)`, as the web's
    /// `label`; never drawn inside the artwork.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

impl RenderOnce for StateIllustration {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let control = a.spatial().control_height_md();
        let width: Option<Pixels> = match self.size {
            StateIllustrationSize::Xs => Some(control * 3.),
            StateIllustrationSize::Sm => Some(control * 5.),
            StateIllustrationSize::Md => Some(control * 8.),
            StateIllustrationSize::Lg => Some(control * 12.),
            StateIllustrationSize::Xl => Some(control * 16.),
            StateIllustrationSize::Full => None,
        };
        // A full-width artwork rasterises at twice the viewBox: it is drawn at
        // its parent's width, unknown here.
        let scale = window.scale_factor();
        let (pixels_wide, pixels_high) = match width {
            Some(width) => {
                let wide = (f32::from(width) * scale).round() as u32;
                (wide, (wide as f32 / ASPECT).round() as u32)
            }
            None => (960, 600),
        };
        let source = image(self.art, a, self.accent, pixels_wide, pixels_high);
        // The web throws for an announced artwork without a description.
        let announced = (!self.decorative).then_some(self.label).flatten().filter(|label| !label.trim().is_empty());
        debug_assert!(self.decorative || announced.is_some(), "StateIllustration requires label when decorative is false");
        div()
            .id(SharedString::from(format!("state-illustration:{}", self.art.name)))
            .flex_shrink_0()
            .max_w_full()
            .map(|frame| match width {
                Some(width) => frame.w(width).h(width / ASPECT),
                None => frame.w_full().aspect_ratio(ASPECT),
            })
            .when_some(announced, |frame, label| frame.role(Role::Image).aria_label(label))
            .children(source.map(|source| img(source).size_full()))
            .test_support()
    }
}

#[cfg(test)]
mod tests {
    use super::{StateIllustrationSize, rasterise, resolved_svg};
    use crate::base::illustrations::STATE_ILLUSTRATIONS;
    use crate::{Appearance, Density, Scheme};
    use gpui_kit::{HeadlessAppContext, platform};
    use std::sync::Arc;

    #[test]
    fn every_artwork_resolves_each_colour_role_from_the_appearance() {
        let text = platform::current_platform(true).text_system();
        let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
        app.update(|cx| {
            for scheme in [Scheme::Light, Scheme::Dark] {
                let a = Appearance::initialize(cx, scheme);
                for art in STATE_ILLUSTRATIONS {
                    let svg = resolved_svg(art, &a, None);
                    assert!(!svg.contains("var("), "{} keeps a colour reference", art.name);
                    // GPUI's own SVG renderer draws it at the size it shows, with visible ink.
                    let image = rasterise(&svg, 256, 160).unwrap_or_else(|| panic!("{} does not render", art.name));
                    let size = image.size(0);
                    assert_eq!((size.width.0, size.height.0), (256, 160), "{}", art.name);
                    let drawn = image.as_bytes(0).unwrap().chunks(4).filter(|pixel| pixel[3] > 0).count();
                    assert!(drawn > 1000, "{} draws {drawn} pixels", art.name);
                }
            }
        });
    }

    struct Pair(Appearance);

    impl gpui_kit::Render for Pair {
        fn render(&mut self, _: &mut gpui_kit::Window, _: &mut gpui_kit::Context<Self>) -> impl gpui_kit::IntoElement {
            use crate::base::{StateIllustration, illustrations};
            use gpui_kit::ParentElement as _;
            gpui_kit::div()
                .child(StateIllustration::new(&self.0, &illustrations::SEARCH_EMPTY).label("Hidden"))
                .child(StateIllustration::new(&self.0, &illustrations::DATA_EMPTY).decorative(false).label("No data yet"))
        }
    }

    // As the web: decorative by default, so a label alone announces nothing;
    // `decorative(false)` announces the artwork as an image by its label.
    #[test]
    fn only_a_non_decorative_artwork_is_announced_by_its_label() {
        use gpui_kit::{AppContext as _, test::{TestQueryExt as _, TestWindowExt as _}};
        let text = platform::current_platform(true).text_system();
        let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
        let handle = app.update(|cx| {
            let a = Appearance::initialize(cx, Scheme::Light);
            gpui_kit::open_window(Default::default(), cx, |_, cx| cx.new(|_| Pair(a))).unwrap().0
        });
        app.update_window(handle.into(), |_, window, cx| {
            window.render_frame(cx);
            assert!(window.try_find_by_label("No data yet").is_some());
            assert!(window.try_find_by_label("Hidden").is_none());
        })
        .unwrap();
    }

    #[test]
    fn sizes_follow_the_md_control_height() {
        let text = platform::current_platform(true).text_system();
        let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
        app.update(|cx| {
            let a = Appearance::initialize(cx, Scheme::Light).region(Some(Density::Comfortable));
            assert_eq!(a.spatial().control_height_md() * 8., gpui_kit::px(256.));
            assert_eq!(StateIllustrationSize::default(), StateIllustrationSize::Md);
        });
    }
}
