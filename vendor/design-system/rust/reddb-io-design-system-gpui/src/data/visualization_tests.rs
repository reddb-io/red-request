//! How a framed visualization is used: the pointer, the keyboard, the legend and the table
//! select one mark, and data that contradicts itself keeps its place.
use super::*;
use crate::{Appearance, Scheme};
use gpui_kit::{
    AnyWindowHandle, App, AppContext as _, Bounds, Context, ElementId, Entity, HeadlessAppContext, IntoElement,
    ParentElement as _, Render, SharedString, Styled as _, Window, WindowBounds, WindowOptions, div, open_window,
    platform, point, px, size, test::TestWindowExt as _,
};
use std::sync::Arc;

struct Page {
    appearance: Appearance,
    selected: Vec<SharedString>,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let a = &self.appearance;
        let page = cx.entity().downgrade();
        // A 200 × 200 plane: 44 px of value labels, then 136 px of plot from 0 to 100.
        let plane = Quadrant::new(
            a,
            "plane",
            "Ideas",
            [QuadrantPoint::new("low", "Low", 25., 25.), QuadrantPoint::new("high", "High", 75., 75.)],
        )
        .width(px(200.))
        .height(px(200.))
        .on_selected_change(move |id, _, cx| {
            let _ = page.update(cx, |page, cx| {
                page.selected.push(id);
                cx.notify();
            });
        });
        let radar = Radar::new(
            a,
            "radar",
            "Engines",
            [RadarAxis::new("r", "Reads"), RadarAxis::new("w", "Writes"), RadarAxis::new("s", "Scans")],
            [
                RadarSeries::new("new", "New", [("r", 90.), ("w", 80.), ("s", 70.)]),
                RadarSeries::new("old", "Old", [("r", Some(40.)), ("w", None), ("s", Some(30.))]),
            ],
        )
        .size(VisualizationSize::Xl)
        .width(px(600.));
        let still = Scatter::new(a, "still", "Still", [ScatterPoint::new("a", "A", 1., 2.)]).interactive(false).height(px(120.));
        let circle = Sankey::new(
            a,
            "circle",
            "Circle",
            [SankeyNode::new("a", "A"), SankeyNode::new("b", "B")],
            [SankeyLink::new("ab", "There", "a", "b", 1.), SankeyLink::new("ba", "Back", "b", "a", 1.)],
        );
        a.canvas().size_full().child(div().w_full().child(plane).child(radar).child(still).child(circle))
    }
}

/// One diagram of each kind, one under the other.
struct Diagrams(Appearance);

impl Render for Diagrams {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let a = &self.0;
        let step = |id: &'static str| DiagramNode::new(id, id);
        let flow = Diagram::new(a, "flow", "Flow", [step("cart"), step("paid")], [DiagramEdge::new("pay", "Pay", "cart", "paid")]);
        let calls = SequenceDiagram::new(
            a,
            "calls",
            "Calls",
            [SequenceParticipant::new("api", "API"), SequenceParticipant::new("db", "Store")],
            [SequenceMessage::new("read", "Read", "api", "db"), SequenceMessage::new("plan", "Plan", "db", "db")],
        )
        .size(VisualizationSize::Sm);
        let table = |id: &'static str| SchemaEntity::new(id, id, (0..9).map(|n| SchemaField::new(n.to_string(), n.to_string(), "text")));
        let tables = SchemaDiagram::new(a, "tables", "Tables", [table("users"), table("orders")], [SchemaRelation::new("buys", "Buys", "users", "orders")])
            .size(VisualizationSize::Sm);
        let layers = ExplodedLayers::new(a, "layers", "Layers", [ExplodedLayer::new("top", "Top"), ExplodedLayer::new("base", "Base")]).size(VisualizationSize::Sm);
        let broken = Diagram::new(a, "broken", "Broken", [step("cart")], [DiagramEdge::new("pay", "Pay", "cart", "gone")]);
        a.canvas().size_full().child(div().w_full().child(flow).child(calls).child(tables).child(layers).child(broken))
    }
}

fn open() -> (HeadlessAppContext, AnyWindowHandle, Entity<Page>) {
    open_view(|appearance| Page { appearance, selected: Vec::new() })
}

fn open_view<V: Render>(build: impl FnOnce(Appearance) -> V + 'static) -> (HeadlessAppContext, AnyWindowHandle, Entity<V>) {
    let text = platform::current_platform(true).text_system();
    let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
    let (handle, view) = app.update(|cx| {
        let appearance = Appearance::initialize(cx, Scheme::Light);
        // A scene follows nothing under reduced motion, which Appearance reads from the host.
        cx.set_reduce_motion(false);
        open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds { origin: point(px(0.), px(0.)), size: size(px(800.), px(1400.)) })),
                focus: false,
                show: false,
                ..Default::default()
            },
            cx,
            move |_, cx| cx.new(|_| build(appearance)),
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

fn part(id: impl Into<SharedString>, part: &'static str) -> ElementId {
    (ElementId::from(id.into()), part).into()
}

fn pressed(window: &mut Window, id: &'static str, name: &'static str) -> bool {
    window.find(part(id, name)).checked() == Some(true)
}

#[test]
fn the_pointer_the_keyboard_the_legend_and_the_table_select_one_mark() {
    let (mut app, handle, page) = open();
    // The first frame measures the drawing, the second one places its marks.
    step(&mut app, handle, |window, _| {
        // Twenty rows would leave an empty band under a radar 600 pixels wide.
        let radar = window.find(part("radar", "stage")).bounds().size;
        assert!((radar.height.as_f32() - super::radar::radar_height(3, 600., 6)).abs() < 1., "{radar:?}");
    });
    step(&mut app, handle, |window, cx| {
        assert_eq!(window.find(part("plane", "mark-high")).label(), Some("High · x: 75 · y: 75"));
        let (stage, mark) = (window.find(part("plane", "stage")).bounds(), window.find(part("plane", "mark-high")).bounds());
        window.click_at(part("plane", "stage"), mark.origin - stage.origin, cx);
    });
    step(&mut app, handle, |window, cx| {
        assert!(pressed(window, "plane", "mark-high") && !pressed(window, "plane", "mark-low"));
        // Between the marks there is nothing to select.
        window.click_at(part("plane", "stage"), point(px(120.), px(150.)), cx);
        window.press("tab", cx);
        window.click(part("plane", "explore"), cx);
    });
    step(&mut app, handle, |window, cx| window.click(part("plane", "row-low"), cx));
    step(&mut app, handle, |window, cx| {
        assert!(pressed(window, "plane", "mark-low"));
        window.click(part("radar", "legend-old"), cx);
    });
    step(&mut app, handle, |window, _| {
        assert!(pressed(window, "radar", "mark-old") && pressed(window, "radar", "legend-old"));
        assert_eq!(window.find(part("radar", "mark-old")).label(), Some("Reads: 40 · Writes: unavailable · Scans: 30"));
        // A still figure names its marks without offering them.
        assert_eq!(window.find(part("still", "mark-a")).checked(), None);
        assert!(window.find("circle").bounds().size.height > px(0.), "a flow in a circle keeps its place");
    });
    let selected: Vec<String> = app.update(|cx| page.read(cx).selected.iter().map(ToString::to_string).collect());
    assert_eq!(selected, ["high", "low"]);
}

#[test]
fn a_diagram_selects_its_lines_beside_them_and_is_as_tall_as_its_content() {
    let (mut app, handle, view) = open_view(Diagrams);
    step(&mut app, handle, |_, _| {});
    step(&mut app, handle, |window, cx| {
        let stage = window.find(part("flow", "stage")).bounds();
        let centre = |name: &'static str| window.find(part("flow", name)).bounds().center();
        // Eight pixels under a line that is one pixel wide.
        let between = point((centre("mark-cart").x + centre("mark-paid").x) / 2., centre("mark-cart").y + px(8.));
        window.click_at(part("flow", "stage"), between - stage.origin, cx);
        assert_eq!(window.find(part("calls", "mark-plan")).label(), Some("Plan: db to db"));
        // Two messages take their own height, and two tables of nine fields theirs.
        let unit = view.read(cx).0.spatial().control_height_md().as_f32();
        let calls = window.find(part("calls", "stage")).bounds().size.height.as_f32();
        let scale = window.scale_factor();
        let height = 90. + 1.5 * (unit * 1.6 * 0.8).max(24.);
        assert_eq!(calls, (height * scale).round() / scale);
        let stage = window.find(part("tables", "stage")).bounds();
        let card = window.find(part("tables", "mark-users")).bounds().center().y - stage.origin.y;
        assert!((stage.size.height - card * 2.).abs() < px(1.), "the same room above the tables and below them");
        assert!(window.find("broken").bounds().size.height > px(0.), "an arrow to nowhere keeps its place");
    });
    step(&mut app, handle, |window, cx| {
        assert!(pressed(window, "flow", "mark-pay") && !pressed(window, "flow", "mark-cart"));
        let (stage, base) = (window.find(part("layers", "stage")).bounds(), window.find(part("layers", "mark-base")).bounds());
        window.click_at(part("layers", "stage"), base.origin - stage.origin, cx);
    });
    step(&mut app, handle, |window, _| assert!(pressed(window, "layers", "mark-base")));
}

/// A bare viewport, a scene with labels and something to follow, and a workflow.
struct Scenes {
    appearance: Appearance,
    selected: SharedString,
    views: Vec<PanZoomView>,
    following: Vec<(bool, SceneFollowReason)>,
}

impl Render for Scenes {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let a = &self.appearance;
        let page = cx.entity().downgrade();
        let (views, following, labels) = (page.clone(), page.clone(), page.clone());
        let bare = PanZoomViewport::new(a, "bare", "Canvas", 200., 100., |view, _, _| div().size(px(40. * view.scale)))
            .size(VisualizationSize::Sm)
            .on_view_change(move |view, _, cx| {
                let _ = views.update(cx, |page, _| page.views.push(view));
            });
        let scene = SceneViewport::new(a, "scene", "Scene", 400., 200., |_, _, _| div())
            .size(VisualizationSize::Sm)
            .follow(SceneBounds::new(0., 0., 100., 50.))
            .on_following_change(move |on, reason, _, cx| {
                let _ = following.update(cx, |page, _| page.following.push((on, reason)));
            })
            .annotations([
                SceneAnnotation::new("near", "Near", 200., 100.),
                SceneAnnotation::new("under", "Under", 201., 101.),
                SceneAnnotation::new("off", "Off", 900., 100.),
            ])
            .on_annotation_select(move |id, _, cx| {
                let _ = labels.update(cx, |page, cx| {
                    page.selected = id;
                    cx.notify();
                });
            });
        let task = |id: &'static str| WorkflowNode::new(id, id, "waiting");
        let data = WorkflowData::new([task("read"), task("load")], [WorkflowEdge::new("rows", "Rows", "read", "load")]);
        let flow = WorkflowDiagram::new(a, "flow", "Import", data)
            .size(VisualizationSize::Sm)
            .interactive(true)
            .selected(self.selected.clone())
            .on_selected_change(move |id, _, cx| {
                let _ = page.update(cx, |page, cx| {
                    page.selected = id;
                    cx.notify();
                });
            });
        a.canvas().size_full().child(div().w_full().child(bare).child(scene).child(flow))
    }
}

#[test]
fn a_viewport_moves_with_the_pointer_and_the_keys_and_selects_what_it_shows() {
    let (mut app, handle, page) = open_view(|appearance| Scenes {
        appearance,
        selected: SharedString::default(),
        views: Vec::new(),
        following: Vec::new(),
    });
    step(&mut app, handle, |_, _| {});
    let inner = |id: &'static str, name: &'static str| -> ElementId { (part(id, "scene"), name).into() };
    step(&mut app, handle, |window, cx| {
        let middle = window.find("bare").bounds().center();
        window.drag(middle, middle + point(px(30.), px(12.)), cx);
    });
    step(&mut app, handle, |window, cx| window.press("=", cx));
    step(&mut app, handle, |window, cx| window.press("home", cx));
    let views = app.update(|cx| page.read(cx).views.clone());
    let (fit, zoomed, last) = (views[0], views[views.len() - 2], *views.last().unwrap());
    let dragged = views[views.len() - 3];
    let near = |a: f32, b: f32| (a - b).abs() < 0.01;
    assert!(near(dragged.x, fit.x + 30.) && near(dragged.y, fit.y + 12.) && dragged.scale == fit.scale, "{views:?}");
    assert!(near(zoomed.scale, fit.scale * 1.2), "{views:?}");
    assert_eq!(last, fit);

    step(&mut app, handle, |window, cx| {
        // The second label would cover the first, and the third is not in sight.
        assert!(window.try_find(part("scene", "annotation-under")).is_none());
        assert!(window.try_find(part("scene", "annotation-off")).is_none());
        window.click(part("scene", "annotation-near"), cx);
        window.click(part("scene", "following"), cx);
    });
    step(&mut app, handle, |window, cx| {
        let corner = window.find("scene").bounds().origin + point(px(20.), px(20.));
        window.drag(corner, corner + point(px(10.), px(0.)), cx);
        // A task answers over its whole card, a channel beside its line.
        let (view, task) = (window.find(part("flow", "scene")).bounds(), window.find(inner("flow", "mark-load")).bounds());
        window.click_at(part("flow", "scene"), task.origin - view.origin, cx);
    });
    app.update(|cx| {
        let page = page.read(cx);
        assert_eq!(page.selected, "load");
        assert_eq!(page.following, [(true, SceneFollowReason::Control), (false, SceneFollowReason::Navigate)]);
    });
    step(&mut app, handle, |window, cx| {
        assert_eq!(window.find(inner("flow", "mark-load")).checked(), Some(true));
        window.click(part("flow", "explore"), cx);
    });
    step(&mut app, handle, |window, cx| window.click(part("flow", "row-rows"), cx));
    step(&mut app, handle, |window, _| {
        assert_eq!(window.find(part("flow", "row-rows")).checked(), Some(true));
        assert_eq!(window.find(inner("flow", "mark-rows")).label(), Some("Rows: read to load"));
    });
}

/// A schedule, a trace, a matrix, a division and a balance at one size each.
struct Structures(Appearance);

const SIZES: [VisualizationSize; 5] =
    [VisualizationSize::Xs, VisualizationSize::Sm, VisualizationSize::Md, VisualizationSize::Lg, VisualizationSize::Xl];

const STRUCTURES: [&str; 5] = ["plan", "trace", "matrix", "tree", "money"];

fn structure(a: &Appearance, name: &str, size: VisualizationSize) -> gpui_kit::AnyElement {
    let id = SharedString::from(format!("{name}-{size:?}"));
    let spans = || {
        [
            TimeInterval::new("request", "Request", 0., 100.).attribute("Region", "sa-east-1").description("The whole of it."),
            TimeInterval::new("sql", "Query", 20., 80.).parent("request").tone(crate::base::Tone::Danger),
            TimeInterval::new("rows", "Rows", 80., 95.).parent("request").dependencies(["sql"]),
        ]
    };
    let axis = |id: &'static str| MatrixAxis::new(id, id);
    match name {
        "plan" => Gantt::new(a, id, "Plan", spans())
            .markers([ScheduleMarker::new("now", "Now", 50.)])
            .windows([ScheduleWindow::new("freeze", "Freeze", 60., 70.)])
            .size(size)
            .into_any_element(),
        "trace" => TraceWaterfall::new(a, id, "Trace", spans()).size(size).into_any_element(),
        "matrix" => MatrixHeatmap::new(
            a,
            id,
            "Failures",
            [axis("api"), axis("query")],
            [axis("monday"), axis("tuesday")],
            [
                MatrixCell::new("one", "One", "api", "monday", 4.),
                MatrixCell::new("two", "Two", "query", "monday", None),
                MatrixCell::new("three", "Three", "query", "tuesday", 9.),
            ],
        )
        .size(size)
        .into_any_element(),
        "tree" => {
            let parts = [TreemapNode::new("a", "Primary").value(3.), TreemapNode::new("b", "Replicas").value(1.)];
            Treemap::new(a, id, "Cost", TreemapNode::new("all", "All").children(parts)).size(size).into_any_element()
        }
        _ => {
            let steps = [WaterfallStep::total("base", "Base", 90.), WaterfallStep::new("up", "Up", 30.)];
            Waterfall::new(a, id, "Money", steps).size(size).into_any_element()
        }
    }
}

impl Render for Structures {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let a = &self.0;
        // The medium ones stand first, inside the window.
        let order = [2, 0, 1, 3, 4].map(|index| SIZES[index]);
        let charts = order.into_iter().flat_map(|size| STRUCTURES.map(|name| structure(a, name, size)));
        a.canvas().w_full().child(div().w(px(600.)).flex().flex_col().children(charts))
    }
}

#[test]
fn a_structure_is_taller_at_each_size_and_opens_what_it_holds() {
    let (mut app, handle, _) = open_view(Structures);
    step(&mut app, handle, |_, _| {});
    step(&mut app, handle, |window, cx| {
        for name in STRUCTURES {
            let heights = SIZES.map(|size| window.find(part(format!("{name}-{size:?}"), "stage")).bounds().size.height.as_f32());
            assert!(heights.windows(2).all(|pair| pair[1] > pair[0]), "{name}: {heights:?}");
        }
        // Nothing was read there, so there is nothing to select.
        assert_eq!(window.find(part("matrix-Md", "mark-[\"api\",\"tuesday\"]")).label(), Some("api / tuesday: Unavailable"));
        assert_eq!(window.find(part("matrix-Md", "mark-[\"api\",\"tuesday\"]")).checked(), None);
        assert_eq!(window.find(part("matrix-Md", "mark-one")).checked(), Some(false));
        assert_eq!(window.find(part("money-Md", "mark-up")).label(), Some("Up · Change: +30 · Balance: 120"));
        assert!(window.try_find(part("plan-Md", "details")).is_none() && window.try_find(part("plan-Md", "references")).is_some());
        let (stage, bar) = (window.find(part("plan-Md", "stage")).bounds(), window.find(part("plan-Md", "mark-request")).bounds());
        window.click_at(part("plan-Md", "stage"), bar.center() - stage.origin, cx);
    });
    step(&mut app, handle, |window, cx| {
        assert!(pressed(window, "plan-Md", "mark-request"));
        assert_eq!(window.find(part("plan-Md", "details")).label(), Some("Request details"));
        assert!(window.try_find(part("plan-Md", "position")).is_none(), "the whole is in view");
        window.click(part("plan-Md", "collapse-request"), cx);
    });
    step(&mut app, handle, |window, cx| {
        assert!(window.try_find(part("plan-Md", "mark-sql")).is_none());
        window.click(part("plan-Md", "collapse-request"), cx);
        window.click(part("plan-Md", "zoom"), cx);
        window.press("right", cx);
    });
    step(&mut app, handle, |window, _| {
        assert!(window.try_find(part("plan-Md", "mark-sql")).is_some());
        assert!(window.try_find(part("plan-Md", "position")).is_some(), "a part of it is in view");
    });
}
