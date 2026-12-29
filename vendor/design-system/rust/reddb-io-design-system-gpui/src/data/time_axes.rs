//! The web TimeSeries' plot geometry, ported one function at a time so both renderers
//! reserve the same gutters, pick the same ticks and print the same labels:
//! `timeSeriesPadding`, `axisLabelWidth` and `valueAxisGutter` (`time-series.ts`,
//! `chart.ts`), d3's `ticks` and `nice`, and the React plot's
//! (`TimeSeriesPlot.tsx`) value ticks, grid and label placement.
use super::super::chart_paint::{paint_rect, paint_rule};
use super::super::chart_scale::{Read, chart_ticks};
use super::super::round_times::{time_axis, time_label_part};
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
/// The least room between two value labels: a caption line.
const VALUE_TICK_LINE_PX: f64 = 16.;
/// An axis label's baseline below its anchor: SVG `dy="0.32em"`.
const LABEL_DY_EM: f32 = 0.32;

/// The width the widest of `labels` takes, in px.
pub(in crate::data) fn axis_label_width(labels: &[SharedString]) -> f32 {
    let characters = labels.iter().map(|label| label.encode_utf16().count()).max().unwrap_or(0);
    (characters as f32 * AXIS_CHARACTER_EM * AXIS_TEXT_PX).ceil()
}

/// A left gutter wide enough for the value axis' widest label.
pub(in crate::data) fn value_axis_gutter(labels: &[SharedString]) -> f32 {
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
    domain: (f64, f64),
    value_labels: &[SharedString],
    format: Option<&dyn Fn(i64) -> SharedString>,
    inset: f32,
) -> Gutters {
    let ends = [domain.0, domain.1].map(|end| end.round() as i64);
    let labels: Vec<SharedString> = match format {
        Some(format) => std::iter::once(ends[0])
            .chain(samples.iter().copied())
            .chain(std::iter::once(ends[1]))
            .map(format)
            .collect(),
        None => {
            let part = time_label_part(samples, domain);
            ends.map(|value| iso(value)[part.clone()].to_owned().into()).to_vec()
        }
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
pub(super) fn time_domain(samples: &[i64]) -> (f64, f64) {
    let first = samples.first().copied().unwrap_or(0);
    let last = samples.last().copied().unwrap_or(1);
    if first == last { (first as f64 - 1., last as f64 + 1.) } else { (first as f64, last as f64) }
}

/// Half a column's width in time at the sample `index`: 0.36 of the way to the nearest one.
pub(super) fn column_half(samples: &[i64], index: usize) -> f64 {
    let before = index.checked_sub(1).map(|at| samples[index].abs_diff(samples[at]));
    let after = samples.get(index + 1).map(|next| next.abs_diff(samples[index]));
    before.into_iter().chain(after).min().unwrap_or(1) as f64 * 0.36
}

/// The time the columns cover, which reaches past the first and the last sample.
pub(super) fn column_domain(samples: &[i64]) -> Option<(f64, f64)> {
    let last = samples.len().checked_sub(1)?;
    Some((samples[0] as f64 - column_half(samples, 0), samples[last] as f64 + column_half(samples, last)))
}

/// `formatTimeSample`: the readout's exact UTC timestamp.
pub(in crate::data) fn time_sample(value: i64) -> SharedString {
    format!("{} UTC", iso(value)[..19].replace('T', " ")).into()
}

/// `Date.prototype.toISOString`: `YYYY-MM-DDTHH:MM:SS.mmmZ`.
pub(in crate::data) fn iso(value: i64) -> String {
    jiff::Timestamp::from_millisecond(value).map_or_else(
        |_| format!("{value:0>24}"),
        |time| format!("{}.{:03}Z", time.strftime("%Y-%m-%dT%H:%M:%S"), value.rem_euclid(1_000)),
    )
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
pub(super) fn ticks(low: f64, high: f64, count: f64) -> Vec<f64> {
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

/// `timeSeriesValueTicks`: round steps, one per 50px of plot height, at least two.
pub(super) fn value_ticks(domain: (f64, f64), height: f32, read: Read) -> Vec<f64> {
    let ticks = chart_ticks(domain, f64::from((height / VALUE_TICK_SPACING_PX).floor().max(2.)), Some(read));
    let gap = match ticks[..] {
        [first, second, ..] => (second - first) / (domain.1 - domain.0) * f64::from(height),
        _ => f64::INFINITY,
    };
    let every = if gap > 0. { (VALUE_TICK_LINE_PX / gap).ceil().max(1.) as usize } else { 1 };
    ticks.into_iter().step_by(every).collect()
}

/// A column's share of its sample's step.
const BAR_FILL: f64 = 0.72;

/// `timeSeriesBand`: the whole step of the sample at `cursor`, in time.
pub(in crate::data) fn column_band(samples: &[i64], cursor: i64) -> Option<(f64, f64)> {
    let half = column_half(samples, samples.binary_search(&cursor).ok()?) / BAR_FILL;
    Some((cursor as f64 - half, cursor as f64 + half))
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
    pub domain: (f64, f64),
    pub values: (f64, f64),
    pub gutters: Gutters,
    /// Whether the axes and the grid are drawn, or the marks alone.
    pub axes: bool,
    /// The fill's opacity, or `None` for lines alone.
    pub fill: Option<f32>,
    /// Columns around each sample, from the band's low to its high, in place of lines.
    pub columns: bool,
    pub curve: ChartCurve,
    pub format_time: Option<Rc<dyn Fn(i64) -> SharedString>>,
    /// Writes the value axis.
    pub read: Rc<dyn Fn(f64) -> SharedString>,
    /// The inspected sample: a line over the drawing, or the step behind its column.
    pub cursor: Option<i64>,
}

/// The explorer: the grid at each value tick, the value labels before the plot, the time
/// labels under it and each series clipped to the plot box, as the web's LayerChart draws.
pub(super) fn explorer(a: &Appearance, drawing: Drawing) -> impl IntoElement + Styled + use<> {
    // `stroke="var(--reddb-color-muted)"`.
    let grid = a.system.tokens.measure_colors(a.scheme()).muted_surface.gpui();
    let label = a.palette().muted.gpui();
    let band_ground = a.palette().state_subtle().gpui();
    let family = a.text_family(TextRole::Caption);
    let text_size = a.text_size(TextRole::Caption);
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            let Drawing { bands, samples, domain, values, gutters, axes, fill: area, columns, curve, format_time, read, cursor } = drawing;
            let cursor = cursor.filter(|time| (domain.0..=domain.1).contains(&(*time as f64)));
            let plot = Bounds::new(
                point(bounds.left() + px(gutters.left), bounds.top() + px(gutters.top)),
                size(
                    (bounds.size.width - px(gutters.left + gutters.right)).max(px(0.)),
                    (bounds.size.height - px(gutters.top + gutters.bottom)).max(px(0.)),
                ),
            );
            let span = if domain.1 > domain.0 { domain.1 - domain.0 } else { 1. };
            let at = |time: f64| plot.size.width * ((time - domain.0) / span) as f32;
            let x = |time: i64| plot.left() + at(time as f64);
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
            if let Some((from, to)) = cursor.filter(|_| columns).and_then(|time| column_band(&samples, time)) {
                let (left, right) = (at(from.max(domain.0)).as_f32(), at(to.min(domain.1)).as_f32());
                paint_rect(window, plot.origin, left, 0., right, plot.size.height.as_f32(), band_ground);
            }
            let value_ticks = if axes { value_ticks(values, plot.size.height.as_f32(), &*read) } else { Vec::new() };
            for &tick in &value_ticks {
                let at = y(tick);
                window.paint_quad(gpui_kit::fill(
                    Bounds::new(point(plot.left(), at - px(0.5)), size(plot.size.width, px(1.))),
                    grid,
                ));
                text(read(tick), plot.left() - px(VALUE_TICK_GAP_PX), at, true, window);
            }
            if axes {
                let times = time_axis(&samples, domain, plot.size.width.as_f32(), format_time.as_deref(), columns);
                for (tick, content) in times.ticks.into_iter().zip(times.labels) {
                    text(content, x(tick), plot.bottom() + px(TIME_TICK_CENTER_PX), false, window);
                }
            }
            window.with_content_mask(Some(ContentMask { bounds: plot }), |window| {
                for band in bands {
                    if columns {
                        for &(time, low, high) in band.points.iter().flatten() {
                            let half = samples.binary_search(&time).map_or(0., |index| column_half(&samples, index));
                            let (left, right) = (at(time as f64 - half).as_f32(), at(time as f64 + half).as_f32());
                            let (top, bottom) = ((y(low.max(high)) - plot.top()).as_f32(), (y(low.min(high)) - plot.top()).as_f32());
                            paint_rect(window, plot.origin, left, top, right, bottom, band.color);
                        }
                        continue;
                    }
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
                if let Some(time) = cursor.filter(|_| !columns) {
                    let position = at(time as f64).as_f32();
                    paint_rule(window, plot.origin, true, position, plot.size.height.as_f32(), [3., 3.], label);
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

    /// The web's figure: an inset around a six-row explorer and its legend toggles, with the
    /// gutters, ticks and labels the web computes. The readings are a tooltip's.
    #[test]
    fn a_time_series_is_the_webs_explorer_and_legend() {
        let samples = [NEW_YEAR, NEW_YEAR + HOUR, NEW_YEAR + 2 * HOUR];
        let labels = ["0".into(), "22".into()];
        // "00:00" is 40px of label: 26px of edge either side; "22" needs 30px before the plot.
        let gutters = gutters(&samples, time_domain(&samples), &labels, None, 12.);
        assert_eq!(gutters, Gutters { top: 14., right: 26., bottom: 28., left: 30. });
        assert_eq!(time_sample(NEW_YEAR + 2 * HOUR), "2026-01-01 02:00:00 UTC");
        // One tick per 50px, at least two: 150px is three, 196px still three.
        let read = |value: f64| -> SharedString { chart_number(value).into() };
        assert_eq!(value_ticks((0., 25.), 150., &read), [0., 10., 20.]);
        assert_eq!(value_ticks((0., 25.), 220., &read), [0., 5., 10., 15., 20., 25.]);
        // Labels in a short plot stay a line of text apart.
        assert_eq!(value_ticks((10., 60.), 30., &read), [20., 60.]);
        assert_eq!(value_ticks((10., 60.), 60., &read), [20., 40., 60.]);
        // The inspected column's ground is its whole step.
        assert_eq!(column_band(&[0, 10], 10), Some((5., 15.)));
        assert_eq!(column_band(&[0, 10], 4), None);
        // Columns take 0.72 of the way to the nearest sample, and the time axis holds them.
        assert_eq!(column_domain(&[0, 100, 400]), Some((-36., 508.)));
        assert_eq!(column_domain(&[5]), Some((4.64, 5.36)));
        assert_eq!(column_domain(&[]), None);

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
                s.inset_sm() * 2. + s.control_height_md() * 6. + s.control_height_sm()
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
