//! RecordDiff at every size, on the pixels the web's classes give
//! (`kits/data/test/record-diff-sizes.test.ts`), and the entries that join it.

use super::*;
use crate::{
    Appearance, Density, MotionLevel, TextRole,
    base::status_size_tests::{SIZES, headless, window},
};
use gpui_kit::{
    AnyWindowHandle, Context, ElementId, HeadlessAppContext, IntoElement, ParentElement as _, Pixels, Render, SharedString,
    Styled as _, Window, div, px, test::TestQueryExt as _, test::TestWindowExt as _,
};
use serde_json::json;
use std::{cell::Cell, rc::Rc, time::Duration};

fn frame<T>(app: &mut HeadlessAppContext, handle: AnyWindowHandle, read: impl FnOnce(&mut Window) -> T) -> T {
    app.update_window(handle, |_, window, cx| {
        window.refresh();
        window.render_frame(cx);
        read(window)
    })
    .unwrap()
}

fn record(a: &Appearance, id: impl Into<ElementId>) -> RecordDiff {
    let before = json!({ "replicas": 2, "region": "sa-east", "maintenance": true });
    let after = json!({ "replicas": 3, "region": "sa-east", "healthCheck": true });
    RecordDiff::new(a, id, before, after)
}

struct Sheet(Appearance);

impl Render for Sheet {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().flex().items_start().children(SIZES.iter().enumerate().map(|(i, &size)| {
            div().flex_none().w(px(230.)).child(record(&self.0, SharedString::from(format!("record-{i}"))).size(size))
        }))
    }
}

#[test]
fn a_record_is_as_tall_as_on_the_web_at_every_density() {
    let mut app = headless();
    let mut wrong = Vec::new();
    for density in Density::ALL {
        let (handle, a) = window(&mut app, Sheet, density, MotionLevel::Tactile);
        let s = a.spatial();
        let role = |role| a.text_line_height(role);
        let large = Appearance::whole_line(a.text_size(TextRole::Heading), 1.5);
        let lines = [role(TextRole::Caption), role(TextRole::Code), role(TextRole::Code), role(TextRole::Code), large];
        let around = [s.gap_sm(), s.gap_md(), s.inset_sm(), s.inset_md(), s.inset_md()];
        frame(&mut app, handle, |window| {
            for i in 0..SIZES.len() {
                let id = ElementId::from(SharedString::from(format!("record-{i}")));
                let whole = window.find(id.clone()).bounds().size.height;
                let count = window.find(ElementId::from((id, "summary"))).bounds().size.height;
                // Four entries under the count, which wraps where it is narrow, in a hairline.
                let web = count + lines[i] * 4. + around[i] * 2. + px(2.);
                if (whole - web).abs() > px(0.01) {
                    wrong.push(format!("{density:?} {:?}: {whole:?}, on the web {web:?}", SIZES[i]));
                }
            }
        });
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

struct Watched {
    a: Appearance,
    all: Rc<Cell<bool>>,
}

impl Render for Watched {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().p(px(20.)).w(px(600.)).child(record(&self.a, "record").show_unchanged(self.all.get()))
    }
}

#[test]
fn unchanged_fields_shown_again_rise_into_place() {
    let mut app = headless();
    let all = Rc::new(Cell::new(false));
    let shared = all.clone();
    let (handle, a) = window(&mut app, move |a| Watched { a, all: shared }, Density::Compact, MotionLevel::Playful);
    let same = "unchanged: region";
    assert!(!frame(&mut app, handle, |window| window.try_find_by_label(same).is_some()));
    all.set(true);
    let (_, run) = a.settle().expect("playful settles");
    let mut drawn = Vec::new();
    for _ in 0..60 {
        drawn.push(frame(&mut app, handle, |window| window.find_by_label(same).bounds().origin.y));
        app.advance_clock(run.mul_f32(0.03));
    }
    app.advance_clock(Duration::from_secs(2));
    let settled = frame(&mut app, handle, |window| window.find_by_label(same).bounds().origin.y);
    let lowest = drawn.iter().copied().fold(px(0.), Pixels::max);
    assert!(lowest > settled + px(1.), "{drawn:?}");
}
