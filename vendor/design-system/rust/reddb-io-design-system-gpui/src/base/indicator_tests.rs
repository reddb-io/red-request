//! Where an Indicator's mark stands: centred on its point, as the web's translate by half.

use super::status_size_tests::{headless, window};
use super::*;
use crate::{Appearance, Density, MotionLevel};
use gpui_kit::{
    Context, InteractiveElement as _, IntoElement, ParentElement as _, Render, Role, SharedString,
    StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window, div, px, test::TestWindowExt as _,
};

const PLACES: [(IndicatorPosition, f32, f32); 8] = [
    (IndicatorPosition::TopStart, 0., 0.),
    (IndicatorPosition::TopCenter, 0.5, 0.),
    (IndicatorPosition::TopEnd, 1., 0.),
    (IndicatorPosition::MiddleStart, 0., 0.5),
    (IndicatorPosition::MiddleEnd, 1., 0.5),
    (IndicatorPosition::BottomStart, 0., 1.),
    (IndicatorPosition::BottomCenter, 0.5, 1.),
    (IndicatorPosition::BottomEnd, 1., 1.),
];

struct Marks(Appearance);

impl Render for Marks {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let named = |name: String, width: f32, height: f32| {
            let name = SharedString::from(name);
            div().id(name.clone()).test_support().role(Role::Group).aria_label(name).flex_none().w(px(width)).h(px(height))
        };
        div().p(px(40.)).flex().items_start().gap(px(60.)).children(PLACES.iter().enumerate().map(|(i, &(position, ..))| {
            Indicator::new(&self.0)
                .position(position)
                .marker(named(format!("mark-{i}"), 14., 10.))
                .child(named(format!("face-{i}"), 40., 30.))
        }))
    }
}

#[test]
fn a_mark_is_centred_on_its_point_whatever_its_size() {
    let mut app = headless();
    let (handle, _) = window(&mut app, Marks, Density::Comfortable, MotionLevel::Calm);
    app.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        for (i, (position, across, down)) in PLACES.into_iter().enumerate() {
            let of = |name: &str| window.find(SharedString::from(format!("{name}-{i}"))).bounds();
            let (face, mark) = (of("face"), of("mark"));
            assert_eq!((mark.size.width, mark.size.height), (px(14.), px(10.)), "{position:?} keeps its size");
            let point = (face.left() + face.size.width * across, face.top() + face.size.height * down);
            let middle = mark.center();
            assert!((middle.x - point.0).abs() <= px(1.), "{position:?}: {middle:?} on {point:?}");
            assert!((middle.y - point.1).abs() <= px(1.), "{position:?}: {middle:?} on {point:?}");
        }
    })
    .unwrap();
}
