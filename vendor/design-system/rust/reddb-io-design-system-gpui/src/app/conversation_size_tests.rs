//! ChatMessage, ApprovalPrompt and PromptComposer at every size, on the pixels the web's classes
//! give (`kits/app/test/conversation-sizes.test.ts`), and what the end of a turn brings.

use super::*;
use crate::{
    Appearance, Density, MotionLevel, TextRole,
    base::status_size_tests::{SIZES, headless, window},
    base::{Button, InputSize, field_line},
};
use gpui_kit::{
    AnyWindowHandle, Context, ElementId, HeadlessAppContext, InteractiveElement as _, IntoElement, ParentElement as _, Pixels,
    Render, Role, SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window, div, px,
    test::TestQueryExt as _, test::TestWindowExt as _,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};

fn cell(name: impl Into<SharedString>, content: impl IntoElement) -> impl IntoElement {
    let name = name.into();
    div().id(name.clone()).test_support().role(Role::Group).aria_label(name).flex_none().w(px(230.)).child(content)
}

/// Every component at every size, a column each.
struct Sheet(Appearance);

impl Render for Sheet {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let a = &self.0;
        div().flex().items_start().children(SIZES.iter().enumerate().map(|(i, &size)| {
            let id = |name: &str| SharedString::from(format!("{name}-{i}"));
            let turn = |name: &str| ChatMessage::new(a, id(&format!("{name}-turn")), "Ada").time("10:00").size(size).child("Done");
            let stopped = turn("stopped")
                .status(ChatMessageStatus::Cancelled)
                .actions_with(|a| Button::new(a, ("copy", i), "Copy"));
            let answers = [ApprovalDecision::new("yes", "Yes").primary(true), ApprovalDecision::new("no", "No")];
            div()
                .flex()
                .flex_col()
                .items_start()
                .child(cell(id("person"), turn("person")))
                .child(cell(id("model"), turn("model").speaker(ChatMessageSpeaker::Assistant)))
                .child(cell(id("stopped"), stopped))
                .child(cell(id("ask"), ApprovalPrompt::new(a, id("question"), "Run it?", answers).description("Builds").size(size)))
                .child(cell(id("write"), PromptComposer::new(a, id("composer"), "Message").size(size)))
        }))
    }
}

#[test]
fn a_conversation_is_as_tall_as_on_the_web_at_every_density() {
    let mut app = headless();
    let mut wrong = Vec::new();
    for density in Density::ALL {
        let (handle, a) = window(&mut app, Sheet, density, MotionLevel::Tactile);
        let s = a.spatial();
        let (caption, label, body, heading) = (TextRole::Caption, a.label_role(), TextRole::Body, TextRole::Heading);
        let line = |role: TextRole| a.text_line_height(role);
        let words = [caption, caption, body, body, body];
        let authors = [caption, caption, body, body, heading];
        let notes = [caption, caption, caption, label, body];
        let parts = [s.gap_sm(), s.gap_sm(), s.gap_md(), s.gap_lg(), s.gap_lg()];
        let well = [s.gap_md(), s.gap_md(), s.inset_sm(), s.inset_md(), s.inset_lg()];
        let frame = [s.gap_md(), s.inset_sm(), s.inset_md(), s.inset_lg(), s.inset_lg()];
        let rows = [s.gap_sm(), s.gap_md(), s.gap_md(), s.gap_md(), s.gap_lg()];
        let titles = [caption, label, label, body, heading];
        let actions = [s.control_height_2xs(), s.control_height_xs(), s.control_height_sm(), s.control_height_md(), s.control_height_lg()];
        let controls = [s.control_height_xs(), s.control_height_sm(), s.control_height_md(), s.control_height_lg(), s.control_height_xl()];
        let floors = [s.control_height_sm(), s.control_height_md(), s.control_height_lg(), s.control_height_xl(), s.control_height_2xl()];
        let insets = [s.gap_sm(), s.gap_md(), s.inset_sm(), s.inset_md(), s.inset_lg()];
        let split = [s.gap_sm(), s.gap_sm(), s.gap_sm(), s.gap_md(), s.gap_lg()];
        let letters = [InputSize::Xs, InputSize::Sm, InputSize::Md, InputSize::Lg, InputSize::Xl];
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            window.render_frame(cx);
            let mut check = |what: &str, i: usize, drawn: Pixels, web: Pixels| {
                if (drawn - web).abs() > px(0.01) {
                    wrong.push(format!("{density:?} {what} {:?}: {drawn:?}, on the web {web:?}", SIZES[i]));
                }
            };
            for i in 0..SIZES.len() {
                let tall = |name: &str| window.find_by_label(&format!("{name}-{i}")).bounds().size.height;
                let part = |name: &str, part: &'static str| {
                    window.find((ElementId::from(SharedString::from(format!("{name}-{i}"))), part)).bounds().size.height
                };
                let portrait = part("person-turn", "avatar");
                let turn = line(authors[i]).max(line(words[i])) + parts[i] + line(words[i]);
                check("a person's ChatMessage", i, tall("person"), turn.max(portrait));
                check("a model's ChatMessage", i, tall("model"), turn.max(portrait) + well[i] * 2.);
                let ended = turn + line(notes[i]) + actions[i] + parts[i] * 2.;
                check("a stopped ChatMessage", i, tall("stopped"), ended.max(portrait));
                let question = line(titles[i]) + line(words[i]) + actions[i];
                check("ApprovalPrompt", i, tall("ask"), question + rows[i] * 2. + frame[i] * 2. + px(2.));
                let field = (field_line(&a, letters[i]) + insets[i] * 2.).max(floors[i]);
                check("PromptComposer's field", i, part("composer", "field"), field);
                check("PromptComposer", i, tall("write"), field + split[i] + controls[i] + insets[i] * 2. + px(2.));
            }
        })
        .unwrap();
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// A turn, and the question after it, that `step` moves on.
struct Watched {
    a: Appearance,
    step: Rc<Cell<usize>>,
    answered: Rc<RefCell<Vec<SharedString>>>,
}

impl Render for Watched {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let a = &self.a;
        let step = self.step.get();
        let status = [ChatMessageStatus::Streaming, ChatMessageStatus::Complete, ChatMessageStatus::Streaming, ChatMessageStatus::Cancelled];
        let title = if step == 3 { "Ship it?" } else { "Run it?" };
        let answered = self.answered.clone();
        div()
            .p(px(20.))
            .child(ChatMessage::new(a, "turn", "Ada").speaker(ChatMessageSpeaker::Assistant).status(status[step]).child("Done"))
            .child(
                ApprovalPrompt::new(a, "ask", title, [ApprovalDecision::new("yes", "Yes")])
                    .pending(step == 1)
                    .on_decide(move |value, _, _| answered.borrow_mut().push(value.clone())),
            )
    }
}

fn frame<T>(app: &mut HeadlessAppContext, handle: AnyWindowHandle, read: impl FnOnce(&mut Window) -> T) -> T {
    app.update_window(handle, |_, window, cx| {
        window.refresh();
        window.render_frame(cx);
        read(window)
    })
    .unwrap()
}

#[test]
fn the_end_of_a_turn_is_said_once_and_its_note_comes_in() {
    let mut app = headless();
    let (step, answered) = (Rc::new(Cell::new(0)), Rc::new(RefCell::new(Vec::new())));
    let (shared, heard) = (step.clone(), answered.clone());
    let view = move |a| Watched { a, step: shared, answered: heard };
    let (handle, a) = window(&mut app, view, Density::Compact, MotionLevel::Playful);
    let part = |id: &'static str, name: &'static str| ElementId::from((ElementId::from(id), name));
    let told = |window: &mut Window| window.try_find_by_label("Ada finished replying.").is_some();
    assert!(!frame(&mut app, handle, told));
    assert!(frame(&mut app, handle, |window| window.try_find_by_label("Approval needed: Run it?").is_some()));
    step.set(1);
    assert!(frame(&mut app, handle, told), "a turn that ends says so");

    // An answer on its way in cannot be given again.
    let press = |app: &mut HeadlessAppContext| {
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            window.click(part("ask", "yes"), cx);
        })
        .unwrap();
        app.run_until_parked();
    };
    press(&mut app);
    assert!(answered.borrow().is_empty());
    step.set(2);
    frame(&mut app, handle, |_| ());
    app.advance_clock(Duration::from_secs(2));
    press(&mut app);
    assert_eq!(*answered.borrow(), ["yes"]);

    // The note of a stopped turn and the next question rise into their places; the frame does not.
    step.set(3);
    let (_, run) = a.settle().expect("playful settles");
    let mut drawn = Vec::new();
    let mut look = |app: &mut HeadlessAppContext| {
        drawn.push(frame(app, handle, |window| {
            let top = |id: ElementId| window.find(id).bounds().origin.y;
            let ask = window.find("ask").bounds();
            (top(part("turn", "note")), top(part("ask", "title")) - ask.origin.y, ask.size.height)
        }));
    };
    for _ in 0..60 {
        look(&mut app);
        app.advance_clock(run.mul_f32(0.03));
    }
    app.advance_clock(Duration::from_secs(2));
    look(&mut app);
    look(&mut app);
    let settled = *drawn.last().unwrap();
    let lowest = |of: fn(&(Pixels, Pixels, Pixels)) -> Pixels| drawn.iter().map(of).fold(px(0.), Pixels::max);
    assert!(lowest(|at| at.0) > settled.0 + px(1.), "the note rises: {drawn:?}");
    assert!(lowest(|at| at.1) > settled.1 + px(1.), "the next question rises: {drawn:?}");
    assert!(drawn.iter().all(|at| at.2 == settled.2), "the prompt keeps its size: {drawn:?}");
}
