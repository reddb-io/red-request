//! The web's `internal/VisualizationFrame`: the title, the drawing in its scrolling stage, the
//! legend and the data table behind its corner button that Radar, Sankey, Scatter, Quadrant and the diagrams share. Each
//! of them turns its data into a [`Scene`]; the frame paints it, inspects its marks with the
//! pointer and the keyboard, and keeps the selection.
pub(super) use crate::base::parts::refusal;
use super::chart_actions::{CHART, ChartAction, corner, in_corner};
use super::scene::{Pen, Scene, View};
use super::{VizTooltip, VizTooltipRow};
use crate::{Appearance, Color, TextRole};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, Bounds, ElementId, Entity, FontWeight, Hsla, InteractiveElement as _, IntoElement,
    ParentElement as _, PathBuilder, Pixels, Role, SharedString, StatefulInteractiveElement as _, Styled as _,
    TestSupportExt as _, Window, accesskit::Toggled, canvas, div, point, px,
};
use std::cell::Cell;
use std::rc::Rc;

/// A drawing's height in md controls, relative to Density: four rows, six, ten, fourteen or twenty.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum VisualizationSize {
    Xs,
    Sm,
    Md,
    #[default]
    Lg,
    Xl,
}

impl VisualizationSize {
    pub(super) fn rows(self) -> f32 {
        match self {
            Self::Xs => 4.,
            Self::Sm => 6.,
            Self::Md => 10.,
            Self::Lg => 14.,
            Self::Xl => 20.,
        }
    }

    /// How large a figure draws its rows when its content decides the height.
    pub(super) fn scale(self) -> f32 {
        match self {
            Self::Xs => 0.7,
            Self::Sm => 0.8,
            Self::Md => 0.9,
            Self::Lg => 1.,
            Self::Xl => 1.25,
        }
    }

    /// The web's `visualizationRow`: a row that holds one line of text, for one md control.
    pub(super) fn row(self, unit: f32) -> f32 {
        (unit * 1.125 * self.scale()).max(18.)
    }
}

/// A caption's average character in a drawing, in pixels: the interface face and the code face.
pub(super) const CAPTION_CHARACTER: f32 = 6.6;
pub(super) const CODE_CHARACTER: f32 = 7.3;

/// The md controls a figure as tall as its content takes before it scrolls.
const MOST: f32 = 20.;

/// One line of the "Explore data" table.
pub(super) struct Row {
    pub id: SharedString,
    pub label: SharedString,
    pub value: SharedString,
    pub description: Option<SharedString>,
}

/// One entry of the legend.
pub(super) struct Entry {
    pub id: SharedString,
    pub label: SharedString,
    pub paint: Color,
}

/// The room a drawing has, and what is under inspection.
pub(super) struct Stage {
    pub width: f32,
    pub height: f32,
    /// One md control, in pixels.
    pub unit: f32,
    pub hovered: Option<SharedString>,
    pub selected: SharedString,
}

/// What a component gives its frame: the drawing, its table and its legend.
pub(super) struct Drawn {
    pub scene: Rc<dyn Fn(&Stage) -> Scene>,
    pub rows: Vec<Row>,
    pub legend: Vec<Entry>,
}

pub(super) type SelectedChange = Rc<dyn Fn(SharedString, &mut Window, &mut App)>;

/// The properties every framed visualization shares.
pub(super) struct Frame {
    pub appearance: Appearance,
    pub id: ElementId,
    pub label: SharedString,
    pub description: Option<SharedString>,
    pub width: Option<Pixels>,
    pub height: Option<Pixels>,
    pub size: VisualizationSize,
    pub selected: Option<SharedString>,
    pub on_selected_change: Option<SelectedChange>,
    pub interactive: bool,
    pub detail_href: Option<SharedString>,
    /// The narrowest the drawing gets, in md controls, before its stage scrolls.
    pub min_columns: f32,
    /// The drawing's height in md controls, instead of the size's rows.
    pub rows: Option<f32>,
    /// The height the content needs for a width and a unit. The drawing takes it, up to
    /// [`MOST`] or the height the caller set, and scrolls beyond.
    pub content_height: Option<Rc<dyn Fn(f32, f32) -> f32>>,
    /// The tallest the drawing gets in a width: a shape as wide as its box leaves no empty
    /// band under it.
    pub fit_height: Option<Rc<dyn Fn(f32) -> f32>>,
}

/// An empty box across its parent, as tall as its width asks for. The layout measures it, so the
/// height is right in the first frame and after a resize.
struct TallAs(Rc<dyn Fn(f32) -> f32>);

impl gpui_kit::Element for TallAs {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&gpui_kit::GlobalElementId>,
        _: Option<&gpui_kit::InspectorElementId>,
        window: &mut Window,
        _: &mut App,
    ) -> (gpui_kit::LayoutId, ()) {
        let mut style = gpui_kit::Style::default();
        style.size.width = gpui_kit::relative(1.).into();
        let tall = self.0.clone();
        let layout = window.request_measured_layout(style, move |known, available, _, _| {
            let width = known.width.unwrap_or(match available.width {
                gpui_kit::AvailableSpace::Definite(width) => width,
                _ => px(0.),
            });
            gpui_kit::size(width, known.height.unwrap_or_else(|| px(tall(width.as_f32()))))
        });
        (layout, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&gpui_kit::GlobalElementId>,
        _: Option<&gpui_kit::InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut Window,
        _: &mut App,
    ) {
    }

    fn paint(
        &mut self,
        _: Option<&gpui_kit::GlobalElementId>,
        _: Option<&gpui_kit::InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        _: &mut Window,
        _: &mut App,
    ) {
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Hover {
    id: SharedString,
    label: SharedString,
    at: (f32, f32),
    fixed: bool,
}

#[derive(Default)]
struct Local {
    selected: SharedString,
    hover: Option<Hover>,
    /// The drawing's size, and the size of the stage it scrolls in.
    size: Option<(f32, f32)>,
    stage: Option<(f32, f32)>,
    explored: bool,
}

/// The web's `short`: a visible label's first characters; the whole text stays in the table.
pub(super) fn short(text: &str, length: usize) -> String {
    if text.chars().count() > length {
        text.chars().take(length.saturating_sub(1)).chain(['…']).collect()
    } else {
        text.to_owned()
    }
}

/// `color-mix(in srgb, color amount%, canvas)`.
pub(super) fn tint(color: Hsla, canvas: Hsla, amount: f32) -> Hsla {
    let (color, canvas): (gpui_kit::Rgba, gpui_kit::Rgba) = (color.into(), canvas.into());
    let mix = |a: f32, b: f32| a * amount + b * (1. - amount);
    gpui_kit::Rgba { r: mix(color.r, canvas.r), g: mix(color.g, canvas.g), b: mix(color.b, canvas.b), a: 1. }.into()
}

/// The identities are present and different.
pub(super) fn unique<'a>(ids: impl IntoIterator<Item = &'a SharedString>, reason: &'static str) -> Result<(), &'static str> {
    let mut seen = std::collections::HashSet::new();
    if ids.into_iter().all(|id| !id.is_empty() && seen.insert(id)) { Ok(()) } else { Err(reason) }
}

/// The web's `parseMarkTooltip`: a mark's accessible label as a tooltip's title and rows. A
/// mark named by its own reading takes one line.
fn tooltip_rows(label: &str, name: Option<SharedString>, swatch: Option<Color>) -> (Option<SharedString>, Vec<VizTooltipRow>) {
    let row = |label: &str, value: &str, swatch: Option<Color>| {
        let row = VizTooltipRow::new(label.trim().to_owned(), value.trim().to_owned());
        match swatch {
            Some(color) => row.swatch(color),
            None => row,
        }
    };
    let parts: Vec<&str> = label.split('·').map(str::trim).filter(|part| !part.is_empty()).collect();
    if parts.len() > 1 {
        // "Cloud · Change: +12 · Balance: 40": the mark's own name heads its readings.
        let named = !parts[0].contains(':');
        let name = if named { Some(SharedString::from(parts[0].to_owned())) } else { name };
        let rows = parts[usize::from(named)..].iter().enumerate().map(|(index, part)| {
            let (name, value) = part.split_once(':').unwrap_or((part, ""));
            row(name, value, swatch.filter(|_| index == 0))
        });
        return (name, rows.collect());
    }
    let Some((head, rest)) = label.trim().split_once(':').filter(|(head, _)| !head.is_empty()) else {
        return (name, vec![row(label, "", swatch)]);
    };
    let rest = rest.trim();
    let reading = match rest.strip_suffix(')').and_then(|rest| rest.rsplit_once('(')) {
        Some((value, detail)) => row(head, value, swatch).detail(detail.to_owned()),
        None => row(head, rest, swatch),
    };
    (name.filter(|name| name.as_ref() != head), vec![reading])
}

/// Chrome's closed disclosure marker, in ems: its width, height and the advance to the
/// summary text.
const MARKER_WIDTH: f32 = 0.56;
const MARKER_HEIGHT: f32 = 0.65;
const MARKER_ADVANCE: f32 = 1.0583;

/// The browser's triangle before a summary set at `size`, and its space.
pub(super) fn marker(size: Pixels, ink: Hsla, open: bool) -> impl IntoElement {
    let em = size.as_f32();
    div().flex_none().w(px(em * MARKER_ADVANCE)).h(px((em * MARKER_HEIGHT).round())).child(
        canvas(
            |_, _, _| (),
            move |bounds, (), window, _| {
                let mut triangle = PathBuilder::fill();
                let origin = bounds.origin;
                let width = px(em * MARKER_WIDTH);
                if open {
                    let top = bounds.center().y - width / 2.;
                    triangle.move_to(point(origin.x, top));
                    triangle.line_to(point(origin.x + bounds.size.height, top));
                    triangle.line_to(point(origin.x + bounds.size.height / 2., top + width));
                } else {
                    triangle.move_to(origin);
                    triangle.line_to(point(origin.x + width, bounds.center().y));
                    triangle.line_to(bounds.bottom_left());
                }
                triangle.close();
                if let Ok(path) = triangle.build() {
                    window.paint_path(path, ink);
                }
            },
        )
        .size_full(),
    )
}

/// A `<summary>` in the caption's size: the browser's triangle and its text.
pub(super) fn summary(
    a: &Appearance,
    id: impl Into<ElementId>,
    text: impl Into<SharedString>,
    ink: Hsla,
    open: bool,
    toggle: impl Fn(&mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let text = text.into();
    let focus = a.workspace_colors().focus.gpui();
    a.text(TextRole::Caption)
        .id(id)
        .test_support()
        .role(Role::Button)
        .aria_label(text.clone())
        .aria_expanded(open)
        .focusable()
        .tab_index(0)
        .map(|summary| crate::base::focus::keyboard_ring(summary, focus))
        .cursor_pointer()
        .flex()
        .items_center()
        .min_h(a.spatial().control_height_sm())
        .text_color(ink)
        .on_click(move |_, window, cx| toggle(window, cx))
        .child(marker(a.text_size(TextRole::Caption), ink, open))
        .child(text)
}

/// The marks as the keyboard and assistive technology reach them, and the box of the one
/// that has the keyboard. A mark takes no room, so the pointer is answered by the drawing
/// under it, in the mark's own shape. `scale` is the scale the scene is painted at.
#[allow(clippy::too_many_arguments)]
pub(super) fn mark_targets(
    a: &Appearance,
    id: &ElementId,
    scene: &Scene,
    pen: &Pen,
    scale: f32,
    selected: &str,
    select: &Option<SelectedChange>,
    window: &mut Window,
    cx: &mut App,
) -> (Vec<AnyElement>, Option<(SharedString, [f32; 4])>) {
    let ring = a.workspace_colors().focus.gpui();
    let mut reached = None;
    let marks = scene.marks.iter().map(|mark| {
        let key = ElementId::from((id.clone(), format!("mark-{}", mark.id)));
        let (left, top, right, bottom) = mark.bounds(pen);
        let [left, top, right, bottom] = [left, top, right, bottom].map(|edge| edge * scale);
        let focus = window
            .use_keyed_state(key.clone(), cx, |_, cx| cx.focus_handle().tab_index(0).tab_stop(true))
            .read(cx)
            .clone();
        let focused = select.is_some() && !mark.fixed && crate::base::focus::keyboard_focused(&focus, window);
        if focused {
            reached = Some((mark.id.clone(), [left, top, right, bottom]));
        }
        div()
            .id(key)
            .test_support()
            .aria_label(mark.label.clone())
            .absolute()
            .left(px((left + right) / 2.))
            .top(px((top + bottom) / 2.))
            .size_0()
            .map(|element| match select.as_ref().filter(|_| !mark.fixed) {
                None => element.role(Role::Group),
                Some(select) => {
                    let (select, id) = (select.clone(), mark.id.clone());
                    element
                        .role(Role::Button)
                        .aria_toggled(if *selected == *mark.id { Toggled::True } else { Toggled::False })
                        .track_focus(&focus)
                        .on_click(move |_, window, cx| select(id.clone(), window, cx))
                }
            })
            .when(focused, |element| {
                // The browser's outline on a group: two pixels, two pixels out from its box.
                element.child(
                    div()
                        .absolute()
                        .left(px((left - right) / 2. - 4.))
                        .top(px((top - bottom) / 2. - 4.))
                        .w(px(right - left + 8.))
                        .h(px(bottom - top + 8.))
                        .border_2()
                        .border_color(ring),
                )
            })
            .into_any_element()
    });
    (marks.collect(), reached)
}

impl Frame {
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            description: None,
            width: None,
            height: None,
            size: VisualizationSize::default(),
            selected: None,
            on_selected_change: None,
            interactive: true,
            detail_href: None,
            min_columns: 15.,
            rows: None,
            content_height: None,
            fit_height: None,
        }
    }

    /// What is selected: the caller's, or the figure's own.
    pub fn selection(&self, window: &mut Window, cx: &mut App) -> SharedString {
        self.selected.clone().unwrap_or_else(|| self.local(window, cx).read(cx).selected.clone())
    }

    fn local(&self, window: &mut Window, cx: &mut App) -> Entity<Local> {
        window.use_keyed_state((self.id.clone(), "visualization"), cx, |_, _| Local::default())
    }

    pub fn render(self, drawn: Result<Drawn, &'static str>, window: &mut Window, cx: &mut App) -> AnyElement {
        let a = &self.appearance;
        let Drawn { scene: draw, rows, legend } = match drawn {
            Ok(drawn) => drawn,
            Err(reason) => return refusal(a, self.id.clone(), self.label.clone(), reason),
        };
        let s = a.spatial();
        let palette = a.palette();
        let (ink, muted, line) = (palette.ink.gpui(), palette.muted.gpui(), palette.border_muted().gpui());
        let ring = a.workspace_colors().focus.gpui();
        let id = |part: String| ElementId::from((self.id.clone(), part));
        let local = self.local(window, cx);
        let state = local.read(cx);
        let selected = self.selected.clone().unwrap_or_else(|| state.selected.clone());
        let hover = state.hover.clone();
        let explored = state.explored;
        let (shown, room) = (state.size, state.stage);

        let unit = s.control_height_md();
        let height = self.height.unwrap_or(unit * self.rows.unwrap_or(self.size.rows()));
        let min_width = unit * self.min_columns;
        // A height that depends on the width.
        let grown: Option<Rc<dyn Fn(f32) -> f32>> = match (self.content_height.clone(), self.fit_height.clone(), self.height) {
            (Some(content), _, set) => {
                let (unit, least) = (unit.as_f32(), set.map_or(0., Pixels::as_f32));
                Some(Rc::new(move |width| content(width, unit).max(least)))
            }
            (None, Some(fit), None) => Some(Rc::new(move |width| fit(width).min(height.as_f32()))),
            _ => None,
        };
        let (width, tall) = shown.unwrap_or_else(|| {
            let width = self.width.map_or(800., Pixels::as_f32);
            (width, grown.as_ref().map_or(height.as_f32(), |tall| tall(width)))
        });
        let pen = Pen::new(a);
        let build: Rc<dyn Fn(f32, f32) -> Scene> = {
            let (draw, hovered, selected) = (draw, hover.as_ref().map(|hover| hover.id.clone()), selected.clone());
            Rc::new(move |width, height| draw(&Stage { width, height, unit: unit.as_f32(), hovered: hovered.clone(), selected: selected.clone() }))
        };
        let scene = Rc::new(build(width, tall));

        let select: Option<SelectedChange> = self.interactive.then(|| {
            let (local, controlled, change) = (local.clone(), self.selected.is_some(), self.on_selected_change.clone());
            Rc::new(move |id: SharedString, window: &mut Window, cx: &mut App| {
                if !controlled {
                    let next = id.clone();
                    local.update(cx, |state, cx| {
                        state.selected = next;
                        cx.notify();
                    });
                }
                if let Some(change) = &change {
                    change(id, window, cx);
                }
            }) as SelectedChange
        });

        let (marks, _) = mark_targets(a, &self.id, &scene, &pen, 1., &selected, &select, window, cx);

        let plot_bounds = Rc::new(Cell::new(Bounds::<Pixels>::default()));
        let stage_bounds = Rc::new(Cell::new(Bounds::<Pixels>::default()));
        let drawing = {
            let (measured, local, shown, scene) = (plot_bounds.clone(), local.clone(), shown, scene.clone());
            let (pen, hovered) = (pen.clone(), hover.as_ref().map(|hover| hover.id.clone()));
            canvas(
                move |now, _, cx| {
                    measured.set(now);
                    let size = (now.size.width.as_f32(), now.size.height.as_f32());
                    if shown != Some(size) {
                        cx.defer(move |cx| {
                            local.update(cx, |state, cx| {
                                state.size = Some(size);
                                cx.notify();
                            })
                        });
                    }
                    if size == (width, tall) { scene } else { Rc::new(build(size.0, size.1)) }
                },
                move |bounds, scene, window, _| {
                    // The web's `VisualizationMark`: the others step back from the mark under the pointer.
                    scene.paint(&View::at(bounds.origin), &pen, window, |mark| {
                        if hovered.as_ref().is_none_or(|id| *id == mark.id) { 1. } else { 0.36 }
                    })
                },
            )
            .absolute()
            .top_0()
            .left_0()
            .size_full()
        };
        let find = {
            let (plot, scene, pen) = (plot_bounds, scene, pen);
            Rc::new(move |at: gpui_kit::Point<Pixels>| -> Option<(SharedString, SharedString, bool)> {
                let at = at - plot.get().origin;
                scene.hit((at.x.as_f32(), at.y.as_f32()), 1., &pen).map(|mark| (mark.id.clone(), mark.label.clone(), mark.fixed))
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
        let plot = div()
            .id(id("plot".into()))
            .relative()
            .flex_none()
            .map(|plot| match grown {
                Some(tall) => plot.child(TallAs(tall)),
                None => plot.h(height),
            })
            .map(|plot| match self.width {
                Some(width) => plot.w(width),
                None => plot.w_full().min_w(min_width),
            })
            .child(drawing)
            .children(marks)
            .on_hover({
                let set_hover = set_hover.clone();
                move |over, _, cx| {
                    if !*over {
                        set_hover(None, cx);
                    }
                }
            })
            .on_mouse_move({
                let (find, stage) = (find.clone(), stage_bounds.clone());
                move |event, _, cx| {
                    let at = event.position - stage.get().origin;
                    let at = (at.x.as_f32(), at.y.as_f32());
                    set_hover(find(event.position).map(|(id, label, fixed)| Hover { id, label, at, fixed }), cx);
                }
            })
            .when_some(select.clone(), |plot, select| {
                plot.when(hover.as_ref().is_some_and(|hover| !hover.fixed), |plot| plot.cursor_pointer()).on_click(move |event, window, cx| {
                    if let Some((id, _, false)) = find(event.position()) {
                        select(id, window, cx);
                    }
                })
            });

        let tooltip = hover.map(|hover| {
            let entry = legend.iter().find(|entry| entry.id == hover.id);
            let name = entry
                .map(|entry| entry.label.clone())
                .or_else(|| rows.iter().find(|row| row.id == hover.id).map(|row| row.label.clone()));
            let (title, readings) = tooltip_rows(&hover.label, name, entry.map(|entry| entry.paint));
            let room = room.unwrap_or((width, tall));
            let tooltip = VizTooltip::new(a, id("tooltip".into())).rows(readings).anchor(
                hover.at.0 as f64,
                hover.at.1 as f64,
                room.0 as f64,
                room.1 as f64,
            );
            match title {
                Some(title) => tooltip.title(title),
                None => tooltip,
            }
        });
        let stage = div()
            .relative()
            .w_full()
            .min_w_0()
            .child({
                let (bounds, local) = (stage_bounds, local.clone());
                canvas(
                    move |now, _, cx| {
                        bounds.set(now);
                        let size = Some((now.size.width.as_f32(), now.size.height.as_f32()));
                        if local.read(cx).stage != size {
                            cx.defer(move |cx| local.update(cx, |state, _| state.stage = size));
                        }
                    },
                    |_, (), _, _| (),
                )
                .absolute()
                .size_full()
            })
            .child(
                div()
                    .id(id("stage".into()))
                    .test_support()
                    .role(Role::Region)
                    .aria_label(format!("{} visualization", self.label))
                    .w_full()
                    .flex()
                    .items_start()
                    .map(|stage| match (&self.content_height, self.height) {
                        (Some(_), Some(height)) => stage.h(height).overflow_scroll(),
                        (Some(_), None) => stage.max_h(unit * MOST).overflow_scroll(),
                        (None, _) => stage.overflow_x_scroll(),
                    })
                    .child(plot),
            )
            .children(tooltip);

        let action = |key: String, name: SharedString, pressed: bool, target: SharedString, select: Rc<dyn Fn(SharedString, &mut Window, &mut App)>| {
            let hover_bg = palette.hover.gpui();
            a.text(TextRole::Caption)
                .id(id(key))
                .test_support()
                .role(Role::Button)
                .aria_label(name.clone())
                .aria_toggled(if pressed { Toggled::True } else { Toggled::False })
                .focusable()
                .tab_index(0)
                .map(|button| crate::base::focus::keyboard_ring(button, ring))
                .cursor_pointer()
                .flex()
                .items_center()
                .min_h(s.control_height_sm())
                .min_w(s.target_min())
                .max_w_full()
                .text_color(muted)
                .hover(move |style| style.bg(hover_bg).text_color(ink))
                .on_click(move |_, window, cx| select(target.clone(), window, cx))
                .child(name)
        };

        // `max-w-prose` in the caption's size.
        let prose = crate::base::prose_measure(a, window) * (a.text_size(TextRole::Caption) / a.text_size(TextRole::Body));
        let caption = div()
            .flex()
            .flex_wrap()
            .min_h(s.control_height_sm())
            .pr(corner(a))
            .items_start()
            .justify_between()
            .gap(s.gap_sm())
            .child(
                div()
                    .min_w_0()
                    .child(a.text(TextRole::Label).text_color(ink).child(self.label.clone()))
                    .children(self.description.clone().map(|description| {
                        a.text(TextRole::Caption).mt(s.gap_sm()).max_w(prose).text_color(muted).child(description)
                    })),
            )
            .children(self.detail_href.clone().map(|href| {
                let hover_bg = palette.hover.gpui();
                a.text(TextRole::Caption)
                    .id(id("explore-detail".into()))
                    .test_support()
                    .role(Role::Link)
                    .aria_label("Explore")
                    .focusable()
                    .tab_index(0)
                    .map(|link| crate::base::focus::keyboard_ring(link, ring))
                    .cursor_pointer()
                    .flex()
                    .items_center()
                    .min_h(s.target_min())
                    .text_color(ink)
                    .underline()
                    .hover(move |style| style.bg(hover_bg))
                    .on_click(move |_, _, cx| cx.open_url(&href))
                    .child("Explore")
            }));

        let legend = (!legend.is_empty()).then(|| {
            div()
                .id(id("legend".into()))
                .test_support()
                .role(Role::List)
                .aria_label(format!("{} legend", self.label))
                .flex()
                .flex_wrap()
                .gap(s.gap_md())
                .children(legend.iter().map(|entry| {
                    let swatch = div().flex_none().size(s.icon_size_sm()).rounded_full().bg(entry.paint.gpui());
                    let item = div().flex().items_center().gap(s.gap_sm()).child(swatch);
                    match &select {
                        Some(select) => item.child(action(
                            format!("legend-{}", entry.id),
                            entry.label.clone(),
                            selected == entry.id,
                            entry.id.clone(),
                            select.clone(),
                        )),
                        None => item.child(a.text(TextRole::Caption).text_color(ink).child(entry.label.clone())),
                    }
                }))
        });

        let (data, explore) = if rows.is_empty() {
            (Some(a.text(TextRole::Caption).text_color(muted).child("No data available.").into_any_element()), None)
        } else {
            let cell = || a.text(TextRole::Caption).p(s.inset_sm());
            let row_line = || div().flex().w_full().border_b_1().border_color(line);
            let table = || {
                div()
                    .id(id("data".into()))
                    .test_support()
                    .role(Role::Table)
                    .aria_label(format!("{} data", self.label))
                    .mt(s.gap_sm())
                    .w_full()
                    .max_h(unit * 8.)
                    .overflow_y_scroll()
                    .child(
                        row_line()
                            .text_color(muted)
                            .child(cell().flex_1().font_weight(FontWeight::MEDIUM).child("Item"))
                            .child(cell().font_weight(FontWeight::MEDIUM).child("Value")),
                    )
                    .children(rows.iter().map(|row| {
                        let name = match &select {
                            Some(select) => {
                                let key = format!("row-{}", row.id);
                                let pressed = selected == row.id;
                                div()
                                    .flex()
                                    .child(action(key, row.label.clone(), pressed, row.id.clone(), select.clone()).underline())
                                    .into_any_element()
                            }
                            None => row.label.clone().into_any_element(),
                        };
                        row_line()
                            .child(
                                cell()
                                    .flex_1()
                                    .min_w_0()
                                    .text_color(ink)
                                    .child(name)
                                    .children(row.description.clone().map(|text| div().text_color(muted).child(text))),
                            )
                            .child(
                                cell()
                                    .flex()
                                    .items_center()
                                    .text_right()
                                    .text_color(ink)
                                    .font_family(a.mono_family())
                                    .font_features(crate::tabular_figures())
                                    .child(row.value.clone()),
                            )
                    }))
            };
            let local = local.clone();
            let toggle = move |_: &mut Window, cx: &mut App| {
                local.update(cx, |state, cx| {
                    state.explored = !state.explored;
                    cx.notify();
                })
            };
            let action = ChartAction::data(id("explore".into()), rows.len(), explored).render(a, window, cx, toggle);
            (explored.then(|| table().into_any_element()), Some(in_corner(action)))
        };

        div()
            .id(self.id.clone())
            .test_support()
            .role(Role::Figure)
            .aria_label(self.label.clone())
            .group(CHART)
            .relative()
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(s.gap_md())
            .child(caption)
            .child(stage)
            .children(legend)
            .children(data)
            .children(explore)
            .into_any_element()
    }
}

/// What a chart's own tests draw in.
#[cfg(test)]
pub(super) fn test_appearance() -> Appearance {
    let text = gpui_kit::platform::current_platform(true).text_system();
    gpui_kit::HeadlessAppContext::with_asset_source(text, std::sync::Arc::new(crate::Assets))
        .update(|cx| Appearance::initialize(cx, crate::Scheme::Light))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_marks_name_reads_as_the_webs_tooltip() {
        let read = |label: &str, name: Option<&'static str>| {
            let (title, rows) = tooltip_rows(label, name.map(Into::into), None);
            let rows: Vec<_> = rows
                .into_iter()
                .map(|row| (row.label.to_string(), row.value.to_string(), row.detail.map(|detail| detail.to_string())))
                .collect();
            (title.map(|title| title.to_string()), rows)
        };
        let row = |label: &str, value: &str| (label.to_owned(), value.to_owned(), None);
        assert_eq!(read("Cloud: 1, 2", Some("Cloud")), (None, vec![row("Cloud", "1, 2")]));
        assert_eq!(
            read("Cloud · Change: +12 · Balance: 40", None),
            (Some("Cloud".into()), vec![row("Change", "+12"), row("Balance", "40")])
        );
        assert_eq!(read("CPU: 82 · Memory: 64", Some("Node")), (Some("Node".into()), vec![row("CPU", "82"), row("Memory", "64")]));
        assert_eq!(
            read("Latency: 42ms (34.2%)", None),
            (None, vec![("Latency".into(), "42ms".into(), Some("34.2%".into()))])
        );
        assert_eq!(short("A long name", 6), "A lon…");
        assert_eq!(short("Short", 6), "Short");
    }
}
