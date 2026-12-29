use super::{FieldSize, motion, spec_sizes::field_step};
use crate::{Appearance, specs::divider as spec};
use gpui::{
    App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, Role,
    SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window,
    accesskit::Orientation, div, prelude::FluentBuilder as _, px,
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
    size: FieldSize,
}

impl Divider {
    /// Creates a horizontal separator.
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            orientation: DividerOrientation::default(),
            label: None,
            size: FieldSize::default(),
        }
    }

    /// Sets the painted direction and the orientation exposed to assistive technology.
    pub fn orientation(mut self, orientation: DividerOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// The size of the label and of the space around the rule, relative to Density; the rule stays
    /// a hairline. Defaults to `Md`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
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
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance.for_app(cx);
        let s = a.spatial();
        let margin = match self.size {
            FieldSize::Xs => px(0.),
            FieldSize::Sm => s.gap_sm() / 2.,
            FieldSize::Md => s.gap_sm(),
            FieldSize::Lg => s.gap_md(),
            FieldSize::Xl => s.gap_lg(),
        };
        let horizontal = matches!(self.orientation, DividerOrientation::Horizontal);
        let label = self.label.filter(|_| horizontal);
        // The hairline, its muted fill and the labelled row are the Spec's
        // (divider.spec.json), as the web's recipe extends it.
        let slots = spec::resolve(spec::Props {
            orientation: if horizontal { spec::Orientation::Horizontal } else { spec::Orientation::Vertical },
            labelled: if label.is_some() { spec::Labelled::True } else { spec::Labelled::False },
            size: field_step!(spec, self.size),
        });
        // A label that changes while it is watched comes in as a new row does; the rules keep still.
        let words = ElementId::from((self.id.clone(), "label"));
        let arrival = label.as_ref().and_then(|label| motion::text_arrival(words, label, a, window, cx));
        let root = div()
            .id(self.id)
            .test_support()
            .role(Role::Splitter)
            .map(|root| slots.root.apply_styled(root, a));
        // The web's outer margin and a vertical rule's stretch, which the Spec does not carry.
        let root = if horizontal {
            root.aria_orientation(Orientation::Horizontal).my(margin)
        } else {
            root.aria_orientation(Orientation::Vertical).mx(margin).self_stretch()
        };
        root.when_some(label, |row, label| {
            row.aria_label(label.clone())
                .child(slots.rule.apply(div(), a))
                .child(
                    slots
                        .label
                        .apply_text(div(), a)
                        .when_some(arrival, |words, frame| words.relative().top(frame.offset).opacity(frame.opacity))
                        .child(label),
                )
                .child(slots.rule.apply(div(), a))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::base::status_size_tests::{SIZES, headless, window};
    use crate::{Density, MotionLevel, Scheme, TextRole};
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

    /// A rule and a labelled one at every size between two blocks, the label the host's to change.
    struct Sized {
        a: Appearance,
        word: std::rc::Rc<std::cell::Cell<&'static str>>,
    }

    impl Render for Sized {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let a = &self.a;
            div().w(px(400.)).flex().flex_col().children(SIZES.iter().enumerate().flat_map(|(i, &size)| {
                let id = |name: &str| SharedString::from(format!("{name}-{i}"));
                let block = |name: SharedString| {
                    div().id(name.clone()).test_support().role(Role::Group).aria_label(name).flex_none().h(px(10.)).into_any_element()
                };
                let rule = Divider::new(a, id("rule")).size(size).label(self.word.get());
                [block(id("above")), rule.into_any_element(), block(id("below"))]
            }))
        }
    }

    // The web's classes (`kits/base/test/skeleton-sizes.test.ts`): the space outside the rule and
    // the label's role step up, and a label that changes keeps the rules where they are.
    #[test]
    fn a_sized_rule_steps_its_space_and_keeps_still_when_its_label_changes() {
        let mut app = headless();
        for density in Density::ALL {
            let word = std::rc::Rc::new(std::cell::Cell::new("Today"));
            let shared = word.clone();
            let (handle, a) = window(&mut app, |a| Sized { a, word: shared }, density, MotionLevel::Tactile);
            let s = a.spatial();
            let margins = [px(0.), s.gap_sm() / 2., s.gap_sm(), s.gap_md(), s.gap_lg()];
            let read = |app: &mut HeadlessAppContext| {
                app.update_window(handle, |_, window, cx| {
                    window.refresh();
                    window.render_frame(cx);
                    [0, 1, 2, 3, 4].map(|i| {
                        let of = |name: &str| window.find(SharedString::from(format!("{name}-{i}"))).bounds();
                        (of("rule").top() - of("above").bottom(), of("below").top() - of("rule").bottom(), of("rule").size.height)
                    })
                })
                .unwrap()
            };
            let before = read(&mut app);
            for (i, (above, below, tall)) in before.into_iter().enumerate() {
                for space in [above, below] {
                    assert!((space - margins[i]).abs() < px(0.6), "{density:?} {:?}: {space:?}, not {:?}", SIZES[i], margins[i]);
                }
                let role = [TextRole::Caption, TextRole::Caption, TextRole::Caption, TextRole::Label, TextRole::Body][i];
                assert!(tall >= a.text_size(role), "{density:?} {:?} is {tall:?} tall", SIZES[i]);
            }
            word.set("Yesterday");
            assert_eq!(read(&mut app), before, "{density:?}");
        }
    }
}
