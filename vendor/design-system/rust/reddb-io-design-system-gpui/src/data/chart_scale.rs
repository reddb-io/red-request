//! Round axis steps, as the web's `core/chart-scale.ts`: 0, 200, 400 rather than 0, 202.86,
//! 405.71. The step rule is d3's, so every chart on a page rounds the same way.
use gpui_kit::SharedString;

/// Powers of 1,024 and the clock's units, which a tenfold step does not round.
const UNITS: [f64; 10] = [
    1024.,
    1_048_576.,
    1_073_741_824.,
    1_099_511_627_776.,
    60.,
    3_600.,
    86_400.,
    60_000.,
    3_600_000.,
    86_400_000.,
];
/// Enough steps to close an automatic scale on a gridline without leaving the plot empty.
const NICE_STEPS: f64 = 5.;
/// A bound that is a multiple itself can miss it by a rounding error.
const SLACK: f64 = 1e-9;

/// How a scale writes its values.
pub(super) type Read<'a> = &'a dyn Fn(f64) -> SharedString;

/// d3's step between ticks.
fn tick_step(low: f64, high: f64, count: f64) -> f64 {
    let step = (high - low) / count.max(1.);
    let power = 10f64.powf(step.log10().floor());
    let error = step / power;
    let factor = if error >= 50f64.sqrt() {
        10.
    } else if error >= 10f64.sqrt() {
        5.
    } else if error >= 2f64.sqrt() {
        2.
    } else {
        1.
    };
    power * factor
}

/// Multiples of `step`, without the noise of repeated addition (0.30000000000000004).
fn multiple(index: f64, step: f64) -> f64 {
    let inverse = (1. / step).round();
    if step < 1. && inverse > 0. { index / inverse } else { index * step }
}

fn steps(low: f64, high: f64, count: f64, unit: f64) -> Vec<f64> {
    let step = tick_step(low / unit, high / unit, count);
    if !step.is_finite() || step <= 0. {
        return vec![low, high];
    }
    let first = (low / unit / step - SLACK).ceil();
    let last = (high / unit / step + SLACK).floor();
    (0..(last - first + 1.).max(0.) as usize).map(|index| multiple(first + index as f64, step) * unit).collect()
}

/// The unit whose steps read shortest in the caller's own format: 2 GB, 4 GB instead of
/// 1.86 GB, 3.73 GB. Tens stay unless another unit saves two characters, so plain numbers
/// never change.
fn readable_unit(low: f64, high: f64, count: f64, read: Option<Read>) -> f64 {
    let Some(read) = read else { return 1. };
    let longest = |unit: f64| {
        let widths = steps(low, high, count, unit).into_iter().map(|value| read(value).encode_utf16().count() as i64);
        widths.max().unwrap_or(i64::MIN)
    };
    let extent = low.abs().max(high.abs());
    let (mut best, mut shortest) = (1., longest(1.) - 1);
    for unit in UNITS.into_iter().filter(|unit| *unit <= extent) {
        let length = longest(unit);
        if length < shortest {
            (best, shortest) = (unit, length);
        }
    }
    best
}

/// Round tick values inside a domain. `count` is how many steps have room.
pub(super) fn chart_ticks(domain: (f64, f64), count: f64, read: Option<Read>) -> Vec<f64> {
    let count = count.floor().clamp(1., 8.);
    let values = steps(domain.0, domain.1, count, readable_unit(domain.0, domain.1, count, read));
    // A domain too narrow for a round step still says where it starts and ends.
    if values.len() > 1 { values } else { vec![domain.0, domain.1] }
}

/// An automatic domain, opened to the nearest round step at each end.
pub(super) fn nice_domain(low: f64, high: f64, read: Option<Read>) -> (f64, f64) {
    let unit = readable_unit(low, high, NICE_STEPS, read);
    let step = tick_step(low / unit, high / unit, NICE_STEPS);
    if !step.is_finite() || step <= 0. {
        return (low, high);
    }
    (
        multiple((low / unit / step + SLACK).floor(), step) * unit,
        multiple((high / unit / step - SLACK).ceil(), step) * unit,
    )
}

/// `timeSeriesScale`: the one value scale a chart's axis, marks and overlays share. A flat
/// line stands in the middle of its scale; a flat zero stands on it.
pub(super) fn value_scale(measured: Option<(f64, f64)>, read: Option<Read>) -> (f64, f64) {
    let (low, high) = measured.unwrap_or((0., 1.));
    if low != high {
        return nice_domain(low, high, read);
    }
    let room = low.abs() * 0.1;
    if room > 0. { nice_domain(low - room, high + room, read) } else { (0., 1.) }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The same values `kits/data/test/chart-scale.test.ts` checks.
    #[test]
    fn steps_are_round_in_the_unit_the_format_writes() {
        assert_eq!(chart_ticks((0., 1420.), 7., None), [0., 200., 400., 600., 800., 1000., 1200., 1400.]);
        assert_eq!(chart_ticks((-15., 60.), 5., None), [0., 20., 40., 60.]);
        assert_eq!(chart_ticks((0., 0.5), 5., None), [0., 0.1, 0.2, 0.3, 0.4, 0.5]);
        assert_eq!(nice_domain(0., 1420., None), (0., 1600.));
        assert_eq!(nice_domain(0., 60., None), (0., 60.));
        assert_eq!(nice_domain(0.7, 0.9, None), (0.7, 0.9));
        assert_eq!(nice_domain(-9., 5., None), (-10., 6.));
        let gib = 1_073_741_824.;
        let bytes = |value: f64| -> SharedString {
            format!("{} GB", (value / gib * 100.).round() / 100.).into()
        };
        assert_eq!(nice_domain(0., 7.4 * gib, Some(&bytes)), (0., 8. * gib));
        let ticks: Vec<_> = chart_ticks((0., 8. * gib), 4., Some(&bytes)).into_iter().map(bytes).collect();
        assert_eq!(ticks, ["0 GB", "2 GB", "4 GB", "6 GB", "8 GB"]);
        // Plain numbers stay on tens.
        let plain = |value: f64| -> SharedString { value.to_string().into() };
        assert_eq!(chart_ticks((0., 5000.), 5., Some(&plain)), [0., 1000., 2000., 3000., 4000., 5000.]);
    }

    #[test]
    fn a_flat_series_stands_inside_its_scale() {
        assert_eq!(value_scale(Some((0., 22.)), None), (0., 25.));
        assert_eq!(value_scale(Some((0., 0.)), None), (0., 1.));
        let (low, high) = value_scale(Some((50., 50.)), None);
        assert!(low < 50. && high > 50.);
        assert_eq!(value_scale(None, None), (0., 1.));
    }
}
