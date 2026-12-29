//! Navbar, WindowControls and ExpandableToolbar at every size, on the pixels the web's classes
//! give (`kits/base/test/bar-sizes.test.ts`), what a bar gives to what stands in it, and how it
//! answers a change.

use super::reading_size_tests::check;
use super::status_size_tests::{CONTROLS, SIZES, headless, window};
use super::*;
use crate::{Appearance, ControlSize, Density, MotionLevel};
use gpui_kit::{
    AnyWindowHandle, App, Context, ElementId, HeadlessAppContext, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, SharedString, Styled as _, TestSupportExt as _, Window, component::Icon, div, px,
    test::TestQueryExt as _, test::TestWindowExt as _,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};

const PLACES: [&str; 2] = ["Nodes", "Queries"];

fn part(id: impl Into<ElementId>, name: &'static str) -> ElementId {
    (id.into(), name).into()
}

fn glyph(name: &'static str) -> Icon {
    Icon::default().path(name)
}

/// Two destinations, the person at `current`. A visit adds its place to `went`.
fn places(a: &Appearance, bar: &'static str, current: usize, went: &Rc<RefCell<Vec<String>>>) -> Vec<Link> {
    let place = |(index, name): (usize, &&'static str)| {
        let went = went.clone();
        Link::new(a, part(bar, *name), *name, *name, move |href, _, _, _| went.borrow_mut().push(href.into()))
            .current(index == current)
    };
    PLACES.iter().enumerate().map(place).collect()
}

/// One size of every bar: whole, with the Logo, folded and open, and window buttons on their own.
struct Sheet {
    a: Appearance,
    size: FieldSize,
}

impl Render for Sheet {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (a, size) = (&self.a, self.size);
        let went = Rc::default();
        let bar = Navbar::new(a, "whole", "Whole").size(size);
        let controls = bar.controls();
        div()
            .flex()
            .flex_col()
            .child(
                bar.links(places(a, "whole", 0, &went))
                    .actions(Button::new(&controls, "action", "Save"))
                    .window_controls(WindowControls::new(a, "window")),
            )
            .child(Navbar::new(a, "marked", "Marked").logo(true).size(size))
            .child(Navbar::new(a, "named", "Named").logo(true).product("Red Request").size(size))
            .child(
                Navbar::new(a, "folded", "Folded")
                    .collapse(NavbarCollapse::Collapsed)
                    .open(true)
                    .links(places(a, "folded", 0, &went))
                    .size(size),
            )
            .child(div().flex().child(WindowControls::new(a, "own").size(size)))
    }
}

#[test]
fn a_bar_is_as_tall_as_on_the_web_at_every_density() {
    let mut app = headless();
    let mut wrong = Vec::new();
    let steps = [ControlSize::Sm, ControlSize::Md, ControlSize::Lg, ControlSize::Xl, ControlSize::TwoXl];
    // The Mark and the symbol a product name stands beside, as the web's `NAVBAR_SYMBOLS`.
    let marks = [(16., 16.), (18., 16.), (20., 16.), (24., 20.), (28., 24.)];
    for density in Density::ALL {
        for (i, &field) in SIZES.iter().enumerate() {
            let (handle, a) = window(&mut app, move |a| Sheet { a, size: field }, density, MotionLevel::Calm);
            let bar = a.control_height(Some(steps[i]));
            let control = a.control_height(Some(field.controls()));
            app.update_window(handle, |_, window, cx| {
                window.render_frame(cx);
                window.render_frame(cx);
                let mut same = |id: ElementId, web: gpui_kit::Pixels| {
                    let drawn = window.find(id.clone()).bounds().size.height;
                    check(&mut wrong, format!("{density:?} {field:?} {id:?}"), drawn, web);
                };
                // The rule under the bar takes 1px.
                same("whole".into(), bar + px(1.));
                same("marked".into(), bar.max(px(marks[i].0 * 1.5)) + px(1.));
                same("named".into(), bar.max(px(marks[i].1 * 1.5)) + px(1.));
                same(part("whole", "Nodes"), bar);
                same("action".into(), control);
                same("window".into(), bar);
                same(part("window", "reddb/icons/x.svg"), bar);
                same(part("folded", "menu"), control);
                same(part("folded", "Nodes"), control);
                same("own".into(), control);
                for buttons in ["window", "own"] {
                    let wide = window.find(part(buttons, "reddb/icons/x.svg")).bounds().size.width;
                    check(&mut wrong, format!("{density:?} {field:?} {buttons} width"), wide, bar);
                }
            })
            .unwrap();
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// An ExpandableToolbar at every step, its own and its group's.
struct Toolbars(Appearance);

impl Render for Toolbars {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let commands = || {
            ["copy", "show"]
                .map(|id| ToolbarAction::new(id, id, glyph("reddb/icons/plus.svg"), |_, _, _| {}))
                .into_iter()
                .collect::<Vec<_>>()
        };
        div().flex().flex_col().children(CONTROLS.iter().enumerate().map(|(i, &step)| {
            let id = |name: &str| SharedString::from(format!("{name}-{i}"));
            div()
                .flex()
                .child(ExpandableToolbar::new(&self.0, id("own"), "View", commands()).visible_actions(1).size(step))
                .child(
                    ExpandableToolbar::new(&self.0.with_control_size(step), id("group"), "View", commands())
                        .visible_actions(1),
                )
        }))
    }
}

#[test]
fn a_toolbars_commands_step_together_and_never_under_the_target_floor() {
    let mut app = headless();
    let mut wrong = Vec::new();
    for density in Density::ALL {
        let (handle, a) = window(&mut app, Toolbars, density, MotionLevel::Calm);
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            window.render_frame(cx);
            for (i, &step) in CONTROLS.iter().enumerate() {
                let side = a.control_height(Some(step)).max(a.spatial().target_min());
                for name in ["own", "group"] {
                    for button in ["copy", "trigger"] {
                        let id = part(SharedString::from(format!("{name}-{i}")), button);
                        let drawn = window.find(id).bounds().size;
                        check(&mut wrong, format!("{density:?} {name} {step:?} {button}"), drawn, gpui_kit::size(side, side));
                    }
                }
            }
        })
        .unwrap();
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// A bar that folds under 768px of its own width, and what it told its application.
struct Folding {
    a: Appearance,
    wide: Rc<Cell<f32>>,
    said: Rc<RefCell<Vec<bool>>>,
    went: Rc<RefCell<Vec<String>>>,
}

impl Render for Folding {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let said = self.said.clone();
        div().w(px(self.wide.get())).child(
            Navbar::new(&self.a, "bar", "Product")
                .collapse(NavbarCollapse::Responsive)
                .menu_label("Navegação")
                .links(places(&self.a, "bar", 0, &self.went))
                .on_open_change(move |open, _, _| said.borrow_mut().push(open)),
        )
    }
}

/// One gesture, then the frames that show what came of it.
fn step<R>(
    app: &mut HeadlessAppContext,
    handle: AnyWindowHandle,
    gesture: impl FnOnce(&mut Window, &mut App),
    look: impl FnOnce(&mut Window) -> R,
) -> R {
    app.update_window(handle, |_, window, cx| gesture(window, cx)).unwrap();
    for _ in 0..2 {
        app.update_window(handle, |_, window, cx| {
            window.refresh();
            window.render_frame(cx);
        })
        .unwrap();
    }
    app.update_window(handle, |_, window, _| look(window)).unwrap()
}

#[test]
fn a_narrow_bar_folds_its_places_behind_a_menu_button() {
    let mut app = headless();
    let (wide, said, went) = (Rc::new(Cell::new(900.)), Rc::new(RefCell::new(Vec::new())), Rc::new(RefCell::new(Vec::new())));
    let view = {
        let (wide, said, went) = (wide.clone(), said.clone(), went.clone());
        move |a| Folding { a, wide, said, went }
    };
    let (handle, _) = window(&mut app, view, Density::Compact, MotionLevel::Calm);
    let shown = |window: &mut Window| {
        ["menu", "panel", "Queries"].map(|name| window.try_find(part("bar", name)).is_some())
    };
    assert_eq!(step(&mut app, handle, |_, _| {}, shown), [false, false, true], "the whole bar");
    wide.set(400.);
    assert_eq!(step(&mut app, handle, |window, _| window.refresh(), shown), [true, false, false], "folded");
    assert_eq!(step(&mut app, handle, |window, cx| window.click(part("bar", "menu"), cx), shown), [true, true, true]);
    assert_eq!(*said.borrow(), [true]);
    // Escape closes it and leaves the focus on its button, so Enter opens it again.
    let closed = step(&mut app, handle, |window, cx| window.press("escape", cx), |window| {
        (shown(window), window.find(part("bar", "menu")).focused())
    });
    assert_eq!(closed, ([true, false, false], Some(true)));
    assert_eq!(step(&mut app, handle, |window, cx| window.press("enter", cx), shown), [true, true, true]);
    // A place chosen in the menu closes it.
    assert_eq!(step(&mut app, handle, |window, cx| window.click(part("bar", "Queries"), cx), shown), [true, false, false]);
    assert_eq!(*went.borrow(), ["Queries"]);
    assert_eq!(*said.borrow(), [true, false, true, false]);
    wide.set(900.);
    assert_eq!(step(&mut app, handle, |window, _| window.refresh(), shown), [false, false, true], "the whole bar again");
}

/// A title bar whose place and whose window change under it.
struct Moving {
    a: Appearance,
    at: Rc<Cell<usize>>,
}

impl Render for Moving {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let at = self.at.get();
        let buttons = WindowControls::new(&self.a, "window")
            .label("Janela")
            .minimize_label("Minimizar")
            .maximize_label("Maximizar")
            .restore_label("Restaurar")
            .close_label("Fechar")
            .maximized(at == 1);
        Navbar::new(&self.a, "bar", "Product").links(places(&self.a, "bar", at, &Rc::default())).window_controls(buttons)
    }
}

/// The left and right ends of the line under the current place, in window pixels.
fn underline(app: &mut HeadlessAppContext, handle: AnyWindowHandle, a: &Appearance) -> (f32, f32) {
    let ink = a.palette().ink.gpui();
    app.update_window(handle, |_, window, cx| {
        window.refresh();
        window.render_frame(cx);
        let scale = window.scale_factor();
        let line = window
            .painted_quads()
            .iter()
            .find(|quad| quad.bounds.size.height.as_f32() == 2. * scale && quad.background.as_solid() == Some(ink))
            .expect("the line under the current place")
            .bounds;
        let left = line.origin.x.as_f32() / scale;
        (left, left + line.size.width.as_f32() / scale)
    })
    .unwrap()
}

#[test]
fn the_line_under_the_current_place_slides_to_the_next_one() {
    let mut app = headless();
    let at = Rc::new(Cell::new(0));
    let shared = at.clone();
    let (handle, a) = window(&mut app, |a| Moving { a, at: shared }, Density::Compact, MotionLevel::Tactile);
    let ends = |app: &mut HeadlessAppContext, name: &'static str| {
        step(app, handle, |_, _| {}, |window| {
            let place = window.find(part("bar", name)).bounds();
            (place.origin.x.as_f32(), (place.origin.x + place.size.width).as_f32())
        })
    };
    let (from, to) = (ends(&mut app, "Nodes"), ends(&mut app, "Queries"));
    let close = |drawn: (f32, f32), place: (f32, f32)| (drawn.0 - place.0).abs() <= 1. && (drawn.1 - place.1).abs() <= 1.;
    let line = underline(&mut app, handle, &a);
    assert!(close(line, from), "it starts where the person is: {line:?}, {from:?}");
    at.set(1);
    let (_, run) = a.settle().expect("tactile settles");
    let mut between = 0;
    for _ in 0..20 {
        let (left, _) = underline(&mut app, handle, &a);
        between += usize::from(left > from.0 + 1. && left < to.0 - 1.);
        app.advance_clock(run.mul_f32(0.05));
    }
    assert!(between > 1, "it is seen on its way: {between}");
    app.advance_clock(Duration::from_secs(2));
    let line = underline(&mut app, handle, &a);
    assert!(close(line, to), "it lands under the next place: {line:?}, {to:?}");
}

#[test]
fn the_window_buttons_say_what_the_application_calls_them() {
    let mut app = headless();
    let at = Rc::new(Cell::new(0));
    let shared = at.clone();
    let (handle, _) = window(&mut app, |a| Moving { a, at: shared }, Density::Compact, MotionLevel::Tactile);
    let names = |window: &mut Window| {
        for name in ["Janela", "Minimizar", "Fechar"] {
            window.find_by_label(name);
        }
    };
    step(&mut app, handle, |_, _| {}, |window| {
        names(window);
        window.find_by_label("Maximizar");
    });
    at.set(1);
    step(&mut app, handle, |window, _| window.refresh(), |window| {
        names(window);
        window.find_by_label("Restaurar");
    });
}

/// A toolbar that says when its other commands are shown.
struct Revealing {
    a: Appearance,
    said: Rc<RefCell<Vec<bool>>>,
}

impl Render for Revealing {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let said = self.said.clone();
        let command = ToolbarAction::new("copy", "Copy", glyph("reddb/icons/plus.svg"), |_, _, _| {});
        // Off the corner, where the pointer rests before the first gesture.
        div()
            .p(px(60.))
            .child(
                ExpandableToolbar::new(&self.a, "tools", "View", vec![command])
                    .direction(ToolbarDirection::Right)
                    .on_open_change(move |open, _, _| said.borrow_mut().push(open)),
            )
            .child(div().id("away").test_support().mt(px(200.)).size(px(40.)))
    }
}

#[test]
fn a_toolbar_reports_its_commands_shown_and_hidden_once_each() {
    let mut app = headless();
    let said = Rc::new(RefCell::new(Vec::new()));
    let shared = said.clone();
    let (handle, _) = window(&mut app, |a| Revealing { a, said: shared }, Density::Compact, MotionLevel::Calm);
    let there = |window: &mut Window| window.try_find(part("tools", "copy")).is_some();
    assert!(!step(&mut app, handle, |_, _| {}, there));
    assert!(said.borrow().is_empty(), "nothing to say at first");
    assert!(step(&mut app, handle, |window, cx| window.hover(part("tools", "trigger"), cx), there));
    assert_eq!(*said.borrow(), [true]);
    // Pinned while they are shown, they stay once the pointer leaves: nothing changed.
    step(&mut app, handle, |window, cx| window.click(part("tools", "trigger"), cx), there);
    assert!(step(&mut app, handle, |window, cx| window.hover("away", cx), there));
    assert_eq!(*said.borrow(), [true]);
    assert!(!step(&mut app, handle, |window, cx| window.click(part("tools", "trigger"), cx), there));
    assert_eq!(*said.borrow(), [true, false]);
}
