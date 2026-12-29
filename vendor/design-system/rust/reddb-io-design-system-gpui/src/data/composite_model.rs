//! `core/composite-chart.ts` and `core/composite-geometry.ts`: a mixed chart's series,
//! scales, gutters, ticks and marks, with no drawing. The numbers are the web's, so the
//! two renderers place the same marks.
use super::chart_scale::{chart_ticks, nice_domain};
use super::composite_squares::{self as squares, SquareColumn, Squares};
use super::round_times::{round_time_axis, time_label_part};
use crate::Color;
use gpui_kit::SharedString;
use std::collections::HashMap;
use std::rc::Rc;

/// Formats a value for ticks and readings.
pub(super) type FormatValue = Rc<dyn Fn(f64) -> SharedString>;
/// Formats a sample coordinate for ticks and readings.
pub(super) type FormatX = Rc<dyn Fn(&CompositeX) -> SharedString>;

/// A shared observation coordinate. Categories cannot be mixed with numbers or times.
#[derive(Clone, Debug, PartialEq)]
pub enum CompositeX {
    /// A category, in the order the series first name it.
    Category(SharedString),
    /// A numeric coordinate.
    Number(f64),
    /// Milliseconds since the Unix epoch, read in UTC.
    Time(i64),
}

impl CompositeX {
    /// `formatCompositeSample`: the exact reading, in UTC for a time.
    fn sample(&self) -> SharedString {
        match self {
            Self::Category(name) => name.clone(),
            Self::Number(value) => value.to_string().into(),
            Self::Time(time) => {
                let stamp = super::charts::time_axes::iso(*time).replace('T', " ");
                match stamp.strip_suffix(".000Z") {
                    Some(seconds) => format!("{seconds} UTC").into(),
                    None => stamp.into(),
                }
            }
        }
    }

    /// `formatCompositeTick`: a time's month, day, hour and minute.
    fn tick(&self) -> SharedString {
        match self {
            Self::Time(time) => super::charts::time_axes::iso(*time)[5..16].replace('T', " ").into(),
            other => other.sample(),
        }
    }
}

impl From<&'static str> for CompositeX {
    fn from(name: &'static str) -> Self {
        Self::Category(name.into())
    }
}

impl From<String> for CompositeX {
    fn from(name: String) -> Self {
        Self::Category(name.into())
    }
}

impl From<SharedString> for CompositeX {
    fn from(name: SharedString) -> Self {
        Self::Category(name)
    }
}

impl From<f64> for CompositeX {
    fn from(value: f64) -> Self {
        Self::Number(value)
    }
}

impl From<i32> for CompositeX {
    fn from(value: i32) -> Self {
        Self::Number(value.into())
    }
}

/// How a layer is drawn.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum LayerKind {
    Line,
    Area,
    Column,
    Candlestick,
    /// Counts, one square for each unit.
    Squares,
}

/// Which value scale a layer or a reference reads.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub(super) enum Side {
    #[default]
    Primary,
    Secondary,
    /// The counts of the squares, which stretch no axis.
    Count,
}

/// A line's dashes.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum CompositeDash {
    #[default]
    Solid,
    Dashed,
    Dotted,
}

impl CompositeDash {
    /// `compositeDash`: the stroke's on and off lengths.
    pub(super) fn array(self) -> Option<[f32; 2]> {
        match self {
            Self::Solid => None,
            Self::Dashed => Some([6., 3.]),
            Self::Dotted => Some([2., 3.]),
        }
    }
}

/// Columns side by side, or signed stacks on each value scale.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum CompositeColumnMode {
    #[default]
    Grouped,
    Stacked,
}

/// Open, high, low and close.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Candle {
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
}

impl Candle {
    fn valid(self) -> bool {
        [self.open, self.high, self.low, self.close].into_iter().all(f64::is_finite)
            && self.low <= self.open.min(self.close)
            && self.high >= self.open.max(self.close)
    }
}

/// One observation as the caller gave it.
#[derive(Clone, Debug)]
pub(super) struct Observation {
    pub x: CompositeX,
    pub value: Option<f64>,
    pub candle: Option<Candle>,
    pub paint: Option<Color>,
}

/// One series as the caller gave it, with its colour already chosen.
#[derive(Clone, Debug)]
pub(super) struct Source {
    pub id: SharedString,
    pub label: SharedString,
    pub kind: LayerKind,
    pub side: Side,
    pub paint: Color,
    pub order: Option<i32>,
    pub data: Vec<Observation>,
    pub gradient: bool,
    pub keep_duplicates: bool,
    pub dash: CompositeDash,
    /// Squares stand in a lane below the other layers, not behind them.
    pub lane: bool,
}

/// What a value scale takes from the caller.
#[derive(Clone, Default)]
pub(super) struct Scale {
    pub label: Option<SharedString>,
    pub format: Option<FormatValue>,
    pub domain: Option<(f64, f64)>,
}

impl Scale {
    pub fn read(&self, value: f64) -> SharedString {
        match &self.format {
            Some(format) => format(value),
            None => super::plot::format_chart_number(value).into(),
        }
    }

    fn named(&self) -> bool {
        self.label.as_ref().is_some_and(|label| !label.trim().is_empty())
    }
}

/// Where a reference sits: a level on a value scale, or a sample coordinate.
#[derive(Clone, Debug)]
pub(super) enum ReferenceAt {
    Value(f64, Side),
    Sample(CompositeX),
}

#[derive(Clone, Debug)]
pub(super) struct ReferenceSource {
    pub id: SharedString,
    pub label: SharedString,
    pub paint: Color,
    pub show_label: bool,
    pub at: ReferenceAt,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Options {
    pub horizontal: bool,
    pub minimal: bool,
    pub columns: CompositeColumnMode,
    pub bar_padding: f32,
    pub data_labels: bool,
    pub totals: bool,
}

#[derive(Clone, Debug)]
pub(super) struct Mark {
    pub x: f64,
    pub value: Option<f64>,
    pub candle: Option<Candle>,
    pub paint: Option<Color>,
}

#[derive(Clone, Debug)]
pub(super) struct Layer {
    pub id: SharedString,
    pub label: SharedString,
    pub kind: LayerKind,
    pub side: Side,
    pub paint: Color,
    pub gradient: bool,
    pub dash: CompositeDash,
    pub lane: bool,
    /// In coordinate order.
    pub points: Vec<Mark>,
}

impl Layer {
    /// The last observation at a coordinate.
    fn at(&self, key: f64) -> Option<&Mark> {
        let end = self.points.partition_point(|point| point.x <= key);
        self.points[..end].last().filter(|point| point.x == key)
    }
}

#[derive(Clone, Debug)]
pub(super) struct Reference {
    pub label: SharedString,
    pub paint: Color,
    pub show_label: bool,
    pub sample: bool,
    pub side: Side,
    pub value: f64,
}

#[derive(Clone)]
pub(super) struct Model {
    pub options: Options,
    pub layers: Vec<Layer>,
    /// Every coordinate in view, in order.
    pub samples: Vec<(f64, CompositeX)>,
    pub sample_domain: (f64, f64),
    pub primary: Scale,
    pub secondary: Scale,
    /// How the counts of the squares read.
    pub counts: Scale,
    pub primary_domain: (f64, f64),
    pub secondary_domain: (f64, f64),
    pub interval: f64,
    pub references: Vec<Reference>,
    pub format_x: Option<FormatX>,
}

/// `valueDomain`: the declared bounds, or the readings', with zero under a column or an area.
fn value_domain(
    layers: &[Layer],
    stacks: &[f64],
    side: Side,
    scale: &Scale,
) -> Result<(f64, f64), &'static str> {
    let on_side = || layers.iter().filter(move |layer| layer.side == side);
    let baseline = on_side().any(|layer| matches!(layer.kind, LayerKind::Column | LayerKind::Area));
    if let Some((low, high)) = scale.domain {
        if !increasing(low, high) {
            return Err("A value scale's domain must be finite and increasing.");
        }
        if baseline && (low > 0. || high < 0.) {
            return Err("A value scale with columns or areas must include zero.");
        }
        return Ok((low, high));
    }
    let (mut low, mut high) = if baseline { (0., 0.) } else { (f64::INFINITY, f64::NEG_INFINITY) };
    for point in on_side().flat_map(|layer| &layer.points) {
        let Some(value) = point.value else { continue };
        low = low.min(point.candle.map_or(value, |candle| candle.low));
        high = high.max(point.candle.map_or(value, |candle| candle.high));
    }
    for &value in stacks {
        low = low.min(value);
        high = high.max(value);
    }
    if !low.is_finite() {
        return Ok((0., 1.));
    }
    if low == high {
        let delta = (low.abs() * 0.05).max(1.);
        return Ok(if baseline && low == 0. { (0., delta) } else { (low - delta, high + delta) });
    }
    // Open to a round step, so the drawing closes on a gridline and a value at the top has room.
    Ok(nice_domain(low, high, Some(&|value| scale.read(value))))
}

fn increasing(low: f64, high: f64) -> bool {
    low.is_finite() && high.is_finite() && high > low && (high - low).is_finite()
}

/// What `resolve` reads, as the chart's builders collected it.
pub(super) struct Input {
    pub sources: Vec<Source>,
    pub primary: Scale,
    pub secondary: Scale,
    pub counts: Scale,
    pub references: Vec<ReferenceSource>,
    pub time_range: Option<(f64, f64)>,
    pub options: Options,
    pub format_x: Option<FormatX>,
}

/// `resolveCompositeChart`: the identities and scales checked, and every coordinate put on
/// one axis. The web throws where this returns the reason, which the chart shows.
pub(super) fn resolve(input: Input) -> Result<Model, &'static str> {
    let Input { sources, primary, secondary, counts, references, time_range, options, format_x } = input;
    if !(0. ..1.).contains(&options.bar_padding) {
        return Err("The bar padding must be at least 0 and less than 1.");
    }
    if time_range.is_some_and(|(low, high)| !increasing(low, high)) {
        return Err("The time range must be finite and increasing.");
    }
    let coordinates = || sources.iter().flat_map(|source| source.data.iter().map(|point| &point.x));
    let categorical = coordinates().any(|x| matches!(x, CompositeX::Category(_)));
    if categorical && coordinates().any(|x| !matches!(x, CompositeX::Category(_))) {
        return Err("Categories cannot be mixed with numbers or times.");
    }
    if categorical && time_range.is_some() {
        return Err("A time range needs numbers or times, not categories.");
    }
    let mut categories = HashMap::<SharedString, usize>::new();
    for x in coordinates() {
        if let CompositeX::Category(name) = x {
            let next = categories.len();
            categories.entry(name.clone()).or_insert(next);
        }
    }
    let coordinate = |x: &CompositeX| match x {
        CompositeX::Category(name) => categories.get(name).map(|&index| index as f64),
        CompositeX::Number(value) => (!categorical && value.is_finite()).then_some(*value),
        CompositeX::Time(time) => (!categorical).then_some(*time as f64),
    };

    let mut original: Vec<(f64, CompositeX)> = Vec::new();
    let mut layers: Vec<(i64, Layer)> = Vec::new();
    for (index, source) in sources.iter().enumerate() {
        if source.id.trim().is_empty() || sources[..index].iter().any(|other| other.id == source.id) {
            return Err("Every series needs its own id.");
        }
        if source.side == Side::Secondary && !secondary.named() {
            return Err("A series on the secondary scale needs a named secondary axis.");
        }
        if source.kind == LayerKind::Candlestick && options.horizontal {
            return Err("Candles need the vertical orientation.");
        }
        if source.kind == LayerKind::Squares {
            if options.horizontal {
                return Err("Squares need the vertical orientation.");
            }
            if sources[..index].iter().any(|other| other.kind == LayerKind::Squares) {
                return Err("A chart takes one layer of squares.");
            }
        }
        if source.keep_duplicates && source.kind == LayerKind::Column {
            return Err("Only lines and areas keep several readings at one coordinate.");
        }
        let mut points: Vec<Mark> = Vec::with_capacity(source.data.len());
        for point in &source.data {
            let Some(x) = coordinate(&point.x) else { continue };
            original.push((x, point.x.clone()));
            let candle = point.candle.filter(|candle| candle.valid());
            let value = if source.kind == LayerKind::Candlestick {
                candle.map(|candle| candle.close)
            } else {
                // Squares count whole units.
                let counts = |value: &f64| {
                    source.kind != LayerKind::Squares || value.fract() == 0. && (0. ..=MOST_COUNT).contains(value)
                };
                point.value.filter(|value| value.is_finite()).filter(counts)
            };
            points.push(Mark { x, value, candle, paint: point.paint });
        }
        points.sort_by(|a, b| a.x.total_cmp(&b.x));
        if !source.keep_duplicates {
            // The last reading at a coordinate wins; the sort kept their input order.
            let mut kept: Vec<Mark> = Vec::with_capacity(points.len());
            for point in points {
                match kept.last_mut() {
                    Some(last) if last.x == point.x => *last = point,
                    _ => kept.push(point),
                }
            }
            points = kept;
        }
        layers.push((
            // Every other layer is drawn over the squares.
            if source.kind == LayerKind::Squares { i64::MIN } else { source.order.map_or(index as i64, i64::from) },
            Layer {
                id: source.id.clone(),
                label: source.label.clone(),
                kind: source.kind,
                side: source.side,
                paint: source.paint,
                gradient: source.gradient,
                dash: source.dash,
                lane: source.lane,
                points,
            },
        ));
    }
    layers.sort_by_key(|(order, _)| *order);
    let layers: Vec<Layer> = layers.into_iter().map(|(_, layer)| layer).collect();

    original.sort_by(|a, b| a.0.total_cmp(&b.0));
    original.dedup_by(|a, b| a.0 == b.0);
    let samples: Vec<_> = original
        .into_iter()
        .filter(|(key, _)| time_range.is_none_or(|(low, high)| (low..=high).contains(key)))
        .collect();
    let interval = samples.windows(2).map(|pair| pair[1].0 - pair[0].0).fold(f64::INFINITY, f64::min);
    let interval = if interval.is_finite() {
        interval
    } else if matches!(samples.first(), Some((_, CompositeX::Time(_)))) {
        60_000.
    } else {
        1.
    };
    let sample_domain = time_range.unwrap_or_else(|| match (samples.first(), samples.last()) {
        (Some(first), Some(last)) => (first.0 - interval / 2., last.0 + interval / 2.),
        _ => (0., 1.),
    });

    let mut resolved = Vec::new();
    for (index, reference) in references.iter().enumerate() {
        if reference.id.trim().is_empty() || references[..index].iter().any(|other| other.id == reference.id) {
            return Err("Every reference needs its own id.");
        }
        let (value, side, sample) = match &reference.at {
            ReferenceAt::Value(value, side) => (value.is_finite().then_some(*value), *side, false),
            ReferenceAt::Sample(x) => (coordinate(x), Side::Primary, true),
        };
        if side == Side::Secondary && !secondary.named() {
            return Err("A reference on the secondary scale needs a named secondary axis.");
        }
        if let Some(value) = value {
            resolved.push(Reference {
                label: reference.label.clone(),
                paint: reference.paint,
                show_label: reference.show_label,
                sample,
                side,
                value,
            });
        }
    }

    let stacks = |side: Side| -> Vec<f64> {
        if options.columns != CompositeColumnMode::Stacked {
            return Vec::new();
        }
        let mut sums = HashMap::<u64, (f64, f64)>::new();
        let columns = layers.iter().filter(|layer| layer.kind == LayerKind::Column && layer.side == side);
        for point in columns.flat_map(|layer| &layer.points) {
            let Some(value) = point.value else { continue };
            let sum = sums.entry(point.x.to_bits()).or_default();
            if value >= 0. { sum.1 += value } else { sum.0 += value }
        }
        sums.into_values().flat_map(|(below, above)| [below, above]).collect()
    };
    let primary_domain = value_domain(&layers, &stacks(Side::Primary), Side::Primary, &primary)?;
    let secondary_domain = value_domain(&layers, &stacks(Side::Secondary), Side::Secondary, &secondary)?;
    Ok(Model {
        options,
        layers,
        samples,
        sample_domain,
        primary,
        secondary,
        counts,
        primary_domain,
        secondary_domain,
        interval,
        references: resolved,
        format_x,
    })
}

impl Model {
    pub fn scale(&self, side: Side) -> &Scale {
        match side {
            Side::Primary => &self.primary,
            Side::Secondary => &self.secondary,
            Side::Count => &self.counts,
        }
    }

    fn domain(&self, side: Side) -> (f64, f64) {
        if side == Side::Primary { self.primary_domain } else { self.secondary_domain }
    }

    /// `chartTimeIndex`: the sample nearest a cursor, or the latest without one.
    pub fn index(&self, active: Option<f64>) -> usize {
        match active.filter(|active| active.is_finite()) {
            None => self.samples.len().saturating_sub(1),
            Some(active) => self.nearest(active),
        }
    }

    /// `compositeNearest`: ties go to the earlier sample.
    fn nearest(&self, value: f64) -> usize {
        let last = self.samples.len().saturating_sub(1);
        let after = self.samples.partition_point(|sample| sample.0 < value).min(last);
        if after > 0 && (self.samples[after - 1].0 - value).abs() <= (self.samples[after].0 - value).abs() {
            after - 1
        } else {
            after
        }
    }

    pub fn sample_label(&self, index: usize) -> SharedString {
        match (self.samples.get(index), &self.format_x) {
            (None, _) => "No samples".into(),
            (Some((_, x)), Some(format)) => format(x),
            (Some((_, x)), None) => x.sample(),
        }
    }

    /// Every sample's time, when the shared coordinate is a date.
    fn times(&self) -> Option<Vec<i64>> {
        let times: Option<Vec<i64>> =
            self.samples.iter().map(|(_, x)| if let CompositeX::Time(time) = x { Some(*time) } else { None }).collect();
        times.filter(|times| !times.is_empty())
    }

    fn tick_label(&self, x: &CompositeX) -> SharedString {
        match &self.format_x {
            Some(format) => format(x),
            None => x.tick(),
        }
    }

    /// `compositeReading`: a candle keeps all four values.
    pub fn reading(&self, layer: &Layer, index: usize) -> SharedString {
        let scale = self.scale(layer.side);
        let point = self.samples.get(index).and_then(|(key, _)| layer.at(*key));
        match point.map(|point| (point.value, point.candle)) {
            Some((Some(_), Some(candle))) => {
                candle_parts(&candle, scale).map(|(name, value)| format!("{name} {value}")).join(", ").into()
            }
            Some((Some(value), None)) => scale.read(value),
            _ => "No sample".into(),
        }
    }
}

/// A candle's four values, named, as the readout and the tooltip write them.
fn candle_parts(candle: &Candle, scale: &Scale) -> [(&'static str, SharedString); 4] {
    [("Open", candle.open), ("High", candle.high), ("Low", candle.low), ("Close", candle.close)]
        .map(|(name, value)| (name, scale.read(value)))
}

/// One line of the inspected sample's tooltip.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct TooltipLine {
    pub label: SharedString,
    pub value: SharedString,
    pub paint: Option<Color>,
}

/// Where the inspected sample stands: a band as wide as its column, or a line.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Cursor {
    Band { x: f32, y: f32, width: f32, height: f32 },
    Line(f32),
}

impl Model {
    /// `compositeTooltip`: each series' reading beside the paint of its own mark. A candle
    /// takes a line for each of its values.
    pub fn tooltip(&self, hidden: &[SharedString], index: usize) -> Vec<TooltipLine> {
        let mut lines = Vec::new();
        for layer in self.layers.iter().filter(|layer| !hidden.contains(&layer.id)) {
            let point = self.samples.get(index).and_then(|(key, _)| layer.at(*key));
            let paint = Some(point.and_then(|point| point.paint).unwrap_or(layer.paint));
            let label = layer.label.clone();
            let Some(candle) = point.and_then(|point| point.candle) else {
                lines.push(TooltipLine { label, value: self.reading(layer, index), paint });
                continue;
            };
            if self.layers.len() > 1 {
                lines.push(TooltipLine { label, value: SharedString::default(), paint });
            }
            let parts = candle_parts(&candle, self.scale(layer.side));
            lines.extend(parts.map(|(name, value)| TooltipLine { label: name.into(), value, paint: None }));
        }
        lines
    }

    /// The web's `cursor`: a band behind columns, a line over anything else.
    pub fn cursor(&self, layout: &Layout, hidden: &[SharedString], key: f64) -> Cursor {
        let shows = |kind| self.layers.iter().any(|layer| layer.kind == kind && !hidden.contains(&layer.id));
        let at = self.sample_at(layout, key);
        if !shows(LayerKind::Column) || shows(LayerKind::Candlestick) {
            return Cursor::Line(at);
        }
        let room = self.share() * self.sample_length(layout);
        if self.options.horizontal {
            Cursor::Band { x: 0., y: at - room / 2., width: layout.plot_width, height: room }
        } else {
            Cursor::Band { x: at - room / 2., y: 0., width: room, height: layout.extent }
        }
    }
}

// `chart.ts`: an axis label's width at the 14px axis text, 0.56em a character.
const AXIS_TEXT_PX: f32 = 14.;
const AXIS_CHARACTER_EM: f32 = 0.56;

fn axis_label_width<'a>(labels: impl IntoIterator<Item = &'a str>) -> f32 {
    let characters = labels.into_iter().map(|label| label.encode_utf16().count()).max().unwrap_or(0);
    (characters as f32 * AXIS_CHARACTER_EM * AXIS_TEXT_PX).ceil()
}

fn text_room(labels: &[SharedString]) -> f32 {
    axis_label_width(labels.iter().map(SharedString::as_ref)) + 10.
}

fn project(value: f64, domain: (f64, f64), length: f32) -> f32 {
    ((value - domain.0) / (domain.1 - domain.0)) as f32 * length
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Tick {
    pub label: SharedString,
    pub position: f32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Layout {
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub left: f32,
    pub plot_width: f32,
    pub plot_height: f32,
    /// Where the sample axis stands: under the plot, or under the lane below it.
    pub extent: f32,
    pub squares: Option<Squares>,
    pub sample_ticks: Vec<Tick>,
    pub primary_ticks: Vec<Tick>,
    pub secondary_ticks: Vec<Tick>,
}

/// The largest whole number a reading holds exactly, as JavaScript's safe integers.
const MOST_COUNT: f64 = 9_007_199_254_740_991.;

/// `compositeLayout`: gutters that fit the labels, and ticks that do not touch.
pub(super) fn layout(model: &Model, width: f32, height: f32, hidden: &[SharedString]) -> Layout {
    let Options { horizontal, minimal, .. } = model.options;
    let secondary = model.scales_secondary();
    let (top, bottom) = model.margins();
    let extent = (height - top - bottom).max(1.);
    let counts = model.squares(width, extent, hidden);
    let room = if horizontal {
        width / 100.
    } else {
        counts.as_ref().map_or(height, |(_, plot)| plot + top + bottom) / 48.
    };
    let values = |scale: &Scale, domain: (f64, f64)| chart_ticks(domain, f64::from(room), Some(&|value| scale.read(value)));
    let value_room = |scale: &Scale, values: &[f64]| -> f32 {
        text_room(&values.iter().map(|value| scale.read(*value)).collect::<Vec<_>>())
    };
    // Squares alone leave the scale without a reader.
    let alone = counts.is_some() && model.layers.len() == 1;
    let primary_values = if alone { Vec::new() } else { values(&model.primary, model.primary_domain) };
    let secondary_values = if secondary { values(&model.secondary, model.secondary_domain) } else { Vec::new() };
    let count_labels: Vec<_> =
        counts.iter().flat_map(|(squares, _)| &squares.ticks).map(|tick| tick.label.clone()).collect();
    let primary_room = value_room(&model.primary, &primary_values).max(text_room(&count_labels));
    let secondary_room = if secondary { value_room(&model.secondary, &secondary_values) } else { 0. };
    // Dates take round times, and columns, squares and candles only the ones they stand on. Without any, each sample says its own.
    let times = model.times().filter(|_| !horizontal);
    let part = times.as_deref().map(|times| time_label_part(times, model.sample_domain));
    let labels: Vec<SharedString> = model
        .samples
        .iter()
        .map(|(_, x)| match (&part, x) {
            (Some(part), CompositeX::Time(time)) if model.format_x.is_none() => {
                super::charts::time_axes::iso(*time)[part.clone()].to_owned().into()
            }
            _ => model.tick_label(x),
        })
        .collect();
    let samples = text_room(&labels);
    let (mut right, mut left) = if minimal {
        (2., 2.)
    } else if horizontal {
        ((primary_room.max(secondary_room) / 2.).max(10.), samples)
    } else {
        (secondary_room.max(samples / 2.), primary_room.max(samples / 2.))
    };
    // In a tiny box, keep a plot and drop the text that no longer fits.
    if left + right > width * 0.7 {
        let ratio = width * 0.7 / (left + right);
        left *= ratio;
        right *= ratio;
    }
    let plot_width = (width - left - right).max(1.);
    // The gutters take room the first count did not know of.
    let (squares, plot_height) = match model.squares(plot_width, extent, hidden) {
        Some((squares, plot_height)) => (Some(squares), plot_height),
        None => (None, extent),
    };
    let sample_length = if horizontal { plot_height } else { plot_width };
    let format = model.format_x.clone().map(|format| move |time: i64| format(&CompositeX::Time(time)));
    let stands = model.layers.iter().any(|layer| !matches!(layer.kind, LayerKind::Line | LayerKind::Area));
    let round = times.as_deref().and_then(|times| {
        let format = format.as_ref().map(|format| format as &dyn Fn(i64) -> SharedString);
        round_time_axis(times, model.sample_domain, sample_length, format, stands)
    });
    let crowded = if round.is_some() { 0 } else { model.samples.len() };
    let mut sample_ticks: Vec<Tick> = round
        .into_iter()
        .flat_map(|axis| axis.ticks.into_iter().zip(axis.labels))
        .map(|(time, label)| Tick { label, position: project(time as f64, model.sample_domain, sample_length) })
        .collect();
    let mut last_end = f32::NEG_INFINITY;
    for ((key, _), label) in model.samples.iter().zip(labels).take(crowded) {
        let position = project(*key, model.sample_domain, sample_length);
        let text = axis_label_width([label.as_ref()]);
        let extent = if horizontal { 16. } else { text + 8. };
        let (start, end) = (position - extent / 2., position + extent / 2.);
        // A label may reach over the gutters beside the plot, which keep half of the widest one.
        let (before, after) = if horizontal { (0., 0.) } else { (left, right) };
        if start < last_end || start < -before - 0.5 || end > sample_length + after + 0.5 || horizontal && text > left - 6.
            || times.is_some() && sample_ticks.last().is_some_and(|last| last.label == label)
        {
            continue;
        }
        sample_ticks.push(Tick { label, position });
        last_end = end;
    }
    let ticks = |values: Vec<f64>, domain: (f64, f64), scale: &Scale, room: f32| -> Vec<Tick> {
        let mut last = f32::NEG_INFINITY;
        let mut ticks = Vec::new();
        for value in values {
            let label = scale.read(value);
            let position = project(value, domain, if horizontal { plot_width } else { plot_height });
            let text = axis_label_width([label.as_ref()]);
            let extent = if horizontal { text + 8. } else { 16. };
            if (!horizontal && text > room - 5.) || position - extent / 2. < last {
                continue;
            }
            last = position + extent / 2.;
            ticks.push(Tick { label, position: if horizontal { position } else { plot_height - position } });
        }
        ticks
    };
    let primary_ticks = ticks(primary_values, model.primary_domain, &model.primary, left);
    let secondary_ticks = ticks(secondary_values, model.secondary_domain, &model.secondary, right);
    Layout {
        top,
        right,
        bottom,
        left,
        plot_width,
        plot_height,
        extent,
        squares,
        sample_ticks,
        primary_ticks,
        secondary_ticks,
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Column {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub value: f64,
    pub paint: Color,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct CandleMark {
    pub center: f32,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub high: f32,
    pub low: f32,
    /// Up or down, or `None` for an unchanged value.
    pub rising: Option<bool>,
}

/// One layer's marks, in the plot's own pixels.
#[derive(Clone, Debug)]
pub(super) struct LayerMarks {
    /// The layer's index in the model.
    pub layer: usize,
    pub columns: Vec<Column>,
    pub candles: Vec<CandleMark>,
    /// Unbroken runs of a line or an area; a missing reading ends one.
    pub runs: Vec<Vec<(f32, f32)>>,
    /// The value scale's zero, under an area.
    pub zero: f32,
    pub squares: Vec<SquareColumn>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Total {
    pub x: f32,
    pub y: f32,
    pub value: f64,
    pub side: Side,
}

#[derive(Clone, Debug, Default)]
pub(super) struct Geometry {
    pub layers: Vec<LayerMarks>,
    pub totals: Vec<Total>,
}

impl Model {
    fn scales_secondary(&self) -> bool {
        self.layers.iter().any(|layer| layer.side == Side::Secondary)
            || self.references.iter().any(|reference| reference.side == Side::Secondary)
    }

    /// The room above the plot, and below it for the sample axis.
    fn margins(&self) -> (f32, f32) {
        let Options { horizontal, minimal, data_labels, totals, .. } = self.options;
        let top = if data_labels || totals || horizontal && !minimal && self.scales_secondary() {
            24.
        } else if minimal {
            2.
        } else {
            10.
        };
        (top, if minimal { 2. } else { 24. })
    }

    /// The squares of a plot `width` by `height`, and what their lane leaves the other layers.
    fn squares(&self, width: f32, height: f32, hidden: &[SharedString]) -> Option<(Squares, f32)> {
        let shows = |layer: &Layer| layer.kind == LayerKind::Squares && !hidden.contains(&layer.id);
        let layer = self.layers.iter().position(shows)?;
        let counted = &self.layers[layer];
        let (low, high) = self.sample_domain;
        let shown = counted.points.iter().filter(|point| (low..=high).contains(&point.x));
        let peak = shown.filter_map(|point| point.value).fold(1., f64::max);
        let between = squares::interval(&counted.points, self.interval) / (high - low);
        let room = squares::Room {
            layer,
            lane: counted.lane,
            alone: self.layers.len() == 1,
            minimal: self.options.minimal,
            width,
            height,
            cell: between as f32 * width,
        };
        Some(squares::layout(room, peak))
    }

    /// `compositeSeriesLabel`: a layer's name in the legend of a chart `height` tall, with what
    /// a square stands for when it is not one unit.
    pub fn legend_label(&self, layer: &Layer, height: f32, hidden: &[SharedString]) -> SharedString {
        let (top, bottom) = self.margins();
        // The width moves no unit.
        let counts = (layer.kind == LayerKind::Squares)
            .then(|| self.squares(1., (height - top - bottom).max(1.), hidden))
            .flatten();
        counts.map_or_else(|| layer.label.clone(), |(squares, _)| squares.label(&layer.label))
    }

    fn sample_length(&self, layout: &Layout) -> f32 {
        if self.options.horizontal { layout.plot_height } else { layout.plot_width }
    }

    pub fn sample_at(&self, layout: &Layout, key: f64) -> f32 {
        project(key, self.sample_domain, self.sample_length(layout))
    }

    pub fn value_at(&self, layout: &Layout, side: Side, value: f64) -> f32 {
        if self.options.horizontal {
            project(value, self.domain(side), layout.plot_width)
        } else {
            layout.plot_height - project(value, self.domain(side), layout.plot_height)
        }
    }

    /// The coordinate of the sample nearest a pointer in the drawing.
    pub fn key_at(&self, layout: &Layout, x: f32, y: f32) -> Option<f64> {
        let along = if self.options.horizontal { y - layout.top } else { x - layout.left };
        let fraction = (along / self.sample_length(layout)).clamp(0., 1.) as f64;
        let value = self.sample_domain.0 + fraction * (self.sample_domain.1 - self.sample_domain.0);
        self.samples.get(self.nearest(value)).map(|(key, _)| *key)
    }

    /// The share of the sample axis one observation takes.
    fn share(&self) -> f32 {
        (self.interval / (self.sample_domain.1 - self.sample_domain.0)) as f32
    }
}

/// `chartWindowPoints`: the points in view and two on either side, so a clipped line keeps
/// its slope.
fn window(points: &[Mark], domain: (f64, f64)) -> &[Mark] {
    let first = points.partition_point(|point| point.x < domain.0).saturating_sub(2);
    let last = (points.partition_point(|point| point.x <= domain.1) + 2).min(points.len());
    &points[first.min(last)..last]
}

/// `compositeGeometry`: the marks of every visible layer.
pub(super) fn geometry(model: &Model, layout: &Layout, hidden: &[SharedString]) -> Geometry {
    let horizontal = model.options.horizontal;
    let stacked = model.options.columns == CompositeColumnMode::Stacked;
    let slot = model.share() * model.sample_length(layout) * (1. - model.options.bar_padding);
    let visible: Vec<usize> =
        (0..model.layers.len()).filter(|&index| !hidden.contains(&model.layers[index].id)).collect();
    // Each stack's place in `totals`, by scale, coordinate and sign.
    let mut stacks = HashMap::<(Side, u64, bool), usize>::new();
    let mut totals: Vec<(f64, Side, f64)> = Vec::new();
    let mut layers = Vec::new();
    for &index in &visible {
        let layer = &model.layers[index];
        let points = window(&layer.points, model.sample_domain);
        let value = |reading: f64| model.value_at(layout, layer.side, reading);
        let mut marks = LayerMarks {
            layer: index,
            columns: Vec::new(),
            candles: Vec::new(),
            runs: Vec::new(),
            zero: value(0.),
            squares: Vec::new(),
        };
        match layer.kind {
            LayerKind::Squares => {
                if let Some(squares) = &layout.squares {
                    marks.squares = squares.marks(points, model.sample_domain, layout.plot_width, model.interval);
                }
            }
            LayerKind::Column => {
                let beside = |other: &&usize| {
                    let other = &model.layers[**other];
                    other.kind == LayerKind::Column && other.side == layer.side
                };
                let count = visible.iter().filter(beside).count().max(1);
                let place = visible.iter().filter(beside).position(|&other| other == index).unwrap_or(0);
                let width = if stacked { slot } else { slot / count as f32 };
                let offset = if stacked { 0. } else { place as f32 * width } - slot / 2.;
                for point in points {
                    let Some(reading) = point.value else { continue };
                    let start = if stacked {
                        let total = *stacks.entry((layer.side, point.x.to_bits(), reading >= 0.)).or_insert_with(|| {
                            totals.push((point.x, layer.side, 0.));
                            totals.len() - 1
                        });
                        let start = totals[total].2;
                        totals[total].2 = start + reading;
                        start
                    } else {
                        0.
                    };
                    let (base, end) = (value(start), value(start + reading));
                    let along = model.sample_at(layout, point.x) + offset;
                    let (x, y, w, h) = if horizontal {
                        (base.min(end), along, (base - end).abs(), width)
                    } else {
                        (along, base.min(end), width, (base - end).abs())
                    };
                    marks.columns.push(Column {
                        x,
                        y,
                        width: w,
                        height: h,
                        value: reading,
                        paint: point.paint.unwrap_or(layer.paint),
                    });
                }
            }
            LayerKind::Candlestick => {
                for point in points {
                    let Some(candle) = point.candle else { continue };
                    let (open, close) = (value(candle.open), value(candle.close));
                    let center = model.sample_at(layout, point.x);
                    marks.candles.push(CandleMark {
                        center,
                        x: center - slot / 2.,
                        y: open.min(close),
                        width: slot,
                        height: (open - close).abs().max(1.),
                        high: value(candle.high),
                        low: value(candle.low),
                        rising: (candle.close != candle.open).then_some(candle.close > candle.open),
                    });
                }
            }
            LayerKind::Line | LayerKind::Area => {
                for run in points.split(|point| point.value.is_none()).filter(|run| !run.is_empty()) {
                    marks.runs.push(
                        run.iter()
                            .filter_map(|point| {
                                let (along, across) = (model.sample_at(layout, point.x), value(point.value?));
                                Some(if horizontal { (across, along) } else { (along, across) })
                            })
                            .collect(),
                    );
                }
            }
        }
        layers.push(marks);
    }
    let totals = totals
        .into_iter()
        .map(|(key, side, value)| {
            let (along, across) = (model.sample_at(layout, key), model.value_at(layout, side, value));
            let (x, y) = if horizontal { (across, along) } else { (along, across) };
            Total { x, y, value, side }
        })
        .collect();
    Geometry { layers, totals }
}

/// Between a horizontal bar's end and its value.
const LABEL_GAP_PX: f32 = 4.;

/// `compositeColumnLabel`: where a column's value is written, when it fits.
pub(super) fn column_label(column: &Column, text: &str, model: &Model, layout: &Layout) -> Option<(f32, f32)> {
    let horizontal = model.options.horizontal;
    let stacked = model.options.columns == CompositeColumnMode::Stacked;
    let extent = text.encode_utf16().count() as f32 * 6.5 + 4.;
    let visible = if horizontal {
        column.height >= 14. && (!stacked || column.width >= extent)
    } else {
        column.width >= extent && (!stacked || column.height >= 14.)
    };
    let clamp = |low: f32, high: f32, at: f32| low.max(high.min(at));
    let x = if horizontal && !stacked {
        let at = if column.value >= 0. {
            column.x + column.width + extent / 2. + LABEL_GAP_PX
        } else {
            column.x - extent / 2. - LABEL_GAP_PX
        };
        clamp(extent / 2., layout.plot_width - extent / 2., at)
    } else {
        column.x + column.width / 2.
    };
    let y = if horizontal || stacked {
        column.y + column.height / 2.
    } else {
        let at = if column.value >= 0. { column.y - 7. } else { column.y + column.height + 12. };
        clamp(-12., layout.plot_height - 7., at)
    };
    visible.then_some((x, y))
}

/// The name of a sample reference: where its baseline starts, or ends when `end`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct ReferenceLabel {
    pub x: f32,
    pub y: f32,
    pub end: bool,
}

/// `referenceLabels`: where each sample reference says its name: beside its line, on the wider
/// side. When another name or line is in the way it goes to the other side, or to the line of
/// text below. A name with no room is left out.
pub(super) fn reference_labels(marks: &[(f32, SharedString)], width: f32, height: f32) -> Vec<Option<ReferenceLabel>> {
    struct Place {
        y: f32,
        end: bool,
        from: f32,
        to: f32,
    }
    let mut taken: Vec<Place> = Vec::new();
    // In a low plot the line below would cover the marks.
    let rows: &[f32] = if height >= 80. { &[12., 28.] } else { &[12.] };
    marks
        .iter()
        .map(|(x, label)| {
            let length = axis_label_width([label.as_ref()]) + 4.;
            let wide = *x > width / 2.;
            let places = || {
                rows.iter().flat_map(|y| [wide, !wide].map(|end| Place { y: *y, end, from: if end { x - length } else { *x }, to: if end { *x } else { x + length } }))
            };
            let free = |place: &Place| taken.iter().all(|other| other.y != place.y || place.to <= other.from || other.to <= place.from);
            let clear = |place: &Place| {
                place.from >= 0. && place.to <= width && marks.iter().all(|(mark, _)| *mark <= place.from || *mark >= place.to)
            };
            let place = places().find(|place| free(place) && clear(place)).or_else(|| places().find(free))?;
            let label = ReferenceLabel { x: if place.end { x - 4. } else { x + 4. }, y: place.y, end: place.end };
            taken.push(place);
            Some(label)
        })
        .collect()
}

#[cfg(test)]
mod reference_tests {
    use super::*;

    /// `chart-sizes.test.ts` places the same names.
    #[test]
    fn names_of_references_keep_apart() {
        let place = |marks: &[(f32, &'static str)], height: f32| {
            let marks: Vec<_> = marks.iter().map(|(x, label)| (*x, SharedString::from(*label))).collect();
            reference_labels(&marks, 280., height).into_iter().map(|label| label.map(|label| (label.x, label.y, label.end))).collect::<Vec<_>>()
        };
        assert_eq!(place(&[(150., "Now"), (30., "Migration")], 160.), [Some((146., 12., true)), Some((34., 12., false))]);
        // Between two lines too close for it, a name goes over the other side of its own.
        assert_eq!(place(&[(150., "Now"), (90., "Migration")], 160.), [Some((146., 12., true)), Some((86., 12., true))]);
        // With no room on either side it takes the line of text below, or is left out.
        assert_eq!(place(&[(150., "Now"), (150., "Migration"), (150., "Restore")], 160.)[2], Some((146., 28., true)));
        assert_eq!(place(&[(150., "Now"), (150., "Migration"), (150., "Restore")], 32.)[2], None);
    }
}

/// Where a stack's total is written, when its column is wide enough for it.
pub(super) fn total_label(total: &Total, text: &str, model: &Model, layout: &Layout) -> Option<(f32, f32)> {
    let room = text.encode_utf16().count() as f32 * 7. + 4.;
    let fits = model.options.horizontal || layout.plot_width * model.share() > room;
    let y = total.y + if total.value >= 0. { -6. } else { 14. };
    fits.then_some((total.x, (layout.plot_height - 8.).min(y.max(-14.))))
}
