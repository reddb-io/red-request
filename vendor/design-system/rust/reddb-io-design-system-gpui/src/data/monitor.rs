//! Dense monitoring on the same canvas, cursor and keyboard model as TimeSeries.
use super::super::chart_scale::chart_ticks;
use super::*;
use crate::{IconName, base::Button};
use gpui_kit::component::tooltip::Tooltip;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum LegendOverflow {
    #[default]
    Scroll,
    Truncate,
}
use gpui_kit::{fill, point, size};
use std::{collections::BTreeMap, time::Duration};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum MonitorView {
    #[default]
    Sparkline,
    Inspector,
    Activity,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum CountPlacement {
    #[default]
    Overlay,
    Separate,
    Only,
    Off,
}

/// Sample timestamps and the optional replay clock are epoch milliseconds.
/// Counts are exact at their own timestamps. Missing measurements remain absent.
#[derive(Clone, Default)]
pub struct MonitorOptions {
    pub view: MonitorView,
    pub unit: SharedString,
    pub title_icon: Option<IconName>,
    pub count_icon: Option<IconName>,
    pub legend_overflow: LegendOverflow,
    pub counts: BTreeMap<i64, usize>,
    pub count_label: SharedString,
    pub placement: CountPlacement,
    pub window: Option<usize>,
    pub show_pause: bool,
    pub show_time: bool,
    pub show_age: bool,
    pub now: Option<i64>,
    pub pause_labels: Option<[SharedString; 2]>,
    pub value_domain: Option<(f64, f64)>,
}

#[derive(Clone)]
struct Frame {
    lines: Vec<TimeSeriesDataset>,
    counts: BTreeMap<i64, usize>,
    times: Vec<i64>,
}

impl Frame {
    fn new(mut lines: Vec<TimeSeriesDataset>, opts: &MonitorOptions) -> Self {
        let mut counts = if opts.placement == CountPlacement::Off {
            BTreeMap::new()
        } else {
            opts.counts.clone()
        };
        if opts.placement == CountPlacement::Only && !counts.is_empty() {
            lines.clear();
        }
        let mut times: Vec<_> = lines
            .iter()
            .flat_map(|line| line.points.iter().map(|p| p.timestamp))
            .chain(counts.keys().copied())
            .collect();
        times.sort_unstable();
        times.dedup();
        let limit = opts
            .window
            .unwrap_or(if opts.view == MonitorView::Sparkline {
                31
            } else {
                usize::MAX
            })
            .max(1);
        if times.len() > limit {
            times.drain(..times.len() - limit);
            counts = counts.split_off(&times[0]);
            for line in &mut lines {
                Rc::make_mut(&mut line.points).retain(|p| p.timestamp >= times[0]);
            }
        }
        Self {
            lines,
            counts,
            times,
        }
    }
}

#[derive(Default)]
struct Playback {
    paused: bool,
    snapshot: Option<Rc<Frame>>,
    ticking: bool,
}

/// `drawing` keeps its traces this far from the plot's edges.
const TRACE_INSET: f32 = 2.;

fn age(now: i64, stamp: i64) -> i64 {
    now.saturating_sub(stamp).max(0) / 1000
}

/// `monitorScale`: a round step, and a top that closes the scale on it.
fn scale(peak: f64) -> (f64, f64) {
    let target = if peak.is_finite() { (peak / 7.).max(1.) } else { 1. };
    let magnitude = 10f64.powf(target.log10().floor());
    let step = [1., 2., 3., 5.].into_iter().find(|n| n * magnitude >= target).unwrap_or(10.) * magnitude;
    (step, (peak / step).ceil().max(3.) * step)
}

/// `monitorTicks`: round values with room for their labels: the scale's own steps when they
/// fit, or wider ones.
fn axis_ticks(domain: (f64, f64), step: f64, height: f32) -> Vec<f64> {
    let room = (height / 16.).floor().clamp(2., 7.) as usize;
    let own = (domain.1 - domain.0) / step;
    if domain.0 == 0. && own.fract() == 0. && own > 2. && own <= room as f64 {
        return (0..=own as usize).map(|index| index as f64 * step).collect();
    }
    let mut count = room;
    let mut values = chart_ticks(domain, count as f64, None);
    while values.len() - 1 > room && count > 1 {
        count -= 1;
        values = chart_ticks(domain, count as f64, None);
    }
    values
}

/// The most a square may take with its gap: they grow with the plot.
fn largest_square(plot: f32) -> f32 {
    (plot / 24.).clamp(7., 14.)
}

fn matrix(
    a: &Appearance,
    frame: Rc<Frame>,
    selected: Option<i64>,
    overlay: bool,
    plot: Pixels,
) -> impl IntoElement + Styled + use<> {
    let color = a.palette().muted.gpui();
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            let width = f32::from(bounds.size.width);
            let height = f32::from(bounds.size.height);
            if width <= 0. || height <= 0. {
                return;
            }
            let max_count = frame.counts.values().max().copied().unwrap_or(0);
            let first = frame.times[0];
            let last = *frame.times.last().unwrap();
            let target = (height / (max_count as f32 + 1.)).clamp(1., largest_square(f32::from(plot)));
            let n = ((width / target).ceil() as usize).clamp(1, 4096);
            let dx = width / n as f32;
            let pitch = dx.min(height / (max_count as f32 + 1.));
            let side = px(pitch * 0.78);
            for i in 0..n {
                let t = first as f64 + (last as f64 - first as f64) * (i as f64 + 0.5) / n as f64;
                let k = frame
                    .times
                    .partition_point(|&x| x as f64 <= t)
                    .saturating_sub(1);
                let stamp = if i + 1 == n { last } else { frame.times[k] };
                let Some(&count) = frame.counts.get(&stamp) else {
                    continue;
                };
                let ink = color.opacity(if Some(stamp) == selected {
                    1.
                } else if overlay {
                    0.23
                } else {
                    0.62
                });
                for row in 0..count.min(100_000 / n) {
                    let origin = point(
                        bounds.left() + px((i as f32 + 0.5) * dx) - side / 2.,
                        bounds.bottom() - px(row as f32 * pitch) - side,
                    );
                    window.paint_quad(fill(Bounds::new(origin, size(side, side)), ink));
                }
            }
        },
    )
    .w_full()
}

impl TimeSeries {
    /// Enables inspection, with optional pause, live age and a device count layer.
    pub fn monitor(mut self, options: MonitorOptions) -> Self {
        self.monitor = Some(options);
        self.interactive = true;
        self
    }

    pub(super) fn render_monitor(
        mut self,
        opts: MonitorOptions,
        window: &mut Window,
        cx: &mut App,
    ) -> ObservedElement<Stateful<Div>> {
        let a = &self.appearance;
        let state = window.use_keyed_state((self.id.clone(), "monitor-playback"), cx, |_, _| {
            Playback::default()
        });
        let cursor = self.cursor_state(window, cx);
        let active = shared_cursor(self.store.as_ref(), cursor.read(cx).1, cx);
        let paused = opts.show_pause && state.read(cx).paused;
        let frame = state.update(cx, |playback, _| {
            playback.paused = paused;
            if !paused && active.is_none() {
                playback.snapshot = None;
            }
            playback
                .snapshot
                .get_or_insert_with(|| {
                    Rc::new(Frame::new(std::mem::take(&mut self.datasets), &opts))
                })
                .clone()
        });
        let title = div()
            .id("monitor-title")
            .test_support()
            .flex()
            .items_center()
            .flex_none()
            .max_w(relative(0.6))
            .min_w_0()
            .gap(a.small_gap())
            .children(
                opts.title_icon
                    .map(|icon| icon.render(a.spatial().icon_size_sm())),
            )
            .child(
                a.text(TextRole::Body)
                    .min_w_0()
                    .truncate()
                    .child(self.label.clone()),
            );
        let range = Range::from_values(
            frame
                .lines
                .iter()
                .flat_map(|line| line.points.iter().filter_map(|p| p.value)),
        );
        let chart = figure(
            a,
            self.id.clone(),
            self.label.clone(),
            range.or_else(|| Range::from_values(frame.counts.values().map(|&n| n as f64))),
            false,
        );
        let Some(&start) = frame.times.first() else {
            return chart.child(title).child(empty(a));
        };
        let end = *frame.times.last().unwrap();
        let current = frame.times[cursor_index(&frame.times, active)];
        let card = opts.view == MonitorView::Sparkline;
        let height = self.height.unwrap_or_else(|| {
            let size = self.size.unwrap_or(match opts.view {
                MonitorView::Sparkline => TimeSeriesSize::Sm,
                MonitorView::Inspector => TimeSeriesSize::Md,
                MonitorView::Activity => TimeSeriesSize::Lg,
            });
            a.spatial().control_height_md() * plot_rows(size)
        });
        let measured = range.unwrap_or(Range { min: 0., max: 0. }).include_zero();
        let (step, top) = scale(measured.max);
        let range = match opts.value_domain {
            Some((min, max)) if max > min && min.is_finite() && max.is_finite() => Range { min, max },
            _ => Range { min: measured.min, max: top },
        };
        let scroll = opts.legend_overflow == LegendOverflow::Scroll;
        let header = div()
            .id("monitor-header")
            .test_support()
            .h(a.spatial().control_height_md())
            .flex_none()
            .flex()
            .min_w_0()
            .w_full()
            .items_center()
            .gap(a.small_gap())
            .child(title);
        let mut legend = div()
            .id("monitor-legend")
            .test_support()
            .flex()
            .ml_auto()
            .min_w_0()
            .items_center()
            .gap(a.small_gap())
            .when(scroll, |el| el.overflow_x_scroll())
            .when(!scroll, |el| el.overflow_hidden());
        let reading = |id: usize, icon: Option<IconName>, text: String, value: String| {
            let name = text.clone();
            div()
                .id(("reading", id))
                .min_w_0()
                .flex()
                .items_center()
                .gap(a.small_gap())
                .when(scroll, |el| el.flex_none())
                .when(!scroll, |el| el.overflow_hidden())
                .children(icon.map(|glyph| glyph.render(a.spatial().icon_size_sm())))
                .child(
                    a.text(TextRole::Caption)
                        .min_w_0()
                        .truncate()
                        .child(if icon.is_some() { value } else { text }),
                )
                .tooltip(move |window, cx| Tooltip::new(name.clone()).build(window, cx))
        };
        if !frame.counts.is_empty() {
            let value = frame
                .counts
                .get(&current)
                .map_or_else(|| "—".into(), usize::to_string);
            legend = legend.child(reading(
                frame.lines.len(),
                opts.count_icon,
                format!("{} {}", value, opts.count_label),
                value,
            ));
        }
        let read = self.read();
        let mut traces = Vec::new();
        let colors = dataset_colors(a, &frame.lines);
        for (idx, line) in frame.lines.iter().enumerate() {
            let color = colors[idx];
            let mut value = time_value_at(&line.points, current)
                .map_or_else(|| "—".to_owned(), |value| read(value).to_string());
            if card && frame.lines.len() <= 2 && !opts.unit.is_empty() {
                value = format!("{value} {}", opts.unit);
            }
            let label = format!("{} {value}", line.label);
            legend = legend.child(reading(idx, line.icon, label, value).text_color(color));
            traces.push(Trace {
                color,
                shape: line.shape,
                dashed: line.dashed,
                stroke: px(1.5),
                points: line
                    .points
                    .iter()
                    .map(|p| {
                        p.value
                            .map(|y| (time_fraction(p.timestamp, start, end), range.fraction(y)))
                    })
                    .collect(),
            });
        }
        self.datasets = frame.lines.clone();
        let mut plot = div().w_full().relative().h(height);
        let separate = !frame.counts.is_empty() && opts.placement == CountPlacement::Separate;
        let only = !frame.counts.is_empty() && opts.placement == CountPlacement::Only;
        // Each value stands on its own line, in the plot the traces are drawn in.
        let axis: Vec<(f32, SharedString)> = if card || only {
            Vec::new()
        } else {
            axis_ticks((range.min, range.max), step, f32::from(height))
                .into_iter()
                .map(|value| {
                    let rise = range.fraction(value) * (f32::from(height) - 2. * TRACE_INSET);
                    (f32::from(height) - TRACE_INSET - rise, super::super::plot::number(value).into())
                })
                .collect()
        };
        plot = plot.children(axis.iter().map(|(y, _)| {
            div().absolute().left_0().right_0().top(px(y - 0.5)).h(px(1.)).bg(a.palette().border.gpui())
        }));
        if !frame.counts.is_empty() {
            self.datasets.push(TimeSeriesDataset::new(
                opts.count_label.clone(),
                frame
                    .counts
                    .iter()
                    .map(|(&x, &n)| TimeSeriesPoint::new(x, n as f64)),
            ));
            if !separate {
                plot = plot.child(
                    matrix(a, frame.clone(), active, !only, height)
                        .absolute()
                        .top_0()
                        .left_0()
                        .h_full(),
                );
            }
        }
        if !only {
            plot = plot.child(
                drawing(
                    a,
                    false,
                    Marks::Traces {
                        traces,
                        curve: self.curve,
                        area_baseline: None,
                        area_opacity: 0.,
                    },
                )
                .h_full(),
            );
        }
        self.monitor = Some(opts.clone());
        let interaction = self
            .sample_cursor(a, start as f64, end as f64, window, cx, Some(cursor))
            .map(|p| p.0);
        let caption = || a.text(TextRole::Caption).text_color(a.palette().muted.gpui());
        let mut body = div()
            .relative()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(a.small_gap())
            .child(plot);
        if separate {
            // As tall as its squares.
            let rows = frame.counts.values().max().copied().unwrap_or(0) as f32 + 1.;
            let lane = height.min(px((rows * largest_square(f32::from(height))).ceil()));
            body = body
                .child(caption().child(opts.count_label.clone()))
                .child(matrix(a, frame.clone(), active, false, height).h(lane));
        }
        body = body.children(interaction);
        if card && frame.lines.len() > 2 {
            legend = legend.child(
                a.text(TextRole::Caption)
                    .flex_none()
                    .child(opts.unit.clone()),
            );
        }
        let mut chart = chart.child(header.child(legend));
        if !card {
            chart = chart.child(caption().child(if only { opts.count_label.clone() } else { opts.unit.clone() }));
        }
        let mut column = div().flex_1().min_w_0().flex().flex_col().gap(a.small_gap()).child(div().flex().child(body));
        if !card {
            let time = |index: i64| start + ((end - start) as f64 * index as f64 / 4.).round() as i64;
            let last = if end > start { 4 } else { 0 };
            column = column.child(
                div()
                    .flex()
                    .justify_between()
                    .children((0..=last).map(|index| caption().child(self.monitor_time(time(index))))),
            );
        }
        let labels: Vec<SharedString> = axis.iter().map(|(_, label)| label.clone()).collect();
        chart = chart.child(
            div()
                .flex()
                .gap(a.small_gap())
                .when(!axis.is_empty(), |row| {
                    row.child(
                        div()
                            .relative()
                            .flex_none()
                            .h(height)
                            .w(px(time_axes::axis_label_width(&labels)))
                            .children(axis.into_iter().map(|(y, label)| {
                                // A band around the line centres the label on it at any type size.
                                div()
                                    .absolute()
                                    .right_0()
                                    .top(px(y - 16.))
                                    .h(px(32.))
                                    .flex()
                                    .items_center()
                                    .child(caption().child(label))
                            })),
                    )
                })
                .child(column),
        );
        if opts.show_time || opts.show_age || opts.show_pause {
            let mut footer = div()
                .flex()
                .gap(a.small_gap())
                .items_center()
                .justify_between();
            if opts.show_time {
                footer = footer.child(caption().child(self.monitor_time(current)));
            }
            if opts.show_age {
                let now = opts
                    .now
                    .unwrap_or_else(|| jiff::Timestamp::now().as_millisecond());
                footer = footer.child(caption().child(format!("{}s ago", age(now, current))));
                if opts.now.is_none() && !state.read(cx).ticking {
                    state.update(cx, |s, _| s.ticking = true);
                    let weak = state.downgrade();
                    let timer = cx.background_executor().timer(Duration::from_secs(1));
                    window
                        .spawn(cx, async move |cx| {
                            timer.await;
                            let _ = cx.update(|window, cx| {
                                if let Some(state) = weak.upgrade() {
                                    state.update(cx, |s, _| s.ticking = false);
                                    window.refresh();
                                }
                            });
                        })
                        .detach();
                }
            }
            if opts.show_pause {
                let labels = opts
                    .pause_labels
                    .unwrap_or(["Pause".into(), "Resume".into()]);
                footer = footer.child(
                    Button::new(a, (self.id, "pause"), labels[paused as usize].clone()).on_click(
                        move |_, window, cx| {
                            state.update(cx, |s, _| {
                                s.paused = !s.paused;
                                if !s.paused {
                                    s.snapshot = None;
                                }
                            });
                            window.refresh();
                        },
                    ),
                );
            }
            chart = chart.child(footer);
        }
        chart
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// The same values as the web's `monitor-listing.test.ts`.
    #[test]
    fn axis_values_stay_round_at_every_height() {
        assert_eq!(scale(40.45), (10., 50.));
        assert_eq!(scale(20.), (3., 21.));
        assert_eq!(scale(0.), (1., 3.));
        assert_eq!(axis_ticks((0., 50.), 10., 280.), [0., 10., 20., 30., 40., 50.]);
        assert_eq!(axis_ticks((0., 50.), 10., 56.), [0., 20., 40.]);
        assert_eq!(axis_ticks((0., 21.), 3., 280.), [0., 3., 6., 9., 12., 15., 18., 21.]);
        assert_eq!(axis_ticks((0., 21.), 3., 56.), [0., 10., 20.]);
        assert_eq!(axis_ticks((-15., 50.), 10., 84.), [0., 20., 40.]);
        assert_eq!(axis_ticks((0., 1.), 1., 168.), [0., 0.2, 0.4, 0.6, 0.8, 1.]);
    }

    #[test]
    fn window_limits_the_union_of_lines_and_counts() {
        let lines = || {
            vec![TimeSeriesDataset::new(
                "Mbps",
                (0..60).map(|x| TimeSeriesPoint::new(x, 1.)),
            )]
        };
        let mut opts = MonitorOptions {
            counts: [(2, 3), (60, 5)].into(),
            ..Default::default()
        };
        let frame = Frame::new(lines(), &opts);
        assert_eq!(frame.times, (30..61).collect::<Vec<_>>());
        assert_eq!(frame.counts.len(), 1);
        assert_eq!(time_value_at(&frame.lines[0].points, 60), None);
        opts.placement = CountPlacement::Only;
        assert_eq!(Frame::new(lines(), &opts).times, vec![2, 60]);
        opts.placement = CountPlacement::Off;
        assert_eq!(*Frame::new(lines(), &opts).times.last().unwrap(), 59);
        assert_eq!(age(62_500, 2_000), 60);
        assert_eq!(age(1_000, 2_000), 0);
    }
}
