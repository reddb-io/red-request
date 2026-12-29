//! What the web's Meter, Progress, RadialProgress, Statistic, StatusIndicator, ContentState,
//! ToggleButton and Swap take beyond a value and a size: a range, parts, a center, words of their
//! own, and a state they keep when the application holds none.

use super::test_page::{drawn, named, text};
use super::*;
use crate::SeriesRole;
use gpui_kit::{
    ElementId, HeadlessAppContext, InteractiveElement as _, IntoElement as _, ParentElement as _, Role,
    StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window, div, px,
    test::{TestQueryExt as _, TestWindowExt as _},
};
use std::{cell::Cell, cell::RefCell, rc::Rc, time::Duration};

#[test]
fn a_bar_in_parts_keeps_its_thickness_and_stacks_its_lines() {
    let (mut app, handle, a) = drawn(|a| {
        let meter = |id: &'static str| Meter::new(a, id, "Seats", 30.).range(0., 40.).label_hidden(true).value_hidden(true);
        vec![
            named("whole", meter("m1")),
            named("one line", meter("m2").segments(8)),
            named("two lines", meter("m3").segments(8).segment_columns(4)),
            named("progress", Progress::new(a, "p1", "Files", Some(3.)).range(0., 12.).segments(12).segment_columns(5)),
            named("unknown", Progress::new(a, "p2", "Files", None).segments(12).segment_columns(5)),
        ]
    });
    app.update_window(handle, |_, window, _| {
        let height = |name: &str| window.find_by_label(name).bounds().size.height;
        let (bar, gap) = (height("whole"), a.spatial().gap_sm());
        assert_eq!(height("one line"), bar);
        assert_eq!(height("two lines"), bar * 2. + gap);
        assert_eq!(height("progress"), bar * 3. + gap * 2.);
        assert_eq!(height("unknown"), bar, "work without a known total sweeps one bar");
    })
    .unwrap();
}

#[test]
fn a_ring_gives_its_center_the_reading_and_keeps_it_inside() {
    let readings: Rc<RefCell<Vec<RadialReading>>> = Rc::default();
    let heard = readings.clone();
    let (mut app, handle, _) = drawn(move |a| {
        let ring = |id: &'static str, value: Option<f64>| {
            let heard = heard.clone();
            RadialProgress::new(a, id, id, value)
                .range(0., 5.)
                .diameter(px(100.))
                .thickness(0.1)
                .color(a.series_color(SeriesRole::Two))
                .center(move |reading, _, _| {
                    heard.borrow_mut().push(reading);
                    div().id(("center", heard.borrow().len())).test_support().role(Role::Group).aria_label("inside").w(px(300.)).h(px(300.))
                })
        };
        vec![ring("known", Some(4.)).into_any_element(), ring("over", Some(9.)).into_any_element(), ring("pending", None).into_any_element()]
    });
    app.update_window(handle, |_, window, _| {
        let ring = window.find(ElementId::from("known")).bounds().size;
        assert_eq!((ring.width, ring.height), (px(100.), px(100.)));
    })
    .unwrap();
    let readings = readings.borrow();
    assert_eq!(
        readings[..3],
        [
            RadialReading { value: 4., percent: 80., determinate: true },
            RadialReading { value: 5., percent: 100., determinate: true },
            RadialReading { value: 0., percent: 0., determinate: false },
        ]
    );
}

#[test]
fn a_ring_without_a_reading_and_a_status_without_its_words_still_have_a_name() {
    let (mut app, handle, a) = drawn(|a| {
        let status = |id: &'static str| StatusIndicator::new(a, "Healthy").id(id).tone(Tone::Success);
        vec![
            status("worker").show_label(false).into_any_element(),
            named("written", status("queue")),
            RadialProgress::new(a, "ring", "Indexing", Some(2.)).range(0., 4.).format_value(|v| format!("{v} of 4").into()).into_any_element(),
        ]
    });
    app.update_window(handle, |_, window, _| {
        assert!(window.find_by_label("Indexing").bounds().size.width > px(0.));
        let mark = window.find(ElementId::from("worker")).bounds().size;
        assert!(mark.width < a.spatial().icon_size_lg(), "only the mark is drawn: {mark:?}");
        assert!(window.try_find(ElementId::from("queue")).is_none(), "a written status is its own text");
    })
    .unwrap();
}

#[test]
fn a_statistic_takes_a_number_or_a_text_and_its_supporting_line() {
    let (mut app, handle, a) = drawn(|a| {
        vec![
            named("plain", Statistic::new(a, "Requests", 1200)),
            named("supported", Statistic::new(a, "Plan", "Pro").description("Since June")),
            Statistic::new(a, "Uptime", 0.9997).id("uptime").format_value(|v| format!("{:.2}%", v * 100.).into()).count(true).animate(true).into_any_element(),
        ]
    });
    app.update_window(handle, |_, window, _| {
        let height = |name: &str| window.find_by_label(name).bounds().size.height;
        assert!(height("supported") > height("plain") + a.spatial().gap_sm());
        assert!(window.find(ElementId::from("uptime")).bounds().size.height > px(0.));
    })
    .unwrap();
}

#[test]
fn a_region_says_its_state_and_draws_its_own_failure() {
    let (mut app, handle, _) = drawn(|a| {
        let state = |id: &'static str, kind| ContentState::new(a, id, kind).label("Rows");
        vec![
            state("loading", ContentStateKind::Loading).into_any_element(),
            state("empty", ContentStateKind::Empty).empty_title("No rows yet").into_any_element(),
            state("ready", ContentStateKind::Ready).child(text("Twelve")).into_any_element(),
            state("quiet", ContentStateKind::Ready).announcement("Twelve rows, sorted by date").into_any_element(),
            state("failed", ContentStateKind::Error("Offline".into())).failure(|said| div().child(said).child(text("Own failure"))).into_any_element(),
        ]
    });
    app.update_window(handle, |_, window, _| {
        for said in ["Rows: loading", "Rows: No rows yet", "Rows: loaded", "Twelve rows, sorted by date"] {
            assert!(window.try_find_by_label(said).is_some(), "{said}");
        }
        assert!(window.try_find_by_label("Own failure").is_some());
        assert!(window.try_find((ElementId::from("failed"), "error")).is_none(), "its own failure replaces the alert");
    })
    .unwrap();
}

#[test]
fn a_toggle_and_a_swap_keep_their_own_state_when_no_one_else_does() {
    let (changes, clicks) = (Rc::new(RefCell::new(Vec::new())), Rc::new(Cell::new(0)));
    let (heard, counted) = (changes.clone(), clicks.clone());
    let (mut app, handle, _) = drawn(move |a| {
        let hear = |name: &'static str| {
            let heard = heard.clone();
            move |on: &bool, _: &mut Window, _: &mut gpui_kit::App| heard.borrow_mut().push((name, *on))
        };
        let counted = counted.clone();
        vec![
            Swap::new(a, "view", "List or grid", None).off(text("List")).on(text("Grid")).on_change(hear("view")).into_any_element(),
            Swap::new(a, "held", "Rows or cards", false).off(text("Rows")).on(text("Cards")).on_change(hear("held")).into_any_element(),
            ToggleButton::new(a, "only", "Only", None)
                .default_pressed(true)
                .allow_unpress(false)
                .on_change(hear("only"))
                .on_click(move |_, _, _| counted.set(counted.get() + 1))
                .child(text("Only one"))
                .into_any_element(),
            Swap::new(a, "off", "Closed", None).default_swapped(true).on(text("Open")).disabled(true).on_change(hear("off")).into_any_element(),
        ]
    });
    let press = |app: &mut HeadlessAppContext, id: &'static str| {
        app.update_window(handle, |_, window, cx| window.click(id, cx)).unwrap();
        app.run_until_parked();
        app.advance_clock(Duration::from_secs(1));
        app.update_window(handle, |_, window, cx| {
            window.refresh();
            window.render_frame(cx);
        })
        .unwrap();
    };
    for id in ["view", "held", "only", "off"] {
        press(&mut app, id);
    }
    app.update_window(handle, |_, window, _| {
        let there = |name: &str| window.try_find_by_label(name).is_some();
        assert!(there("Grid") && !there("List"), "a Swap nobody holds turns over");
        assert!(there("Rows") && !there("Cards"), "a held one waits for its owner");
        assert!(there("Only one"), "the only selection stays, drawn as its own content");
        assert!(there("Open"), "a disabled one starts swapped and stays");
    })
    .unwrap();
    assert_eq!(*changes.borrow(), [("view", true), ("held", true)]);
    assert_eq!(clicks.get(), 1, "a refused release is still an activation");
    press(&mut app, "view");
    assert_eq!(changes.borrow().last(), Some(&("view", false)));
}
