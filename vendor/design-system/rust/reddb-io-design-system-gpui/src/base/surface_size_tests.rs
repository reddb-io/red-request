//! Dialog, AlertDialog, Drawer, Popover, LinkPreview, Tooltip and Form at every size, on the
//! pixels the web's classes give (`kits/base/test/surface-sizes.test.ts`), and how what is open
//! answers a change.

use super::reading_size_tests::check;
use super::status_size_tests::{SIZES, headless, window};
use super::*;
use crate::{Appearance, ControlSize, Density, MotionLevel, TextRole};
use gpui_kit::{
    AnyWindowHandle, App, Bounds, ClickEvent, Context, ElementId, FocusHandle, HeadlessAppContext,
    InteractiveElement as _, IntoElement, ParentElement as _, Pixels, Render, SharedString, Styled as _,
    TestSupportExt as _, Window, div, px, test::TestWindowExt as _,
};
use std::{cell::Cell, rc::Rc, time::Duration};

fn named(name: &str, i: usize) -> ElementId {
    ElementId::from(SharedString::from(format!("{name}-{i}")))
}

/// A part of a component, by the name its own controls and panels carry.
fn part(id: impl Into<ElementId>, name: &'static str) -> ElementId {
    ElementId::from((id.into(), name))
}

/// Draws the window until what opens in it is placed.
fn drawn(app: &mut HeadlessAppContext, handle: AnyWindowHandle) {
    app.update_window(handle, |_, window, cx| {
        for _ in 0..3 {
            window.render_frame(cx);
        }
    })
    .unwrap();
}

/// Where a part is drawn, if it is.
fn at(app: &mut HeadlessAppContext, handle: AnyWindowHandle, id: ElementId) -> Option<Bounds<Pixels>> {
    app.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        window.try_find(id).map(|part| part.bounds())
    })
    .unwrap()
}

#[derive(Clone, Copy, Debug)]
enum Kind {
    Dialog,
    Alert,
    Side,
    Sheet,
}

/// One open modal, at a size or at the one it has by default.
struct Modal(Appearance, Kind, Option<FieldSize>);

impl Render for Modal {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (a, kind, size) = (&self.0, self.1, self.2);
        let dialog = || {
            let dialog = Dialog::new(a, "modal", "Region").open(true);
            match size {
                Some(size) => dialog.size(size),
                None => dialog,
            }
        };
        a.canvas().size_full().child(match kind {
            Kind::Dialog => dialog().into_any_element(),
            Kind::Alert => {
                let alert = AlertDialog::new(a, "modal", "Remove region?", "").confirm_label("Remove").open(true);
                match size {
                    Some(size) => alert.size(size).into_any_element(),
                    None => alert.into_any_element(),
                }
            }
            Kind::Side => Drawer::new(dialog(), DrawerSide::Right).into_any_element(),
            Kind::Sheet => Drawer::new(dialog(), DrawerSide::Bottom).into_any_element(),
        })
    }
}

#[test]
fn a_modal_takes_the_webs_measure_at_every_size() {
    let mut app = headless();
    let mut wrong = Vec::new();
    // The window is 1200px wide: only a Dialog's `Xl`, 1280px, runs out of room.
    let measures = [
        (Kind::Dialog, [320., 384., 512., 672., 1280.]),
        (Kind::Alert, [320., 384., 448., 512., 672.]),
        (Kind::Side, [320., 384., 448., 672., 896.]),
        (Kind::Sheet, [1200.; 5]),
    ];
    for (kind, widths) in measures {
        for (size, web) in SIZES.into_iter().map(Some).zip(widths).chain([(None, widths[2])]) {
            let (handle, a) = window(&mut app, move |a| Modal(a, kind, size), Density::Compact, MotionLevel::Calm);
            drawn(&mut app, handle);
            let room = match kind {
                Kind::Dialog | Kind::Alert => px(1200.) - a.spatial().layout_gap_sm() * 2.,
                Kind::Side | Kind::Sheet => px(1200.),
            };
            let panel = at(&mut app, handle, part("modal", "panel")).expect("an open modal draws its panel");
            check(&mut wrong, format!("{kind:?} {size:?}"), panel.size.width, px(web).min(room));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// One open Popover, at the size `at` points to.
struct Panels {
    a: Appearance,
    at: Rc<Cell<usize>>,
}

impl Render for Panels {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let i = self.at.get();
        self.a.canvas().size_full().pt(px(400.)).pl(px(400.)).child(
            Popover::new(&self.a, named("options", i), "Options", "Options")
                .content_size(SIZES[i])
                .open(true)
                .content(|_, _, _| div().id("inside").test_support().w_full().h(px(10.))),
        )
    }
}

/// The width and the inset of an anchored panel at each size.
fn panels(a: &Appearance) -> [(Pixels, Pixels); 5] {
    let s = a.spatial();
    [
        (px(192.), s.inset_sm()),
        (px(256.), s.inset_sm()),
        (px(320.), s.inset_md()),
        (px(384.), s.inset_lg()),
        (px(512.), s.inset_lg()),
    ]
}

#[test]
fn a_popover_steps_its_width_and_inset_at_every_density() {
    let mut app = headless();
    let mut wrong = Vec::new();
    for density in Density::ALL {
        let shown = Rc::new(Cell::new(0));
        let shared = shown.clone();
        let (handle, a) = window(&mut app, |a| Panels { a, at: shared }, density, MotionLevel::Calm);
        for (i, (width, inset)) in panels(&a).into_iter().enumerate() {
            shown.set(i);
            drawn(&mut app, handle);
            let panel = at(&mut app, handle, part(named("options", i), "panel")).expect("an open popover draws its panel");
            let inside = at(&mut app, handle, "inside".into()).expect("and what it holds");
            check(&mut wrong, format!("{density:?} {:?} width", SIZES[i]), panel.size.width, width);
            // Inside the 1px overlay edge, as on the web.
            check(&mut wrong, format!("{density:?} {:?} inset", SIZES[i]), inside.left() - panel.left(), inset + px(1.));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

struct Previews(Appearance, FieldSize);

impl Render for Previews {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (a, size) = (&self.0, self.1);
        let guide = Link::new(a, "guide", "Guide", "app://guide", |_, _, _, _| {});
        let words = div().id("inside").test_support().w_full().h(px(10.));
        a.canvas().size_full().pt(px(400.)).pl(px(400.)).flex().items_start().child(
            LinkPreview::new("preview", guide, "Guide preview", words)
                .size(size)
                .delays(Duration::from_millis(100), Duration::from_millis(70)),
        )
    }
}

#[test]
fn a_link_preview_takes_a_popovers_sizes() {
    let mut app = headless();
    let mut wrong = Vec::new();
    for (i, size) in SIZES.into_iter().enumerate() {
        let (handle, a) = window(&mut app, move |a| Previews(a, size), Density::Compact, MotionLevel::Calm);
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            window.hover("guide", cx);
            window.render_frame(cx);
        })
        .unwrap();
        app.advance_clock(Duration::from_millis(200));
        app.run_until_parked();
        drawn(&mut app, handle);
        let panel = at(&mut app, handle, part("preview", "panel")).expect("the preview opens under the pointer");
        let inside = at(&mut app, handle, "inside".into()).expect("and draws what it holds");
        let (width, inset) = panels(&a)[i];
        check(&mut wrong, format!("{size:?} width"), panel.size.width, width);
        check(&mut wrong, format!("{size:?} inset"), inside.left() - panel.left(), inset + px(1.));
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

struct Hints(Appearance);

impl Render for Hints {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let a = &self.0;
        a.canvas().size_full().p(px(200.)).flex().items_start().gap(px(40.)).children(SIZES.iter().enumerate().map(
            |(i, &size)| {
                Tooltip::new(a, named("tip", i), "Help", "Explanation")
                    .size(size)
                    .child(Button::new(a, named("help", i), "Help"))
            },
        ))
    }
}

#[test]
fn a_hint_is_as_tall_as_on_the_web_at_every_density() {
    let mut app = headless();
    let mut wrong = Vec::new();
    let bands = [ControlSize::TwoXs, ControlSize::Xs, ControlSize::Sm, ControlSize::Md, ControlSize::Lg];
    for density in Density::ALL {
        let (handle, a) = window(&mut app, Hints, density, MotionLevel::Calm);
        let roles = [TextRole::Caption, TextRole::Caption, TextRole::Caption, a.label_role(), TextRole::Body];
        for i in 0..SIZES.len() {
            app.update_window(handle, |_, window, cx| {
                window.render_frame(cx);
                window.hover(named("help", i), cx);
            })
            .unwrap();
            app.run_until_parked();
            drawn(&mut app, handle);
            let hint = at(&mut app, handle, part(named("tip", i), "hint")).expect("the hint shows on hover");
            // One line inside the 1px edge, on a control's height.
            let line = a.text_line_height(roles[i]) + px(2.);
            let band = a.control_height(Some(bands[i])).max(line);
            check(&mut wrong, format!("{density:?} {:?}", SIZES[i]), hint.size.height, band);
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

struct Forms(Appearance);

impl Render for Forms {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let row = |name: &str, i: usize| div().id(named(name, i)).test_support().h(px(10.));
        div().children(SIZES.iter().enumerate().map(|(i, &size)| {
            div().w(px(700.)).child(
                Form::new(&self.0)
                    .id(named("form", i))
                    .size(size)
                    .edit_mode(FormEditMode::Form)
                    .editing(true)
                    .child(row("one", i))
                    .child(row("two", i))
                    .fields(|a| {
                        div().flex().items_start().child(
                            div().id(named("place", i)).test_support().flex_none().child(Button::new(
                                a,
                                named("inside", i),
                                "Check",
                            )),
                        )
                    }),
            )
        }))
    }
}

#[test]
fn a_forms_rows_bar_and_controls_step_together_at_every_density() {
    let mut app = headless();
    let mut wrong = Vec::new();
    for density in Density::ALL {
        let (handle, a) = window(&mut app, Forms, density, MotionLevel::Tactile);
        drawn(&mut app, handle);
        let s = a.spatial();
        let gaps = [s.gap_lg(), s.layout_gap_sm(), s.layout_gap_md(), s.layout_gap_lg(), s.layout_gap_lg()];
        let blocks = [s.gap_md(), s.gap_md(), s.inset_sm(), s.inset_md(), s.inset_md()];
        for (i, size) in SIZES.into_iter().enumerate() {
            let mut find = |id: ElementId| at(&mut app, handle, id).expect("every part draws");
            let (one, two) = (find(named("one", i)), find(named("two", i)));
            let (inside, bar) = (find(named("place", i)), find(part(named("form", i), "bar")));
            let control = a.control_height(Some(size.controls()));
            let mut same = |name: &str, drawn: Pixels, web: Pixels| {
                check(&mut wrong, format!("{density:?} {size:?} {name}"), drawn, web);
            };
            same("rows", two.top() - one.bottom(), gaps[i]);
            same("control", inside.size.height, control);
            same("bar gap", bar.top() - inside.bottom(), gaps[i]);
            same("bar", bar.size.height, control + blocks[i] * 2. + px(2.));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn a_form_words_its_edit_as_the_web_does() {
    let words = [0, 1, 3].map(super::form::edit_status);
    assert_eq!(words, ["Editing form · Esc to cancel", "1 unsaved change", "3 unsaved changes"].map(SharedString::from));
}

/// How far `inner` strays from its place in `outer`, up (negative) and down, over a second.
fn stray(app: &mut HeadlessAppContext, handle: AnyWindowHandle, outer: ElementId, inner: ElementId) -> (f32, f32) {
    let place = |app: &mut HeadlessAppContext| {
        let outer = at(app, handle, outer.clone()).expect("the surface draws").top();
        (at(app, handle, inner.clone()).expect("and its words").top() - outer).as_f32()
    };
    let steps: Vec<f32> = (0..50)
        .map(|_| {
            let step = place(app);
            app.advance_clock(Duration::from_millis(20));
            step
        })
        .collect();
    let rest = place(app);
    steps.iter().fold((0., 0.), |(up, down): (f32, f32), step| (up.min(step - rest), down.max(step - rest)))
}

/// A form the application runs: it opens it, refuses or keeps a save, and drops an edit.
struct Editing {
    a: Appearance,
    editing: bool,
    failed: bool,
    refuse: Rc<Cell<bool>>,
    cancelled: Rc<Cell<usize>>,
    focus: Option<FocusHandle>,
}

impl Render for Editing {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let focus = self.focus.get_or_insert_with(|| cx.focus_handle()).clone();
        let page = cx.entity();
        let answer = |act: fn(&mut Self)| {
            let page = page.clone();
            move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
                page.update(cx, |page, cx| {
                    act(page);
                    cx.notify();
                })
            }
        };
        let form = Form::new(&self.a)
            .id("form")
            .edit_mode(FormEditMode::Form)
            .editing(self.editing)
            .on_edit(answer(|page| page.editing = true))
            .on_save(answer(|page| {
                page.failed = page.refuse.get();
                page.editing = page.failed;
            }))
            .on_cancel(answer(|page| {
                page.cancelled.set(page.cancelled.get() + 1);
                page.editing = false;
            }))
            .child(div().id("inside").test_support().track_focus(&focus).h(px(20.)));
        let form = if self.failed { form.error("Offline") } else { form };
        self.a.canvas().size_full().p(px(20.)).child(form)
    }
}

#[test]
fn a_form_says_why_a_save_failed_and_then_that_it_saved() {
    let mut app = headless();
    let (refuse, cancelled) = (Rc::new(Cell::new(true)), Rc::new(Cell::new(0)));
    let shared = (refuse.clone(), cancelled.clone());
    let (handle, _) = window(
        &mut app,
        |a| Editing { a, editing: false, failed: false, refuse: shared.0, cancelled: shared.1, focus: None },
        Density::Compact,
        MotionLevel::Tactile,
    );
    let of = |name: &'static str| part("form", name);
    let click = |app: &mut HeadlessAppContext, id: ElementId| {
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            window.click(id, cx);
            window.render_frame(cx);
        })
        .unwrap();
    };
    assert_eq!(at(&mut app, handle, of("saved")), None, "a form drawn closed was not just saved");

    click(&mut app, of("edit"));
    click(&mut app, of("save"));
    let (up, down) = stray(&mut app, handle, of("bar"), of("error"));
    assert!(up < -1. && down < 1., "the failure drops into its place: {up} {down}");

    refuse.set(false);
    click(&mut app, of("save"));
    assert_eq!(at(&mut app, handle, of("error")), None);
    let (up, down) = stray(&mut app, handle, of("bar"), of("saved"));
    assert!(down > 1. && up > -1., "the receipt rises into its place: {up} {down}");
    app.advance_clock(Duration::from_millis(1200));
    app.run_until_parked();
    assert_eq!(at(&mut app, handle, of("saved")), None, "it stands for two seconds");

    click(&mut app, of("edit"));
    click(&mut app, "inside".into());
    app.update_window(handle, |_, window, cx| {
        assert_eq!(window.find("inside").focused(), Some(true));
        window.press("escape", cx);
    })
    .unwrap();
    app.run_until_parked();
    assert_eq!(cancelled.get(), 1, "Escape inside the form cancels its edit");
    assert!(at(&mut app, handle, of("edit")).is_some());
    assert_eq!(at(&mut app, handle, of("saved")), None, "a dropped edit has no receipt");
}

/// An open Dialog and a hint, whose words `later` changes.
struct Changing {
    a: Appearance,
    modal: bool,
    later: Rc<Cell<bool>>,
}

impl Render for Changing {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let words = |before: &'static str, after: &'static str| if self.later.get() { after } else { before };
        let page = self.a.canvas().size_full().p(px(200.));
        if self.modal {
            page.child(Dialog::new(&self.a, "modal", words("Step one", "Step two")).open(true))
        } else {
            page.child(
                Tooltip::new(&self.a, "tip", "Copy", words("Copy", "Copied")).child(Button::new(&self.a, "copy", "Copy")),
            )
        }
    }
}

#[test]
fn a_new_title_and_a_new_hint_rise_into_an_open_surface() {
    let mut app = headless();
    for (modal, surface, words) in [(true, part("modal", "panel"), part("modal", "title")), (false, part("tip", "hint"), part("tip", "words"))] {
        let later = Rc::new(Cell::new(false));
        let shared = later.clone();
        let (handle, _) = window(&mut app, move |a| Changing { a, modal, later: shared }, Density::Compact, MotionLevel::Tactile);
        if !modal {
            app.update_window(handle, |_, window, cx| {
                window.render_frame(cx);
                window.hover("copy", cx);
            })
            .unwrap();
            app.run_until_parked();
        }
        drawn(&mut app, handle);
        let (up, down) = stray(&mut app, handle, surface.clone(), words.clone());
        assert!(up > -0.5 && down < 0.5, "the words it opened with keep still: {up} {down}");
        later.set(true);
        let (up, down) = stray(&mut app, handle, surface, words);
        assert!(down > 1. && up > -1., "the new words rise into their place: {up} {down}");
    }
}
