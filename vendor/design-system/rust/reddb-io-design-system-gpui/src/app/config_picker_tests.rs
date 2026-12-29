//! ConfigPicker at every size, on the pixels the web's classes give
//! (`kits/app/test/config-picker-sizes.test.ts`), what the keys and the pointer reach, and what its
//! trigger does when the choice changes.

use super::{ConfigPicker, ConfigPickerFooterPanel, ConfigPickerItem, ConfigPickerMetric, ConfigPickerMetricGroup, ConfigPickerSubOption};
use crate::{
    Appearance, Density, MotionLevel, TextRole,
    base::status_size_tests::{SIZES, headless, window},
};
use gpui_kit::{
    AnyWindowHandle, App, Context, ElementId, HeadlessAppContext, InteractiveElement as _, IntoElement, ParentElement as _,
    Pixels, Render, SharedString, Styled as _, TestSupportExt as _, Window, div, px,
    test::TestWindowExt as _,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};

fn items() -> Vec<ConfigPickerItem> {
    let effort = [("low", "Low"), ("high", "High"), ("xhigh", "Extra High")];
    let effort = effort.map(|(id, label)| ConfigPickerSubOption::new(id, label)).to_vec();
    vec![
        ConfigPickerItem::new("neon", "Neon").group("Ours").sub_options("Effort", effort).sub_value("high"),
        ConfigPickerItem::new("opus", "Opus").detail("128k").keywords(["largest"]),
        ConfigPickerItem::new("old", "Old").disabled(true),
    ]
}

fn usage() -> ConfigPickerFooterPanel {
    let week = ConfigPickerMetric::new("Week", "65% left", 65.).subtitle("Resets in 5d");
    ConfigPickerFooterPanel {
        label: "View usage".into(),
        heading: Some("Usage".into()),
        groups: vec![ConfigPickerMetricGroup { heading: "Ours".into(), metrics: vec![week] }],
    }
}

/// A picker of the size `step` counts to, whose choice the application holds.
#[derive(Clone)]
struct Shown {
    a: Appearance,
    step: Rc<Cell<usize>>,
    made: Rc<RefCell<(SharedString, SharedString)>>,
    /// Every choice and every opening and closing, in order.
    heard: Rc<RefCell<Vec<String>>>,
    starts: bool,
    disabled: Rc<Cell<bool>>,
}

impl Shown {
    fn new(a: Appearance) -> Self {
        Self {
            a,
            step: Rc::new(Cell::new(2)),
            made: Rc::new(RefCell::new(("neon".into(), "high".into()))),
            heard: Rc::default(),
            starts: false,
            disabled: Rc::default(),
        }
    }
}

impl Render for Shown {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let step = self.step.get();
        let (made, heard, opened) = (self.made.clone(), self.heard.clone(), self.heard.clone());
        let (value, inside) = self.made.borrow().clone();
        let picker = ConfigPicker::new(&self.a, picker(step), "Model", items())
            .heading("Model")
            .value(value)
            .sub_value(inside)
            .default_open(self.starts)
            .disabled(self.disabled.get())
            .size(SIZES[step])
            .footer_panel(usage())
            .on_open_change(move |open, _, _| opened.borrow_mut().push(if *open { "open" } else { "closed" }.into()))
            .on_select(move |item, sub, window, _| {
                let sub = sub.unwrap_or_default();
                heard.borrow_mut().push(format!("{item} {sub}"));
                *made.borrow_mut() = (item, sub);
                window.refresh();
            });
        div()
            .relative()
            .size_full()
            .p(px(20.))
            .child(div().flex().child(picker))
            .child(div().id("away").test_support().absolute().left(px(1000.)).top(px(1400.)).size(px(40.)))
    }
}

fn picker(step: usize) -> SharedString {
    format!("model-{step}").into()
}

fn at(step: usize, name: &str) -> ElementId {
    ElementId::from((ElementId::from(picker(step)), SharedString::from(name.to_owned())))
}

/// A part of the picker of the default size.
fn part(name: &str) -> ElementId {
    at(2, name)
}

/// Draws until what opens beside the panel has found its place, then does `act`.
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

fn press(app: &mut HeadlessAppContext, handle: AnyWindowHandle, keys: &[&str]) {
    for key in keys {
        step(app, handle, |window, cx| window.press(key, cx));
    }
}

fn click(app: &mut HeadlessAppContext, handle: AnyWindowHandle, name: &str) {
    step(app, handle, |window, cx| window.click(part(name), cx));
}

/// What stands beside the panel, by its name.
fn beside(app: &mut HeadlessAppContext, handle: AnyWindowHandle) -> Option<String> {
    step(app, handle, |window, _| window.try_find(part("beside")).and_then(|beside| beside.label().map(str::to_owned)))
}

fn there(app: &mut HeadlessAppContext, handle: AnyWindowHandle, name: &str) -> bool {
    step(app, handle, |window, _| window.try_find(part(name)).is_some())
}

#[test]
fn the_trigger_its_rows_the_search_and_the_ring_are_as_tall_as_on_the_web() {
    let mut app = headless();
    let mut wrong = Vec::new();
    for density in Density::ALL {
        let count = Rc::new(Cell::new(0));
        let shared = count.clone();
        let view = move |a| Shown { step: shared, starts: true, ..Shown::new(a) };
        let (handle, a) = window(&mut app, view, density, MotionLevel::Calm);
        let s = a.spatial();
        let target = s.target_min();
        let steps = [s.control_height_2xs(), s.control_height_xs(), s.control_height_sm(), s.control_height_md(), s.control_height_lg()];
        let triggers = [steps[0], steps[1].max(target), steps[2].max(target), steps[3], steps[4]];
        let lines = [TextRole::Caption, TextRole::Caption, TextRole::Caption, a.label_role(), TextRole::Body];
        // `md` keeps the row it had: its line and an inset, with no height of its own.
        let floors = [steps[0], steps[1], px(0.), steps[3], steps[4]];
        let insets = [px(0.), px(0.), s.gap_sm(), s.gap_sm(), s.gap_md()];
        let rings = [s.icon_size_md(), s.icon_size_md(), s.icon_size_lg(), s.icon_size_xl(), s.icon_size_xl()];
        let widths = [(224., 288.), (256., 320.), (320., 384.), (384., 448.), (448., 544.)];
        for i in 0..SIZES.len() {
            count.set(i);
            let tall = |window: &Window, name: &str| window.find(at(i, name)).bounds().size.height;
            let mut check = |what: &str, drawn: Pixels, web: Pixels| {
                if (drawn - web).abs() > px(0.01) {
                    wrong.push(format!("{density:?} {what} {:?}: {drawn:?}, on the web {web:?}", SIZES[i]));
                }
            };
            let line = a.text_line_height(lines[i]);
            let row = floors[i].max(line + insets[i] * 2.);
            let (drawn, wide) = step(&mut app, handle, |window, _| {
                let names = ["trigger", "item-opus", "sub-neon-low", "search"];
                (names.map(|name| tall(window, name)), window.find(at(i, "panel")).bounds().size.width.as_f32())
            });
            check("trigger", drawn[0], triggers[i].max(line));
            check("choice", drawn[1], row);
            check("choice inside", drawn[2], row);
            check("search", drawn[3], a.control_height(Some(SIZES[i].header())));
            assert!((widths[i].0..=widths[i].1).contains(&wide), "{density:?} {:?} is {wide} wide", SIZES[i]);
            step(&mut app, handle, |window, cx| window.click(at(i, "usage"), cx));
            check("usage ring", step(&mut app, handle, |window, _| tall(window, "ring-0-0")), rings[i]);
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn the_arrows_go_along_the_choices_to_the_usage_and_into_what_a_choice_leads_to() {
    let mut app = headless();
    let heard = Rc::new(RefCell::new(Vec::new()));
    let shared = heard.clone();
    let (handle, _) = window(&mut app, move |a| Shown { heard: shared, ..Shown::new(a) }, Density::Compact, MotionLevel::Calm);
    let said = || std::mem::take(&mut *heard.borrow_mut());
    click(&mut app, handle, "trigger");
    assert_eq!(said(), ["open"]);
    assert_eq!(step(&mut app, handle, |window, _| window.find(part("search")).focused()), Some(true));
    assert_eq!(beside(&mut app, handle).as_deref(), Some("Effort"), "it starts on the choice made");
    press(&mut app, handle, &["down"]);
    assert_eq!(beside(&mut app, handle), None, "this one leads nowhere");
    press(&mut app, handle, &["down", "enter"]);
    assert!(said().is_empty(), "a disabled choice is not taken");
    press(&mut app, handle, &["down"]);
    assert_eq!(beside(&mut app, handle).as_deref(), Some("Usage"));
    press(&mut app, handle, &["down"]);
    assert_eq!(beside(&mut app, handle).as_deref(), Some("Effort"), "and round");
    press(&mut app, handle, &["up"]);
    assert_eq!(beside(&mut app, handle).as_deref(), Some("Usage"));
    // In from the choice made, "High", to the one after it.
    press(&mut app, handle, &["down", "right", "down", "enter"]);
    assert_eq!(said(), ["neon xhigh", "closed"]);
    let trigger = step(&mut app, handle, |window, _| window.find(part("trigger")));
    assert_eq!((trigger.focused(), trigger.label()), (Some(true), Some("Model Neon Extra High")));
    assert!(!there(&mut app, handle, "panel"));
}

#[test]
fn a_search_narrows_the_choices_and_enter_takes_the_first() {
    let mut app = headless();
    let heard = Rc::new(RefCell::new(Vec::new()));
    let shared = heard.clone();
    let (handle, _) = window(&mut app, move |a| Shown { heard: shared, ..Shown::new(a) }, Density::Compact, MotionLevel::Calm);
    let said = || std::mem::take(&mut *heard.borrow_mut());
    let search = |app: &mut HeadlessAppContext, query: &str| {
        click(app, handle, "trigger");
        step(app, handle, |window, cx| window.input(query, cx));
    };
    search(&mut app, "LARG");
    assert!(there(&mut app, handle, "item-opus") && !there(&mut app, handle, "item-neon"));
    press(&mut app, handle, &["enter"]);
    assert_eq!(said(), ["open", "opus ", "closed"]);
    search(&mut app, "extra");
    assert!(there(&mut app, handle, "sub-neon-xhigh") && !there(&mut app, handle, "sub-neon-low"));
    press(&mut app, handle, &["enter"]);
    assert_eq!(said(), ["open", "neon xhigh", "closed"], "the choice inside it that the search found");
    search(&mut app, "zzz");
    assert!(there(&mut app, handle, "empty"));
    press(&mut app, handle, &["enter"]);
    assert_eq!(said(), ["open"], "there is nothing to take");
    press(&mut app, handle, &["escape"]);
    assert_eq!(said(), ["closed"]);
    assert_eq!(step(&mut app, handle, |window, _| window.find(part("trigger")).focused()), Some(true));
    click(&mut app, handle, "trigger");
    assert!(there(&mut app, handle, "item-neon"), "it opens again with nothing searched");
    press(&mut app, handle, &["tab"]);
    assert_eq!(said(), ["open", "closed"]);
}

#[test]
fn a_press_outside_closes_it_and_one_beside_it_does_not() {
    let mut app = headless();
    let (heard, disabled) = (Rc::new(RefCell::new(Vec::new())), Rc::new(Cell::new(false)));
    let (shared, off) = (heard.clone(), disabled.clone());
    let view = move |a| Shown { heard: shared, disabled: off, ..Shown::new(a) };
    let (handle, _) = window(&mut app, view, Density::Compact, MotionLevel::Calm);
    let said = || std::mem::take(&mut *heard.borrow_mut());
    click(&mut app, handle, "trigger");
    click(&mut app, handle, "sub-neon-low");
    assert_eq!(said(), ["open", "neon low", "closed"]);
    click(&mut app, handle, "trigger");
    step(&mut app, handle, |window, cx| window.click("away", cx));
    assert_eq!(said(), ["open", "closed"]);
    click(&mut app, handle, "trigger");
    click(&mut app, handle, "trigger");
    assert_eq!(said(), ["open", "closed"], "its own trigger closes it once");
    click(&mut app, handle, "trigger");
    for _ in 0..2 {
        click(&mut app, handle, "usage");
        assert_eq!(beside(&mut app, handle).as_deref(), Some("Usage"), "another press keeps it");
    }
    click(&mut app, handle, "item-old");
    assert_eq!(said(), ["open"], "a disabled choice is not taken");
    step(&mut app, handle, |window, cx| window.click("away", cx));
    said();
    disabled.set(true);
    click(&mut app, handle, "trigger");
    assert!(said().is_empty() && !there(&mut app, handle, "panel"));
}

#[test]
fn what_the_trigger_reads_comes_in_when_it_changes_and_not_the_first_time() {
    let mut app = headless();
    let made = Rc::new(RefCell::new(("neon".into(), "high".into())));
    let shared = made.clone();
    let (handle, a) = window(&mut app, move |a| Shown { made: shared, ..Shown::new(a) }, Density::Compact, MotionLevel::Playful);
    let tops = |app: &mut HeadlessAppContext| {
        app.update_window(handle, |_, window, cx| {
            window.refresh();
            window.render_frame(cx);
            ["reading", "detail"].map(|name| window.find(part(name)).bounds().origin.y.as_f32())
        })
        .unwrap()
    };
    let still = tops(&mut app);
    app.advance_clock(Duration::from_millis(40));
    assert_eq!(tops(&mut app), still, "nothing moves on the first render");
    let (_, run) = a.settle().expect("playful settles");
    for ((value, inside), rises) in [(("neon", "low"), [false, true]), (("opus", ""), [true, true])] {
        *made.borrow_mut() = (value.into(), inside.into());
        let mut lowest = [0f32; 2];
        for _ in 0..60 {
            let now = tops(&mut app);
            lowest = std::array::from_fn(|i| lowest[i].max(now[i]));
            app.advance_clock(run.mul_f32(0.03));
        }
        app.advance_clock(Duration::from_secs(2));
        let settled = tops(&mut app);
        let rose: [bool; 2] = std::array::from_fn(|i| lowest[i] > settled[i] + 1.);
        assert_eq!(rose, rises, "{value} {inside}: {lowest:?}, then {settled:?}");
    }
}
