//! What the charts paint. Each test renders a component and measures its marks,
//! so a length that does not follow its value fails here.

use gpui_kit::test::TestWindowExt;
use gpui_kit::{
    AnyElement, AppContext, Bounds, Context, HeadlessAppContext, IntoElement, ParentElement,
    Render, Styled, Window, WindowBounds, WindowOptions, div, point, px, size,
};
use reddb_design_system_gpui::gpui as gpui_kit;
use reddb_design_system_gpui::{
    DesignSystemBundle,
    base::{Appearance, AspectRatio, Scheme},
    data::{
        DumbbellChart, DumbbellItem, FlameGraph, FlameNode, FunnelChart,
        DenseChartSize, FunnelStage, MetricChart, StateTimeline,
        StateTimelineRow, StateTimelineSegment, TimeSeriesDataset, TimeSeriesPoint,
    },
};
use std::sync::Arc;

struct Surface<F> {
    appearance: Appearance,
    build: F,
}

impl<F: Fn(&Appearance) -> AnyElement + 'static> Render for Surface<F> {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .bg(self.appearance.palette().canvas.gpui())
            .child((self.build)(&self.appearance))
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Mark {
    left: f32,
    top: f32,
    width: f32,
    height: f32,
}

impl Mark {
    fn right(self) -> f32 {
        self.left + self.width
    }
    fn bottom(self) -> f32 {
        self.top + self.height
    }
}

struct Painted {
    /// Every filled shape that is not a surface, in paint order.
    marks: Vec<Mark>,
    /// The sunken tracks the marks are drawn on.
    tracks: Vec<Mark>,
}

/// Paints one component in a 900 px wide window.
fn paint(build: impl Fn(&Appearance) -> AnyElement + 'static) -> Painted {
    let text = gpui_kit::platform::current_platform(true).text_system();
    let mut app =
        HeadlessAppContext::with_asset_source(text, Arc::new(reddb_design_system_gpui::Assets));
    let (handle, appearance) = app.update(|cx| {
        let appearance =
            Appearance::install(cx, Scheme::Dark, DesignSystemBundle::bundled()).unwrap();
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds {
                origin: point(px(0.), px(0.)),
                size: size(px(900.), px(700.)),
            })),
            focus: false,
            show: false,
            ..Default::default()
        };
        let surface = appearance.clone();
        let (handle, _) = gpui_kit::open_window(options, cx, |_, cx| {
            cx.new(|_| Surface {
                appearance: surface,
                build,
            })
        })
        .unwrap();
        (handle, appearance)
    });
    app.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        let palette = appearance.palette();
        let sunken = palette.sunken.gpui();
        let surfaces = [palette.canvas.gpui(), palette.raised.gpui(), sunken];
        let scale = window.scale_factor();
        let mut painted = Painted {
            marks: Vec::new(),
            tracks: Vec::new(),
        };
        for quad in window.painted_quads() {
            let Some(fill) = quad.background.as_solid() else {
                continue;
            };
            let mark = Mark {
                left: quad.bounds.left().as_f32() / scale,
                top: quad.bounds.top().as_f32() / scale,
                width: quad.bounds.size.width.as_f32() / scale,
                height: quad.bounds.size.height.as_f32() / scale,
            };
            let shapes = if fill == sunken {
                &mut painted.tracks
            } else if fill.a > 0. && !surfaces.contains(&fill) {
                &mut painted.marks
            } else {
                continue;
            };
            // A rounded shape is painted in several pieces that report the same bounds.
            if shapes.last() != Some(&mark) {
                shapes.push(mark);
            }
        }
        painted
    })
    .unwrap()
}

#[track_caller]
fn near(got: f32, expected: f32) {
    assert!((got - expected).abs() <= 1.5, "{got} is not {expected}");
}

#[test]
fn a_funnel_is_as_tall_as_its_stages() {
    let height = |size: DenseChartSize| {
        let painted = paint(move |a| {
            let stages = vec![FunnelStage::new("visited", "Visited", 10_000.), FunnelStage::new("paid", "Paid", 100.)];
            FunnelChart::new(a, "funnel", stages).size(size).into_any_element()
        });
        painted.tracks[0].height
    };
    // The installed Density's md control is 28px, and a stage is never under a 24px target.
    near(height(DenseChartSize::Xs), 24. * 2.);
    near(height(DenseChartSize::Md), 36. * 2.);
    near(height(DenseChartSize::Xl), 62. * 2.);
}

#[test]
fn state_rows_share_one_time_axis() {
    let segment = |start: f64, end: f64, state: &'static str| StateTimelineSegment::new(start, end, state);
    let row = |id: &'static str, segments| StateTimelineRow {
        id: id.into(),
        label: id.into(),
        segments,
    };
    let painted = paint(move |a| {
        StateTimeline::new(
            a,
            "states",
            vec![
                row("a", vec![segment(0., 100., "healthy")]),
                row(
                    "b",
                    vec![
                        segment(50., 60., "unhealthy"),
                        segment(90., 100., "healthy"),
                    ],
                ),
            ],
        )
        .into_any_element()
    });
    let [whole, middle, last] = painted.marks[..] else {
        panic!("{:?}", painted.marks)
    };
    near(middle.left, whole.left + whole.width * 0.5);
    near(middle.width, whole.width * 0.1);
    near(last.right(), whole.right());
    // As on the web: a 24px track, its segments inset 2px top and bottom.
    let track = painted.tracks[0];
    near(track.height, 24.);
    near(whole.top, track.top + 2.);
    near(whole.bottom(), track.bottom() - 2.);
}

#[test]
fn a_column_below_zero_hangs_from_the_zero_line() {
    let painted = paint(|a| {
        let net = [(0, 100.), (1, 0.), (2, -50.)].map(|(t, v)| TimeSeriesPoint::new(t, v));
        MetricChart::new(a, "net", "Net", [TimeSeriesDataset::new("Net", net)])
            .expandable(false)
            .into_any_element()
    });
    // The columns paint before the legend's swatch.
    let [high, low, ..] = painted.marks[..] else {
        panic!("{:?}", painted.marks)
    };
    near(low.top, high.bottom());
    near(low.height, high.height * 0.5);
    assert!(low.left > high.right(), "zero keeps its empty slot");
}

#[test]
fn a_dumbbell_connector_is_as_long_as_the_change() {
    let item = |id: &'static str, before: f64, after: f64| DumbbellItem {
        id: id.into(),
        label: id.into(),
        before,
        after,
    };
    let painted = paint(move |a| {
        DumbbellChart::new(
            a,
            "change",
            vec![item("wide", 0., 100.), item("narrow", 50., 60.)],
        )
        .into_any_element()
    });
    let connectors: Vec<Mark> = painted
        .marks
        .iter()
        .copied()
        // Between the axis, one pixel tall, and the dots.
        .filter(|mark| mark.height > 1.5 && mark.height < 5.)
        .collect();
    let [wide, narrow] = connectors[..] else {
        panic!("{:?}", painted.marks)
    };
    near(narrow.width, wide.width * 0.1);
    near(narrow.left, wide.left + wide.width * 0.5);
}

#[test]
fn a_flame_frame_starts_under_its_parent() {
    let node = |id: &'static str, value: f64, children: Vec<FlameNode>| FlameNode::new(id, id, value).children(children);
    let painted = paint(move |a| {
        let late = node("late", 60., vec![node("inner", 60., vec![])]);
        FlameGraph::new(
            a,
            "flame",
            node("root", 100., vec![node("early", 40., vec![]), late]),
        )
        .into_any_element()
    });
    // Over the stack stands its ruler, 16px tall. The lines behind it are a pixel wide, and what
    // a frame spends in itself two tall.
    let frames: Vec<Mark> = painted.marks.iter().copied().filter(|mark| mark.width > 2. && mark.height > 20.).collect();
    let [root, early, late, inner] = frames[..] else {
        panic!("{:?}", painted.marks)
    };
    near(early.width, root.width * 0.4);
    near(late.left, early.right());
    near(inner.left, late.left);
    near(inner.width, late.width);
}

#[test]
fn an_aspect_ratio_box_keeps_its_ratio_without_a_width() {
    let painted = paint(|a| {
        let fill = a.palette().primary.gpui();
        div()
            .w(px(320.))
            .child(AspectRatio::new(2.).child(div().size_full().bg(fill)))
            .into_any_element()
    });
    let [frame] = painted.marks[..] else {
        panic!("{:?}", painted.marks)
    };
    near(frame.width, 320.);
    near(frame.height, 160.);
}
