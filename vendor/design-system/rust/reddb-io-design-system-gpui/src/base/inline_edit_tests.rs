//! The draft InlineEdit keeps by itself, as the web's (`kits/base/test/inline-edit.test.ts`): what
//! opens, saves, refuses and drops it, in each of its controls.

use super::test_page::{drawn, look, step, text};
use super::*;
use crate::Appearance;
use gpui_kit::{
    AnyWindowHandle, ElementId, HeadlessAppContext, IntoElement as _, SharedString, Window,
    test::{TestQueryExt as _, TestWindowExt as _},
};
use std::{cell::Cell, cell::RefCell, rc::Rc, time::Duration};

type Value = Rc<RefCell<SharedString>>;

fn part(name: &'static str) -> (ElementId, &'static str) {
    (ElementId::from("region"), name)
}

/// One Region whose value is kept in `value`.
fn region(a: &Appearance, value: &Value) -> InlineEdit {
    let kept = value.clone();
    let saved = value.borrow().clone();
    InlineEdit::new(a, "region", "Region", saved)
        .presentation(InlineEditPresentation::Field)
        .on_change(move |next, _, _| *kept.borrow_mut() = next.clone())
}

fn shown(value: &'static str, dress: impl Fn(InlineEdit) -> InlineEdit + 'static) -> (HeadlessAppContext, AnyWindowHandle, Value) {
    let value: Value = Rc::new(RefCell::new(value.into()));
    let given = value.clone();
    let (app, handle, _) = drawn(move |a| vec![dress(region(a, &given)).into_any_element(), text("elsewhere")]);
    (app, handle, value)
}

fn alert(app: &mut HeadlessAppContext, handle: AnyWindowHandle) -> Option<String> {
    look(app, handle, |window| window.try_find(part("error")).and_then(|error| error.label().map(str::to_owned)))
}

fn open(app: &mut HeadlessAppContext, handle: AnyWindowHandle) -> bool {
    look(app, handle, |window| window.try_find(part("save")).is_some())
}

#[test]
fn enter_saves_the_draft_and_gives_the_focus_back() {
    let turns = Rc::new(RefCell::new(Vec::new()));
    let heard = turns.clone();
    let (mut app, handle, value) = shown("us-east", move |edit| {
        let heard = heard.clone();
        edit.on_editing_change(move |open, _, _| heard.borrow_mut().push(open))
    });
    assert_eq!(look(&mut app, handle, |window| window.find(part("trigger")).label().map(str::to_owned)).as_deref(), Some("Region\nus-east"));
    step(&mut app, handle, |window, cx| window.click(part("trigger"), cx));
    assert!(open(&mut app, handle));
    // The whole value is selected, so what is typed takes its place.
    step(&mut app, handle, |window, cx| window.input("eu-west", cx));
    assert_eq!(value.borrow().as_ref(), "us-east", "a draft is no value");
    step(&mut app, handle, |window, cx| window.press("enter", cx));
    assert_eq!(value.borrow().as_ref(), "eu-west");
    assert_eq!(*turns.borrow(), [true, false]);
    look(&mut app, handle, |window| {
        assert_eq!(window.find(part("trigger")).label(), Some("Region\neu-west"));
        assert_eq!(window.find(part("trigger")).focused(), Some(true));
        assert!(window.try_find(part("saved")).is_some(), "the field says it was saved");
    });
}

#[test]
fn a_refused_draft_stays_and_escape_drops_it() {
    let (mut app, handle, value) = shown("us-east", |edit| {
        edit.validate(|text| text.contains('9').then(|| "Letters only.".into()))
    });
    step(&mut app, handle, |window, cx| window.click(part("trigger"), cx));
    step(&mut app, handle, |window, cx| window.press("backspace", cx));
    step(&mut app, handle, |window, cx| window.press("enter", cx));
    assert_eq!(alert(&mut app, handle).as_deref(), Some("Enter a value."));
    step(&mut app, handle, |window, cx| window.input("eu9", cx));
    assert_eq!(alert(&mut app, handle), None, "an edit takes the message away");
    step(&mut app, handle, |window, cx| window.click(part("save"), cx));
    assert_eq!(alert(&mut app, handle).as_deref(), Some("Letters only."));
    step(&mut app, handle, |window, cx| window.press("escape", cx));
    assert!(!open(&mut app, handle));
    assert_eq!(value.borrow().as_ref(), "us-east");
    look(&mut app, handle, |window| assert!(window.try_find(part("saved")).is_none(), "nothing was saved"));
}

#[test]
fn a_save_that_fails_keeps_the_draft_and_the_next_one_closes_it() {
    let calls = Rc::new(Cell::new(0));
    let counted = calls.clone();
    let value: Value = Rc::new(RefCell::new("us-east".into()));
    let given = value.clone();
    let (mut app, handle, _) = drawn(move |a| {
        let (counted, kept) = (counted.clone(), given.clone());
        let edit = region(a, &given).on_confirm(move |text, _, cx| {
            counted.set(counted.get() + 1);
            let (call, kept, text) = (counted.get(), kept.clone(), text.clone());
            cx.spawn(async move |cx| {
                cx.background_executor().timer(Duration::from_millis(50)).await;
                match call {
                    1 => Err("".into()),
                    2 => Err("Offline.".into()),
                    _ => {
                        // The application may hand the value back before the save says it is done.
                        *kept.borrow_mut() = text;
                        Ok(())
                    }
                }
            })
        });
        vec![edit.into_any_element()]
    });
    step(&mut app, handle, |window, cx| window.click(part("trigger"), cx));
    step(&mut app, handle, |window, cx| window.input("eu-west", cx));
    for said in ["Could not save. Try again.", "Offline."] {
        let before = calls.get();
        step(&mut app, handle, |window, cx| window.press("enter", cx));
        step(&mut app, handle, |window, cx| window.press("enter", cx));
        assert_eq!(calls.get(), before + 1, "one save at a time");
        assert_eq!(alert(&mut app, handle), None);
        app.advance_clock(Duration::from_millis(60));
        step(&mut app, handle, |_, _| {});
        assert_eq!(alert(&mut app, handle).as_deref(), Some(said));
        assert_eq!(value.borrow().as_ref(), "us-east");
    }
    step(&mut app, handle, |window, cx| window.press("enter", cx));
    app.advance_clock(Duration::from_millis(60));
    step(&mut app, handle, |_, _| {});
    assert_eq!(value.borrow().as_ref(), "eu-west");
    assert!(!open(&mut app, handle));
}

#[test]
fn several_lines_save_on_control_enter_and_stop_at_the_longest() {
    let (mut app, handle, value) = shown("ab", |edit| edit.control(InlineEditControl::Textarea).maxlength(5));
    step(&mut app, handle, |window, cx| window.click(part("trigger"), cx));
    step(&mut app, handle, |window, cx| window.input("abcd", cx));
    step(&mut app, handle, |window, cx| window.press("enter", cx));
    assert!(open(&mut app, handle), "Enter starts a line");
    step(&mut app, handle, |window, cx| window.input("x", cx));
    let save = if cfg!(target_os = "macos") { "cmd-enter" } else { "ctrl-enter" };
    step(&mut app, handle, |window, cx| window.press(save, cx));
    assert_eq!(value.borrow().as_ref(), "abcd\n");
    assert!(!open(&mut app, handle));
}

#[test]
fn an_option_is_read_and_saved_by_its_name() {
    let (mut app, handle, value) = shown("us", |edit| {
        edit.control(InlineEditControl::Select).options([
            SelectOption::new("us", "United States"),
            SelectOption::new("br", "Brazil"),
            SelectOption::new("nl", "Netherlands").disabled(true),
        ])
    });
    let label = |app: &mut HeadlessAppContext| look(app, handle, |window| window.find(part("trigger")).label().map(str::to_owned));
    assert_eq!(label(&mut app).as_deref(), Some("Region\nUnited States"));
    step(&mut app, handle, |window, cx| window.click(part("trigger"), cx));
    step(&mut app, handle, |window, cx| window.click("select-trigger", cx));
    step(&mut app, handle, |window, cx| window.hover("br", cx));
    step(&mut app, handle, |window, cx| window.click("br", cx));
    assert_eq!(value.borrow().as_ref(), "us");
    step(&mut app, handle, |window, cx| window.click(part("save"), cx));
    assert_eq!(value.borrow().as_ref(), "br");
    assert_eq!(label(&mut app).as_deref(), Some("Region\nBrazil"));
    // An option that can no longer be chosen is not read by its value.
    *value.borrow_mut() = "nl".into();
    step(&mut app, handle, |_, _| {});
    assert_eq!(label(&mut app).as_deref(), Some("Region\nOption unavailable."));
}

#[test]
fn a_press_elsewhere_saves_when_asked_and_a_password_is_never_read() {
    let (mut app, handle, value) = shown("hunter2", |edit| edit.input_type(InlineEditInputType::Password).save_on_blur(true));
    assert_eq!(look(&mut app, handle, |window| window.find(part("trigger")).label().map(str::to_owned)).as_deref(), Some("Region\n••••••••"));
    step(&mut app, handle, |window, cx| window.click(part("trigger"), cx));
    step(&mut app, handle, |window, cx| window.click("elsewhere", cx));
    assert!(!open(&mut app, handle), "a draft that did not change closes");
    look(&mut app, handle, |window| assert!(window.try_find(part("saved")).is_none()));
    step(&mut app, handle, |window, cx| window.click(part("trigger"), cx));
    step(&mut app, handle, |window, cx| window.input("horse", cx));
    step(&mut app, handle, |window, cx| window.click("elsewhere", cx));
    assert!(!open(&mut app, handle));
    assert_eq!(value.borrow().as_ref(), "horse");
    look(&mut app, handle, |window| assert_ne!(window.find(part("trigger")).focused(), Some(true), "the focus stays where the person went"));
}

#[test]
fn an_editor_of_the_application_has_only_the_actions_it_answers() {
    let (mut app, handle, _) = drawn(|a| {
        let edit = InlineEdit::new(a, "region", "Region", "us-east").editing(true).clearable(true);
        vec![edit.editor(text("Own editor")).on_save(|_, _, _| {}).into_any_element()]
    });
    look(&mut app, handle, |window| {
        assert!(window.try_find_by_label("Own editor").is_some());
        assert!(window.try_find(part("save")).is_some());
        assert!(window.try_find(part("cancel")).is_none() && window.try_find(part("clear")).is_none());
    });
}
