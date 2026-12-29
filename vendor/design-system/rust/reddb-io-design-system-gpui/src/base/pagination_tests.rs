use crate::base::Pagination;
use crate::{Appearance, Scheme};
use gpui_kit::test::TestQueryExt as _;
use gpui_kit::{
    AppContext as _, Bounds, ElementId, Context, HeadlessAppContext, IntoElement, ParentElement as _, Render,
    Styled as _, Window, WindowBounds, WindowOptions, open_window, platform, point, px, size,
    test::TestWindowExt as _,
};
use std::sync::Arc;

fn id(pager: &'static str, part: &'static str) -> ElementId {
    (ElementId::from(pager), part).into()
}

struct Stage {
    appearance: Appearance,
}

impl Render for Stage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let a = &self.appearance;
        a.canvas()
            .size_full()
            .flex()
            .flex_col()
            .child(Pagination::new(a, "listed", "Results", 2, 9).pages([1, 2, 3]).on_change(|_, _, _| {}))
            .child(Pagination::new(a, "stepped", "Archive", 2, 9).next_label("Next").on_change(|_, _, _| {}))
    }
}

// The web's Pagination (kits/base/src/Pagination.svelte): it lists the pages it
// is given, and draws Previous or Next only when labelled.
#[test]
fn lists_the_given_pages_and_draws_only_the_labelled_steps_as_the_web_does() {
    let text = platform::current_platform(true).text_system();
    let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
    let handle = app.update(|cx| {
        let appearance = Appearance::initialize(cx, Scheme::Light);
        open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds {
                    origin: point(px(0.), px(0.)),
                    size: size(px(640.), px(160.)),
                })),
                focus: false,
                show: false,
                ..Default::default()
            },
            cx,
            |_, cx| cx.new(|_| Stage { appearance }),
        )
        .unwrap()
        .0
    });
    app.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        assert!(window.try_find(id("listed", "page-3")).is_some());
        assert!(window.try_find(id("listed", "page-4")).is_none(), "only the given pages");
        assert!(window.try_find(id("listed", "previous")).is_none(), "no step without a label");
        assert!(window.try_find(id("listed", "next")).is_none());
        assert!(window.try_find(id("stepped", "previous")).is_none());
        assert!(window.try_find_by_label("Next").is_some());
    })
    .unwrap();
}
