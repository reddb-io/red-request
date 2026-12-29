use super::skeleton_drawing::{Mark, Metrics, Rows, marks};
use crate::base::{FieldSize, Skeleton, SkeletonShape, status_size_tests as sizes};
use crate::{Appearance, Density, MotionLevel, Scheme};
use gpui_kit::test::TestQueryExt as _;
use gpui_kit::{
    AppContext as _, Bounds, Context, HeadlessAppContext, IntoElement, ParentElement as _, Render,
    SharedString, Styled as _, Window, WindowBounds, WindowOptions, div, open_window, platform, point, px, size,
    test::TestWindowExt as _,
};
use std::sync::Arc;

struct Stage {
    appearance: Appearance,
}

impl Render for Stage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let a = &self.appearance;
        a.canvas()
            .size_full()
            .flex()
            .flex_col()
            .gap_4()
            .child(Skeleton::new(a, "line"))
            .child(Skeleton::new(a, "table").shape(SkeletonShape::Table).rows(2).columns(3).label("Loading rows"))
            .child(Skeleton::new(a, "kpi").shape(SkeletonShape::Kpi))
            .child(Skeleton::new(a, "pie").shape(SkeletonShape::Pie))
            .child(
                div()
                    .h(px(200.))
                    .flex_none()
                    .flex()
                    .flex_col()
                    .child(div().h(px(40.)).flex_none())
                    .child(Skeleton::new(a, "filled").shape(SkeletonShape::List).fill()),
            )
    }
}

// The web's Skeleton (kits/base/src/core/skeleton.ts): a text line on the 3xs
// control step; a table silhouette reserves a header and `rows` table rows, and a label makes it announce the loading.
#[test]
fn a_line_and_a_table_reserve_the_web_heights_and_a_label_announces() {
    let text = platform::current_platform(true).text_system();
    let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
    let (handle, spatial) = app.update(|cx| {
        let appearance = Appearance::initialize(cx, Scheme::Light);
        let spatial = appearance.spatial();
        let handle = open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds {
                    origin: point(px(0.), px(0.)),
                    size: size(px(480.), px(900.)),
                })),
                focus: false,
                show: false,
                ..Default::default()
            },
            cx,
            |_, cx| cx.new(|_| Stage { appearance }),
        )
        .unwrap()
        .0;
        (handle, spatial)
    });
    app.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find("line").bounds().size.height, spatial.control_height_3xs());
        assert_eq!(window.find("table").bounds().size.height, spatial.table_row() * 3.);
        assert!(window.try_find_by_label("Loading rows").is_some());
        // A drawn format reserves its md rows (five for a KPI); a round one is
        // square, up to eight md controls wide.
        assert_eq!(window.find("kpi").bounds().size.height, spatial.control_height_md() * 5.);
        let pie = window.find("pie").bounds().size;
        assert_eq!(pie.width, pie.height);
        assert_eq!(pie.width, spatial.control_height_md() * 8.);
        // Filling takes what its parent has left, instead of a number of rows.
        assert_eq!(window.find("filled").bounds().size.height, px(160.));
    })
    .unwrap();
}

const PRIMITIVES: [(&str, SkeletonShape); 5] = [
    ("line", SkeletonShape::Text),
    ("rectangle", SkeletonShape::Rectangle),
    ("list", SkeletonShape::List),
    ("table", SkeletonShape::Table),
    ("chart", SkeletonShape::Area),
];

fn at(name: &str, i: usize) -> SharedString {
    format!("{name}-{i}").into()
}

/// The primitives, a list, a table and a chart at every size.
struct Sizes(Appearance);

impl Render for Sizes {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let a = &self.0;
        div().size_full().flex().flex_wrap().items_start().children(sizes::SIZES.iter().enumerate().map(|(i, &size)| {
            div()
                .w(px(200.))
                .flex_none()
                .children(PRIMITIVES.map(|(name, shape)| Skeleton::new(a, at(name, i)).shape(shape).rows(2).size(size)))
                .child(Skeleton::new(a, at("circle", i)).shape(SkeletonShape::Circle).size(size))
        }))
    }
}

// Each size reserves what the component it stands for takes (`kits/base/test/skeleton-sizes.test.ts`):
// a ListRow, a table's row, an Avatar as tall as its control, and eight controls for a chart.
#[test]
fn a_sized_skeleton_reserves_what_its_content_takes_at_every_density() {
    let mut app = sizes::headless();
    for density in Density::ALL {
        let (handle, a) = sizes::window(&mut app, Sizes, density, MotionLevel::Calm);
        let s = a.spatial();
        let (first, xl, two_xl) = (s.control_height_3xs(), s.control_height_xl(), s.control_height_2xl());
        let steps = [
            (first * 0.75, s.control_height_sm(), s.row_xs(), s.row_xs(), s.control_height_xs()),
            (first * 0.875, s.control_height_md(), s.row_sm(), s.row_sm(), s.control_height_sm()),
            (first, s.control_height_lg(), s.row_md(), s.table_row(), s.control_height_md()),
            (s.control_height_2xs(), xl, xl, two_xl, s.control_height_lg()),
            (s.control_height_xs(), two_xl, two_xl, s.row_lg(), xl),
        ];
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            for (i, (line, rectangle, row, table_row, control)) in steps.into_iter().enumerate() {
                let what = format!("{density:?} {:?}", sizes::SIZES[i]);
                let tall = |name: &str| window.find(at(name, i)).bounds().size.height;
                let near = |name: &str, height| assert!((tall(name) - height).abs() < px(0.6), "{what} {name}: {:?}, not {height:?}", tall(name));
                near("line", line);
                near("rectangle", rectangle);
                near("list", row * 2.);
                near("table", table_row * 3.);
                near("chart", control * 8.);
                near("circle", control);
                assert_eq!(window.find(at("circle", i)).bounds().size.width, tall("circle"), "{what}");
            }
        })
        .unwrap();
    }
}

// Lines, discs and blocks step together, so a small drawing is not a cropped large one.
#[test]
fn a_silhouette_draws_thicker_lines_and_wider_discs_at_each_size() {
    let mut app = sizes::headless();
    let (_, a) = sizes::window(&mut app, Sizes, Density::Comfortable, MotionLevel::Calm);
    let drawn = sizes::SIZES.map(|size| {
        let m = Metrics::of(&a, size);
        let list = marks(SkeletonShape::List, Rows::Count(1), 4, 600., m.row, &m);
        let disc = list.iter().find_map(|mark| if let Mark::Dot(_, _, r) = mark { Some(*r) } else { None });
        let thickest = lines(&list).iter().map(|(_, _, h)| *h).fold(0., f32::max);
        (disc.unwrap() * 2., thickest)
    });
    assert_eq!(drawn, [(18., 7.5), (20., 8.75), (24., 10.), (32., 11.25), (40., 12.5)]);
    let usual = Metrics::of(&a, FieldSize::default());
    assert_eq!((usual.three_xs, usual.md, usual.row, usual.table_row), (COMFORTABLE.three_xs, COMFORTABLE.md, COMFORTABLE.row, COMFORTABLE.table_row));
}

// Comfortable Density, in pixels.
const COMFORTABLE: Metrics = Metrics {
    three_xs: 16.,
    two_xs: 18.,
    xs: 20.,
    sm: 24.,
    md: 32.,
    lg: 40.,
    row: 40.,
    table_row: 40.,
    gap_sm: 4.,
    gap_md: 8.,
    gap_lg: 12.,
    inset_md: 16.,
    layout_sm: 16.,
    radius_sm: 2.,
    radius_md: 6.,
    radius_lg: 8.,
};

const SILHOUETTES: [SkeletonShape; 18] = [
    SkeletonShape::Table,
    SkeletonShape::List,
    SkeletonShape::Heatmap,
    SkeletonShape::Kpi,
    SkeletonShape::Bar,
    SkeletonShape::Column,
    SkeletonShape::Combo,
    SkeletonShape::Line,
    SkeletonShape::Area,
    SkeletonShape::Pie,
    SkeletonShape::Donut,
    SkeletonShape::Radial,
    SkeletonShape::Candlestick,
    SkeletonShape::Scatter,
    SkeletonShape::Graph,
    SkeletonShape::Document,
    SkeletonShape::Card,
    SkeletonShape::Detail,
];

/// The rows' text lines: every bar that is neither a hairline nor the full width.
fn lines(marks: &[Mark]) -> Vec<(f32, f32, f32)> {
    marks
        .iter()
        .filter_map(|mark| match mark {
            Mark::Bar(x, _, w, h, ..) if *h > 1. => Some((*x, *w, *h)),
            _ => None,
        })
        .collect()
}

// The drawing used to be one 480-unit picture stretched over its box, so a wide
// page turned an avatar into an oval and a line of text into a slab.
#[test]
fn a_wide_page_spreads_a_silhouette_without_stretching_its_marks() {
    let m = &COMFORTABLE;
    for width in [340., 760., 1470., 2400.] {
        let list = marks(SkeletonShape::List, Rows::Count(5), 4, width, 200., m);
        let dots: Vec<_> = list.iter().filter(|mark| matches!(mark, Mark::Dot(..))).collect();
        assert_eq!(dots.len(), 5);
        assert!(dots.iter().all(|dot| matches!(dot, Mark::Dot(x, _, r) if *r == 12. && *x == 12.)));
        for (x, w, h) in lines(&list) {
            assert!(w <= 320. && h <= 10., "a {w} by {h} line at {width}");
            assert!(x + w <= width, "a line leaves the {width} box");
        }
        // The trailing value stays at the end of the row.
        assert!(lines(&list).iter().any(|(x, w, _)| x + w == width));
        let table = marks(SkeletonShape::Table, Rows::Count(5), 6, width, 192., m);
        assert!(lines(&table).iter().all(|(_, w, h)| *w <= 320. && *h <= 10.));
        for shape in [SkeletonShape::Scatter, SkeletonShape::Graph] {
            let radii = |width: f32| -> Vec<f32> {
                marks(shape, Rows::Count(5), 4, width, 256., m)
                    .iter()
                    .filter_map(|mark| if let Mark::Dot(_, _, r) = mark { Some(*r) } else { None })
                    .collect()
            };
            assert_eq!(radii(width), radii(480.));
        }
    }
}

#[test]
fn a_narrow_box_drops_what_would_not_fit_and_keeps_every_mark_inside() {
    let m = &COMFORTABLE;
    let heads = |width: f32| {
        let table = marks(SkeletonShape::Table, Rows::Count(1), 6, width, 64., m);
        lines(&table).iter().filter(|(_, _, h)| *h == 8.).count()
    };
    assert_eq!([250., 300., 400., 460., 600., 800.].map(heads), [2, 3, 4, 5, 6, 6]);
    for shape in SILHOUETTES {
        for (w, h) in [(240., 32.), (240., 180.), (390., 700.), (1470., 900.)] {
            for rows in [Rows::Count(3), Rows::Fill] {
                for mark in marks(shape, rows, 6, w, h, m) {
                    let (left, right) = match &mark {
                        Mark::Bar(x, _, wide, tall, ..) => {
                            assert!(*wide >= 0. && *tall >= 0., "{shape:?} {mark:?} in {w}x{h}");
                            (*x, x + wide)
                        }
                        Mark::Frame(x, _, wide, _) => (*x, x + wide),
                        Mark::Dot(x, ..) => (*x, *x),
                        _ => continue,
                    };
                    assert!(left >= -0.01 && right <= w + 0.01, "{shape:?} {mark:?} leaves {w}x{h}");
                }
            }
        }
    }
}

#[test]
fn filling_repeats_rows_down_to_the_end_of_the_box() {
    let m = &COMFORTABLE;
    let dots = |rows: Rows, h: f32| {
        let list = marks(SkeletonShape::List, rows, 4, 800., h, m);
        list.iter().filter(|mark| matches!(mark, Mark::Dot(..))).count()
    };
    assert_eq!(dots(Rows::Fill, 860.), 22);
    assert_eq!(dots(Rows::Fill, 120.), 3);
    assert_eq!(dots(Rows::Count(5), 860.), 5);
    for shape in [SkeletonShape::Table, SkeletonShape::Document, SkeletonShape::Detail] {
        let end = marks(shape, Rows::Fill, 4, 800., 900., m)
            .iter()
            .filter_map(|mark| if let Mark::Bar(_, y, _, h, ..) = mark { Some(y + h) } else { None })
            .fold(0., f32::max);
        assert!(end >= 850., "{shape:?} stops at {end}");
    }
}
