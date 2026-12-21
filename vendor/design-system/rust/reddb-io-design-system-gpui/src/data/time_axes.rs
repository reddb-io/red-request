//! The web TimeSeries' plot geometry, ported one function at a time so both renderers
//! reserve the same gutters, pick the same ticks and print the same labels:
//! `timeSeriesPadding`, `axisLabelWidth`, `valueAxisGutter` and `timeSeriesAxisTicks`
//! (`time-series.ts`, `chart.ts`), d3's `ticks` and `nice`, and the React plot's
//! (`TimeSeriesPlot.tsx`) value ticks, grid and label placement.
use super::*;
use crate::Appearance;
use gpui_kit::{ContentMask, Hsla, TextRun, font, point, size};

// `chart.ts`: an axis label is budgeted at the largest caption, 0.56em per character.
const AXIS_TEXT_PX: f32 = 14.;
const AXIS_CHARACTER_EM: f32 = 0.56;
const AXIS_TICK_ROOM_PX: f32 = 6.;
const MIN_VALUE_GUTTER_PX: f32 = 24.;
/// The bottom gutter for one line of time labels under the plot.
const CATEGORY_AXIS_GUTTER_PX: f32 = 28.;
/// Where a time label's centre sits below the plot.
const TIME_TICK_CENTER_PX: f32 = CATEGORY_AXIS_GUTTER_PX - 9.;
/// The gap between a value label and the plot.
const VALUE_TICK_GAP_PX: f32 = 6.;
/// The plot height each value tick asks for (`Math.floor(h / 50)`, at least two).
const VALUE_TICK_SPACING_PX: f32 = 50.;
/// An axis label's baseline below its anchor: SVG `dy="0.32em"`.
const LABEL_DY_EM: f32 = 0.32;
const DAY_MS: i64 = 86_400_000;

/// The width the widest of `labels` takes, in px.
fn axis_label_width(labels: &[SharedString]) -> f32 {
    let characters = labels.iter().map(|label| label.encode_utf16().count()).max().unwrap_or(0);
    (characters as f32 * AXIS_CHARACTER_EM * AXIS_TEXT_PX).ceil()
}

/// A left gutter wide enough for the value axis' widest label.
fn value_axis_gutter(labels: &[SharedString]) -> f32 {
    MIN_VALUE_GUTTER_PX.max(axis_label_width(labels) + AXIS_TICK_ROOM_PX)
}

/// The plot's distance from each edge of the drawing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Gutters {
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub left: f32,
}

/// `timeSeriesPadding` for a date axis: room for the value labels before the plot and for
/// half the widest time label at each end, and the inset above and after.
pub(super) fn gutters(
    samples: &[i64],
    domain: (i64, i64),
    value_labels: &[SharedString],
    format: Option<&dyn Fn(i64) -> SharedString>,
    inset: f32,
) -> Gutters {
    let labels: Vec<SharedString> = match format {
        Some(format) => std::iter::once(domain.0)
            .chain(samples.iter().copied())
            .chain(std::iter::once(domain.1))
            .map(format)
            .collect(),
        None => [domain.0, domain.1].map(|value| time_tick(value, samples)).to_vec(),
    };
    let edge = (axis_label_width(&labels) / 2.).ceil() + 6.;
    Gutters {
        top: inset.max(CATEGORY_AXIS_GUTTER_PX / 2.),
        right: inset.max(edge),
        bottom: CATEGORY_AXIS_GUTTER_PX,
        left: (value_axis_gutter(value_labels) + VALUE_TICK_GAP_PX).max(edge),
    }
}

/// `timeSeriesDomain`: the first and last sample, widened by one either side when equal.
pub(super) fn time_domain(samples: &[i64]) -> (i64, i64) {
    let first = samples.first().copied().unwrap_or(0);
    let last = samples.last().copied().unwrap_or(1);
    if first == last { (first - 1, last + 1) } else { (first, last) }
}

/// `formatTimeTick`: a compact UTC label that follows the span the samples cover.
pub(super) fn time_tick(value: i64, samples: &[i64]) -> SharedString {
    let stamp = iso(value);
    let span = samples.last().unwrap_or(&value) - samples.first().unwrap_or(&value);
    let step = samples.windows(2).map(|pair| pair[1] - pair[0]).min().unwrap_or(i64::MAX);
    let text = if span < 1_000 {
        stamp[11..23].to_owned()
    } else if span < 60_000 {
        stamp[11..19].to_owned()
    } else if span < DAY_MS {
        stamp[11..16].to_owned()
    } else if step < DAY_MS {
        stamp[5..16].replace('T', " ")
    } else if span < 366 * DAY_MS {
        stamp[5..10].to_owned()
    } else {
        stamp[0..10].to_owned()
    };
    text.into()
}

/// `formatTimeSample`: the readout's exact UTC timestamp.
pub(super) fn time_sample(value: i64) -> SharedString {
    format!("{} UTC", iso(value)[..19].replace('T', " ")).into()
}

/// `Date.prototype.toISOString`: `YYYY-MM-DDTHH:MM:SS.mmmZ`.
fn iso(value: i64) -> String {
    jiff::Timestamp::from_millisecond(value).map_or_else(
        |_| format!("{value:0>24}"),
        |time| format!("{}.{:03}Z", time.strftime("%Y-%m-%dT%H:%M:%S"), value.rem_euclid(1_000)),
    )
}

/// `timeSeriesDateTicks`: up to `capacity` observed timestamps, spread evenly by index.
fn date_ticks(samples: &[i64], capacity: usize) -> Vec<i64> {
    let count = samples.len().min(capacity.clamp(2, 12));
    let last = samples.len().saturating_sub(1) as f64;
    (0..count)
        .map(|index| samples[(index as f64 * last / (count.max(2) - 1) as f64).round() as usize])
        .collect()
}

/// `timeSeriesAxisTicks`: the most date ticks whose labels fit apart across `width`.
pub(super) fn time_ticks(
    samples: &[i64],
    domain: (i64, i64),
    width: f32,
    format: Option<&dyn Fn(i64) -> SharedString>,
) -> Vec<i64> {
    let ticks = date_ticks(samples, 12);
    if ticks.len() < 2 {
        return ticks;
    }
    let span = (domain.1 - domain.0) as f64;
    if !(span > 0. && width > 0.) {
        return Vec::new();
    }
    for count in (2..=ticks.len()).rev() {
        let candidates = if count == ticks.len() { ticks.clone() } else { date_ticks(samples, count) };
        let labels: Vec<SharedString> = candidates
            .iter()
            .map(|&value| format.map_or_else(|| time_tick(value, &candidates), |format| format(value)))
            .collect();
        let gap = (axis_label_width(&labels) + VALUE_TICK_GAP_PX) as f64;
        if candidates.windows(2).all(|pair| (pair[1] - pair[0]) as f64 * width as f64 / span >= gap) {
            return candidates;
        }
    }
    ticks[ticks.len() - 1..].to_vec()
}

/// d3's `nice` at its default ten ticks, as LayerChart applies `yNice`.
pub(in crate::data) fn nice(mut low: f64, mut high: f64) -> (f64, f64) {
    let mut previous = None;
    for _ in 0..10 {
        let step = tick_increment(low, high, 10.);
        if previous == Some(step) || !step.is_finite() || step == 0. {
            break;
        }
        if step > 0. {
            low = (low / step).floor() * step;
            high = (high / step).ceil() * step;
        } else {
            low = (low * step).ceil() / step;
            high = (high * step).floor() / step;
        }
        previous = Some(step);
    }
    (low, high)
}

fn tick_increment(low: f64, high: f64, count: f64) -> f64 {
    let step = (high - low) / count;
    let power = step.log10().floor();
    let error = step / 10f64.powf(power);
    let factor = if error >= 50f64.sqrt() {
        10.
    } else if error >= 10f64.sqrt() {
        5.
    } else if error >= 2f64.sqrt() {
        2.
    } else {
        1.
    };
    if power >= 0. { factor * 10f64.powf(power) } else { -10f64.powf(-power) / factor }
}

/// d3's `tickSpec`: the first and last tick index and the increment between them.
fn tick_spec(low: f64, high: f64, count: f64) -> (f64, f64, f64) {
    let step = (high - low) / count.max(0.);
    let power = step.log10().floor();
    let error = step / 10f64.powf(power);
    let factor = if error >= 50f64.sqrt() {
        10.
    } else if error >= 10f64.sqrt() {
        5.
    } else if error >= 2f64.sqrt() {
        2.
    } else {
        1.
    };
    let (mut first, mut last, increment);
    if power < 0. {
        let inc = 10f64.powf(-power) / factor;
        first = (low * inc).round();
        last = (high * inc).round();
        if first / inc < low {
            first += 1.;
        }
        if last / inc > high {
            last -= 1.;
        }
        increment = -inc;
    } else {
        let inc = 10f64.powf(power) * factor;
        first = (low / inc).round();
        last = (high / inc).round();
        if first * inc < low {
            first += 1.;
        }
        if last * inc > high {
            last -= 1.;
        }
        increment = inc;
    }
    if last < first && (0.5..2.).contains(&count) {
        return tick_spec(low, high, count * 2.);
    }
    (first, last, increment)
}

/// d3's `ticks(low, high, count)`.
fn ticks(low: f64, high: f64, count: f64) -> Vec<f64> {
    if !(count > 0.) {
        return Vec::new();
    }
    if low == high {
        return vec![low];
    }
    let (first, last, increment) = tick_spec(low, high, count);
    if !(last >= first) {
        return Vec::new();
    }
    (0..=(last - first) as usize)
        .map(|index| {
            let tick = first + index as f64;
            if increment < 0. { tick / -increment } else { tick * increment }
        })
        .collect()
}

/// The value ticks: d3's ticks for one per 50px of plot height, at least two.
pub(super) fn value_ticks(domain: (f64, f64), height: f32) -> Vec<f64> {
    ticks(domain.0, domain.1, (height / VALUE_TICK_SPACING_PX).floor().max(2.) as f64)
}

/// `formatChartNumber`: at most two decimals, trailing zeros dropped.
pub(in crate::data) fn chart_number(value: f64) -> String {
    if !value.is_finite() {
        return String::new();
    }
    let text = format!("{value:.2}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text == "-0" { "0".to_owned() } else { text.to_owned() }
}

/// One series ready to paint: its colour and, per sample, the band it covers in data
/// units. A line or plain area keeps `low` at the baseline; a stacked band starts where the
/// series below it ends. `None` is a gap.
pub(super) struct Band {
    pub color: Hsla,
    pub points: Vec<Option<(i64, f64, f64)>>,
    pub dashed: bool,
    pub shape: Option<ChartCurve>,
}

/// What the explorer canvas paints, all in data units until the plot box is known.
pub(super) struct Drawing {
    pub bands: Vec<Band>,
    pub samples: Vec<i64>,
    pub domain: (i64, i64),
    pub values: (f64, f64),
    pub gutters: Gutters,
    /// The fill's opacity, or `None` for lines alone.
    pub fill: Option<f32>,
    pub curve: ChartCurve,
    pub format_time: Option<Rc<dyn Fn(i64) -> SharedString>>,
}

/// The explorer: the grid at each value tick, the value labels before the plot, the time
/// labels under it and each series clipped to the plot box, as the web's LayerChart draws.
pub(super) fn explorer(a: &Appearance, drawing: Drawing) -> impl IntoElement + Styled + use<> {
    // `stroke="var(--reddb-color-muted)"`.
    let grid = a.system.tokens.measure_colors(a.scheme()).muted_surface.gpui();
    let label = a.palette().muted.gpui();
    let family = a.text_family(TextRole::Caption);
    let text_size = a.text_size(TextRole::Caption);
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            let Drawing { bands, samples, domain, values, gutters, fill: area, curve, format_time } = drawing;
            let plot = Bounds::new(
                point(bounds.left() + px(gutters.left), bounds.top() + px(gutters.top)),
                size(
                    (bounds.size.width - px(gutters.left + gutters.right)).max(px(0.)),
                    (bounds.size.height - px(gutters.top + gutters.bottom)).max(px(0.)),
                ),
            );
            let span = (domain.1 - domain.0).max(1) as f32;
            let x = |time: i64| plot.left() + plot.size.width * ((time - domain.0) as f32 / span);
            let range = (values.1 - values.0) as f32;
            let y = |value: f64| {
                let fraction = if range == 0. { 0.5 } else { (values.1 - value) as f32 / range };
                plot.top() + plot.size.height * fraction
            };
            let face = font(family.clone());
            // SVG text at `dy="0.32em"`: the baseline a third of an em below the anchor.
            let text = |content: SharedString, anchor: Pixels, centre: Pixels, end: bool, window: &mut Window| {
                let run = TextRun { len: content.len(), font: face.clone(), color: label, ..Default::default() };
                let line = window.text_system().shape_line(content, text_size, &[run], None);
                let start = if end { anchor - line.width() } else { anchor - line.width() / 2. };
                let baseline = centre + text_size * LABEL_DY_EM;
                for run in &line.runs {
                    for glyph in &run.glyphs {
                        let origin = point(start + glyph.position.x, baseline);
                        let _ = window.paint_glyph(origin, run.font_id, glyph.id, text_size, label);
                    }
                }
            };
            let value_ticks = value_ticks(values, plot.size.height.as_f32());
            for &tick in &value_ticks {
                let at = y(tick);
                window.paint_quad(gpui_kit::fill(
                    Bounds::new(point(plot.left(), at - px(0.5)), size(plot.size.width, px(1.))),
                    grid,
                ));
                text(chart_number(tick).into(), plot.left() - px(VALUE_TICK_GAP_PX), at, true, window);
            }
            let format = format_time.as_deref();
            let ticks = time_ticks(&samples, domain, plot.size.width.as_f32(), format);
            // `formatTimeTick(value, ticks.length > 1 ? ticks : samples)`.
            let context = if ticks.len() > 1 { &ticks } else { &samples };
            for &tick in &ticks {
                let content = format.map_or_else(|| time_tick(tick, context), |format| format(tick));
                text(content, x(tick), plot.bottom() + px(TIME_TICK_CENTER_PX), false, window);
            }
            window.with_content_mask(Some(ContentMask { bounds: plot }), |window| {
                for band in bands {
                    for segment in band.points.split(Option::is_none).filter(|segment| !segment.is_empty()) {
                        let upper = segment.iter().flatten().map(|&(time, _, high)| point(x(time), y(high)));
                        let lower: Vec<_> = segment.iter().flatten().map(|&(time, low, _)| point(x(time), y(low))).collect();
                        super::super::plot::paint_band(
                            window,
                            upper,
                            area.map(|opacity| (lower, opacity)),
                            band.color,
                            band.shape.unwrap_or(curve),
                            band.dashed,
                        );
                    }
                }
            });
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Scheme;
    use gpui_kit::test::TestWindowExt as _;
    use gpui_kit::{AppContext as _, Context, HeadlessAppContext, Render, WindowOptions, open_window, platform};
    use std::{cell::RefCell, sync::Arc};

    const HOUR: i64 = 3_600_000;
    const NEW_YEAR: i64 = 1_767_225_600_000;

    struct Traffic(Appearance, Rc<RefCell<Vec<Vec<SharedString>>>>);

    impl Render for Traffic {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let reports = self.1.clone();
            let points = [10., 22., 15.].iter().enumerate().map(|(hour, &value)| TimeSeriesPoint::new(NEW_YEAR + hour as i64 * HOUR, value));
            div().w(px(760.)).child(
                TimeSeries::new(&self.0, "traffic", "Traffic", [TimeSeriesDataset::new("Success", points.collect::<Vec<_>>())])
                    .variant(TimeSeriesVariant::StackedArea)
                    .on_hidden_series_change(move |hidden, _, _| reports.borrow_mut().push(hidden)),
            )
        }
    }

    /// The web's figure: an inset around a six-row explorer, its legend toggles and its
    /// readout row, with the gutters, ticks and labels the web computes.
    #[test]
    fn a_time_series_is_the_webs_explorer_legend_and_readout() {
        let samples = [NEW_YEAR, NEW_YEAR + HOUR, NEW_YEAR + 2 * HOUR];
        let labels = ["0".into(), "22".into()];
        // "00:00" is 40px of label: 26px of edge either side; "22" needs 30px before the plot.
        let gutters = gutters(&samples, time_domain(&samples), &labels, None, 12.);
        assert_eq!(gutters, Gutters { top: 14., right: 26., bottom: 28., left: 30. });
        assert_eq!(time_tick(NEW_YEAR + HOUR, &samples), "01:00");
        assert_eq!(time_sample(NEW_YEAR + 2 * HOUR), "2026-01-01 02:00:00 UTC");
        // One tick per 50px, at least two: 150px is three, 196px still three.
        assert_eq!(value_ticks(nice(0., 22.), 150.), vec![0., 10., 20.]);
        assert_eq!(value_ticks(nice(0., 22.), 196.), vec![0., 10., 20.]);

        let mut app = HeadlessAppContext::with_asset_source(
            platform::current_platform(true).text_system(),
            Arc::new(crate::Assets),
        );
        let reports = Rc::new(RefCell::new(Vec::new()));
        let (handle, a) = app.update(|cx| {
            let a = Appearance::initialize(cx, Scheme::Dark);
            let (a2, reports) = (a.clone(), reports.clone());
            let window = open_window(
                WindowOptions { show: false, focus: false, ..Default::default() },
                cx,
                move |_, cx| cx.new(|_| Traffic(a2, reports)),
            )
            .unwrap();
            (window.0, a)
        });
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            let s = a.spatial();
            let figure = window.find("traffic").bounds();
            assert_eq!(
                figure.size.height,
                s.inset_sm() * 2. + s.control_height_md() * 6. + s.control_height_sm() + s.control_height_md()
            );
            let series = (ElementId::from("traffic"), SharedString::from("series-0"));
            window.within("traffic").click(series.clone(), cx);
            window.render_frame(cx);
            window.within("traffic").click(series, cx);
            window.render_frame(cx);
        })
        .unwrap();
        let success: SharedString = "Success".into();
        assert_eq!(*reports.borrow(), vec![vec![success], vec![]]);
    }
}
