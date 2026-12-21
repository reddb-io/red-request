use crate::{Appearance, specs::divider as spec};
use gpui::{
    App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, Role,
    SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window,
    accesskit::Orientation, div, prelude::FluentBuilder as _,
};
use gpui_kit as gpui;

/// The direction of the separation rule.
#[derive(Clone, Copy, Default)]
pub enum DividerOrientation {
    #[default]
    Horizontal,
    Vertical,
}

/// A noninteractive separator with density-aware spacing.
#[derive(IntoElement)]
pub struct Divider {
    appearance: Appearance,
    id: ElementId,
    orientation: DividerOrientation,
    label: Option<SharedString>,
}

impl Divider {
    /// Creates a horizontal separator.
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            orientation: DividerOrientation::default(),
            label: None,
        }
    }

    /// Sets the painted direction and the orientation exposed to assistive technology.
    pub fn orientation(mut self, orientation: DividerOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Draws a caption between two rules and names the separator with it, as
    /// the web's `label`. Horizontal only: a vertical rule draws no label.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

impl RenderOnce for Divider {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let gap = a.spatial().gap_sm();
        let horizontal = matches!(self.orientation, DividerOrientation::Horizontal);
        let label = self.label.filter(|_| horizontal);
        // The hairline, its muted fill and the labelled row are the Spec's
        // (divider.spec.json), as the web's recipe extends it.
        let slots = spec::resolve(spec::Props {
            orientation: if horizontal { spec::Orientation::Horizontal } else { spec::Orientation::Vertical },
            labelled: if label.is_some() { spec::Labelled::True } else { spec::Labelled::False },
        });
        let root = div()
            .id(self.id)
            .test_support()
            .role(Role::Splitter)
            .map(|root| slots.root.apply_styled(root, a));
        // The web's outer margin and a vertical rule's stretch, which the Spec does not carry.
        let root = if horizontal {
            root.aria_orientation(Orientation::Horizontal).my(gap)
        } else {
            root.aria_orientation(Orientation::Vertical).mx(gap).self_stretch()
        };
        root.when_some(label, |row, label| {
            row.aria_label(label.clone())
                .child(slots.rule.apply(div(), a))
                .child(slots.label.apply_text(div(), a).child(label))
                .child(slots.rule.apply(div(), a))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Scheme;
    use gpui::{
        AppContext as _, Bounds, Context, HeadlessAppContext, Render, WindowBounds, WindowOptions,
        open_window, platform, point, px, size, test::TestWindowExt as _,
    };
    use std::sync::Arc;

    struct Rules {
        a: Appearance,
    }

    impl Render for Rules {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let a = &self.a;
            div()
                .flex()
                .flex_col()
                .w(px(400.))
                .child(Divider::new(a, "plain"))
                .child(Divider::new(a, "labelled").label("Or continue with"))
                .child(Divider::new(a, "upright").orientation(DividerOrientation::Vertical).label("Ignored"))
        }
    }

    #[test]
    fn a_label_sits_between_two_rules_and_only_a_horizontal_rule_draws_one() {
        let text = platform::current_platform(true).text_system();
        let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
        let handle = app.update(|cx| {
            let a = Appearance::initialize(cx, Scheme::Light);
            let (handle, _) = open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds {
                        origin: point(px(0.), px(0.)),
                        size: size(px(400.), px(300.)),
                    })),
                    focus: false,
                    show: false,
                    ..Default::default()
                },
                cx,
                |_, cx| cx.new(|_| Rules { a }),
            )
            .unwrap();
            handle
        });
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            // The plain rule is the 1px hairline; the labelled one is as tall as its caption.
            assert_eq!(window.find("plain").bounds().size.height, px(1.));
            assert!(window.find("labelled").bounds().size.height > px(1.));
            // A vertical rule stays a 1px hairline whatever label it is given.
            assert_eq!(window.find("upright").bounds().size.width, px(1.));
        })
        .unwrap();
    }
}
