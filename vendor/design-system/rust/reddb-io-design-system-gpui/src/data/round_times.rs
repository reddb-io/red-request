//! Round times for a time axis: 09:00, 09:02, 09:04, as a clock or a calendar is read,
//! whatever the times of the samples. Labels are UTC. The web's `core/time-axis.ts` is the
//! same function.
use super::charts::time_axes::{axis_label_width, iso};
use gpui_kit::SharedString;
use std::collections::BTreeMap;
use std::ops::Range;

const SECOND: i64 = 1_000;
const MINUTE: i64 = 60 * SECOND;
const HOUR: i64 = 60 * MINUTE;
const DAY: i64 = 24 * HOUR;
const WEEK: i64 = 7 * DAY;
/// The epoch is a Thursday; weeks are read from Monday.
const MONDAY: i64 = 4 * DAY;

#[rustfmt::skip]
const STEPS: [i64; 30] = [
    1, 2, 5, 10, 20, 50, 100, 200, 500,
    SECOND, 2 * SECOND, 5 * SECOND, 10 * SECOND, 15 * SECOND, 30 * SECOND,
    MINUTE, 2 * MINUTE, 5 * MINUTE, 10 * MINUTE, 15 * MINUTE, 30 * MINUTE,
    HOUR, 2 * HOUR, 3 * HOUR, 6 * HOUR, 12 * HOUR,
    DAY, 2 * DAY, WEEK, 2 * WEEK,
];
const MONTH_STEPS: [i64; 11] = [1, 2, 3, 6, 12, 24, 60, 120, 240, 600, 1200];

/// More than these is a ruler, not an axis.
const MOST_TICKS: usize = 12;
/// The air between two labels.
const LABEL_GAP_PX: f32 = 16.;
/// Samples this far apart are days, or coarser. A clock change makes one 23 hours long.
const DAILY: i64 = 20 * HOUR;
/// A day stamped at another zone's midnight, or at noon, is still that day: from here before
/// it to 16 hours in.
const DAY_LEAD: i64 = 8 * HOUR;

/// Writes a time in place of the axis' own UTC label.
pub(super) type FormatTime<'a> = Option<&'a dyn Fn(i64) -> SharedString>;

/// Where the ticks stand and what each one says.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct TimeAxis {
    pub ticks: Vec<i64>,
    pub labels: Vec<SharedString>,
}

impl TimeAxis {
    fn new(ticks: Vec<i64>, label: &dyn Fn(i64) -> SharedString) -> Self {
        let labels = ticks.iter().map(|&tick| label(tick)).collect();
        Self { ticks, labels }
    }

    /// Whether every label is its own and clear of the one before it.
    fn apart(&self, scale: f64) -> bool {
        let gap = f64::from(axis_label_width(&self.labels) + LABEL_GAP_PX);
        self.labels.windows(2).all(|pair| pair[0] != pair[1])
            && self.ticks.windows(2).all(|pair| (pair[1] - pair[0]) as f64 * scale >= gap)
    }
}

fn closest_samples(samples: &[i64]) -> Option<i64> {
    samples.windows(2).map(|pair| pair[1] - pair[0]).min()
}

fn cut(time: i64, part: Range<usize>) -> SharedString {
    iso(time)[part].to_owned().into()
}

/// `timeLabelPart`: the part of an ISO stamp that tells the times of this axis apart, and the
/// most its labels take.
pub(super) fn time_label_part(samples: &[i64], domain: (f64, f64)) -> Range<usize> {
    let Some(closest) = closest_samples(samples) else {
        return if samples.first().unwrap_or(&1) % DAY == 0 { 5..10 } else { 11..16 };
    };
    let span = domain.1 - domain.0;
    let closest = (closest as f64).max(span / MOST_TICKS as f64);
    if closest <= SECOND as f64 / 2. {
        11..23
    } else if closest <= MINUTE as f64 / 2. {
        11..19
    } else if span < DAY as f64 {
        11..16
    } else if span < 366. * DAY as f64 {
        5..10
    } else {
        0..7
    }
}

/// `timeSeriesAxis`: round times, or observed ones where none stand.
pub(super) fn time_axis(samples: &[i64], domain: (f64, f64), width: f32, format: FormatTime, on_samples: bool) -> TimeAxis {
    round_time_axis(samples, domain, width, format, on_samples)
        .unwrap_or_else(|| observed_time_axis(samples, domain, width, format))
}

fn multiples(low: f64, high: f64, step: i64) -> Vec<i64> {
    let origin = if step % WEEK == 0 { MONDAY } else { 0 };
    let index = |edge: f64| (edge - origin as f64) / step as f64;
    (index(low).ceil() as i64..=index(high).floor() as i64).map(|index| index * step + origin).collect()
}

fn month_starts(low: f64, high: f64, months: i64) -> Vec<i64> {
    let utc = jiff::tz::Offset::UTC;
    let Ok(start) = jiff::Timestamp::from_millisecond(low.floor() as i64) else { return Vec::new() };
    let start = utc.to_datetime(start).date();
    let first = (i64::from(start.year()) * 12 + i64::from(start.month()) - 1).div_euclid(months);
    (first..)
        .map_while(|index| {
            let month = index * months;
            let date = jiff::civil::Date::new(i16::try_from(month.div_euclid(12)).ok()?, month.rem_euclid(12) as i8 + 1, 1).ok()?;
            let time = utc.to_timestamp(date.at(0, 0, 0, 0)).ok()?.as_millisecond();
            (time as f64 <= high).then_some(time)
        })
        .filter(|&time| time as f64 >= low)
        .collect()
}

/// What tells one tick of this step from the next. A midnight among hours is its date.
fn round_label(time: i64, step: i64, span: f64) -> SharedString {
    let part = if step < SECOND {
        11..23
    } else if step < MINUTE {
        11..19
    } else if step < DAY && !(span >= DAY as f64 && time % DAY == 0) {
        11..16
    } else {
        5..10
    };
    cut(time, part)
}

/// The most round times in `domain` whose labels stay apart across `width`, never closer than
/// the samples are. `on_samples` keeps only times that were observed, for marks that stand on
/// their sample, such as columns; the tick of a day always stands on the sample of that day.
/// `None` when fewer than two fit.
pub(super) fn round_time_axis(
    samples: &[i64],
    domain: (f64, f64),
    width: f32,
    format: FormatTime,
    on_samples: bool,
) -> Option<TimeAxis> {
    let span = domain.1 - domain.0;
    if !(span > 0. && width > 0. && span.is_finite()) {
        return None;
    }
    let finest = closest_samples(samples);
    let daily = finest.is_some_and(|finest| finest >= DAILY);
    let round = |sample: i64| if daily { (sample + DAY_LEAD).div_euclid(DAY) * DAY } else { sample };
    let observed: Option<BTreeMap<i64, i64>> = (daily || on_samples).then(|| {
        samples.iter().filter(|&&sample| (domain.0..=domain.1).contains(&(sample as f64))).map(|&sample| (round(sample), sample)).collect()
    });
    let (low, high) = match &observed {
        Some(observed) => (*observed.first_key_value()?.0 as f64, *observed.last_key_value()?.0 as f64),
        None => domain,
    };
    let fits = |times: Vec<i64>, label: &dyn Fn(i64) -> SharedString| {
        let ticks = match &observed {
            Some(observed) => times.iter().map(|time| observed.get(time).copied()).collect::<Option<Vec<_>>>()?,
            None => times,
        };
        Some(TimeAxis::new(ticks, format.unwrap_or(label))).filter(|axis| axis.apart(f64::from(width) / span))
    };
    for step in STEPS {
        if finest.is_none_or(|finest| step < finest) || span / step as f64 > MOST_TICKS as f64 {
            continue;
        }
        let times = multiples(low, high, step);
        if times.len() < 2 {
            return None;
        }
        if let Some(axis) = fits(times, &|time| round_label(time, step, span)) {
            return Some(axis);
        }
    }
    for months in MONTH_STEPS {
        if span / (months * 30 * DAY) as f64 > MOST_TICKS as f64 {
            continue;
        }
        let times = month_starts(low, high, months);
        if times.len() < 2 {
            return None;
        }
        let part = if months % 12 == 0 {
            0..4
        } else if span < 366. * DAY as f64 {
            5..10
        } else {
            0..7
        };
        if let Some(axis) = fits(times, &|time| cut(time, part.clone())) {
            return Some(axis);
        }
    }
    None
}

/// Observed times in `domain`, every so many samples: for samples that no round times stand among.
fn observed_time_axis(samples: &[i64], domain: (f64, f64), width: f32, format: FormatTime) -> TimeAxis {
    let part = time_label_part(samples, domain);
    let own = |time: i64| cut(time, part.clone());
    let label = format.unwrap_or(&own);
    let inside: Vec<i64> = samples.iter().copied().filter(|&sample| (domain.0..=domain.1).contains(&(sample as f64))).collect();
    let scale = f64::from(width) / (domain.1 - domain.0);
    (inside.len().div_ceil(MOST_TICKS).max(1)..inside.len())
        .map(|every| TimeAxis::new(inside.iter().copied().step_by(every).collect(), label))
        .find(|axis| axis.apart(scale))
        .unwrap_or_else(|| TimeAxis::new(inside.last().copied().into_iter().collect(), label))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Twelve seconds past nine on 2026-12-24: the samples of a live window never start on the minute.
    const NINE: i64 = 1_798_102_812_000;
    const OCTOBER: i64 = 1_790_812_800_000;

    fn labels(start: i64, step: i64, count: i64, width: f32, on_samples: bool) -> String {
        let samples: Vec<i64> = (0..count).map(|index| start + index * step).collect();
        let domain = (samples[0] as f64, samples[samples.len() - 1] as f64);
        time_axis(&samples, domain, width, None, on_samples).labels.join(" ")
    }

    /// The same cases as the web's `time-axis.test.ts`.
    #[test]
    fn a_time_axis_reads_round_times_whatever_the_times_of_the_samples() {
        assert_eq!(labels(NINE, 20 * SECOND, 31, 460., false), "09:02 09:04 09:06 09:08 09:10");
        assert_eq!(labels(NINE, 20 * SECOND, 31, 180., false), "09:05 09:10");
        assert_eq!(labels(0, SECOND, 30, 300., false), "00:00:00 00:00:10 00:00:20");
        assert_eq!(labels(NINE, MINUTE, 61, 300., false), "09:15 09:30 09:45 10:00");
        // A day that starts among hours is named by its date.
        assert_eq!(labels(NINE, 5 * MINUTE, 289, 460., false), "12:00 15:00 18:00 21:00 12-25 03:00 06:00 09:00");
        // Days, then Mondays, then months, then years.
        assert_eq!(labels(NINE, HOUR, 169, 460., false), "12-25 12-26 12-27 12-28 12-29 12-30 12-31");
        assert_eq!(labels(OCTOBER, DAY, 30, 300., false), "10-05 10-12 10-19 10-26");
        assert_eq!(labels(OCTOBER, DAY, 90, 300., false), "10-01 11-01 12-01");
        let years = 1_704_067_200_000;
        assert_eq!(labels(years, DAY, 1000, 460., false), "2024-01 2024-07 2025-01 2025-07 2026-01 2026-07");
        assert_eq!(labels(years, DAY, 1000, 180., false), "2024 2025 2026");
        // Observed samples, evenly, where no round time has one.
        assert_eq!(labels(1_767_225_600_000, WEEK, 52, 300., false), "01-01 03-12 05-21 07-30 10-08 12-17");
        assert_eq!(labels(NINE, 30 * MINUTE, 30, 300., true), "09:00 12:00 15:00 18:00 21:00");
        assert_eq!(labels(NINE, 30 * MINUTE, 1, 300., true), "09:00");
    }

    #[test]
    fn the_tick_of_a_day_stands_on_its_sample_and_a_label_never_repeats() {
        for hour in [3, 15] {
            let samples: Vec<i64> = (0..30).map(|day| OCTOBER + hour * HOUR + day * DAY).collect();
            let axis = time_axis(&samples, (samples[0] as f64, samples[29] as f64), 460., None, true);
            assert_eq!(axis.labels.join(" "), "10-05 10-12 10-19 10-26");
            assert_eq!(axis.ticks[0], samples[4]);
        }
        let samples: Vec<i64> = (0..31).map(|index| NINE + index * 20 * SECOND).collect();
        let visible = ((NINE + 3 * MINUTE) as f64, (NINE + 6 * MINUTE) as f64);
        let axis = time_axis(&samples, visible, 300., None, false);
        assert!(axis.ticks.len() > 1 && axis.ticks.iter().all(|&tick| (visible.0..=visible.1).contains(&(tick as f64))));
        // A caller that prints only the hour cannot read as 09, 09, 09.
        assert_eq!(time_axis(&samples, visible, 300., Some(&|time| cut(time, 11..13)), false).labels, ["09"]);
        assert_eq!(time_axis(&samples, visible, 42., None, false).ticks.len(), 1);
        assert_eq!(time_axis(&[], (0., 1.), 300., None, false), TimeAxis::default());
    }
}
