//! The web Heatmap (`Heatmap.svelte`, `internal/HeatmapChart.svelte`): LayerChart's Calendar,
//! one square cell per day in `[start, end)`, weeks as columns from Sunday and weekdays as
//! rows, each cell a step on the intensity ramp against the busiest day shown.
use super::charts::paint_covered;
use crate::{Appearance, Color, SeriesRole};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    App, Bounds, Div, ElementId, IntoElement, ParentElement as _, Pixels, RenderOnce, Role, SharedString,
    Styled as _, TestSupportExt as _, Window, canvas, div, point, px, size,
};
use gpui_kit::{InteractiveElement as _, StatefulInteractiveElement as _};
use std::collections::BTreeMap;

/// A Heatmap's five sizes, each relative to Density (`heatmap.spec.json`): the calendar's
/// height in md controls, `Xs` three, `Sm` four, `Md` (default) five, `Lg` seven and `Xl` ten.
/// Days are square: in a narrow box they take the width, and the chart ends with them.
pub type HeatmapSize = crate::specs::heatmap::Size;

/// One dated value. `day` is the civil day the web's local `Date` falls on, counted from
/// 1970-01-01 (day 0, a Thursday).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HeatmapPoint {
    pub day: i64,
    pub value: f64,
}

impl HeatmapPoint {
    pub fn new(day: i64, value: f64) -> Self {
        Self { day, value }
    }
}

/// The web's `HEATMAP_STEPS`: the ramp's top step.
const STEPS: u8 = 4;
/// LayerChart's Chart `padding={2}` around the calendar.
const CHART_PADDING: f32 = 2.;

/// Sunday is 0, as `Date.getDay()`.
fn weekday(day: i64) -> i64 {
    (day + 4).rem_euclid(7)
}

/// `timeWeek.count(start, day)`: Sunday-starting week boundaries from `start` to `day`.
fn week(start: i64, day: i64) -> i64 {
    (day - (start - weekday(start))).div_euclid(7)
}

/// The web's `heatmapStep`: 0 for none, else 1–4 against the largest value shown.
fn step(value: Option<f64>, maximum: f64) -> u8 {
    match value {
        Some(value) if value.is_finite() && value > 0. && maximum.is_finite() && maximum > 0. => {
            ((value / maximum * f64::from(STEPS)).ceil() as u8).clamp(1, STEPS)
        }
        _ => 0,
    }
}

/// A calendar heatmap of dated values, as the web's.
#[derive(IntoElement)]
pub struct Heatmap {
    appearance: Appearance,
    id: ElementId,
    data: Vec<HeatmapPoint>,
    start: i64,
    end: i64,
    label: SharedString,
    series: SeriesRole,
    color: Option<Color>,
    width: Option<Pixels>,
    height: Option<Pixels>,
    size: HeatmapSize,
}

impl Heatmap {
    /// Days `start` (inclusive) to `end` (exclusive), as civil day numbers.
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>, data: Vec<HeatmapPoint>, start: i64, end: i64) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            data,
            start,
            end,
            label: "Heatmap".into(),
            series: SeriesRole::One,
            color: None,
            width: None,
            height: None,
            size: HeatmapSize::default(),
        }
    }

    /// The chart's accessible description. Defaults to "Heatmap".
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// The Series Role the intensity ramp is drawn in. Defaults to the first.
    pub fn series(mut self, series: SeriesRole) -> Self {
        self.series = series;
        self
    }

    /// An explicit ramp colour, over the Series Role.
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// A fixed drawing width. Omitted, the calendar fills its figure.
    pub fn width(mut self, width: Pixels) -> Self {
        self.width = Some(width);
        self
    }

    /// A fixed drawing height, over the size.
    pub fn height(mut self, height: Pixels) -> Self {
        self.height = Some(height);
        self
    }

    /// The calendar's height in md controls: `Xs` three, `Sm` four, `Md` (default) five, `Lg` seven, `Xl` ten.
    pub fn size(mut self, size: HeatmapSize) -> Self {
        self.size = size;
        self
    }
}

/// An empty box across its parent's width, as tall as `ratio` makes it and `most` at most: it
/// gives a drawing the height its width allows before anything is painted.
pub(super) fn fit(ratio: f32, most: Pixels) -> Div {
    div().w_full().max_h(most.max(px(0.))).aspect_ratio(ratio)
}

impl RenderOnce for Heatmap {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let slots = crate::specs::heatmap::resolve(crate::specs::heatmap::Props { size: self.size });
        let rows = match self.size {
            HeatmapSize::Xs => 3.,
            HeatmapSize::Sm => 4.,
            HeatmapSize::Md => 5.,
            HeatmapSize::Lg => 7.,
            HeatmapSize::Xl => 10.,
        };
        let most = (a.spatial().control_height_md() * rows).round();

        // Points on the same day add up; the ramp's top step is the busiest day shown.
        let mut totals = BTreeMap::<i64, f64>::new();
        for point in &self.data {
            if point.value.is_finite() {
                *totals.entry(point.day).or_default() += point.value;
            }
        }
        let maximum = totals
            .range(self.start..self.end.max(self.start))
            .map(|(_, value)| *value)
            .fold(0., f64::max);
        let ramp = self.color.unwrap_or_else(|| a.series_color(self.series)).gpui();
        // `--reddb-color-muted`: the ink at 8% for a day with nothing.
        let none = a.palette().ink.gpui().opacity(0.08);
        let fills = [none, ramp.opacity(0.25), ramp.opacity(0.5), ramp.opacity(0.75), ramp];
        let (start, end) = (self.start, self.end);
        let cells: Vec<(i64, i64, u8)> = (start..end)
            .map(|day| (week(start, day), weekday(day), step(totals.get(&day).copied(), maximum)))
            .collect();
        let columns = (week(start, end) + 1).max(1) as f32;

        let drawing = canvas(
            |_, _, _| {},
            move |rect, (), window, _| {
                let inner_w = (rect.size.width.as_f32() - 2. * CHART_PADDING).max(0.);
                let inner_h = (rect.size.height.as_f32() - 2. * CHART_PADDING).max(0.);
                let cell = (inner_w / columns).min(inner_h / 7.);
                let origin = point(rect.left() + px(CHART_PADDING), rect.top() + px(CHART_PADDING));
                for &(column, row, step) in &cells {
                    let at = point(origin.x + px(column as f32 * cell), origin.y + px(row as f32 * cell));
                    paint_covered(window, Bounds::new(at, size(px(cell), px(cell))), fills[usize::from(step)]);
                }
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full();
        let frame = div().relative().flex().map(|frame| match self.width {
            Some(width) => frame.w(width),
            None => frame.w_full(),
        });
        // Without a height of its own the chart is as tall as its days, square across the width.
        let frame = match self.height {
            Some(height) => frame.h(height),
            None => frame.p(px(CHART_PADDING)).child(fit(columns / 7., most - px(2. * CHART_PADDING))),
        };
        let drawing = frame.child(drawing);

        slots
            .root
            .apply(div(), a)
            .id(self.id)
            .test_support()
            .role(Role::Image)
            .aria_label(self.label)
            .relative()
            .p(a.spatial().inset_sm())
            .text_color(a.palette().ink.gpui())
            .child(drawing)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn days_fall_in_the_web_calendars_week_column_and_weekday_row() {
        // 2026-01-01 is a Thursday; its week's Sunday is 2025-12-28.
        let thursday = 20_454;
        assert_eq!(weekday(thursday), 4);
        assert_eq!(week(thursday, thursday + 2), 0);
        assert_eq!(week(thursday, thursday + 3), 1);
        // The ramp steps as `heatmapStep`: 42 of 80 is the third step, nothing the first.
        assert_eq!(step(Some(42.), 80.), 3);
        assert_eq!(step(Some(80.), 80.), 4);
        assert_eq!(step(None, 80.), 0);
    }

    struct Year(Appearance);

    impl gpui_kit::Render for Year {
        fn render(&mut self, _: &mut Window, _: &mut gpui_kit::Context<Self>) -> impl IntoElement {
            let year = |id: &'static str| Heatmap::new(&self.0, id, vec![HeatmapPoint::new(20_454, 1.)], 20_454, 20_544).size(HeatmapSize::Xl);
            div().child(div().w(px(284.)).child(year("narrow"))).child(div().w(px(1_200.)).child(year("wide")))
        }
    }

    /// The web's `heatmapFit`: 14 weeks across the width, or the size's ten rows.
    #[test]
    fn a_narrow_calendar_ends_where_its_days_end() {
        use gpui_kit::test::TestWindowExt as _;
        use gpui_kit::{AppContext as _, HeadlessAppContext, WindowOptions, open_window, platform};
        let mut app = HeadlessAppContext::with_asset_source(platform::current_platform(true).text_system(), std::sync::Arc::new(crate::Assets));
        let (handle, a) = app.update(|cx| {
            let a = Appearance::initialize(cx, crate::Scheme::Dark);
            let year = a.clone();
            let window = open_window(WindowOptions { show: false, focus: false, ..Default::default() }, cx, move |_, cx| cx.new(|_| Year(year)));
            (window.unwrap().0, a)
        });
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            let inset = a.spatial().inset_sm() * 2.;
            let (narrow, wide) = (window.find("narrow").bounds(), window.find("wide").bounds());
            let days = (narrow.size.width - inset - px(4.)) / 14. * 7.;
            assert!((narrow.size.height - inset - px(4.) - days).abs() <= px(1.), "{narrow:?}");
            assert_eq!(wide.size.height, (a.spatial().control_height_md() * 10.).round() + inset);
        })
        .unwrap();
    }
}
