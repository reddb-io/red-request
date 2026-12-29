//! DumbbellChart: a value before and after, on one axis, as the web's `DumbbellChart.svelte`.
use super::charts_dense::feedback_fill;
use super::dense_frame::{DUMBBELL_DOTS, DenseChartSize, Format, Pointer, figure, formatter, name, reading_card, signed_percent};
use super::{VizTooltip, VizTooltipRow};
use crate::base::Tone;
use crate::viz_core::{CompactUnit, finite_domain, project};
use crate::{Appearance, TextRole};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    App, Div, ElementId, FontWeight, Hsla, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, Role,
    SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window, div, px, relative,
};
use std::rc::Rc;

/// The label's column and the change's, as the web's grid.
const LABEL_MAX: f32 = 148.;
const LABEL_MIN: f32 = 100.;
const CHANGE_WIDTH: f32 = 68.;
const COLUMN_GAP: f32 = 10.;
/// The room at each end of the axis that keeps the outermost dots on it.
const EDGE: f64 = 0.04;
/// A change too small to see keeps this share of the axis.
const SHORTEST: f32 = 0.005;

#[derive(Clone, Debug, Default)]
pub struct DumbbellItem {
    pub id: SharedString,
    pub label: SharedString,
    pub before: f64,
    pub after: f64,
}

impl DumbbellItem {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>, before: f64, after: f64) -> Self {
        Self { id: id.into(), label: label.into(), before, after }
    }

    /// The change in percent of where it started, or `None` when it started at zero.
    fn change(&self) -> Option<f64> {
        (self.before.abs() > 1e-9).then(|| (self.after - self.before) / self.before.abs() * 100.)
    }
}

/// Paired before and after values on one shared axis: an open dot where it was, a filled one
/// where it is, green when the change is an improvement and red when it is not.
#[derive(IntoElement)]
pub struct DumbbellChart {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    items: Vec<DumbbellItem>,
    before_label: SharedString,
    after_label: SharedString,
    lower_is_better: bool,
    unit: CompactUnit,
    format: Option<Format>,
    size: DenseChartSize,
}

impl DumbbellChart {
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>, items: Vec<DumbbellItem>) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: "Before vs after comparison".into(),
            items,
            before_label: "Before".into(),
            after_label: "After".into(),
            lower_is_better: false,
            unit: CompactUnit::Number,
            format: None,
            size: DenseChartSize::Sm,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// Names the open dot in the legend and the reading. "Before" by default.
    pub fn before_label(mut self, label: impl Into<SharedString>) -> Self {
        self.before_label = label.into();
        self
    }

    /// Names the filled dot in the legend and the reading. "After" by default.
    pub fn after_label(mut self, label: impl Into<SharedString>) -> Self {
        self.after_label = label.into();
        self
    }

    pub fn lower_is_better(mut self, lower: bool) -> Self {
        self.lower_is_better = lower;
        self
    }

    pub fn unit(mut self, unit: CompactUnit) -> Self {
        self.unit = unit;
        self
    }

    /// Writes the values your way, in place of the `unit`.
    pub fn format(mut self, format: impl Fn(f64) -> SharedString + 'static) -> Self {
        self.format = Some(Rc::new(format));
        self
    }

    /// Each row's track and its dots, relative to Density: control steps from `Xs`, a dense list
    /// without its legend, to `Xl`. Defaults to `Sm`.
    pub fn size(mut self, size: DenseChartSize) -> Self {
        self.size = size;
        self
    }
}

/// A dot of the comparison: `ring` around `fill`.
fn dot(across: f32, ring: Hsla, fill: Hsla) -> Div {
    div().flex_none().size(px(across)).rounded_full().border_2().border_color(ring).bg(fill)
}

/// The same dot centred at a share of the axis.
fn placed(dot: Div, at: f32, across: f32) -> Div {
    dot.absolute().left(relative(at)).ml(px(-across / 2.)).top(relative(0.5)).mt(px(-across / 2.))
}

impl RenderOnce for DumbbellChart {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let s = a.spatial();
        let p = a.palette();
        let dense = self.size == DenseChartSize::Xs;
        let format = formatter(self.format.clone(), self.unit);
        let (muted, canvas) = (p.muted.gpui(), p.canvas.gpui());
        let line = a.system.tokens.measure_colors(a.scheme()).muted_surface.gpui();
        let tones = [feedback_fill(a, Tone::Danger), feedback_fill(a, Tone::Success)];
        let lower = self.lower_is_better;
        let tone = |item: &DumbbellItem| {
            tones[usize::from(if lower { item.after <= item.before } else { item.after >= item.before })]
        };
        let pointer = Pointer::<usize>::new(&self.id, window, cx);
        let reading = pointer.read(cx);
        let read = reading.as_ref().map(|(index, ..)| *index);

        let tooltip = reading.and_then(|(index, at, frame)| {
            let item = self.items.get(index)?;
            let mut card = VizTooltip::new(a, (self.id.clone(), "dumbbell-tooltip")).title(item.label.clone()).rows([
                VizTooltipRow::new(self.before_label.clone(), format(item.before)).swatch(p.muted),
                VizTooltipRow::new(self.after_label.clone(), format(item.after)).swatch(tone(item)),
            ]);
            if let Some(change) = item.change() {
                let delta = item.after - item.before;
                let sign = if delta >= 0. { "+" } else { "" };
                card = card.subtitle(format!("{sign}{} ({})", format(delta), signed_percent(change)));
            }
            Some(reading_card(card, at, frame))
        });

        let mut root = pointer
            .figure(div().id(self.id.clone()))
            .test_support()
            .role(Role::Group)
            .aria_label(self.label.clone())
            .flex()
            .flex_col()
            .w_full()
            .min_w_0()
            .gap(if dense { s.gap_sm() } else { s.gap_md() });
        // A dense list has no line for its legend: the reading names both ends.
        if !dense {
            let entry = |dot: Div, text: SharedString| div().flex().items_center().gap(px(6.)).child(dot).child(text);
            let after = |tone: usize| dot(10., tones[tone].gpui(), tones[tone].gpui());
            root = root.child(
                a.text(TextRole::Caption)
                    .text_color(muted)
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(s.layout_gap_sm())
                    .child(entry(dot(10., muted, canvas), self.before_label.clone()))
                    .child(entry(after(1), format!("{} (improved)", self.after_label).into()))
                    .child(entry(after(0), format!("{} (regressed)", self.after_label).into())),
            );
        }

        // Every row shares one axis, so the line between the dots is the change itself.
        let ends: Vec<f64> = self.items.iter().flat_map(|item| [item.before, item.after]).collect();
        let domain = finite_domain(&ends, None);
        let track = self.size.track(a);
        let across = self.size.of(DUMBBELL_DOTS);
        let thick = across / 5.;
        for (index, item) in self.items.into_iter().enumerate() {
            let [before, after] = [item.before, item.after].map(|value| project(value, domain, EDGE, 1. - EDGE) as f32);
            let color = tone(&item).gpui();
            let change = item.change().map_or_else(|| format(item.after), |change| signed_percent(change).into());
            let row = div()
                .id(SharedString::from(format!("dumbbell-{}", item.id)))
                .test_support()
                .flex()
                .items_center()
                .gap(px(COLUMN_GAP))
                .w_full()
                .min_w_0()
                .when(read.is_some_and(|read| read != index), |row| row.opacity(0.38))
                .child(name(a, TextRole::Caption, item.label).flex_shrink(1.).min_w(px(LABEL_MIN)).w(px(LABEL_MAX)))
                .child(
                    div()
                        .relative()
                        .flex_1()
                        .min_w_0()
                        .h(track)
                        .child(div().absolute().left_0().right_0().top(relative(0.5)).h(px(1.)).bg(line))
                        .child(
                            div()
                                .absolute()
                                .top(relative(0.5))
                                .mt(px(-thick / 2.))
                                .h(px(thick))
                                .left(relative(before.min(after)))
                                .w(relative((after - before).abs().max(SHORTEST)))
                                .bg(color),
                        )
                        .child(placed(dot(across, muted, canvas), before, across))
                        .child(placed(dot(across + 2., canvas, color), after, across + 2.)),
                )
                .child(
                    figure(a, TextRole::Caption)
                        .flex_none()
                        .w(px(CHANGE_WIDTH))
                        .flex()
                        .justify_end()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.ink.gpui())
                        .child(change),
                );
            root = root.child(pointer.follow(row, move |_| Some(index)));
        }
        root.children(tooltip)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_change_is_read_in_percent_of_where_it_started() {
        assert_eq!(DumbbellItem::new("a", "P99", 80., 40.).change(), Some(-50.));
        assert_eq!(DumbbellItem::new("a", "P99", -10., -5.).change(), Some(50.));
        assert_eq!(DumbbellItem::new("a", "P99", 0., 5.).change(), None);
        assert_eq!(signed_percent(-41.666), "-41.7%");
        assert_eq!(signed_percent(10.94), "+10.9%");
    }
}
