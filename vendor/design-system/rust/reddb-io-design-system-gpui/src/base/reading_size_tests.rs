//! Statistic, StatusIndicator, Countdown and Timeline at every size, on the roles and the marks
//! the web's classes give (`kits/base/test/reading-sizes.test.ts`), and how they answer a change.

use super::status_size_tests::{SIZES, headless, marks, window};
use super::*;
use crate::{Appearance, Density, MotionLevel, TextRole};
use gpui_kit::{
    Context, InteractiveElement as _, IntoElement, ParentElement as _, Pixels, Render, Role, SharedString,
    StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window, div, px, test::TestQueryExt as _,
};
use std::{cell::Cell, rc::Rc, time::Duration};

fn cell(name: impl Into<SharedString>) -> super::parts::Block {
    let name = name.into();
    div().id(name.clone()).test_support().role(Role::Group).aria_label(name).flex_none().w(px(220.))
}

/// Notes in `wrong` what is not as `expected`, so one run shows every size that is off.
pub(super) fn check<T: PartialEq + std::fmt::Debug>(wrong: &mut Vec<String>, what: String, drawn: T, expected: T) {
    if drawn != expected {
        wrong.push(format!("{what}: {drawn:?}, on the web {expected:?}"));
    }
}

/// Every component at every size.
struct Sheet(Appearance);

impl Render for Sheet {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let a = &self.0;
        div().flex().items_start().children(SIZES.iter().enumerate().map(|(i, &size)| {
            let id = |name: &str| SharedString::from(format!("{name}-{i}"));
            let event = TimelineItem::new("Deployed").timestamp("19:05").description("Took 38 s");
            div()
                .flex()
                .flex_col()
                .child(cell(id("reading")).child(Statistic::new(a, "Requests", 1200.).description("Today").size(size)))
                .child(cell(id("status")).child(StatusIndicator::new(a, "Healthy").tone(Tone::Success).size(size)))
                .child(cell(id("left")).child(Countdown::new(a, id("clock"), 65.).size(size)))
                .child(cell(id("line")).child(Timeline::new(a, vec![event]).size(size)))
        }))
    }
}

#[test]
fn a_reading_takes_the_webs_roles_and_marks_at_every_density() {
    let mut app = headless();
    let mut wrong = Vec::new();
    // The dot and the timeline's marker: the pixels of the web's classes.
    for (density, dots, markers) in [
        (Density::Tiny, [4., 5., 6., 8., 9.], [6., 8., 9., 12., 16.]),
        (Density::Compact, [5., 7., 8., 10., 12.], [8., 10., 12., 16., 20.]),
        (Density::Comfortable, [5., 7., 8., 10., 12.], [8., 10., 12., 16., 20.]),
        (Density::Spacious, [6., 9., 10., 13., 15.], [10., 13., 15., 20., 24.]),
    ] {
        let (handle, a) = window(&mut app, Sheet, density, MotionLevel::Tactile);
        for i in 0..SIZES.len() {
            let dot = marks(&mut app, handle, &format!("status-{i}"));
            check(&mut wrong, format!("{density:?} dot {:?}", SIZES[i]), dot.iter().map(|mark| mark.1).collect(), vec![dots[i]]);
            let marker = marks(&mut app, handle, &format!("line-{i}"));
            check(&mut wrong, format!("{density:?} marker {:?}", SIZES[i]), marker.iter().map(|mark| mark.1).collect(), vec![markers[i]]);
        }
        let s = a.spatial();
        let line = |role: TextRole| a.text_line_height(role);
        let label = a.label_role();
        let (caption, body, title) = (line(TextRole::Caption), line(TextRole::Body), line(TextRole::Title));
        let readings: [Pixels; 5] = [
            caption + line(TextRole::Heading) + caption + s.gap_sm() * 2.,
            caption + title + caption + s.gap_sm() * 2.,
            line(label) + title + body + s.gap_sm() * 2.,
            body + title + body + s.gap_sm() * 2. + s.gap_md(),
            body + line(TextRole::Display) + body + s.gap_sm() * 2. + s.gap_md(),
        ];
        let events: [Pixels; 5] = [
            caption * 3. + s.gap_sm() * 2.,
            caption * 3. + s.gap_sm() * 2.,
            line(TextRole::Code) + body * 2. + s.gap_sm() * 2.,
            line(TextRole::Code) + body * 2. + s.gap_sm() * 2.,
            body * 2. + line(TextRole::Heading) + s.gap_sm() * 2.,
        ];
        app.update_window(handle, |_, window, _| {
            let height = |name: &str, i: usize| window.find_by_label(&format!("{name}-{i}")).bounds().size.height;
            for i in 0..SIZES.len() {
                check(&mut wrong, format!("{density:?} Statistic {:?}", SIZES[i]), height("reading", i), readings[i]);
                check(&mut wrong, format!("{density:?} Timeline {:?}", SIZES[i]), height("line", i), events[i]);
            }
            for i in 1..SIZES.len() {
                assert!(height("left", i) >= height("left", i - 1), "{density:?} Countdown {:?}", SIZES[i]);
            }
        })
        .unwrap();
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// A status, a measure and a line of events that `changed` moves on.
struct Watched {
    a: Appearance,
    changed: Rc<Cell<bool>>,
}

impl Render for Watched {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let a = &self.a;
        let changed = self.changed.get();
        let tone = if changed { Tone::Danger } else { Tone::Success };
        let events = [("19:00", "Queued"), ("19:05", "Deployed")];
        let events = events.into_iter().take(if changed { 2 } else { 1 });
        let line = events.map(|(at, title)| TimelineItem::new(title).timestamp(at)).collect();
        div()
            .p(px(20.))
            .child(cell("status").child(StatusIndicator::new(a, "Worker").id("worker").tone(tone)))
            .child(cell("bar").child(Meter::new(a, "disk", "Disk", 80.).tone(tone).label_hidden(true).value_hidden(true)))
            .child(cell("line").child(Timeline::new(a, line).id("deploys")))
    }
}

#[test]
fn what_changes_while_it_is_watched_answers_once() {
    let mut app = headless();
    let changed = Rc::new(Cell::new(false));
    let shared = changed.clone();
    let (handle, a) = window(&mut app, |a| Watched { a, changed: shared }, Density::Compact, MotionLevel::Playful);
    let tallest = |marks: Vec<(f32, f32)>| marks.iter().map(|mark| mark.1).fold(0f32, f32::max);
    assert_eq!(tallest(marks(&mut app, handle, "status")), 8.);
    assert_eq!(tallest(marks(&mut app, handle, "bar")), 6.);
    changed.set(true);
    let (_, run) = a.pop().expect("playful pops");
    let (mut dot, mut bar, mut lowest) = (0f32, 0f32, 0f32);
    for _ in 0..60 {
        dot = dot.max(tallest(marks(&mut app, handle, "status")));
        bar = bar.max(tallest(marks(&mut app, handle, "bar")));
        lowest = marks(&mut app, handle, "line").iter().map(|mark| mark.0).fold(lowest, f32::max);
        app.advance_clock(run.mul_f32(0.04));
    }
    // 1 + 0.05 × 2.4 of the dot, and twice the bar.
    assert!((dot - 8. * 1.12).abs() < 0.3, "the dot pops: {dot}");
    assert!((bar - 12.).abs() < 1.2, "the bar swells: {bar}");
    app.advance_clock(Duration::from_secs(2));
    assert_eq!(tallest(marks(&mut app, handle, "status")), 8.);
    assert_eq!(tallest(marks(&mut app, handle, "bar")), 6.);
    let settled = marks(&mut app, handle, "line").iter().map(|mark| mark.0).fold(0f32, f32::max);
    assert!(lowest > settled + 1., "the new event rises into its place: {lowest} to {settled}");
}
