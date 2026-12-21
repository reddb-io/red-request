use crate::base::Logo;
use crate::{Appearance, Density, Scheme};
use gpui_kit::test::TestQueryExt as _;
use gpui_kit::{
    AppContext as _, Bounds, Context, HeadlessAppContext, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, Styled as _, TestSupportExt as _, Window, WindowBounds,
    WindowOptions, div, open_window, platform, point, px, size, test::TestWindowExt as _,
};
use std::sync::Arc;

struct Stage {
    appearance: Appearance,
}

impl Render for Stage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let a = &self.appearance;
        a.canvas().size_full().child(
            div()
                .flex()
                .items_start()
                .child(div().id("default").test_support().flex().child(Logo::new(a)))
                .child(div().id("minimum").test_support().flex().child(Logo::new(a).height(px(16.)))),
        )
    }
}

#[test]
fn a_logo_holds_the_web_box_a_32px_symbol_inside_its_clearspace_and_a_gap_sm_margin() {
    let text = platform::current_platform(true).text_system();
    let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
    for density in Density::ALL {
        let (handle, margin) = app.update(|cx| {
            let appearance = Appearance::initialize(cx, Scheme::Light).region(Some(density));
            let margin = appearance.spatial().gap_sm();
            let handle =             open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds {
                        origin: point(px(0.), px(0.)),
                        size: size(px(640.), px(200.)),
                    })),
                    focus: false,
                    show: false,
                    ..Default::default()
                },
                cx,
                |_, cx| cx.new(|_| Stage { appearance }),
            )
            .unwrap()
            .0;
            (handle, margin)
        });
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            // The h128 lockup is 509×128, so a 32px symbol draws it 127.25px wide.
            for (id, symbol) in [("default", 32.), ("minimum", 16.)] {
                let bounds = window.find(id).bounds();
                let clearspace = symbol * 0.25;
                let expected_height = px(symbol + 2. * clearspace) + margin * 2.;
                let expected_width = px(symbol * 509. / 128. + 2. * clearspace) + margin * 2.;
                assert!(
                    (bounds.size.height - expected_height).abs() < px(0.5),
                    "{density:?} {id}: {:?} tall, not {expected_height:?}",
                    bounds.size.height
                );
                assert!(
                    (bounds.size.width - expected_width).abs() < px(0.5),
                    "{density:?} {id}: {:?} wide, not {expected_width:?}",
                    bounds.size.width
                );
            }
        })
        .unwrap();
    }
}
