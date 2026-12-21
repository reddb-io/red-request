use crate::base::Carousel;
use crate::{Appearance, Scheme};
use gpui_kit::test::TestQueryExt as _;
use gpui_kit::{
    AppContext as _, Bounds, Context, ElementId, HeadlessAppContext, IntoElement, ParentElement as _, Render,
    Styled as _, Window, WindowBounds, WindowOptions, open_window, platform, point, px, size,
    test::TestWindowExt as _,
};
use std::sync::Arc;

struct Tips {
    appearance: Appearance,
    index: usize,
}

impl Render for Tips {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let a = &self.appearance;
        let view = cx.entity().downgrade();
        let slides = ["One", "Two", "Three"].map(|slide| slide.into_any_element()).into_iter().collect();
        a.canvas().size_full().child(
            Carousel::new(a, "tips", self.index, slides).label("Tips").on_change(move |index, _, cx| {
                view.update(cx, |view, cx| {
                    view.index = index;
                    cx.notify();
                })
                .ok();
            }),
        )
    }
}

// The web's Carousel: a labelled region, "1 of 3" between Previous and Next, and both
// wrapping past either end (kits/base/test/carousel.test.ts).
#[test]
fn reads_its_position_and_wraps_past_either_end_as_the_web_does() {
    let text = platform::current_platform(true).text_system();
    let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
    let (handle, view) = app.update(|cx| {
        let appearance = Appearance::initialize(cx, Scheme::Light);
        open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds {
                    origin: point(px(0.), px(0.)),
                    size: size(px(480.), px(240.)),
                })),
                focus: false,
                show: false,
                ..Default::default()
            },
            cx,
            |_, cx| cx.new(|_| Tips { appearance, index: 0 }),
        )
        .unwrap()
    });
    app.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        assert!(window.try_find_by_label("Tips").is_some(), "the region takes the carousel's label");
        assert!(window.try_find_by_label("Previous slide").is_some());
        assert!(window.try_find_by_label("Next slide").is_some());
        assert!(window.try_find_by_label("1 of 3").is_some());
        window.within("tips").click((ElementId::from("tips"), "prev"), cx);
        window.render_frame(cx);
        assert_eq!(view.read(cx).index, 2, "Previous on the first slide wraps to the last");
        assert!(window.try_find_by_label("3 of 3").is_some());
        window.within("tips").click((ElementId::from("tips"), "next"), cx);
        window.render_frame(cx);
        assert_eq!(view.read(cx).index, 0, "Next on the last slide wraps to the first");
    })
    .unwrap();
}
