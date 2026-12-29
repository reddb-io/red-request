use crate::specs::{SpecText, kbd as spec};
use crate::{Appearance, TextRole, TypeRole as _};
use gpui::{
    App, Div, ElementId, InteractiveElement as _, IntoElement, Keystroke, ParentElement as _,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _,
    TestSupportExt as _, Window, component::kbd::Kbd as KitKbd, div, px,
};
use gpui_kit as gpui;

/// The size of a key cap, each on a control step, so it follows Density.
#[derive(Clone, Copy, Default)]
pub enum KbdSize {
    /// The 3xs control step: the inline cap for menus and running text.
    ExtraSmall,
    /// The 2xs control step.
    Small,
    /// The xs control step.
    #[default]
    Medium,
    /// The sm control step.
    Large,
    /// The md control step, in the label role.
    ExtraLarge,
}

/// A read-only keyboard shortcut with a platform-formatted key cap.
#[derive(IntoElement)]
pub struct Kbd {
    appearance: Appearance,
    id: ElementId,
    text: SharedString,
    keys: Vec<SharedString>,
    separator: SharedString,
    label: Option<SharedString>,
    size: KbdSize,
}

impl Kbd {
    /// Shows the same keystroke that an application uses for its key binding.
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>, stroke: Keystroke) -> Self {
        Self::text(appearance, id, KitKbd::format(&stroke))
    }

    /// Shows one key cap with literal text, such as `Ctrl` or `K`, the same as
    /// the web's `<Kbd>K</Kbd>`.
    pub fn text(appearance: &Appearance, id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            text: text.into(),
            keys: Vec::new(),
            separator: "+".into(),
            label: None,
            size: KbdSize::default(),
        }
    }

    /// Draws a chord, one cap per key in order, as the web's `keys`. It replaces
    /// the single cap's text.
    pub fn keys(mut self, keys: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.keys = keys.into_iter().map(Into::into).collect();
        self
    }

    /// The mark between a chord's caps, `+` by default. Assistive technology
    /// hears the keys alone.
    pub fn separator(mut self, separator: impl Into<SharedString>) -> Self {
        self.separator = separator.into();
        self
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

/// One key cap from the Spec: its control step, caption code type, the muted
/// edge at the `sm` radius. The narrow inset and the minimum width stay here, as
/// on the web (`min-w-4 px-1` through `min-w-7 px-2.5`), with the web's tight leading.
fn cap(appearance: &Appearance, size: KbdSize, text: SharedString) -> Div {
    let (props, min_width, inset) = match size {
        KbdSize::ExtraSmall => (spec::Props { size: spec::Size::Xs }, px(16.), px(4.)),
        KbdSize::Small => (spec::Props { size: spec::Size::Sm }, px(18.), px(4.)),
        KbdSize::Medium => (spec::Props { size: spec::Size::Md }, px(20.), px(6.)),
        KbdSize::Large => (spec::Props { size: spec::Size::Lg }, px(24.), px(8.)),
        KbdSize::ExtraLarge => (spec::Props { size: spec::Size::Xl }, px(28.), px(10.)),
    };
    let role = if matches!(size, KbdSize::ExtraLarge) { appearance.label_role() } else { TextRole::Caption };
    spec::resolve(props)
        .root
        .apply_styled(div(), appearance)
        .type_role_tight(appearance, role)
        .font_family(appearance.mono_family())
        .flex_shrink_0()
        .min_w(min_width)
        .px(inset)
        .whitespace_nowrap()
        .child(text)
}

impl RenderOnce for Kbd {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let appearance = &self.appearance;
        if self.keys.is_empty() {
            let text = self.text;
            return cap(appearance, self.size, text.clone())
                .id(self.id)
                .test_support()
                .role(Role::Label)
                .aria_label(self.label.unwrap_or(text));
        }
        // A chord: caps a small gap apart, the separator in the muted caption.
        let spoken = self.keys.iter().map(SharedString::as_ref).collect::<Vec<_>>().join(" ");
        let separator = self.separator;
        let mut chord = div()
            .id(self.id)
            .test_support()
            .role(Role::Label)
            .aria_label(self.label.unwrap_or_else(|| spoken.into()))
            .flex()
            .flex_shrink_0()
            .items_center()
            .gap(appearance.spatial().gap_sm())
            .whitespace_nowrap();
        for (index, key) in self.keys.into_iter().enumerate() {
            if index > 0 {
                chord = chord.child(
                    div()
                        .type_role_tight(appearance, TextRole::Caption)
                        .text_color(SpecText::InkMuted.color(appearance))
                        .child(separator.clone()),
                );
            }
            chord = chord.child(cap(appearance, self.size, key));
        }
        chord
    }
}
