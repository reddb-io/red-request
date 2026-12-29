//! What the dense charts share: their five sizes, the web's `core/dense-sizes.ts`, and the
//! reading under the pointer.
use super::VizTooltip;
use crate::viz_core::{CompactUnit, format_compact_number};
use crate::{Appearance, Color, SeriesRole, TextRole};
use gpui_kit::{
    App, BorderStyle, Bounds, Div, ElementId, Entity, FontWeight, Hsla, InteractiveElement, ParentElement as _, Pixels,
    Point, SharedString, Size, Stateful, StatefulInteractiveElement as _, Styled as _, Window, canvas, div, point, px,
    quad, size,
};
use std::cell::Cell;
use std::rc::Rc;

/// A dense chart's five sizes, each relative to Density: the web's `ChartSize`. What a size
/// sets is each chart's own: the track of a comparison, a funnel's stage, a stack's frame, a
/// small multiple's plot or a fan's rows. `Xs` is a dense cell: the marks alone, without what
/// the reading already says.
pub type DenseChartSize = super::CompositeChartSize;

/// A funnel stage, in md controls.
pub(super) const FUNNEL_STAGE_ROWS: [f32; 5] = [0.85, 1.1, 1.3, 1.7, 2.2];
/// A flame graph's frame, in md controls.
pub(super) const FLAME_FRAME_ROWS: [f32; 5] = [0.85, 0.85, 1.15, 1.4, 1.75];
/// A small multiple's plot, in md controls.
pub(super) const TILE_ROWS: [f32; 5] = [1., 1.5, 2., 3., 4.];
/// The narrowest a small multiple's tile may be, in md controls.
pub(super) const TILE_WIDTHS: [f32; 5] = [4.5, 5., 6.25, 8.5, 11.];
/// A dumbbell's dot, in px; the one it ends on is 2px larger.
pub(super) const DUMBBELL_DOTS: [f32; 5] = [8., 10., 12., 14., 16.];
/// A percentile fan, in md controls, and its rows when it is given no size.
pub(super) const FAN_ROWS: [f32; 5] = [2., 3., 6., 10., 14.];
pub(super) const FAN_DEFAULT_ROWS: f32 = 8.;

impl DenseChartSize {
    /// Its own of five values that go from `Xs` to `Xl`.
    pub(super) fn of<T: Copy>(self, [xs, sm, md, lg, xl]: [T; 5]) -> T {
        match self {
            Self::Xs => xs,
            Self::Sm => sm,
            Self::Md => md,
            Self::Lg => lg,
            Self::Xl => xl,
        }
    }

    /// A comparison row's track: the control step of its size, as BulletChart's.
    pub(super) fn track(self, a: &Appearance) -> Pixels {
        let s = a.spatial();
        self.of([
            s.control_height_xs(),
            s.control_height_sm(),
            s.control_height_md(),
            s.control_height_lg(),
            s.control_height_xl(),
        ])
    }

    /// `lg` and `xl` read in the body role.
    pub(super) fn role(self) -> TextRole {
        if matches!(self, Self::Lg | Self::Xl) { TextRole::Body } else { TextRole::Caption }
    }
}

/// A row that is itself a pointer target, never shorter than one.
pub(super) fn target_row(a: &Appearance, rows: f32, height: Option<Pixels>) -> Pixels {
    height.unwrap_or_else(|| a.spatial().control_height_md() * rows).max(a.spatial().target_min())
}

pub(super) type Format = Rc<dyn Fn(f64) -> SharedString>;

/// The caller's own words for a value, or `formatCompactNumber` in the chart's unit.
pub(super) fn formatter(format: Option<Format>, unit: CompactUnit) -> Format {
    format.unwrap_or_else(|| Rc::new(move |value| format_compact_number(value, unit).into()))
}

/// The Series Role a series takes from its place, as the web's `seriesColor`.
pub(super) fn series_paint(a: &Appearance, color: Option<Color>, index: usize) -> Color {
    color.unwrap_or_else(|| {
        a.series_color(match index % 6 {
            0 => SeriesRole::One,
            1 => SeriesRole::Two,
            2 => SeriesRole::Three,
            3 => SeriesRole::Four,
            4 => SeriesRole::Five,
            _ => SeriesRole::Six,
        })
    })
}

/// A signed percentage with one decimal, as the web's readings.
pub(super) fn signed_percent(value: f64) -> String {
    format!("{}{value:.1}%", if value >= 0. { "+" } else { "" })
}

/// A figure in the mono face with tabular digits: the web's `font-code numeric`.
pub(super) fn figure(a: &Appearance, role: TextRole) -> Div {
    a.text(role).font_family(a.mono_family()).font_features(crate::tabular_figures())
}

/// A name beside a mark: medium weight, one line.
pub(super) fn name(a: &Appearance, role: TextRole, text: SharedString) -> Div {
    a.text(role)
        .font_weight(FontWeight::MEDIUM)
        .text_color(a.palette().ink.gpui())
        .min_w_0()
        .child(div().min_w_0().truncate().child(text))
}

/// The part under the pointer, the pointer in the figure and the figure's size then.
type Reading<K> = Option<(K, Point<Pixels>, Size<Pixels>)>;

/// What the pointer reads in a figure. The figure measures itself; its parts say which they are.
pub(super) struct Pointer<K: 'static> {
    state: Entity<Reading<K>>,
    bounds: Rc<Cell<Bounds<Pixels>>>,
    share: Option<Share<K>>,
}

/// Hears what the pointer reads, and `None` when it leaves.
type Share<K> = Rc<dyn Fn(Option<&K>, &mut App)>;

impl<K: Clone + PartialEq + 'static> Pointer<K> {
    pub fn new(id: &ElementId, window: &mut Window, cx: &mut App) -> Self {
        Self {
            state: window.use_keyed_state((id.clone(), "reading"), cx, |_, _| None),
            bounds: Rc::new(Cell::new(Bounds::default())),
            share: None,
        }
    }

    /// Tells the chart's group what the pointer reads.
    pub fn shared(mut self, share: Option<impl Fn(Option<&K>, &mut App) + 'static>) -> Self {
        self.share = share.map(|share| Rc::new(share) as Share<K>);
        self
    }

    pub fn read(&self, cx: &App) -> Reading<K> {
        self.state.read(cx).clone()
    }

    /// The figure: it knows its own box, and forgets the reading when the pointer leaves.
    pub fn figure(&self, figure: Stateful<Div>) -> Stateful<Div> {
        let (measure, leave, share) = (self.bounds.clone(), self.state.clone(), self.share.clone());
        figure
            .relative()
            .child(canvas(move |rect, _, _| measure.set(rect), |_, (), _, _| {}).absolute().size_full())
            .on_hover(move |over, window, cx| {
                if !*over && leave.read(cx).is_some() {
                    leave.update(cx, |state, _| *state = None);
                    if let Some(share) = &share {
                        share(None, cx);
                    }
                    window.refresh();
                }
            })
    }

    /// A part of the figure. `key` names what is under a point of the window.
    pub fn follow<E: InteractiveElement>(&self, part: E, key: impl Fn(Point<Pixels>) -> Option<K> + 'static) -> E {
        let (follow, figure, share) = (self.state.clone(), self.bounds.clone(), self.share.clone());
        part.on_mouse_move(move |event, window, cx| {
            let frame = figure.get();
            let next = key(event.position).map(|key| (key, event.position - frame.origin, frame.size));
            if *follow.read(cx) != next {
                if let Some(share) = &share {
                    share(next.as_ref().map(|(key, ..)| key), cx);
                }
                follow.update(cx, |state, _| *state = next);
                window.refresh();
            }
        })
    }
}

/// The reading's card, in a layer of its own so it never grows the figure.
pub(super) fn reading_card(card: VizTooltip, at: Point<Pixels>, frame: Size<Pixels>) -> Div {
    div().absolute().top_0().left_0().size_full().child(card.anchor(
        at.x.as_f32() as f64,
        at.y.as_f32() as f64,
        frame.width.as_f32() as f64,
        frame.height.as_f32() as f64,
    ))
}

/// An SVG circle: `fill` out to `radius`, with `ring` stroked along its edge.
pub(super) fn paint_dot(window: &mut Window, at: Point<Pixels>, radius: f32, fill: Hsla, ring: Hsla, stroke: f32) {
    let reach = px(radius + stroke / 2.);
    let bounds = Bounds::new(point(at.x - reach, at.y - reach), size(reach * 2., reach * 2.));
    window.paint_quad(quad(bounds, reach, fill, px(stroke), ring, BorderStyle::Solid));
}

/// The observation nearest a point `across` a plot `width` wide.
pub(super) fn nearest(across: Pixels, width: Pixels, count: usize) -> Option<usize> {
    let last = count.checked_sub(1)?;
    let share = (across / width.max(px(1.))).clamp(0., 1.);
    Some((share * last as f32).round() as usize)
}

#[cfg(test)]
mod tests {
    use super::super::{
        DumbbellChart, DumbbellItem, FlameGraph, FlameNode, FunnelChart, FunnelStage, HorizonChart, HorizonSeries, PercentileFan,
        PercentilePoint, SmallMultipleSeries, SmallMultiples,
    };
    use super::*;
    use crate::{Density, Scheme};
    use gpui_kit::test::TestWindowExt as _;
    use gpui_kit::{
        AnyElement, AppContext as _, Context, HeadlessAppContext, IntoElement, Render, WindowOptions, open_window, platform,
    };
    use std::sync::Arc;

    /// The numbers of the web's `core/dense-sizes.ts`, and each size larger than the one before.
    #[test]
    fn five_sizes_grow_as_the_webs() {
        for (name, rows) in [("stage", FUNNEL_STAGE_ROWS), ("tile", TILE_ROWS), ("width", TILE_WIDTHS), ("dot", DUMBBELL_DOTS), ("fan", FAN_ROWS)] {
            assert!(rows.windows(2).all(|pair| pair[1] > pair[0]), "{name}");
        }
        // An extra small stack keeps the frame of a small one and leaves its path out.
        assert_eq!(FLAME_FRAME_ROWS[0], FLAME_FRAME_ROWS[1]);
        assert!(FLAME_FRAME_ROWS[1..].windows(2).all(|pair| pair[1] > pair[0]));
        assert_eq!(DenseChartSize::default().of(TILE_ROWS), 2.);
        assert_eq!(DenseChartSize::Xl.of(FAN_ROWS), 14.);
    }

    #[test]
    fn a_point_reads_the_nearest_observation() {
        assert_eq!(nearest(px(49.), px(100.), 3), Some(1));
        assert_eq!(nearest(px(-10.), px(100.), 3), Some(0));
        assert_eq!(nearest(px(400.), px(100.), 3), Some(2));
        assert_eq!(nearest(px(10.), px(100.), 0), None);
        assert_eq!(nearest(px(10.), px(100.), 1), Some(0));
    }

    struct Page(Appearance);

    const SIZES: [DenseChartSize; 5] =
        [DenseChartSize::Xs, DenseChartSize::Sm, DenseChartSize::Md, DenseChartSize::Lg, DenseChartSize::Xl];

    fn charts(a: &Appearance, size: DenseChartSize) -> Vec<(&'static str, AnyElement)> {
        let id = |name: &'static str| ElementId::from((name, size as usize));
        let hours = [12., 30., 18., 44., 26.];
        let sample = |(index, value): (usize, f64)| PercentilePoint {
            x: index as f64,
            p50: value / 4.,
            p90: value / 2.,
            p95: value * 0.75,
            p99: value,
        };
        let changes = vec![DumbbellItem::new("p99", "P99", 80., 40.), DumbbellItem::new("cpu", "CPU", 30., 55.)];
        let stages = vec![FunnelStage::new("visited", "Visited", 900.), FunnelStage::new("paid", "Paid", 90.)];
        let trace = FlameNode::new("root", "main", 100.).children([FlameNode::new("sql", "query", 60.)]);
        vec![
            ("dumbbell", DumbbellChart::new(a, id("dumbbell"), changes).size(size).into_any_element()),
            ("horizon", HorizonChart::new(a, id("horizon"), vec![HorizonSeries::new("cpu", "CPU", hours)]).size(size).into_any_element()),
            ("funnel", FunnelChart::new(a, id("funnel"), stages).size(size).into_any_element()),
            ("flame", FlameGraph::new(a, id("flame"), trace).size(size).into_any_element()),
            ("fan", PercentileFan::new(a, id("fan"), hours.into_iter().enumerate().map(sample).collect()).size(size).into_any_element()),
            (
                "multiples",
                SmallMultiples::new(a, id("multiples"), vec![SmallMultipleSeries::new("cpu", "CPU", hours)]).size(size).into_any_element(),
            ),
        ]
    }

    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let parts = SIZES.into_iter().flat_map(|size| charts(&self.0, size).into_iter().map(|(_, chart)| chart));
            div().w(px(440.)).flex().flex_col().children(parts.map(|chart| div().flex_none().w_full().child(chart)))
        }
    }

    struct Reader(Appearance, Rc<std::cell::RefCell<Vec<Option<SharedString>>>>);

    impl Render for Reader {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let (a, heard, chosen) = (&self.0, self.1.clone(), self.1.clone());
            let stages = vec![FunnelStage::new("visited", "Visited", 900.), FunnelStage::new("paid", "Paid", 90.)];
            let trace = FlameNode::new("root", "main", 100.).children([FlameNode::new("sql", "query", 60.)]);
            div()
                .w(px(440.))
                .child(FunnelChart::new(a, "stages", stages).on_select(move |id, _, _| chosen.borrow_mut().push(Some(id))))
                .child(FlameGraph::new(a, "trace", trace).on_zoom(move |id, _, _| heard.borrow_mut().push(id)))
        }
    }

    #[test]
    fn a_part_is_read_under_the_pointer_and_a_frame_comes_into_view_and_back() {
        let mut app = HeadlessAppContext::with_asset_source(platform::current_platform(true).text_system(), Arc::new(crate::Assets));
        let heard = Rc::new(std::cell::RefCell::new(Vec::new()));
        let told = heard.clone();
        let handle = app.update(|cx| {
            let a = Appearance::initialize(cx, Scheme::Light);
            let options = WindowOptions { show: false, focus: true, ..Default::default() };
            open_window(options, cx, move |_, cx| cx.new(|_| Reader(a, told))).unwrap().0
        });
        let mut step = |act: &dyn Fn(&mut Window, &mut App)| {
            app.update_window(handle, |_, window, cx| {
                window.render_frame(cx);
                window.render_frame(cx);
                act(window, cx);
                window.render_frame(cx);
            })
            .unwrap();
        };
        let card = |chart: &'static str, name: &'static str| ElementId::from((ElementId::from(chart), name));
        step(&|window, cx| {
            assert!(window.try_find(card("stages", "funnel-tooltip")).is_none());
            window.hover("hit-paid", cx);
        });
        step(&|window, cx| {
            assert!(window.try_find(card("stages", "funnel-tooltip")).is_some());
            window.click("hit-paid", cx);
            window.click("frame-sql", cx);
        });
        step(&|window, cx| {
            assert!(window.try_find("crumb-sql").is_some() && window.try_find("flame-minimap").is_some());
            assert!(window.try_find(card("stages", "funnel-tooltip")).is_none(), "the pointer left the funnel");
            // The frame in view takes the whole width.
            let [frame, stack] = ["frame-sql", "flame-stack"].map(|id| window.find(id).bounds().size.width);
            assert!((stack - frame).abs() <= px(1.));
            window.press("escape", cx);
        });
        step(&|window, _| assert!(window.try_find("flame-minimap").is_none()));
        assert_eq!(*heard.borrow(), [Some("paid".into()), Some("sql".into()), None]);
    }

    /// `chart-sizes.test.ts` asks the same of the web.
    #[test]
    fn every_dense_chart_is_taller_at_each_size() {
        let mut app = HeadlessAppContext::with_asset_source(platform::current_platform(true).text_system(), Arc::new(crate::Assets));
        for density in Density::ALL {
            let (handle, a) = app.update(|cx| {
                let a = Appearance::initialize(cx, Scheme::Light).region(Some(density));
                let page = a.clone();
                let options = WindowOptions { show: false, focus: false, ..Default::default() };
                (open_window(options, cx, move |_, cx| cx.new(|_| Page(page))).unwrap().0, a)
            });
            app.update_window(handle, |_, window, cx| {
                // The first frame learns the widths.
                window.render_frame(cx);
                window.render_frame(cx);
                for (name, _) in charts(&a, DenseChartSize::Md) {
                    let heights = SIZES.map(|size| window.find(ElementId::from((name, size as usize))).bounds().size.height.as_f32());
                    assert!(heights.windows(2).all(|pair| pair[1] > pair[0]), "{density:?} {name}: {heights:?}");
                    if name == "funnel" {
                        let scale = window.scale_factor();
                        let s = a.spatial();
                        let expected = FUNNEL_STAGE_ROWS.map(|rows| {
                            let stage = (s.control_height_md() * rows).max(s.target_min());
                            (stage.as_f32() * 2. * scale).round() / scale
                        });
                        assert_eq!(heights, expected, "{density:?} two stages");
                    }
                }
            })
            .unwrap();
        }
    }
}
