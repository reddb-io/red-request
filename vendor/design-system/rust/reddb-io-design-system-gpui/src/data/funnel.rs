//! FunnelChart: connected stages, each as wide as its share of the first, the web's
//! `FunnelChart.svelte`.
use super::chart_paint::{Anchor, paint_text};
use super::dense_frame::{
    DenseChartSize, FUNNEL_STAGE_ROWS, Format, Pointer, figure, formatter, name, reading_card, series_paint, target_row,
};
use super::geometry::share;
use super::viz_sync::{Choose, Linked, VizSyncStore};
use super::{VizTooltip, VizTooltipRow};
use crate::base::parts::{own_width, quiet};
use crate::viz_core::CompactUnit;
use crate::{Appearance, Color, TextRole};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, ElementId, Entity, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _, PathBuilder, Pixels,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window, canvas, div,
    font, point, px,
};
use std::rc::Rc;

/// Under this width a figure whose stages have two lines puts the shares under their names.
const NARROW: f32 = 360.;
/// A stage this tall holds two lines beside it: its share, and the step's under it.
const TWO_LINES: f32 = 32.;

#[derive(Clone, Debug, Default)]
pub struct FunnelStage {
    pub id: SharedString,
    pub label: SharedString,
    pub value: f64,
    /// The stage's colour; its place picks a Series Role without one.
    pub color: Option<Color>,
}

impl FunnelStage {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>, value: f64) -> Self {
        Self { id: id.into(), label: label.into(), value, color: None }
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }
}

/// `buildFunnelModel`: a stage's true share of the first, which may pass one, and of the one before.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Step {
    of_top: f64,
    conversion: f64,
    drop_off: f64,
}

fn funnel_steps(values: &[f64]) -> Vec<Step> {
    let top = values.first().copied().unwrap_or(0.);
    (0..values.len())
        .map(|index| {
            let before = values[index.saturating_sub(1)];
            let conversion = if index == 0 { 100. } else { share(values[index], before) * 100. };
            Step {
                of_top: share(values[index], top),
                conversion,
                drop_off: if before > 0. { (100. - conversion).max(0.) } else { 0. },
            }
        })
        .collect()
}

/// `buildFunnelTrapezoids`: half the width of each stage's top and bottom edge. A stage flows
/// into the next one; the last keeps most of its own width.
fn funnel_edges(shares: &[f64], width: f32) -> Vec<(f32, f32)> {
    let most = ((width.max(80.) - 12.) / 2.).max(24.);
    // A stage too small to see keeps one pixel on each side of the centre.
    let half = |share: f64| (share.clamp(0., 1.) as f32 * most).max(1.);
    shares
        .iter()
        .enumerate()
        .map(|(index, share)| {
            let top = half(*share);
            (top, shares.get(index + 1).map_or((top * 0.82).max(1.), |next| half(*next)))
        })
        .collect()
}

/// Conversion or pipeline stages from the first to the last: how much of the first each one
/// keeps, and how much of the one before.
#[derive(IntoElement)]
pub struct FunnelChart {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    stages: Vec<FunnelStage>,
    unit: CompactUnit,
    format: Option<Format>,
    size: DenseChartSize,
    stage_height: Option<Pixels>,
    on_select: Option<Choose>,
    store: Option<Entity<VizSyncStore>>,
}

impl FunnelChart {
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>, stages: Vec<FunnelStage>) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: "Conversion funnel".into(),
            stages,
            unit: CompactUnit::Number,
            format: None,
            size: DenseChartSize::Md,
            stage_height: None,
            on_select: None,
            store: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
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

    /// Each stage's height, relative to Density, never under a pointer target: `Xs` and `Sm` keep
    /// one line beside the stage, its share, and leave the step's to the reading; `Lg` and `Xl`
    /// read in the body role. Defaults to `Md`.
    pub fn size(mut self, size: DenseChartSize) -> Self {
        self.size = size;
        self
    }

    /// Each stage's height, in place of the size. The pointer target sets the minimum.
    pub fn stage_height(mut self, height: Pixels) -> Self {
        self.stage_height = Some(height);
        self
    }

    /// Hears a stage the reader chooses, to inspect it or filter by it.
    pub fn on_select(mut self, select: impl Fn(SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(select));
        self
    }

    /// Filters the charts of a group by the stage the reader chooses, and fades the other stages.
    /// Choosing it again clears the filter.
    pub fn linked(mut self, store: &Entity<VizSyncStore>) -> Self {
        self.store = Some(store.clone());
        self
    }
}

fn stage_edge(row: Pixels, minimum: Pixels, scale: f32, index: usize) -> Pixels {
    let pitch = (row * scale).max((minimum * scale).ceil());
    (pitch * index as f32).round() / scale
}

impl RenderOnce for FunnelChart {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let s = a.spatial();
        let p = a.palette();
        let format = formatter(self.format.clone(), self.unit);
        let role = self.size.role();
        let row = target_row(a, self.size.of(FUNNEL_STAGE_ROWS), self.stage_height);
        let scale = window.scale_factor();
        let minimum = s.target_min();
        let edge = move |i| stage_edge(row, minimum, scale, i);
        let stage_height = |i: usize| edge(i + 1) - edge(i);
        let two_lines = match self.stage_height {
            Some(height) => height.as_f32() >= TWO_LINES,
            None => !matches!(self.size, DenseChartSize::Xs | DenseChartSize::Sm),
        };
        let width = own_width(&self.id, window, cx);
        let narrow = two_lines && width.read(cx).is_some_and(|width| width.as_f32() < NARROW);
        let steps = funnel_steps(&self.stages.iter().map(|stage| stage.value).collect::<Vec<_>>());
        let paints: Vec<Color> = self.stages.iter().enumerate().map(|(index, stage)| series_paint(a, stage.color, index)).collect();
        let pointer = Pointer::<usize>::new(&self.id, window, cx);
        let reading = pointer.read(cx);
        let link = Linked::new(self.store.as_ref(), &self.id, &[]);
        let category = link.as_ref().and_then(|link| link.category(cx));
        let chosen: Rc<[bool]> = self.stages.iter().map(|stage| category.as_ref() == Some(&stage.id)).collect();
        // The stage under the pointer, or the group's.
        let pointed = reading.as_ref().map(|(index, ..)| *index);
        let read = pointed.or_else(|| chosen.iter().position(|chosen| *chosen));
        let fades = read.is_some() || category.is_some();
        let dimmed = move |index: usize| fades && read != Some(index);
        let on_select = Linked::choose(link.as_ref(), self.on_select.clone());

        let tooltip = reading.and_then(|(index, at, frame)| {
            let (stage, step) = (self.stages.get(index)?, steps.get(index)?);
            let mut conversion = VizTooltipRow::new("Step conversion", format!("{:.1}%", step.conversion));
            if step.drop_off > 0. {
                conversion = conversion.detail(format!("−{:.1}% drop", step.drop_off));
            }
            let volume = VizTooltipRow::new("Volume", format(stage.value))
                .detail(format!("{:.1}% of total", step.of_top * 100.))
                .swatch(paints[index]);
            let card = VizTooltip::new(a, (self.id.clone(), "funnel-tooltip")).title(stage.label.clone()).rows([volume, conversion]);
            Some(reading_card(card, at, frame))
        });

        let of_top = |index: usize| SharedString::from(format!("{:.1}%", steps[index].of_top * 100.));
        let names = self.stages.iter().enumerate().map(|(index, stage)| {
            let content = div()
                .flex()
                .flex_col()
                .justify_center()
                .size_full()
                .min_w_0()
                .child(name(a, role, stage.label.clone()))
                .when(narrow, |content| content.child(figure(a, TextRole::Caption).text_color(p.muted.gpui()).child(of_top(index))));
            let part: AnyElement = match &on_select {
                Some(select) => {
                    let (select, id) = (select.clone(), stage.id.clone());
                    quiet(a, SharedString::from(format!("stage-{}", stage.id)), stage.label.clone(), link.as_ref().map(|_| chosen[index]), move |window, cx| {
                        select(id.clone(), window, cx);
                    })
                    .size_full()
                    .rounded(a.radius())
                    .px(s.gap_sm())
                    .child(content)
                    .into_any_element()
                }
                None => div().size_full().px(s.gap_sm()).child(content).into_any_element(),
            };
            let line = div().w_full().h(stage_height(index)).min_w_0().when(dimmed(index), |line| line.opacity(0.42)).child(part);
            pointer.follow(line, move |_| Some(index))
        });
        let names = div().flex_none().flex().flex_col().min_w_0().children(names.collect::<Vec<_>>());
        let names = if narrow {
            names.flex_shrink(1.).min_w(px(82.)).w(px(112.))
        } else if two_lines {
            names.flex_shrink(1.).min_w(px(88.)).w(px(120.))
        } else {
            names.flex_shrink(1.).min_w(px(72.)).w(px(120.))
        };

        let shares: Vec<f64> = steps.iter().map(|step| step.of_top).collect();
        let values: Vec<SharedString> = self.stages.iter().map(|stage| format(stage.value)).collect();
        let fills: Vec<_> = paints.iter().map(|paint| paint.gpui()).collect();
        let (ink, ground) = (p.ink.gpui(), p.canvas.gpui());
        let mut face = font(a.mono_family());
        face.weight = FontWeight::MEDIUM;
        face.features = crate::tabular_figures();
        let text_size = a.text_size(role);
        let silhouette = canvas(
            |_, _, _| (),
            move |bounds, (), window, _| {
                let width = bounds.size.width.as_f32();
                let centre = width / 2.;
                let at = |x: f32, y: f32| point(bounds.left() + px(x), bounds.top() + px(y));
                for (index, (top, bottom)) in funnel_edges(&shares, width).into_iter().enumerate() {
                    let faded = if dimmed(index) { 0.36 } else { 1. };
                    let (y0, y1) = (edge(index).as_f32(), edge(index + 1).as_f32());
                    let outline = |mut path: PathBuilder| {
                        path.move_to(at(centre - top, y0));
                        path.line_to(at(centre + top, y0));
                        path.line_to(at(centre + bottom, y1));
                        path.line_to(at(centre - bottom, y1));
                        path.close();
                        path.build().ok()
                    };
                    if let Some(path) = outline(PathBuilder::fill()) {
                        window.paint_path(path, fills[index].opacity(faded));
                    }
                    let focused = read == Some(index);
                    if let Some(path) = outline(PathBuilder::stroke(px(if focused { 1.75 } else { 1.5 }))) {
                        window.paint_path(path, if focused { ink } else { ground });
                    }
                    let text = &values[index];
                    let run = gpui_kit::TextRun { len: text.len(), font: face.clone(), color: ink, ..Default::default() };
                    let long = window.text_system().shape_line(text.clone(), text_size, &[run], None).width().as_f32();
                    let (half, middle) = ((top + bottom) / 2., (y0 + y1) / 2.);
                    // A stage too narrow for its value sets it beside it, at the end of a short leader.
                    let (x, anchor, color) = if half * 2. >= long + 16. {
                        (centre, Anchor::Middle, ground)
                    } else {
                        let start = centre + half + 3.;
                        let x = (start + 13.).min((start + 4.).max(width - long - 4.));
                        let mut leader = PathBuilder::stroke(px(1.25));
                        leader.move_to(at(start, middle));
                        leader.line_to(at((start + 2.).max(x - 3.), middle));
                        if let Ok(path) = leader.build() {
                            window.paint_path(path, fills[index].opacity(0.8 * faded));
                        }
                        (x, Anchor::Start, ink)
                    };
                    paint_text(window, &face, text_size, text, at(x, middle), anchor, true, color.opacity(faded), None);
                }
            },
        )
        .absolute()
        .size_full();
        let hits = self.stages.iter().enumerate().map(|(index, stage)| {
            let hit = div()
                .id(SharedString::from(format!("hit-{}", stage.id)))
                .test_support()
                .absolute()
                .left_0()
                .w_full()
                .top(edge(index))
                .h(stage_height(index))
                .when_some(on_select.clone(), |hit, select| {
                    let id = stage.id.clone();
                    hit.cursor_pointer().on_click(move |_, window, cx| select(id.clone(), window, cx))
                });
            pointer.follow(hit, move |_| Some(index))
        });
        let funnel = div()
            .id("funnel")
            .test_support()
            .relative()
            .flex_1()
            .min_w_0()
            .h(edge(self.stages.len().max(1)))
            .rounded(a.radius())
            .overflow_hidden()
            .bg(p.sunken.gpui())
            .child(silhouette)
            .children(hits.collect::<Vec<_>>());

        let root = pointer
            .figure(div().id(self.id.clone()))
            .test_support()
            .role(Role::Group)
            .aria_label(self.label.clone())
            .flex()
            .items_start()
            .gap(s.gap_md())
            .w_full()
            .min_w_0()
            .child(names)
            .child(funnel)
            .when(!narrow, |root| {
                root.child(div().flex_none().w(px(if two_lines { 76. } else { 52. })).flex().flex_col().children((0..self.stages.len()).map(
                    |index| {
                        let line = Appearance::whole_line(a.text_size(TextRole::Caption), a.tight_line_height());
                        figure(a, TextRole::Caption)
                            .line_height(line)
                            .h(stage_height(index))
                            .flex()
                            .flex_col()
                            .items_end()
                            .justify_center()
                            .when(dimmed(index), |line| line.opacity(0.42))
                            .child(
                                div()
                                    .text_size(a.text_size(role))
                                    .line_height(line)
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(p.ink.gpui())
                                    .child(of_top(index)),
                            )
                            .when(two_lines, |line| {
                                line.child(div().text_color(p.muted.gpui()).child(format!("step {:.0}%", steps[index].conversion)))
                            })
                    },
                )))
            })
            .children(tooltip);
        crate::base::parts::measured(root, width)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adjacent_stages_keep_the_minimum_hit_area_at_fractional_scales() {
        let edges = [0, 1, 2, 3].map(|i| (stage_edge(px(24.), px(24.), 1.2, i) * 1.2).round());
        assert_eq!(edges, [px(0.), px(29.), px(58.), px(87.)]);
        assert_eq!(stage_edge(px(41.6), px(24.), 1., 2), px(83.));
    }

    /// `viz-core.test.ts` holds the same numbers.
    #[test]
    fn a_stage_prints_its_true_share_and_bounds_only_its_drawing() {
        let steps = funnel_steps(&[10_000., 100., 12_000.]);
        assert_eq!(steps.iter().map(|step| step.of_top).collect::<Vec<_>>(), [1., 0.01, 1.2]);
        assert_eq!(steps[1].drop_off, 99.);
        let edges = funnel_edges(&[1., 0.01, 1.2], 1012.);
        assert_eq!(edges, [(500., 5.), (5., 500.), (500., 410.)]);
    }

    #[test]
    fn an_empty_stage_reads_as_zero() {
        let steps = funnel_steps(&[0., 5.]);
        assert_eq!(steps[1], Step { of_top: 0., conversion: 0., drop_off: 0. });
        assert!(funnel_steps(&[]).is_empty());
    }
}
