//! QueueView, ActivityTimeline and DocumentViewer at every size, on the pixels the web's classes
//! give (`kits/data/test/viewer-sizes.test.ts`), and what comes in while they are watched.

use super::*;
use crate::{
    Appearance, Density, MotionLevel, TextRole,
    base::{FieldSize, Tone, status_size_tests::{SIZES, headless, window}},
};
use gpui_kit::{
    AnyElement, AnyWindowHandle, App, Context, ElementId, HeadlessAppContext, IntoElement, ParentElement as _, Pixels,
    Render, SharedString, Styled as _, Window, div, px, test::TestQueryExt as _, test::TestWindowExt as _,
};
use serde_json::{Value, json};
use std::{cell::Cell, rc::Rc, time::Duration};

pub(super) fn frame<T>(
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

pub(super) fn part(id: impl Into<SharedString>, part: &'static str) -> ElementId {
    (ElementId::from(id.into()), part).into()
}

fn slot(id: &'static str, held: Option<&'static str>) -> QueueSlot {
    let slot = QueueSlot::new(id, id);
    match held {
        Some(held) => slot.item(StateCell::new(held, held, "Running").tone(Tone::Info)),
        None => slot,
    }
}

fn activity(id: impl Into<SharedString>) -> ActivityTimelineRow {
    let events = [ActivityTimelineEvent::new("read", "Read", 10., 40.), ActivityTimelineEvent::new("write", "Write", 30., 60.).lane(1)];
    ActivityTimelineRow::new(id, "Import", events).value("$0.10").summary("2 calls")
}

fn document(id: &str) -> Value {
    json!({ "id": id, "title": format!("Title {id}"), "body": format!("Body {id}") })
}

pub(super) type Draw = fn(&Appearance, usize, FieldSize) -> AnyElement;

/// One viewer at every size.
pub(super) struct Sheet(pub(super) Appearance, pub(super) Draw);

impl Render for Sheet {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().flex().flex_col().children(SIZES.iter().enumerate().map(|(i, &size)| {
            div().flex_none().w(px(1100.)).child((self.1)(&self.0, i, size))
        }))
    }
}

pub(super) fn at(i: usize) -> SharedString {
    format!("at-{i}").into()
}

/// What the web's classes give, against what is drawn.
#[derive(Default)]
pub(super) struct Wrong(pub(super) Vec<String>);

impl Wrong {
    pub(super) fn check(&mut self, what: String, drawn: Pixels, web: Pixels) {
        if (drawn - web).abs() > px(0.01) {
            self.0.push(format!("{what}: {drawn:?}, on the web {web:?}"));
        }
    }
}

#[test]
fn a_queue_steps_its_cells_and_the_gap_between_them() {
    let mut app = headless();
    let mut wrong = Wrong::default();
    for density in Density::ALL {
        let draw: Draw = |a, i, size| QueueView::new(a, at(i), "Queue", vec![slot("first", Some("a")), slot("second", Some("b"))]).size(size).into_any_element();
        let (handle, a) = window(&mut app, move |a| Sheet(a, draw), density, MotionLevel::Tactile);
        let s = a.spatial();
        let (caption, body, heading) =
            (a.text_line_height(TextRole::Caption), a.text_line_height(TextRole::Body), a.text_line_height(TextRole::Heading));
        let between = [s.gap_sm(), s.gap_md(), s.gap_md(), s.gap_lg(), s.gap_lg()];
        let inset = [s.gap_sm(), s.gap_md(), s.inset_sm(), s.inset_md(), s.inset_lg()];
        let within = [s.gap_sm(), s.gap_sm(), s.gap_sm(), s.gap_md(), s.gap_lg()];
        let position = [caption, caption, caption, caption, body];
        let occupant = [body, body, body, body, heading];
        frame(&mut app, handle, |window, _| {
            for (i, size) in SIZES.iter().enumerate() {
                let (first, second) = (window.find(part(at(i), "slot-first")).bounds(), window.find(part(at(i), "slot-second")).bounds());
                wrong.check(format!("{density:?} {size:?} gap"), second.origin.x - first.origin.x - first.size.width, between[i]);
                let name = window.find(part(at(i), "occupant-first")).bounds();
                let over = inset[i] + px(1.) + position[i] + within[i];
                wrong.check(format!("{density:?} {size:?} occupant"), name.origin.y - first.origin.y, over);
                wrong.check(format!("{density:?} {size:?} name"), name.size.height, occupant[i]);
            }
        });
    }
    assert!(wrong.0.is_empty(), "{:#?}", wrong.0);
}

#[test]
fn a_timeline_steps_its_words_its_lanes_and_the_gap_between_activities() {
    let mut app = headless();
    let mut wrong = Wrong::default();
    for density in Density::ALL {
        let draw: Draw = |a, i, size| {
            let rows = [activity(format!("{i}-a")), activity(format!("{i}-b"))];
            ActivityTimeline::new(a, at(i), "Runs", rows).size(size).into_any_element()
        };
        let (handle, a) = window(&mut app, move |a| Sheet(a, draw), density, MotionLevel::Tactile);
        let s = a.spatial();
        let (caption, body, heading) =
            (a.text_line_height(TextRole::Caption), a.text_line_height(TextRole::Body), a.text_line_height(TextRole::Heading));
        let title = [caption, body, body, body, heading];
        let meta = [caption, caption, caption, body, body];
        let lane = [0.75, 1., 1., 1.5, 2.].map(|share| (s.gap_md() * share).round());
        let between = [s.gap_lg(), s.layout_gap_sm(), s.layout_gap_md(), s.layout_gap_lg(), s.layout_gap_lg()];
        frame(&mut app, handle, |window, _| {
            for (i, size) in SIZES.iter().enumerate() {
                let row = |name: &str| ElementId::from(SharedString::from(format!("{i}-{name}")));
                let (first, second) = (window.find(row("a")).bounds(), window.find(row("b")).bounds());
                wrong.check(format!("{density:?} {size:?} row"), first.size.height, title[i] + meta[i] + s.gap_sm() + lane[i] * 2.);
                wrong.check(format!("{density:?} {size:?} gap"), second.origin.y - first.origin.y - first.size.height, between[i]);
                let end = window.find(part(at(i), "end")).bounds().size.height;
                wrong.check(format!("{density:?} {size:?} control"), end, a.control_height(Some(size.header())));
            }
        });
    }
    assert!(wrong.0.is_empty(), "{:#?}", wrong.0);
}

#[test]
fn a_document_steps_its_list_and_its_filter() {
    let mut app = headless();
    let mut wrong = Wrong::default();
    for density in Density::ALL {
        let draw: Draw =
            |a, i, size| DocumentViewer::new(a, at(i), "Documents", vec![document("a"), document("b")]).size(size).into_any_element();
        let (handle, a) = window(&mut app, move |a| Sheet(a, draw), density, MotionLevel::Tactile);
        let s = a.spatial();
        let (caption, body) = (a.text_line_height(TextRole::Caption), a.text_line_height(TextRole::Body));
        let large = Appearance::whole_line(a.text_size(TextRole::Heading), 1.5);
        let line = [caption, body, body, body, large];
        let around = [s.gap_sm(), s.gap_md(), s.inset_sm(), s.inset_md(), s.inset_md()];
        frame(&mut app, handle, |window, _| {
            for (i, size) in SIZES.iter().enumerate() {
                let option = window.find(part(at(i), "document-0")).bounds().size.height;
                wrong.check(format!("{density:?} {size:?} option"), option, line[i] * 2. + around[i] * 2.);
                let filter = window.find(part(at(i), "filter")).bounds().size.height;
                wrong.check(format!("{density:?} {size:?} filter"), filter, a.control_height(Some(size.header())));
            }
        });
    }
    assert!(wrong.0.is_empty(), "{:#?}", wrong.0);
}

/// The three viewers, with one thing more in each once `more` is set.
struct Watched {
    a: Appearance,
    more: Rc<Cell<bool>>,
}

impl Render for Watched {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (a, more) = (&self.a, self.more.get());
        let slots = vec![slot("first", Some("a")), slot("second", more.then_some("b"))];
        let mut rows = vec![activity("import")];
        let mut documents = vec![document("a"), document("b")];
        if more {
            rows.push(activity("export"));
            documents.push(document("c"));
        }
        div()
            .w(px(1100.))
            .flex()
            .flex_col()
            .child(QueueView::new(a, "queue", "Queue", slots))
            .child(ActivityTimeline::new(a, "runs", "Runs", rows).domain(0., 100.))
            .child(DocumentViewer::new(a, "documents", "Documents", documents))
    }
}

/// How far below its place a part was drawn at most while it came in.
pub(super) fn rise(app: &mut HeadlessAppContext, handle: AnyWindowHandle, a: &Appearance, id: impl Into<ElementId>) -> Pixels {
    let id = id.into();
    let (_, run) = a.settle().expect("playful settles");
    let top = |app: &mut HeadlessAppContext| frame(app, handle, |window, _| window.find(id.clone()).bounds().origin.y);
    let mut lowest = px(0.);
    for _ in 0..60 {
        lowest = lowest.max(top(app));
        app.advance_clock(run.mul_f32(0.03));
    }
    app.advance_clock(Duration::from_secs(2));
    lowest - top(app)
}

/// Sets `change` on viewers that are at rest, and says how far one part of them rises.
fn watched(change: impl FnOnce(&mut Window, &mut App, &Cell<bool>), id: impl Into<ElementId>) -> Pixels {
    let mut app = headless();
    let more = Rc::new(Cell::new(false));
    let shared = more.clone();
    let (handle, a) = window(&mut app, move |a| Watched { a, more: shared }, Density::Compact, MotionLevel::Playful);
    frame(&mut app, handle, |_, _| ());
    app.advance_clock(Duration::from_secs(2));
    frame(&mut app, handle, |window, cx| change(window, cx, &more));
    rise(&mut app, handle, &a, id)
}

#[test]
fn what_joins_a_viewer_and_the_document_shown_rise_into_place() {
    let more = |_: &mut Window, _: &mut App, more: &Cell<bool>| more.set(true);
    let still = |_: &mut Window, _: &mut App, _: &Cell<bool>| ();
    for id in [part("queue", "occupant-first"), "import".into(), part("documents", "document-0"), part("documents", "heading")] {
        assert!(watched(still, id.clone()) < px(0.01), "{id:?} is simply there");
    }
    for id in [part("queue", "occupant-second"), "export".into(), part("documents", "document-2")] {
        assert!(watched(more, id.clone()) > px(1.), "{id:?} joins");
    }
    assert!(watched(more, part("queue", "occupant-first")) < px(0.01), "the one that was there keeps still");
    assert!(watched(more, part("documents", "reading")) < px(0.01), "the same document is shown");
    let turn = |window: &mut Window, cx: &mut App, _: &Cell<bool>| window.click(part("documents", "document-1"), cx);
    for id in [part("documents", "heading"), part("documents", "reading")] {
        assert!(watched(turn, id.clone()) > px(1.), "{id:?} turns to another document");
    }
}
