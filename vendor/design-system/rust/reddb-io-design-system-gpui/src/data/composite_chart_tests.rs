//! The mixed chart against the web's own numbers for the same content, and how it is used.
use super::composite_model::{
    Cursor, Input, LayerKind, Model, Options, ReferenceAt, ReferenceSource, Scale, Side, Source, geometry, layout, resolve,
};
use super::*;
use crate::{Appearance, Color, Scheme};
use gpui_kit::{
    AnyWindowHandle, App, AppContext as _, Bounds, Context, ElementId, Entity, HeadlessAppContext, IntoElement,
    ParentElement as _, Render, SharedString, Styled as _, Window, WindowBounds, WindowOptions, div, open_window,
    platform, point, px, size, test::TestWindowExt as _,
};
use std::rc::Rc;
use std::sync::Arc;

const MIDNIGHT: i64 = 1_797_897_600_000;
const HOUR: i64 = 3_600_000;

fn hour(index: i64) -> CompositeX {
    CompositeX::Time(MIDNIGHT + index * HOUR)
}

fn source(id: &'static str, label: &'static str, kind: LayerKind, side: Side, values: [Option<f64>; 3]) -> Source {
    let data = values.into_iter().enumerate().map(|(index, value)| super::composite_model::Observation {
        x: hour(index as i64),
        value,
        candle: None,
        paint: None,
    });
    Source {
        id: id.into(),
        label: label.into(),
        kind,
        side,
        paint: paint(),
        order: None,
        data: data.collect(),
        gradient: false,
        keep_duplicates: false,
        dash: CompositeDash::Solid,
        lane: false,
    }
}

fn paint() -> Color {
    let mut color = None;
    let text = platform::current_platform(true).text_system();
    let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
    app.update(|cx| color = Some(Appearance::initialize(cx, Scheme::Light).series_color(crate::SeriesRole::One)));
    color.unwrap()
}

fn options() -> Options {
    Options {
        horizontal: false,
        minimal: false,
        columns: CompositeColumnMode::Stacked,
        bar_padding: 0.28,
        data_labels: false,
        totals: true,
    }
}

/// Requests served and failed, stacked, under a hit rate on its own scale.
fn traffic() -> Model {
    let rate = |value: f64| SharedString::from(format!("{value:.0}%"));
    let reference = |id: &'static str, at| ReferenceSource { id: id.into(), label: id.into(), paint: paint(), show_label: true, at };
    resolve(Input {
        sources: vec![
            source("ok", "Served", LayerKind::Column, Side::Primary, [Some(40.), Some(60.), Some(20.)]),
            source("bad", "Failed", LayerKind::Column, Side::Primary, [Some(10.), Some(-15.), Some(5.)]),
            source("rate", "Hit rate", LayerKind::Line, Side::Secondary, [Some(90.), None, Some(70.)]),
        ],
        primary: Scale { label: Some("Requests".into()), ..Default::default() },
        secondary: Scale { label: Some("Rate".into()), format: Some(Rc::new(rate)), domain: None },
        counts: Scale::default(),
        references: vec![
            reference("goal", ReferenceAt::Value(50., Side::Primary)),
            reference("deploy", ReferenceAt::Sample(hour(1))),
        ],
        time_range: None,
        options: options(),
        format_x: None,
    })
    .unwrap_or_else(|reason| panic!("{reason}"))
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.01
}

#[test]
fn a_stacked_mix_lands_where_the_webs_composite_chart_draws_it() {
    let model = traffic();
    // The scale opens to a round step at each end.
    assert_eq!(model.primary_domain, (-20., 60.));
    // The line keeps its own scale: only the columns' scale starts at zero.
    assert_eq!(model.secondary_domain, (70., 90.));
    let plot = layout(&model, 640., 320., &[]);
    assert_eq!((plot.top, plot.right, plot.bottom, plot.left), (24., 34., 24., 34.));
    assert_eq!((plot.plot_width, plot.plot_height), (572., 272.));
    let ticks: Vec<_> = plot.sample_ticks.iter().map(|tick| (tick.label.as_ref(), tick.position.round())).collect();
    assert_eq!(ticks, [("00:00", 95.), ("01:00", 286.), ("02:00", 477.)]);
    let ticks: Vec<_> = plot.primary_ticks.iter().map(|tick| tick.label.as_ref()).collect();
    assert_eq!(ticks, ["-20", "-10", "0", "10", "20", "30", "40", "50", "60"]);
    assert_eq!(plot.secondary_ticks.first().map(|tick| tick.label.as_ref()), Some("70%"));

    let marks = geometry(&model, &plot, &[]);
    let bars: Vec<_> = marks.layers[1].columns.iter().map(|bar| (bar.x, bar.y, bar.width, bar.height)).collect();
    let web = [(26.693, 34., 137.28, 34.), (217.36, 204., 137.28, 51.), (408.027, 119., 137.28, 17.)];
    for (bar, web) in bars.iter().zip(web) {
        assert!(close(bar.0, web.0) && close(bar.1, web.1) && close(bar.2, web.2) && close(bar.3, web.3), "{bar:?} {web:?}");
    }
    let totals: Vec<_> = marks.totals.iter().map(|total| total.value).collect();
    assert_eq!(totals, [50., 60., 25., -15.]);
    // The gap ends the line, and each lone reading is a run of its own.
    assert_eq!(marks.layers[2].runs.iter().map(Vec::len).collect::<Vec<_>>(), [1, 1]);
    // A hidden layer leaves its stack, and the scales stay where they were.
    let hidden = geometry(&model, &plot, &["ok".into()]);
    assert!(close(hidden.layers[0].columns[0].y + hidden.layers[0].columns[0].height, 204.));
    // The inspected sample is a band as wide as its step behind columns, and a line without them.
    let Cursor::Band { x, width, height, .. } = model.cursor(&plot, &[], model.samples[1].0) else { panic!("a band") };
    assert!(close(x, 190.667) && close(width, 190.667) && height == 272.);
    let lines = model.cursor(&plot, &["ok".into(), "bad".into()], model.samples[1].0);
    assert!(matches!(lines, Cursor::Line(at) if close(at, 286.)));
}

#[test]
fn readings_keep_every_value_of_a_candle_and_name_a_missing_one() {
    let model = traffic();
    let read = |index: usize| -> Vec<String> {
        model.layers.iter().map(|layer| model.reading(layer, index).to_string()).collect()
    };
    assert_eq!(model.sample_label(1), "2026-12-22 01:00:00 UTC");
    assert_eq!(read(1), ["60", "-15", "No sample"]);
    assert_eq!(read(2), ["20", "5", "70%"]);
    let read = |index: usize| -> Vec<String> {
        model.tooltip(&["bad".into()], index).iter().map(|line| format!("{} {}", line.label, line.value)).collect()
    };
    assert_eq!(read(2), ["Served 20", "Hit rate 70%"]);
    assert_eq!(model.index(None), 2);
    assert_eq!(model.index(Some((MIDNIGHT + HOUR / 2) as f64)), 0);
}

#[test]
fn contradicting_series_give_their_reason_instead_of_a_chart() {
    let resolve = |sources: Vec<Source>, options: Options| {
        let input = Input {
            sources,
            primary: Scale::default(),
            secondary: Scale::default(),
            counts: Scale::default(),
            references: Vec::new(),
            time_range: None,
            options,
            format_x: None,
        };
        resolve(input).err()
    };
    let line = |id| source(id, "Line", LayerKind::Line, Side::Primary, [Some(1.), Some(2.), Some(3.)]);
    assert!(resolve(vec![line("a"), line("b")], options()).is_none());
    assert!(resolve(vec![line("a"), line("a")], options()).is_some());
    let mut named = line("b");
    named.data[0].x = "May".into();
    assert!(resolve(vec![line("a"), named], options()).is_some());
    let unnamed = source("c", "Line", LayerKind::Line, Side::Secondary, [None; 3]);
    assert!(resolve(vec![unnamed], options()).is_some());
    assert!(resolve(vec![], options()).is_none());
    let count = |id| source(id, "Devices", LayerKind::Squares, Side::Count, [Some(1.), Some(2.5), Some(-3.)]);
    assert!(resolve(vec![count("a"), line("b")], options()).is_none());
    assert!(resolve(vec![count("a"), count("b")], options()).is_some());
    assert!(resolve(vec![count("a")], Options { horizontal: true, ..options() }).is_some());
}

/// The same content as `composite-squares.test.ts` prints, at 640 by 320 pixels.
fn devices(values: &[Option<f64>], lane: bool, with_line: bool) -> Model {
    let reading = |(index, value): (usize, &Option<f64>)| super::composite_model::Observation {
        x: hour(index as i64),
        value: *value,
        candle: None,
        paint: None,
    };
    let mut squares = source("devices", "Devices", LayerKind::Squares, Side::Count, [None; 3]);
    squares.data = values.iter().enumerate().map(reading).collect();
    squares.lane = lane;
    let mut line = source("down", "Download", LayerKind::Line, Side::Primary, [None; 3]);
    line.data = [9., 12., 10., 11.].map(Some).iter().enumerate().map(reading).collect();
    resolve(Input {
        // The squares go behind the line whatever their place in the list.
        sources: if with_line { vec![line, squares] } else { vec![squares] },
        primary: Scale::default(),
        secondary: Scale::default(),
        counts: Scale::default(),
        references: Vec::new(),
        time_range: None,
        options: Options { totals: false, ..options() },
        format_x: None,
    })
    .unwrap_or_else(|reason| panic!("{reason}"))
}

#[test]
fn squares_stand_where_the_webs_composite_chart_draws_them() {
    let few = [Some(3.), None, Some(0.), Some(6.)];
    let model = devices(&few, false, true);
    assert_eq!(model.layers[0].kind, LayerKind::Squares);
    // The counts stretch no scale.
    assert_eq!(model.primary_domain, (9., 12.));
    let plot = layout(&model, 640., 320., &[]);
    let squares = plot.squares.as_ref().expect("squares");
    assert_eq!((plot.plot_width, plot.plot_height, plot.extent, plot.left), (573., 286., 286., 42.));
    assert_eq!((squares.unit, squares.columns, squares.lane), (1., 40, false));
    assert!(close(squares.pitch, 14.325));
    let marks = geometry(&model, &plot, &[]);
    let columns = &marks.layers[0].squares;
    // Ten columns for each sample, and none where the count is missing or zero.
    assert_eq!(columns.iter().map(|column| column.squares.len()).collect::<Vec<_>>(), [[3; 10], [6; 10]].concat());
    assert!(close(columns[0].x, 1.58) && close(columns[0].squares[0].0, 274.83) && close(columns[0].squares[1].0, 260.5));

    // A lane takes the room below the line, with its own scale; hidden, it gives it back.
    let model = devices(&few, true, true);
    let plot = layout(&model, 640., 320., &[]);
    let squares = plot.squares.as_ref().expect("a lane");
    assert!(close(plot.plot_height, 165.65) && squares.named);
    let ticks: Vec<_> = squares.ticks.iter().map(|tick| tick.label.as_ref()).collect();
    assert_eq!(ticks, ["0", "2", "4", "6"]);
    assert!(close(squares.ticks[3].position, 197.65));
    assert_eq!(layout(&model, 640., 320., &["devices".into()]).plot_height, 286.);
    // A low plot keeps its line readable and leaves the lane's name to the legend.
    let low = layout(&model, 640., 84., &[]);
    assert_eq!((low.plot_height, low.extent), (29., 50.));
    assert_eq!(model.legend_label(&model.layers[0], 84., &[]), "Devices (1 square = 2)");

    // Alone they fill the plot, and the scale nothing reads goes.
    let model = devices(&few, false, false);
    let plot = layout(&model, 640., 320., &[]);
    let squares = plot.squares.as_ref().expect("squares alone");
    assert!(plot.primary_ticks.is_empty() && close(squares.pitch, 29.5) && squares.ticks.len() == 7);

    // Too many to count take a square for each twenty.
    let model = devices(&[Some(1000.), Some(990.), Some(40.), Some(1000.)], false, true);
    let plot = layout(&model, 640., 320., &[]);
    let squares = plot.squares.as_ref().expect("squares");
    assert_eq!((squares.unit, squares.columns), (20., 84));
    assert!(close(squares.pitch, 5.6078));
    assert_eq!(model.legend_label(&model.layers[0], 320., &[]), "Devices (1 square = 20)");
    // The last square of 990 is half as tall.
    let marks = geometry(&model, &plot, &[]);
    let half = &marks.layers[0].squares[21].squares;
    assert!(close(half[49].1 * 2., half[0].1));
}

struct Page {
    appearance: Appearance,
    active: Option<f64>,
    hidden: Vec<SharedString>,
    reports: usize,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let a = &self.appearance;
        let (hide, inspect) = (cx.entity().downgrade(), cx.entity().downgrade());
        let points = |values: [f64; 4]| values.into_iter().enumerate().map(|(index, value)| CompositePoint::new(index as i32, value));
        let traffic = CompositeChart::new(
            a,
            "traffic",
            "Traffic",
            [
                CompositeSeries::area("reads", "Reads", points([12., 42., 25., 53.])).gradient(true),
                CompositeSeries::line("writes", "Writes", points([5., 8., 6., 9.])).dash(CompositeDash::Dashed),
            ],
        )
        .references([CompositeReference::sample("deploy", "Deploy", 2).show_label(true)])
        .hidden_series(self.hidden.clone())
        .on_hidden_series_change(move |hidden, _, cx| {
            let _ = hide.update(cx, |page, cx| {
                page.hidden = hidden;
                cx.notify();
            });
        })
        .on_active_x_change(move |active, _, cx| {
            let _ = inspect.update(cx, |page, cx| {
                page.active = active;
                page.reports += 1;
                cx.notify();
            });
        })
        .size(CompositeChartSize::Sm);
        let empty = TimeSeries::new(a, "empty", "Nothing yet", vec![TimeSeriesDataset::new("Reads", Vec::new())]);
        let broken = CompositeChart::new(
            a,
            "broken",
            "Broken",
            [CompositeSeries::line("a", "A", points([1.; 4])), CompositeSeries::line("a", "B", points([2.; 4]))],
        );
        let bars = BarChart::new(
            a,
            "bars",
            "By project",
            [BarCategory::values("Cloud", [("reads", 10.), ("writes", 4.)]), BarCategory::values("Edge", [("reads", 30.), ("writes", 2.)])],
        )
        .compare([BarSeries::new("reads", "Reads"), BarSeries::new("writes", "Writes")])
        .column_mode(CompositeColumnMode::Stacked)
        .sort(BarSort::Descending)
        .size(BarChartSize::Sm);
        a.canvas().size_full().child(div().w_full().child(traffic).child(empty.interactive(true)).child(broken).child(bars))
    }
}

fn open() -> (HeadlessAppContext, AnyWindowHandle, Entity<Page>) {
    open_page(|appearance| Page { appearance, active: None, hidden: Vec::new(), reports: 0 })
}

fn open_page<V: Render>(page: impl FnOnce(Appearance) -> V + 'static) -> (HeadlessAppContext, AnyWindowHandle, Entity<V>) {
    let text = platform::current_platform(true).text_system();
    let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
    let (handle, view) = app.update(|cx| {
        let appearance = Appearance::initialize(cx, Scheme::Light);
        open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds { origin: point(px(0.), px(0.)), size: size(px(800.), px(1400.)) })),
                focus: false,
                show: false,
                ..Default::default()
            },
            cx,
            move |_, cx| cx.new(|_| page(appearance)),
        )
        .unwrap()
    });
    (app, handle.into(), view)
}

fn step(app: &mut HeadlessAppContext, handle: AnyWindowHandle, act: impl FnOnce(&mut Window, &mut App)) {
    app.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        act(window, cx);
    })
    .unwrap();
    app.run_until_parked();
}

fn part(id: &'static str, part: &'static str) -> ElementId {
    (ElementId::from(id), part).into()
}

#[test]
fn the_pointer_the_keyboard_and_the_legend_inspect_one_chart() {
    let (mut app, handle, page) = open();
    step(&mut app, handle, |window, cx| {
        let plot = window.find(part("traffic", "plot"));
        assert_eq!(plot.label(), Some("Explore Traffic"));
        assert_eq!(plot.value(), Some("3. Reads: 53. Writes: 9"));
        assert!(window.find("broken").bounds().size.height > px(0.), "a chart with bad data keeps its place");
        assert!(window.find("empty").bounds().size.height > px(0.), "an empty series still draws");
        window.click_at(part("traffic", "plot"), point(px(60.), px(40.)), cx);
    });
    step(&mut app, handle, |window, _| {
        assert_eq!(window.find(part("traffic", "plot")).value(), Some("0. Reads: 12. Writes: 5"));
        assert!(window.try_find(part("traffic", "tooltip")).is_some(), "the readings stand beside the pointer");
        assert!(window.try_find(part("bars", "tooltip")).is_none());
    });
    for (key, reading) in [("right", "1. Reads: 42. Writes: 8"), ("end", "3. Reads: 53. Writes: 9"), ("left", "2. Reads: 25. Writes: 6")] {
        step(&mut app, handle, |window, cx| window.press(key, cx));
        step(&mut app, handle, |window, _| assert_eq!(window.find(part("traffic", "plot")).value(), Some(reading), "{key}"));
    }
    // The keyboard's sample has the same tooltip, inside the window.
    step(&mut app, handle, |window, _| {
        let tip = window.find(part("traffic", "tooltip")).bounds();
        assert!(tip.left() >= px(0.) && tip.top() >= px(0.) && tip.right() <= px(800.));
    });
    assert_eq!(app.update(|cx| page.read(cx).active), Some(2.));
    step(&mut app, handle, |window, cx| window.click(part("traffic", "series-writes"), cx));
    step(&mut app, handle, |window, _| assert_eq!(window.find(part("traffic", "plot")).value(), Some("2. Reads: 25")));
    assert_eq!(app.update(|cx| page.read(cx).hidden.clone()), [SharedString::from("writes")]);
    step(&mut app, handle, |window, cx| {
        window.click(part("traffic", "maximize"), cx);
    });
    step(&mut app, handle, |window, _| {
        let detail = window.find(part("traffic", "detail-plot"));
        assert_eq!(detail.value(), Some("2. Reads: 25"));
        assert!(detail.bounds().size.height > window.find(part("traffic", "plot")).bounds().size.height);
    });
}

/// Charts beside a list of the same values, and charts that write their readings in a corner.
struct Bare(Appearance);

impl Render for Bare {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let a = &self.0;
        let bars = |id: &'static str| {
            BarChart::new(a, id, "By project", [BarCategory::new("Cloud", 10.), BarCategory::new("Edge", 30.)]).size(BarChartSize::Sm)
        };
        let points = |values: [f64; 4]| values.into_iter().enumerate().map(|(index, value)| CompositePoint::new(index as i32, value));
        let corner = CompositeChart::new(a, "corner", "Traffic", [CompositeSeries::line("reads", "Reads", points([12., 42., 25., 53.]))])
            .readout(ChartReadout::Overlay)
            .size(CompositeChartSize::Sm);
        let time = |id: &'static str| TimeSeries::new(
            a,
            id,
            "Requests",
            vec![TimeSeriesDataset::new("Reads", (0..4).map(|index| TimeSeriesPoint::new(MIDNIGHT + index * HOUR, index as f64)))],
        )
        .interactive(true);
        a.canvas().size_full().child(
            div()
                .w_full()
                .child(bars("bare").data_table(false))
                .child(bars("usual"))
                .child(corner)
                .child(time("corner-time").readout(ChartReadout::Overlay))
                .child(time("time")),
        )
    }
}

#[test]
fn a_chart_can_leave_its_table_out_and_its_readings_in_one_place() {
    let (mut app, handle, _) = open_page(Bare);
    step(&mut app, handle, |window, cx| {
        assert!(window.try_find(part("usual", "explore")).is_some());
        assert!(window.try_find(part("bare", "explore")).is_none(), "no data button without a table");
        // Maximize takes the corner the data button would have had.
        let end = |id| window.find(id).bounds().right();
        assert_eq!(end(part("bare", "maximize")), end(part("usual", "explore")));
        window.click(part("corner", "plot"), cx);
    });
    step(&mut app, handle, |window, cx| {
        assert!(window.find(part("corner", "plot")).value().is_some_and(|value| value.contains("Reads")));
        assert!(window.try_find(part("corner", "tooltip")).is_none(), "the corner holds the readings already");
        window.click("time", cx);
    });
    step(&mut app, handle, |window, cx| {
        assert!(window.try_find(part("time", "tooltip")).is_some());
        window.click("corner-time", cx);
    });
    step(&mut app, handle, |window, _| assert!(window.try_find(part("corner-time", "tooltip")).is_none()));
}

#[test]
fn compared_bars_sort_by_their_sum_and_read_each_series() {
    let (mut app, handle, _) = open();
    step(&mut app, handle, |window, cx| {
        assert_eq!(window.find(part("bars", "plot")).value(), Some("Cloud. Reads: 10. Writes: 4"));
        window.click(part("bars", "plot"), cx);
        window.press("home", cx);
    });
    step(&mut app, handle, |window, cx| {
        assert_eq!(window.find(part("bars", "plot")).value(), Some("Edge. Reads: 30. Writes: 2"));
        window.click(part("bars", "explore"), cx);
    });
    step(&mut app, handle, |window, _| {
        assert_eq!(window.find(part("bars", "explore")).expanded(), Some(true));
    });
}

/// The devices online behind their traffic, and in a lane that fills a panel.
struct Online(Appearance);

impl Render for Online {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let a = &self.0;
        let points = |values: [f64; 4]| values.into_iter().enumerate().map(|(index, value)| CompositePoint::new(index as i32, value));
        let layers = || {
            let devices = CompositeSeries::squares("devices", "Devices", points([30., 12., 2.5, 26.]));
            [CompositeSeries::line("down", "Download", points([12., 42., 25., 53.])), devices.format(|count| format!("{count} online").into())]
        };
        let [line, squares] = layers();
        a.canvas().size_full().child(
            div()
                .w_full()
                .child(CompositeChart::new(a, "behind", "Traffic", layers()).size(CompositeChartSize::Xs))
                .child(div().h(px(420.)).flex().flex_col().child(CompositeChart::new(a, "lane", "Traffic", [line, squares.lane()]).fill_height())),
        )
    }
}

#[test]
fn squares_read_their_counts_and_say_what_one_stands_for() {
    let (mut app, handle, _) = open_page(Online);
    step(&mut app, handle, |window, _| {
        // Squares come first, wherever they are in the list.
        assert_eq!(window.find(part("behind", "plot")).value(), Some("3. Devices: 26 online. Download: 53"));
        assert_eq!(window.find(part("behind", "series-devices")).label(), Some("Devices (1 square = 5)"));
    });
    // A chart that fills its panel knows its height after the first frame.
    step(&mut app, handle, |window, cx| {
        assert_eq!(window.find(part("lane", "series-devices")).label(), Some("Devices"));
        window.click_at(part("lane", "plot"), point(px(60.), px(40.)), cx);
    });
    for (key, reading) in [("right", "1. Devices: 12 online. Download: 42"), ("right", "2. Devices: No sample. Download: 25")] {
        step(&mut app, handle, |window, cx| window.press(key, cx));
        step(&mut app, handle, |window, _| assert_eq!(window.find(part("lane", "plot")).value(), Some(reading), "{key}"));
    }
    step(&mut app, handle, |window, cx| window.click(part("lane", "series-devices"), cx));
    step(&mut app, handle, |window, _| assert_eq!(window.find(part("lane", "plot")).value(), Some("2. Download: 25")));
}
