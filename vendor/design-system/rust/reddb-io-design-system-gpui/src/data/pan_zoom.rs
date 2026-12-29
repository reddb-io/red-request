//! PanZoomViewport: the web's `PanZoomViewport.svelte` and `pan-zoom.ts`: a drawing larger or
//! smaller than its window, moved by the pointer, the keyboard and its controls. SceneViewport,
//! IsometricScene, WorkflowDiagram and GeoMap look through it.
use super::VisualizationSize;
use super::chart_paint::paint_rect;
use super::scene::{Pen, Scene, View, circle, paint_path};
use super::visualization::{SelectedChange, mark_targets, refusal};
use crate::base::{Button, ButtonVariant};
use crate::{Appearance, ControlSize, TextRole};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, Bounds, ElementId, Hsla, InteractiveElement as _, IntoElement, KeyDownEvent, MouseButton,
    MouseDownEvent, MouseExitEvent, MouseMoveEvent, MouseUpEvent, ParentElement as _, Pixels, Point, RenderOnce, Role,
    SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window, canvas, div, font, point, px,
};
use std::cell::Cell;
use std::rc::Rc;
use std::time::Instant;

/// Where a drawing's zero sits in its viewport, and how many pixels one unit takes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PanZoomView {
    pub x: f32,
    pub y: f32,
    pub scale: f32,
}

/// The smallest and the largest scale.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Limits {
    min: f32,
    max: f32,
}

impl Limits {
    fn valid(self) -> bool {
        self.min.is_finite() && self.max.is_finite() && self.min > 0. && self.max >= self.min
    }
}

impl PanZoomView {
    /// The whole of `target`, centred in the viewport.
    fn fit(target: SceneBounds, viewport: (f32, f32), limits: Limits) -> Self {
        let scale = (viewport.0 / target.width).min(viewport.1 / target.height).clamp(limits.min, limits.max);
        Self {
            x: (viewport.0 - target.width * scale) / 2. - target.x * scale,
            y: (viewport.1 - target.height * scale) / 2. - target.y * scale,
            scale,
        }
    }

    /// Changes the scale and keeps what is under `anchor` in its place.
    fn zoom(self, factor: f32, anchor: (f32, f32), limits: Limits) -> Self {
        let scale = (self.scale * factor).clamp(limits.min, limits.max);
        let ratio = scale / self.scale;
        Self { x: anchor.0 - (anchor.0 - self.x) * ratio, y: anchor.1 - (anchor.1 - self.y) * ratio, scale }
    }

    fn valid(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.scale.is_finite() && self.scale > 0.
    }
}

/// A part of a drawing, in the drawing's own units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SceneBounds {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl SceneBounds {
    /// Creates bounds from their upper left corner and their size.
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self { x, y, width, height }
    }

    fn valid(self) -> bool {
        [self.x, self.y, self.width, self.height].iter().all(|part| part.is_finite()) && self.width > 0. && self.height > 0.
    }
}

/// The viewport's operations, for controls of the application's own.
#[derive(Clone)]
pub struct PanZoomControls {
    pub view: PanZoomView,
    zoom: Rc<dyn Fn(f32, &mut Window, &mut App)>,
    reset: Rc<dyn Fn(&mut Window, &mut App)>,
}

impl PanZoomControls {
    /// Shows less, larger.
    pub fn zoom_in(&self, window: &mut Window, cx: &mut App) {
        (self.zoom)(1.2, window, cx);
    }

    /// Shows more, smaller.
    pub fn zoom_out(&self, window: &mut Window, cx: &mut App) {
        (self.zoom)(1. / 1.2, window, cx);
    }

    /// Shows the whole drawing.
    pub fn reset(&self, window: &mut Window, cx: &mut App) {
        (self.reset)(window, cx);
    }
}

type Draw = Rc<dyn Fn(&PanZoomView, &mut Window, &mut App) -> AnyElement>;
type ViewChange = Rc<dyn Fn(PanZoomView, &mut Window, &mut App)>;
type Navigate = Rc<dyn Fn(&mut Window, &mut App)>;

/// A drawing the viewport paints itself, with marks to select.
#[derive(Clone)]
pub(super) struct Drawing {
    /// The drawing for a scale and, while it plays, its place in the loop; and the scale to
    /// paint it at, which is one when the drawing already took the view's.
    pub scene: Rc<dyn Fn(f32, Option<f32>) -> (Scene, f32)>,
    pub selected: SharedString,
    pub select: Option<SelectedChange>,
    /// Something in it moves, in a loop of this many seconds.
    pub playing: Option<f32>,
    /// Small parts that say their name under the pointer.
    pub names: Vec<((f32, f32), SharedString)>,
}

enum Content {
    Element(Draw),
    Drawing(Drawing),
}

#[derive(Default)]
struct Local {
    /// The view the person chose. Absent, the drawing fits.
    view: Option<PanZoomView>,
    size: Option<(f32, f32)>,
    target: Option<SceneBounds>,
    /// The pointer's last place while it moves the drawing.
    drag: Rc<Cell<Option<Point<Pixels>>>>,
    /// The mark the keyboard last reached, already brought into sight.
    reached: Option<SharedString>,
    over: bool,
    started: Option<Instant>,
}

/// A window onto a drawing that pans and zooms, as the web's PanZoomViewport.
#[derive(IntoElement)]
pub struct PanZoomViewport {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    content_width: f32,
    content_height: f32,
    content: Content,
    view: Option<PanZoomView>,
    limits: Limits,
    size: VisualizationSize,
    aspect_ratio: Option<f32>,
    show_controls: bool,
    controls: Option<Rc<dyn Fn(PanZoomControls, &mut Window, &mut App) -> AnyElement>>,
    zoom_in_label: SharedString,
    zoom_out_label: SharedString,
    fit_label: SharedString,
    on_view_change: Option<ViewChange>,
    on_navigate: Option<Navigate>,
    overlay: Option<Draw>,
    /// What an untouched viewport shows, instead of the whole drawing.
    pub(super) target: Option<SceneBounds>,
    /// The web's dotted ground, every 24 units.
    pub(super) grid: Option<Hsla>,
}

impl PanZoomViewport {
    /// Creates a viewport onto a drawing of `content_width` by `content_height` units.
    ///
    /// GPUI cannot scale an arbitrary element, so `content` receives the view and draws at
    /// [`PanZoomView::scale`]: the viewport places it, `content_width * scale` pixels wide.
    pub fn new<E: IntoElement>(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        content_width: f32,
        content_height: f32,
        content: impl Fn(&PanZoomView, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        let content: Draw = Rc::new(move |view, window, cx| content(view, window, cx).into_any_element());
        Self::with(appearance, id, label, (content_width, content_height), Content::Element(content))
    }

    pub(super) fn drawing(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        size: (f32, f32),
        drawing: Drawing,
    ) -> Self {
        Self::with(appearance, id, label, size, Content::Drawing(drawing))
    }

    fn with(appearance: &Appearance, id: impl Into<ElementId>, label: impl Into<SharedString>, size: (f32, f32), content: Content) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            content_width: size.0,
            content_height: size.1,
            content,
            view: None,
            limits: Limits { min: 0.05, max: 8. },
            size: VisualizationSize::Md,
            aspect_ratio: None,
            show_controls: true,
            controls: None,
            zoom_in_label: "Zoom in".into(),
            zoom_out_label: "Zoom out".into(),
            fit_label: "Fit".into(),
            on_view_change: None,
            on_navigate: None,
            overlay: None,
            target: None,
            grid: None,
        }
    }

    /// The current view. Omitted, the viewport fits the drawing and keeps its own.
    pub fn view(mut self, view: PanZoomView) -> Self {
        self.view = Some(view);
        self
    }

    /// Reports every change of the view, the first fit included.
    pub fn on_view_change(mut self, change: impl Fn(PanZoomView, &mut Window, &mut App) + 'static) -> Self {
        self.on_view_change = Some(Rc::new(change));
        self
    }

    /// Reports that the person moved, zoomed or fitted the drawing.
    pub fn on_navigate(mut self, navigate: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_navigate = Some(Rc::new(navigate));
        self
    }

    /// The smallest scale; 0.05 by default.
    pub fn min_scale(mut self, scale: f32) -> Self {
        self.limits.min = scale;
        self
    }

    /// The largest scale; 8 by default.
    pub fn max_scale(mut self, scale: f32) -> Self {
        self.limits.max = scale;
        self
    }

    /// The viewport's height in md controls, relative to Density; `Md` by default.
    pub fn size(mut self, size: VisualizationSize) -> Self {
        self.size = size;
        self
    }

    /// The viewport's width over its height; the size then caps the height.
    pub fn aspect_ratio(mut self, ratio: f32) -> Self {
        self.aspect_ratio = Some(ratio);
        self
    }

    /// Shows the zoom and fit controls; `true` by default.
    pub fn show_controls(mut self, show: bool) -> Self {
        self.show_controls = show;
        self
    }

    /// Replaces the controls under the viewport.
    pub fn controls<E: IntoElement>(mut self, controls: impl Fn(PanZoomControls, &mut Window, &mut App) -> E + 'static) -> Self {
        self.controls = Some(Rc::new(move |operations, window, cx| controls(operations, window, cx).into_any_element()));
        self
    }

    /// Draws over the viewport at its own scale, such as labels: the view says where things are.
    pub fn overlay<E: IntoElement>(mut self, overlay: impl Fn(&PanZoomView, &mut Window, &mut App) -> E + 'static) -> Self {
        self.overlay = Some(Rc::new(move |view, window, cx| overlay(view, window, cx).into_any_element()));
        self
    }

    /// Names the control that zooms in.
    pub fn zoom_in_label(mut self, label: impl Into<SharedString>) -> Self {
        self.zoom_in_label = label.into();
        self
    }

    /// Names the control that zooms out.
    pub fn zoom_out_label(mut self, label: impl Into<SharedString>) -> Self {
        self.zoom_out_label = label.into();
        self
    }

    /// Names the control that shows the whole drawing.
    pub fn fit_label(mut self, label: impl Into<SharedString>) -> Self {
        self.fit_label = label.into();
        self
    }
}

/// Which way an arrow key moves the drawing.
fn arrow(key: &str) -> Option<(f32, f32)> {
    match key {
        "left" => Some((1., 0.)),
        "right" => Some((-1., 0.)),
        "up" => Some((0., 1.)),
        "down" => Some((0., -1.)),
        _ => None,
    }
}

/// How far to move a span so that it ends up inside `0..room`.
fn reveal(low: f32, high: f32, room: f32) -> f32 {
    if low < 0. {
        -low
    } else if high > room {
        room - high
    } else {
        0.
    }
}

impl RenderOnce for PanZoomViewport {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance.for_app(cx);
        let s = a.spatial();
        let whole = SceneBounds::new(0., 0., self.content_width, self.content_height);
        let target = self.target.unwrap_or(whole);
        let limits = self.limits;
        if !whole.valid() || !target.valid() {
            return refusal(a, self.id, self.label, "A drawing needs a width and a height.");
        }
        let ratio = self.aspect_ratio.unwrap_or(1.);
        if !limits.valid() || !self.view.is_none_or(PanZoomView::valid) || !ratio.is_finite() || ratio <= 0. {
            return refusal(a, self.id, self.label, "A view and its scales must be positive numbers.");
        }

        let id = |part: &'static str| ElementId::from((self.id.clone(), part));
        let local = window.use_keyed_state(id("view"), cx, |_, _| Local::default());
        // Another target is another place to look at: the view chosen before is left.
        if local.read(cx).target != self.target {
            local.update(cx, |state, _| {
                state.view = None;
                state.target = self.target;
            });
        }
        let state = local.read(cx);
        let (measured, drag, over, reached) = (state.size, state.drag.clone(), state.over, state.reached.clone());
        let room = measured.unwrap_or((1., 1.));
        let chosen = self.view.or(state.view);
        let clamped = |view: PanZoomView| PanZoomView { scale: view.scale.clamp(limits.min, limits.max), ..view };
        let view = chosen.map_or_else(|| PanZoomView::fit(target, room, limits), clamped);
        // What several events between two frames start from.
        let live = Rc::new(Cell::new(view));

        let controlled = self.view.is_some();
        // Keeps a view, or goes back to fitting, and reports what is shown.
        let update: Rc<dyn Fn(Option<PanZoomView>, PanZoomView, &mut Window, &mut App)> = {
            let (local, live) = (local.clone(), live.clone());
            let (change, navigate) = (self.on_view_change.clone(), self.on_navigate.clone());
            Rc::new(move |kept, shown, window, cx| {
                live.set(shown);
                if let Some(navigate) = &navigate {
                    navigate(window, cx);
                }
                if !controlled {
                    local.update(cx, |state, cx| {
                        state.view = kept;
                        cx.notify();
                    });
                }
                if let Some(change) = &change {
                    change(shown, window, cx);
                }
            })
        };
        let go: ViewChange = {
            let update = update.clone();
            Rc::new(move |view, window, cx| update(Some(view), view, window, cx))
        };
        let zoom_at: Rc<dyn Fn(f32, (f32, f32), &mut Window, &mut App)> = {
            let (go, live) = (go.clone(), live.clone());
            Rc::new(move |factor, anchor, window, cx| go(live.get().zoom(factor, anchor, limits), window, cx))
        };
        let zoom: Rc<dyn Fn(f32, &mut Window, &mut App)> = {
            let zoom_at = zoom_at.clone();
            Rc::new(move |factor, window, cx| zoom_at(factor, (room.0 / 2., room.1 / 2.), window, cx))
        };
        let reset: Navigate = {
            let aimed = self.target.is_some();
            Rc::new(move |window, cx| {
                let view = PanZoomView::fit(whole, room, limits);
                // Without a target the viewport fits again, whatever its size becomes.
                update(aimed.then_some(view), view, window, cx)
            })
        };

        let place = Rc::new(Cell::new(Bounds::<Pixels>::default()));
        let inside = {
            let place = place.clone();
            move |at: Point<Pixels>| {
                let at = at - place.get().origin;
                (at.x.as_f32(), at.y.as_f32())
            }
        };
        let mut targets = Vec::new();
        let mut find: Option<Rc<dyn Fn(Point<Pixels>) -> Option<SharedString>>> = None;
        let mut select = None;
        let content = match &self.content {
            // Before the viewport knows its size there is nowhere to put the drawing.
            _ if measured.is_none() => None,
            Content::Element(draw) => Some(draw(&view, window, cx)),
            Content::Drawing(drawing) => {
                let phase = drawing.playing.filter(|_| !cx.reduce_motion()).map(|seconds| {
                    let started = local.read(cx).started.unwrap_or_else(Instant::now);
                    local.update(cx, |state, _| state.started = Some(started));
                    (started.elapsed().as_secs_f32() / seconds).fract()
                });
                let pen = Pen::new(a);
                let (scene, scale) = (drawing.scene)(view.scale, phase);
                let scene = Rc::new(scene);
                let focused;
                (targets, focused) =
                    mark_targets(a, &self.id, &scene, &pen, scale, &drawing.selected, &drawing.select, window, cx);
                targets.extend(drawing.names.iter().enumerate().map(|(index, ((x, y), name))| {
                    let tip = name.clone();
                    div()
                        .id((self.id.clone(), format!("name-{index}")))
                        .absolute()
                        .left(px(x * scale - 8.))
                        .top(px(y * scale - 8.))
                        .size(px(16.))
                        .tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx))
                        .into_any_element()
                }));
                let now = focused.as_ref().map(|(id, _)| id.clone());
                if now != reached {
                    local.update(cx, |state, _| state.reached = now);
                    // The keyboard brings the mark it reaches into sight.
                    let by = focused.map_or((0., 0.), |(_, [left, top, right, bottom])| {
                        (reveal(view.x + left, view.x + right, room.0), reveal(view.y + top, view.y + bottom, room.1))
                    });
                    if by != (0., 0.) {
                        let go = go.clone();
                        window.defer(cx, move |window, cx| go(PanZoomView { x: view.x + by.0, y: view.y + by.1, ..view }, window, cx));
                    }
                }
                select = drawing.select.clone();
                if select.is_some() {
                    let (scene, pen, inside) = (scene.clone(), pen.clone(), inside.clone());
                    find = Some(Rc::new(move |at| {
                        let (x, y) = inside(at);
                        scene.hit(((x - view.x) / scale, (y - view.y) / scale), scale, &pen).map(|mark| mark.id.clone())
                    }));
                }
                let playing = phase.is_some();
                let place = place.clone();
                let paint = move |bounds: Bounds<Pixels>, (), window: &mut Window, _: &mut App| {
                    if playing && window.content_mask().bounds.intersects(&bounds) {
                        window.request_animation_frame();
                    }
                    // The layout rounds the content's place to whole pixels; the view does not.
                    let origin = place.get().origin + point(px(view.x), px(view.y));
                    scene.paint(&View { origin, scale }, &pen, window, |_| 1.);
                };
                Some(canvas(|_, _, _| (), paint).size_full().into_any_element())
            }
        };

        let ground = {
            let (local, place, drag, grid) = (local.clone(), place, drag.clone(), self.grid);
            let (go, live, change) = (go.clone(), live.clone(), self.on_view_change.clone());
            canvas(
                move |now, window, cx| {
                    place.set(now);
                    let size = (now.size.width.as_f32(), now.size.height.as_f32());
                    if local.read(cx).size != Some(size) && size.0 > 0. && size.1 > 0. {
                        local.update(cx, |state, _| state.size = Some(size));
                        window.defer(cx, move |window, cx| {
                            local.update(cx, |_, cx| cx.notify());
                            if let (None, Some(change)) = (chosen, change) {
                                change(PanZoomView::fit(target, size, limits), window, cx);
                            }
                        });
                    }
                },
                move |bounds, (), window, _| {
                    if let (Some(color), Some(_)) = (grid, measured) {
                        dots(bounds, &view, whole, color, window);
                    }
                    // A drag goes on outside the viewport, until the button comes up.
                    window.on_mouse_event({
                        let drag = drag.clone();
                        move |event: &MouseMoveEvent, phase, window, cx| {
                            let Some(last) = drag.get().filter(|_| phase.capture()) else { return };
                            if event.pressed_button != Some(MouseButton::Left) {
                                return drag.set(None);
                            }
                            let by = event.position - last;
                            if by != Point::default() {
                                drag.set(Some(event.position));
                                let from = live.get();
                                go(PanZoomView { x: from.x + by.x.as_f32(), y: from.y + by.y.as_f32(), ..from }, window, cx);
                            }
                        }
                    });
                    window.on_mouse_event({
                        let drag = drag.clone();
                        move |_: &MouseUpEvent, _, _, _| drag.set(None)
                    });
                    window.on_mouse_event(move |_: &MouseExitEvent, _, _, _| drag.set(None));
                },
            )
            .absolute()
            .inset_0()
        };

        let height = s.control_height_md() * self.size.rows();
        let focus = window
            .use_keyed_state(id("keyboard"), cx, |_, cx| cx.focus_handle().tab_index(0).tab_stop(true))
            .read(cx)
            .clone();
        let operations = PanZoomControls { view, zoom: zoom.clone(), reset: reset.clone() };
        let overlay = self.overlay.as_ref().filter(|_| measured.is_some()).map(|overlay| overlay(&view, window, cx));
        let viewport = div()
            .id(self.id.clone())
            .test_support()
            .role(Role::Region)
            .aria_label(self.label.clone())
            .track_focus(&focus)
            .map(|viewport| crate::base::focus::keyboard_ring(viewport, a.workspace_colors().focus.gpui()))
            .relative()
            .min_w_0()
            .w_full()
            // The viewport is as wide as its parent, so its height follows what it measured.
            .h(match (self.aspect_ratio, measured) {
                (Some(ratio), Some((width, _))) => px((width + 2.) / ratio).min(height),
                _ => height,
            })
            .overflow_hidden()
            .rounded(a.radius())
            .border_1()
            .border_color(a.palette().border_muted().gpui())
            .bg(a.palette().sunken.gpui())
            .child(ground)
            .children(content.map(|content| {
                div()
                    .absolute()
                    .left(px(view.x))
                    .top(px(view.y))
                    .w(px(self.content_width * view.scale))
                    .h(px(self.content_height * view.scale))
                    .overflow_hidden()
                    .child(content)
                    .children(targets)
            }))
            .children(overlay)
            .on_mouse_down(MouseButton::Left, {
                let find = find.clone();
                move |event: &MouseDownEvent, _, _| {
                    // A mark keeps its own click.
                    if find.as_ref().is_none_or(|find| find(event.position).is_none()) {
                        drag.set(Some(event.position));
                    }
                }
            })
            .on_scroll({
                let (zoom_at, inside) = (zoom_at.clone(), inside.clone());
                move |event, window, cx| {
                    if event.modifiers.control || event.modifiers.platform {
                        let by = event.delta.pixel_delta(px(20.)).y.as_f32().clamp(-100., 100.);
                        cx.stop_propagation();
                        zoom_at((by * 0.01).exp(), inside(event.position), window, cx);
                    }
                }
            })
            .on_pinch(move |event, window, cx| {
                cx.stop_propagation();
                zoom_at((1. + event.delta).max(0.01), inside(event.position), window, cx);
            })
            .on_key_down({
                let (zoom, reset, focus) = (zoom.clone(), reset.clone(), focus.clone());
                move |event: &KeyDownEvent, window, cx| {
                    let held = event.keystroke.modifiers;
                    if !focus.is_focused(window) || held.alt || held.control || held.platform {
                        return;
                    }
                    match event.keystroke.key.as_str() {
                        "+" | "=" => zoom(1.2, window, cx),
                        "-" => zoom(1. / 1.2, window, cx),
                        "home" | "0" => reset(window, cx),
                        key => {
                            let Some((x, y)) = arrow(key) else { return };
                            let (from, by) = (live.get(), room.0.min(room.1) / 10.);
                            go(PanZoomView { x: from.x + x * by, y: from.y + y * by, ..from }, window, cx);
                        }
                    }
                    cx.stop_propagation();
                }
            })
            .when_some(find.zip(select), |viewport, (find, select)| {
                let seek = find.clone();
                viewport
                    .when(over, |viewport| viewport.cursor_pointer())
                    .on_mouse_move(move |event, _, cx| {
                        let now = seek(event.position).is_some();
                        if now != over {
                            local.update(cx, |state, cx| {
                                state.over = now;
                                cx.notify();
                            });
                        }
                    })
                    .on_click(move |event, window, cx| {
                        if let Some(id) = find(event.position()) {
                            select(id, window, cx);
                        }
                    })
            });

        let controls = self.show_controls.then(|| {
            if let Some(controls) = &self.controls {
                return controls(operations, window, cx);
            }
            let text = window.text_system();
            let digit = text
                .advance(text.resolve_font(&font(a.mono_family())), a.text_size(TextRole::Caption), '0')
                .map_or(px(0.), |digit| digit.width);
            let step = |part: &'static str, label: &SharedString, factor: f32, stop: bool| {
                let zoom = zoom.clone();
                Button::new(a, id(part), label.clone())
                    .size(ControlSize::Sm)
                    .variant(ButtonVariant::Secondary)
                    .disabled(stop)
                    .on_click(move |_, window, cx| zoom(factor, window, cx))
            };
            div()
                .id(id("controls"))
                .role(Role::Group)
                .aria_label(format!("{} controls", self.label))
                .flex()
                .flex_wrap()
                .items_center()
                .gap(s.gap_sm())
                .child(step("zoom-in", &self.zoom_in_label, 1.2, view.scale >= limits.max))
                .child(step("zoom-out", &self.zoom_out_label, 1. / 1.2, view.scale <= limits.min))
                .child(
                    a.text(TextRole::Caption)
                        .font_family(a.mono_family())
                        .min_w(digit * 5.)
                        .text_center()
                        .text_color(a.palette().muted.gpui())
                        .child(format!("{}%", (view.scale * 100.).round())),
                )
                .child(
                    Button::new(a, id("fit"), self.fit_label.clone())
                        .size(ControlSize::Sm)
                        .variant(ButtonVariant::Ghost)
                        .on_click(move |_, window, cx| reset(window, cx)),
                )
                .into_any_element()
        });
        div()
            .min_w_0()
            .w_full()
            .flex()
            .flex_col()
            .gap(s.gap_sm())
            .text_color(a.palette().ink.gpui())
            .child(viewport)
            .children(controls)
            .into_any_element()
    }
}

/// A dot every 24 units, where the drawing is in sight. Closer than 8 pixels they would be a
/// tint, too faint to see.
fn dots(bounds: Bounds<Pixels>, view: &PanZoomView, whole: SceneBounds, color: Hsla, window: &mut Window) {
    let step = 24. * view.scale;
    if step < 8. {
        return;
    }
    let span = |from: f32, room: f32, length: f32| {
        let first = (-from / step).floor().max(0.) as usize;
        let last = ((room - from) / step).ceil().min((length / 24.).ceil()).max(0.) as usize;
        first..last
    };
    let mut discs = Vec::new();
    for column in span(view.x, bounds.size.width.as_f32(), whole.width) {
        for row in span(view.y, bounds.size.height.as_f32(), whole.height) {
            let (x, y) = (view.x + column as f32 * step + view.scale, view.y + row as f32 * step + view.scale);
            if view.scale >= 1. {
                discs.extend(circle((x, y), view.scale));
            } else {
                // Under two pixels a disc is a square of the same area.
                let half = view.scale * 0.886;
                paint_rect(window, bounds.origin, x - half, y - half, x + half, y + half, color);
            }
        }
    }
    paint_path(window, &View::at(bounds.origin), &discs, Some(color), None);
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIMITS: Limits = Limits { min: 0.05, max: 8. };

    #[test]
    fn a_fitted_drawing_is_whole_and_in_the_middle() {
        let view = PanZoomView::fit(SceneBounds::new(0., 0., 200., 100.), (400., 400.), LIMITS);
        assert_eq!(view, PanZoomView { x: 0., y: 100., scale: 2. });
        let aimed = PanZoomView::fit(SceneBounds::new(50., 50., 100., 100.), (400., 400.), LIMITS);
        assert_eq!(aimed, PanZoomView { x: -200., y: -200., scale: 4. });
    }

    #[test]
    fn zooming_keeps_what_is_under_the_pointer_and_stops_at_the_limits() {
        let view = PanZoomView { x: 10., y: 20., scale: 1. };
        let closer = view.zoom(2., (110., 70.), LIMITS);
        assert_eq!(((110. - closer.x) / closer.scale, (70. - closer.y) / closer.scale), (100., 50.));
        assert_eq!(view.zoom(100., (0., 0.), LIMITS).scale, 8.);
        assert_eq!(view.zoom(0.001, (0., 0.), LIMITS).scale, 0.05);
    }

    #[test]
    fn a_span_out_of_sight_comes_back_by_the_shortest_way() {
        assert_eq!(reveal(-10., 20., 100.), 10.);
        assert_eq!(reveal(90., 120., 100.), -20.);
        assert_eq!(reveal(10., 20., 100.), 0.);
    }
}
