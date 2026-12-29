//! What a FilterPanel keeps, reports and hides, as the web's (`kits/app/test/framework-app.test.ts`).

use super::{CategoryFilterOption, FilterCriterion, FilterGroup, FilterPanel, FilterPlacement, FilterValues};
use crate::base::test_page::{drawn, look, part, step, text};
use gpui_kit::{
    AnyWindowHandle, App, ElementId, HeadlessAppContext, IntoElement as _, ParentElement as _, SharedString, Styled as _, Window,
    div, px, test::TestWindowExt as _,
};
use std::{cell::RefCell, rc::Rc};

type Told = Rc<RefCell<Vec<String>>>;

fn regions() -> FilterGroup {
    let options = [CategoryFilterOption::new("sa", "South").count(2), CategoryFilterOption::new("eu", "Europe").disabled(true)];
    FilterGroup::new("region", "Region", options)
}

/// Each group with its checked values, as one line.
fn line(values: &FilterValues) -> String {
    let group = |(key, values): (&SharedString, &Vec<SharedString>)| format!("{key}={}", values.join("+"));
    values.iter().map(group).collect::<Vec<_>>().join(" ")
}

fn click(app: &mut HeadlessAppContext, handle: AnyWindowHandle, path: &[&'static str]) {
    step(app, handle, |window, cx| window.click(part(path), cx));
}

fn there(app: &mut HeadlessAppContext, handle: AnyWindowHandle, id: impl Into<ElementId>) -> bool {
    look(app, handle, |window| window.try_find(id).is_some())
}

#[test]
fn it_keeps_what_is_checked_and_searched_and_clears_both() {
    let told = Told::default();
    let heard = told.clone();
    let (mut app, handle, _) = drawn(move |a| {
        let (values, query, removed) = (heard.clone(), heard.clone(), heard.clone());
        let panel = FilterPanel::new(a, "filters", "Regions", [regions()])
            .search_label("Find region")
            .on_query_change(move |text: &SharedString, _: &mut Window, _: &mut App| query.borrow_mut().push(format!("search {text}")))
            .on_value_change(move |next, _, _| values.borrow_mut().push(line(next)))
            .show_active(true)
            .criteria([FilterCriterion::new("since", "Last 7 days")])
            .on_remove_criterion(move |id, _, _| removed.borrow_mut().push(format!("without {id}")))
            .clearable(true)
            .result_label("2 regions");
        vec![div().w(px(300.)).h(px(400.)).child(panel).into_any_element()]
    });
    let last = || told.borrow().last().cloned().unwrap_or_default();
    let choice = ["filters", "group", "region", "sa"];
    let tag = ["filters", "tag", "region: sa"];
    click(&mut app, handle, &choice);
    assert_eq!(last(), "region=sa");
    look(&mut app, handle, |window| {
        assert_eq!(window.find(part(&tag)).label(), Some("Remove Region · South"));
        assert_eq!(window.find(part(&["filters", "results"])).label(), Some("2 regions"));
        assert_eq!(window.find("filters").label(), Some("Regions"));
    });
    click(&mut app, handle, &tag);
    assert_eq!(last(), "region=");
    assert!(!there(&mut app, handle, part(&tag)));
    click(&mut app, handle, &["filters", "criterion", "since"]);
    assert_eq!(last(), "without since");

    click(&mut app, handle, &choice);
    click(&mut app, handle, &["filters", "search"]);
    step(&mut app, handle, |window, cx| window.input("south", cx));
    assert_eq!(last(), "search south");
    told.borrow_mut().clear();
    click(&mut app, handle, &["filters", "tools", "clear-filters"]);
    assert_eq!(*told.borrow(), ["search ", ""], "the search and every choice, each told to its own listener");
    assert!(!there(&mut app, handle, part(&tag)));
}

#[test]
fn the_filters_beside_links_hide_and_come_back_as_they_were() {
    let told = Told::default();
    let heard = told.clone();
    let (mut app, handle, _) = drawn(move |a| {
        let panel = |id: &'static str| FilterPanel::new(a, id, "Network", [regions()]).navigation(text(id_of_links(id)));
        let heard = heard.clone();
        let below = panel("below")
            .after_group("region", text("more"))
            .on_open_change(move |open, _: &mut Window, _: &mut App| heard.borrow_mut().push(open.to_string()));
        let replace = panel("replace").placement(FilterPlacement::Replace).trigger(crate::IconName::Funnel);
        vec![
            div().w(px(300.)).h(px(400.)).child(below).into_any_element(),
            div().w(px(300.)).h(px(400.)).child(replace).into_any_element(),
        ]
    });
    let toggle = ["below", "tools", "toggle-filters"];
    let named = |app: &mut HeadlessAppContext, path: &[&'static str]| {
        look(app, handle, |window| window.find(part(path)).label().map(str::to_owned)).unwrap()
    };
    // Under the links the filters are there from the start, and a group a person closes stays so.
    assert_eq!(named(&mut app, &toggle), "Hide filters");
    assert!(there(&mut app, handle, "more"));
    let list = part(&["below", "group", "region", "list"]);
    assert!(there(&mut app, handle, list.clone()));
    click(&mut app, handle, &["below", "group", "region", "trigger"]);
    assert!(!there(&mut app, handle, list.clone()));
    click(&mut app, handle, &toggle);
    assert_eq!(named(&mut app, &toggle), "Show filters");
    assert!(there(&mut app, handle, "links below") && !there(&mut app, handle, part(&["below", "filters"])));
    click(&mut app, handle, &toggle);
    assert!(there(&mut app, handle, part(&["below", "filters"])) && !there(&mut app, handle, list));
    assert_eq!(*told.borrow(), ["false", "true"]);

    // In place of the links they wait for the toggle, and give the panel their name.
    assert!(there(&mut app, handle, "links replace") && !there(&mut app, handle, part(&["replace", "filters"])));
    assert_eq!(named(&mut app, &["replace"]), "Network");
    click(&mut app, handle, &["replace", "toggle"]);
    assert!(!there(&mut app, handle, "links replace") && there(&mut app, handle, part(&["replace", "filters"])));
    assert_eq!(named(&mut app, &["replace"]), "Filters");
}

fn id_of_links(panel: &'static str) -> &'static str {
    if panel == "below" { "links below" } else { "links replace" }
}
