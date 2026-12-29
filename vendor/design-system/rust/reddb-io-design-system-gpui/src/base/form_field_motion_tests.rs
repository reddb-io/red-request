//! A field's messages arriving, and its control refused, as on the web
//! (`kits/base/test/framework-numeric-entry.test.ts`).

use super::*;
use crate::{Appearance, MotionLevel, Scheme};
use gpui_kit::{
    AnyWindowHandle, AppContext as _, Bounds, Context, HeadlessAppContext, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, Role, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window,
    WindowBounds, WindowOptions, div, open_window, platform, point, px, size, test::TestQueryExt as _,
    test::TestWindowExt as _,
};
use std::{cell::Cell, rc::Rc, sync::Arc, time::Duration};

const ERROR: &str = "Enter an address.";

struct Mail {
    a: Appearance,
    refused: Rc<Cell<bool>>,
}

impl Render for Mail {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let field = Field::new(&self.a, "mail", "Mail").help("Your work address.");
        let field = if self.refused.get() { field.error(ERROR) } else { field };
        let control = div().id("box").test_support().role(Role::Group).aria_label("Box").h(px(28.)).w_full();
        div().p(px(20.)).w(px(300.)).child(field.control(None::<gpui_kit::FocusHandle>, control))
    }
}

/// The error's top and the control's left, as drawn now.
fn drawn(app: &mut HeadlessAppContext, handle: AnyWindowHandle) -> (Option<f32>, f32) {
    app.update_window(handle, |_, window, cx| {
        window.refresh();
        window.render_frame(cx);
        let error = window.try_find_by_label(ERROR).map(|error| error.bounds().origin.y.as_f32());
        (error, window.find_by_label("Box").bounds().origin.x.as_f32())
    })
    .unwrap()
}

fn mail(refused: bool) -> (HeadlessAppContext, AnyWindowHandle, Rc<Cell<bool>>, Appearance) {
    let text = platform::current_platform(true).text_system();
    let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
    let refused = Rc::new(Cell::new(refused));
    let shared = refused.clone();
    let (handle, a) = app.update(|cx| {
        let a = Appearance::initialize(cx, Scheme::Light);
        cx.set_reduce_motion(false);
        let a = a.for_app(cx).with_motion(MotionLevel::Playful);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds { origin: point(px(0.), px(0.)), size: size(px(400.), px(240.)) })),
            focus: false,
            show: false,
            ..Default::default()
        };
        let view = Mail { a: a.clone(), refused: shared };
        (open_window(options, cx, |_, cx| cx.new(|_| view)).unwrap().0, a)
    });
    (app, handle, refused, a)
}

#[test]
fn an_error_that_shows_up_later_comes_out_from_under_its_control_and_shakes_it() {
    let (mut app, handle, refused, a) = mail(false);
    let (none, still) = drawn(&mut app, handle);
    assert_eq!(none, None);
    refused.set(true);
    let (start, left) = drawn(&mut app, handle);
    assert_eq!(left, still, "the shake starts from the control's place");
    let (_, run) = a.pop().expect("playful pops");
    app.advance_clock(run.mul_f32(0.2));
    let (_, left) = drawn(&mut app, handle);
    assert!((left - still + 5.).abs() < 0.6, "5px to a side at playful: {left} from {still}");
    app.advance_clock(Duration::from_secs(2));
    let (rest, left) = drawn(&mut app, handle);
    assert_eq!(left, still);
    let rise = rest.expect("the error stays") - start.expect("the error is drawn at once");
    assert!((rise - 6.).abs() < 0.6, "6px under its control at playful: {rise}");
}

#[test]
fn an_error_there_on_the_first_render_is_simply_there() {
    let (mut app, handle, _, _) = mail(true);
    let first = drawn(&mut app, handle);
    app.advance_clock(Duration::from_secs(2));
    assert_eq!(first, drawn(&mut app, handle));
}
