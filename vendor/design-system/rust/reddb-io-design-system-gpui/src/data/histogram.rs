//! The web Histogram (`Histogram.svelte`, `internal/HistogramChart.svelte`): equal-width
//! bins (`histogramBins`) drawn as LayerChart draws them, with the count axis' nice domain
//! and whole-number ticks, the muted grid, a band scale padded by 0.08 of a bin, as many
//! bin labels as fit under the plot, and a reading of the bin under the pointer.
use super::time_axes::{axis_label_width, nice, ticks, value_axis_gutter};
use super::*;
use gpui_kit::{Hsla, Point, TextRun, font, point, size};

/// A Histogram's five sizes, each relative to Density (`histogram.spec.json`): the plot's
/// height in md controls, `Xs` two rows, `Sm` three, `Md` six, `Lg` ten and `Xl` fourteen.
pub type HistogramSize = crate::specs::histogram::Size;

impl From<ChartSize> for HistogramSize {
    fn from(size: ChartSize) -> Self {
        match size {
            ChartSize::ExtraSmall => Self::Xs,
            ChartSize::Small => Self::Sm,
            ChartSize::Medium => Self::Md,
            ChartSize::Large => Self::Lg,
            ChartSize::ExtraLarge => Self::Xl,
        }
    }
}

/// The bottom gutter for one line of bin labels (`CATEGORY_AXIS_GUTTER_PX`).
const CATEGORY_AXIS_GUTTER_PX: f32 = 28.;
/// A bin label's baseline below the plot, where LayerChart sets it.
const BIN_LABEL_BASELINE_PX: f32 = 18.;
/// The gap between a count label and the plot.
const COUNT_LABEL_GAP_PX: f32 = 6.;
/// LayerChart's spacing between ticks on a vertical axis.
const COUNT_TICK_SPACING_PX: f32 = 50.;
/// Space between bars, as a fraction of each bin (d3's inner and outer band padding).
const BAND_PADDING: f32 = 0.08;
/// A count label's baseline below its tick: SVG `dy="0.32em"`.
const LABEL_DY_EM: f32 = 0.32;

/// One bin: its label, from its edges, and how many readings fell in it.
#[derive(Clone, Debug, PartialEq)]
struct Bin {
    label: SharedString,
    count: usize,
}

/// `formatChartNumber`: at most `digits` decimals, trailing zeros dropped.
fn chart_number(value: f64, digits: usize) -> String {
    if !value.is_finite() {
        return String::new();
    }
    let text = format!("{value:.digits$}");
    let text = if text.contains('.') { text.trim_end_matches('0').trim_end_matches('.') } else { &text };
    if text == "-0" { "0".to_owned() } else { text.to_owned() }
}

/// `fractionDigitsFor`: one significant digit past the step's own magnitude.
fn fraction_digits(step: f64) -> usize {
    if !step.is_finite() || step <= 0. {
        return 2;
    }
    (1. - step.log10().floor()).clamp(0., 6.) as usize
}

/// `histogramBins`: `bins` equal-width bins over the finite readings, the maximum in the
/// last, each labelled by its edges (`18–23.7`). One reading repeated is one bin.
fn histogram_bins(values: &[f64], bins: u16) -> Vec<Bin> {
    let Some((&first, rest)) = values.split_first() else {
        return Vec::new();
    };
    let (lo, hi) = rest.iter().fold((first, first), |(lo, hi), &x| (lo.min(x), hi.max(x)));
    if hi == lo {
        return vec![Bin { label: chart_number(lo, 2).into(), count: values.len() }];
    }
    let n = usize::from(bins.max(1));
    // Halved when the span overflows, so the widest finite range still bins.
    let span = hi - lo;
    let step = span / n as f64;
    let edge = |i: usize| {
        if i == n {
            hi
        } else if span.is_finite() {
            lo + step * i as f64
        } else {
            lo + (hi * 0.5 - lo * 0.5) / n as f64 * 2. * i as f64
        }
    };
    let mut counts = vec![0usize; n];
    for &x in values {
        let t = if span.is_finite() { (x - lo) / step } else { (x * 0.5 - lo * 0.5) / ((hi * 0.5 - lo * 0.5) / n as f64) };
        counts[(t.floor() as usize).min(n - 1)] += 1;
    }
    let digits = fraction_digits(if span.is_finite() { step } else { f64::MAX });
    counts
        .into_iter()
        .enumerate()
        .map(|(i, count)| Bin {
            label: format!("{}–{}", chart_number(edge(i), digits), chart_number(edge(i + 1), digits)).into(),
            count,
        })
        .collect()
}

/// `bandLabelCount` and LayerChart's band ticks: the index of every bin whose label
/// shows, every n-th once they no longer all fit across `width`.
fn shown_labels(labels: &[SharedString], width: f32) -> Vec<usize> {
    let slot = axis_label_width(labels) + COUNT_LABEL_GAP_PX;
    let fit = ((width / slot).floor() as usize).clamp(1, labels.len().max(1));
    let every = if fit < labels.len() { labels.len().div_ceil(fit) } else { 1 };
    (0..labels.len()).step_by(every).collect()
}

/// Fills `bounds` as an SVG rect is drawn: a band's edges fall between device pixels, so
/// each edge pixel takes the share of it the rect covers rather than snapping whole.
/// The Heatmap's calendar cells are painted the same way.
pub(crate) fn paint_covered(window: &mut Window, bounds: Bounds<Pixels>, color: Hsla) {
    let scale = window.scale_factor();
    let spans = |low: f32, high: f32| -> Vec<(f32, f32, f32)> {
        let (low, high) = (low * scale, high * scale);
        if high <= low {
            return Vec::new();
        }
        if high.ceil() - low.floor() <= 1. {
            return vec![(low.floor(), high.ceil(), high - low)];
        }
        let (inner_low, inner_high) = (low.ceil(), high.floor());
        [
            (low.floor(), inner_low, inner_low - low),
            (inner_low, inner_high, 1.),
            (inner_high, high.ceil(), high - inner_high),
        ]
        .into_iter()
        .filter(|&(from, to, share)| to > from && share > 0.)
        .collect()
    };
    for (left, right, across) in spans(bounds.left().as_f32(), bounds.right().as_f32()) {
        for (top, bottom, down) in spans(bounds.top().as_f32(), bounds.bottom().as_f32()) {
            let corners = Bounds::from_corners(
                point(px(left / scale), px(top / scale)),
                point(px(right / scale), px(bottom / scale)),
            );
            window.paint_quad(gpui_kit::fill(corners, color.opacity(across * down)));
        }
    }
}

/// The pointer over the figure: the bin it reads, where it is from the drawing's origin, and
/// the drawing's width when it moved there.
type Hover = Option<(usize, Point<Pixels>, Pixels)>;

/// Distribution of finite readings across equal-width bins. The maximum belongs to the last bin.
#[derive(IntoElement)]
pub struct Histogram {
    a: Appearance,
    id: ElementId,
    label: SharedString,
    values: Vec<f64>,
    bins: u16,
    size: HistogramSize,
    series: SeriesRole,
}

impl Histogram {
    pub fn new(
        a: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        values: impl IntoIterator<Item = f64>,
    ) -> Self {
        Self {
            a: a.clone(),
            id: id.into(),
            label: label.into(),
            values: values.into_iter().filter(|v| v.is_finite()).collect(),
            bins: 10,
            size: HistogramSize::Lg,
            series: SeriesRole::One,
        }
    }

    /// How many equal-width bins to split the readings' range into (at least one). Defaults to ten.
    pub fn bins(mut self, bins: u16) -> Self {
        self.bins = bins.max(1);
        self
    }

    /// The plot's height in md controls, relative to Density: `Xs` two rows without axes,
    /// `Sm` three, `Md` six, `Lg` (default) ten and `Xl` fourteen. Takes a [`ChartSize`] too.
    pub fn size(mut self, size: impl Into<HistogramSize>) -> Self {
        self.size = size.into();
        self
    }

    /// The Series Role the bars are drawn in.
    pub fn series(mut self, series: SeriesRole) -> Self {
        self.series = series;
        self
    }
}

impl RenderOnce for Histogram {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.a;
        let slots = crate::specs::histogram::resolve(crate::specs::histogram::Props { size: self.size });
        // The web's `CHART_ROWS`.
        let rows = match self.size {
            HistogramSize::Xs => 2.,
            HistogramSize::Sm => 3.,
            HistogramSize::Md => 6.,
            HistogramSize::Lg => 10.,
            HistogramSize::Xl => 14.,
        };
        let height = (a.spatial().control_height_md() * rows).round();
        let inset = super::super::room::inset(a);
        let height = super::super::room::offered().map_or(height, |room| height.max(room - inset * 2.));
        let data = histogram_bins(&self.values, self.bins);
        let largest = data.iter().map(|bin| bin.count).max().unwrap_or(0);
        // Two rows have no room for axis text: the marks alone, and the values on hover.
        let axes = self.size != HistogramSize::Xs;
        let gutters = if axes {
            time_axes::Gutters {
                top: a.spatial().inset_sm().as_f32(),
                right: a.spatial().inset_sm().as_f32(),
                bottom: CATEGORY_AXIS_GUTTER_PX,
                left: value_axis_gutter(&[largest.to_string().into()]),
            }
        } else {
            time_axes::Gutters { top: 2., right: 2., bottom: 2., left: 2. }
        };
        let bar = a.series_color(self.series);
        let hover = window.use_keyed_state((self.id.clone(), "histogram-hover"), cx, |_, _| Hover::None);
        let reading = *hover.read(cx);
        let bounds = Rc::new(Cell::new(Bounds::<Pixels>::default()));

        let grid = a.system.tokens.measure_colors(a.scheme()).muted_surface.gpui();
        let ink = a.palette().muted.gpui();
        let family = a.text_family(TextRole::Caption);
        let text_size = a.text_size(TextRole::Caption);
        let paint_bins = data.clone();
        let measure = bounds.clone();
        let drawing = canvas(
            move |rect, _, _| measure.set(rect),
            move |rect, (), window, _| {
                let plot = Bounds::new(
                    point(rect.left() + px(gutters.left), rect.top() + px(gutters.top)),
                    size(
                        (rect.size.width - px(gutters.left + gutters.right)).max(px(0.)),
                        (rect.size.height - px(gutters.top + gutters.bottom)).max(px(0.)),
                    ),
                );
                if paint_bins.is_empty() {
                    return;
                }
                let face = font(family.clone());
                let text = |content: SharedString, anchor: Pixels, baseline: Pixels, end: bool, window: &mut Window| {
                    let run = TextRun { len: content.len(), font: face.clone(), color: ink, ..Default::default() };
                    let line = window.text_system().shape_line(content, text_size, &[run], None);
                    let start = if end { anchor - line.width() } else { anchor - line.width() / 2. };
                    for run in &line.runs {
                        for glyph in &run.glyphs {
                            let origin = point(start + glyph.position.x, baseline);
                            let _ = window.paint_glyph(origin, run.font_id, glyph.id, text_size, ink);
                        }
                    }
                };
                // LayerChart's `yNice` from a zero baseline, and only whole-number ticks.
                let (_, top) = nice(0., largest as f64);
                let y = |count: f64| {
                    let fraction = if top > 0. { (top - count) as f32 / top as f32 } else { 1. };
                    plot.top() + plot.size.height * fraction
                };
                let count = (plot.size.height.as_f32() / COUNT_TICK_SPACING_PX).round().max(2.);
                for tick in ticks(0., top, count as f64).into_iter().filter(|tick| axes && tick.fract() == 0.) {
                    let at = y(tick);
                    window.paint_quad(gpui_kit::fill(
                        Bounds::new(point(plot.left(), at - px(0.5)), size(plot.size.width, px(1.))),
                        grid,
                    ));
                    let baseline = at + text_size * LABEL_DY_EM;
                    text(chart_number(tick, 0).into(), plot.left() - px(COUNT_LABEL_GAP_PX), baseline, true, window);
                }
                // d3's band scale: `paddingInner` and `paddingOuter` of 0.08, centred.
                let n = paint_bins.len() as f32;
                let step = plot.size.width / (n - BAND_PADDING + 2. * BAND_PADDING);
                let start = (plot.size.width - step * (n - BAND_PADDING)) / 2.;
                let band = step * (1. - BAND_PADDING);
                let left = |index: usize| plot.left() + start + step * index as f32;
                for (index, bin) in paint_bins.iter().enumerate() {
                    let at = y(bin.count as f64);
                    paint_covered(window, Bounds::new(point(left(index), at), size(band, y(0.) - at)), bar.gpui());
                }
                let labels: Vec<SharedString> = paint_bins.iter().map(|bin| bin.label.clone()).collect();
                for index in shown_labels(&labels, plot.size.width.as_f32()).into_iter().filter(|_| axes) {
                    let centre = left(index) + band / 2.;
                    text(labels[index].clone(), centre, plot.bottom() + px(BIN_LABEL_BASELINE_PX), false, window);
                }
            },
        )
        .w_full()
        .h(height);

        // The web reads the bin from the pointer across the plot and lays one bin's share of
        // it under the pointer, `plotWidth / bins` wide.
        let plot_width = move |width: Pixels| (width.as_f32() - gutters.left - gutters.right).max(1.);
        let highlight = reading.filter(|_| !data.is_empty()).map(|(index, _, width)| {
            let band = plot_width(width) / data.len() as f32;
            div()
                .absolute()
                .left(inset + px(gutters.left + band * index as f32))
                .top(inset + px(gutters.top))
                .w(px(band))
                .h((height - px(gutters.top + gutters.bottom)).max(px(0.)))
                .bg(a.palette().ink.gpui().opacity(0.1))
        });
        let total: usize = data.iter().map(|bin| bin.count).sum();
        let tooltip = reading.and_then(|(index, at, width)| {
            let bin = data.get(index)?;
            let cumulative: usize = data[..=index].iter().map(|bin| bin.count).sum();
            let share = |count: usize, digits: usize| {
                if total > 0 { format!("{:.digits$}%", count as f64 / total as f64 * 100.) } else { "0%".to_owned() }
            };
            Some(
                // The card sits in its own layer, so popping it never grows the figure.
                div().absolute().top_0().left_0().size_full().child(
                    super::super::VizTooltip::new(a, (self.id.clone(), "histogram-tooltip"))
                        .title(bin.label.clone())
                        .rows([super::super::VizTooltipRow::new(self.label.clone(), bin.count.to_string())
                            .detail(format!("{} · cum {}", share(bin.count, 1), share(cumulative, 0)))
                            .swatch(bar)])
                        .anchor(
                            (at.x + inset).as_f32() as f64,
                            (at.y + inset).as_f32() as f64,
                            width.as_f32() as f64,
                            height.as_f32() as f64,
                        ),
                ),
            )
        });

        let bins = data.len();
        let follow = hover.clone();
        let leave = hover.clone();
        slots
            .root
            .apply(div(), a)
            .id(self.id.clone())
            .test_support()
            .role(Role::Image)
            .aria_label(self.label.clone())
            .relative()
            .p(inset)
            .on_hover(move |over, window, cx| {
                if !*over && leave.read(cx).is_some() {
                    leave.update(cx, |state, _| *state = None);
                    window.refresh();
                }
            })
            .on_mouse_move(move |event, window, cx| {
                if bins == 0 {
                    return;
                }
                let rect = bounds.get();
                let at = event.position - rect.origin;
                let fraction = ((at.x.as_f32() - gutters.left) / plot_width(rect.size.width)).clamp(0., 0.9999);
                let index = (fraction * bins as f32).floor() as usize;
                let next = Some((index, at, rect.size.width));
                if *follow.read(cx) != next {
                    follow.update(cx, |state, _| *state = next);
                    window.refresh();
                }
            })
            .child(drawing)
            .children(highlight)
            .children(tooltip)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The web's bins and labels: the maximum in the last bin, edges to one digit past the
    /// step, one bin for a single reading, and every n-th label once they stop fitting.
    #[test]
    fn bins_labels_and_ticks_follow_the_web() {
        let bins = histogram_bins(&[1., 3., 3., 5., 2., 4., 4., 2., 2., 2.], 10);
        let counts: Vec<usize> = bins.iter().map(|bin| bin.count).collect();
        assert_eq!(counts, vec![1, 0, 4, 0, 0, 2, 0, 2, 0, 1]);
        assert_eq!(bins[0].label, "1–1.4");
        assert_eq!(bins[9].label, "4.6–5");
        assert_eq!(histogram_bins(&[18., 41.], 3)[0].label, "18–25.7");
        assert_eq!(histogram_bins(&[3., 3.], 10), vec![Bin { label: "3".into(), count: 2 }]);
        assert_eq!(histogram_bins(&[-f64::MAX, 0., f64::MAX], 2).iter().map(|bin| bin.count).collect::<Vec<_>>(), vec![1, 2]);
        let labels: Vec<SharedString> = bins.iter().map(|bin| bin.label.clone()).collect();
        // "1.4–1.8" budgets 55px and 6px of room: 712px fits all ten, 300px four, every third.
        assert_eq!(shown_labels(&labels, 712.).len(), 10);
        assert_eq!(shown_labels(&labels, 300.), vec![0, 3, 6, 9]);
    }
}
