//! NavItem, CategoryFilter and the controls in a SidebarPanel and a FilterPanel at every size, on
//! the pixels the web's classes give (`kits/app/test/menu-sizes.test.ts`), and what they answer.

use super::*;
use crate::{
    Appearance, Density, MotionLevel, TextRole,
    base::status_size_tests::{SIZES, headless, window},
    base::{Button, Checkbox, CheckboxState, ChoiceSize, FieldSize},
};
use gpui_kit::{
    Context, ElementId, HeadlessAppContext, InteractiveElement as _, IntoElement, ParentElement as _, Pixels, Render, Role,
    SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window, div, px,
    test::TestQueryExt as _, test::TestWindowExt as _,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

fn cell(name: impl Into<SharedString>, content: impl IntoElement) -> impl IntoElement {
    let name = name.into();
    div().id(name.clone()).test_support().role(Role::Group).aria_label(name).flex_none().w(px(230.)).child(content)
}

fn part(id: impl Into<SharedString>, name: &'static str) -> ElementId {
    ElementId::from((ElementId::from(id.into()), name))
}

/// The checkboxes under a header of each size.
const CHOICES: [ChoiceSize; 5] = [ChoiceSize::Xs, ChoiceSize::Xs, ChoiceSize::Sm, ChoiceSize::Sm, ChoiceSize::Md];

/// Every component at every size, a column each.
struct Sheet(Appearance);

impl Render for Sheet {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let a = &self.0;
        div().flex().items_start().children(SIZES.iter().enumerate().map(|(i, &size)| {
            let id = |name: &str| SharedString::from(format!("{name}-{i}"));
            let filter = CategoryFilter::new(a, id("filter"), "Region")
                .collapsible(true)
                .size(size)
                .options([CategoryFilterOption::new("sa", "South").count(2)]);
            let panel_size = [SidebarPanelSize::Xs, SidebarPanelSize::Sm, SidebarPanelSize::Md, SidebarPanelSize::Lg, SidebarPanelSize::Xl][i];
            let panel = SidebarPanel::new(a, id("panel"), "Requests")
                .size(panel_size)
                .actions_with(|a| Button::new(a, id("new"), "New"));
            div()
                .flex()
                .flex_col()
                .items_start()
                .child(cell(id("row"), NavItem::new(a, id("nav"), "Requests").size(size).icon(crate::IconName::Search).badge("3")))
                .child(cell(id("choices"), filter))
                .child(cell(id("mark"), Checkbox::new(a, id("alone"), "South", CheckboxState::Unchecked).size(CHOICES[i])))
                .child(cell(id("bar"), div().h(px(200.)).child(panel)))
        }))
    }
}

#[test]
fn menus_and_filters_are_as_tall_as_on_the_web_at_every_density() {
    let mut app = headless();
    let mut wrong = Vec::new();
    for density in Density::ALL {
        let (handle, a) = window(&mut app, Sheet, density, MotionLevel::Tactile);
        let s = a.spatial();
        let (caption, label, body) = (TextRole::Caption, a.label_role(), TextRole::Body);
        let counts = [caption, caption, caption, label, body];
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
                let control = |size: FieldSize| a.control_height(Some(size.controls()));
                check("NavItem", i, tall("row"), control(SIZES[i]));
                // An `Xs` filter keeps the control's own height; the others the smallest target.
                let floor = if i == 0 { px(0.) } else { s.target_min() };
                let line = a.text_line_height(counts[i]);
                let header = control(SIZES[i]).max(floor).max(line);
                check("CategoryFilter's header", i, window.find(part(format!("filter-{i}"), "trigger")).bounds().size.height, header);
                let row = a.control_height(Some(SIZES[i].header())).max(floor).max(line).max(tall("mark"));
                check("CategoryFilter", i, tall("choices"), px(1.) + s.gap_sm() * 2. + header + row);
                let action = window.find(SharedString::from(format!("new-{i}"))).bounds().size.height;
                check("a SidebarPanel's action", i, action, a.control_height(Some(SIZES[i].header())));
                assert_eq!(a.filter_controls_at(SIZES[i]).control_size(), SIZES[i].header());
            }
        })
        .unwrap();
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// A filter that keeps its own values, one the application holds, and three destinations.
struct Watched {
    a: Appearance,
    heard: Rc<RefCell<Vec<SharedString>>>,
    pressed: Rc<Cell<usize>>,
}

impl Render for Watched {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let a = &self.a;
        let heard = self.heard.clone();
        let press = || {
            let pressed = self.pressed.clone();
            move |_: &gpui_kit::ClickEvent, _: &mut Window, _: &mut gpui_kit::App| pressed.set(pressed.get() + 1)
        };
        let choices = [
            CategoryFilterOption::new("sa", "South"),
            CategoryFilterOption::new("eu", "Europe").count(0),
            CategoryFilterOption::new("us", "States").disabled(true),
        ];
        div()
            .p(px(20.))
            .child(
                CategoryFilter::new(a, "own", "Region")
                    .collapsible(true)
                    .grouped(true)
                    .options(choices.clone())
                    .on_value_change(move |value, _, _| *heard.borrow_mut() = value.to_vec()),
            )
            .child(CategoryFilter::new(a, "held", "Held").options(choices).value(["sa"]))
            .child(NavItem::new(a, "open", "Requests").href("/requests").on_click(press()))
            .child(NavItem::new(a, "off", "Errors").disabled(true).on_click(press()))
            .child(NavItem::new(a, "drawn", "Tokens").current(true).trailing(div().child("9")).child("Your tokens"))
    }
}

#[test]
fn choices_are_kept_in_order_and_a_header_hides_them() {
    let mut app = headless();
    let (heard, pressed) = (Rc::new(RefCell::new(Vec::new())), Rc::new(Cell::new(0)));
    let (shared, counted) = (heard.clone(), pressed.clone());
    let view = move |a| Watched { a, heard: shared, pressed: counted };
    let (handle, _) = window(&mut app, view, Density::Compact, MotionLevel::Calm);
    let press = |app: &mut HeadlessAppContext, id: ElementId| {
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            window.click(id, cx);
        })
        .unwrap();
        app.run_until_parked();
        app.update_window(handle, |_, window, cx| {
            window.refresh();
            window.render_frame(cx);
            window.try_find(part("own", "count")).is_some()
        })
        .unwrap()
    };
    let choice = |value: &'static str| ElementId::from((ElementId::from("own"), SharedString::from(value)));
    assert!(press(&mut app, choice("eu")), "a count of the checked choices stands in the header");
    press(&mut app, choice("sa"));
    assert_eq!(*heard.borrow(), ["eu", "sa"]);
    press(&mut app, choice("us"));
    assert_eq!(*heard.borrow(), ["eu", "sa"], "a disabled choice stays as it was");
    press(&mut app, choice("eu"));
    assert_eq!(*heard.borrow(), ["sa"]);

    let list = |app: &mut HeadlessAppContext| {
        app.update_window(handle, |_, window, _| window.try_find(part("own", "list")).is_some()).unwrap()
    };
    assert!(list(&mut app));
    press(&mut app, part("own", "trigger"));
    assert!(!list(&mut app));
    press(&mut app, part("own", "trigger"));
    assert!(list(&mut app));

    press(&mut app, "open".into());
    assert_eq!(pressed.get(), 1);
    press(&mut app, "off".into());
    assert_eq!(pressed.get(), 1, "a disabled destination does nothing");
}
