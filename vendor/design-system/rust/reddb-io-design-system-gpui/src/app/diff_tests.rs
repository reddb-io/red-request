//! Diff at every size, on the pixels the web's classes give (`kits/app/test/diff-sizes.test.ts`),
//! its panes level with each other, and the rows that join it.

use super::*;
use crate::{
    Appearance, Density, MotionLevel, TextRole,
    base::FieldSize,
    base::status_size_tests::{SIZES, headless, window},
};
use gpui_kit::{
    AnyWindowHandle, Context, ElementId, HeadlessAppContext, IntoElement, ParentElement as _, Pixels, Render, SharedString,
    Styled as _, Window, div, px, test::TestQueryExt as _, test::TestWindowExt as _,
};
use std::{cell::Cell, rc::Rc, time::Duration};

fn rows() -> Vec<DiffRow> {
    // A line with no text, and one only the old side has.
    vec![DiffRow::same("[server]"), DiffRow::same(""), DiffRow::removed("legacy"), DiffRow::changed("wait = 30", "wait = 60")]
}

fn frame<T>(app: &mut HeadlessAppContext, handle: AnyWindowHandle, read: impl FnOnce(&mut Window) -> T) -> T {
    app.update_window(handle, |_, window, cx| {
        window.refresh();
        window.render_frame(cx);
        read(window)
    })
    .unwrap()
}

/// Both layouts at every size.
struct Sheet(Appearance);

impl Render for Sheet {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let a = &self.0;
        div().flex().items_start().children(SIZES.iter().enumerate().map(|(i, &size)| {
            let id = |name: &str| SharedString::from(format!("{name}-{i}"));
            let sides = Diff::new(a, id("sides"), rows()).size(size).mode(DiffMode::SideBySide);
            div()
                .flex_none()
                .w(px(230.))
                .flex()
                .flex_col()
                .items_start()
                .child(Diff::new(a, id("inline"), rows()).size(size))
                .child(sides.before_label(id("Old")).after_label(id("New")))
        }))
    }
}

#[test]
fn a_comparison_is_as_tall_as_on_the_web_at_every_density() {
    let mut app = headless();
    let mut wrong = Vec::new();
    for density in Density::ALL {
        let (handle, a) = window(&mut app, Sheet, density, MotionLevel::Tactile);
        let s = a.spatial();
        let role = |role| a.text_line_height(role);
        let large = Appearance::whole_line(a.text_size(TextRole::Heading), 1.5);
        let lines = [role(TextRole::Caption), role(TextRole::Code), role(TextRole::Code), role(TextRole::Code), large];
        let around = [s.gap_sm(), s.gap_md(), s.inset_sm(), s.inset_md(), s.inset_md()];
        let label = role(a.label_role());
        let names = [role(TextRole::Caption), label, label, label, role(TextRole::Heading)];
        let over = [s.gap_sm(), s.gap_md(), s.inset_sm(), s.inset_sm(), s.inset_md()];
        // The panes take the width of the frame before.
        frame(&mut app, handle, |_| ());
        frame(&mut app, handle, |_| ());
        frame(&mut app, handle, |window| {
            let mut check = |what: &str, i: usize, drawn: Pixels, web: Pixels| {
                if (drawn - web).abs() > px(0.01) {
                    wrong.push(format!("{density:?} {what} {:?}: {drawn:?}, on the web {web:?}", SIZES[i]));
                }
            };
            for i in 0..SIZES.len() {
                let id = |name: &str| ElementId::from(SharedString::from(format!("{name}-{i}")));
                let tall = |name: &str| window.find(id(name)).bounds().size.height;
                // Five lines in one order, four beside each other.
                check("inline", i, tall("inline"), lines[i] * 5. + around[i] * 2. + px(2.));
                let sides = names[i] + over[i] * 2. + px(1.) + lines[i] * 4. + around[i] * 2.;
                check("side by side", i, tall("sides"), sides + px(2.));
                let split = ElementId::from((id("sides"), "split"));
                check("the divider", i, window.find(SplitView::divider_id(split)).bounds().size.height, sides);
            }
        });
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// A comparison that `step` moves on: a row joins it, then it is read the other way.
struct Watched {
    a: Appearance,
    step: Rc<Cell<usize>>,
}

impl Render for Watched {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let step = self.step.get();
        let mut rows = rows();
        if step > 0 {
            rows.insert(1, DiffRow::added("retries = 3"));
        }
        let mode = if step == 2 { DiffMode::SideBySide } else { DiffMode::Inline };
        div().p(px(20.)).w(px(600.)).child(Diff::new(&self.a, "diff", rows).mode(mode).size(FieldSize::Md))
    }
}

#[test]
fn both_sides_stay_level_and_a_row_that_joins_rises_into_place() {
    let mut app = headless();
    let step = Rc::new(Cell::new(0));
    let shared = step.clone();
    let (handle, a) = window(&mut app, move |a| Watched { a, step: shared }, Density::Compact, MotionLevel::Playful);
    let top = |window: &mut Window, name: &str| window.find_by_label(name).bounds().origin.y;
    let (joined, last) = ("Added: retries = 3", "Added: wait = 60");
    let rest = frame(&mut app, handle, |window| top(window, last));
    assert_eq!(frame(&mut app, handle, |window| top(window, last)), rest, "nothing moves on the first render");

    step.set(1);
    let (_, run) = a.settle().expect("playful settles");
    let mut drawn = Vec::new();
    for _ in 0..60 {
        drawn.push(frame(&mut app, handle, |window| (top(window, joined), top(window, last))));
        app.advance_clock(run.mul_f32(0.03));
    }
    app.advance_clock(Duration::from_secs(2));
    let settled = frame(&mut app, handle, |window| (top(window, joined), top(window, last)));
    let lowest = drawn.iter().map(|at| at.0).fold(px(0.), Pixels::max);
    assert!(lowest > settled.0 + px(1.), "the new row rises: {drawn:?}");
    assert!(drawn.iter().all(|at| at.1 == settled.1), "the rows it joined take their places at once: {drawn:?}");
    assert_eq!(settled.1 - rest, a.text_line_height(TextRole::Code));

    // Read side by side, the same rows are not new, and each pair sits on one line.
    step.set(2);
    frame(&mut app, handle, |_| ());
    let pairs = frame(&mut app, handle, |window| {
        let left = window.find_by_label("Removed: wait = 30").bounds();
        let right = window.find_by_label(last).bounds();
        assert!(right.origin.x > left.origin.x);
        (left.origin.y, right.origin.y)
    });
    assert_eq!(pairs.0, pairs.1);
    app.advance_clock(Duration::from_secs(2));
    assert_eq!(frame(&mut app, handle, |window| top(window, last)), pairs.1);
}
