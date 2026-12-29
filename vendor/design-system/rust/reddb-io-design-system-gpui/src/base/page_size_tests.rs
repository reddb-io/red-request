//! Breadcrumbs, CodeBlock, EmptyState, Alert and ContentState at every size, on the pixels the
//! web's classes give (`kits/base/test/page-sizes.test.ts`), and how a trail and a region answer
//! a change.

use super::reading_size_tests::check;
use super::status_size_tests::{CONTROLS, SIZES, headless, window};
use super::*;
use crate::{Appearance, Density, MotionLevel, TextRole};
use gpui_kit::{
    Context, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, Pixels, Render, Role, SharedString,
    StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window, div, px, test::TestQueryExt as _,
    test::TestWindowExt as _,
};
use std::{cell::Cell, rc::Rc, time::Duration};

fn named(name: &str, i: usize) -> ElementId {
    ElementId::from(SharedString::from(format!("{name}-{i}")))
}

fn crumbs() -> [BreadcrumbItem; 2] {
    [BreadcrumbItem::new("home", "Home").href("/"), BreadcrumbItem::new("orders", "Orders").current()]
}

/// Every component at every size.
struct Sheet(Appearance);

impl Render for Sheet {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let a = &self.0;
        div().flex().items_start().children(SIZES.iter().enumerate().map(|(i, &size)| {
            let alert = [AlertSize::Xs, AlertSize::Sm, AlertSize::Md, AlertSize::Lg, AlertSize::Xl][i];
            div()
                .id(named("column", i))
                .flex()
                .flex_col()
                .flex_none()
                .w(px(230.))
                .child(Breadcrumbs::new(a, named("trail", i), "Trail", crumbs()).on_navigate(|_, _, _, _| {}).size(size))
                .child(CodeBlock::new(a, named("bare", i), "SELECT 1").toolbar(false).size(size))
                .child(CodeBlock::new(a, named("code", i), "SELECT 1").language("sql").size(size))
                .child(EmptyState::new(a, named("empty", i), "None").size(size))
                .child(Alert::new(a, named("alert", i), "Saved").size(alert))
                .child(
                    ContentState::new(a, named("failed", i), ContentStateKind::Error("Offline".into()))
                        .on_retry(|_, _, _| {})
                        .size(size),
                )
                .child(ContentState::new(a, named("nothing", i), ContentStateKind::Empty).empty_title("None").size(size))
        }))
    }
}

#[test]
fn a_page_part_is_as_tall_as_on_the_web_at_every_density() {
    let mut app = headless();
    let mut wrong = Vec::new();
    for density in Density::ALL {
        let (handle, a) = window(&mut app, Sheet, density, MotionLevel::Tactile);
        let s = a.spatial();
        let line = |role: TextRole| a.text_line_height(role);
        let (caption, body, code) = (line(TextRole::Caption), line(TextRole::Body), line(TextRole::Code));
        let (label, heading, title) = (line(a.label_role()), line(TextRole::Heading), line(TextRole::Title));
        let wide = Appearance::whole_line(a.text_size(TextRole::Heading), 1.5);
        let edge = px(2.);
        let trails = [caption, caption, caption, label, body];
        let blocks: [Pixels; 5] = [
            caption + s.inset_sm() * 2.,
            code + s.inset_sm() * 2.,
            code + s.inset_md() * 2.,
            code + s.inset_lg() * 2.,
            wide + s.inset_lg() * 2.,
        ];
        let bars: [(Pixels, Pixels); 5] = [
            (s.gap_sm(), caption),
            (s.gap_md(), caption),
            (s.inset_sm(), body),
            (s.inset_sm(), body),
            (s.inset_md(), heading),
        ];
        let regions: [Pixels; 5] = [
            caption + s.inset_md() * 2.,
            label + s.inset_lg() * 2.,
            heading + px(80.),
            heading + s.section_gap() * 2.,
            title + s.section_gap() * 2.,
        ];
        let alerts: [Pixels; 5] = [
            caption + s.gap_sm() * 2.,
            label + s.gap_md() * 2.,
            body + s.inset_sm() * 2.,
            body + s.inset_md() * 2.,
            heading + s.inset_lg() * 2.,
        ];
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            window.render_frame(cx);
            for i in 0..SIZES.len() {
                let size = SIZES[i];
                let action = a.control_height(Some(size.header()));
                let mut same = |name: &str, web: Pixels| {
                    let drawn = window.find(named(name, i)).bounds().size.height;
                    check(&mut wrong, format!("{density:?} {name} {size:?}"), drawn, web);
                };
                same("trail", trails[i]);
                same("bare", blocks[i] + edge);
                // The toolbar's row and the 1px rule under it.
                same("code", blocks[i] + edge + bars[i].0 * 2. + action.max(bars[i].1) + px(1.));
                same("empty", regions[i] + edge);
                same("alert", alerts[i] + edge);
                same("failed", alerts[i] + edge + s.gap_sm() + action);
                same("nothing", regions[i] + edge);
            }
        })
        .unwrap();
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// A menu's trigger at every step, its own and its group's, beside the Button it stands with.
struct Menus(Appearance);

impl Render for Menus {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let a = &self.0;
        let place = |name: &str, i: usize| div().id(named(name, i)).test_support().flex_none();
        div().flex().items_start().children(CONTROLS.iter().enumerate().map(|(i, &step)| {
            div()
                .flex()
                .flex_col()
                .items_start()
                .flex_none()
                .w(px(120.))
                .child(place("own", i).child(DropdownMenu::new(a, named("own-menu", i), "More", Vec::<MenuAction>::new()).size(step)))
                .child(place("group", i).child(DropdownMenu::new(
                    &a.with_control_size(step),
                    named("group-menu", i),
                    "More",
                    Vec::<MenuAction>::new(),
                )))
                .child(place("button", i).child(Button::new(a, named("beside", i), "More").size(step)))
        }))
    }
}

#[test]
fn a_menus_trigger_is_the_size_of_the_button_beside_it() {
    let mut app = headless();
    let mut wrong = Vec::new();
    for density in Density::ALL {
        let (handle, _) = window(&mut app, Menus, density, MotionLevel::Tactile);
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            window.render_frame(cx);
            for (i, step) in CONTROLS.iter().enumerate() {
                let beside = window.find(named("button", i)).bounds().size;
                for name in ["own", "group"] {
                    let menu = window.find(named(name, i)).bounds().size;
                    check(&mut wrong, format!("{density:?} {name} {step:?} height"), menu.height, beside.height);
                    // Up to `sm` both names read in the caption role, inside the step's own inset.
                    if i < 4 {
                        check(&mut wrong, format!("{density:?} {name} {step:?} width"), menu.width, beside.width);
                    }
                }
            }
        })
        .unwrap();
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// A trail and a region that `on` moves on: one crumb deeper, and from loading to ready.
struct Moving {
    a: Appearance,
    on: Rc<Cell<bool>>,
}

impl Render for Moving {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let a = &self.a;
        let on = self.on.get();
        let deeper = on.then(|| BreadcrumbItem::new("line", "Line 7"));
        let rows = div().id("rows").test_support().role(Role::Group).aria_label("Rows").child("Twelve rows");
        div()
            .p(px(20.))
            .child(Breadcrumbs::new(a, "trail", "Trail", [BreadcrumbItem::new("home", "Home")].into_iter().chain(deeper)))
            .child(
                ContentState::new(a, "region", if on { ContentStateKind::Ready } else { ContentStateKind::Loading })
                    .loading(div().h(px(40.)))
                    .child(rows),
            )
    }
}

#[test]
fn a_new_crumb_and_what_a_request_brought_arrive_once() {
    let mut app = headless();
    let on = Rc::new(Cell::new(false));
    let shared = on.clone();
    let (handle, a) = window(&mut app, |a| Moving { a, on: shared }, Density::Compact, MotionLevel::Tactile);
    let top = |app: &mut gpui_kit::HeadlessAppContext, part: &str| {
        app.update_window(handle, |_, window, cx| {
            window.refresh();
            window.render_frame(cx);
            window.find_by_label(part).bounds().origin.y.as_f32()
        })
        .unwrap()
    };
    let rest = top(&mut app, "Home");
    on.set(true);
    let (_, run) = a.settle().expect("tactile settles");
    let (mut crumb, mut rows) = (0f32, 0f32);
    for _ in 0..30 {
        crumb = crumb.max(top(&mut app, "Line 7"));
        rows = rows.max(top(&mut app, "Rows"));
        assert_eq!(top(&mut app, "Home"), rest, "the crumbs already there keep still");
        app.advance_clock(run.mul_f32(0.05));
    }
    app.advance_clock(Duration::from_secs(2));
    assert_eq!(top(&mut app, "Line 7"), rest);
    let landed = top(&mut app, "Rows");
    assert!(crumb > rest + 1., "the new crumb rises into its place: {crumb} to {rest}");
    assert!(rows > landed + 1., "the content rises into its place: {rows} to {landed}");
}
