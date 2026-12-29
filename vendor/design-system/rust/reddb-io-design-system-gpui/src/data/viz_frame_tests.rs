use crate::data::{
    TimeSeries, TimeSeriesDataset, TimeSeriesPoint, VizFrame, VizFrameSize, VizSyncStore, VizTableRow, viz_table_columns,
    viz_table_csv,
};
use crate::base::{
    Dialog,
    layer::{self, Probe, Said},
};
use crate::{Appearance, MotionLevel, Scheme};
use gpui_kit::{
    App, AppContext as _, Bounds, Context, ElementId, Entity, HeadlessAppContext, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, ScrollDelta, SharedString, Styled as _, TestSupportExt as _, Window, WindowBounds,
    WindowOptions, div, open_window, platform, point, px, size, test::TestWindowExt as _,
};
use std::{cell::RefCell, rc::Rc, sync::Arc};

const REGIONS: [&str; 12] = [
    "us-east-1", "us-west-2", "eu-west-1", "eu-central-1", "ap-south-1", "ap-northeast-1", "sa-east-1",
    "ca-central-1", "me-south-1", "af-south-1", "ap-southeast-2", "eu-north-1",
];

struct Latency {
    appearance: Appearance,
    rows: usize,
}

impl Render for Latency {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let rows = REGIONS.iter().take(self.rows).enumerate().map(|(i, label)| {
            VizTableRow::new(*label).value("p50", format!("{} ms", 12 + i * 3)).value("p95", format!("{} ms", 48 + i * 11))
        });
        self.appearance.canvas().size_full().p(px(16.)).child(
            div()
                .w(px(520.))
                .child(VizFrame::new(&self.appearance, "viz", "Latency by region").table_rows(rows).child(div().h(px(120.)))),
        )
    }
}

fn part(name: impl Into<SharedString>) -> ElementId {
    ElementId::from((ElementId::from("viz"), name.into()))
}

/// Opens the frame with `rows` regions and runs `act` on its window, a frame at a time.
fn latency(rows: usize) -> impl FnMut(&dyn Fn(&mut Window, &mut App)) {
    let text = platform::current_platform(true).text_system();
    let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
    let handle = app.update(|cx| {
        let appearance = Appearance::initialize(cx, Scheme::Dark);
        let bounds = Bounds { origin: point(px(0.), px(0.)), size: size(px(720.), px(900.)) };
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            focus: true,
            show: false,
            ..Default::default()
        };
        open_window(options, cx, |_, cx| cx.new(|_| Latency { appearance, rows })).unwrap().0
    });
    move |act: &dyn Fn(&mut Window, &mut App)| {
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            act(window, cx);
        })
        .unwrap();
        app.run_until_parked();
    }
}

// The web's columns: the label first, then each value column in the order the rows
// first name it.
#[test]
fn table_columns_follow_the_order_rows_first_name_them() {
    let rows = [
        VizTableRow::new("a").value("p95", "1").value("p50", "2"),
        VizTableRow::new("b").value("p50", "3").value("requests", "4"),
    ];
    assert_eq!(viz_table_columns(&rows), ["p95", "p50", "requests"].map(SharedString::from));
    assert!(viz_table_columns(&[]).is_empty());
}

// As on the web, the Chart/Table toggle shows only when the frame has table rows,
// starts on the chart, and its Table option swaps the chart for the table.
#[test]
fn the_view_toggle_swaps_the_chart_for_its_table() {
    let mut step = latency(3);
    step(&|window, _| {
        assert!(window.try_find(part("view")).is_some());
        assert_eq!(window.find(part("Chart")).checked(), Some(true));
        assert_eq!(window.find(part("Table")).checked(), Some(false));
        assert!(window.try_find(part("table")).is_none(), "the chart shows first");
    });
    step(&|window, cx| window.click(part("Table"), cx));
    step(&|window, _| {
        assert_eq!(window.find(part("Table")).checked(), Some(true));
        assert!(window.try_find(part("table")).is_some());
        assert!(window.try_find(part("table-head-2")).is_some(), "label and two value columns");
        assert!(window.try_find(part("table-head-3")).is_none());
        assert!(window.try_find(part("table-row-2")).is_some());
    });
    step(&|window, cx| window.click(part("Chart"), cx));
    step(&|window, _| assert!(window.try_find(part("table")).is_none()));

    let mut bare = latency(0);
    bare(&|window, _| assert!(window.try_find(part("view")).is_none(), "no rows, no toggle"));
}

// The web's auto table layout: the columns share the frame's width, each from its
// content, the label column the widest here; the table stops at 288px and scrolls.
#[test]
fn columns_share_the_width_and_a_long_table_stops_at_its_cap() {
    let mut step = latency(12);
    step(&|window, cx| window.click(part("Table"), cx));
    step(&|window, _| {
        let table = window.find(part("table")).bounds();
        assert_eq!(table.size.height, px(288.));
        let heads: Vec<_> = (0..3).map(|i| window.find(part(format!("table-head-{i}"))).bounds()).collect();
        let total: f32 = heads.iter().map(|b| f32::from(b.size.width)).sum();
        assert!((total - f32::from(table.size.width - px(2.))).abs() < 1., "columns fill the table");
        assert!(heads[0].size.width > heads[1].size.width, "the label column is widest");
        for pair in heads.windows(2) {
            assert!((f32::from(pair[0].origin.x + pair[0].size.width) - f32::from(pair[1].origin.x)).abs() < 0.5);
        }
        let last = window.find(part("table-row-11")).bounds();
        assert!(last.origin.y > table.origin.y + table.size.height, "the last row waits below the fold");
    });
}

// The #1304 scroll shadow: none at rest, a shade under the headings once the rows
// have scrolled under them.
#[test]
fn the_table_casts_its_scroll_shadow_only_once_scrolled() {
    let mut step = latency(12);
    step(&|window, cx| window.click(part("Table"), cx));
    step(&|window, _| assert!(window.try_find("scroll-shadow").is_none(), "no shadow at rest"));
    step(&|window, cx| window.scroll(part("table-rows"), ScrollDelta::Pixels(point(px(0.), px(-40.))), cx));
    step(&|window, _| {
        let shade = window.find("scroll-shadow").bounds();
        let head = window.find(part("table-head-0")).bounds();
        assert!(shade.size.height > px(0.));
        assert!((f32::from(shade.origin.y) - f32::from(head.origin.y + head.size.height)).abs() <= 1.);
    });
}

/// A window of frames; what they report lands in `said`.
struct Wall {
    appearance: Appearance,
    said: Rc<RefCell<Vec<String>>>,
    store: Entity<VizSyncStore>,
}

const HOUR: i64 = 3_600_000;

impl Render for Wall {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let a = &self.appearance;
        let points = |scale: f64| (0..24).map(move |hour| TimeSeriesPoint::new(hour * HOUR, (hour % 7) as f64 * scale));
        let report = |what: &'static str| {
            let said = self.said.clone();
            move |now: String| said.borrow_mut().push(format!("{what} {now}"))
        };
        let (scale, over, paused) = (report("scale"), report("over"), report("paused"));
        let sizes = [VizFrameSize::Xs, VizFrameSize::Sm, VizFrameSize::Md, VizFrameSize::Lg, VizFrameSize::Xl];
        a.canvas().size_full().p(px(20.)).child(
            div()
                .flex()
                .flex_col()
                .w(px(520.))
                .child(
                    VizFrame::new(a, "viz", "Reads per second")
                        .live(false, 0)
                        .on_stream_paused_change(move |next, _, _| paused(next.to_string()))
                        .show_scale_toggle(true)
                        .linked(&self.store)
                        .on_scale_mode_change(move |mode, _, _| scale(format!("{mode:?}")))
                        .expandable(true)
                        .on_expanded_change(move |open, _, _| over(open.to_string()))
                        .child(TimeSeries::new(a, "chart", "Reads", [TimeSeriesDataset::new("Reads", points(10.))])),
                )
                .child(div().id("below").test_support().h(px(10.)))
                .child(VizFrame::new(a, "second", "Writes").show_scale_toggle(true).linked(&self.store).child(div().h(px(20.))))
                .children(sizes.map(|size| {
                    let name = SharedString::from(format!("{size:?}"));
                    VizFrame::new(a, name.clone(), "Reads").subtitle("Per second").size(size).child(
                        div().id(SharedString::from(format!("in-{name}"))).test_support().h(px(20.)),
                    )
                })),
        )
    }
}

type Wallboard = (HeadlessAppContext, gpui_kit::AnyWindowHandle, Rc<RefCell<Vec<String>>>);

fn wall(motion: MotionLevel) -> Wallboard {
    let text = platform::current_platform(true).text_system();
    let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
    let said = Rc::new(RefCell::new(Vec::new()));
    let handle = app.update(|cx| {
        let appearance = Appearance::initialize(cx, Scheme::Dark).with_motion(motion);
        let bounds = Bounds { origin: point(px(0.), px(0.)), size: size(px(1200.), px(900.)) };
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            focus: true,
            show: false,
            ..Default::default()
        };
        let store = cx.new(|_| VizSyncStore::default());
        let said = said.clone();
        open_window(options, cx, |_, cx| cx.new(|_| Wall { appearance, said, store })).unwrap().0
    });
    (app, handle, said)
}

fn frame(app: &mut HeadlessAppContext, handle: gpui_kit::AnyWindowHandle, act: impl FnOnce(&mut Window, &mut App)) {
    // One frame measures, the next draws with what it found.
    for _ in 0..2 {
        app.update_window(handle, |_, window, cx| window.render_frame(cx)).unwrap();
        app.run_until_parked();
    }
    app.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        act(window, cx);
    })
    .unwrap();
    app.run_until_parked();
}

// Each size is its own: the inset, the rhythm and the title's role, over the same chart.
#[test]
fn the_five_sizes_grow_around_the_same_chart() {
    let (mut app, handle, _) = wall(MotionLevel::Calm);
    frame(&mut app, handle, |window, _| {
        let heights: Vec<f32> = ["Xs", "Sm", "Md", "Lg", "Xl"].map(|size| f32::from(window.find(size).bounds().size.height)).into();
        assert!(heights.windows(2).all(|pair| pair[1] - pair[0] >= 2.), "{heights:?}");
        let insets: Vec<f32> = ["Xs", "Sm", "Md", "Lg", "Xl"]
            .map(|size| {
                let inner = window.find(SharedString::from(format!("in-{size}"))).bounds();
                f32::from(inner.left() - window.find(size).bounds().left())
            })
            .into();
        assert!(insets[1] < insets[2] && insets[2] < insets[3], "{insets:?}");
    });
}

// The scale the header picks is the group's: the other frame of the group shows it too.
#[test]
fn the_header_changes_the_scale_and_pauses_the_stream() {
    let (mut app, handle, said) = wall(MotionLevel::Calm);
    let option = |frame: &'static str, name: &'static str| ElementId::from((ElementId::from(frame), SharedString::from(name)));
    frame(&mut app, handle, |window, cx| {
        assert_eq!(window.find(option("viz", "Lin")).checked(), Some(true));
        window.click(option("viz", "Log"), cx);
    });
    frame(&mut app, handle, |window, cx| {
        assert_eq!(window.find(option("viz", "Log")).checked(), Some(true));
        assert_eq!(window.find(option("second", "Log")).checked(), Some(true), "the group shares it");
        assert_eq!(window.find(option("viz", "Lin")).checked(), Some(false));
        window.click(option("viz", "live"), cx);
    });
    assert_eq!(*said.borrow(), ["scale Log", "paused true"]);
}

// Over the window: the frame takes it all but its margins, its chart takes the room, the
// page keeps the frame's place, and Escape gives everything back.
#[test]
fn a_frame_opens_over_the_window_and_its_chart_takes_the_room() {
    let (mut app, handle, said) = wall(MotionLevel::Calm);
    let measured = Rc::new(RefCell::new(None));
    frame(&mut app, handle, |window, cx| {
        let bounds = |window: &Window, id: &'static str| window.find(id).bounds();
        *measured.borrow_mut() = Some((bounds(window, "viz"), bounds(window, "chart"), bounds(window, "below")));
        assert!(window.try_find(part("scrim")).is_none());
        window.click(part("expand"), cx);
    });
    let (viz, chart, below) = measured.borrow().unwrap();
    frame(&mut app, handle, |window, cx| {
        let over = window.find("viz").bounds();
        assert!(over.size.width > px(1100.) && over.size.height > px(800.), "{over:?}");
        assert!(over.top() > px(0.) && over.bottom() < px(900.));
        let grown = window.find("chart").bounds();
        assert!(grown.size.height > chart.size.height * 2., "{grown:?}");
        let stage = window.find(part("stage")).bounds();
        assert!((grown.size.height - stage.size.height).abs() <= px(1.), "{grown:?} in {stage:?}");
        assert_eq!(window.find("below").bounds(), below, "the page does not move");
        window.hover("chart", cx);
    });
    frame(&mut app, handle, |window, cx| {
        let reading = window.find(ElementId::from((ElementId::from("chart"), SharedString::from("tooltip")))).bounds();
        assert!(reading.size.width > px(40.) && reading.top() > px(0.), "it reads as in the page: {reading:?}");
        window.press("escape", cx);
    });
    frame(&mut app, handle, |window, cx| {
        assert_eq!(window.find("viz").bounds(), viz);
        assert_eq!(window.find("chart").bounds(), chart);
        window.click(part("expand"), cx);
    });
    // A press beside it closes it too.
    frame(&mut app, handle, |window, cx| window.click_at(part("scrim"), point(px(2.), px(2.)), cx));
    frame(&mut app, handle, |window, _| {
        assert!(window.try_find(part("scrim")).is_none());
        assert_eq!(window.find("viz").bounds(), viz);
    });
    assert_eq!(*said.borrow(), ["over true", "over false", "over true", "over false"]);
}

#[test]
fn table_rows_export_as_the_webs_csv() {
    let rows = [
        VizTableRow::new("us, east").value("p50", "12 ms").value("p95", "4\"8"),
        VizTableRow::new("eu").value("p95", "60 ms"),
    ];
    assert_eq!(viz_table_csv(&rows), "Label,p50,p95\n\"us, east\",12 ms,\"4\"\"8\"\neu,,60 ms");
}

struct Covered {
    appearance: Appearance,
    said: Said,
}

impl Render for Covered {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let a = &self.appearance;
        let probe = |name| Probe { name, said: self.said.clone() };
        a.canvas().size_full().child(
            VizFrame::new(a, "viz", "Reads per second")
                .expandable(true)
                .expanded(true)
                .child(probe("panel"))
                .child(Dialog::new(a, "alert", "New alert").open(true).content(probe("dialog"))),
        )
    }
}

// A chart's reading counts from the layer the chart is on: in a panel opened over the window
// it was drawn on the page's, under the panel that covers it.
#[test]
fn a_reading_is_drawn_over_the_panel_that_covers_the_window() {
    let text = platform::current_platform(true).text_system();
    let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
    let said = Said::default();
    let handle = app.update(|cx| {
        let appearance = Appearance::initialize(cx, Scheme::Dark);
        let bounds = Bounds { origin: point(px(0.), px(0.)), size: size(px(900.), px(600.)) };
        let options = WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), show: false, ..Default::default() };
        let said = said.clone();
        open_window(options, cx, |_, cx| cx.new(|_| Covered { appearance, said })).unwrap().0
    });
    frame(&mut app, handle, |_, _| {});
    let said = said.borrow();
    assert_eq!(said["panel"], layer::OVER_PAGE);
    assert!(said["dialog"] > said["panel"] + layer::READING, "a dialog opened from the panel covers its readings");
}
