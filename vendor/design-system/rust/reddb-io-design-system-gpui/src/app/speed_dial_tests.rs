//! SpeedDial at every size, on the heights the web's classes give (`kits/app/test/speed-dial.test.ts`),
//! and what choosing an action does.

use super::{SpeedDial, SpeedDialAction};
use crate::{
    Appearance, Density, MotionLevel,
    base::status_size_tests::{SIZES, headless, window},
};
use gpui_kit::{
    AnyWindowHandle, App, Context, ElementId, HeadlessAppContext, IntoElement, ParentElement as _, Render, SharedString,
    Styled as _, Window, div, px, test::TestWindowExt as _,
};
use std::{cell::RefCell, rc::Rc};

/// A dial of each size, low enough on the window for its actions to open above it.
struct Dials {
    a: Appearance,
    heard: Rc<RefCell<Vec<String>>>,
}

impl Render for Dials {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let dials = SIZES.into_iter().enumerate().map(|(i, size)| {
            let (chose, went, opened) = (self.heard.clone(), self.heard.clone(), self.heard.clone());
            SpeedDial::new(&self.a, dial(i), "Create", "Create actions")
                .actions([
                    SpeedDialAction::new("note", "New note").on_select(move |_, _| chose.borrow_mut().push("note".into())),
                    SpeedDialAction::new("upload", "Upload").href("/upload"),
                ])
                .size(size)
                .on_open_change(move |open, _, _| opened.borrow_mut().push(if *open { "open" } else { "closed" }.into()))
                .on_open(move |href, _, _| went.borrow_mut().push(href.into()))
        });
        div().size_full().pt(px(800.)).px(px(20.)).flex().items_start().gap(px(20.)).children(dials)
    }
}

fn dial(step: usize) -> SharedString {
    format!("dial-{step}").into()
}

fn part(step: usize, name: &'static str) -> ElementId {
    ElementId::from((ElementId::from(dial(step)), name))
}

/// Draws until the panel has found its place, then does `act`.
fn step<T>(app: &mut HeadlessAppContext, handle: AnyWindowHandle, act: impl FnOnce(&mut Window, &mut App) -> T) -> T {
    let draw = |app: &mut HeadlessAppContext| {
        app.update_window(handle, |_, window, cx| {
            for _ in 0..3 {
                window.refresh();
                window.render_frame(cx);
            }
        })
        .unwrap();
        app.run_until_parked();
    };
    draw(app);
    let done = app.update_window(handle, |_, window, cx| act(window, cx)).unwrap();
    app.run_until_parked();
    draw(app);
    done
}

#[test]
fn a_dial_steps_its_trigger_and_its_actions_at_every_density() {
    let mut app = headless();
    for density in Density::ALL {
        let heard = Rc::new(RefCell::new(Vec::new()));
        let told = heard.clone();
        let (handle, a) = window(&mut app, move |a| Dials { a, heard: told }, density, MotionLevel::Calm);
        let s = a.spatial();
        let heights =
            [s.control_height_xs(), s.control_height_sm(), s.control_height_md(), s.control_height_lg(), s.control_height_xl()];
        for (i, height) in heights.into_iter().enumerate() {
            step(&mut app, handle, |window, cx| window.click(part(i, "trigger"), cx));
            step(&mut app, handle, |window, _| {
                let trigger = window.find(part(i, "trigger")).bounds();
                let (note, upload) = (window.find(part(i, "note")).bounds(), window.find(part(i, "upload")).bounds());
                assert_eq!(trigger.size.height, height, "{density:?}: the trigger, step {i}");
                assert_eq!(note.size.height, height, "{density:?}: an action, step {i}");
                // The panel is as wide as its longest action, and every action fills it.
                let panel = window.find(part(i, "panel")).bounds();
                assert_eq!(note.size.width, upload.size.width, "{density:?}: one width, step {i}");
                assert!(panel.size.width < px(180.), "{density:?}: {:?} around two short words, step {i}", panel.size.width);
                assert!(note.origin.y < upload.origin.y && upload.origin.y < trigger.origin.y, "{density:?}: above, step {i}");
            });
            // The first action has the focus, and choosing it closes the dial.
            step(&mut app, handle, |window, cx| window.press("enter", cx));
            assert_eq!(heard.take(), ["open", "closed", "note"], "{density:?}: step {i}");
            step(&mut app, handle, |window, _| assert!(window.try_find(part(i, "note")).is_none(), "{density:?}: step {i}"));
        }
        // A destination goes where the application sends it.
        step(&mut app, handle, |window, cx| window.click(part(2, "trigger"), cx));
        step(&mut app, handle, |window, cx| window.click(part(2, "upload"), cx));
        assert_eq!(heard.take(), ["open", "closed", "/upload"], "{density:?}");
    }
}

#[test]
fn the_actions_come_in_one_after_another_the_nearest_first() {
    let mut app = headless();
    let heard = Rc::new(RefCell::new(Vec::new()));
    let (handle, _) = window(&mut app, move |a| Dials { a, heard }, Density::Comfortable, MotionLevel::Playful);
    step(&mut app, handle, |window, cx| window.click(part(2, "trigger"), cx));
    let resting = |app: &mut HeadlessAppContext| {
        step(app, handle, |window, _| {
            let y = |name| window.find(part(2, name)).bounds().origin.y;
            (y("note"), y("upload"))
        })
    };
    let first = resting(&mut app);
    app.advance_clock(std::time::Duration::from_secs(3));
    let last = resting(&mut app);
    assert!(first.0 > last.0, "the far action still waits below its place: {first:?} then {last:?}");
}
