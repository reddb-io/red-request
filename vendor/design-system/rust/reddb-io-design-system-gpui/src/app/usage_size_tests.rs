//! UsageMeter at every size: one meter whose value is the reading, with the breakdown under it.

use super::{UsageMeter, UsageSegment};
use crate::{
    Appearance, Density, MotionLevel, TextRole,
    base::status_size_tests::{SIZES, headless, window},
};
use gpui_kit::{
    Context, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, Render, Role, SharedString,
    StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window, div, px, test::TestQueryExt as _,
    test::TestWindowExt as _,
};

struct Sheet(Appearance);

impl Render for Sheet {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().flex().items_start().children(SIZES.iter().enumerate().map(|(i, &size)| {
            let name = SharedString::from(format!("usage-{i}"));
            div().id(name.clone()).test_support().role(Role::Group).aria_label(name).flex_none().w(px(220.)).child(
                UsageMeter::new(&self.0, SharedString::from(format!("tokens-{i}")), "Tokens", 64., 128.)
                    .unit("tokens")
                    .segments([UsageSegment::new("Input", 40.), UsageSegment::new("Output", 24.)])
                    .size(size),
            )
        }))
    }
}

#[test]
fn a_breakdown_follows_one_meter_at_every_size() {
    let mut app = headless();
    for density in [Density::Tiny, Density::Compact, Density::Comfortable, Density::Spacious] {
        let (handle, a) = window(&mut app, Sheet, density, MotionLevel::Tactile);
        let caption = a.text_line_height(TextRole::Caption);
        app.update_window(handle, |_, window, _| {
            for i in 0..SIZES.len() {
                let whole = window.find_by_label(&format!("usage-{i}")).bounds().size.height;
                let meter = window.find(ElementId::from(SharedString::from(format!("tokens-{i}"))));
                assert_eq!((meter.role(), meter.value()), (Some(Role::Meter), Some("64 / 128 tokens")));
                assert!(whole > meter.bounds().size.height + caption * 2., "{density:?} {:?}", SIZES[i]);
            }
        })
        .unwrap();
    }
}
