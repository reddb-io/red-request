//! Pins the patched GPUI text layer (`patches/README.md`) to what Blink draws,
//! with the crate's own Space Grotesk faces and the platform's text system.
//!
//! These hold only on the patched layer, which a build opts into from its root
//! manifest: native/gpui's own, and a synced crate's through the Producer's
//! `appendGpuiTestManifest` (scripts/producer/src/gpui-test-manifest.ts). On
//! the unpatched layer the baseline is GPUI's unrounded one, and they fail.

use gpui_kit::{Font, FontWeight, HeadlessAppContext, font, platform, px};
use std::sync::Arc;

fn app() -> HeadlessAppContext {
    // A headless platform has no real text system; the windowed one's shapes with
    // DirectWrite, Core Text or cosmic-text, as an application does.
    let text = platform::current_platform(false).text_system();
    let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
    app.update(|cx| {
        cx.text_system()
            .add_fonts(vec![
                include_bytes!("../../assets/fonts/SpaceGrotesk-Regular.ttf").as_slice().into(),
                include_bytes!("../../assets/fonts/SpaceGrotesk-Medium.ttf").as_slice().into(),
                include_bytes!("../../assets/fonts/SpaceGrotesk-SemiBold.ttf").as_slice().into(),
            ])
            .unwrap();
    });
    app
}

#[test]
fn with_the_patch_a_12px_line_puts_its_baseline_where_blink_does() {
    let mut app = app();
    app.update(|cx| {
        let text = cx.text_system();
        let medium = text.resolve_font(&Font { weight: FontWeight::MEDIUM, ..font("Space Grotesk") });
        // Space Grotesk's 0.984em ascent and 0.292em descent round to 12 and 4
        // at 12px; Blink floors the 13.2px line's half-leading to -2, so the
        // baseline is 10px down, not GPUI's unrounded 10.75.
        assert_eq!(text.baseline_offset(medium, px(12.), px(13.2)), px(10.));
        assert_eq!(text.baseline_offset(medium, px(12.), px(16.)), px(12.));
    });
}

#[test]
fn adjacent_half_pixel_margins_survive_until_the_row_edges_snap() {
    use crate::base::status_size_tests::window;
    use crate::{Density, MotionLevel};
    use gpui_kit::{
        Context, InteractiveElement as _, IntoElement, ParentElement as _, Render, Styled as _, TestSupportExt as _, Window,
        div, test::TestWindowExt as _,
    };

    struct Rows;
    impl Render for Rows {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().flex().flex_col().children(["first", "second"].map(|id| {
                div().id(id).test_support().mt(px(0.5)).h(px(20.))
            }))
        }
    }

    let mut app = app();
    let (handle, _) = window(&mut app, |_| Rows, Density::Comfortable, MotionLevel::Calm);
    app.update_window(handle, |_, window, cx| {
        for (scale, first) in [(1., 1.), (2., 0.5)] {
            window.set_scale_factor(scale);
            window.render_frame(cx);
            assert_eq!(window.find("first").bounds().top(), px(first));
            assert_eq!(window.find("second").bounds().bottom(), px(41.));
        }
    })
    .unwrap();
}

#[test]
fn a_link_keeps_its_line_box_and_full_hit_target_at_each_scale() {
    use crate::base::{Link, status_size_tests::window};
    use crate::{Appearance, Density, MotionLevel, TextRole};
    use gpui_kit::{
        Context, InteractiveElement as _, IntoElement, ParentElement as _, Render, Styled as _, TestSupportExt as _, Window,
        div, test::TestWindowExt as _,
    };

    struct Line(Appearance);
    impl Render for Line {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().flex().flex_col().p(px(24.)).child(
                div().id("line").test_support().flex().flex_col()
                    .child(Link::new(&self.0, "home", "Home", "/", |_, _, _, _| {})),
            )
        }
    }

    let mut app = app();
    let (handle, a) = window(&mut app, Line, Density::Comfortable, MotionLevel::Calm);
    app.update_window(handle, |_, window, cx| {
        for scale in [1., 2.] {
            window.set_scale_factor(scale);
            window.render_frame(cx);
            assert_eq!(window.find("line").bounds().size.height, a.text_line_height(TextRole::Body));
            assert_eq!(window.find("home").bounds().size.height, a.spatial().target_min());
        }
    })
    .unwrap();
}

#[test]
fn with_the_patch_a_line_centred_on_a_half_pixel_lands_on_the_webs_pixel() {
    use gpui_kit::{
        AppContext as _, Bounds, Context, IntoElement, ParentElement as _, Pixels, Render, Styled as _, Window,
        WindowBounds, WindowOptions, base::ElementExt as _, div, open_window, point, size, test::TestWindowExt as _,
    };
    use std::{cell::Cell, rc::Rc};
    struct Row(Rc<Cell<Option<(Bounds<Pixels>, f32)>>>);
    impl Render for Row {
        fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            // A 20px line in a row one device pixel taller: its offset is half a
            // device pixel, which Blink snaps down the page and GPUI toward zero.
            let scale = window.scale_factor();
            let seen = self.0.clone();
            div().flex().items_center().h(px(20. + 1. / scale)).child(
                div().w(px(40.)).h(px(20.)).on_prepaint(move |bounds, _, _| seen.set(Some((bounds, scale)))),
            )
        }
    }
    let seen = Rc::new(Cell::new(None));
    let mut app = app();
    let handle = app.update(|cx| {
        let bounds = Bounds { origin: point(px(0.), px(0.)), size: size(px(200.), px(100.)) };
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            focus: false,
            show: false,
            ..Default::default()
        };
        let row = seen.clone();
        open_window(options, cx, move |_, cx| cx.new(|_| Row(row))).unwrap().0
    });
    app.update_window(handle, |_, window, cx| window.render_frame(cx)).unwrap();
    let (line, scale) = seen.get().expect("the line was laid out");
    assert_eq!(line.top(), px(1. / scale));
    // So a patched build (`blink-layout`) adds no inset of its own: it would push the
    // line, and an icon beside it, a pixel past the web's.
    app.update(|cx| {
        let a = crate::Appearance::initialize(cx, crate::Scheme::Light);
        let line = a.text_line_height(crate::TextRole::Body);
        assert_eq!(a.centred_line_inset(line + px(1.), crate::TextRole::Body), px(0.));
    });
}
