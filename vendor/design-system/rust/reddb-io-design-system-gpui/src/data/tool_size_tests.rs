//! CodeField and TerminalSession at every size, on the pixels the web's classes give
//! (`kits/data/test/tool-sizes.test.ts`), and how each answers a change.

use super::viewer_size_tests::{Draw, Sheet, Wrong, at, frame, part, rise};
use super::*;
use crate::{
    Appearance, Density, MotionLevel, TextRole,
    base::{field_text, status_size_tests::{CONTROLS, SIZES, headless, window}},
};
use gpui_kit::{
    AnyWindowHandle, App, Context, ElementId, HeadlessAppContext, InteractiveElement as _, IntoElement,
    ParentElement as _, Pixels, Render, SharedString, Styled as _, TestSupportExt as _, Window, div, px,
    test::TestQueryExt as _, test::TestWindowExt as _,
};
use std::{cell::Cell, rc::Rc, time::Duration};

fn named(name: &str, i: usize) -> SharedString {
    format!("{name}-{i}").into()
}

/// One line, two numbered lines and nine of them, at every control size.
struct Fields(Appearance);

impl Render for Fields {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let a = &self.0;
        div().flex().flex_col().children(CONTROLS.iter().enumerate().flat_map(|(i, &size)| {
            let lines = |name, rows| CodeField::new(a, named(name, i), "Script").gutter(true).rows(rows).size(size);
            let line = CodeField::new(a, named("line", i), "Query").suggestions(["host", "home", "token"]).size(size);
            [line, lines("few", 2), lines("many", 9)].map(|field| div().flex_none().w(px(400.)).child(field))
        }))
    }
}

/// Acts on the window, and draws it again once what it told its listeners has run.
fn step(app: &mut HeadlessAppContext, handle: AnyWindowHandle, act: impl FnOnce(&mut Window, &mut App)) {
    frame(app, handle, act);
    app.run_until_parked();
    frame(app, handle, |_, _| ());
}

#[test]
fn one_line_is_as_tall_as_an_input_and_numbered_lines_as_three_or_more() {
    let mut app = headless();
    let mut wrong = Wrong::default();
    for density in Density::ALL {
        let (handle, a) = window(&mut app, Fields, density, MotionLevel::Tactile);
        let s = a.spatial();
        let around = [
            s.gap_sm(), s.gap_sm(), s.gap_sm(), s.gap_md(), s.inset_sm(), s.inset_md(), s.inset_lg(), s.inset_lg(),
        ];
        frame(&mut app, handle, |window, _| {
            for (i, size) in CONTROLS.into_iter().enumerate() {
                let tall = |name: &str| window.find(ElementId::from(named(name, i))).bounds().size.height;
                let control = a.control_height(Some(size));
                wrong.check(format!("{density:?} {size:?} line"), tall("line"), control);
                let text = field_text(&a, size.into()).unwrap_or_else(|| a.text_size(a.field_role()));
                let line = Appearance::whole_line(text, 1.65);
                for (name, rows) in [("few", 2.), ("many", 9.)] {
                    // The edge stands around the lines on the web.
                    let web = (line * rows + around[i] * 2.).max(control * 3.) + px(2.);
                    wrong.check(format!("{density:?} {size:?} {name}"), tall(name), web);
                }
            }
        });
    }
    assert!(wrong.0.is_empty(), "{:#?}", wrong.0);
}

#[test]
fn a_field_takes_the_size_of_its_region_unless_it_names_one() {
    let mut app = headless();
    let mut wrong = Wrong::default();
    let draw: Draw = |a, i, size| {
        let a = &a.with_control_size(size.controls());
        div()
            .child(CodeField::new(a, named("own", i), "Query").size(crate::ControlSize::Lg))
            .child(CodeField::new(a, named("region", i), "Query"))
            .into_any_element()
    };
    let (handle, a) = window(&mut app, move |a| Sheet(a, draw), Density::Compact, MotionLevel::Tactile);
    frame(&mut app, handle, |window, _| {
        for (i, size) in SIZES.iter().enumerate() {
            let tall = |name: &str| window.find(ElementId::from(named(name, i))).bounds().size.height;
            wrong.check(format!("{size:?} region"), tall("region"), a.control_height(Some(size.controls())));
            wrong.check(format!("{size:?} own"), tall("own"), a.control_height(Some(crate::ControlSize::Lg)));
        }
    });
    assert!(wrong.0.is_empty(), "{:#?}", wrong.0);
}

#[test]
fn the_names_offered_are_as_tall_as_the_field() {
    let mut app = headless();
    let mut wrong = Wrong::default();
    for density in Density::ALL {
        let (handle, a) = window(&mut app, Fields, density, MotionLevel::Calm);
        let (caption, body) = (a.text_line_height(TextRole::Caption), a.text_line_height(TextRole::Body));
        let large = Appearance::whole_line(a.text_size(TextRole::Heading), 1.5);
        let line = [caption, caption, caption, body, body, body, large, large];
        for (i, size) in CONTROLS.into_iter().enumerate() {
            step(&mut app, handle, |window, cx| window.click(ElementId::from(named("line", i)), cx));
            step(&mut app, handle, |window, cx| window.input("{{ho", cx));
            let option = frame(&mut app, handle, |window, _| {
                assert!(window.try_find(part(named("line", i), "suggestion-token")).is_none());
                window.find(part(named("line", i), "suggestion-host")).bounds().size.height
            });
            wrong.check(format!("{density:?} {size:?} option"), option, a.control_height(Some(size)).max(line[i]));
        }
    }
    assert!(wrong.0.is_empty(), "{:#?}", wrong.0);
}

#[test]
fn the_names_offered_pop_in_once_and_narrow_in_place() {
    let mut app = headless();
    let (handle, _) = window(&mut app, Fields, Density::Compact, MotionLevel::Playful);
    let top = |app: &mut HeadlessAppContext| {
        frame(app, handle, |window, _| window.find(part(named("line", 4), "suggestions")).bounds().origin.y)
    };
    step(&mut app, handle, |window, cx| window.click(ElementId::from(named("line", 4)), cx));
    step(&mut app, handle, |window, cx| window.input("{{h", cx));
    let opening = top(&mut app);
    app.advance_clock(Duration::from_secs(2));
    let open = top(&mut app);
    assert!(open - opening > px(1.), "it comes down into place: {opening:?}, then {open:?}");
    step(&mut app, handle, |window, cx| window.input("os", cx));
    assert!((top(&mut app) - open).abs() < px(0.01), "it narrows where it is");
}

#[test]
fn a_terminal_steps_its_header_its_cells_and_the_height_it_keeps() {
    let mut app = headless();
    let mut wrong = Wrong::default();
    for density in Density::ALL {
        let draw: Draw = |a, i, size| {
            let cell = part(at(i), "cell");
            let ready = TerminalSession::new(a, at(i), "Shell", TerminalPhase::Ready, move |look, _, _| {
                div().id(cell).test_support().w(look.cell_width).h(look.line_height)
            });
            let failed = TerminalSession::new(a, named("failed", i), "Shell", TerminalPhase::Error, |_, _, _| "");
            div()
                .child(ready.rows(4.).size(size))
                .child(failed.rows(3.).size(size).on_retry(|_, _| ()))
                .into_any_element()
        };
        let (handle, a) = window(&mut app, move |a| Sheet(a, draw), density, MotionLevel::Tactile);
        let s = a.spatial();
        let (caption, code) = (a.text_line_height(TextRole::Caption), a.text_line_height(TextRole::Code));
        let large = Appearance::whole_line(a.text_size(TextRole::Heading), 1.5);
        let line = [caption, caption, caption, code, large];
        let around = [s.gap_sm(), s.gap_md(), s.inset_sm(), s.inset_md(), s.inset_md()];
        let inset = [s.gap_md(), s.inset_sm(), s.inset_md(), s.inset_lg(), s.inset_lg()];
        frame(&mut app, handle, |window, _| {
            for (i, size) in SIZES.iter().enumerate() {
                let header = window.find(part(at(i), "header")).bounds().size.height;
                wrong.check(format!("{density:?} {size:?} header"), header, line[i] + around[i] * 2. + px(1.));
                let body = window.find(part(at(i), "body")).bounds();
                let control = a.control_height(Some(size.controls()));
                wrong.check(format!("{density:?} {size:?} height"), body.size.height, control * 4.);
                let cell = window.find(part(at(i), "cell")).bounds();
                wrong.check(format!("{density:?} {size:?} inset"), cell.origin.x - body.origin.x, inset[i]);
                wrong.check(format!("{density:?} {size:?} over"), cell.origin.y - body.origin.y, inset[i]);
                wrong.check(format!("{density:?} {size:?} cell"), cell.size.height, line[i]);
                let retry = window.find(part(named("failed", i), "retry")).bounds().size.height;
                wrong.check(format!("{density:?} {size:?} retry"), retry, a.control_height(Some(size.header())));
            }
        });
    }
    assert!(wrong.0.is_empty(), "{:#?}", wrong.0);
}

/// A terminal that is ready once the flag is set.
struct Session(Appearance, Rc<Cell<bool>>);

impl Render for Session {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let phase = if self.1.get() { TerminalPhase::Ready } else { TerminalPhase::Loading };
        div().w(px(600.)).child(TerminalSession::new(&self.0, "shell", "Shell", phase, |_, _, _| "ready"))
    }
}

#[test]
fn what_became_of_a_terminal_rises_into_its_place() {
    let mut app = headless();
    let ready = Rc::new(Cell::new(false));
    let shared = ready.clone();
    let (handle, a) = window(&mut app, move |a| Session(a, shared), Density::Compact, MotionLevel::Playful);
    let risen = |app: &mut HeadlessAppContext| -> Pixels { rise(app, handle, &a, part("shell", "status")) };
    assert!(risen(&mut app) < px(0.01), "it is simply there");
    ready.set(true);
    assert!(risen(&mut app) > px(1.), "it says the terminal is ready");
}
