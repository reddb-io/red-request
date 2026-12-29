//! A SidebarPanel's bars, what it announces, and the dock it becomes (`kits/app/test/sidebar-panel.test.ts`).

use super::{SidebarPanel, SidebarPanelSize, ToolbarItem};
use crate::base::{
    Tone,
    test_page::{drawn, look, part, step, text},
};
use gpui_kit::{
    AnyWindowHandle, App, HeadlessAppContext, IntoElement as _, ParentElement as _, Pixels, Styled as _, Window, div, point, px,
    test::TestWindowExt as _,
};
use std::{cell::RefCell, rc::Rc};

fn width(app: &mut HeadlessAppContext, handle: AnyWindowHandle) -> Pixels {
    look(app, handle, |window| window.find(part(&["panel", "dock"])).bounds().size.width)
}

#[test]
fn a_dock_is_resized_by_its_edge_and_hidden_by_its_tab() {
    let (mut app, handle, _) = drawn(|a| {
        let panel = SidebarPanel::new(a, "panel", "Requests").resizable(true).child(text("rows"));
        vec![div().flex().w(px(700.)).h(px(300.)).child(panel).child(text("page")).into_any_element()]
    });
    assert_eq!(width(&mut app, handle), px(272.));
    let grip = part(&["panel", "grip"]);
    let from = look(&mut app, handle, |window| window.find(grip.clone()).bounds().center());
    step(&mut app, handle, |window, cx| window.drag(from, point(from.x + px(40.), from.y), cx));
    assert_eq!(width(&mut app, handle), px(312.), "the edge goes where the pointer took it");
    step(&mut app, handle, |window, cx| window.drag(point(from.x + px(40.), from.y), point(from.x + px(600.), from.y), cx));
    assert_eq!(width(&mut app, handle), px(400.), "it stops at the widest");
    // The press left the focus on the edge.
    for (key, wide) in [("left", 392.), ("right", 400.), ("home", 208.), ("left", 208.), ("end", 400.), ("enter", 272.)] {
        step(&mut app, handle, |window, cx| window.press(key, cx));
        assert_eq!(width(&mut app, handle), px(wide), "{key}");
    }
    step(&mut app, handle, |window, cx| window.press("left", cx));

    let toggle = part(&["panel", "toggle"]);
    let says = |app: &mut HeadlessAppContext| look(app, handle, |window| window.find(toggle.clone()).label().map(str::to_owned));
    assert_eq!(says(&mut app).as_deref(), Some("Hide Requests"));
    step(&mut app, handle, |window, cx| window.click(toggle.clone(), cx));
    assert_eq!(width(&mut app, handle), px(0.));
    assert_eq!(says(&mut app).as_deref(), Some("Show Requests"));
    look(&mut app, handle, |window| {
        assert!(window.try_find("rows").is_none() && window.try_find(grip.clone()).is_none(), "nothing of it is left to reach");
    });
    step(&mut app, handle, |window, cx| window.click(toggle.clone(), cx));
    assert_eq!(width(&mut app, handle), px(264.), "it comes back as wide as it was");
}

#[test]
fn its_bars_go_back_close_and_say_what_waits_in_it() {
    let told: Rc<RefCell<Vec<&str>>> = Rc::default();
    let heard = told.clone();
    let (mut app, handle, _) = drawn(move |a| {
        let tell = |what: &'static str| {
            let heard = heard.clone();
            move |_: &mut Window, _: &mut App| heard.borrow_mut().push(what)
        };
        let panel = SidebarPanel::new(a, "panel", "Requests")
            .size(SidebarPanelSize::Lg)
            .on_back(tell("back"))
            .back_label("Workspaces")
            .on_dismiss(tell("close"))
            .badge(120)
            .status("Online", Tone::Success)
            .header_items([ToolbarItem::new("new", "New request").on_select(tell("new"))])
            .footer_items([ToolbarItem::new("sync", "Sync").on_select(tell("sync"))])
            .child(text("rows"));
        let bare = SidebarPanel::new(a, "bare", "Filters").title_hidden(true).controls(text("search"));
        vec![
            div().w(px(320.)).h(px(300.)).child(panel).into_any_element(),
            div().w(px(320.)).h(px(200.)).child(bare).into_any_element(),
        ]
    });
    look(&mut app, handle, |window| {
        assert_eq!(window.find("panel").label(), Some("Requests, 99+ (120 notifications), Online"));
        assert_eq!(window.find(part(&["panel", "badge"])).label(), Some("120 notifications"));
        assert_eq!(window.find(part(&["panel", "status"])).label(), Some("Online"));
        assert_eq!(window.find(part(&["panel", "back"])).label(), Some("Workspaces"));
        assert_eq!(window.find(part(&["panel", "close"])).label(), Some("Close Requests"));
        assert_eq!(window.find("bare").label(), Some("Filters"), "a title that is not drawn still names the region");
        assert!(window.try_find(part(&["bare", "title"])).is_none());
        assert!(window.find("search").bounds().top() > window.find("bare").bounds().top());
    });
    for path in [["panel", "back"].as_slice(), &["panel", "close"], &["panel", "commands", "new"], &["panel", "tools", "sync"]] {
        step(&mut app, handle, |window, cx| window.click(part(path), cx));
    }
    assert_eq!(*told.borrow(), ["back", "close", "new", "sync"]);
}
