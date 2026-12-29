//! Pure geometry shared by the native Data components.
//!
//! One rule holds here: the number a chart prints and the length it draws come
//! from the same ratio. A mark too small to see keeps a minimum in pixels at the
//! call site (`min_w`, `min_h`); it never gets a larger ratio.

/// `value / total` as it is: above one when the value exceeds the total, zero
/// when either side cannot be measured.
pub(crate) fn share(value: f64, total: f64) -> f64 {
    if value.is_finite() && total.is_finite() && total > 0.0 {
        value / total
    } else {
        0.0
    }
}

/// A share as a length inside its track.
pub(crate) fn drawn(share: f64) -> f32 {
    share.clamp(0.0, 1.0) as f32
}

/// The largest positive finite value, or zero. It has no floor, so a series
/// that lives below one still fills its plot.
pub(crate) fn peak(values: impl IntoIterator<Item = f64>) -> f64 {
    values
        .into_iter()
        .filter(|v| v.is_finite())
        .fold(0.0, f64::max)
}

/// What a state name says about the thing it describes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum StateTone {
    Danger,
    Warning,
    Success,
    Info,
    Unknown,
}

const DANGER: &[&str] = &[
    "unhealthy",
    "offline",
    "error",
    "fail",
    "down",
    "broken",
    "critical",
    "unavailable",
];
const WARNING: &[&str] = &["degraded", "warn", "sync", "resync", "unstable"];
const SUCCESS: &[&str] = &["healthy", "leader", "online", "okay"];
const INFO: &[&str] = &["follower", "standby", "replica"];
const NEGATIONS: &[&str] = &["not", "no", "non", "without"];

/// Reads a state by whole words, so "unhealthy" is not "healthy" and "broken"
/// is not "ok". The web's `stateTone` follows the same table.
pub(crate) fn state_tone(state: &str) -> StateTone {
    let lower = state.to_lowercase();
    let words: Vec<&str> = lower
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();
    let says = |stems: &[&str]| {
        words
            .iter()
            .any(|word| stems.iter().any(|stem| word.starts_with(stem)))
    };
    let negated = words.iter().any(|word| NEGATIONS.contains(word));
    let good = says(SUCCESS) || words.contains(&"ok");
    match (negated, says(DANGER), says(WARNING), good, says(INFO)) {
        (true, false, false, true, _) => StateTone::Danger,
        (true, ..) => StateTone::Unknown,
        (_, true, ..) => StateTone::Danger,
        (_, _, true, ..) => StateTone::Warning,
        (_, _, _, true, _) => StateTone::Success,
        (_, _, _, _, true) => StateTone::Info,
        _ => StateTone::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32) {
        assert!((a - b).abs() < 1e-4, "{a} is not {b}");
    }

    #[test]
    fn a_share_is_drawn_inside_its_track() {
        close(drawn(share(120.0, 100.0)), 1.0);
        close(drawn(share(100.0, 10_000.0)), 0.01);
        assert_eq!(share(5.0, 0.0), 0.0);
        assert_eq!(share(f64::NAN, 10.0), 0.0);
    }

    #[test]
    fn a_series_below_one_fills_its_plot() {
        let max = peak([0.1, 0.2, f64::NAN]);
        close(drawn(share(0.2, max)), 1.0);
        close(drawn(share(0.1, max)), 0.5);
        assert_eq!(peak([]), 0.0);
    }

    #[test]
    fn a_state_is_read_by_whole_words() {
        for (state, tone) in [
            ("healthy", StateTone::Success),
            ("OK", StateTone::Success),
            ("leader", StateTone::Success),
            ("unhealthy", StateTone::Danger),
            ("broken", StateTone::Danger),
            ("not healthy", StateTone::Danger),
            ("leader down", StateTone::Danger),
            ("failed", StateTone::Danger),
            ("degraded", StateTone::Warning),
            ("syncing", StateTone::Warning),
            ("healthy (syncing)", StateTone::Warning),
            ("replica", StateTone::Info),
            ("no errors", StateTone::Unknown),
            ("token", StateTone::Unknown),
            ("", StateTone::Unknown),
        ] {
            assert_eq!(state_tone(state), tone, "{state}");
        }
    }
}
