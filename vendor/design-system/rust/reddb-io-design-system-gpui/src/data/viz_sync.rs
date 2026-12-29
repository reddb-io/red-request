//! Linked multi-chart synchronization container for GPUI.
//!
//! Mirrors `kits/data/src/VizSyncGroup.svelte` and `kits/data/react/src/VizSyncGroup.tsx`,
//! backed by `crate::viz_core::VizSyncState`.

pub use crate::viz_core::{
    VizComparisonDelta, VizDensityProfile, VizDensityTier, VizPinnedPoint, VizScaleMode,
    VizSyncSnapshot, VizSyncState, compute_comparison_delta,
};
use crate::{Appearance, ButtonStyle, Density, TextRole};
use gpui_kit::{
    AnyElement, App, Context, ElementId, Entity, InteractiveElement as _, IntoElement,
    ParentElement, RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _,
    TestSupportExt as _, Window, div,
};
use std::rc::Rc;

/// Resolves the canonical `VizDensityProfile` from an `Appearance`'s global `Density`.
pub fn viz_density_profile(appearance: &Appearance) -> VizDensityProfile {
    let tier = match appearance.density() {
        Density::Tiny => VizDensityTier::Tiny,
        Density::Compact => VizDensityTier::Compact,
        Density::Comfortable => VizDensityTier::Comfortable,
        Density::Spacious => VizDensityTier::Spacious,
    };
    VizDensityProfile::for_tier(tier)
}

/// Changes emitted by linked charts and external filters.
#[derive(Clone, Debug)]
pub enum VizSyncAction {
    /// A source may only retire its own crosshair.
    Hover(ElementId, Option<f64>),
    /// The same, from a chart that knows the order of its samples and not their times.
    HoverIndex(ElementId, Option<usize>),
    Brush(Option<(f64, f64)>),
    Category(Option<String>),
    Pin(Option<VizPinnedPoint>),
    Focus(Option<String>),
    Scale(VizScaleMode),
    Reset,
}

/// Shared by one group and its charts. Keep the entity in the owning view.
#[derive(Default)]
pub struct VizSyncStore {
    state: VizSyncState,
    source: Option<ElementId>,
    initial_scale: VizScaleMode,
}

impl VizSyncStore {
    /// The configured scale survives Reset, just as in the web store.
    pub fn new(initial_scale: VizScaleMode) -> Self {
        Self {
            state: VizSyncState {
                scale_mode: initial_scale,
                ..Default::default()
            },
            initial_scale,
            source: None,
        }
    }

    /// Restore a dashboard without reviving another renderer's pointer.
    /// Reset still uses the owning view's configured scale.
    pub fn from_snapshot(initial_scale: VizScaleMode, snapshot: VizSyncSnapshot) -> Self {
        let mut state = snapshot.state;
        state.hover_x = None;
        state.hover_index = None;
        let range = state.brush_range.take();
        state.set_brush_range(range);
        Self {
            state,
            source: None,
            initial_scale,
        }
    }

    pub fn snapshot(&self) -> &VizSyncState {
        &self.state
    }

    /// Notify observers once per effective change, without replacing sibling filters.
    pub fn dispatch(&mut self, action: VizSyncAction, cx: &mut Context<Self>) {
        let state = &mut self.state;
        let changed = match action {
            VizSyncAction::Hover(source, x) => {
                if x.is_some_and(|x| !x.is_finite()) {
                    return;
                }
                self.point(source, x, None)
            }
            VizSyncAction::HoverIndex(source, index) => self.point(source, None, index),
            VizSyncAction::Brush(range) => state.set_brush_range(range),
            VizSyncAction::Category(value) => state.set_category(value.as_deref()),
            VizSyncAction::Pin(point) => replace_changed(&mut state.pinned_point, point),
            VizSyncAction::Focus(id) => replace_changed(&mut state.focused_series, id),
            VizSyncAction::Scale(mode) => replace_changed(&mut state.scale_mode, mode),
            VizSyncAction::Reset => {
                self.source = None;
                let mut next = VizSyncState::default();
                next.reset_all(self.initial_scale);
                replace_changed(state, next)
            }
        };
        if changed {
            cx.notify();
        }
    }

    /// One of the two places is set at a time, by the chart under the pointer.
    fn point(&mut self, source: ElementId, x: Option<f64>, index: Option<usize>) -> bool {
        let held = x.is_some() || index.is_some();
        if !held && self.source.as_ref() != Some(&source) {
            return false;
        }
        let source = held.then_some(source);
        let place = (x, index);
        if (self.state.hover_x, self.state.hover_index) == place && self.source == source {
            return false;
        }
        (self.state.hover_x, self.state.hover_index) = place;
        self.source = source;
        true
    }
}

/// The web's `syncedIndex`: the sample a chart of `count` ordered values shows for its group.
/// The one nearest the shared time when it has `times`, and otherwise the shared position.
fn synced_index(state: &VizSyncState, count: usize, times: &[i64]) -> Option<usize> {
    let end = count.checked_sub(1)?;
    let times = &times[..times.len().min(count)];
    let (Some(x), Some(first), Some(last)) = (state.hover_x, times.first(), times.last()) else {
        return state.hover_index.map(|index| index.min(end));
    };
    let (first, last) = (*first as f64, *last as f64);
    // Half a step past either end is still that sample; beyond it, the chart has none to show.
    let reach = if times.len() > 1 { (last - first).abs() / (times.len() - 1) as f64 / 2. } else { 0. };
    if x < first.min(last) - reach || x > first.max(last) + reach {
        return None;
    }
    let away = |index: &usize| (times[*index] as f64 - x).abs();
    (0..times.len()).min_by(|a, b| away(a).total_cmp(&away(b)))
}

/// What a chart does with the part the reader chooses.
pub(super) type Choose = Rc<dyn Fn(SharedString, &mut Window, &mut App)>;

/// A chart's tie to its group: what its siblings inspect, and what it tells them.
#[derive(Clone)]
pub(super) struct Linked {
    store: Entity<VizSyncStore>,
    id: ElementId,
    times: Rc<[i64]>,
}

impl Linked {
    pub fn new(store: Option<&Entity<VizSyncStore>>, id: &ElementId, times: &[i64]) -> Option<Self> {
        store.map(|store| Self { store: store.clone(), id: id.clone(), times: times.into() })
    }

    /// The sample the group inspects, in a chart of `count`.
    pub fn index(&self, count: usize, cx: &App) -> Option<usize> {
        synced_index(self.store.read(cx).snapshot(), count, &self.times)
    }

    /// The time the group inspects.
    pub fn time(&self, cx: &App) -> Option<f64> {
        self.store.read(cx).snapshot().hover_x
    }

    /// The time range the group is zoomed into.
    pub fn range(&self, cx: &App) -> Option<(f64, f64)> {
        self.store.read(cx).snapshot().brush_range
    }

    /// The category the group is filtered by.
    pub fn category(&self, cx: &App) -> Option<SharedString> {
        self.store.read(cx).snapshot().selected_category.clone().map(Into::into)
    }

    /// The web's `shareIndex`: the sample's time when the chart knows it, else its position.
    pub fn share(&self, index: Option<usize>, cx: &mut App) {
        match index.and_then(|index| self.times.get(index)) {
            Some(&time) => self.share_time(Some(time as f64), cx),
            None => self.dispatch(VizSyncAction::HoverIndex(self.id.clone(), index), cx),
        }
    }

    pub fn share_time(&self, time: Option<f64>, cx: &mut App) {
        self.dispatch(VizSyncAction::Hover(self.id.clone(), time), cx);
    }

    /// Filters the group by the part the reader chooses, or clears it on the second choice, and
    /// then tells the application. A chart outside a group only tells the application.
    pub fn choose(link: Option<&Self>, select: Option<Choose>) -> Option<Choose> {
        let Some(link) = link.cloned() else { return select };
        Some(Rc::new(move |id, window, cx| {
            let next = (link.category(cx).as_ref() != Some(&id)).then(|| id.to_string());
            link.dispatch(VizSyncAction::Category(next), cx);
            if let Some(select) = &select {
                select(id, window, cx);
            }
        }))
    }

    fn dispatch(&self, action: VizSyncAction, cx: &mut App) {
        self.store.update(cx, |store, cx| store.dispatch(action, cx));
    }
}

fn replace_changed<T: PartialEq>(value: &mut T, next: T) -> bool {
    if *value == next {
        return false;
    }
    *value = next;
    true
}

/// Synchronized visualization group presenting an active zoom / cross-filter / Pin A
/// status bar whenever any linked state is active across sibling charts.
#[derive(IntoElement)]
pub struct VizSyncGroup {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    state: VizSyncState,
    store: Option<Entity<VizSyncStore>>,
    show_bar: bool,
    children: crate::Children,
}

impl VizSyncGroup {
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: SharedString::from("Synchronized visualizations"),
            state: VizSyncState::default(),
            store: None,
            show_bar: true,
            children: crate::Children::new(),
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    pub fn state(mut self, state: VizSyncState) -> Self {
        self.store = None;
        self.state = state;
        self
    }

    /// Connect the status bar and its controls to the charts' shared state.
    pub fn linked(mut self, store: &Entity<VizSyncStore>) -> Self {
        self.store = Some(store.clone());
        self
    }

    pub fn show_bar(mut self, show: bool) -> Self {
        self.show_bar = show;
        self
    }

    fn has_active_state(&self) -> bool {
        self.state.brush_range.is_some()
            || self.state.selected_category.is_some()
            || self.state.pinned_point.is_some()
            || self.state.scale_mode != VizScaleMode::Linear
    }
}

impl ParentElement for VizSyncGroup {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for VizSyncGroup {
    fn render(mut self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        if let Some(store) = &self.store {
            self.state = store.read(cx).snapshot().clone();
        }
        let a = &self.appearance;
        let s = a.spatial();
        let p = a.palette();
        let active = self.has_active_state();
        let mut root = div()
            .id(self.id.clone())
            .test_support()
            .role(Role::Group)
            .aria_label(self.label)
            .flex()
            .flex_col()
            .gap(s.gap_md())
            .w_full();

        if self.show_bar && active {
            let mut bar = div()
                .id((self.id.clone(), "sync-bar"))
                .test_support()
                .role(Role::Status)
                .flex()
                .flex_wrap()
                .items_center()
                .gap(s.gap_sm())
                .px(s.inset_sm())
                .py(s.gap_sm())
                .rounded(a.radius())
                .bg(p.sunken.gpui())
                .border_1()
                .border_color(p.border.gpui());
            let button = |key: &'static str, label: &'static str, action: VizSyncAction| {
                self.store.as_ref().map(|store| {
                    let store = store.clone();
                    a.button((self.id.clone(), key), label, ButtonStyle::Outline, None)
                        .on_click(move |_, window, cx| {
                            store.update(cx, |s, cx| s.dispatch(action.clone(), cx));
                            window.refresh();
                        })
                })
            };
            let caption = |text: String| a.text(TextRole::Caption).min_w_0().child(text);
            if self.state.brush_range.is_some() {
                bar = bar.child(caption("Zoomed window".into())).children(button(
                    "clear-zoom",
                    "Clear zoom",
                    VizSyncAction::Brush(None),
                ));
            }
            if let Some(cat) = &self.state.selected_category {
                bar = bar
                    .child(caption(format!("Filter: {cat}")))
                    .children(button(
                        "clear-category",
                        "Clear category filter",
                        VizSyncAction::Category(None),
                    ));
            }
            if let Some(pin) = &self.state.pinned_point {
                bar = bar
                    .child(caption(format!("Pin A: {}", pin.label)))
                    .children(button(
                        "unpin",
                        "Unpin comparison anchor",
                        VizSyncAction::Pin(None),
                    ));
            }
            if self.state.scale_mode != VizScaleMode::Linear {
                let mode = match self.state.scale_mode {
                    VizScaleMode::Linear => "linear",
                    VizScaleMode::Log => "log",
                    VizScaleMode::Normalized => "normalized",
                };
                bar = bar.child(caption(format!("Scale: {mode}")));
            }
            root = root.child(bar.children(button("reset", "Reset all", VizSyncAction::Reset)));
        }

        root.children(self.children)
    }
}

#[cfg(test)]
mod tests {
    use super::super::{
        FunnelChart, FunnelStage, HorizonChart, HorizonSeries, MetricChart, PercentileFan, PercentilePoint, SmallMultipleSeries,
        SmallMultiples, Sparkline, StateTimeline, StateTimelineRow, TimeSeriesDataset, TimeSeriesPoint,
    };
    use super::*;
    use crate::Scheme;
    use gpui_kit::test::TestWindowExt as _;
    use gpui_kit::{AppContext as _, HeadlessAppContext, Render, WindowOptions, open_window, platform, px};
    use std::sync::Arc;

    const START: i64 = 1_767_225_600_000;
    const DAY: i64 = 86_400_000;

    fn times() -> Vec<i64> {
        (0..5).map(|day| START + day * DAY).collect()
    }

    /// The cases of the web's `chart-cursors.framework.test.ts`.
    #[test]
    fn a_shared_moment_finds_the_nearest_sample_and_none_outside_the_range() {
        let at = |days: f64| {
            let state = VizSyncState { hover_x: Some(START as f64 + days * DAY as f64), ..Default::default() };
            synced_index(&state, 5, &times())
        };
        assert_eq!([2.4, 4.4, 5., -1.].map(at), [Some(2), Some(4), None, None]);
        let state = VizSyncState { hover_x: Some(START as f64), ..Default::default() };
        assert_eq!(synced_index(&state, 5, &[]), None, "a time says nothing about a position");
        let state = VizSyncState { hover_index: Some(9), ..Default::default() };
        assert_eq!((synced_index(&state, 5, &[]), synced_index(&state, 0, &[])), (Some(4), None));
    }

    struct Group(Appearance, Entity<VizSyncStore>);

    impl Render for Group {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let (a, store) = (&self.0, &self.1);
            let hours = [12., 30., 18., 44., 26.];
            let points = times().into_iter().zip(hours).map(|(time, value)| TimeSeriesPoint::new(time, value));
            let fan = times().into_iter().zip(hours).map(|(time, value)| PercentilePoint {
                x: time as f64,
                p50: value / 4.,
                p90: value / 2.,
                p95: value * 0.75,
                p99: value,
            });
            let tiles = vec![SmallMultipleSeries::new("eu", "Europe", hours), SmallMultipleSeries::new("us", "America", [5.; 5])];
            let stages = vec![FunnelStage::new("eu", "Europe", 900.), FunnelStage::new("us", "America", 90.)];
            div()
                .w(px(440.))
                .child(Sparkline::new(a, "timed", "Timed", hours).timestamps(times()).linked(store))
                .child(Sparkline::new(a, "ordered", "Ordered", hours).linked(store))
                .child(MetricChart::new(a, "metric", "Metric", [TimeSeriesDataset::new("Metric", points)]).linked(store))
                .child(HorizonChart::new(a, "horizon", vec![HorizonSeries::new("cpu", "CPU", hours)]).timestamps(times()).linked(store))
                .child(PercentileFan::new(a, "fan", fan.collect()).linked(store))
                .child(StateTimeline::new(a, "states", Vec::<StateTimelineRow>::new()).linked(store))
                .child(SmallMultiples::new(a, "tiles", tiles).timestamps(times()).linked(store))
                .child(FunnelChart::new(a, "funnel", stages).linked(store))
        }
    }

    #[test]
    fn every_chart_of_a_group_shares_its_moment_and_its_category() {
        let mut app = HeadlessAppContext::with_asset_source(platform::current_platform(true).text_system(), Arc::new(crate::Assets));
        let (handle, store) = app.update(|cx| {
            let a = Appearance::initialize(cx, Scheme::Light);
            let store = cx.new(|_| VizSyncStore::default());
            let shared = store.clone();
            let options = WindowOptions { show: false, focus: true, ..Default::default() };
            (open_window(options, cx, move |_, cx| cx.new(|_| Group(a, shared))).unwrap().0, store)
        });
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            window.render_frame(cx);
            let place = |cx: &App| {
                let state = store.read(cx).snapshot();
                (state.hover_x.map(|x| (x as i64 - START) / DAY), state.hover_index)
            };
            let europe = |window: &Window| window.find("tile-eu").label().map(str::to_owned);
            let metric = || (ElementId::from("metric"), "plot");
            assert_eq!(europe(window).as_deref(), Some("Europe, 26"), "at rest, the last value");
            // The pointer in the middle of a chart reads its third sample, in every chart that knows times.
            window.hover("timed", cx);
            window.render_frame(cx);
            assert_eq!(place(cx), (Some(2), None));
            assert_eq!(europe(window).as_deref(), Some("Europe, 18"));
            // A chart without times shares a position, and the others read it by position.
            window.hover("ordered", cx);
            window.render_frame(cx);
            assert_eq!(place(cx), (None, Some(2)));
            assert_eq!(europe(window).as_deref(), Some("Europe, 18"));
            window.hover(metric(), cx);
            window.render_frame(cx);
            assert_eq!(place(cx), (Some(2), None));
            window.hover("horizon-cpu", cx);
            window.render_frame(cx);
            assert_eq!(place(cx), (Some(2), None));
            window.hover("fan-plot", cx);
            window.render_frame(cx);
            assert_eq!(place(cx), (Some(2), None));
            window.hover("tile-us", cx);
            window.render_frame(cx);
            assert_eq!(place(cx), (Some(2), None));
            // The funnel has no moments: the tile under the pointer before it lets its own go.
            window.hover("hit-us", cx);
            window.render_frame(cx);
            assert_eq!(place(cx), (None, None));
            assert_eq!(europe(window).as_deref(), Some("Europe, 26"));

            let category = |cx: &App| store.read(cx).snapshot().selected_category.clone();
            window.click("tile-us", cx);
            window.render_frame(cx);
            assert_eq!(category(cx).as_deref(), Some("us"));
            window.click("stage-eu", cx);
            window.render_frame(cx);
            assert_eq!(category(cx).as_deref(), Some("eu"));
            window.click("hit-eu", cx);
            window.render_frame(cx);
            assert_eq!(category(cx), None, "a second choice clears the filter");
        })
        .unwrap();
    }

    #[test]
    fn restores_dashboard_without_a_stale_pointer() {
        let snapshot = VizSyncSnapshot {
            state: VizSyncState {
                hover_x: Some(9.0),
                hover_index: Some(3),
                brush_range: Some((10.0, 5.0)),
                selected_category: Some("storage".into()),
                focused_series: Some("p95".into()),
                scale_mode: VizScaleMode::Log,
                ..Default::default()
            },
            hover_source: Some("browser".into()),
        };
        let store = VizSyncStore::from_snapshot(VizScaleMode::Linear, snapshot);
        let state = store.snapshot();
        assert_eq!((state.hover_x, state.hover_index), (None, None));
        assert_eq!(state.brush_range, Some((5.0, 10.0)));
        assert_eq!(state.selected_category.as_deref(), Some("storage"));
        assert_eq!(state.focused_series.as_deref(), Some("p95"));
        assert_eq!(state.scale_mode, VizScaleMode::Log);
        assert_eq!(store.initial_scale, VizScaleMode::Linear);
    }
}
