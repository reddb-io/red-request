//! EntityInspector, EntityJourney and ChangeReview at every size, on the pixels the web's classes
//! give (`kits/app/test/entity-sizes.test.ts`), and what each does when what it shows changes.

use super::{ChangeReview, EntityInspector, EntityJourney, InspectorEntity, JourneyStage, JourneyState, ReviewChange, ReviewState};
use crate::{
    Appearance, Density, MotionLevel, TextRole,
    base::status_size_tests::{SIZES, headless, marks, window},
};
use gpui_kit::{
    Context, ElementId, HeadlessAppContext, InteractiveElement as _, IntoElement, ParentElement as _, Pixels, Render, Role,
    SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window, div, px,
    test::TestQueryExt as _, test::TestWindowExt as _,
};
use std::{cell::Cell, rc::Rc, time::Duration};

fn cell(name: impl Into<SharedString>, content: impl IntoElement) -> impl IntoElement {
    let name = name.into();
    div().id(name.clone()).test_support().role(Role::Group).aria_label(name).flex_none().w(px(300.)).child(content)
}

fn disk() -> ReviewChange {
    ReviewChange::new("disk", "Disk", "10", "20")
}

/// Every component at one size, one under the other.
struct Sheet {
    a: Appearance,
    step: Rc<Cell<usize>>,
}

impl Render for Sheet {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (a, i) = (&self.a, self.step.get());
        let size = SIZES[i];
        let id = |name: &str| SharedString::from(format!("{name}-part-{i}"));
        let entity = InspectorEntity::new("edge", "Edge").description("Runs");
        let stage = JourneyStage::new("sent", "Sent", JourneyState::Current).description("Now").elapsed("4 ms");
        let failed = disk().state(ReviewState::Failed).description("Grows").error("Full");
        div()
            .flex()
            .flex_col()
            .items_start()
            .child(cell("inspector", EntityInspector::new(a, id("inspector"), "Places", [entity], Some("edge")).context("All").size(size)))
            .child(cell("journey", EntityJourney::new(a, id("journey"), "Order", [stage]).size(size)))
            .child(cell("bare", ChangeReview::new(a, id("bare"), "Review", [disk()]).size(size)))
            .child(cell("full", ChangeReview::new(a, id("full"), "Review", [failed]).on_apply_request(|_, _, _| {}).size(size)))
    }
}

#[test]
fn entities_are_as_tall_as_on_the_web_at_every_density() {
    let mut app = headless();
    let mut wrong = Vec::new();
    for density in Density::ALL {
        let step = Rc::new(Cell::new(0));
        let shared = step.clone();
        let (handle, a) = window(&mut app, |a| Sheet { a, step: shared }, density, MotionLevel::Tactile);
        let s = a.spatial();
        let (caption, label, body, heading) = (TextRole::Caption, a.label_role(), TextRole::Body, TextRole::Heading);
        let line = |role: TextRole| a.text_line_height(role);
        let controls = [s.control_height_xs(), s.control_height_sm(), s.control_height_md(), s.control_height_lg(), s.control_height_xl()];
        let steps = [s.control_height_2xs(), controls[0], controls[1], controls[2], controls[3]];
        let small = [caption, caption, caption, label, body];
        // The inspector's bar, its details' inset and gap, and its title.
        let bar = [s.gap_sm(), s.gap_md(), s.inset_sm(), s.inset_sm(), s.inset_md()];
        let inset = [s.gap_md(), s.inset_sm(), s.inset_md(), s.inset_lg(), s.inset_lg()];
        let room = [s.gap_sm(), s.gap_sm(), s.gap_md(), s.gap_lg(), s.gap_lg()];
        let titles = [label, body, heading, heading, TextRole::Title];
        // The stage's inset, gap, name and state.
        let edge = [s.gap_sm(), s.gap_md(), s.inset_sm(), s.inset_md(), s.inset_md()];
        let between = [s.gap_sm(), s.gap_sm(), s.gap_sm(), s.gap_md(), s.gap_md()];
        let names = [caption, body, body, body, heading];
        let states = [caption, caption, label, body, body];
        // The review's space between lines and blocks, its refusal and what is over its answers.
        let lines = [s.gap_sm(), s.gap_sm(), s.gap_md(), s.gap_md(), s.gap_lg()];
        let blocks = [s.gap_md(), s.gap_md(), s.layout_gap_sm(), s.layout_gap_sm(), s.layout_gap_md()];
        let errors = [caption, caption, body, body, body];
        app.update_window(handle, |_, window, cx| {
            for i in 0..SIZES.len() {
                step.set(i);
                window.refresh();
                window.render_frame(cx);
                window.render_frame(cx);
                let tall = |name: &str| window.find_by_label(name).bounds().size.height;
                let mut check = |what: &str, drawn: Pixels, web: Pixels| {
                    if (drawn - web).abs() > px(0.01) {
                        wrong.push(format!("{density:?} {what} {:?}: {drawn:?}, on the web {web:?}", SIZES[i]));
                    }
                };
                let toolbar = steps[i].max(line(small[i])) + bar[i] * 2. + px(1.);
                let details = line(small[i]) * 2. + line(titles[i]) + room[i] * 2. + inset[i] * 2.;
                check("EntityInspector", tall("inspector"), toolbar + details + px(2.));
                let text = line(names[i]) + line(states[i]) + line(small[i]) * 2. + between[i] * 3.;
                check("EntityJourney", tall("journey"), text.max(steps[i]) + edge[i] * 2. + px(2.));
                let more = line(small[i]) + line(errors[i]) + lines[i] * 2.;
                let answers = blocks[i] + px(1.) + inset[i] + controls[i];
                check("ChangeReview", tall("full") - tall("bare"), more + answers);
            }
        })
        .unwrap();
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// An inspector, a trail and a review that `changed` moves on.
struct Watched {
    a: Appearance,
    changed: Rc<Cell<bool>>,
}

impl Render for Watched {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (a, changed) = (&self.a, self.changed.get());
        let places = ["cloud", "edge"].map(|id| InspectorEntity::new(id, id));
        let state = if changed { JourneyState::Complete } else { JourneyState::Current };
        let change = if changed { disk().state(ReviewState::Failed).error("Full") } else { disk().error("Slow") };
        let joined = changed.then(|| ReviewChange::new("region", "Region", "eu", "us"));
        div()
            .p(px(20.))
            .child(cell("inspector", EntityInspector::new(a, "places", "Places", places, Some(if changed { "edge" } else { "cloud" }))))
            .child(cell("journey", EntityJourney::new(a, "order", "Order", [JourneyStage::new("sent", "Sent", state)])))
            .child(cell("review", ChangeReview::new(a, "review", "Review", [change].into_iter().chain(joined))))
    }
}

#[test]
fn another_entity_a_new_change_and_a_reason_come_in_and_a_changed_stage_pops() {
    let mut app = headless();
    let changed = Rc::new(Cell::new(false));
    let shared = changed.clone();
    let (handle, a) = window(&mut app, |a| Watched { a, changed: shared }, Density::Compact, MotionLevel::Playful);
    // The stage's round mark is the tallest thing it draws under its own edge.
    let mark = |app: &mut HeadlessAppContext| marks(app, handle, "journey").iter().map(|mark| mark.1).fold(0., f32::max);
    let tops = |app: &mut HeadlessAppContext| {
        app.update_window(handle, |_, window, cx| {
            window.refresh();
            window.render_frame(cx);
            let top = |list: &'static str, part: &'static str| {
                window.try_find((ElementId::from(list), part)).map_or(0., |part| part.bounds().origin.y.as_f32())
            };
            [top("places", "title"), top("review", "error-disk"), top("review", "region")]
        })
        .unwrap()
    };
    let (still, round) = (tops(&mut app), mark(&mut app));
    app.advance_clock(Duration::from_millis(40));
    assert_eq!(tops(&mut app), still, "nothing moves on the first render");
    changed.set(true);
    let (_, run) = a.settle().expect("playful settles");
    let (mut lowest, mut widest) = ([0f32; 3], 0f32);
    for _ in 0..60 {
        let now = tops(&mut app);
        lowest = std::array::from_fn(|i| lowest[i].max(now[i]));
        widest = widest.max(mark(&mut app));
        app.advance_clock(run.mul_f32(0.03));
    }
    app.advance_clock(Duration::from_secs(2));
    let settled = tops(&mut app);
    for (i, what) in ["entity", "reason", "change"].into_iter().enumerate() {
        assert!(lowest[i] > settled[i] + 1., "the new {what} rises into its place: {} to {}", lowest[i], settled[i]);
    }
    assert!(widest > round + 0.5, "the stage's mark pops: {widest} from {round}");
    assert_eq!(mark(&mut app), round);
}
