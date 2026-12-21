//! MetricChart: a metric's card, the web's `MetricChart.svelte` in its summary presentation.

use super::charts::{ChartCurve, ChartSize, TimeSeries, TimeSeriesDataset};
use super::charts::time_axes::{chart_number, nice};
use super::plot::paint_trace;
use crate::base::{Button, ButtonVariant, Dialog, DialogSize, Text};
use crate::{Appearance, ControlSize, TextRole, specs::metric_chart as spec};
use gpui_kit::{
    App, Bounds, ElementId, Hsla, InteractiveElement as _, IntoElement, ParentElement, Pixels,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _,
    TestSupportExt as _, Window, accesskit::Toggled, canvas, div, fill, point, prelude::FluentBuilder as _,
    px, size,
};
use std::rc::Rc;

pub use spec::Size as MetricChartSize;

/// The headline reading across the observed samples. Hiding a series never changes it.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum MetricAggregate {
    /// Sums every observed sample, for counters.
    #[default]
    Total,
    /// The sample-weighted mean over every observed sample.
    Average,
    /// Sums each series' last observed value.
    Last,
}

/// The marks the summary plot draws.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum MetricChartVariant {
    /// Stacked columns, one per sample.
    #[default]
    Bar,
    Line,
    Area,
}

type Format = Rc<dyn Fn(f64) -> SharedString>;
type HiddenChange = Rc<dyn Fn(&[SharedString], &mut Window, &mut App)>;
type ExpandedChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// A metric's card: its name, the headline reading and an optional period beside an
/// Expand action, an axis-free plot of its series, and a legend whose rows toggle each
/// series and carry its own reading. Expand opens the series as a full chart and a
/// table of their statistics in a dialog.
#[derive(IntoElement)]
pub struct MetricChart {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    datasets: Vec<TimeSeriesDataset>,
    description: Option<SharedString>,
    aggregate: MetricAggregate,
    format: Format,
    variant: MetricChartVariant,
    curve: ChartCurve,
    size: MetricChartSize,
    expandable: bool,
    expanded: Option<bool>,
    on_expanded_change: Option<ExpandedChange>,
    hidden: Option<Vec<SharedString>>,
    on_hidden_change: Option<HiddenChange>,
}

impl MetricChart {
    /// Creates a summary card of stacked columns. A series is named, and hidden, by its label.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        datasets: impl IntoIterator<Item = TimeSeriesDataset>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            datasets: datasets.into_iter().collect(),
            description: None,
            aggregate: MetricAggregate::Total,
            format: Rc::new(|value| chart_number(value).into()),
            variant: MetricChartVariant::Bar,
            curve: ChartCurve::default(),
            size: MetricChartSize::Sm,
            expandable: true,
            expanded: None,
            on_expanded_change: None,
            hidden: None,
            on_hidden_change: None,
        }
    }

    /// The period or explanation below the reading.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// How the headline aggregates the observed samples; `Total` by default.
    pub fn aggregate(mut self, aggregate: MetricAggregate) -> Self {
        self.aggregate = aggregate;
        self
    }

    /// Formats the headline and every legend reading.
    pub fn format(mut self, format: impl Fn(f64) -> SharedString + 'static) -> Self {
        self.format = Rc::new(format);
        self
    }

    /// Stacked columns by default; line and area draw the same series.
    pub fn variant(mut self, variant: MetricChartVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Smooth or straight lines and areas. Columns are unchanged.
    pub fn curve(mut self, curve: ChartCurve) -> Self {
        self.curve = curve;
        self
    }

    /// The card's inset and rhythm and the plot's height, relative to Density: `Xs` is a
    /// dense tile, `Sm` (default) the summary card with a three-row plot, `Md` six rows,
    /// `Lg` a headline card on the lg inset with ten rows.
    pub fn size(mut self, size: MetricChartSize) -> Self {
        self.size = size;
        self
    }

    /// Whether to offer the built-in expanded view; `true` by default.
    pub fn expandable(mut self, expandable: bool) -> Self {
        self.expandable = expandable;
        self
    }

    /// Controls the expanded view; omitted, the card keeps it itself.
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = Some(expanded);
        self
    }

    /// Reports opening and closing the expanded view.
    pub fn on_expanded_change(mut self, change: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_expanded_change = Some(Rc::new(change));
        self
    }

    /// Controls the hidden series, by label; omitted, the legend keeps them itself.
    pub fn hidden_series(mut self, labels: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.hidden = Some(labels.into_iter().map(Into::into).collect());
        self
    }

    /// Reports the hidden series after a legend row toggles one.
    pub fn on_hidden_series_change(
        mut self,
        change: impl Fn(&[SharedString], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_hidden_change = Some(Rc::new(change));
        self
    }
}

struct Statistics {
    label: SharedString,
    color: Hsla,
    count: usize,
    min: Option<f64>,
    max: Option<f64>,
    total: Option<f64>,
    last: Option<f64>,
}

impl Statistics {
    fn of(dataset: &TimeSeriesDataset, color: Hsla) -> Self {
        let values: Vec<f64> = dataset.samples().filter_map(|(_, value)| value).collect();
        let total = (!values.is_empty()).then(|| values.iter().sum());
        Self {
            label: dataset.name().clone(),
            color,
            count: values.len(),
            min: values.iter().copied().reduce(f64::min),
            max: values.iter().copied().reduce(f64::max),
            total,
            last: dataset.samples().last().and_then(|(_, value)| value),
        }
    }

    fn average(&self) -> Option<f64> {
        self.total.map(|total| total / self.count as f64)
    }

    fn reading(&self, aggregate: MetricAggregate) -> Option<f64> {
        match aggregate {
            MetricAggregate::Total => self.total,
            MetricAggregate::Average => self.average(),
            MetricAggregate::Last => self.last,
        }
    }
}

fn headline(rows: &[Statistics], aggregate: MetricAggregate) -> Option<f64> {
    let observed: Vec<_> = rows.iter().filter(|row| row.count > 0).collect();
    if observed.is_empty() {
        return None;
    }
    Some(match aggregate {
        MetricAggregate::Average => {
            observed.iter().filter_map(|row| row.total).sum::<f64>()
                / observed.iter().map(|row| row.count).sum::<usize>() as f64
        }
        _ => observed.iter().filter_map(|row| row.reading(aggregate)).sum(),
    })
}

/// One series' marks, in data units: columns as `(x0, x1, y0, y1)`, or a trace's points.
enum Plotted {
    Columns(Vec<(f64, f64, f64, f64)>),
    Trace(Vec<Option<(f64, f64)>>),
}

struct Plot {
    series: Vec<(Hsla, Plotted)>,
    x: (f64, f64),
    y: (f64, f64),
    area: bool,
    curve: ChartCurve,
}

impl Plot {
    fn build(
        datasets: &[(TimeSeriesDataset, Hsla)],
        hidden: &[SharedString],
        variant: MetricChartVariant,
        curve: ChartCurve,
    ) -> Option<Self> {
        let mut stamps: Vec<i64> = datasets
            .iter()
            .flat_map(|(dataset, _)| dataset.samples().filter(|(_, v)| v.is_some()).map(|(t, _)| t))
            .collect();
        stamps.sort_unstable();
        stamps.dedup();
        let (&first, &last) = (stamps.first()?, stamps.last()?);
        let visible = datasets.iter().filter(|(dataset, _)| !hidden.contains(dataset.name()));
        let mut series = Vec::new();
        let (mut low, mut high) = (f64::INFINITY, f64::NEG_INFINITY);
        let (mut x0, mut x1) = (first as f64, last as f64);
        if variant == MetricChartVariant::Bar {
            // The web's `timeSeriesBars`: each column is 0.72 of its nearer neighbour's
            // step, stacked up from zero (or down, below it) over the series before it.
            let half = |index: usize| {
                let x = stamps[index] as f64;
                let before = index.checked_sub(1).map(|i| x - stamps[i] as f64);
                let after = stamps.get(index + 1).map(|&next| next as f64 - x);
                before.into_iter().chain(after).reduce(f64::min).unwrap_or(1.) * 0.36
            };
            let (mut above, mut below) = (vec![0.; stamps.len()], vec![0.; stamps.len()]);
            low = 0.;
            high = 0.;
            for (dataset, color) in visible {
                let mut columns = Vec::new();
                for (stamp, value) in dataset.samples() {
                    let (Some(value), Ok(index)) = (value, stamps.binary_search(&stamp)) else {
                        continue;
                    };
                    let sums = if value < 0. { &mut below } else { &mut above };
                    let base = sums[index];
                    sums[index] += value;
                    let (x, h) = (stamp as f64, half(index));
                    x0 = x0.min(x - h);
                    x1 = x1.max(x + h);
                    low = low.min(base.min(base + value));
                    high = high.max(base.max(base + value));
                    columns.push((x - h, x + h, base, base + value));
                }
                series.push((*color, Plotted::Columns(columns)));
            }
            if high == low {
                high = low + 1.;
            }
        } else {
            for (dataset, color) in visible {
                let points: Vec<_> = dataset
                    .samples()
                    .map(|(t, v)| v.map(|v| (t as f64, v)))
                    .collect();
                for &(_, v) in points.iter().flatten() {
                    low = low.min(v);
                    high = high.max(v);
                }
                series.push((*color, Plotted::Trace(points)));
            }
            if !low.is_finite() {
                (low, high) = (0., 1.);
            }
        }
        if x1 == x0 {
            (x0, x1) = (x0 - 0.5, x1 + 0.5);
        }
        Some(Self {
            series,
            x: (x0, x1),
            y: nice(low, high),
            area: variant == MetricChartVariant::Area,
            curve,
        })
    }

    /// The web's minimal presentation: the inset above and after the marks, none below or before.
    fn paint(self, bounds: Bounds<Pixels>, inset: Pixels, window: &mut Window) {
        let plot = Bounds::new(
            point(bounds.left(), bounds.top() + inset),
            size((bounds.size.width - inset).max(px(0.)), (bounds.size.height - inset).max(px(0.))),
        );
        let (x0, x1) = self.x;
        let (y0, y1) = self.y;
        let x = |v: f64| plot.left() + plot.size.width * (((v - x0) / (x1 - x0)) as f32);
        let y = |v: f64| plot.bottom() - plot.size.height * (((v - y0) / (y1 - y0)) as f32);
        for (color, marks) in self.series {
            match marks {
                Plotted::Columns(columns) => {
                    for (a, b, base, top) in columns {
                        let (top, bottom) = (y(top.max(base)), y(top.min(base)));
                        if bottom > top {
                            window.paint_quad(fill(
                                Bounds::new(point(x(a), top), size(x(b) - x(a), bottom - top)),
                                color,
                            ));
                        }
                    }
                }
                Plotted::Trace(points) => {
                    let baseline = self.area.then(|| y(0f64.clamp(y0, y1)));
                    for segment in points.split(Option::is_none).filter(|s| !s.is_empty()) {
                        let points = segment.iter().flatten().map(|&(t, v)| point(x(t), y(v)));
                        paint_trace(window, points, baseline, color, 0.3, self.curve, false);
                    }
                }
            }
        }
    }
}

#[derive(Default)]
struct Local {
    expanded: bool,
    hidden: Vec<SharedString>,
}

impl RenderOnce for MetricChart {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let slots = spec::resolve(spec::Props { size: self.size });
        let local = window.use_keyed_state((self.id.clone(), "metric-chart"), cx, |_, _| Local::default());
        let hidden = self.hidden.clone().unwrap_or_else(|| local.read(cx).hidden.clone());
        let expanded = self.expanded.unwrap_or_else(|| local.read(cx).expanded);
        // The web's `chartColor`: an explicit Series Role, else the automatic chart palette.
        let colors = super::charts::dataset_colors(a, &self.datasets);
        let datasets: Vec<(TimeSeriesDataset, Hsla)> =
            self.datasets.iter().cloned().zip(colors).collect();
        let rows: Vec<Statistics> = datasets.iter().map(|(d, color)| Statistics::of(d, *color)).collect();
        let format = self.format.clone();
        let reading = move |value: Option<f64>| -> SharedString {
            value.map_or_else(|| "No samples".into(), |value| format(value))
        };
        let muted = a.palette().muted.gpui();
        let caption = |text: SharedString| {
            div().child(Text::new(a, text).role(TextRole::Caption)).text_color(muted)
        };

        let set_expanded: Rc<dyn Fn(bool, &mut Window, &mut App)> = {
            let local = local.clone();
            let controlled = self.expanded.is_some();
            let change = self.on_expanded_change.clone();
            Rc::new(move |open, window, cx| {
                if !controlled {
                    local.update(cx, |state, cx| {
                        state.expanded = open;
                        cx.notify();
                    });
                }
                if let Some(change) = &change {
                    change(open, window, cx);
                }
            })
        };

        let identity = slots
            .identity
            .apply(div(), a)
            .child(slots.label.apply_text(div(), a).child(self.label.clone()))
            .child(
                slots
                    .value
                    .apply_text(div(), a)
                    .id((self.id.clone(), "value"))
                    .test_support()
                    .child(reading(headline(&rows, self.aggregate))),
            )
            .children(
                self.description
                    .clone()
                    .map(|text| slots.description.apply_text(div(), a).child(text)),
            );
        let expand = self.expandable.then(|| {
            let open = set_expanded.clone();
            Button::new(a, (self.id.clone(), "expand"), "Expand")
                .variant(ButtonVariant::Ghost)
                .size(ControlSize::Sm)
                .accessible_label(format!("Expand {}", self.label))
                .on_click(move |_, window, cx| open(true, window, cx))
        });
        let header = slots
            .header
            .apply(div(), a)
            .child(identity)
            .child(slots.actions.apply(div(), a).children(expand));

        let rows_height = match self.size {
            MetricChartSize::Xs | MetricChartSize::Sm => 3.,
            MetricChartSize::Md => 6.,
            MetricChartSize::Lg => 10.,
        };
        let height = a.spatial().control_height_md() * rows_height;
        let inset = a.spatial().inset_sm();
        let plot = Plot::build(&datasets, &hidden, self.variant, self.curve);
        let figure = div()
            .id((self.id.clone(), "plot"))
            .test_support()
            .role(Role::Image)
            .aria_label(self.label.clone())
            .w_full()
            .h(height)
            .when_some(plot, |figure, plot| {
                let plot = std::cell::Cell::new(Some(plot));
                figure.child(
                    canvas(|_, _, _| (), move |bounds, (), window, _| {
                        if let Some(plot) = plot.take() {
                            plot.paint(bounds, inset, window);
                        }
                    })
                    .size_full(),
                )
            });

        let toggle: Rc<dyn Fn(&SharedString, &mut Window, &mut App)> = {
            let local = local.clone();
            let controlled = self.hidden.is_some();
            let change = self.on_hidden_change.clone();
            let hidden = hidden.clone();
            Rc::new(move |label, window, cx| {
                let mut next = hidden.clone();
                if let Some(at) = next.iter().position(|h| h == label) {
                    next.remove(at);
                } else {
                    next.push(label.clone());
                }
                if !controlled {
                    let stored = next.clone();
                    local.update(cx, |state, cx| {
                        state.hidden = stored;
                        cx.notify();
                    });
                }
                if let Some(change) = &change {
                    change(&next, window, cx);
                }
            })
        };
        let hover = a.palette().hover.gpui();
        let gap_md = a.spatial().gap_md();
        let legend = slots
            .legend
            .apply(div(), a)
            .children(rows.iter().enumerate().map(|(index, row)| {
                let off = hidden.contains(&row.label);
                let toggle = toggle.clone();
                let label = row.label.clone();
                let dot = div()
                    .size(gap_md)
                    .flex_none()
                    .rounded_full()
                    .border_1()
                    .border_color(row.color)
                    .when(!off, |dot| dot.bg(row.color));
                slots
                    .legend_item
                    .apply(div(), a)
                    // The web legend is a one-column grid, whose rows span it.
                    .w_full()
                    .id((self.id.clone(), SharedString::from(format!("series-{index}"))))
                    .test_support()
                    .role(Role::Button)
                    .aria_label(row.label.clone())
                    .aria_toggled(if off { Toggled::False } else { Toggled::True })
                    .cursor_pointer()
                    .hover(move |style| style.bg(hover))
                    .on_click(move |_, window, cx| toggle(&label, window, cx))
                    .child(dot)
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .when(off, |name| name.text_color(muted))
                            .child(row.label.clone()),
                    )
                    .child(slots.legend_value.apply(div(), a).child(reading(row.reading(self.aggregate))))
            }))
            .when(rows.is_empty(), |legend| legend.child(caption("No samples in this period.".into())))
            .when(!rows.is_empty() && rows.iter().all(|row| hidden.contains(&row.label)), |legend| {
                legend.child(caption("All series hidden. Use the legend to restore them.".into()))
            });

        let detail = self.expandable.then(|| {
            let close = set_expanded.clone();
            let mut dialog = Dialog::new(a, (self.id.clone(), "detail"), self.label.clone())
                .size(DialogSize::Wide)
                .open(expanded)
                .on_open_change(move |open, window, cx| close(*open, window, cx));
            if let Some(description) = self.description.clone() {
                dialog = dialog.description(description);
            }
            if expanded {
                let table = crate::base::Table::new(
                    a,
                    ["Series", "Min", "Max", "Average", "Total"],
                    rows.iter()
                        .map(|row| {
                            vec![
                                row.label.clone(),
                                reading(row.min),
                                reading(row.max),
                                reading(row.average()),
                                reading(row.total),
                            ]
                        })
                        .collect(),
                )
                .caption(format!("{}: observed sample statistics", self.label));
                dialog = dialog.content(
                    div()
                        .flex()
                        .flex_col()
                        .min_w_0()
                        .gap(a.spatial().layout_gap_md())
                        .child(
                            TimeSeries::new(a, (self.id.clone(), "detail-plot"), self.label.clone(), self.datasets.clone())
                                .size(ChartSize::Large)
                                .area(self.variant != MetricChartVariant::Line)
                                .curve(self.curve)
                                .interactive(true),
                        )
                        .child(table),
                );
            }
            dialog
        });

        slots
            .root
            .apply(div(), a)
            .id(self.id.clone())
            .test_support()
            .role(Role::Region)
            .aria_label(self.label.clone())
            .child(header)
            .child(figure)
            .child(legend)
            // The dialog's anchor stays out of the column, so it adds no gap below the legend.
            .children(detail.map(|detail| div().absolute().child(detail)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Scheme;
    use crate::data::TimeSeriesPoint;
    use gpui_kit::test::{TestQueryExt as _, TestWindowExt as _};
    use gpui_kit::{AppContext as _, Context, HeadlessAppContext, Render, WindowOptions, open_window, platform};
    use std::{cell::RefCell, sync::Arc};

    struct Card(Appearance, Rc<RefCell<Vec<Vec<SharedString>>>>);

    impl Render for Card {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let series = |label: &'static str, values: &[f64]| {
                let points = values.iter().enumerate().map(|(t, &v)| TimeSeriesPoint::new(t as i64, v));
                TimeSeriesDataset::new(label, points.collect::<Vec<_>>())
            };
            let reports = self.1.clone();
            div().w(px(480.)).child(
                MetricChart::new(&self.0, "throughput", "Throughput", [
                    series("Cloud", &[12., 42., 25., 53.]),
                    series("Edge", &[5., 5.]),
                ])
                .on_hidden_series_change(move |hidden, _, _| reports.borrow_mut().push(hidden.to_vec())),
            )
        }
    }

    /// The web's card: a named region with its Expand action, whose legend rows hide and
    /// restore a series; the value axis is d3's nice domain, and readings read as the web's.
    #[test]
    fn a_legend_row_hides_and_restores_its_series_as_the_webs_does() {
        assert_eq!(nice(0., 53.), (0., 55.));
        // The values d3-scale returns for the same domains.
        assert_eq!(nice(0., 1420.), (0., 1600.));
        assert_eq!(nice(-50., 100.), (-60., 100.));
        assert_eq!(chart_number(132.), "132");
        assert_eq!(chart_number(-0.001), "0");

        let mut app = HeadlessAppContext::with_asset_source(
            platform::current_platform(true).text_system(),
            Arc::new(crate::Assets),
        );
        let reports = Rc::new(RefCell::new(Vec::new()));
        let handle = app.update(|cx| {
            let a = Appearance::initialize(cx, Scheme::Dark);
            let reports = reports.clone();
            open_window(
                WindowOptions { show: false, focus: false, ..Default::default() },
                cx,
                move |_, cx| cx.new(|_| Card(a, reports)),
            )
            .unwrap()
            .0
        });
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            // The region and its plot both take the metric's name, as the web's section and figure do.
            assert_eq!(window.find("throughput").role(), Some(Role::Region));
            assert_eq!(window.find("throughput").label(), Some("Throughput"));
            assert!(window.try_find_by_label("Expand Throughput").is_some());
            let edge = (ElementId::from("throughput"), SharedString::from("series-1"));
            window.within("throughput").click(edge.clone(), cx);
            window.render_frame(cx);
            window.within("throughput").click(edge, cx);
            window.render_frame(cx);
        })
        .unwrap();
        let edge: SharedString = "Edge".into();
        assert_eq!(*reports.borrow(), vec![vec![edge], vec![]]);
    }
}
