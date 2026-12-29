//! `core/composite-squares.ts`: counts as squares, one for each unit, in columns centered on
//! their samples. A sample holds until halfway to the next.
use super::chart_scale::chart_ticks;
use super::composite_model::{Mark, Tick};
use gpui_kit::SharedString;

/// The least a square may take with its gap. Any smaller they are a texture and nobody can count them.
const LEAST: f32 = 4.;
/// How far a column may spread before a sample takes one more.
const SPREAD: f32 = 1.25;
/// The part of its cell a square fills.
const FILL: f32 = 0.78;
/// The part of the plot a lane may take.
const LANE_SHARE: f32 = 0.4;
/// Between the plot and its lane, with room for the lane's name; and in a plot too low for one.
const NAMED_GAP: f32 = 32.;
const PLAIN_GAP: f32 = 6.;
/// The least a plot may measure to name its lane and number it.
const NAMED_LANE: f32 = 96.;
const MOST_COLUMNS: usize = 2048;

/// Where the squares stand in their plot.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Squares {
    /// The index of their layer in the model.
    pub layer: usize,
    /// Whether they stand in a lane of their own, with its scale.
    pub lane: bool,
    /// How many units one square stands for.
    pub unit: f64,
    /// One square with its gap, up.
    pub pitch: f32,
    /// How many columns fit across the plot.
    pub columns: usize,
    /// Where the lowest square stands, from the top of the plot.
    pub floor: f32,
    /// The top of the lane, from the top of the plot.
    pub top: f32,
    /// Whether the lane has room for its name.
    pub named: bool,
    /// The lane's own scale.
    pub ticks: Vec<Tick>,
}

/// `squaresScale`: one square for each unit; for 2, 5, 10, 20 and so on when they would be
/// too small to count.
fn scale(peak: f64, room: f32) -> (f64, f32) {
    let cells = f64::from(((room / LEAST).floor() - 1.).max(1.));
    let mut unit = 1.;
    let mut step = 0;
    while (peak / unit).ceil() > cells {
        unit = [2., 5., 10.][step % 3] * 10_f64.powi((step / 3) as i32);
        step += 1;
    }
    (unit, (peak / unit).ceil().max(1.) as f32)
}

/// `squaresPitch`: every sample gets a column while one fits, and as many as keep the squares
/// square when there is more room. Closer than that, a column shows the sample nearest to it.
fn spread(pitch: f32, room: f32, cell: f32, width: f32) -> (f32, usize) {
    if cell < LEAST {
        return (pitch, (width / pitch).floor().max(1.) as usize);
    }
    let step = cell / (cell / (pitch * SPREAD)).ceil();
    (step.min(room), (width / step).round().max(1.) as usize)
}

/// `squaresInterval`: the least room between two samples, on the sample axis.
pub(super) fn interval(points: &[Mark], interval: f64) -> f64 {
    let own = points.windows(2).map(|pair| pair[1].x - pair[0].x).fold(f64::INFINITY, f64::min);
    if own.is_finite() && own > 0. { own } else { interval }
}

/// What `layout` reads of the chart around the squares.
pub(super) struct Room {
    pub layer: usize,
    /// They asked for a lane.
    pub lane: bool,
    /// Nothing else is drawn, so they fill the plot.
    pub alone: bool,
    pub minimal: bool,
    pub width: f32,
    pub height: f32,
    /// Between two samples.
    pub cell: f32,
}

/// `squaresLayout`: where the squares stand, and the height their lane leaves the other layers.
pub(super) fn layout(room: Room, peak: f64) -> (Squares, f32) {
    let Room { layer, alone, minimal, width, height, cell, .. } = room;
    let lane = alone || room.lane;
    let share = if alone || !lane { height } else { height * LANE_SHARE };
    // They grow with the chart, and further when they are all it shows.
    let (unit, rows) = scale(peak, share);
    let tallest = share / (rows + 1.);
    let largest = if alone { (height / 12.).clamp(5., 24.) } else { (height / 24.).clamp(5., 14.) };
    let (pitch, columns) = spread(largest.min(tallest), tallest, cell, width);
    let top = if alone { 0. } else { height - rows * pitch };
    let roomy = !minimal && height >= NAMED_LANE;
    let named = lane && !alone && roomy;
    let ticks = if alone && !minimal || named {
        let read = |value: f64| SharedString::from(super::plot::format_chart_number(value));
        chart_ticks((0., f64::from(rows) * unit), f64::from((rows * pitch / 28.).max(1.)), Some(&read))
            .into_iter()
            .filter(|value| value.fract() == 0.)
            .map(|value| Tick { label: read(value), position: height - (value / unit) as f32 * pitch })
            .collect()
    } else {
        Vec::new()
    };
    let gap = if named { NAMED_GAP } else { PLAIN_GAP };
    let plot = if lane && !alone { (top - gap).max(1.) } else { height };
    (Squares { layer, lane, unit, pitch, columns, floor: height, top, named, ticks }, plot)
}

/// One column of squares, with the sample it shows.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct SquareColumn {
    pub key: f64,
    pub x: f32,
    /// Each square's top and height, from the floor up. The last is lower when its count does not fill it.
    pub squares: Vec<(f32, f32)>,
}

impl Squares {
    /// The name of their layer, with what a square stands for when it is not one unit.
    pub fn label(&self, name: &SharedString) -> SharedString {
        if self.unit > 1. {
            format!("{name} (1 square = {})", super::plot::format_chart_number(self.unit)).into()
        } else {
            name.clone()
        }
    }

    /// One square's side.
    pub fn side(&self) -> f32 {
        self.pitch * FILL
    }

    /// `compositeSquareColumns`: the columns across the plot.
    pub fn marks(&self, points: &[Mark], domain: (f64, f64), width: f32, step: f64) -> Vec<SquareColumn> {
        let (Some(first), Some(last)) = (points.first(), points.last()) else { return Vec::new() };
        let count = self.columns.min(MOST_COLUMNS);
        let (across, side) = (width / count as f32, self.side());
        // The first and the last sample hold no longer than the others.
        let hold = interval(points, step) / 2.;
        let held = first.x - hold..=last.x + hold;
        let mut index = 0;
        (0..count)
            .filter_map(|column| {
                let at = domain.0 + (domain.1 - domain.0) * (column as f64 + 0.5) / count as f64;
                while points.get(index + 1).is_some_and(|next| (next.x - at).abs() <= (points[index].x - at).abs()) {
                    index += 1;
                }
                let units = (points[index].value.filter(|_| held.contains(&at))? / self.unit) as f32;
                let squares: Vec<_> = (0..units.ceil() as usize)
                    .map(|row| {
                        let tall = side * (units - row as f32).min(1.);
                        (self.floor - row as f32 * self.pitch - tall, tall)
                    })
                    .collect();
                let x = (column as f32 + 0.5) * across - side / 2.;
                (!squares.is_empty()).then_some(SquareColumn { key: points[index].x, x, squares })
            })
            .collect()
    }
}
