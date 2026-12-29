//! SceneViewport: the web's `SceneViewport.svelte`: a viewport onto a scene, with a camera that
//! can aim at a part of it or follow something that moves, and labels that keep their size.
use super::VisualizationSize;
use super::pan_zoom::{Drawing, PanZoomView, PanZoomViewport, SceneBounds};
use super::visualization::SelectedChange;
use crate::base::{Button, ButtonVariant};
use crate::{Appearance, ControlSize, TextRole};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, AvailableSpace, ElementId, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _, Pixels,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window,
    accesskit::Toggled, canvas, div, font, point, px, size,
};
use std::rc::Rc;

/// A label of constant size, anchored to a point of the scene.
#[derive(Clone, Debug)]
pub struct SceneAnnotation {
    id: SharedString,
    label: SharedString,
    description: Option<SharedString>,
    x: f32,
    y: f32,
}

impl SceneAnnotation {
    /// Creates a label over the point `x`, `y` of the scene.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>, x: f32, y: f32) -> Self {
        Self { id: id.into(), label: label.into(), description: None, x, y }
    }

    /// A second, quieter line.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }
}

/// Why the camera started or stopped following.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SceneFollowReason {
    /// The person used the control.
    Control,
    /// The person moved the scene.
    Navigate,
    /// There is nothing to follow.
    Unavailable,
    /// The person prefers reduced motion.
    ReducedMotion,
}

type FollowingChange = Rc<dyn Fn(bool, SceneFollowReason, &mut Window, &mut App)>;

#[derive(Default)]
struct Local {
    following: bool,
    reported: Option<SceneFollowReason>,
}

/// A camera onto a scene, as the web's SceneViewport.
#[derive(IntoElement)]
pub struct SceneViewport {
    appearance: Appearance,
    id: ElementId,
    viewport: PanZoomViewport,
    focus: Option<SceneBounds>,
    follow: Option<Option<SceneBounds>>,
    following: Option<bool>,
    on_following_change: Option<FollowingChange>,
    follow_label: SharedString,
    pause_follow_label: SharedString,
    reduced_motion_label: SharedString,
    annotations: Vec<SceneAnnotation>,
    selected: Option<SharedString>,
    on_annotation_select: Option<SelectedChange>,
    grid: bool,
}

impl SceneViewport {
    /// Creates a viewport onto a scene of `content_width` by `content_height` units. `content`
    /// draws at the view's scale, as in [`PanZoomViewport::new`].
    pub fn new<E: IntoElement>(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        content_width: f32,
        content_height: f32,
        content: impl Fn(&PanZoomView, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        let id = id.into();
        let viewport = PanZoomViewport::new(appearance, id.clone(), label, content_width, content_height, content);
        Self::with(appearance, id, viewport)
    }

    pub(super) fn drawing(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        size: (f32, f32),
        drawing: Drawing,
    ) -> Self {
        let id = id.into();
        let viewport = PanZoomViewport::drawing(appearance, id.clone(), label, size, drawing);
        Self::with(appearance, id, viewport)
    }

    fn with(appearance: &Appearance, id: ElementId, viewport: PanZoomViewport) -> Self {
        Self {
            appearance: appearance.clone(),
            id,
            viewport,
            focus: None,
            follow: None,
            following: None,
            on_following_change: None,
            follow_label: "Follow".into(),
            pause_follow_label: "Pause following".into(),
            reduced_motion_label: "Following is paused for reduced motion.".into(),
            annotations: Vec::new(),
            selected: None,
            on_annotation_select: None,
            grid: true,
        }
    }

    /// The viewport's height in md controls, relative to Density; `Md` by default.
    pub fn size(mut self, size: VisualizationSize) -> Self {
        self.viewport = self.viewport.size(size);
        self
    }

    /// Aims the camera at a part of the scene; `None` shows it whole.
    pub fn focus(mut self, bounds: impl Into<Option<SceneBounds>>) -> Self {
        self.focus = bounds.into();
        self
    }

    /// Offers to follow something that moves. `None` keeps the control, disabled.
    pub fn follow(mut self, bounds: impl Into<Option<SceneBounds>>) -> Self {
        self.follow = Some(bounds.into());
        self
    }

    /// Whether the camera follows. Omitted, the viewport keeps its own answer.
    pub fn following(mut self, following: bool) -> Self {
        self.following = Some(following);
        self
    }

    /// Reports that following starts or stops, and why.
    pub fn on_following_change(mut self, change: impl Fn(bool, SceneFollowReason, &mut Window, &mut App) + 'static) -> Self {
        self.on_following_change = Some(Rc::new(change));
        self
    }

    /// Names the control that starts following.
    pub fn follow_label(mut self, label: impl Into<SharedString>) -> Self {
        self.follow_label = label.into();
        self
    }

    /// Names the control that stops following.
    pub fn pause_follow_label(mut self, label: impl Into<SharedString>) -> Self {
        self.pause_follow_label = label.into();
        self
    }

    /// Says why the camera does not follow under reduced motion.
    pub fn reduced_motion_label(mut self, label: impl Into<SharedString>) -> Self {
        self.reduced_motion_label = label.into();
        self
    }

    /// Labels over the scene. One that is out of sight, or would cover another, is left out.
    pub fn annotations(mut self, annotations: impl IntoIterator<Item = SceneAnnotation>) -> Self {
        self.annotations = annotations.into_iter().collect();
        self
    }

    /// The selected label, which wins its place over the others.
    pub fn selected(mut self, id: impl Into<SharedString>) -> Self {
        self.selected = Some(id.into());
        self
    }

    /// Reports the label a click or a key selects. Omitted, labels are read-only.
    pub fn on_annotation_select(mut self, select: impl Fn(SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_annotation_select = Some(Rc::new(select));
        self
    }

    /// Shows the dotted ground under the scene; `true` by default.
    pub fn grid(mut self, grid: bool) -> Self {
        self.grid = grid;
        self
    }
}

/// The labels, each where its point is, inside the viewport and clear of the ones before it.
fn labels(
    a: &Appearance,
    id: &ElementId,
    annotations: &[SceneAnnotation],
    selected: Option<&SharedString>,
    select: Option<&SelectedChange>,
    view: PanZoomView,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let s = a.spatial();
    let palette = a.palette();
    let text = window.text_system();
    let digit = text
        .advance(text.resolve_font(&font(a.text_family(TextRole::Caption))), a.text_size(TextRole::Caption), '0')
        .map_or(px(8.), |digit| digit.width);
    let measure = digit * 24.;
    let mut order: Vec<(u8, usize, f32, f32, AnyElement)> = Vec::new();
    for (index, annotation) in annotations.iter().enumerate() {
        let chosen = selected == Some(&annotation.id);
        let key = ElementId::from((id.clone(), format!("annotation-{}", annotation.id)));
        let label = div()
            .id(key.clone())
            .test_support()
            .aria_label(annotation.label.clone())
            .flex()
            .flex_col()
            .gap(s.gap_sm())
            .min_h(s.target_min())
            .min_w(s.target_min())
            .rounded(a.radius())
            .map(|label| if chosen { label.border_2().border_color(palette.ink.gpui()) } else { label.border_1().border_color(a.workspace_colors().edge.gpui()) })
            .bg(palette.raised.gpui())
            .px(s.inset_sm())
            .py(s.inset_sm())
            .shadow(a.shadow(crate::ShadowStep::Sm))
            .text_color(palette.ink.gpui())
            .child(a.text(TextRole::Caption).font_weight(FontWeight::MEDIUM).max_w(measure).child(annotation.label.clone()))
            .children(
                annotation
                    .description
                    .clone()
                    .map(|text| a.text(TextRole::Caption).max_w(measure).text_color(palette.muted.gpui()).child(text)),
            );
        let (label, focused) = match select {
            None => (label.into_any_element(), false),
            Some(select) => {
                let focus = window
                    .use_keyed_state(key, cx, |_, cx| cx.focus_handle().tab_index(0).tab_stop(true))
                    .read(cx)
                    .clone();
                let (select, id) = (select.clone(), annotation.id.clone());
                let label = label
                    .role(Role::Button)
                    .aria_toggled(if chosen { Toggled::True } else { Toggled::False })
                    .track_focus(&focus)
                    .cursor_pointer()
                    .on_mouse_down(gpui_kit::MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(move |_, window, cx| select(id.clone(), window, cx));
                let label = crate::base::focus::keyboard_ring(label, a.workspace_colors().focus.gpui());
                (label.into_any_element(), focus.is_focused(window))
            }
        };
        let rank = if focused { 0 } else { 2 - u8::from(chosen) };
        order.push((rank, index, view.x + annotation.x * view.scale, view.y + annotation.y * view.scale, label));
    }
    order.sort_by_key(|(rank, index, ..)| (*rank, *index));
    canvas(
        move |bounds, window, cx| {
            let room = bounds.size;
            let mut taken: Vec<gpui_kit::Bounds<Pixels>> = Vec::new();
            let mut shown = Vec::new();
            for (rank, _, x, y, mut label) in order {
                let (x, y) = (px(x), px(y));
                let own = label.layout_as_root(size(AvailableSpace::MaxContent, AvailableSpace::MaxContent), window, cx);
                let left = (x - own.width / 2.).min(room.width - own.width).max(px(0.));
                let top = (y - own.height).min(room.height - own.height).max(px(0.));
                let place = gpui_kit::Bounds { origin: point(left, top), size: own };
                let visible = x >= px(0.) && x <= room.width && y >= px(0.) && y <= room.height;
                if rank == 0 || visible && !taken.iter().any(|other| place.intersects(other)) {
                    label.prepaint_at(bounds.origin + place.origin, window, cx);
                    taken.push(place);
                    shown.push(label);
                }
            }
            shown
        },
        |_, shown, window, cx| {
            for mut label in shown {
                label.paint(window, cx);
            }
        },
    )
    .absolute()
    .inset_0()
    .into_any_element()
}

impl RenderOnce for SceneViewport {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = self.appearance.for_app(cx);
        let s = a.spatial();
        let reduced = cx.reduce_motion();
        let id = self.id.clone();
        let local = window.use_keyed_state((id.clone(), "follow"), cx, |_, _| Local::default());
        let following = self.following.unwrap_or(local.read(cx).following);
        let set: FollowingChange = {
            let (local, change) = (local.clone(), self.on_following_change.clone());
            Rc::new(move |next, reason, window, cx| {
                local.update(cx, |state, cx| {
                    state.following = next;
                    cx.notify();
                });
                if let Some(change) = &change {
                    change(next, reason, window, cx);
                }
            })
        };
        let followed = self.follow.flatten();
        let reason = following.then_some(()).and(match followed {
            _ if reduced => Some(SceneFollowReason::ReducedMotion),
            None => Some(SceneFollowReason::Unavailable),
            Some(_) => None,
        });
        if local.read(cx).reported != reason {
            local.update(cx, |state, _| state.reported = reason);
            if let Some(reason) = reason {
                let set = set.clone();
                window.defer(cx, move |window, cx| set(false, reason, window, cx));
            }
        }

        let mut viewport = self.viewport;
        viewport.target = followed.filter(|_| following && !reduced).or(self.focus);
        viewport.grid = self.grid.then(|| a.palette().border_muted().gpui());
        if following {
            let set = set.clone();
            viewport = viewport.on_navigate(move |window, cx| set(false, SceneFollowReason::Navigate, window, cx));
        }
        if !self.annotations.is_empty() {
            let (a, id, annotations) = (a.clone(), id.clone(), self.annotations);
            let (selected, select) = (self.selected, self.on_annotation_select);
            viewport = viewport.overlay(move |view, window, cx| {
                labels(&a, &id, &annotations, selected.as_ref(), select.as_ref(), *view, window, cx)
            });
        }
        let controls = self.follow.map(|target| {
            let on = following && !reduced;
            div()
                .mt(s.gap_sm())
                .flex()
                .flex_wrap()
                .items_center()
                .gap(s.gap_sm())
                .child(
                    Button::new(&a, (id, "following"), if following { self.pause_follow_label } else { self.follow_label })
                        .size(ControlSize::Sm)
                        .variant(ButtonVariant::Secondary)
                        .pressed(on)
                        .disabled(target.is_none() || reduced)
                        .on_click(move |_, window, cx| set(!following, SceneFollowReason::Control, window, cx)),
                )
                .when(reduced, |row| {
                    row.child(a.text(TextRole::Caption).text_color(a.palette().muted.gpui()).child(self.reduced_motion_label))
                })
        });
        div().relative().min_w_0().w_full().child(viewport).children(controls)
    }
}
