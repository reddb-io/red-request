use super::FieldSize;
use crate::{Appearance, IconName, specs::empty_state as spec};
use gpui_kit::{
    AnyElement, App, ElementId, InteractiveElement as _, IntoElement, ParentElement, RenderOnce, Role,
    SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window, div,
    prelude::FluentBuilder as _, px,
};

/// The title, the copy, the inset and the space between parts of the empty region, relative to
/// Density: the web's `xs` to `xl`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum EmptyStateSize {
    ExtraSmall,
    Small,
    #[default]
    Medium,
    Large,
    ExtraLarge,
}

impl From<FieldSize> for EmptyStateSize {
    fn from(size: FieldSize) -> Self {
        match size {
            FieldSize::Xs => Self::ExtraSmall,
            FieldSize::Sm => Self::Small,
            FieldSize::Md => Self::Medium,
            FieldSize::Lg => Self::Large,
            FieldSize::Xl => Self::ExtraLarge,
        }
    }
}

/// A named empty region with an explanation and application-owned actions.
#[derive(IntoElement)]
pub struct EmptyState {
    appearance: Appearance,
    id: ElementId,
    title: SharedString,
    description: Option<SharedString>,
    hint: Option<SharedString>,
    icon: Option<IconName>,
    media: Option<AnyElement>,
    actions: crate::Children,
    size: EmptyStateSize,
    bordered: bool,
}

impl EmptyState {
    /// Creates a medium empty region with a dashed boundary.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            title: title.into(),
            description: None,
            hint: None,
            icon: None,
            media: None,
            actions: crate::Children::new(),
            size: EmptyStateSize::default(),
            bordered: true,
        }
    }

    /// Explains why the region is empty or how to fill it.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Adds a literal command, path or key.
    pub fn hint(mut self, hint: impl Into<SharedString>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    /// Adds a decorative icon from the RedDB Base set.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Adds artwork above the title, in place of the icon.
    pub fn media(mut self, media: impl IntoElement) -> Self {
        self.media = Some(media.into_any_element());
        self
    }

    /// Appends an application-owned action to the centered row.
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.actions.push(action.into_any_element());
        self
    }

    /// Sets the size, relative to Density. Defaults to `Medium`.
    pub fn size(mut self, size: impl Into<EmptyStateSize>) -> Self {
        self.size = size.into();
        self
    }

    /// Sets whether to paint the dashed boundary.
    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }
}

impl RenderOnce for EmptyState {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        // The column, the dashed boundary, the sizes and the inks are the
        // Spec's (empty-state.spec.json), as the web's recipe extends it: the
        // parts are the root's own children, one gap apart, as on the web.
        let slots = spec::resolve(spec::Props {
            size: match self.size {
                EmptyStateSize::ExtraSmall => spec::Size::Xs,
                EmptyStateSize::Small => spec::Size::Sm,
                EmptyStateSize::Medium => spec::Size::Md,
                EmptyStateSize::Large => spec::Size::Lg,
                EmptyStateSize::ExtraLarge => spec::Size::Xl,
            },
            bordered: if self.bordered { spec::Bordered::True } else { spec::Bordered::False },
        });
        // A text part wraps inside the region instead of running past it.
        let text = |slot: &crate::specs::SpecSlot| slot.apply_text(div(), a).max_w_full().min_w_0();
        let glyph = a.system.tokens.choice_spacing(a.density()).glyph;
        div()
            .id(self.id)
            .test_support()
            .role(Role::Region)
            .aria_label(self.title.clone())
            .when_some(self.description.clone(), |region, description| {
                region.aria_description(description)
            })
            .map(|region| slots.root.apply_styled(region, a))
            .w_full()
            .min_w_0()
            // The web's region inherits the page's ink and family; GPUI sets them here.
            .text_color(a.palette().ink.gpui())
            .font_family(a.sans_family())
            .children(
                self.media
                    .or_else(|| self.icon.map(|icon| icon.render(px(glyph)).into_any_element()))
                    .map(|media| slots.media.apply(div(), a).child(media)),
            )
            .child(text(&slots.title).child(self.title))
            .when_some(self.description, |region, description| {
                region.child(
                    text(&slots.description)
                        // The web's `max-w-prose`, which the Spec does not carry.
                        .max_w(crate::base::prose_measure(a, window))
                        .child(description),
                )
            })
            .when_some(self.hint, |region, hint| {
                // The web's `px-2 py-1`: fixed insets around a literal.
                region.child(text(&slots.hint).px(px(8.)).py(px(4.)).child(hint))
            })
            .when(!self.actions.is_empty(), |region| {
                // The web's `pt-1` above the row.
                region.child(slots.actions.apply(div(), a).pt(px(4.)).children(self.actions))
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Scheme;
    use gpui_kit::{
        AppContext as _, Bounds, Context, HeadlessAppContext, Render, WindowBounds, WindowOptions,
        open_window, platform, point, size, test::TestWindowExt as _,
    };
    use std::sync::Arc;

    struct Regions {
        a: Appearance,
    }

    impl Render for Regions {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let a = &self.a;
            let act = |id: &'static str| div().id(id).test_support().w(px(40.)).h(px(24.));
            div()
                .flex()
                .flex_col()
                .child(EmptyState::new(a, "md", "No requests").action(act("md-act")))
                .child(
                    EmptyState::new(a, "sm", "No requests")
                        .size(EmptyStateSize::Small)
                        .action(act("sm-act")),
                )
        }
    }

    #[test]
    fn the_region_pads_as_the_web_by_size() {
        let text = platform::current_platform(true).text_system();
        let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
        let (handle, inset_lg) = app.update(|cx| {
            let a = Appearance::initialize(cx, Scheme::Light);
            let inset_lg = a.spatial().inset_lg();
            let (handle, _) = open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds {
                        origin: point(px(0.), px(0.)),
                        size: size(px(600.), px(600.)),
                    })),
                    focus: false,
                    show: false,
                    ..Default::default()
                },
                cx,
                |_, cx| cx.new(|_| Regions { a }),
            )
            .unwrap();
            (handle, inset_lg)
        });
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            let below = |region: &'static str, last: &'static str| {
                window.find(region).bounds().bottom() - window.find(last).bounds().bottom()
            };
            // Inside the 1px dashed edge: the web's `py-10` at md, `inset-lg` at sm.
            assert_eq!(below("md", "md-act"), px(40.) + px(1.));
            assert_eq!(below("sm", "sm-act"), inset_lg + px(1.));
        })
        .unwrap();
    }
}
