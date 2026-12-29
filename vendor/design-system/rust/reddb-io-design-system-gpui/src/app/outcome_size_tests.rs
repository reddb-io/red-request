//! OutcomeScreen and ErrorBoundary at every size, on the pixels the web's classes give, and the
//! change each of them answers.

use super::{ErrorBoundary, Outcome, OutcomeScreen};
use crate::{
    Appearance, Density, MotionLevel, TextRole,
    base::status_size_tests::{SIZES, headless, window},
};
use gpui_kit::{
    AnyWindowHandle, Context, ElementId, HeadlessAppContext, InteractiveElement as _, IntoElement, ParentElement as _,
    Pixels, Render, Role, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window, div, px,
    prelude::FluentBuilder as _, test::TestQueryExt as _, test::TestWindowExt as _,
};
use std::{cell::Cell, rc::Rc, time::Duration};

/// One of the two parts, at the size `step` points at.
struct Sheet {
    a: Appearance,
    failed: bool,
    step: Rc<Cell<usize>>,
}

impl Render for Sheet {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (a, i) = (&self.a, self.step.get());
        let frame = div().id("frame").test_support().role(Role::Group).aria_label("Frame").flex_none().w(px(900.));
        let frame = if self.failed {
            frame.child(ErrorBoundary::new(a, ("failed", i)).size(SIZES[i]).on_retry(|_, _, _| {}))
        } else {
            frame.child(
                OutcomeScreen::new(a, ("outcome", i), Outcome::Success, "Saved")
                    .description("It is done.")
                    .note("Close it.")
                    .full_page(false)
                    .size(SIZES[i]),
            )
        };
        div().flex().flex_col().child(frame)
    }
}

/// The parts drawn at each Density against what `web` says each is tall.
fn compare(failed: bool, web: impl Fn(&Appearance) -> [Pixels; 5]) {
    let mut app = headless();
    let mut wrong = Vec::new();
    for density in Density::ALL {
        let step = Rc::new(Cell::new(0));
        let shared = step.clone();
        let (handle, a) = window(&mut app, move |a| Sheet { a, failed, step: shared }, density, MotionLevel::Tactile);
        let web = web(&a);
        app.update_window(handle, |_, window, cx| {
            for (i, web) in web.into_iter().enumerate() {
                step.set(i);
                window.refresh();
                window.render_frame(cx);
                let drawn = window.find("frame").bounds().size.height;
                // The artwork's height is a share of its width, off the pixel grid.
                if (drawn - web).abs() > px(1.) {
                    wrong.push(format!("{density:?} {:?}: {drawn:?}, on the web {web:?}", SIZES[i]));
                }
            }
        })
        .unwrap();
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn an_outcome_is_as_tall_as_on_the_web_at_every_density() {
    compare(false, |a| {
        let s = a.spatial();
        let line = |role: TextRole| a.text_line_height(role);
        let art = |controls: f32| s.control_height_md() * controls / 1.6;
        let (caption, body, title) = (line(TextRole::Caption), line(TextRole::Body), line(TextRole::Title));
        [
            art(5.) + line(TextRole::Heading) + caption * 2. + s.gap_sm() * 3. + s.inset_md() * 2.,
            art(8.) + line(TextRole::Heading) + body + caption + s.gap_md() * 3. + s.inset_lg() * 2.,
            art(12.) + title + body + caption + s.gap_lg() * 3. + s.section_inset() * 2.,
            art(12.) + title + body * 2. + s.layout_gap_md() * 3. + s.section_inset() * 2.,
            art(16.) + line(TextRole::Display) + body * 2. + s.layout_gap_lg() * 3. + s.section_gap() * 2.,
        ]
    });
}

#[test]
fn a_failed_region_is_as_tall_as_on_the_web_at_every_density() {
    compare(true, |a| {
        let s = a.spatial();
        let line = |role: TextRole| a.text_line_height(role);
        let (caption, body, heading) = (line(TextRole::Caption), line(TextRole::Body), line(TextRole::Heading));
        [
            line(TextRole::Label) + caption + s.control_height_xs() + s.gap_sm() * 2. + s.inset_sm() * 2.,
            heading + caption + s.control_height_sm() + s.gap_md() * 2. + s.inset_sm() * 2.,
            heading + body + s.control_height_md() + s.layout_gap_sm() * 2. + s.inset_md() * 2.,
            heading + body + s.control_height_lg() + s.layout_gap_sm() * 2. + s.inset_lg() * 2.,
            line(TextRole::Title) + body + s.control_height_xl() + s.layout_gap_md() * 2. + s.section_inset() * 2.,
        ]
    });
}

/// An operation that `done` completes, or a region whose retry changes nothing.
struct Page {
    a: Appearance,
    done: Option<Rc<Cell<bool>>>,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let a = &self.a;
        div().w(px(900.)).p(px(20.)).map(|page| match &self.done {
            Some(done) if done.get() => page.child(OutcomeScreen::new(a, "part", Outcome::Success, "Saved").full_page(false)),
            Some(_) => page.child(OutcomeScreen::new(a, "part", Outcome::Error, "Not saved").full_page(false)),
            None => page.child(ErrorBoundary::new(a, "part").on_retry(|_, _, _| {})),
        })
    }
}

/// How far below its place `part` gets while `change` lands, and that it ends where it was.
fn lowest(
    part: ElementId,
    done: Option<Rc<Cell<bool>>>,
    change: impl FnOnce(&mut HeadlessAppContext, AnyWindowHandle),
) -> f32 {
    let mut app = headless();
    let (handle, a) = window(&mut app, |a| Page { a, done }, Density::Compact, MotionLevel::Tactile);
    let top = |app: &mut HeadlessAppContext| {
        app.update_window(handle, |_, window, cx| {
            window.refresh();
            window.render_frame(cx);
            window.find(part.clone()).bounds().origin.y.as_f32()
        })
        .unwrap()
    };
    let rest = top(&mut app);
    change(&mut app, handle);
    let (_, run) = a.settle().expect("tactile settles");
    let mut lowest = 0f32;
    for _ in 0..30 {
        lowest = lowest.max(top(&mut app));
        app.advance_clock(run.mul_f32(0.05));
    }
    app.advance_clock(Duration::from_secs(2));
    assert_eq!(top(&mut app), rest);
    lowest - rest
}

#[test]
fn an_outcome_that_takes_anothers_place_comes_in_once() {
    let done = Rc::new(Cell::new(false));
    let shared = done.clone();
    let moved = lowest((ElementId::from("part"), "title").into(), Some(shared), move |_, _| done.set(true));
    assert!(moved > 1., "the outcome rises into its place: {moved}");
}

#[test]
fn a_retry_that_fails_again_brings_the_notice_in_anew() {
    let moved = lowest("part".into(), None, |app, handle| {
        app.update_window(handle, |_, window, cx| window.click((ElementId::from("part"), "retry"), cx)).unwrap();
    });
    assert!(moved > 1., "the notice rises into its place: {moved}");
}
