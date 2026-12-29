//! DeveloperPanel and DeveloperRequestInspector at every size, on the pixels the web's classes
//! give (`kits/data/test/developer-sizes.test.ts`), and what moves while they are watched.

use super::viewer_size_tests::{Draw, Sheet, Wrong, at, frame, part, rise};
use super::*;
use crate::{
    Appearance, Density, MotionLevel, TextRole,
    base::{Button, FieldSize, status_size_tests::{SIZES, headless, window}},
};
use gpui_kit::{
    AnyWindowHandle, App, Context, HeadlessAppContext, IntoElement, ParentElement as _, Pixels, Render, Styled as _,
    Window, div, px, test::TestQueryExt as _, test::TestWindowExt as _,
};
use std::{cell::Cell, rc::Rc, time::Duration};

fn request(id: &'static str, status: &'static str) -> DeveloperRequest {
    DeveloperRequest::new(id, "GET", format!("/orders/{id}"), status).duration_ms(12.).request_headers([("accept", "json")])
}

fn inspector(a: &Appearance, i: usize, size: FieldSize) -> DeveloperRequestInspector {
    DeveloperRequestInspector::new(a, at(i), vec![request("1", "200"), request("2", "503")]).size(size).on_clear(|_, _| ())
}

#[test]
fn an_inspector_steps_its_rows_and_its_detail_with_every_control_one_step_below() {
    let mut app = headless();
    let mut wrong = Wrong::default();
    for density in Density::ALL {
        let draw: Draw = |a, i, size| {
            let pin = part(at(i), "pin");
            let a = &a.with_control_size(size.header());
            let look = a.clone();
            inspector(a, i, size).request_actions(move |_| Button::new(&look, pin, "Pin")).into_any_element()
        };
        let (handle, a) = window(&mut app, move |a| Sheet(a, draw), density, MotionLevel::Tactile);
        let s = a.spatial();
        let (caption, body) = (a.text_line_height(TextRole::Caption), a.text_line_height(TextRole::Body));
        let large = Appearance::whole_line(a.text_size(TextRole::Heading), 1.5);
        let line = [caption, caption, caption, body, large];
        let inset = [s.gap_md(), s.gap_md(), s.inset_sm(), s.inset_md(), s.inset_lg()];
        // The list is measured before a row knows how many lines it takes.
        frame(&mut app, handle, |_, _| ());
        frame(&mut app, handle, |window, _| {
            for (i, size) in SIZES.iter().enumerate() {
                let bounds = |name: &'static str| window.find(part(at(i), name)).bounds();
                let control = a.control_height(Some(size.header()));
                for name in ["filter", "clear", "copy", "pin"] {
                    wrong.check(format!("{density:?} {size:?} {name}"), bounds(name).size.height, control);
                }
                let summary = control.max(line[i]) + px(1.);
                wrong.check(format!("{density:?} {size:?} summary"), bounds("summary").size.height, summary);
                // Two lines in a list this narrow, and what stands on the first is a status.
                let row = bounds("request-1");
                let above = bounds("row-status-1").size.height.max(line[i]);
                let web = (above + line[i] + px(2.) + s.gap_sm() * 2. + px(1.)).max(control);
                wrong.check(format!("{density:?} {size:?} row"), row.size.height, web);
                let (content, reading) = (bounds("content"), bounds("reading"));
                let rule = if a.quiet_defaults() { px(0.) } else { px(1.) };
                let middle = (bounds("summary").bottom() + content.top() - rule) / 2.;
                assert_eq!(bounds("copy").center().y, middle, "{density:?} {size:?}");
                wrong.check(format!("{density:?} {size:?} inset"), reading.origin.x - content.origin.x, inset[i]);
                wrong.check(format!("{density:?} {size:?} over"), reading.origin.y - content.origin.y, inset[i]);
                let bar = bounds("filter").origin.x - bounds("requests").origin.x;
                wrong.check(format!("{density:?} {size:?} bar"), bar, inset[i]);
            }
        });
    }
    assert!(wrong.0.is_empty(), "{:#?}", wrong.0);
}

#[test]
fn a_panel_steps_its_header_and_gives_every_control_in_it_one_height() {
    let mut app = headless();
    let mut wrong = Wrong::default();
    for density in Density::ALL {
        let draw: Draw = |a, i, size| {
            let panel = |name: &'static str| {
                DeveloperPanel::new(a, part(at(i), name), "Diagnostics", |_, _, _| "Output").size(size)
            };
            let contexts = [("requests", "Requests"), ("console", "Console")];
            div()
                .child(div().relative().h(px(200.)).child(panel("plain").open(true)))
                .child(div().relative().h(px(200.)).child(panel("tabs").open(true).contexts(contexts)))
                .child(div().relative().h(px(100.)).child(panel("shut").open(false)))
                .into_any_element()
        };
        let (handle, a) = window(&mut app, move |a| Sheet(a, draw), density, MotionLevel::Tactile);
        frame(&mut app, handle, |_, _| ());
        frame(&mut app, handle, |window, _| {
            for (i, size) in SIZES.iter().enumerate() {
                let bounds = |panel: &'static str, name: &'static str| window.find((part(at(i), panel), name)).bounds();
                let (header, control) = (a.control_height(Some(size.controls())), a.control_height(Some(size.header())));
                for panel in ["plain", "tabs"] {
                    let bar = bounds(panel, "header");
                    wrong.check(format!("{density:?} {size:?} {panel} header"), bar.size.height, header);
                    for name in ["title", "maximize", "close"] {
                        let part = bounds(panel, name);
                        wrong.check(format!("{density:?} {size:?} {panel} {name}"), part.size.height, control);
                        // One line through the middle of the header, over its edge, to the whole pixel.
                        let (middle, web) = (part.center().y, bar.origin.y + (header - px(1.)) / 2.);
                        if (middle - web).abs() > px(0.51) {
                            wrong.0.push(format!("{density:?} {size:?} {panel} {name}: middle at {middle:?}, not {web:?}"));
                        }
                    }
                    for name in ["maximize", "close"] {
                        wrong.check(format!("{density:?} {size:?} {panel} {name} width"), bounds(panel, name).size.width, control);
                    }
                }
                wrong.check(format!("{density:?} {size:?} bar"), bounds("shut", "open").size.height, control);
                // The name stands where it was in the bar that opens the panel.
                let (open, shut) = (bounds("plain", "title").origin.x, bounds("shut", "open").origin.x);
                wrong.check(format!("{density:?} {size:?} name"), open, shut);
            }
        });
    }
    assert!(wrong.0.is_empty(), "{:#?}", wrong.0);
}

/// Requests while one more is made, or while one gets its answer.
struct Watched {
    a: Appearance,
    more: Rc<Cell<bool>>,
    answered: Rc<Cell<bool>>,
}

impl Render for Watched {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let mut requests = vec![request("1", "200"), request("2", if self.answered.get() { "503" } else { "pending" })];
        if self.more.get() {
            requests.push(request("3", "200"));
        }
        div().w(px(1100.)).child(DeveloperRequestInspector::new(&self.a, "requests", requests))
    }
}

/// Does `change` to an inspector at rest, and says how far one part of it rises.
fn watched(change: impl FnOnce(&mut Window, &mut App, &Cell<bool>, &Cell<bool>), name: &'static str) -> Pixels {
    let mut app = headless();
    let (more, answered) = (Rc::new(Cell::new(false)), Rc::new(Cell::new(false)));
    let shared = (more.clone(), answered.clone());
    let view = move |a| Watched { a, more: shared.0, answered: shared.1 };
    let (handle, a) = window(&mut app, view, Density::Compact, MotionLevel::Playful);
    frame(&mut app, handle, |_, _| ());
    app.advance_clock(Duration::from_secs(2));
    frame(&mut app, handle, |window, cx| change(window, cx, &more, &answered));
    rise(&mut app, handle, &a, part("requests", name))
}

#[test]
fn a_request_an_answer_and_the_request_shown_rise_into_place_once() {
    let still = |_: &mut Window, _: &mut App, _: &Cell<bool>, _: &Cell<bool>| ();
    let more = |_: &mut Window, _: &mut App, more: &Cell<bool>, _: &Cell<bool>| more.set(true);
    let answer = |_: &mut Window, _: &mut App, _: &Cell<bool>, answered: &Cell<bool>| answered.set(true);
    let choose = |window: &mut Window, cx: &mut App, _: &Cell<bool>, _: &Cell<bool>| {
        window.click(part("requests", "request-1"), cx)
    };
    for name in ["request-2", "row-status-2", "summary", "reading"] {
        assert!(watched(still, name) < px(0.01), "{name} is simply there");
    }
    assert!(watched(more, "request-3") > px(1.), "a request that is made");
    for name in ["row-status-2", "summary-status-2"] {
        assert!(watched(answer, name) > px(1.), "{name} says how it ended");
    }
    for name in ["request-2", "summary", "reading"] {
        assert!(watched(answer, name) < px(0.01), "{name} was there before the answer");
    }
    for name in ["summary", "reading"] {
        assert!(watched(choose, name) > px(1.), "{name} turns to another request");
    }
}

/// A panel in a box of its own, closed until the flag is set.
struct Dock(Appearance, Rc<Cell<bool>>);

impl Render for Dock {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let panel = DeveloperPanel::new(&self.0, "panel", "Diagnostics", |_, _, _| "Output").open(self.1.get());
        div().relative().w(px(800.)).h(px(600.)).child(panel)
    }
}

/// Where the header stands in the frame after the panel opens, and once it is at rest.
fn opened(motion: MotionLevel, first: bool) -> (Pixels, Pixels) {
    let mut app = headless();
    let open = Rc::new(Cell::new(first));
    let shared = open.clone();
    let (handle, _) = window(&mut app, move |a| Dock(a, shared), Density::Compact, motion);
    frame(&mut app, handle, |_, _| ());
    open.set(true);
    let top = |app: &mut HeadlessAppContext, handle: AnyWindowHandle| {
        frame(app, handle, |window, _| window.find(part("panel", "header")).bounds().origin.y)
    };
    let opening = top(&mut app, handle);
    app.advance_clock(Duration::from_secs(4));
    (opening, top(&mut app, handle))
}

#[test]
fn a_panel_rises_out_of_its_bar_and_is_simply_there_when_it_was_open() {
    let (opening, rest) = opened(MotionLevel::Playful, false);
    assert!(opening - rest > px(300.), "its header starts where the bar was: {opening:?}, then {rest:?}");
    assert!(opening < px(600.), "the header is in sight from the first frame");
    for (motion, first) in [(MotionLevel::Playful, true), (MotionLevel::Calm, false)] {
        let (opening, rest) = opened(motion, first);
        assert!((opening - rest).abs() < px(0.01), "{motion:?}: {opening:?}, then {rest:?}");
    }
}
