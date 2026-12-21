use crate::base::{Button, Tooltip};
use crate::{Appearance, Scheme};
use gpui_kit::{
    App, AppContext as _, Bounds, Context, IntoElement, ParentElement as _, Render, Role,
    Styled as _, Window, WindowBounds, WindowOptions, HeadlessAppContext, open_window, platform,
    point, px, size, test::{TestQueryExt as _, TestWindowExt as _},
};
use std::sync::Arc;

/// The web's example: a Button you already have, decorated by `child`.
struct Help(Appearance);

impl Render for Help {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.0.canvas().size_full().p(px(80.)).child(
            Tooltip::new(&self.0, "tip", "Help", "Explanation")
                .child(Button::new(&self.0, "help", "Help")),
        )
    }
}

// The web's `child`: hover over a trigger you already have shows the hint, and
// Escape dismisses it.
#[test]
fn a_decorated_trigger_shows_the_hint_on_hover() {
    let text = platform::current_platform(true).text_system();
    let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
    let (handle, _) = app.update(|cx| {
        let appearance = Appearance::initialize(cx, Scheme::Light);
        let bounds = Bounds { origin: point(px(0.), px(0.)), size: size(px(480.), px(320.)) };
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            focus: true,
            show: false,
            ..Default::default()
        };
        open_window(options, cx, |_, cx| cx.new(|_| Help(appearance))).unwrap()
    });
    let mut step = |act: &dyn Fn(&mut Window, &mut App)| {
        app.update_window(handle.into(), |_, window, cx| {
            window.render_frame(cx);
            act(window, cx);
        })
        .unwrap();
        app.run_until_parked();
    };
    let hint = |window: &mut Window, _: &mut App| {
        window.try_find_by_label("Explanation").map(|hint| hint.role())
    };

    step(&|window, cx| window.hover("help", cx));
    step(&|window, cx| assert_eq!(hint(window, cx), Some(Some(Role::Tooltip))));
    step(&|window, cx| window.press("escape", cx));
    step(&|window, cx| assert_eq!(hint(window, cx), None, "Escape dismisses the hint"));
}
