//! EventSeriesExplorer: the web's `event-series-explorer.ts`: when events arrived, how many
//! and with what value, down to the events of one stretch of time.
use super::explorer::Frame;
use super::charts::time_axes::iso;
use super::{ChartCurve, DataColumn, TimeSeries, TimeSeriesDataset, TimeSeriesPoint, TimeSeriesVariant};
use crate::base::{Button, FieldSize, Select, SelectOption, field_text, spec_sizes::field_step};
use crate::specs::time_series as chart_spec;
use crate::{Appearance, SeriesRole, TextRole};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    App, Context, ElementId, FontWeight, IntoElement, ParentElement as _, Pixels, RenderOnce, SharedString, Styled as _,
    Subscription, TextRun, Window, div, font, px,
};
use serde_json::Value;
use std::rc::Rc;

/// One event: when it happened, its value, and the record it came from.
#[derive(Clone, Debug, PartialEq)]
pub struct EventPoint {
    time: i64,
    value: f64,
    raw: Value,
}

impl EventPoint {
    /// An event at `time`, in milliseconds since 1970. `raw` is its record: `metric`, `tags`
    /// and `event`, `action`, `message` or `payload` are read out in the table.
    pub fn new(time: i64, value: f64, raw: Value) -> Self {
        Self { time, value, raw }
    }

    /// What the record says, on one line.
    fn log(&self) -> String {
        let text = |value: &Value| match value {
            Value::String(text) => text.clone(),
            value => value.to_string(),
        };
        let tags = self.raw.get("tags").and_then(Value::as_object).map(|tags| {
            tags.iter().map(|(name, value)| format!("{name}={}", text(value))).collect::<Vec<_>>().join(" ")
        });
        let said = ["event", "action", "message", "payload"]
            .into_iter()
            .find_map(|name| self.raw.get(name).filter(|value| !value.is_null()))
            .map(text);
        let parts = [self.raw.get("metric").map(text), tags, said];
        parts.into_iter().flatten().filter(|part| !part.is_empty()).collect::<Vec<_>>().join(" · ")
    }
}

/// A named series of events.
#[derive(Clone, Debug, PartialEq)]
pub struct EventSeries {
    id: SharedString,
    label: SharedString,
    points: Vec<EventPoint>,
}

impl EventSeries {
    pub fn new(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        points: impl IntoIterator<Item = EventPoint>,
    ) -> Self {
        Self { id: id.into(), label: label.into(), points: points.into_iter().collect() }
    }
}

const STRETCHES: [i64; 6] = [1_000, 10_000, 60_000, 300_000, 600_000, 3_600_000];

/// `bucketLabel`: a stretch of time in its own unit.
fn stretch(ms: i64) -> String {
    let (unit, name) = match ms {
        _ if ms < 60_000 => (1_000., "s"),
        _ if ms < 3_600_000 => (60_000., "min"),
        _ => (3_600_000., "hr"),
    };
    format!("{}{name}", ms as f64 / unit)
}

fn stamp(time: i64) -> String {
    iso(time).replace('T', " ").chars().take(19).collect()
}

/// The events that can be drawn, from the first to the last.
fn ordered(series: &EventSeries) -> Vec<&EventPoint> {
    let mut points: Vec<_> = series
        .points
        .iter()
        .filter(|point| point.time.unsigned_abs() <= 8_640_000_000_000_000 && point.value.is_finite())
        .collect();
    points.sort_by_key(|point| point.time);
    points
}

/// The stretch to count by: `wanted`, or as many times it as keep the count under 2,048.
fn interval(points: &[&EventPoint], wanted: i64) -> i64 {
    let length = points.last().map_or(0, |last| last.time - points[0].time);
    let times = (length as f64 / wanted as f64 / 2047.).ceil() as i64;
    wanted.max(times * wanted)
}

#[derive(Clone, Debug, PartialEq)]
struct Bucket {
    time: i64,
    count: usize,
    sum: f64,
}

/// Every stretch from the first event to the last. One without events counts none.
fn buckets(points: &[&EventPoint], ms: i64) -> Vec<Bucket> {
    let (Some(first), Some(last)) = (points.first(), points.last()) else { return Vec::new() };
    let start = first.time.div_euclid(ms);
    let mut found: Vec<_> =
        (start..=last.time.div_euclid(ms)).map(|at| Bucket { time: at * ms, count: 0, sum: 0. }).collect();
    for point in points {
        let bucket = &mut found[(point.time.div_euclid(ms) - start) as usize];
        bucket.count += 1;
        bucket.sum += point.value;
    }
    found
}

/// What the person chose, and the controls they chose it with.
struct Choices {
    metric: Select,
    stretch: Select,
    bucket: Select,
    /// What the metric and the bucket controls offer now.
    metrics: Vec<(SharedString, SharedString)>,
    buckets: Vec<Bucket>,
    chosen: Option<SharedString>,
    wanted: i64,
    selected: Option<i64>,
    values: bool,
    _heard: [Subscription; 3],
}

const EVERY: &str = "every";

impl Choices {
    fn new(a: &Appearance, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let stretches = STRETCHES.map(|ms| SelectOption::new(ms.to_string(), stretch(ms)));
        let metric = Select::new(a, [], window, cx);
        let stretch = Select::new(a, stretches, window, cx);
        let bucket = Select::new(a, [], window, cx);
        stretch.selection().set_value(Some("60000"), window, cx);
        let heard = [
            metric.selection().on_change(window, cx, |this, value, _, cx| {
                this.chosen = value.cloned();
                this.selected = None;
                cx.notify();
            }),
            stretch.selection().on_change(window, cx, |this, value, _, cx| {
                this.wanted = value.and_then(|value| value.parse().ok()).unwrap_or(60_000);
                this.selected = None;
                cx.notify();
            }),
            bucket.selection().on_change(window, cx, |this, value, _, cx| {
                this.selected = value.and_then(|value| value.parse().ok());
                cx.notify();
            }),
        ];
        Self {
            metric,
            stretch,
            bucket,
            metrics: Vec::new(),
            buckets: Vec::new(),
            chosen: None,
            wanted: 60_000,
            selected: None,
            values: false,
            _heard: heard,
        }
    }

    /// Offers the series and the stretches there are now.
    fn offer(&mut self, series: &[EventSeries], current: &SharedString, buckets: &[Bucket], window: &mut Window, cx: &mut App) {
        let metrics = || series.iter().map(|series| (series.id.clone(), series.label.clone()));
        if !metrics().eq(self.metrics.iter().cloned()) {
            self.metrics = metrics().collect();
            self.metric.selection().set_options(metrics().map(|(id, label)| SelectOption::new(id, label)), window, cx);
        }
        if self.metric.selection().value(cx) != Some(current) {
            self.metric.selection().set_value(Some(current), window, cx);
        }
        if self.buckets != buckets || self.bucket.selection().value(cx).is_none() {
            self.buckets = buckets.to_vec();
            let every = std::iter::once(SelectOption::new(EVERY, "All events"));
            let each = buckets.iter().map(|bucket| SelectOption::new(bucket.time.to_string(), bucket.name()));
            self.bucket.selection().set_options(every.chain(each), window, cx);
        }
        let now = self.selected.map_or(SharedString::from(EVERY), |time| time.to_string().into());
        if self.bucket.selection().value(cx) != Some(&now) {
            self.bucket.selection().set_value(Some(&now), window, cx);
        }
    }
}

impl Bucket {
    fn name(&self) -> String {
        format!("{} · {} writes · sum {}", stamp(self.time), self.count, self.sum)
    }
}

/// Events over time: how many arrived in each stretch, or their values, and the records.
#[derive(IntoElement)]
pub struct EventSeriesExplorer {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    series: Rc<[EventSeries]>,
    context: Option<SharedString>,
    empty_label: SharedString,
    size: FieldSize,
}

impl EventSeriesExplorer {
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        series: impl Into<Rc<[EventSeries]>>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            series: series.into(),
            context: None,
            empty_label: "No time series to inspect.".into(),
            size: FieldSize::default(),
        }
    }

    /// The bars, the chart, the records and every control inside, together, relative to Density.
    /// Defaults to `Md`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    /// Where the events come from, beside their count.
    pub fn context(mut self, context: impl Into<SharedString>) -> Self {
        self.context = Some(context.into());
        self
    }

    /// What to say when there is no series.
    pub fn empty_label(mut self, label: impl Into<SharedString>) -> Self {
        self.empty_label = label.into();
        self
    }
}

/// As wide as the browser draws a native select: its longest option, its insets and its caret.
fn select_width<'a>(a: &Appearance, options: impl Iterator<Item = &'a str>, window: &Window) -> Pixels {
    // The trigger sets its value in medium, a little wider than the browser's.
    let mut face = font(a.text_family(TextRole::Label));
    face.weight = FontWeight::MEDIUM;
    let caret = a.label_glyph();
    let size = a.control_size();
    let letters = field_text(a, size.into()).unwrap_or_else(|| a.text_size(TextRole::Label));
    let longest = options.fold(px(0.), |most: Pixels, text| {
        let run = TextRun { len: text.len(), font: face.clone(), ..Default::default() };
        let line = SharedString::from(text.to_owned());
        most.max(window.text_system().shape_line(line, letters, &[run], None).width)
    });
    longest.ceil() + a.inset_for(Some(size)) * 2. + px(caret.gap.max(4.) + caret.size + 2.)
}

impl RenderOnce for EventSeriesExplorer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let appearance = self.appearance.for_app(cx);
        let frame = Frame::new(&appearance, self.size);
        let a = &frame.a;
        let id = self.id;
        let view = frame.root(id.clone(), self.label.clone());
        let choices = window.use_keyed_state((id.clone(), "choices"), cx, |window, cx| Choices::new(a, window, cx));
        let (chosen, wanted, values) = {
            let choices = choices.read(cx);
            (choices.chosen.clone(), choices.wanted, choices.values)
        };
        let current = self.series.iter().find(|series| Some(&series.id) == chosen.as_ref()).or(self.series.first());
        let Some(current) = current else {
            return view.child(frame.message(self.empty_label));
        };
        let points = ordered(current);
        let ms = interval(&points, wanted);
        let counts = buckets(&points, ms);
        choices.update(cx, |choices, cx| {
            choices.selected = choices.selected.filter(|time| counts.iter().any(|bucket| bucket.time == *time));
            choices.offer(&self.series, &current.id, &counts, window, cx);
        });
        let selected = choices.read(cx).selected;
        let shown: Vec<_> = points
            .iter()
            .filter(|point| selected.is_none_or(|start| (start..start + ms).contains(&point.time)))
            .collect();

        let read = |values: bool| {
            let choices = choices.clone();
            move |_: &mut Window, cx: &mut App| {
                choices.update(cx, |choices, cx| {
                    choices.values = values;
                    cx.notify();
                })
            }
        };
        let pick = {
            let choices = choices.clone();
            move |time: Option<i64>, cx: &mut App| {
                choices.update(cx, |choices, cx| {
                    choices.selected = time;
                    cx.notify();
                })
            }
        };
        let field = |select: &Select, label: &'static str, options: &mut dyn Iterator<Item = &str>| {
            let control = select.render(a, (id.clone(), label), label).inline(true);
            frame.labelled(label, select_width(a, options, window), control)
        };
        let names: Vec<_> = STRETCHES.iter().map(|ms| stretch(*ms)).collect();
        let held = choices.read(cx);
        let fields = [
            Some(field(&held.metric, "Metric", &mut self.series.iter().map(|series| series.label.as_ref()))),
            (!values).then(|| field(&held.stretch, "Bucket", &mut names.iter().map(String::as_str))),
            Some({
                let names: Vec<_> = std::iter::once("All events".into()).chain(counts.iter().map(Bucket::name)).collect();
                field(&held.bucket, "Inspect bucket", &mut names.iter().map(String::as_str))
            }),
        ];
        let bar = frame
            .toolbar()
            .child(frame.command((id.clone(), "rate"), format!("Writes/{}", stretch(ms)), Some(!values), read(false)))
            .child(frame.command((id.clone(), "line"), "Value", Some(values), read(true)))
            .children(fields.into_iter().flatten())
            .when(selected.is_some(), |bar| {
                let pick = pick.clone();
                bar.child(Button::new(a, (id.clone(), "clear"), "Clear bucket").on_click(move |_, _, cx| pick(None, cx)))
            });

        let (name, plot): (_, Vec<_>) = if values {
            (current.label.clone(), points.iter().map(|point| TimeSeriesPoint::new(point.time, point.value)).collect())
        } else {
            let plot = counts.iter().map(|bucket| TimeSeriesPoint::new(bucket.time, bucket.count as f64));
            ("writes per bucket".into(), plot.collect())
        };
        let name = SharedString::from(format!("{}: {name}", self.label));
        let data = [TimeSeriesDataset::new(name.clone(), plot).series(SeriesRole::One)];
        let chart = TimeSeries::new(&appearance, (id.clone(), "chart"), name, data)
            .size(field_step!(chart_spec, self.size))
            .curve(ChartCurve::Linear)
            .variant(if values { TimeSeriesVariant::Line } else { TimeSeriesVariant::Bar })
            .interactive(true)
            .when(!values, |chart| chart.on_select(move |time, _, cx| pick(Some(time), cx)));

        let mut said = format!("{} inserts", shown.len());
        if let Some(context) = &self.context {
            said = format!("{said} · {context}");
        }
        if let Some(time) = selected {
            said = format!("{said} · bucket {}", stamp(time));
        }
        let rows = shown.iter().map(|point| vec![stamp(point.time).into(), point.value.to_string().into(), point.log().into()]);
        let columns = || vec![DataColumn::new("time"), DataColumn::new("value").numeric(), DataColumn::new("log")];
        let records =
            frame.table(&id, format!("{} events", self.label).into(), columns, rows.collect(), Some(80), window, cx);
        view.child(bar)
            .child(div().flex_none().w_full().child(chart))
            .child(frame.message(said).flex_none())
            .child(records.min_h_0())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn series(times: &[i64]) -> EventSeries {
        EventSeries::new("a", "A", times.iter().map(|time| EventPoint::new(*time, 2., Value::Null)))
    }

    #[test]
    fn events_are_counted_by_stretch_with_the_empty_ones_between() {
        let series = series(&[125_000, 0, 30_000]);
        let points = ordered(&series);
        assert_eq!(interval(&points, 60_000), 60_000);
        let counts: Vec<_> = buckets(&points, 60_000).iter().map(|bucket| (bucket.time, bucket.count, bucket.sum)).collect();
        assert_eq!(counts, [(0, 2, 4.), (60_000, 0, 0.), (120_000, 1, 2.)]);
        // A second a stretch over a day would be 86,400 of them.
        let day = self::series(&[0, 86_400_000]);
        let day = ordered(&day);
        assert_eq!(interval(&day, 1_000), 43_000);
        assert!(buckets(&day, 43_000).len() <= 2_048);
        assert!(buckets(&[], 1_000).is_empty());
        assert_eq!(STRETCHES.map(stretch), ["1s", "10s", "1min", "5min", "10min", "1hr"]);
    }

    #[test]
    fn a_record_reads_on_one_line() {
        let log = |raw| EventPoint::new(0, 1., raw).log();
        assert_eq!(log(json!({"metric": "latency", "tags": {"region": "br", "shard": 2}})), "latency · region=br shard=2");
        assert_eq!(log(json!({"event": {"kind": "retry"}, "message": "Slow"})), r#"{"kind":"retry"}"#);
        assert_eq!(log(json!({"event": null, "message": "Slow"})), "Slow");
        assert_eq!(log(Value::Null), "");
        assert_eq!(stamp(1_767_225_725_000), "2026-01-01 00:02:05");
    }
}
