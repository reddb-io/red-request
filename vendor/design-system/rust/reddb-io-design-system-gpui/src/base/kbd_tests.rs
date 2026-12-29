use crate::base::{Kbd, KbdSize};
use crate::{Appearance, Scheme};
use gpui_kit::test::TestQueryExt as _;
use gpui_kit::{
    AppContext as _, Bounds, Context, HeadlessAppContext, IntoElement, ParentElement as _, Render,
    Styled as _, Window, WindowBounds, WindowOptions, open_window, platform, point, px, size,
    test::TestWindowExt as _,
};
use std::sync::Arc;

struct Stage {
    appearance: Appearance,
}

impl Render for Stage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let a = &self.appearance;
        a.canvas()
            .size_full()
            .flex()
            .items_start()
            .gap_4()
            .child(Kbd::text(a, "cap", "K"))
            .child(Kbd::text(a, "xs", "K").size(KbdSize::ExtraSmall))
            .child(Kbd::text(a, "small", "K").size(KbdSize::Small))
            .child(Kbd::text(a, "lg", "K").size(KbdSize::Large))
            .child(Kbd::text(a, "xl", "K").size(KbdSize::ExtraLarge))
            .child(Kbd::text(a, "chord", "").keys(["Ctrl", "K"]))
    }
}

// The web's key cap (kits/base/src/kbd.variants.ts): `xs`, `sm`, `md` and `lg`
// on the 3xs, 2xs, xs and sm control steps, each at least as wide as the web's minimum; a chord reads
// its keys without the separator.
#[test]
fn caps_stand_on_the_control_steps_and_a_chord_reads_its_keys_as_the_web_does() {
    let text = platform::current_platform(true).text_system();
    let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
    let (handle, spatial) = app.update(|cx| {
        let appearance = Appearance::initialize(cx, Scheme::Light);
        let spatial = appearance.spatial();
        let handle = open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds {
                    origin: point(px(0.), px(0.)),
                    size: size(px(320.), px(80.)),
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
        (handle, spatial)
    });
    app.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        let cap = window.find("cap").bounds();
        assert_eq!(cap.size.height, spatial.control_height_xs());
        assert!(cap.size.width >= px(20.));
        for (id, height, width) in [
            ("xs", spatial.control_height_3xs(), px(16.)),
            ("small", spatial.control_height_2xs(), px(18.)),
            ("lg", spatial.control_height_sm(), px(24.)),
            ("xl", spatial.control_height_md(), px(28.)),
        ] {
            let bounds = window.find(id).bounds();
            assert_eq!(bounds.size.height, height, "{id}");
            assert!(bounds.size.width >= width, "{id}");
        }
        assert!(window.try_find_by_label("Ctrl K").is_some());
    })
    .unwrap();
}
