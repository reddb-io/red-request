//! One window with what a test draws, and a press at a time in it.
use super::status_size_tests::{headless, window};
use crate::{Appearance, Density, MotionLevel};
use gpui_kit::{
    AnyElement, AnyWindowHandle, App, Context, ElementId, HeadlessAppContext, InteractiveElement as _, IntoElement, ParentElement as _,
    Render, Role, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window, div, px,
    test::TestWindowExt as _,
};

type Draw = Box<dyn Fn(&Appearance) -> Vec<AnyElement>>;

struct Page {
    a: Appearance,
    draw: Draw,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().p(px(20.)).w(px(400.)).flex().flex_col().items_start().children((self.draw)(&self.a))
    }
}

/// `child` in a cell 200px wide, found by `name`.
pub(crate) fn named(name: &'static str, child: impl IntoElement) -> AnyElement {
    div().id(name).test_support().role(Role::Group).aria_label(name).w(px(200.)).child(child).into_any_element()
}

pub(crate) fn text(name: &'static str) -> AnyElement {
    div().id(name).test_support().role(Role::Group).aria_label(name).child(name).into_any_element()
}

/// The id of a component's part, from the component's own down to it.
pub(crate) fn part(path: &[&'static str]) -> ElementId {
    let (id, parts) = path.split_first().expect("a component's id");
    parts.iter().fold(ElementId::from(*id), |id, part| ElementId::from((id, *part)))
}

/// The page in a window, drawn twice, so what reads its own place has it.
pub(crate) fn drawn(
    draw: impl Fn(&Appearance) -> Vec<AnyElement> + 'static,
) -> (HeadlessAppContext, AnyWindowHandle, Appearance) {
    let mut app = headless();
    let (handle, a) = window(&mut app, |a| Page { a, draw: Box::new(draw) }, Density::Compact, MotionLevel::Tactile);
    app.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        window.render_frame(cx);
    })
    .unwrap();
    (app, handle, a)
}

/// One press or key in its own update, and the frames that answer it.
pub(crate) fn step(app: &mut HeadlessAppContext, handle: AnyWindowHandle, act: impl FnOnce(&mut Window, &mut App)) {
    app.update_window(handle, |_, window, cx| act(window, cx)).unwrap();
    for _ in 0..2 {
        app.run_until_parked();
        app.update_window(handle, |_, window, cx| {
            window.refresh();
            window.render_frame(cx);
        })
        .unwrap();
    }
    app.run_until_parked();
}

pub(crate) fn look<R>(app: &mut HeadlessAppContext, handle: AnyWindowHandle, look: impl FnOnce(&mut Window) -> R) -> R {
    app.update_window(handle, |_, window, _| look(window)).unwrap()
}
