use crate::base::Popover;
use crate::{Appearance, Scheme};
use gpui_kit::{
    App, AppContext as _, Bounds, Context, ElementId, HeadlessAppContext, IntoElement,
    ParentElement as _, Render, Role, Styled as _, Window, WindowBounds, WindowOptions,
    base::Placement, div, open_window, platform, point, px, size,
    test::TestWindowExt as _,
};
use std::sync::Arc;

struct Options(Appearance);

impl Render for Options {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.0.canvas().size_full().pt(px(200.)).px(px(40.)).child(
            Popover::new(&self.0, "options", "Options", "Options")
                .side(Placement::Top)
                .side_offset(px(8.))
                .content(|_, _, _| div().child("Regions")),
        )
    }
}

// The web's `side` and `sideOffset`: the panel opens above its trigger, 8px away.
#[test]
fn a_popover_opens_on_its_side_at_its_offset() {
    let text = platform::current_platform(true).text_system();
    let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
    let (handle, _) = app.update(|cx| {
        let appearance = Appearance::initialize(cx, Scheme::Light);
        // At rest: the entrance would lift the panel 4px on its first frame.
        cx.set_reduce_motion(true);
        let bounds = Bounds { origin: point(px(0.), px(0.)), size: size(px(480.), px(400.)) };
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            focus: true,
            show: false,
            ..Default::default()
        };
        open_window(options, cx, |_, cx| cx.new(|_| Options(appearance))).unwrap()
    });
    let trigger = || (ElementId::from("options"), "trigger");
    let panel = || (ElementId::from("options"), "panel");
    let mut step = |act: &dyn Fn(&mut Window, &mut App)| {
        app.update_window(handle.into(), |_, window, cx| {
            window.render_frame(cx);
            act(window, cx);
        })
        .unwrap();
        app.run_until_parked();
    };
    step(&|window, cx| window.click(trigger(), cx));
    step(&|window, _| {
        let opened = window.find(panel());
        assert_eq!(opened.role(), Some(Role::Dialog));
        let gap = window.find(trigger()).bounds().top() - opened.bounds().bottom();
        assert_eq!(gap, px(8.), "the panel sits 8px above the trigger");
    });
}
