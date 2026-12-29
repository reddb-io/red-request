use crate::specs::avatar as spec;
use super::IconSize;
use super::content::icon_box;
use crate::{Appearance, IconName};
use gpui::{
    App, ElementId, ImageSource, InteractiveElement as _, IntoElement, ObjectFit,
    ParentElement as _, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    Styled as _, StyledImage as _, TestSupportExt as _, Window,
    base::{Avatar as KitAvatar, AvatarFallback},
    div, img,
};
use gpui_kit as gpui;

/// Avatar diameters in the RedDB control size scale.
#[derive(Clone, Copy, Default)]
pub enum AvatarSize {
    /// The xs control step in caption type, with a caption-glyph icon.
    ExtraSmall,
    Small,
    #[default]
    Medium,
    Large,
    /// The xl control step in heading type, for the person a page is about.
    ExtraLarge,
}

impl From<super::FieldSize> for AvatarSize {
    fn from(size: super::FieldSize) -> Self {
        match size {
            super::FieldSize::Xs => Self::ExtraSmall,
            super::FieldSize::Sm => Self::Small,
            super::FieldSize::Md => Self::Medium,
            super::FieldSize::Lg => Self::Large,
            super::FieldSize::Xl => Self::ExtraLarge,
        }
    }
}

/// A named portrait with initials or other short text when the image is unavailable.
#[derive(IntoElement)]
pub struct Avatar {
    appearance: Appearance,
    id: ElementId,
    name: SharedString,
    fallback: SharedString,
    icon: Option<IconName>,
    source: Option<ImageSource>,
    size: AvatarSize,
}

impl Avatar {
    /// Creates a medium avatar with the accessible name and visible fallback text.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        name: impl Into<SharedString>,
        fallback: impl Into<SharedString>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            name: name.into(),
            fallback: fallback.into(),
            icon: None,
            source: None,
            size: AvatarSize::default(),
        }
    }

    /// Shows a decorative icon from the RedDB Base set in place of the fallback
    /// text, as the web's `icon`, whenever the image is unavailable.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Sets a GPUI image source, the web's `src`. The fallback also covers pending and failed loads.
    pub fn source(mut self, source: impl Into<ImageSource>) -> Self {
        self.source = Some(source.into());
        self
    }

    /// Sets the avatar's density-aware diameter.
    pub fn size(mut self, size: AvatarSize) -> Self {
        self.size = size;
        self
    }
}

impl RenderOnce for Avatar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let appearance = &self.appearance;
        let spatial = appearance.spatial();
        // The Spec's size: the control step, its type role, and the web Icon's
        // own size step for an icon fallback.
        let (size, glyph) = match self.size {
            AvatarSize::ExtraSmall => (spec::Size::Xs, icon_box(appearance, IconSize::Xs)),
            AvatarSize::Small => (spec::Size::Sm, spatial.icon_size_sm()),
            AvatarSize::Medium => (spec::Size::Md, spatial.icon_size_md()),
            AvatarSize::Large => (spec::Size::Lg, spatial.icon_size_lg()),
            AvatarSize::ExtraLarge => (spec::Size::Xl, spatial.icon_size_xl()),
        };
        let slots = spec::resolve(spec::Props { size });
        let extent = slots.root.resolve_box(appearance).unwrap_or(spatial.control_height_md());
        let fallback_slot = slots.fallback;
        let fallback_appearance = appearance.clone();
        let fallback = move || {
            let face = fallback_slot
                .apply_styled(div(), &fallback_appearance)
                .id("fallback")
                .test_support()
                .size(extent);
            match self.icon {
                Some(icon) => face.child(icon.render(glyph)),
                None => face.child(self.fallback.clone()),
            }
            .into_any_element()
        };
        let content = match self.source {
            Some(source) => img(source)
                .id("image")
                .size(extent)
                .rounded_full()
                .object_fit(ObjectFit::Cover)
                .with_loading(fallback.clone())
                .with_fallback(fallback)
                .into_any_element(),
            None => fallback(),
        };
        slots
            .root
            .apply_styled(div(), appearance)
            .font_family(appearance.sans_family())
            .id(self.id)
            .test_support()
            .role(Role::Image)
            .aria_label(self.name)
            .flex_shrink_0()
            .child(KitAvatar::new().fallback(AvatarFallback::new().child(content)))
    }
}
