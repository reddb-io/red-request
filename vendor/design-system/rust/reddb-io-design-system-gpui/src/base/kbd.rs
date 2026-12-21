use crate::{Appearance, TextRole, TypeRole as _};
use gpui::{
    App, ElementId, InteractiveElement as _, IntoElement, Keystroke, ParentElement as _,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _,
    TestSupportExt as _, Window, component::kbd::Kbd as KitKbd, div, px,
};
use gpui_kit as gpui;

/// The typographic size of a key cap, independent of Density.
#[derive(Clone, Copy, Default)]
pub enum KbdSize {
    Small,
    #[default]
    Medium,
}

/// A read-only keyboard shortcut with a platform-formatted key cap.
#[derive(IntoElement)]
pub struct Kbd {
    appearance: Appearance,
    id: ElementId,
    text: SharedString,
    label: Option<SharedString>,
    size: KbdSize,
}

impl Kbd {
    /// Shows the same keystroke that an application uses for its key binding.
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>, stroke: Keystroke) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            text: KitKbd::format(&stroke).into(),
            label: None,
            size: KbdSize::default(),
        }
    }

    /// Shows one key cap with literal text, such as `Ctrl` or `K`, the same as
    /// the web's `<Kbd keys={["Ctrl"]}>`: for a shortcut drawn one cap per key.
    pub fn text(appearance: &Appearance, id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            text: text.into(),
            label: None,
            size: KbdSize::default(),
        }
    }

    /// Supplies a localized spoken description of the shortcut.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Sets the key cap size.
    pub fn size(mut self, size: KbdSize) -> Self {
        self.size = size;
        self
    }
}

impl RenderOnce for Kbd {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let appearance = &self.appearance;
        let typography = appearance.system.tokens.typography();
        // The web key cap: `md` on the xs control height, `sm` on 3xs, so both
        // follow Density (20px and 16px at Comfortable).
        let spatial = appearance.spatial();
        let (height, inset) = match self.size {
            KbdSize::Small => (spatial.control_height_3xs(), px(4.)),
            KbdSize::Medium => (spatial.control_height_xs(), px(6.)),
        };
        let text = self.text;
        div()
            .id(self.id)
            .test_support()
            .role(Role::Label)
            .aria_label(self.label.unwrap_or_else(|| text.clone()))
            .flex()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .h(height)
            .min_w(height)
            .px(inset)
            .border_1()
            .border_color(
                appearance
                    .system
                    .tokens
                    .measure_colors(appearance.scheme())
                    .muted_surface
                    .gpui(),
            )
            .rounded(
                typography
                    .choice_radius
                    .map_or_else(|| appearance.radius(), px),
            )
            .type_role_tight(appearance, TextRole::Caption)
            .font_family(appearance.mono_family())
            .text_color(appearance.palette().ink.gpui())
            .whitespace_nowrap()
            .child(text)
    }
}
