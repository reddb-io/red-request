//! DonutChart and PieChart: the web's circular chart (`DonutChart.svelte`,
//! `PieChart.svelte`, `internal/CircularPlot.svelte`) on its Specs
//! (donut-chart.spec.json, pie-chart.spec.json). The figure names the chart, and its
//! actions wait in the corner; the plot draws d3's arcs from 12 o'clock, clockwise, each
//! slice edged in the canvas colour; a donut holds the total, or the slice under the pointer
//! or selected, in its center; a legend of slice toggles carries each value.
use super::chart_actions::{CHART, ChartAction, corner, data_table, in_corner};
use super::{VizTooltip, VizTooltipRow};
use crate::base::{Dialog, DialogSize, Tone, feedback};
use crate::specs::{donut_chart as spec, pie_chart};
use crate::{Appearance, Color, IconName, TextRole};
use gpui_kit::base::plot::shape::{Arc, ArcData};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, Bounds, ElementId, Hsla, InteractiveElement as _, IntoElement, ParentElement as _,
    PathBuilder, Pixels, Point, RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _,
    TestSupportExt as _, Window, canvas, div, point, px,
};
use std::cell::Cell;
use std::f32::consts::TAU;
use std::rc::Rc;

/// A circular chart's size, from its Spec: the plot's height in md controls. `Xs` draws
/// two rows, `Sm` three, `Md` six, `Lg` ten and `Xl` fourteen; omitted, the plot draws ten,
/// as the web's roomy layout does. In a narrower box the circle takes the width, and the plot
/// ends with it.
pub type CircularChartSize = spec::Size;

/// A part of a [`PieChart`] or a [`DonutChart`].
#[derive(Clone, Debug)]
pub struct ChartSlice {
    pub label: SharedString,
    pub value: f64,
    pub tone: Tone,
}

/// The web's ring: a quarter of the radius.
const DONUT_THICKNESS: f32 = 0.25;
/// `CircularPlot`'s diameter leaves 16px of the plot's shorter side.
const PLOT_MARGIN_PX: f32 = 16.;
/// The center box takes nine tenths of the hole.
const CENTER_SHARE: f32 = 0.9;
// `donutCenter`: the center's text is budgeted at 0.56em a character, at the largest size its
// role takes in any direction, and a name over its figure takes 56px.
const CENTER_CHARACTER_EM: f32 = 0.56;
const CENTER_HEADING_PX: f32 = 20.;
const CENTER_CAPTION_PX: f32 = 14.;
const CENTER_READING_PX: f32 = 56.;
/// Other slices fade to this while one is selected.
const DIMMED_OPACITY: f32 = 0.36;
/// The slice under the pointer grows by this much.
const HOVERED_SCALE: f32 = 1.035;

type SelectionChange = Rc<dyn Fn(Option<SharedString>, &mut Window, &mut App)>;

struct SliceSelection {
    category: Box<dyn Fn(&ChartSlice) -> SharedString>,
    selected: Option<String>,
    change: SelectionChange,
}

/// The parts DonutChart and PieChart share.
struct Circular {
    appearance: Appearance,
    id: ElementId,
    title: Option<SharedString>,
    description: Option<SharedString>,
    center_label: Option<SharedString>,
    slices: Vec<ChartSlice>,
    selection: Option<SliceSelection>,
    size: Option<CircularChartSize>,
    expandable: bool,
    data_table: bool,
}

impl Circular {
    fn new(appearance: &Appearance, id: &'static str, slices: Vec<ChartSlice>) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            title: None,
            description: None,
            center_label: None,
            slices,
            selection: None,
            size: None,
            expandable: true,
            data_table: true,
        }
    }

    fn linked(
        &mut self,
        id: ElementId,
        state: &super::VizSyncState,
        category: impl Fn(&ChartSlice) -> SharedString + 'static,
        change: impl Fn(Option<SharedString>, &mut Window, &mut App) + 'static,
    ) {
        self.id = id;
        self.selection = Some(SliceSelection {
            category: Box::new(category),
            selected: state.selected_category.clone(),
            change: Rc::new(change),
        });
    }
}

/// The web's `number`: grouped digits to two decimals, compact from ten thousand.
fn web_number(value: f64) -> SharedString {
    fn standard(value: f64) -> String {
        let fixed = format!("{:.2}", value.abs());
        let (whole, fraction) = fixed.split_once('.').unwrap_or((&fixed, ""));
        let mut grouped = String::new();
        for (index, digit) in whole.chars().enumerate() {
            if index > 0 && (whole.len() - index) % 3 == 0 {
                grouped.push(',');
            }
            grouped.push(digit);
        }
        let fraction = fraction.trim_end_matches('0');
        let sign = if value < 0. && fixed.trim_matches(|c| c == '0' || c == '.') != "" { "-" } else { "" };
        if fraction.is_empty() { format!("{sign}{grouped}") } else { format!("{sign}{grouped}.{fraction}") }
    }
    if value.abs() < 10_000. {
        return standard(value).into();
    }
    let (unit, suffix) = [(1e12, "T"), (1e9, "B"), (1e6, "M"), (1e3, "K")]
        .into_iter()
        .find(|(unit, _)| value.abs() >= *unit)
        .unwrap_or((1., ""));
    format!("{}{suffix}", standard(value / unit)).into()
}

/// Each slice's paint: a tone other than Neutral keeps its feedback ink; the rest take the
/// web's automatic chart palette, by label.
fn slice_colors(a: &Appearance, slices: &[ChartSlice]) -> Vec<Color> {
    let names: Vec<&str> = slices.iter().map(|slice| slice.label.as_ref()).collect();
    let (positions, count) = super::charts::automatic_chart_positions(&names);
    slices
        .iter()
        .zip(positions)
        .map(|(slice, position)| match slice.tone {
            Tone::Neutral => a.chart_color(position, count),
            tone => feedback::colors(a, tone).foreground,
        })
        .collect()
}

/// The plot's rows, as `chartHeightStyle(layout, 10, size)` reads them.
fn plot_rows(size: Option<CircularChartSize>) -> f32 {
    match size {
        Some(CircularChartSize::Xs) => 2.,
        Some(CircularChartSize::Sm) => 3.,
        Some(CircularChartSize::Md) => 6.,
        Some(CircularChartSize::Lg) | None => 10.,
        Some(CircularChartSize::Xl) => 14.,
    }
}

/// What a donut's hole has room for: the reading's name, and its figure at one of two sizes.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Center {
    title: bool,
    value: Option<TextRole>,
}

/// `donutCenter`: a figure is never cut. It takes the heading size, then the caption size,
/// then leaves the hole empty and the legend to say it. `characters` is the longest figure the
/// center may show, so pointing at a slice never changes the answer.
fn donut_center(hole: f32, characters: usize) -> Center {
    let width = |size: f32| characters as f32 * CENTER_CHARACTER_EM * size;
    let side = hole * CENTER_SHARE;
    let title = side >= CENTER_READING_PX;
    if title && width(CENTER_HEADING_PX) <= side {
        return Center { title, value: Some(TextRole::Heading) };
    }
    if width(CENTER_CAPTION_PX) <= if title { side } else { hole } {
        return Center { title, value: Some(TextRole::Caption) };
    }
    Center { title: false, value: None }
}

#[derive(Default)]
struct Local {
    /// The plot's shorter side as last drawn, before which its rows stand in.
    side: Option<f32>,
    selected: Option<SharedString>,
    expanded: bool,
    explored: bool,
    hover: Option<Hover>,
}

/// The slice under the pointer, and where the pointer is in the plot.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Hover {
    slice: usize,
    at: (f32, f32),
    size: (f32, f32),
}

/// The slice at `at` in a plot of `size`, by its distance and its angle from the center.
fn slice_at(at: (f32, f32), (width, height): (f32, f32), fractions: &[f32], thickness: Option<f32>) -> Option<usize> {
    let (x, y) = (at.0 - width / 2., at.1 - height / 2.);
    let outer = (width.min(height) - PLOT_MARGIN_PX).max(1.) / 2.;
    let inner = thickness.map_or(0., |thickness| outer * (1. - thickness));
    if !(inner..=outer).contains(&x.hypot(y)) {
        return None;
    }
    let mut turn = x.atan2(-y).rem_euclid(TAU) / TAU;
    fractions.iter().position(|fraction| {
        turn -= fraction;
        *fraction > 0. && turn < 0.
    })
}

/// The ring or pie, in `bounds`: d3's arcs, each edged by a pixel of canvas.
fn paint_slices(
    bounds: Bounds<Pixels>,
    window: &mut Window,
    fractions: &[f32],
    colors: &[Hsla],
    opacities: &[f32],
    thickness: Option<f32>,
    edge: Hsla,
    hovered: Option<usize>,
    outline: Option<(usize, Hsla)>,
) {
    let diameter = (bounds.size.width.min(bounds.size.height).as_f32() - PLOT_MARGIN_PX).max(1.);
    let outer = diameter / 2.;
    let inner = thickness.map_or(0., |thickness| outer * (1. - thickness));
    // The web strokes each slice's outline with a pixel of canvas, half of it inside.
    let arc = |scale: f32| {
        Arc::new().outer_radius(outer * scale - 0.5).inner_radius(if inner > 0. { inner * scale + 0.5 } else { 0. })
    };
    let mut angle = 0.;
    let mut boundaries = Vec::new();
    let mut spans = vec![(0., 0.); fractions.len()];
    for (index, fraction) in fractions.iter().enumerate() {
        if *fraction <= 0. {
            continue;
        }
        let end = angle + fraction * TAU;
        arc(if hovered == Some(index) { HOVERED_SCALE } else { 1. }).paint(
            &ArcData::new(&(), index, *fraction, angle, end),
            colors[index].opacity(opacities[index]),
            &bounds,
            window,
        );
        boundaries.push(angle);
        spans[index] = (angle, end);
        angle = end;
    }
    let center = bounds.center();
    if boundaries.len() < 2 {
        boundaries.clear();
    }
    for start in boundaries {
        // A pixel-wide spoke from the hole to the rim, along the slice's first edge.
        let direction = point((start).sin(), -(start).cos());
        let normal = point(direction.y * 0.5, -direction.x * 0.5);
        let at = |radius: f32, side: f32| {
            point(
                center.x + px(direction.x * radius + normal.x * side),
                center.y + px(direction.y * radius + normal.y * side),
            )
        };
        let mut spoke = PathBuilder::fill();
        spoke.move_to(at(inner, 1.));
        spoke.line_to(at(outer, 1.));
        spoke.line_to(at(outer, -1.));
        spoke.line_to(at(inner, -1.));
        spoke.close();
        if let Ok(path) = spoke.build() {
            window.paint_path(path, edge);
        }
    }
    // The slice being read is outlined in ink, over its neighbours' edges.
    let Some((index, ink)) = outline.filter(|(index, _)| fractions.get(*index).is_some_and(|fraction| *fraction > 0.))
    else {
        return;
    };
    let scale = if hovered == Some(index) { HOVERED_SCALE } else { 1. };
    let (start, end) = spans[index];
    let whole = fractions[index] >= 1.;
    let steps = ((end - start) * outer / 2.).ceil().max(2.) as usize;
    let rim = |radius: f32| {
        (0..=steps).map(move |step| {
            let angle = start + (end - start) * step as f32 / steps as f32;
            point(center.x + px(angle.sin() * radius), center.y - px(angle.cos() * radius))
        })
    };
    let outside: Vec<_> = rim(outer * scale).collect();
    let inside: Vec<_> = if inner > 0. { rim(inner * scale).collect() } else { vec![center] };
    // The web's two units of its 200 unit drawing.
    let mut stroke = PathBuilder::stroke(px(outer * scale / 50.));
    if whole {
        stroke.add_polygon(&outside, true);
        if inner > 0. {
            stroke.add_polygon(&inside, true);
        }
    } else {
        let around: Vec<_> = outside.into_iter().chain(inside.into_iter().rev()).collect();
        stroke.add_polygon(&around, true);
    }
    if let Ok(path) = stroke.build() {
        window.paint_path(path, ink);
    }
}

/// The chart's slots from its own Spec: donut-chart.spec.json for the ring,
/// pie-chart.spec.json for the pie.
fn circular_slots(size: CircularChartSize, donut: bool) -> spec::Slots {
    if donut {
        return spec::resolve(spec::Props { size });
    }
    let size = match size {
        spec::Size::Xs => pie_chart::Size::Xs,
        spec::Size::Sm => pie_chart::Size::Sm,
        spec::Size::Md => pie_chart::Size::Md,
        spec::Size::Lg => pie_chart::Size::Lg,
        spec::Size::Xl => pie_chart::Size::Xl,
    };
    let pie = pie_chart::resolve(pie_chart::Props { size });
    spec::Slots {
        description: pie.description,
        item: pie.item,
        legend: pie.legend,
        root: pie.root,
        swatch: pie.swatch,
        title: pie.title,
        toolbar: pie.toolbar,
    }
}

impl Circular {
    fn render(self, thickness: Option<f32>, window: &mut Window, cx: &mut App) -> AnyElement {
        let a = &self.appearance;
        let slots = circular_slots(self.size.unwrap_or_default(), thickness.is_some());
        let palette = a.palette();
        let local = window.use_keyed_state((self.id.clone(), "circular-chart"), cx, |_, _| Local::default());
        let label = self.title.clone().unwrap_or_default();
        let paints = slice_colors(a, &self.slices);
        let colors: Vec<Hsla> = paints.iter().map(|paint| paint.gpui()).collect();
        let hover = local.read(cx).hover.filter(|hover| hover.slice < self.slices.len());
        let keys: Vec<SharedString> = self
            .slices
            .iter()
            .map(|slice| self.selection.as_ref().map_or_else(|| slice.label.clone(), |link| (link.category)(slice)))
            .collect();
        let selected: Option<SharedString> = match &self.selection {
            Some(link) => link.selected.clone().map(Into::into),
            None => local.read(cx).selected.clone(),
        };
        let choose: SelectionChange = match &self.selection {
            Some(link) => link.change.clone(),
            None => {
                let local = local.clone();
                Rc::new(move |next, _, cx| {
                    local.update(cx, |state, cx| {
                        state.selected = next;
                        cx.notify();
                    })
                })
            }
        };
        let total: f64 = self.slices.iter().map(|slice| slice.value.max(0.)).sum();
        let fractions: Vec<f32> = self
            .slices
            .iter()
            .map(|slice| if total > 0. { (slice.value.max(0.) / total) as f32 } else { 0. })
            .collect();
        let active = selected.as_ref().and_then(|key| keys.iter().position(|k| k == key));
        // The slice under the pointer speaks before the selected one.
        let hovered = hover.map(|hover| hover.slice);
        let shown = hovered.or(active);
        let opacities: Vec<f32> = (0..self.slices.len())
            .map(|index| if shown.is_some_and(|shown| shown != index) { DIMMED_OPACITY } else { 1. })
            .collect();
        let canvas_color = palette.canvas.gpui();
        let outline = shown.map(|index| (index, palette.ink.gpui()));
        let height = a.spatial().control_height_md() * plot_rows(self.size);
        let room = super::room::offered();

        let plot = {
            let (fractions, colors, opacities) = (fractions.clone(), colors.clone(), opacities.clone());
            let side = local.read(cx).side.unwrap_or(height.as_f32());
            let hole = (side - PLOT_MARGIN_PX).max(1.) * (1. - thickness.unwrap_or(0.));
            let longest = self.slices.iter().map(|slice| slice.value).chain([total]).map(|value| web_number(value).chars().count()).max();
            let holds = donut_center(hole, longest.unwrap_or(0));
            let center = thickness.and(holds.value).map(|role| {
                let (title, value) = match shown {
                    Some(index) => (self.slices[index].label.clone(), web_number(self.slices[index].value)),
                    None if total > 0. => (self.center_label.clone().unwrap_or_else(|| "Total".into()), web_number(total)),
                    None => ("No contributions".into(), web_number(0.)),
                };
                // RadialContent: the reading's name over its figure, a small gap apart.
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .when(role == TextRole::Heading, |reading| reading.gap(a.spatial().gap_sm()))
                    .max_w_full()
                    .when(holds.title, |reading| {
                        reading.child(a.text(TextRole::Caption).text_color(palette.muted.gpui()).truncate().child(title))
                    })
                    .child(
                        a.text(role)
                            .font_weight(gpui_kit::FontWeight::MEDIUM)
                            .font_features(crate::tabular_figures())
                            .truncate()
                            .child(value),
                    )
                    .into_any_element()
            });
            let bounds = Rc::new(Cell::new(Bounds::<Pixels>::default()));
            let measured = bounds.clone();
            let sized = local.clone();
            let find = {
                let fractions = fractions.clone();
                Rc::new(move |at: Point<Pixels>| {
                    let bounds = bounds.get();
                    let at = at - bounds.origin;
                    let (at, size) = ((at.x.as_f32(), at.y.as_f32()), (bounds.size.width.as_f32(), bounds.size.height.as_f32()));
                    slice_at(at, size, &fractions, thickness).map(|slice| Hover { slice, at, size })
                })
            };
            let set_hover = {
                let local = local.clone();
                move |next: Option<Hover>, cx: &mut App| {
                    local.update(cx, |state, cx| {
                        if state.hover != next {
                            state.hover = next;
                            cx.notify();
                        }
                    })
                }
            };
            let (leave, follow, pick, choose, keys) = (set_hover.clone(), find.clone(), find, choose.clone(), keys.clone());
            let tooltip = hover.map(|hover| {
                let slice = &self.slices[hover.slice];
                let row = VizTooltipRow::new(slice.label.clone(), web_number(slice.value))
                    .detail(format!("{:.1}%", fractions[hover.slice] * 100.))
                    .swatch(paints[hover.slice]);
                VizTooltip::new(a, (self.id.clone(), "tooltip")).rows([row]).anchor(
                    hover.at.0 as f64,
                    hover.at.1 as f64,
                    hover.size.0 as f64,
                    hover.size.1 as f64,
                )
            });
            div()
                .id((self.id.clone(), "plot"))
                .test_support()
                .on_hover(move |over, _, cx| {
                    if !*over {
                        leave(None, cx);
                    }
                })
                .on_mouse_move(move |event, _, cx| set_hover(follow(event.position), cx))
                .when(hover.is_some(), |plot| plot.cursor_pointer())
                .on_click(move |event, window, cx| {
                    if let Some(hover) = pick(event.position()) {
                        choose((active != Some(hover.slice)).then(|| keys[hover.slice].clone()), window, cx);
                    }
                })
                .role(Role::Group)
                .aria_label(format!("{label} slices"))
                .relative()
                .flex()
                .items_center()
                .justify_center()
                .w_full()
                .map(|plot| match room {
                    Some(_) => plot.flex_1().min_h(height),
                    None => plot.flex_none().child(super::heatmap::fit(1., height)),
                })
                .child(
                    canvas(
                        move |now, window, cx| {
                            measured.set(now);
                            let side = Some(now.size.width.min(now.size.height).as_f32());
                            if thickness.is_some() && sized.read(cx).side != side {
                                window.on_next_frame(move |_, cx| {
                                    sized.update(cx, |state, cx| {
                                        state.side = side;
                                        cx.notify();
                                    })
                                });
                            }
                        },
                        move |bounds, (), window, _| {
                            paint_slices(bounds, window, &fractions, &colors, &opacities, thickness, canvas_color, hovered, outline)
                        },
                    )
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full(),
                )
                .children(center.map(|content| {
                    let side = hole * if holds.title { CENTER_SHARE } else { 1. };
                    div()
                        .absolute()
                        .inset_0()
                        .m_auto()
                        .flex()
                        .items_center()
                        .justify_center()
                        .overflow_hidden()
                        .size(px(side))
                        .child(content)
                }))
                .children(tooltip)
        };

        let legend = slots
            .legend
            .apply(div(), a)
            .id((self.id.clone(), "legend"))
            .test_support()
            .role(Role::Group)
            .aria_label(format!("{label} groups")).children(
            self.slices.iter().enumerate().map(|(index, slice)| {
                let pressed = active == Some(index);
                let next = (!pressed).then(|| keys[index].clone());
                let choose = choose.clone();
                slots
                    .item
                    .apply(div(), a)
                    .id((self.id.clone(), SharedString::from(format!("slice-{index}"))))
                    .test_support()
                    .role(Role::Button)
                    .aria_toggled(if pressed { gpui_kit::accesskit::Toggled::True } else { gpui_kit::accesskit::Toggled::False })
                    .cursor_pointer()
                    .border_b_2()
                    .border_color(if pressed { palette.ink.gpui() } else { gpui_kit::transparent_black() })
                    .on_click(move |_, window, cx| choose(next.clone(), window, cx))
                    .child(slots.swatch.apply(div(), a).bg(colors[index]))
                    .child(slice.label.clone())
                    .child(div().font_features(crate::tabular_figures()).child(web_number(slice.value)))
            }),
        );

        let explored = local.read(cx).explored;
        let toggle = {
            let local = local.clone();
            move |_: &mut Window, cx: &mut App| {
                local.update(cx, |state, cx| {
                    state.explored = !state.explored;
                    cx.notify();
                })
            }
        };
        let explore = self.data_table.then(|| {
            ChartAction::data((self.id.clone(), "explore"), self.slices.len(), explored).render(a, window, cx, toggle)
        });
        let data = (self.data_table && explored).then(|| {
            let rows = self.slices.iter().zip(&fractions).map(|(slice, fraction)| {
                vec![slice.label.clone(), web_number(slice.value), format!("{:.1}%", fraction * 100.).into()]
            });
            data_table(a, (self.id.clone(), "data"), crate::base::Table::new(a, ["Item", "Value", "Share"], rows.collect()))
        });

        let expanded = local.read(cx).expanded;
        let set_expanded = {
            let local = local.clone();
            move |open: bool, cx: &mut App| {
                local.update(cx, |state, cx| {
                    state.expanded = open;
                    cx.notify();
                })
            }
        };
        let maximize = (self.expandable && !label.is_empty()).then(|| {
            let open = set_expanded.clone();
            ChartAction::new((self.id.clone(), "maximize"), IconName::Maximize, "Maximize", format!("Maximize {label}"))
                .render(a, window, cx, move |_, cx| open(true, cx))
        });
        let toolbar = slots
            .toolbar
            .apply(div(), a)
            .min_h(a.spatial().control_height_sm())
            .when(self.data_table, |toolbar| toolbar.pr(corner(a)))
            .child(
                div()
                    .child(slots.title.apply_text(div(), a).child(label.clone()))
                    .children(self.description.clone().map(|text| slots.description.apply_text(div(), a).child(text))),
            )
            .children(maximize);

        let detail = (self.expandable && expanded).then(|| {
            let close = set_expanded.clone();
            Dialog::new(a, (self.id.clone(), "detail"), label.clone())
                .size(DialogSize::Wide)
                .open(true)
                .on_open_change(move |open, _, cx| close(*open, cx))
                .content(
                    div().flex().flex_col().min_w_0().child(
                        div()
                            .relative()
                            .w_full()
                            .h(a.spatial().control_height_md() * 10.)
                            .child(
                                canvas(
                                    |_, _, _| (),
                                    move |bounds, (), window, _| {
                                        paint_slices(bounds, window, &fractions, &colors, &opacities, thickness, canvas_color, None, outline)
                                    },
                                )
                                .size_full(),
                            ),
                    ),
                )
        });

        slots
            .root
            .apply(div(), a)
            .id(self.id)
            .test_support()
            .role(Role::Figure)
            .aria_label(label)
            .group(CHART)
            .relative()
            .w_full()
            .when_some(room, |root, room| root.flex_1().min_h(room))
            .child(toolbar)
            .child(plot)
            .child(legend)
            .children(data)
            .children(explore.map(in_corner))
            .children(detail)
            .into_any_element()
    }
}

macro_rules! circular_builders {
    () => {
        /// The chart's visible name and accessible label, as the web's `label`.
        pub fn title(mut self, title: impl Into<SharedString>) -> Self {
            self.inner.title = Some(title.into());
            self
        }

        /// Context, a unit or a sampling note under the name, as the web's `description`.
        pub fn description(mut self, description: impl Into<SharedString>) -> Self {
            self.inner.description = Some(description.into());
            self
        }

        /// A stable identity for the chart's own selection and views, when a window
        /// holds more than one.
        pub fn id(mut self, id: impl Into<ElementId>) -> Self {
            self.inner.id = id.into();
            self
        }

        /// The plot's height in md controls, as the web's `size`. Omitted, ten rows.
        pub fn size(mut self, size: CircularChartSize) -> Self {
            self.inner.size = Some(size);
            self
        }

        /// Offers Maximize and its expanded view; `true` by default, as the web's `expandable`.
        pub fn expandable(mut self, expandable: bool) -> Self {
            self.inner.expandable = expandable;
            self
        }

        /// Offers the values as a table, behind the corner's data button; `true` by default, as the
        /// web's `dataTable`. Turn it off where a list beside the chart already holds them.
        pub fn data_table(mut self, offered: bool) -> Self {
            self.inner.data_table = offered;
            self
        }

        /// Links the slices and legend to a VizSyncGroup by stable slice keys. The owner
        /// applies the absolute selection with `VizSyncState::set_category`.
        pub fn linked(
            mut self,
            id: impl Into<ElementId>,
            state: &super::VizSyncState,
            category: impl Fn(&ChartSlice) -> SharedString + 'static,
            change: impl Fn(Option<SharedString>, &mut Window, &mut App) + 'static,
        ) -> Self {
            self.inner.linked(id.into(), state, category, change);
            self
        }
    };
}

/// A part-to-whole ring of nonnegative contributions around its total, as the web's
/// DonutChart: a legend toggle or a slice selects one and the center reads it.
#[derive(IntoElement)]
pub struct DonutChart {
    inner: Circular,
}

impl DonutChart {
    pub fn new(appearance: &Appearance, slices: Vec<ChartSlice>) -> Self {
        Self { inner: Circular::new(appearance, "donut-chart", slices) }
    }

    circular_builders!();

    /// The center's name for the total; `Total` by default.
    pub fn center_label(mut self, label: impl Into<SharedString>) -> Self {
        self.inner.center_label = Some(label.into());
        self
    }
}

impl RenderOnce for DonutChart {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        self.inner.render(Some(DONUT_THICKNESS), window, cx)
    }
}

/// A part-to-whole pie of nonnegative contributions, as the web's PieChart.
#[derive(IntoElement)]
pub struct PieChart {
    inner: Circular,
}

impl PieChart {
    pub fn new(appearance: &Appearance, slices: Vec<ChartSlice>) -> Self {
        Self { inner: Circular::new(appearance, "pie-chart", slices) }
    }

    circular_builders!();
}

impl RenderOnce for PieChart {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        self.inner.render(None, window, cx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Scheme;
    use gpui_kit::test::TestWindowExt as _;
    use gpui_kit::{AppContext as _, Context, HeadlessAppContext, Render, WindowOptions, open_window, platform};
    use std::sync::Arc;

    struct Figure(Appearance);

    impl Render for Figure {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let slice = |label: &'static str, value| ChartSlice { label: label.into(), value, tone: Tone::Neutral };
            let donut = |id: &'static str| DonutChart::new(&self.0, vec![slice("Cloud", 1420.), slice("Edge", 360.)]).id(id).title("Share");
            div()
                .child(div().w(px(480.)).child(donut("share")))
                .child(div().w(px(200.)).child(donut("narrow").size(CircularChartSize::Xl)))
        }
    }

    /// The same answers as the web's `donutCenter`: smaller text, then none, never a cut figure.
    #[test]
    fn a_donuts_figure_is_never_cut() {
        assert_eq!(donut_center(114., 5), Center { title: true, value: Some(TextRole::Heading) });
        assert_eq!(donut_center(114., 12), Center { title: true, value: Some(TextRole::Caption) });
        assert_eq!(donut_center(51., 5), Center { title: false, value: Some(TextRole::Caption) });
        assert_eq!(donut_center(30., 5), Center { title: false, value: None });
        assert_eq!(donut_center(30., 2), Center { title: false, value: Some(TextRole::Caption) });
    }

    /// The web's figure: its name over a ten-row plot, the legend under it and the data
    /// behind the corner button; readings read as the web's numbers.
    #[test]
    fn a_donut_is_the_webs_figure_plot_legend_and_explorer() {
        assert_eq!(web_number(1420.), "1,420");
        assert_eq!(web_number(12.5), "12.5");
        assert_eq!(web_number(12_345.), "12.35K");
        assert_eq!([CircularChartSize::Xs, CircularChartSize::Sm, CircularChartSize::Md, CircularChartSize::Lg, CircularChartSize::Xl].map(|size| plot_rows(Some(size))), [2., 3., 6., 10., 14.]);

        let mut app = HeadlessAppContext::with_asset_source(platform::current_platform(true).text_system(), Arc::new(crate::Assets));
        let (handle, a) = app.update(|cx| {
            let a = Appearance::initialize(cx, Scheme::Dark);
            let figure = a.clone();
            let window = open_window(WindowOptions { show: false, focus: false, ..Default::default() }, cx, move |_, cx| {
                cx.new(|_| Figure(figure))
            });
            (window.unwrap().0, a)
        });
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            let id = || ElementId::from("share");
            let plot = window.find((id(), "plot")).bounds();
            let legend = window.find((id(), "legend")).bounds();
            let explore = window.find((id(), "explore")).bounds();
            assert_eq!(plot.size.height, a.spatial().control_height_md() * 10.);
            let narrow = window.find((ElementId::from("narrow"), "plot")).bounds();
            assert_eq!(narrow.size.height, narrow.size.width, "a narrow plot ends with its circle");
            let gap = a.spatial().gap_md();
            assert_eq!(legend.top(), plot.bottom() + gap);
            let figure = window.find("share").bounds();
            assert_eq!((explore.top(), explore.right()), (figure.top(), figure.right()));
            assert_eq!(legend.bottom(), figure.bottom(), "closed, the data takes no room");
        })
        .unwrap();
        // A quarter to the right, a quarter down: the first of three slices, then the second.
        let thirds = [0.5, 0.25, 0.25];
        assert_eq!(slice_at((190., 100.), (200., 200.), &thirds, Some(0.25)), Some(0));
        assert_eq!(slice_at((40., 160.), (200., 200.), &thirds, Some(0.25)), Some(1));
        assert_eq!(slice_at((100., 100.), (200., 200.), &thirds, Some(0.25)), None, "the hole");
        assert!(slice_at((100., 100.), (200., 200.), &thirds, None).is_some());
        app.update_window(handle, |_, window, cx| {
            window.click((ElementId::from("share"), "explore"), cx);
            window.render_frame(cx);
            assert_eq!(window.find((ElementId::from("share"), "explore")).expanded(), Some(true));
        })
        .unwrap();
    }
}
