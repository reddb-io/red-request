use super::{FieldSize, progress::{animated_percent, measure_colors}, segments::Segments, spec_sizes::field_step};
use crate::{Appearance, base::Tone, specs::meter as spec};
use gpui_kit::{
    App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, Role,
    SharedString, StatefulInteractiveElement as _, Styled, TestSupportExt as _, Window,
    base::{LogicalStyledExt as _, ProgressIndicator, ProgressTrack},
    component::ActiveTheme as _,
    div, px, relative,
};

/// Placement of the meter's track relative to its visible reading.
#[derive(Clone, Copy, Default)]
pub enum MeterLayout {
    #[default]
    Stacked,
    Inline,
}

/// A read-only measurement over a finite range.
#[derive(IntoElement)]
pub struct Meter {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    value: f64,
    min: f64,
    max: f64,
    tone: Tone,
    layout: MeterLayout,
    size: FieldSize,
    label_hidden: bool,
    value_hidden: bool,
    format: Option<Box<dyn Fn(f64) -> SharedString>>,
    segments: Segments,
}

impl Meter {
    /// Creates a meter over 0 through 100 with a visible label and percent.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        value: f64,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            value,
            min: 0.,
            max: 100.,
            tone: Tone::Neutral,
            layout: MeterLayout::Stacked,
            size: FieldSize::default(),
            label_hidden: false,
            value_hidden: false,
            format: None,
            segments: Segments::default(),
        }
    }

    /// Sets the measurement range. Non-finite or reversed bounds are normalized.
    pub fn range(mut self, min: f64, max: f64) -> Self {
        self.min = min;
        self.max = max;
        self
    }

    /// Sets the feedback tone of the filled track.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// Shows the track alongside or beneath the reading.
    pub fn layout(mut self, layout: MeterLayout) -> Self {
        self.layout = layout;
        self
    }

    /// The size of the bar, its label and its value together, relative to Density. Defaults to `Md`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    /// Hides the visible label while keeping the accessible name.
    pub fn label_hidden(mut self, hidden: bool) -> Self {
        self.label_hidden = hidden;
        self
    }

    /// Hides the visible formatted reading while keeping `aria-valuetext` intact.
    /// Pair with `label_hidden(true)` when a composite such as `UsageMeter` renders
    /// its own header row above the track.
    pub fn value_hidden(mut self, hidden: bool) -> Self {
        self.value_hidden = hidden;
        self
    }

    /// Formats the clamped reading for display and assistive technology.
    pub fn format_value(mut self, format: impl Fn(f64) -> SharedString + 'static) -> Self {
        self.format = Some(Box::new(format));
        self
    }

    /// Draws the bar in this many equal parts, 128 at most. The reading itself stays exact.
    pub fn segments(mut self, count: usize) -> Self {
        self.segments.count = Some(count);
        self
    }

    /// How many [`Self::segments`] stand on one line. All of them by default.
    pub fn segment_columns(mut self, columns: usize) -> Self {
        self.segments.columns = Some(columns);
        self
    }
}

impl RenderOnce for Meter {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let appearance = &self.appearance.for_app(cx);
        let spacing = appearance.spatial();
        let (min, max, value, percent) = normalize(self.min, self.max, self.value);
        let text = self.format.map_or_else(
            || format!("{:.0}%", percent.round()).into(),
            |format| format(value),
        );
        let (ground, fill) = measure_colors(appearance, self.tone);
        // The Spec's bar, which is Progress's, and its reading, as on the web at each size.
        let slots = spec::resolve(spec::Props { size: field_step!(spec, self.size) });
        let thickness = slots.track.resolve_thickness(appearance).unwrap_or(px(8.));
        let shown = animated_percent(appearance, &self.id, percent as f32, window, cx);
        // A reading that crosses into another tone while it is watched swells its bar, the same
        // outset above and below, given back as a margin.
        let slide = cx.theme().motion_tokens().duration_normal;
        let id = ElementId::from((self.id.clone(), "tone"));
        let swell = super::motion::bar_swell(appearance, id, self.tone as u64, slide, window, cx).unwrap_or(1.);
        let out = thickness * ((swell - 1.) / 2.);
        let inline = matches!(self.layout, MeterLayout::Inline);
        let track = match self.segments.track(appearance, shown, thickness, out, ground, fill, cx) {
            Some(parts) => placed(parts, inline).into_any_element(),
            None => placed(slots.track.apply_styled(ProgressTrack::new(), appearance), inline)
                .h(thickness + out * 2.)
                .my(-out)
                .relative()
                .child(
                    ProgressIndicator::new()
                        .absolute()
                        .inset_s(px(0.), cx)
                        .top_0()
                        .h_full()
                        .w(relative(shown / 100.))
                        .rounded(thickness / 2.)
                        .bg(fill),
                )
                .into_any_element(),
        };
        let show_summary = !self.label_hidden || !self.value_hidden;
        let summary = show_summary.then(|| {
            div()
                .flex()
                .items_baseline()
                .justify_between()
                .gap(spacing.gap_md())
                .font_family(appearance.sans_family())
                .children(
                    (!self.label_hidden).then_some(
                        slots
                            .label
                            .apply_text(div(), appearance)
                            .min_w_0()
                            .truncate()
                            .child(self.label.clone()),
                    ),
                )
                .children(
                    (!self.value_hidden).then_some(
                        slots
                            .value
                            .apply_text(div(), appearance)
                            .flex_shrink_0()
                            .child(text.clone()),
                    ),
                )
        });
        let root = div()
            .id(self.id)
            .test_support()
            .role(Role::Meter)
            .aria_label(self.label)
            .aria_min_numeric_value(min)
            .aria_max_numeric_value(max)
            .aria_numeric_value(value)
            .aria_value(text)
            .w_full()
            .min_w_0()
            .flex();
        if inline {
            root.items_center()
                .gap(spacing.gap_md())
                .child(track)
                .children(summary.map(|row| row.flex_shrink_0()))
        } else {
            root.flex_col()
                .gap(slots.root.resolve_gap(appearance).unwrap_or_default())
                .children(summary)
                .child(track)
        }
    }
}

/// A track across the whole width, or in what its reading leaves beside it.
fn placed<T: Styled>(track: T, inline: bool) -> T {
    if inline { track.min_w_0().flex_1() } else { track.w_full() }
}

/// A finite range, the value inside it and where it stands, from 0 to 100, as the web's
/// `normalizeRange`.
pub(super) fn normalize(min: f64, max: f64, value: f64) -> (f64, f64, f64, f64) {
    let min = if min.is_finite() { min } else { 0. };
    let max = if max.is_finite() { max } else { min + 100. };
    let (min, max) = if max.is_finite() && max > min {
        (min, max)
    } else if min == f64::MAX {
        (min.next_down(), min)
    } else {
        (min, (min + 1.).max(min.next_up()))
    };
    let value = if value.is_finite() {
        value.clamp(min, max)
    } else {
        min
    };
    let span = max - min;
    let fraction = if span.is_finite() {
        (value - min) / span
    } else {
        (value / 2. - min / 2.) / (max / 2. - min / 2.)
    };
    (min, max, value, fraction * 100.)
}

#[cfg(test)]
mod tests {
    use super::normalize;

    #[test]
    fn keeps_the_reading_finite_across_the_range() {
        assert_eq!(normalize(10., 5., 12.), (10., 11., 11., 100.));
        assert_eq!(normalize(f64::NAN, 40., f64::NAN), (0., 40., 0., 0.));
        assert_eq!(normalize(-f64::MAX, f64::MAX, 0.).3, 50.);
        assert_eq!(normalize(f64::MAX, 0., f64::MAX).3, 100.);
    }
}
