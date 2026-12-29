//! SettingsRow, SettingsSection, SettingsOverview, TelemetryRow, ActionPanel and PropertyPanel at
//! every size, on the pixels the web's classes give (`kits/app/test/settings-sizes.test.ts`), and
//! what they do as a setting changes.

use super::*;
use crate::{
    Appearance, Density, MotionLevel, TextRole,
    base::status_size_tests::{SIZES, headless, window},
    base::{Button, CardSize},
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

fn cell(name: impl Into<SharedString>, width: f32, content: impl IntoElement) -> impl IntoElement {
    let name = name.into();
    div().id(name.clone()).test_support().role(Role::Group).aria_label(name).flex_none().w(px(width)).child(content)
}

fn part(id: impl Into<SharedString>, name: &'static str) -> ElementId {
    ElementId::from((ElementId::from(id.into()), name))
}

/// Every component at every size, a column each.
struct Sheet(Appearance);

impl Render for Sheet {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let a = &self.0;
        div().flex().items_start().children(SIZES.iter().enumerate().map(|(i, &size)| {
            let id = |name: &str| SharedString::from(format!("{name}-{i}"));
            let narrow = |name: &str, content: gpui_kit::AnyElement| cell(id(name), 230., content);
            let row = SettingsRow::new(a, id("setting"), "Region").size(size).description("Where").control(div().size(px(20.)));
            let section = |name: &str| SettingsSection::new(a, id(name), "Backups").count(2).size(size);
            let open = section("open-section")
                .child(div().flex_none().h(px(10.)))
                .actions_with(|a| Button::new(a, id("copy"), "Copy"));
            let usage = TelemetryRow::new(a, id("telemetry"), "Worker", 32.).state_label("On").description("Two").size(size);
            let panel = ActionPanel::new(a, id("retention"), "Keep")
                .size(CardSize::from(size))
                .description("A week")
                .actions_with(|a| [Button::new(a, id("save"), "Save")]);
            div()
                .flex()
                .flex_col()
                .items_start()
                .child(narrow("row", row.into_any_element()))
                .child(narrow("closed", section("closed-section").open(false).into_any_element()))
                .child(narrow("open", open.into_any_element()))
                .child(narrow("usage", usage.into_any_element()))
                .child(narrow("panel", panel.into_any_element()))
        }))
    }
}

/// How tall a section's header is at size `i`, from the web's classes.
fn header(a: &Appearance, i: usize) -> Pixels {
    let s = a.spatial();
    let (caption, label, body) = (TextRole::Caption, a.label_role(), TextRole::Body);
    let words = [caption, caption, label, label, label][i];
    let count = [caption, caption, caption, label, body][i];
    let inset = [s.gap_sm(), s.gap_md(), s.inset_sm(), s.inset_md(), s.inset_md()][i];
    let line = Appearance::whole_line(a.text_size(words), a.tight_line_height()).max(a.text_line_height(count));
    a.control_height(Some(SIZES[i].controls())).max(line + inset * 2. + px(2.))
}

#[test]
fn settings_and_panels_are_as_tall_as_on_the_web_at_every_density() {
    let mut app = headless();
    let mut wrong = Vec::new();
    for density in Density::ALL {
        let (handle, a) = window(&mut app, Sheet, density, MotionLevel::Tactile);
        let s = a.spatial();
        let (caption, label, body, heading, title) =
            (TextRole::Caption, a.label_role(), TextRole::Body, TextRole::Heading, TextRole::Title);
        let line = |role: TextRole| a.text_line_height(role);
        let tight = |role: TextRole| Appearance::whole_line(a.text_size(role), a.tight_line_height());
        let details = [caption, caption, caption, label, body];
        let rows = [s.gap_md(), s.inset_sm(), s.inset_md(), s.inset_lg(), s.inset_lg()];
        let names = [caption, body, body, body, heading];
        let copies = [s.gap_sm(), s.gap_sm(), s.gap_sm(), s.gap_sm(), s.gap_md()];
        let columns = [s.gap_md(), s.gap_lg(), s.layout_gap_sm(), s.layout_gap_sm(), s.layout_gap_md()];
        let commands = [s.gap_sm(), s.gap_sm(), s.gap_md(), s.inset_sm(), s.inset_sm()];
        let resources = [caption, caption, body, body, heading];
        let states = [caption, caption, label, body, body];
        let gaps = [s.gap_sm(), s.gap_sm(), s.gap_md(), s.gap_md(), s.gap_lg()];
        let titles = [caption, label, heading, heading, title];
        let descriptions = [caption, caption, caption, body, body];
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
                let copy = line(names[i]) + copies[i] + line(details[i]);
                check("SettingsRow", i, tall("row"), rows[i] * 2. + copy + columns[i] + px(20.) + px(1.));
                check("a closed SettingsSection", i, tall("closed"), header(&a, i) + px(2.));
                let action = a.control_height(Some(SIZES[i].controls()));
                check("an open SettingsSection", i, tall("open"), header(&a, i) + px(12.) + action + commands[i] * 2.);
                let head = line(resources[i]).max(line(states[i]));
                check("TelemetryRow", i, tall("usage"), head + line(states[i]) + line(details[i]) + gaps[i] * 2.);
                let block = window.find(part(format!("retention-{i}"), "heading")).bounds().size.height;
                check("ActionPanel's heading", i, block, tight(titles[i]) + s.gap_sm() + line(descriptions[i]) + px(1.));
                let save = window.find(SharedString::from(format!("save-{i}"))).bounds().size.height;
                check("ActionPanel's action", i, save, a.control_height(Some(SIZES[i].header())));
            }
        })
        .unwrap();
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// One page at each size, none of whose parts names its own; and a row and a panel with room.
struct Pages(Appearance);

impl Render for Pages {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let a = &self.0;
        let pages = SIZES.iter().enumerate().map(|(i, &size)| {
            let id = |name: &str| SharedString::from(format!("{name}-{i}"));
            let page = SettingsOverview::new(a, id("page"), id("policies"))
                .size(size)
                .toolbar(div().h(px(4.)))
                .section_with("first", |a| {
                    SettingsSection::new(a, id("first"), "First")
                        .count(1)
                        .child_with(|a| SettingsRow::new(a, id("inner"), "Region").divider(false))
                })
                .section_with("second", |a| SettingsSection::new(a, id("second"), "Second"));
            div().flex_none().w(px(230.)).h(px(600.)).flex().flex_col().child(page)
        });
        div()
            .child(div().flex().items_start().children(pages))
            .child(cell("wide", 600., SettingsRow::new(a, "beside", "Region").control(div().size(px(20.)))))
            .child(cell("facts", 600., PropertyPanel::new(a, "worker", "Worker").property("Capacity", "96")))
    }
}

#[test]
fn a_page_gives_its_size_to_what_it_holds() {
    let mut app = headless();
    let (handle, a) = window(&mut app, Pages, Density::Compact, MotionLevel::Tactile);
    app.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        window.render_frame(cx);
        let s = a.spatial();
        let insets = [s.gap_md(), s.inset_sm(), s.inset_md(), s.inset_lg(), s.inset_lg()];
        let rooms = [s.gap_md(), s.gap_lg(), s.layout_gap_sm(), s.layout_gap_md(), s.layout_gap_lg()];
        let names = [TextRole::Caption, TextRole::Body, TextRole::Body, TextRole::Body, TextRole::Heading];
        for i in 0..SIZES.len() {
            let own = |name: &str| window.find(SharedString::from(format!("{name}-{i}"))).bounds();
            let inner = |name: &str, of: &'static str| window.find(part(format!("{name}-{i}"), of)).bounds();
            let (page, first, second) = (own("page"), own("first"), own("second"));
            assert_eq!(first.left() - page.left(), insets[i], "{:?}", SIZES[i]);
            assert_eq!(second.top() - first.bottom(), rooms[i], "{:?}", SIZES[i]);
            let toggle = inner("page", "toggle").size.height;
            assert_eq!(toggle, a.control_height(Some(SIZES[i].header())), "{:?}", SIZES[i]);
            assert_eq!(inner("page", "toolbar").size.height, toggle + insets[i] * 2. + px(1.), "{:?}", SIZES[i]);
            assert_eq!(inner("first", "trigger").size.height, header(&a, i), "{:?}", SIZES[i]);
            assert_eq!(own("inner").size.height, a.text_line_height(names[i]) + insets[i] * 2., "{:?}", SIZES[i]);
        }
        // With room, a row's name and its field share it in two equal columns, and so do a
        // property's name and its value.
        let (row, field) = (window.find("beside").bounds(), window.find(part("beside", "control")).bounds());
        assert_eq!(field.left() - row.left(), (row.size.width + s.layout_gap_sm()) / 2.);
        let pair = ElementId::from((part("worker", "properties"), "0".to_string()));
        let (name, value) = (window.find((pair.clone(), "term")).bounds(), window.find((pair, "detail")).bounds());
        assert_eq!(name.size.width, value.size.width);
        assert!(value.left() > name.right());
    })
    .unwrap();
}

/// A row whose value turns out wrong, and a page whose sections open and close by themselves.
struct Watched {
    a: Appearance,
    wrong: Rc<Cell<bool>>,
    asked: Rc<RefCell<Vec<SharedString>>>,
}

impl Render for Watched {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let a = &self.a;
        let row = SettingsRow::new(a, "row", "Region").description("Where").required(true);
        assert_eq!(row.control_label(), "Region\nRequired\nWhere");
        let asked = self.asked.clone();
        let wrong = self.wrong.get();
        let telemetry = TelemetryRow::new(a, "usage", "Worker", 32.);
        div()
            .p(px(20.))
            .child(if wrong { row.error("Pick one") } else { row })
            .child(if wrong { telemetry.condition("Locked") } else { telemetry.description("Two") })
            .child(
                SettingsOverview::new(a, "page", "Policies")
                    .section("backups", SettingsSection::new(a, "backups", "Backups").child("Daily"))
                    .on_collapsed_change(move |keys, _, _| *asked.borrow_mut() = keys.to_vec()),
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
fn a_message_comes_out_from_under_its_name_and_sections_answer_a_press() {
    let mut app = headless();
    let (wrong, asked) = (Rc::new(Cell::new(false)), Rc::new(RefCell::new(Vec::new())));
    let (shared, heard) = (wrong.clone(), asked.clone());
    let view = move |a| Watched { a, wrong: shared, asked: heard };
    let (handle, a) = window(&mut app, view, Density::Compact, MotionLevel::Playful);
    frame(&mut app, handle, |window| assert!(window.try_find(part("row", "error")).is_none()));

    // The error comes from above its place, and what is newly true of the resource from below.
    wrong.set(true);
    let (_, run) = a.settle().expect("playful settles");
    let mut drawn = Vec::new();
    for step in 0..62 {
        drawn.push(frame(&mut app, handle, |window| {
            let top = |id: ElementId| window.find(id).bounds().origin.y;
            (top(part("row", "error")), top(part("usage", "condition")), window.find("row").bounds().size.height)
        }));
        app.advance_clock(if step < 59 { run.mul_f32(0.03) } else { Duration::from_secs(2) });
    }
    let settled = *drawn.last().unwrap();
    let highest = drawn.iter().map(|at| at.0).fold(settled.0, Pixels::min);
    let lowest = drawn.iter().map(|at| at.1).fold(settled.1, Pixels::max);
    assert!(highest < settled.0 - px(1.), "the error comes out from under the name: {drawn:?}");
    assert!(lowest > settled.1 + px(1.), "the condition rises: {drawn:?}");
    assert!(drawn.iter().all(|at| at.2 == settled.2), "the row takes its size at once: {drawn:?}");

    // A section without an `open` of its own keeps its state, open at first.
    let press = |app: &mut HeadlessAppContext, id: ElementId| {
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            window.click(id, cx);
        })
        .unwrap();
        app.run_until_parked();
        frame(app, handle, |window| window.try_find(part("backups", "body")).is_some())
    };
    assert!(!press(&mut app, part("backups", "trigger")));
    assert!(press(&mut app, part("backups", "trigger")));
    press(&mut app, part("page", "toggle"));
    assert_eq!(*asked.borrow(), ["backups"]);
    press(&mut app, part("page", "toggle"));
    assert!(asked.borrow().is_empty());
}
