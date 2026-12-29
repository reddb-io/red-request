//! Snackbar, Notification, Label and ListContainer at every size, on the pixels the web's
//! classes give (`kits/base/test/message-sizes.test.ts`), and a queue's toasts in their Toaster:
//! who shows, who waits, when each leaves and how the rest move.

use super::status_size_tests::{SIZES, headless, window};
use super::*;
use crate::{Appearance, ContainerStep, Density, MotionLevel, TextRole};
use gpui_kit::{
    AnyWindowHandle, AppContext as _, Context, ElementId, Entity, HeadlessAppContext, InteractiveElement as _, IntoElement,
    ParentElement as _, Pixels, Render, Role, SharedString, StatefulInteractiveElement as _, Styled as _,
    TestSupportExt as _, Window, div, px, test::TestQueryExt as _, test::TestWindowExt as _,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};

fn cell(name: impl Into<SharedString>, content: impl IntoElement) -> impl IntoElement {
    let name = name.into();
    div().id(name.clone()).test_support().role(Role::Group).aria_label(name).flex_none().child(content)
}

/// Every component at every size, a row each.
struct Sheet(Appearance);

impl Render for Sheet {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let a = &self.0;
        div().flex().flex_col().items_start().children(SIZES.iter().enumerate().map(|(i, &size)| {
            let id = |name: &str| SharedString::from(format!("{name}-{i}"));
            let card = [CardSize::Xs, CardSize::Sm, CardSize::Md, CardSize::Lg, CardSize::Xl][i];
            div()
                .flex()
                .items_start()
                .child(cell(id("label"), Label::new(a, "Region").size(size)))
                .child(Snackbar::new(a, id("bar"), "Saved").size(size).action(Snackbar::text_action_sized(a, size, id("undo"), "Undo")))
                .child(div().w(px(700.)).child(
                    Notification::new(a, id("note"), "Saved").description("sao-01").size(size).on_dismiss(|_, _, _| {}),
                ))
                .child(cell(
                    id("rows"),
                    ListContainer::new(a).size(card).title("Nodes").footer_with(|a| Button::new(a, id("add"), "Add")).child("sao-01"),
                ))
        }))
    }
}

#[test]
fn each_size_is_as_tall_as_on_the_web_at_every_density() {
    let mut app = headless();
    let mut wrong = Vec::new();
    for density in Density::ALL {
        let (handle, a) = window(&mut app, Sheet, density, MotionLevel::Tactile);
        let s = a.spatial();
        let line = |role: TextRole| a.text_line_height(role);
        let controls = [s.control_height_2xs(), s.control_height_xs(), s.control_height_sm(), s.control_height_md(), s.control_height_lg()];
        let labels = [line(TextRole::Caption), line(a.label_role()), line(a.label_role()), line(TextRole::Body), line(TextRole::Body)];
        let words = [TextRole::Caption, TextRole::Caption, TextRole::Caption, a.label_role(), TextRole::Body].map(line);
        let capsule = [s.gap_sm(), s.gap_sm(), s.gap_md(), s.gap_md(), s.inset_sm()];
        let widths = [ContainerStep::TwoXs, ContainerStep::Xs, ContainerStep::Sm, ContainerStep::Md, ContainerStep::Lg];
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            window.render_frame(cx);
            let mut check = |what: &str, i: usize, drawn: Pixels, web: Pixels| {
                if (drawn - web).abs() > px(0.01) {
                    wrong.push(format!("{density:?} {what} {:?}: {drawn:?}, on the web {web:?}", SIZES[i]));
                }
            };
            for i in 0..SIZES.len() {
                let id = |name: &str| SharedString::from(format!("{name}-{i}"));
                check("Label", i, window.find_by_label(&id("label")).bounds().size.height, labels[i]);
                let undo = window.find(id("undo")).bounds().size.height;
                check("a Snackbar's action", i, undo, controls[i]);
                let bar = window.find(id("bar")).bounds().size.height;
                check("Snackbar", i, bar, controls[i].max(words[i]) + capsule[i] * 2. + px(2.));
                let dismiss = window.find((ElementId::from(id("note")), "dismiss")).bounds().size.height;
                check("a Notification's dismissal", i, dismiss, controls[i]);
                check("Notification", i, window.find(id("note")).bounds().size.width, a.container(widths[i]));
                check("a ListContainer's action", i, window.find(id("add")).bounds().size.height, controls[i]);
            }
        })
        .unwrap();
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// A window whose toasts come from `queue`.
struct Desk {
    a: Appearance,
    queue: Entity<ToastQueue>,
}

impl Render for Desk {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let a = &self.a;
        a.canvas().size_full().child(cell("desk", "Work")).child(Toaster::new(a).queue(&self.queue).label("News").dismiss_label("Close"))
    }
}

fn desk(app: &mut HeadlessAppContext) -> (AnyWindowHandle, Entity<ToastQueue>) {
    let queue = app.update(|cx| cx.new(|_| ToastQueue::new()));
    let shown = queue.clone();
    let (handle, _) = window(app, |a| Desk { a, queue: shown }, Density::Compact, MotionLevel::Expressive);
    (handle, queue)
}

fn push(app: &mut HeadlessAppContext, queue: &Entity<ToastQueue>, toast: Toast) {
    app.update(|cx| queue.update(cx, |queue, cx| queue.push(toast, cx)));
    app.run_until_parked();
}

/// The toasts drawn now, in order, by their ids.
fn drawn(app: &mut HeadlessAppContext, handle: AnyWindowHandle) -> Vec<&'static str> {
    app.run_until_parked();
    app.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        let mut found: Vec<(&'static str, Pixels)> = ["one", "two", "three", "four"]
            .into_iter()
            .filter_map(|id| window.try_find(id).map(|toast| (id, toast.bounds().origin.y)))
            .collect();
        found.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
        found.into_iter().map(|(id, _)| id).collect()
    })
    .unwrap()
}

fn toast(id: &'static str) -> Toast {
    Toast::new(id).id(id)
}

#[test]
fn a_queue_shows_three_toasts_and_each_leaves_after_its_time() {
    let mut app = headless();
    let (handle, queue) = desk(&mut app);
    assert_eq!(drawn(&mut app, handle), [""; 0]);
    for id in ["one", "two", "three", "four"] {
        push(&mut app, &queue, toast(id));
    }
    assert_eq!(drawn(&mut app, handle), ["one", "two", "three"], "the fourth waits");

    // Pushed again, a toast keeps its place and has its whole time ahead.
    app.advance_clock(Duration::from_secs(4));
    push(&mut app, &queue, toast("two").description("Again"));
    app.advance_clock(Duration::from_secs(3));
    assert_eq!(drawn(&mut app, handle), ["two", "four"], "the two that kept their time left, and the one that waited came");
    app.advance_clock(Duration::from_secs(4));
    assert_eq!(drawn(&mut app, handle), ["four"]);
    app.advance_clock(Duration::from_secs(7));
    assert_eq!(drawn(&mut app, handle), [""; 0]);
}

#[test]
fn a_toast_with_an_action_stays_until_it_is_taken_or_dismissed() {
    let mut app = headless();
    let (handle, queue) = desk(&mut app);
    let taken = Rc::new(Cell::new(0));
    let count = taken.clone();
    push(&mut app, &queue, toast("one").tone(Tone::Danger).action("Retry", move |_, _| count.set(count.get() + 1)));
    push(&mut app, &queue, toast("two").until_dismissed());
    app.advance_clock(Duration::from_secs(60));
    assert_eq!(drawn(&mut app, handle), ["one", "two"]);
    app.update_window(handle, |_, window, cx| {
        assert_eq!(window.find("toaster").label(), Some("News"));
        window.click((ElementId::from("one"), "action"), cx);
    })
    .unwrap();
    assert_eq!(drawn(&mut app, handle), ["two"]);
    assert_eq!(taken.get(), 1);
    app.update_window(handle, |_, window, cx| window.click((ElementId::from("two"), "dismiss"), cx)).unwrap();
    assert_eq!(drawn(&mut app, handle), [""; 0]);
}

#[test]
fn the_clocks_stop_while_the_pointer_is_on_a_toast() {
    let mut app = headless();
    let (handle, queue) = desk(&mut app);
    push(&mut app, &queue, toast("one"));
    assert_eq!(drawn(&mut app, handle), ["one"]);
    app.advance_clock(Duration::from_secs(4));
    app.update_window(handle, |_, window, cx| window.hover("one", cx)).unwrap();
    assert_eq!(drawn(&mut app, handle), ["one"]);
    app.advance_clock(Duration::from_secs(60));
    assert_eq!(drawn(&mut app, handle), ["one"], "a person reads it");
    app.update_window(handle, |_, window, cx| window.hover("desk", cx)).unwrap();
    assert_eq!(drawn(&mut app, handle), ["one"]);
    app.advance_clock(Duration::from_secs(1));
    assert_eq!(drawn(&mut app, handle), ["one"], "it has the two seconds it had left");
    app.advance_clock(Duration::from_secs(2));
    assert_eq!(drawn(&mut app, handle), [""; 0]);
}

#[test]
fn the_toasts_that_stay_slide_to_their_new_places() {
    let mut app = headless();
    let (handle, queue) = desk(&mut app);
    push(&mut app, &queue, toast("one"));
    push(&mut app, &queue, toast("two"));
    drawn(&mut app, handle);
    app.advance_clock(Duration::from_secs(2));
    drawn(&mut app, handle);
    let top = |app: &mut HeadlessAppContext| {
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            window.find("one").bounds().origin.y
        })
        .unwrap()
    };
    let before = top(&mut app);
    app.update(|cx| queue.update(cx, |queue, cx| queue.dismiss("two", cx)));
    app.run_until_parked();
    let first = top(&mut app);
    assert!((first - before).abs() < px(1.), "it starts from where it was drawn: {before:?}, then {first:?}");
    app.advance_clock(Duration::from_millis(80));
    let halfway = top(&mut app);
    app.advance_clock(Duration::from_secs(2));
    top(&mut app);
    let rested = top(&mut app);
    assert!(before < halfway && halfway < rested, "{before:?}, {halfway:?}, {rested:?}");
}

/// A Snackbar and a Notification whose words `changed` replaces.
struct Watched {
    a: Appearance,
    changed: Rc<Cell<bool>>,
}

impl Render for Watched {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let a = &self.a;
        let (words, tone) = if self.changed.get() { ("Uploaded", Tone::Success) } else { ("Uploading", Tone::Neutral) };
        div()
            .p(px(20.))
            .flex()
            .flex_col()
            .items_start()
            .child(Snackbar::new(a, "bar", words).tone(tone))
            .child(div().w(px(300.)).child(Notification::new(a, "note", "Backup").description(words).tone(tone)))
    }
}

#[test]
fn words_that_change_come_in_while_the_message_keeps_its_place() {
    let mut app = headless();
    let changed = Rc::new(Cell::new(false));
    let shared = changed.clone();
    let (handle, _) = window(&mut app, |a| Watched { a, changed: shared }, Density::Compact, MotionLevel::Expressive);
    let offsets = Rc::new(RefCell::new(Vec::new()));
    let frame = |app: &mut HeadlessAppContext| {
        let offsets = offsets.clone();
        app.update_window(handle, move |_, window, cx| {
            window.render_frame(cx);
            let message = ElementId::NamedChild(std::sync::Arc::new("bar".into()), "message".into());
            let bar = window.find("bar").bounds();
            offsets.borrow_mut().push((window.find(message).bounds().origin.y - bar.origin.y, bar.size.height));
        })
        .unwrap();
    };
    frame(&mut app);
    app.advance_clock(Duration::from_secs(2));
    frame(&mut app);
    frame(&mut app);
    changed.set(true);
    frame(&mut app);
    app.advance_clock(Duration::from_secs(2));
    frame(&mut app);
    frame(&mut app);
    let drawn = offsets.borrow();
    let (rested, changing, settled) = (drawn[2], drawn[3], drawn[5]);
    assert_ne!(changing.0, rested.0, "the new words are on their way in");
    assert_eq!(settled.0, rested.0);
    assert!(drawn[2..].iter().all(|frame| frame.1 == rested.1), "the capsule keeps still: {drawn:?}");
}
