use crate::{Appearance, TextRole};
use gpui_kit::{
    Bounds, Hsla, IntoElement, ParentElement as _, PathBuilder, Pixels, Point, Styled, Window,
    canvas, div, fill, point, px, size,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Range {
    pub min: f64,
    pub max: f64,
}

impl Range {
    pub fn from_values(values: impl IntoIterator<Item = f64>) -> Option<Self> {
        let mut values = values.into_iter().filter(|value| value.is_finite());
        let first = values.next()?;
        Some(values.fold(
            Self {
                min: first,
                max: first,
            },
            |range, value| Self {
                min: range.min.min(value),
                max: range.max.max(value),
            },
        ))
    }

    pub fn include_zero(self) -> Self {
        Self {
            min: self.min.min(0.),
            max: self.max.max(0.),
        }
    }

    pub fn fraction(self, value: f64) -> f32 {
        let span = self.max - self.min;
        if span == 0. {
            return 0.5;
        }
        let fraction = if span.is_finite() {
            (value - self.min) / span
        } else {
            (value / 2. - self.min / 2.) / (self.max / 2. - self.min / 2.)
        };
        fraction.clamp(0., 1.) as f32
    }

    pub fn summary(self) -> String {
        format!("Minimum {}, maximum {}", number(self.min), number(self.max))
    }
}

pub(super) fn number(value: f64) -> String {
    let magnitude = value.abs();
    if magnitude >= 1_000_000. || (magnitude > 0. && magnitude < 0.01) {
        format!("{value:.2e}")
    } else {
        format!("{value:.2}")
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_owned()
    }
}

/// The web's `formatChartNumber`: at most two decimals, trailing zeros dropped, no `-0`.
pub(super) fn format_chart_number(value: f64) -> String {
    let text = format!("{value:.2}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text == "-0" { "0".to_owned() } else { text.to_owned() }
}

/// The web's `number`: at most two decimals with grouped thousands, and "12.35K" from ten
/// thousand up.
pub(super) fn format_number(value: f64) -> String {
    let round = |value: f64| format_chart_number((value * 100.).round() / 100.);
    if !value.is_finite() {
        return if value.is_nan() { "NaN".into() } else if value > 0. { "∞".into() } else { "-∞".into() };
    }
    if value.abs() >= 10_000. {
        let mut step = ((value.abs().log10() / 3.) as i32).clamp(1, 4);
        // 999,999 rounds up to the next unit.
        if step < 4 && (value.abs() / 1000f64.powi(step) * 100.).round() >= 100_000. {
            step += 1;
        }
        return format!("{}{}", round(value / 1000f64.powi(step)), ["K", "M", "B", "T"][step as usize - 1]);
    }
    let text = round(value);
    let (sign, digits) = text.strip_prefix('-').map_or(("", text.as_str()), |digits| ("-", digits));
    let (whole, rest) = digits.find('.').map_or((digits, ""), |dot| digits.split_at(dot));
    match whole.len() {
        4.. => format!("{sign}{},{}{rest}", &whole[..whole.len() - 3], &whole[whole.len() - 3..]),
        _ => text,
    }
}

#[cfg(test)]
#[test]
fn numbers_read_as_the_webs() {
    let read = [0., -0.001, 0.125, 1420., -1234.567, 9999.999, 12_345., 999_999., 2_500_000.].map(format_number);
    assert_eq!(read, ["0", "0", "0.13", "1,420", "-1,234.57", "10,000", "12.35K", "1M", "2.5M"]);
}

pub(super) struct Trace {
    pub shape: Option<ChartCurve>,
    pub dashed: bool,
    /// The line's width.
    pub stroke: Pixels,
    pub color: Hsla,
    pub points: Vec<Option<(f32, f32)>>,
}

/// Interpolation for line and area plots.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ChartCurve {
    /// Monotone curves through the samples, with no overshoot between neighbours.
    #[default]
    Smooth,
    /// Straight segments between samples.
    Linear,
    /// Hold the current value until the next measurement.
    Step,
}

pub(super) enum Marks {
    Traces {
        traces: Vec<Trace>,
        area_baseline: Option<f32>,
        /// The fill's opacity under the line, when `area_baseline` is set.
        area_opacity: f32,
        curve: ChartCurve,
    },
    Bars {
        /// Each column's share of its slot: 1 makes the columns touch.
        width: f32,
        /// Insets the columns 2px from the drawing's edges, like the traces.
        inset: bool,
        values: Vec<Option<f32>>,
        baseline: f32,
        color: Hsla,
    },
}

pub(super) fn drawing(
    appearance: &Appearance,
    grid: bool,
    marks: Marks,
) -> impl IntoElement + Styled + use<> {
    let grid_color = appearance.palette().border.gpui();
    let baseline_color = appearance.palette().muted.gpui();
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            if bounds.size.width <= px(0.) || bounds.size.height <= px(0.) {
                return;
            }
            if grid {
                for fraction in [0., 0.5, 1.] {
                    let start = project(bounds, 0., fraction);
                    window.paint_quad(fill(
                        Bounds::new(
                            point(start.x, (start.y - px(0.5)).max(bounds.top())),
                            size(bounds.size.width, px(1.)),
                        ),
                        grid_color,
                    ));
                }
            }
            match marks {
                Marks::Traces {
                    traces,
                    area_baseline,
                    area_opacity,
                    curve,
                } => {
                    let plot = bounds.inset(
                        px(2.)
                            .min(bounds.size.width / 2.)
                            .min(bounds.size.height / 2.),
                    );
                    for trace in traces {
                        for segment in trace
                            .points
                            .split(Option::is_none)
                            .filter(|segment| !segment.is_empty())
                        {
                            let points =
                                segment.iter().flatten().map(|&(x, y)| project(plot, x, y));
                            paint_trace(
                                window,
                                points,
                                area_baseline.map(|y| project(plot, 0., y).y),
                                trace.color,
                                area_opacity,
                                trace.shape.unwrap_or(curve),
                                trace.dashed,
                                trace.stroke,
                            );
                        }
                    }
                }
                Marks::Bars {
                    width,
                    inset,
                    values,
                    baseline,
                    color,
                } => {
                    let bounds = if inset {
                        bounds.inset(
                            px(2.)
                                .min(bounds.size.width / 2.)
                                .min(bounds.size.height / 2.),
                        )
                    } else {
                        bounds
                    };
                    let slot = bounds.size.width / values.len().max(1) as f32;
                    let width = slot * width;
                    let zero = project(bounds, 0., baseline).y;
                    if grid && baseline > 0. && baseline < 1. {
                        window.paint_quad(fill(
                            Bounds::new(
                                point(bounds.left(), zero - px(0.5)),
                                size(bounds.size.width, px(1.)),
                            ),
                            baseline_color,
                        ));
                    }
                    for (index, value) in values.into_iter().enumerate() {
                        let Some(value) = value else { continue };
                        let y = project(bounds, 0., value).y;
                        if y != zero {
                            window.paint_quad(fill(
                                Bounds::new(
                                    point(
                                        bounds.left() + slot * index as f32 + (slot - width) / 2.,
                                        y.min(zero),
                                    ),
                                    size(width, (y - zero).abs()),
                                ),
                                color,
                            ));
                        }
                    }
                }
            }
        },
    )
    .w_full()
}

fn project(bounds: Bounds<Pixels>, x: f32, y: f32) -> Point<Pixels> {
    point(
        bounds.left() + bounds.size.width * x,
        bounds.bottom() - bounds.size.height * y,
    )
}

pub(super) fn paint_trace(
    window: &mut Window,
    mut points: impl Iterator<Item = Point<Pixels>>,
    baseline: Option<Pixels>,
    color: Hsla,
    area_opacity: f32,
    curve: ChartCurve,
    dashed: bool,
    stroke: Pixels,
) {
    let Some(first) = points.next() else { return };
    let Some(second) = points.next() else {
        window.paint_quad(fill(
            Bounds::new(
                point(first.x - px(1.5), first.y - px(1.5)),
                size(px(3.), px(3.)),
            ),
            color,
        ));
        return;
    };
    let mut line = PathBuilder::stroke(stroke);
    if dashed {
        line = line.dash_array(&[px(4.), px(3.)]);
    }
    let mut area = baseline.map(|y| {
        let mut path = PathBuilder::fill();
        path.move_to(point(first.x, y));
        path
    });
    line.move_to(first);
    if let Some(area) = area.as_mut() {
        area.line_to(first);
    }
    let mut previous = None;
    let mut last = first;
    let mut points = std::iter::once(second).chain(points).peekable();
    while let Some(current) = points.next() {
        let controls = match curve {
            ChartCurve::Smooth => curve_controls(previous, last, current, points.peek().copied()),
            ChartCurve::Linear | ChartCurve::Step => None,
        };
        for path in std::iter::once(&mut line).chain(area.as_mut()) {
            if let Some((a, b)) = controls {
                path.cubic_bezier_to(current, a, b);
            } else {
                if curve == ChartCurve::Step {
                    path.line_to(point(current.x, last.y));
                }
                path.line_to(current);
            }
        }
        previous = Some(last);
        last = current;
    }
    if let Some((mut area, y)) = area.zip(baseline) {
        area.line_to(point(last.x, y));
        area.close();
        if let Ok(path) = area.build() {
            window.paint_path(path, color.opacity(area_opacity));
        }
    }
    if let Ok(path) = line.build() {
        window.paint_path(path, color);
    }
}

/// One series of the web TimeSeries: a two-pixel line along `upper` and, for an area, a fill
/// down to `lower` (the baseline, or the top of the series stacked below) at `opacity`. A
/// lone sample is the web's dot, 1.75 times the line's width in radius.
pub(super) fn paint_band(
    window: &mut Window,
    upper: impl Iterator<Item = Point<Pixels>>,
    fill_to: Option<(Vec<Point<Pixels>>, f32)>,
    color: Hsla,
    curve: ChartCurve,
    dashed: bool,
) {
    let upper: Vec<_> = upper.collect();
    let [first, ..] = upper.as_slice() else { return };
    if upper.len() == 1 {
        let radius = px(3.5);
        window.paint_quad(
            fill(Bounds::new(point(first.x - radius, first.y - radius), size(radius * 2., radius * 2.)), color)
                .corner_radii(radius),
        );
        return;
    }
    // `backwards` runs right to left (an area's lower edge): the curve is computed on the
    // mirrored points, where time increases, and mirrored back.
    let trace = |path: &mut PathBuilder, points: &[Point<Pixels>], start: bool, backwards: bool| {
        if start {
            path.move_to(points[0]);
        } else {
            path.line_to(points[0]);
        }
        let flip = |p: Point<Pixels>| if backwards { point(-p.x, p.y) } else { p };
        for index in 1..points.len() {
            let (last, current) = (points[index - 1], points[index]);
            let controls = match curve {
                ChartCurve::Smooth => curve_controls(
                    index.checked_sub(2).map(|before| flip(points[before])),
                    flip(last),
                    flip(current),
                    points.get(index + 1).copied().map(flip),
                )
                .map(|(a, b)| (flip(a), flip(b))),
                ChartCurve::Linear | ChartCurve::Step => None,
            };
            if let Some((a, b)) = controls {
                path.cubic_bezier_to(current, a, b);
            } else {
                if curve == ChartCurve::Step {
                    path.line_to(point(current.x, last.y));
                }
                path.line_to(current);
            }
        }
    };
    if let Some((mut lower, opacity)) = fill_to {
        let mut area = PathBuilder::fill();
        trace(&mut area, &upper, true, false);
        lower.reverse();
        trace(&mut area, &lower, false, true);
        area.close();
        if let Ok(path) = area.build() {
            window.paint_path(path, color.opacity(opacity));
        }
    }
    let mut line = PathBuilder::stroke(px(2.));
    if dashed {
        line = line.dash_array(&[px(4.), px(3.)]);
    }
    trace(&mut line, &upper, true, false);
    if let Ok(path) = line.build() {
        window.paint_path(path, color);
    }
}

fn curve_controls(
    previous: Option<Point<Pixels>>,
    start: Point<Pixels>,
    end: Point<Pixels>,
    next: Option<Point<Pixels>>,
) -> Option<(Point<Pixels>, Point<Pixels>)> {
    let width = (end.x - start.x).as_f32() as f64;
    if width <= 0. {
        return None;
    }
    let rise = (end.y - start.y).as_f32() as f64;
    let slope = rise / width;
    let left = previous.map(|point| tangent(point, start, end));
    let right = next.map(|point| tangent(start, end, point));
    let left = left.unwrap_or_else(|| (3. * slope - right.unwrap_or(slope)) / 2.);
    let right = right.unwrap_or((3. * slope - left) / 2.);
    let step = width / 3.;
    let low = start.y.min(end.y);
    let high = start.y.max(end.y);
    Some((
        point(
            start.x + px(step as f32),
            (start.y + px((left * step) as f32)).clamp(low, high),
        ),
        point(
            end.x - px(step as f32),
            (end.y - px((right * step) as f32)).clamp(low, high),
        ),
    ))
}

// Steffen's monotone tangent, weighted by the adjacent time intervals.
fn tangent(before: Point<Pixels>, at: Point<Pixels>, after: Point<Pixels>) -> f64 {
    let left_width = (at.x - before.x).as_f32() as f64;
    let right_width = (after.x - at.x).as_f32() as f64;
    if left_width <= 0. || right_width <= 0. {
        return 0.;
    }
    let left = (at.y - before.y).as_f32() as f64 / left_width;
    let right = (after.y - at.y).as_f32() as f64 / right_width;
    if left * right <= 0. {
        return 0.;
    }
    let weighted = (left * right_width + right * left_width) / (left_width + right_width);
    left.signum() * (2. * left.abs().min(right.abs())).min(weighted.abs())
}

pub(super) fn empty(appearance: &Appearance) -> impl IntoElement + Styled + use<> {
    div().w_full().flex().items_center().justify_center().child(
        appearance
            .text(TextRole::Caption)
            .text_color(appearance.palette().muted.gpui())
            .child("No samples"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smooth_curve_preserves_local_extrema_with_irregular_and_duplicate_times() {
        let samples = [(0., 2.), (8., 5.), (9., 12.), (17., 12.), (22., 4.)]
            .map(|(x, y)| point(px(x), px(y)));
        for (index, segment) in samples.windows(2).enumerate() {
            let [start, end] = [segment[0], segment[1]];
            let previous = index.checked_sub(1).map(|index| samples[index]);
            let next = samples.get(index + 2).copied();
            let (a, b) = curve_controls(previous, start, end, next).unwrap();
            assert!(start.x < a.x && a.x < b.x && b.x < end.x);
            let range = start.y.min(end.y)..=start.y.max(end.y);
            assert!(range.contains(&a.y) && range.contains(&b.y));
        }
        let (a, b) =
            curve_controls(Some(samples[1]), samples[2], samples[3], Some(samples[4])).unwrap();
        assert_eq!(a.y, samples[2].y);
        assert_eq!(b.y, samples[3].y);
        let same_time = point(samples[2].x, samples[4].y);
        assert!(curve_controls(None, samples[2], same_time, None).is_none());
        let (a, _) = curve_controls(Some(same_time), samples[2], samples[3], None).unwrap();
        assert_eq!(a.y, samples[2].y);
    }

    #[test]
    fn domains_ignore_missing_samples_and_handle_signed_and_extreme_values() {
        assert!(Range::from_values([f64::NAN, f64::INFINITY]).is_none());
        let signed = Range::from_values([-8., 4., f64::NAN])
            .unwrap()
            .include_zero();
        assert_eq!(signed.fraction(0.), 2. / 3.);
        assert_eq!(Range::from_values([3., 3.]).unwrap().fraction(3.), 0.5);
        let extremes = Range::from_values([-f64::MAX, f64::MAX]).unwrap();
        assert_eq!(extremes.fraction(-f64::MAX), 0.);
        assert_eq!(extremes.fraction(0.), 0.5);
        assert_eq!(extremes.fraction(f64::MAX), 1.);
        assert_eq!(number(12.5), "12.5");
    }
}
