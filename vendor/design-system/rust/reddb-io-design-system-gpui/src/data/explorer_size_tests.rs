//! The explorers at every size, on the pixels the web's classes give
//! (`kits/data/test/explorer-sizes.test.ts`), and what moves when another entry is shown.

use super::*;
use crate::{
    Appearance, Density, MotionLevel, TextRole,
    base::{FieldSize, motion, status_size_tests::{SIZES, headless, window}},
};
use gpui_kit::{
    AnyElement, AnyWindowHandle, App, Context, ElementId, HeadlessAppContext, IntoElement, ParentElement as _, Pixels,
    Render, SharedString, Styled as _, Window, div, px, test::TestQueryExt as _, test::TestWindowExt as _,
};
use serde_json::{Value, json};
use std::{cell::{Cell, RefCell}, rc::Rc, time::Duration};

fn frame<T>(
    app: &mut HeadlessAppContext,
    handle: AnyWindowHandle,
    read: impl FnOnce(&mut Window, &mut App) -> T,
) -> T {
    app.update_window(handle, |_, window, cx| {
        window.refresh();
        window.render_frame(cx);
        read(window, cx)
    })
    .unwrap()
}

fn part(id: impl Into<SharedString>, part: &'static str) -> ElementId {
    (ElementId::from(id.into()), part).into()
}

fn change(id: &'static str) -> DiffExplorerEntry {
    DiffExplorerEntry::new(id, "modified", json!({ "status": "open" }), json!({ "status": "paid" }))
}

type Draw = fn(&Appearance, SharedString, FieldSize) -> AnyElement;

/// Each explorer, and a control of every kind in its bars.
fn explorers() -> [(Draw, &'static [&'static str]); 7] {
    [
        (
            |a, id, size| DiffExplorer::new(a, id, "Changes", vec![change("1"), change("2")]).size(size).into_any_element(),
            &["diff", "as-raw", "filter"],
        ),
        (
            |a, id, size| {
                let entries = vec![KvEntry::new("app/name", "Cloud"), KvEntry::new("limits", 500)];
                KeyValueExplorer::new(a, id, "Keys", entries).size(size).into_any_element()
            },
            &["Tree", "JSON", "prefix"],
        ),
        (
            |a, id, size| {
                let metrics = vec![StatsMetric::new("hits", "Cache hits", 97.5, "%")];
                StatsExplorer::new(a, id, "Stats", metrics).size(size).into_any_element()
            },
            &["kpis", "gauges", "table"],
        ),
        (
            |a, id, size| {
                let messages = vec![QueueMessage::new(0, "m1", "job", "ready")];
                QueueExplorer::new(a, id, "Queue", messages).size(size).into_any_element()
            },
            &["insert", "filter"],
        ),
        (
            |a, id, size| {
                let event = |time: i64| EventPoint::new(time, 2., Value::Null);
                let series = vec![EventSeries::new("latency", "Latency", [event(0), event(60_000)])];
                EventSeriesExplorer::new(a, id, "Series", series).size(size).into_any_element()
            },
            &["rate", "line", "Metric", "Bucket"],
        ),
        (
            |a, id, size| {
                let rows = vec![VectorRow::new(0, "guide", vec![0.5, -1.])];
                VectorExplorer::new(a, id, "Vectors", rows).size(size).into_any_element()
            },
            &["browse", "metadata", "filter"],
        ),
        (
            |a, id, size| {
                let data = GraphData::new(vec![GraphNode::new("api"), GraphNode::new("store")], vec![GraphEdge::new("api", "store")]);
                GraphExplorer::new(a, id, "Graph", data).initial_table(true).size(size).into_any_element()
            },
            &["filter", "limit", "Group communities"],
        ),
    ]
}

/// One explorer at every size.
struct Sheet(Appearance, Draw);

impl Render for Sheet {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().flex().flex_col().children(SIZES.iter().enumerate().map(|(i, &size)| {
            div().flex_none().w(px(1100.)).h(px(300.)).child((self.1)(&self.0, format!("at-{i}").into(), size))
        }))
    }
}

#[test]
fn every_control_in_a_bar_has_one_height_at_every_size_and_density() {
    let mut app = headless();
    let mut wrong = Vec::new();
    for density in Density::ALL {
        for (draw, controls) in explorers() {
            let (handle, a) = window(&mut app, move |a| Sheet(a, draw), density, MotionLevel::Tactile);
            frame(&mut app, handle, |window, _| {
                for (i, size) in SIZES.iter().enumerate() {
                    let web = a.control_height(Some(size.header()));
                    for &control in controls {
                        let drawn = window.find(part(format!("at-{i}"), control)).bounds().size.height;
                        if (drawn - web).abs() > px(0.01) {
                            wrong.push(format!("{density:?} {size:?} {control}: {drawn:?}, on the web {web:?}"));
                        }
                    }
                }
            });
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn the_rows_step_with_the_size_at_every_density() {
    let mut app = headless();
    let mut wrong = Vec::new();
    for density in Density::ALL {
        let (handle, a) = window(&mut app, |a| Sheet(a, explorers()[0].0), density, MotionLevel::Tactile);
        let s = a.spatial();
        let (small, body) = (a.text_line_height(TextRole::Caption), a.text_line_height(TextRole::Body));
        let large = Appearance::whole_line(a.text_size(TextRole::Heading), 1.5);
        let lines = [small, body, body, body, large];
        let over = [s.gap_sm(), s.gap_md(), s.inset_sm(), s.inset_md(), s.inset_md()];
        frame(&mut app, handle, |window, _| {
            for i in 0..SIZES.len() {
                let drawn = window.find(part(format!("at-{i}"), "change-1")).bounds().size.height;
                // Its line, its inset over and under it, and the rule below.
                let web = lines[i] + over[i] * 2. + px(1.);
                if (drawn - web).abs() > px(0.01) {
                    wrong.push(format!("{density:?} {:?}: {drawn:?}, on the web {web:?}", SIZES[i]));
                }
            }
        });
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

struct Watched {
    a: Appearance,
    more: Rc<Cell<bool>>,
}

impl Render for Watched {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let mut entries = vec![change("1"), change("2")];
        if self.more.get() {
            entries.push(change("3"));
        }
        div().w(px(1100.)).h(px(400.)).child(DiffExplorer::new(&self.a, "watched", "Changes", entries))
    }
}

/// How far below its place a part was drawn at most while it came in.
fn rise(app: &mut HeadlessAppContext, handle: AnyWindowHandle, a: &Appearance, name: &'static str) -> Pixels {
    let (_, run) = a.settle().expect("playful settles");
    let top = |window: &mut Window, _: &mut App| window.find(part("watched", name)).bounds().origin.y;
    let mut lowest = px(0.);
    for _ in 0..60 {
        lowest = lowest.max(frame(app, handle, top));
        app.advance_clock(run.mul_f32(0.03));
    }
    app.advance_clock(Duration::from_secs(2));
    lowest - frame(app, handle, top)
}

#[test]
fn an_entry_that_joins_and_the_detail_that_turns_rise_into_place() {
    let mut app = headless();
    let more = Rc::new(Cell::new(false));
    let shared = more.clone();
    let (handle, a) = window(&mut app, move |a| Watched { a, more: shared }, Density::Compact, MotionLevel::Playful);
    // The first render moves nothing.
    assert!(rise(&mut app, handle, &a, "change-1") < px(0.01));
    more.set(true);
    assert!(rise(&mut app, handle, &a, "change-3") > px(1.));
    assert!(rise(&mut app, handle, &a, "detail") < px(0.01), "the entry shown is the same");
    frame(&mut app, handle, |window, cx| window.click(part("watched", "change-2"), cx));
    assert!(rise(&mut app, handle, &a, "detail") > px(1.));
}

/// Lengths that follow their values, as a gauge's and a coordinate's.
struct Followed {
    a: Appearance,
    to: Rc<Cell<f32>>,
    drawn: Rc<RefCell<Vec<f32>>>,
}

impl Render for Followed {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        *self.drawn.borrow_mut() = motion::follow("lengths", vec![self.to.get(), 1.], &self.a, window, cx);
        div()
    }
}

#[test]
fn a_length_follows_its_value_and_never_passes_it() {
    for level in [MotionLevel::Calm, MotionLevel::Playful] {
        let mut app = headless();
        let (to, drawn) = (Rc::new(Cell::new(0.2)), Rc::new(RefCell::new(Vec::new())));
        let (target, lengths) = (to.clone(), drawn.clone());
        let (handle, a) = window(&mut app, move |a| Followed { a, to: target, drawn: lengths }, Density::Compact, level);
        let read = |app: &mut HeadlessAppContext| {
            frame(app, handle, |_, _| ());
            assert_eq!(drawn.borrow()[1], 1., "a value that did not change stays");
            drawn.borrow()[0]
        };
        assert_eq!(read(&mut app), 0.2, "there from the first frame");
        to.set(0.8);
        if level == MotionLevel::Calm {
            assert_eq!(read(&mut app), 0.8);
            continue;
        }
        let run = Duration::from_millis(u64::from(a.motion_spec().slide_duration_ms));
        assert_eq!(read(&mut app), 0.2, "it sets out from where it was");
        app.advance_clock(run.mul_f32(0.2));
        let on_the_way = read(&mut app);
        assert!(on_the_way > 0.2 && on_the_way < 0.8, "{on_the_way}");
        // Turned back on the way, it goes on from there.
        to.set(0.1);
        assert!((read(&mut app) - on_the_way).abs() < 0.001);
        for _ in 0..40 {
            app.advance_clock(run.mul_f32(0.03));
            let length = read(&mut app);
            assert!((0.1 - 0.0001..=on_the_way + 0.0001).contains(&length), "{length}");
        }
        assert!((read(&mut app) - 0.1).abs() < 0.0001);
    }
}
