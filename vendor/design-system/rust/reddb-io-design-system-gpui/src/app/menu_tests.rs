//! How a DropdownMenu and a ContextMenu open, what goes along their rows, and where the focus is
//! before and after, as the web's (`kits/base/test/dropdown-menu.test.ts`).

use super::ContextMenu;
use crate::base::test_page::{drawn, look, named, step, text};
use crate::base::{ButtonVariant, DropdownMenu, MenuAction, MenuEntry, Popover};
use crate::{Appearance, IconName};
use gpui_kit::{
    AnyWindowHandle, ElementId, HeadlessAppContext, IntoElement as _, MouseButton, ParentElement as _, Role, Styled as _, Window, div,
    point, px,
    test::{ClickOptions, TestQueryExt as _, TestWindowExt as _},
};
use std::{cell::Cell, cell::RefCell, rc::Rc};

type Told = Rc<RefCell<Vec<String>>>;

fn part(id: &'static str, name: &'static str) -> (ElementId, &'static str) {
    (ElementId::from(id), name)
}

/// Rename, a Delete nobody may choose, and a group with one option that is on and one that is off.
fn items(told: &Told) -> Vec<MenuEntry> {
    let tell = |what: &'static str| {
        let told = told.clone();
        MenuAction::new(what, move |_, _| told.borrow_mut().push(what.into()))
    };
    vec![
        tell("Rename").icon(IconName::Pencil).shortcut(["F2"]).into(),
        tell("Delete").disabled(true).into(),
        MenuEntry::group("Show", [tell("Rows").checked(true), tell("Columns").checked(false)]),
    ]
}

fn focused(app: &mut HeadlessAppContext, handle: AnyWindowHandle, id: (ElementId, &'static str)) -> bool {
    look(app, handle, |window| window.try_find(id).is_some_and(|part| part.focused() == Some(true)))
}

fn is_open(app: &mut HeadlessAppContext, handle: AnyWindowHandle, id: &'static str) -> bool {
    look(app, handle, |window| window.try_find(part(id, "menu")).is_some())
}

fn dropdown(dress: impl Fn(&Appearance, DropdownMenu) -> DropdownMenu + 'static) -> (HeadlessAppContext, AnyWindowHandle, Told) {
    let told = Told::default();
    let given = told.clone();
    let (app, handle, _) = drawn(move |a| {
        let heard = given.clone();
        let menu = DropdownMenu::new(a, "more", "More", items(&given))
            .on_open_change(move |open, _, _| heard.borrow_mut().push(open.to_string()));
        // Out from under the open menu.
        vec![dress(a, menu).into_any_element(), div().pl(px(250.)).child(text("elsewhere")).into_any_element()]
    });
    (app, handle, told)
}

#[test]
fn the_keyboard_opens_a_menu_goes_along_its_rows_and_comes_back() {
    let (mut app, handle, told) = dropdown(|_, menu| menu.content_label("Request commands"));
    step(&mut app, handle, |window, cx| window.focus_next(cx));
    assert!(focused(&mut app, handle, part("more", "trigger")), "Tab stops at the Button");
    step(&mut app, handle, |window, cx| window.press("down", cx));
    look(&mut app, handle, |window| {
        let menu = window.find(part("more", "menu"));
        assert_eq!((menu.role(), menu.label()), (Some(Role::Menu), Some("Request commands")));
        assert_eq!(window.find(part("more", "item-0")).role(), Some(Role::MenuItem));
        assert_eq!(window.find(part("more", "item-3")).role(), Some(Role::MenuItemCheckBox), "an option that is off says so");
    });
    assert!(focused(&mut app, handle, part("more", "item-0")));
    // The row nobody may choose is passed over, and the ends meet.
    for (key, row) in [("down", "item-2"), ("down", "item-3"), ("down", "item-0"), ("up", "item-3"), ("home", "item-0"), ("c", "item-3")] {
        step(&mut app, handle, |window, cx| window.press(key, cx));
        assert!(focused(&mut app, handle, part("more", row)), "{key} goes to {row}");
    }
    step(&mut app, handle, |window, cx| window.press("enter", cx));
    assert!(!is_open(&mut app, handle, "more"));
    assert!(focused(&mut app, handle, part("more", "trigger")));
    step(&mut app, handle, |window, cx| window.press("up", cx));
    assert!(focused(&mut app, handle, part("more", "item-3")), "Up opens it at its end");
    step(&mut app, handle, |window, cx| window.press("escape", cx));
    assert!(focused(&mut app, handle, part("more", "trigger")));
    assert_eq!(*told.borrow(), ["true", "false", "Columns", "true", "false"]);
}

#[test]
fn the_pointer_opens_a_menu_with_nothing_marked_and_a_press_elsewhere_closes_it() {
    let (mut app, handle, told) = dropdown(|_, menu| menu);
    step(&mut app, handle, |window, cx| window.click(part("more", "trigger"), cx));
    look(&mut app, handle, |window| {
        let (button, menu) = (window.find(part("more", "trigger")).bounds(), window.find(part("more", "menu")).bounds());
        assert_eq!(menu.left(), button.left());
        assert!(menu.top() > button.bottom());
        assert_eq!(menu.size.width, px(192.), "short rows leave it at its narrowest");
        assert_eq!(window.find(part("more", "item-0")).focused(), Some(false));
    });
    step(&mut app, handle, |window, cx| window.click(part("more", "trigger"), cx));
    assert!(!is_open(&mut app, handle, "more"), "its own Button closes it");
    step(&mut app, handle, |window, cx| window.click(part("more", "trigger"), cx));
    step(&mut app, handle, |window, cx| window.click("elsewhere", cx));
    assert!(!is_open(&mut app, handle, "more"));
    step(&mut app, handle, |window, cx| window.click(part("more", "trigger"), cx));
    step(&mut app, handle, |window, cx| window.click(part("more", "item-1"), cx));
    assert!(is_open(&mut app, handle, "more"), "a disabled row answers nothing");
    step(&mut app, handle, |window, cx| window.click(part("more", "item-0"), cx));
    assert!(!is_open(&mut app, handle, "more"));
    assert_eq!(*told.borrow(), ["true", "false", "true", "false", "true", "false", "Rename"]);
}

#[test]
fn a_menu_the_application_holds_only_asks() {
    let (mut app, handle, told) = dropdown(|_, menu| menu.open(false));
    step(&mut app, handle, |window, cx| window.click(part("more", "trigger"), cx));
    assert!(!is_open(&mut app, handle, "more"));
    assert_eq!(*told.borrow(), ["true"]);

    let (mut app, handle, _) = dropdown(|_, menu| menu.open(true).variant(ButtonVariant::Ghost).trigger_icon(IconName::Ellipsis));
    step(&mut app, handle, |_, _| {});
    assert!(is_open(&mut app, handle, "more"));
    look(&mut app, handle, |window| assert_eq!(window.find(part("more", "trigger")).label(), Some("More")));
    let (mut app, handle, told) = dropdown(|_, menu| menu.disabled(true));
    step(&mut app, handle, |window, cx| window.click(part("more", "trigger"), cx));
    assert!(!is_open(&mut app, handle, "more"));
    assert!(told.borrow().is_empty());
}

fn at(x: f32, y: f32) -> ClickOptions {
    ClickOptions::new().with_button(MouseButton::Right).with_offset(point(px(x), px(y)))
}

#[test]
fn a_context_menu_opens_at_the_pointer_and_moves_with_the_next_press() {
    let told = Told::default();
    let given = told.clone();
    let around = Rc::new(Cell::new(0));
    let heard = around.clone();
    let (mut app, handle, _) = drawn(move |a| {
        let inner = ContextMenu::new(a, "row", "Request 12", items(&given)).child(div().h(px(60.)).child("Request 12"));
        let heard = heard.clone();
        let outer = ContextMenu::new(a, "list", "Requests", [MenuAction::new("Refresh", |_, _| {})])
            .on_open_change(move |_, _, _| heard.set(heard.get() + 1))
            .child(inner);
        vec![named("place", outer)]
    });
    // Its entrance would lift it 4px.
    app.update(|cx| cx.set_reduce_motion(true));
    let corner = |app: &mut HeadlessAppContext| {
        look(app, handle, |window: &mut Window| {
            let (row, menu) = (window.find("row").bounds(), window.find(part("row", "menu")).bounds());
            menu.origin - row.origin
        })
    };
    step(&mut app, handle, |window, cx| window.click_with_options("row", at(20., 10.), cx));
    assert_eq!(corner(&mut app), point(px(22.), px(10.)));
    assert_eq!(around.get(), 0, "the menu around it stays closed");
    // A second press moves it, and the keyboard goes on in it.
    step(&mut app, handle, |window, cx| window.click_with_options("row", at(5., 30.), cx));
    assert_eq!(corner(&mut app), point(px(7.), px(30.)));
    step(&mut app, handle, |window, cx| window.press("down", cx));
    assert!(focused(&mut app, handle, part("row", "item-0")));
    step(&mut app, handle, |window, cx| window.press("enter", cx));
    assert!(!is_open(&mut app, handle, "row"));
    assert_eq!(*told.borrow(), ["Rename"]);
}

#[test]
fn a_context_menu_without_children_is_a_button_the_keyboard_opens() {
    let told = Told::default();
    let given = told.clone();
    let (mut app, handle, _) = drawn(move |a| {
        vec![
            ContextMenu::new(a, "project", "Project actions", items(&given)).into_any_element(),
            ContextMenu::new(a, "off", "Archived", items(&given)).disabled(true).into_any_element(),
        ]
    });
    step(&mut app, handle, |window, cx| window.focus_next(cx));
    assert!(focused(&mut app, handle, part("project", "trigger")));
    step(&mut app, handle, |window, cx| window.press("shift-f10", cx));
    assert!(focused(&mut app, handle, part("project", "item-0")));
    step(&mut app, handle, |window, cx| window.press("escape", cx));
    assert!(focused(&mut app, handle, part("project", "trigger")));
    step(&mut app, handle, |window, cx| window.right_click("off", cx));
    assert!(!is_open(&mut app, handle, "off"));
}

#[test]
fn tab_reaches_a_popovers_button() {
    let (mut app, handle, _) = drawn(|a| {
        let popover = |id: &'static str| Popover::new(a, id, "Filters", "Filters").content(|_, _, _| div().child("Region"));
        vec![
            popover("words").into_any_element(),
            popover("glyph").trigger_icon(IconName::Funnel.into()).into_any_element(),
            popover("off").disabled(true).into_any_element(),
        ]
    });
    for id in ["words", "glyph", "words"] {
        step(&mut app, handle, |window, cx| window.focus_next(cx));
        assert!(focused(&mut app, handle, part(id, "trigger")), "Tab stops at {id}");
    }
}
