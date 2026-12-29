//! StateTimeline and BulletChart, the web's `StateTimeline.svelte` and `BulletChart.svelte`. The
//! other dense charts have a file each and share `dense_frame.rs`.

use super::dense_frame::{Pointer, reading_card, series_paint, signed_percent};
use super::geometry::{StateTone, state_tone};
use super::viz_frame::{VizTooltip, VizTooltipRow};
use super::viz_sync::{Linked, VizSyncStore};
use crate::base::{Tone, feedback};
use crate::viz_core::{CompactUnit, finite_domain, format_compact_number, project};
use crate::{Appearance, Color, SeriesRole};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    App, ElementId, Entity, Hsla, InteractiveElement as _, IntoElement, ParentElement, Pixels, RenderOnce, Rgba, Role, SharedString,
    StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window, div, px, relative,
};
use std::rc::Rc;

/* ── 1. StateTimeline ──────────────────────────────────────────────────── */

/// A StateTimeline's five sizes, each relative to Density (`state-timeline.spec.json`): the
/// track's height in control steps. Omitted, the track keeps its `row_height` in pixels.
pub type StateTimelineSize = crate::specs::state_timeline::Size;

/// The web's row: the label between 88px and 132px, then the track.
const STATE_LABEL_MAX: f32 = 132.;
const STATE_LABEL_MIN: f32 = 88.;
/// `gap-1.5`: between rows.
const STATE_ROW_GAP: f32 = 6.;
/// `inset-y-0.5`: a segment's inset in the track.
const STATE_SEGMENT_INSET: f32 = 2.;
/// `px-1.5`: a segment's padding around its name.
const STATE_SEGMENT_PADDING: f32 = 6.;
/// A segment names its state once it spans this share of the track (`widthPct >= 14`).
const STATE_NAMED_SHARE: f32 = 0.14;
/// The narrowest a segment draws (`Math.max(0.5, …)` percent).
const STATE_MIN_SHARE: f32 = 0.005;
/// `chartLabelSurface`: the state colour's share of the raised surface under a segment.
const STATE_SURFACE_MIX: f32 = 0.28;

#[derive(Clone, Debug)]
pub struct StateTimelineSegment {
    pub start: f64,
    pub end: f64,
    pub state: SharedString,
    /// The segment's colour family. Omitted, read from the state's words.
    pub tone: Option<Tone>,
    /// An explicit colour, ahead of the tone.
    pub color: Option<Color>,
    /// A line under the duration in the reading.
    pub detail: Option<SharedString>,
}

impl StateTimelineSegment {
    pub fn new(start: f64, end: f64, state: impl Into<SharedString>) -> Self {
        Self { start, end, state: state.into(), tone: None, color: None, detail: None }
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = Some(tone);
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    pub fn detail(mut self, detail: impl Into<SharedString>) -> Self {
        self.detail = Some(detail.into());
        self
    }
}

#[derive(Clone, Debug)]
pub struct StateTimelineRow {
    pub id: SharedString,
    pub label: SharedString,
    pub segments: Vec<StateTimelineSegment>,
}

/// A feedback tone's fill, as `--reddb-color-feedback-<tone>-fill`.
pub(super) fn feedback_fill(a: &Appearance, tone: Tone) -> Color {
    let colors = feedback::colors(a, tone);
    colors.fill.unwrap_or(colors.foreground)
}

/// `stateSegmentColor`: the explicit colour, the tone's fill, or the state's own family.
fn state_segment_color(a: &Appearance, segment: &StateTimelineSegment) -> Color {
    if let Some(color) = segment.color {
        return color;
    }
    match segment.tone {
        Some(Tone::Neutral) => a.palette().muted,
        Some(tone) => feedback_fill(a, tone),
        None => match state_tone(&segment.state) {
            StateTone::Danger => feedback_fill(a, Tone::Danger),
            StateTone::Warning => feedback_fill(a, Tone::Warning),
            StateTone::Success => feedback_fill(a, Tone::Success),
            StateTone::Info => feedback_fill(a, Tone::Info),
            StateTone::Unknown => a.series_color(SeriesRole::One),
        },
    }
}

/// `color-mix(in srgb, color share, base)`.
pub(super) fn mix_srgb(color: Hsla, share: f32, base: Hsla) -> Hsla {
    let (color, base) = (Rgba::from(color), Rgba::from(base));
    let mix = |c: f32, b: f32| c * share + b * (1. - share);
    Rgba { r: mix(color.r, base.r), g: mix(color.g, base.g), b: mix(color.b, base.b), a: 1. }.into()
}

type TimeFormat = Rc<dyn Fn(f64) -> SharedString>;

#[derive(IntoElement)]
pub struct StateTimeline {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    rows: Vec<StateTimelineRow>,
    size: Option<StateTimelineSize>,
    row_height: Pixels,
    format_time: Option<TimeFormat>,
    store: Option<Entity<VizSyncStore>>,
}

impl StateTimeline {
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>, rows: Vec<StateTimelineRow>) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: SharedString::from("State timeline"),
            rows,
            size: None,
            row_height: px(24.),
            format_time: None,
            store: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// The track's height in control steps, relative to Density. Omitted, `row_height`.
    pub fn size(mut self, size: StateTimelineSize) -> Self {
        self.size = Some(size);
        self
    }

    /// The track's height when no size is set. Defaults to 24px.
    pub fn row_height(mut self, height: Pixels) -> Self {
        self.row_height = height;
        self
    }

    /// Formats a segment's duration in the reading. Defaults to `formatCompactNumber`'s
    /// milliseconds.
    pub fn format_time(mut self, format: impl Fn(f64) -> SharedString + 'static) -> Self {
        self.format_time = Some(Rc::new(format));
        self
    }

    /// Draws the moment the charts of a group inspect across every row.
    pub fn linked(mut self, store: &Entity<VizSyncStore>) -> Self {
        self.store = Some(store.clone());
        self
    }
}

impl RenderOnce for StateTimeline {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let s = a.spatial();
        let p = a.palette();
        let slots = crate::specs::state_timeline::resolve(crate::specs::state_timeline::Props {
            size: self.size.unwrap_or_default(),
        });
        let height = match self.size {
            None => self.row_height,
            Some(StateTimelineSize::Xs) => s.control_height_xs(),
            Some(StateTimelineSize::Sm) => s.control_height_sm(),
            Some(StateTimelineSize::Md) => s.control_height_md(),
            Some(StateTimelineSize::Lg) => s.control_height_lg(),
            Some(StateTimelineSize::Xl) => s.control_height_xl(),
        };
        let pointer = Pointer::<(usize, usize)>::new(&self.id, window, cx);
        let reading = pointer.read(cx);
        let raised = p.raised.gpui();

        // Every row shares one time axis, so a gap and a later start stay visible.
        let edges: Vec<f64> = self
            .rows
            .iter()
            .flat_map(|row| row.segments.iter().flat_map(|seg| [seg.start, seg.end]))
            .collect();
        let domain = finite_domain(&edges, None);
        let cursor = Linked::new(self.store.as_ref(), &self.id, &[])
            .and_then(|link| link.time(cx))
            .filter(|time| (domain.min..=domain.max).contains(time))
            .map(|time| project(time, domain, 0., 1.) as f32);
        let ink = p.ink.gpui();
        let read = reading.as_ref().map(|(at, ..)| *at);
        let read_state = read.and_then(|(row, segment)| {
            self.rows.get(row)?.segments.get(segment).map(|segment| segment.state.clone())
        });

        let tooltip = reading.and_then(|((row, segment), at, frame)| {
            let row = self.rows.get(row)?;
            let segment = row.segments.get(segment)?;
            let duration = (segment.end - segment.start).max(0.);
            let value = self.format_time.as_ref().map_or_else(
                || SharedString::from(format_compact_number(duration, CompactUnit::DurationMs)),
                |format| format(duration),
            );
            let mut line = VizTooltipRow::new(segment.state.clone(), value).swatch(state_segment_color(a, segment));
            if let Some(detail) = &segment.detail {
                line = line.detail(detail.clone());
            }
            let card = VizTooltip::new(a, (self.id.clone(), "state-tooltip"))
                .title(row.label.clone())
                .rows([line]);
            Some(reading_card(card, at, frame))
        });

        let mut root = pointer
            .figure(slots.root.apply(div(), a).id(self.id.clone()))
            .test_support()
            .role(Role::Region)
            .aria_label(self.label)
            .gap(px(STATE_ROW_GAP));

        for (row_index, row) in self.rows.into_iter().enumerate() {
            let mut track = slots.track.apply(div(), a).relative().flex_1().min_w_0().h(height);
            for (index, segment) in row.segments.iter().enumerate() {
                let start = project(segment.start, domain, 0.0, 1.0) as f32;
                let end = project(segment.end, domain, 0.0, 1.0) as f32;
                let share = (end - start).max(STATE_MIN_SHARE);
                let color = state_segment_color(a, segment).gpui();
                let active = read == Some((row_index, index));
                let dimmed = read_state.as_ref().is_some_and(|state| *state != segment.state);
                let opacity = if dimmed { 0.35 } else if active { 1. } else { 0.88 };
                let part = slots
                    .segment
                    .apply(div(), a)
                    .id(SharedString::from(format!("state-{}-{index}", row.id)))
                    .absolute()
                    .top(px(STATE_SEGMENT_INSET))
                    .bottom(px(STATE_SEGMENT_INSET))
                    .left(relative(start))
                    .w(relative(share))
                    .px(px(STATE_SEGMENT_PADDING))
                    .bg(mix_srgb(color, STATE_SURFACE_MIX, raised))
                    .opacity(opacity)
                    .when(share * 100. >= STATE_NAMED_SHARE * 100., |seg| {
                        seg.child(div().min_w_0().truncate().child(segment.state.clone()))
                    });
                track = track.child(pointer.follow(part, move |_| Some((row_index, index))));
            }
            let track = track.children(cursor.map(|at| {
                div().absolute().top_0().bottom_0().left(relative(at)).w(px(1.)).bg(ink.opacity(0.7))
            }));
            root = root.child(
                slots
                    .row
                    .apply(div(), a)
                    .flex_row()
                    .w_full()
                    .child(
                        slots
                            .label
                            .apply(div(), a)
                            .flex_shrink(1.)
                            .min_w(px(STATE_LABEL_MIN))
                            .w(px(STATE_LABEL_MAX))
                            .child(row.label),
                    )
                    .child(track),
            );
        }
        root.children(tooltip)
    }
}

/* ── 2. BulletChart ────────────────────────────────────────────────────── */

/// A BulletChart's five sizes, each relative to Density (`bullet-chart.spec.json`): the
/// track's height in control steps, `Xs` a dense cell, `Sm` (default) the dashboard row,
/// `Md`, `Lg` and `Xl` taller tracks.
pub type BulletChartSize = crate::specs::bullet_chart::Size;

/// The web's row columns: the label between 100px and 150px, then the track, then the value.
const BULLET_LABEL_MAX: f32 = 150.;
const BULLET_LABEL_MIN: f32 = 100.;
const BULLET_VALUE_WIDTH: f32 = 72.;
/// `gap-2.5`: between the columns and between rows.
const BULLET_GAP: f32 = 10.;
/// `top-1.5 bottom-1.5`: the value bar's inset in the track.
const BULLET_BAR_INSET: f32 = 6.;
/// `top-0.5 bottom-0.5 w-0.5`: the target marker's inset and width.
const BULLET_TARGET_INSET: f32 = 2.;
/// A row the pointer is not on fades back while another is read.
const BULLET_DIMMED: f32 = 0.42;

/// One bullet row: an actual value against its target, with optional qualitative ranges.
#[derive(Clone, Debug)]
pub struct BulletItem {
    pub id: SharedString,
    pub label: SharedString,
    pub subtitle: Option<SharedString>,
    pub value: f64,
    pub target: f64,
    /// The track's end. Omitted, the largest of the value, the target, the last range and one.
    pub max: Option<f64>,
    /// Qualitative threshold stops, ascending (`[60, 85, 100]`). Omitted, half, four fifths
    /// and all of `max`.
    pub ranges: Option<[f64; 3]>,
    pub unit: CompactUnit,
    /// The value bar's colour. Omitted, the row's Series Role.
    pub color: Option<Color>,
}

impl BulletItem {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>, value: f64, target: f64) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            subtitle: None,
            value,
            target,
            max: None,
            ranges: None,
            unit: CompactUnit::Number,
            color: None,
        }
    }

    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    pub fn max(mut self, max: f64) -> Self {
        self.max = Some(max);
        self
    }

    pub fn ranges(mut self, ranges: [f64; 3]) -> Self {
        self.ranges = Some(ranges);
        self
    }

    pub fn unit(mut self, unit: CompactUnit) -> Self {
        self.unit = unit;
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// The track's end, as the web resolves it.
    fn end(&self) -> f64 {
        self.max.unwrap_or_else(|| {
            [self.value, self.target, self.ranges.map_or(0., |ranges| ranges[2]), 1.]
                .into_iter()
                .fold(f64::NEG_INFINITY, f64::max)
        })
    }
}

/// `bulletItemPercent`, as a fraction: `value` along a track ending at `max`.
fn bullet_share(value: f64, max: f64) -> f32 {
    if !max.is_finite() || max <= 0. {
        return 0.;
    }
    (value / max).clamp(0., 1.) as f32
}

#[derive(IntoElement)]
pub struct BulletChart {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    items: Vec<BulletItem>,
    size: BulletChartSize,
}

impl BulletChart {
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>, items: Vec<BulletItem>) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: SharedString::from("Bullet metrics"),
            items,
            size: BulletChartSize::Sm,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// The track's height in control steps, relative to Density. Defaults to `Sm`.
    pub fn size(mut self, size: BulletChartSize) -> Self {
        self.size = size;
        self
    }
}

impl RenderOnce for BulletChart {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let p = a.palette();
        let slots = crate::specs::bullet_chart::resolve(crate::specs::bullet_chart::Props { size: self.size });
        let pointer = Pointer::<usize>::new(&self.id, window, cx);
        let reading = pointer.read(cx);
        let read = reading.as_ref().map(|(index, ..)| *index);
        let ink = p.ink.gpui();
        let paints: Vec<Color> = self
            .items
            .iter()
            .enumerate()
            .map(|(index, item)| series_paint(a, item.color, index))
            .collect();

        let tooltip = reading.and_then(|(index, at, frame)| {
            let item = self.items.get(index)?;
            let format = |value: f64| SharedString::from(format_compact_number(value, item.unit));
            let difference = item.value - item.target;
            let actual = VizTooltipRow::new("Actual", format(item.value)).swatch(paints[index]);
            let actual = if item.target.abs() > 1e-9 {
                let percent = difference / item.target.abs() * 100.;
                actual.detail(format!("{} vs target", signed_percent(percent)))
            } else {
                actual
            };
            let mut card = VizTooltip::new(a, (self.id.clone(), "bullet-tooltip"))
                .title(item.label.clone())
                .rows([actual, VizTooltipRow::new("Target", format(item.target)).swatch(p.ink)]);
            if let Some(subtitle) = &item.subtitle {
                card = card.subtitle(subtitle.clone());
            }
            Some(reading_card(card, at, frame))
        });

        let mut root = pointer
            .figure(slots.root.apply(div(), a).id(self.id.clone()))
            .test_support()
            .role(Role::Region)
            .aria_label(self.label)
            .gap(px(BULLET_GAP));

        for (index, item) in self.items.into_iter().enumerate() {
            let max = item.end();
            let [inner, middle, outer] = item.ranges.unwrap_or([max * 0.5, max * 0.8, max]);
            // The web's track clips its layers to its rounding; GPUI's clip is square, so each
            // layer takes the track's corners where it meets them.
            let radius = a.choice_radius();
            let band = |stop: f64, alpha: f32| {
                let share = bullet_share(stop, max);
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .left_0()
                    .w(relative(share))
                    .rounded_l(radius)
                    .when(share >= 1., |band| band.rounded_r(radius))
                    .bg(ink.opacity(alpha))
            };
            let track = slots
                .track
                .apply(div(), a)
                .relative()
                .flex_1()
                .min_w_0()
                .child(band(outer, 0.08))
                .child(band(middle, 0.12))
                .child(band(inner, 0.18))
                .child(
                    div()
                        .absolute()
                        .top(px(BULLET_BAR_INSET))
                        .bottom(px(BULLET_BAR_INSET))
                        .left_0()
                        .w(relative(bullet_share(item.value, max)))
                        .rounded_r(radius)
                        .bg(paints[index].gpui()),
                )
                // `left: calc(target% - 1px)`: a 2px marker centred on the target.
                .child(
                    div()
                        .absolute()
                        .top(px(BULLET_TARGET_INSET))
                        .bottom(px(BULLET_TARGET_INSET))
                        .left(relative(bullet_share(item.target, max)))
                        .w_0()
                        .child(
                            div()
                                .absolute()
                                .top_0()
                                .bottom_0()
                                .left(px(-BULLET_TARGET_INSET / 2.))
                                .w(px(BULLET_TARGET_INSET))
                                .rounded_full()
                                .bg(ink),
                        ),
                );
            let heading = div()
                .flex()
                .flex_col()
                .flex_shrink(1.)
                .min_w(px(BULLET_LABEL_MIN))
                .w(px(BULLET_LABEL_MAX))
                .child(slots.label.apply_text(div(), a).child(item.label.clone()))
                .when_some(item.subtitle.clone(), |heading, subtitle| {
                    heading.child(slots.subtitle.apply_text(div(), a).child(subtitle))
                });
            let value = slots
                .value
                .apply(div(), a)
                .flex_none()
                // `text-end` in a flex slot: the value's line ends at the column's end.
                .justify_end()
                .w(px(BULLET_VALUE_WIDTH))
                .child(format_compact_number(item.value, item.unit));
            let dimmed = read.is_some_and(|read| read != index);
            let row = div()
                .id(SharedString::from(format!("bullet-{}", item.id)))
                .flex()
                .flex_row()
                .items_center()
                .gap(px(BULLET_GAP))
                .w_full()
                .min_w_0()
                .when(dimmed, |row| row.opacity(BULLET_DIMMED))
                .child(heading)
                .child(track)
                .child(value);
            root = root.child(pointer.follow(row, move |_| Some(index)));
        }
        root.children(tooltip)
    }
}

#[cfg(test)]
mod bullet_tests {
    use super::*;

    /// The web's track: it ends at `max`, else at the largest of the value, the target, the
    /// last range and one, and every mark is clamped to it.
    #[test]
    fn a_bullet_track_ends_where_the_web_resolves_it() {
        assert_eq!(BulletItem::new("a", "P99", 10., 20.).end(), 20.);
        assert_eq!(BulletItem::new("a", "P99", 0.2, 0.5).end(), 1.);
        assert_eq!(BulletItem::new("a", "P99", 10., 20.).ranges([5., 15., 30.]).end(), 30.);
        assert_eq!(BulletItem::new("a", "P99", 10., 20.).max(12.).end(), 12.);
        assert_eq!(bullet_share(10., 20.), 0.5);
        assert_eq!(bullet_share(30., 20.), 1.);
        assert_eq!(bullet_share(10., 0.), 0.);
    }
}
