//! ProjectionChart: the web's `ProjectionChart.svelte` and `projection-chart.ts`: what was
//! recorded as an area, what is projected as a dashed line, and "now" between them.
use super::composite_chart::{
    ChartLayout, CompositeAxis, CompositeChart, CompositeChartSize, CompositeDash, CompositePoint,
    CompositeReference, CompositeSeries, CompositeX,
};
use super::visualization::{refusal, unique};
use crate::base::parts::text_base;
use crate::{Appearance, SeriesRole, TextRole};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    App, ElementId, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, Role, SharedString,
    StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window, div,
};
use std::rc::Rc;

type Format = Rc<dyn Fn(f64) -> SharedString>;

/// A recorded or projected reading. Two readings at one time draw a vertical reset.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ProjectionPoint {
    pub x: f64,
    pub y: f64,
}

impl ProjectionPoint {
    pub fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
}

/// A metric's recorded readings and where they are going, as the web's ProjectionChart.
#[derive(IntoElement)]
pub struct ProjectionChart {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    value: SharedString,
    context: Option<SharedString>,
    metrics: Vec<(SharedString, SharedString)>,
    recorded: Vec<ProjectionPoint>,
    projected: Vec<ProjectionPoint>,
    now: f64,
    domain: (f64, f64),
    annotations: Vec<(SharedString, SharedString, f64)>,
    now_label: SharedString,
    recorded_label: SharedString,
    projected_label: SharedString,
    series: SeriesRole,
    format_value: Format,
    format_time: Format,
    size: CompositeChartSize,
}

impl ProjectionChart {
    /// Creates a projection. `value` is the current reading, as text. The domain must hold
    /// zero, because the recorded area is filled down to it.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        value: impl Into<SharedString>,
        recorded: impl IntoIterator<Item = ProjectionPoint>,
        projected: impl IntoIterator<Item = ProjectionPoint>,
        now: f64,
        value_domain: (f64, f64),
    ) -> Self {
        let plain: Format = Rc::new(|value| value.to_string().into());
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            value: value.into(),
            context: None,
            metrics: Vec::new(),
            recorded: recorded.into_iter().collect(),
            projected: projected.into_iter().collect(),
            now,
            domain: value_domain,
            annotations: Vec::new(),
            now_label: "Now".into(),
            recorded_label: "Recorded".into(),
            projected_label: "Projected".into(),
            series: SeriesRole::One,
            format_value: plain.clone(),
            format_time: plain,
            size: CompositeChartSize::Md,
        }
    }

    /// Says more beside the current reading.
    pub fn context(mut self, context: impl Into<SharedString>) -> Self {
        self.context = Some(context.into());
        self
    }

    /// Adds a labeled reading at the end of the header.
    pub fn metric(mut self, label: impl Into<SharedString>, value: impl Into<SharedString>) -> Self {
        self.metrics.push((label.into(), value.into()));
        self
    }

    /// Marks an event on the time axis, and lists it under the chart.
    pub fn annotation(mut self, id: impl Into<SharedString>, label: impl Into<SharedString>, time: f64) -> Self {
        self.annotations.push((id.into(), label.into(), time));
        self
    }

    /// Names the mark between what was recorded and what is projected; "Now" by default.
    pub fn now_label(mut self, label: impl Into<SharedString>) -> Self {
        self.now_label = label.into();
        self
    }

    /// Names the recorded series in the legend.
    pub fn recorded_label(mut self, label: impl Into<SharedString>) -> Self {
        self.recorded_label = label.into();
        self
    }

    /// Names the projected series in the legend.
    pub fn projected_label(mut self, label: impl Into<SharedString>) -> Self {
        self.projected_label = label.into();
        self
    }

    /// Paints both series in a series role; the first by default.
    pub fn series(mut self, role: SeriesRole) -> Self {
        self.series = role;
        self
    }

    /// Formats the value axis and the readings.
    pub fn format_value(mut self, format: impl Fn(f64) -> SharedString + 'static) -> Self {
        self.format_value = Rc::new(format);
        self
    }

    /// Formats the time axis, the readout and the annotations.
    pub fn format_time(mut self, format: impl Fn(f64) -> SharedString + 'static) -> Self {
        self.format_time = Rc::new(format);
        self
    }

    /// The plot's rows, the card's inset and the current reading's role, relative to Density.
    /// Defaults to `Md`.
    pub fn size(mut self, size: CompositeChartSize) -> Self {
        self.size = size;
        self
    }

    fn check(&self) -> Result<(), &'static str> {
        let (low, high) = self.domain;
        if !self.now.is_finite() {
            return Err("A projection needs a time for now.");
        }
        if !low.is_finite() || !high.is_finite() || low > 0. || high <= 0. {
            return Err("The value domain must hold zero.");
        }
        for points in [&self.recorded, &self.projected] {
            if points.iter().any(|point| !point.x.is_finite() || !point.y.is_finite()) || points.windows(2).any(|pair| pair[1].x < pair[0].x) {
                return Err("The readings must be in the order of their time.");
            }
        }
        let now = SharedString::from("now");
        unique(self.annotations.iter().map(|(id, ..)| id).chain([&now]), "Each annotation needs its own id.")?;
        if self.annotations.iter().any(|(.., time)| !time.is_finite()) {
            return Err("Each annotation needs a time.");
        }
        Ok(())
    }
}

impl RenderOnce for ProjectionChart {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        if let Err(reason) = self.check() {
            return refusal(a, self.id, self.label, reason);
        }
        let s = a.spatial();
        let palette = a.palette();
        let (ink, muted) = (palette.ink.gpui(), palette.muted.gpui());
        let points = |points: &[ProjectionPoint]| -> Vec<CompositePoint> {
            points.iter().map(|point| CompositePoint::new(CompositeX::Number(point.x), point.y)).collect()
        };
        let recorded = CompositeSeries::area("recorded", self.recorded_label.clone(), points(&self.recorded))
            .series(self.series)
            .gradient(true)
            .preserve_duplicate_x(true);
        let projected = CompositeSeries::line("projected", self.projected_label.clone(), points(&self.projected))
            .series(self.series)
            .dash(CompositeDash::Dashed)
            .preserve_duplicate_x(true);
        let mark = |id: SharedString, label: SharedString, time: f64| {
            CompositeReference::sample(id, label, CompositeX::Number(time)).show_label(true)
        };
        let references = std::iter::once(mark("now".into(), self.now_label.clone(), self.now))
            .chain(self.annotations.iter().map(|(id, label, time)| mark(id.clone(), label.clone(), *time)));
        let (value, time) = (self.format_value.clone(), self.format_time.clone());
        let mut chart = CompositeChart::new(a, self.id.clone(), self.label.clone(), [recorded, projected])
            .references(references)
            .primary_axis(
                CompositeAxis::new(self.label.clone()).domain(self.domain.0, self.domain.1).format(move |reading| value(reading)),
            )
            .format_x(move |x| match x {
                CompositeX::Number(at) => time(*at),
                CompositeX::Time(at) => time(*at as f64),
                CompositeX::Category(name) => name.clone(),
            })
            .expandable(false)
            .layout(ChartLayout::Dense)
            .size(self.size);
        chart.embedded = true;

        // The web's recipe: `Xs` and `Sm` on the small inset, `Lg` and `Xl` on the large one, and
        // the reading a step down at one end and up at the other.
        let (inset, gap, headline) = match self.size {
            CompositeChartSize::Xs => (s.inset_sm(), s.gap_md(), TextRole::Heading),
            CompositeChartSize::Sm => (s.inset_sm(), s.gap_lg(), TextRole::Title),
            CompositeChartSize::Md => (s.inset_md(), s.layout_gap_md(), TextRole::Title),
            CompositeChartSize::Lg => (s.inset_lg(), s.layout_gap_md(), TextRole::Title),
            CompositeChartSize::Xl => (s.inset_lg(), s.layout_gap_md(), TextRole::Display),
        };
        let name = if self.size == CompositeChartSize::Xs { a.label_role() } else { TextRole::Body };
        let base = |role: TextRole| text_base(a, role, a.text_family(role), window);
        let lower = base(headline) - base(TextRole::Caption);
        let figures = crate::tabular_figures;
        let header = div()
            .flex()
            .flex_wrap()
            .items_end()
            .justify_between()
            .gap(gap)
            .child(
                div()
                    .child(a.text(name).font_weight(FontWeight::MEDIUM).child(self.label.clone()))
                    .child(
                        a.text(headline)
                            .font_features(figures())
                            .flex()
                            .items_start()
                            .child(self.value.clone())
                            .children(self.context.clone().map(|context| {
                                // The web's context runs on after a space.
                                a.text(TextRole::Caption).font_weight(FontWeight::NORMAL).mt(lower).ml(a.text_size(headline) * 0.25).text_color(muted).child(context)
                            })),
                    ),
            )
            .child(div().flex().flex_wrap().gap(s.layout_gap_md()).children(self.metrics.iter().map(|(label, value)| {
                div()
                    .child(a.text(TextRole::Caption).text_color(muted).child(label.clone()))
                    .child(a.text(TextRole::Body).font_features(figures()).child(value.clone()))
            })));
        div()
            .id(self.id.clone())
            .test_support()
            .role(Role::Group)
            .aria_label(self.label.clone())
            .w_full()
            .min_w_0()
            .rounded(a.panel_radius())
            .border_1()
            .border_color(palette.border_muted().gpui())
            .bg(palette.raised.gpui())
            .p(inset)
            .text_color(ink)
            .child(header)
            .child(chart)
            .when(!self.annotations.is_empty(), |card| {
                card.child(a.text(TextRole::Caption).mt(s.gap_sm()).flex().flex_wrap().gap(s.gap_md()).text_color(muted).children(
                    self.annotations.iter().map(|(_, label, time)| div().child(format!("{label}: {}", (self.format_time)(*time)))),
                ))
            })
            .into_any_element()
    }
}
