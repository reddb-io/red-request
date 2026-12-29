//! DeveloperPanel: the web's `developer-panel.ts`: a dock at the bottom of an application,
//! to read what it is doing.
use super::explorer::quiet;
use crate::base::{ButtonVariant, FieldSize, IconButton, IconSize, TabItem, Tabs, motion, spec_sizes::field_step};
use crate::{Appearance, ContainerStep, Elevation, IconName, specs::developer_panel as spec};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, Bounds, ClickEvent, Div, ElementId, Entity, InteractiveElement as _, IntoElement, KeyDownEvent,
    MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement as _, Pixels, RenderOnce, Role, SharedString,
    StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window,
    base::{ElementExt as _, LayoutDirection}, canvas, div, px,
};
use std::cell::Cell;
use std::rc::Rc;

/// The least a person can make the panel, where there is room for it.
const LEAST: f32 = 160.;

/// `clampDeveloperPanelHeight`.
fn clamp(height: f32, available: f32) -> f32 {
    let limit = available.max(0.);
    height.max(LEAST.min(limit)).min(limit)
}

/// `developerPanelHeightForKey`: arrows by a fiftieth of the room, Home for all of it, End
/// for the least.
fn height_for(key: &str, height: f32, available: f32) -> Option<f32> {
    let step = (available * 0.02).max(1.);
    let height = match key {
        "up" => height + step,
        "down" => height - step,
        "home" => available,
        "end" => 0.,
        _ => return None,
    };
    Some(clamp(height, available))
}

type Slot = Rc<dyn Fn(&SharedString, &mut Window, &mut App) -> AnyElement>;

/// What the panel keeps: its size and the context it shows.
#[derive(Default)]
struct Held {
    open: bool,
    maximized: bool,
    height: Option<f32>,
    context: SharedString,
    room: Option<Bounds<Pixels>>,
}

/// A dock at the bottom of its parent, with a body for each context. The parent needs a
/// size and `relative()`.
#[derive(IntoElement)]
pub struct DeveloperPanel {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    size: FieldSize,
    open: Option<bool>,
    desktop_only: bool,
    contexts: Vec<(SharedString, SharedString)>,
    content: Slot,
    toolbar: Option<Slot>,
    toolbar_contexts: Option<Vec<SharedString>>,
    actions: Option<AnyElement>,
    on_open_change: Option<Rc<dyn Fn(bool, &mut Window, &mut App)>>,
}

impl DeveloperPanel {
    /// `content` draws the body of a context, or of "content" when there are none.
    pub fn new<E: IntoElement>(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        content: impl Fn(&SharedString, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            size: FieldSize::default(),
            open: None,
            desktop_only: false,
            contexts: Vec::new(),
            content: Rc::new(move |context, window, cx| content(context, window, cx).into_any_element()),
            toolbar: None,
            toolbar_contexts: None,
            actions: None,
            on_open_change: None,
        }
    }

    /// The header, the names and the body's type together, relative to Density. Defaults to `Md`.
    /// Every control in the header stands one step below it, all at one height; give the
    /// application's own (`header_actions`, `context_toolbar`) the same step, and a
    /// [`super::DeveloperRequestInspector`] inside the panel's own size.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    /// Whether the panel is open. Without it the panel starts closed and keeps its state.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Leaves the panel out of a window narrower than a desktop.
    pub fn desktop_only(mut self, desktop_only: bool) -> Self {
        self.desktop_only = desktop_only;
        self
    }

    /// The contexts, each a tab with its value and its name.
    pub fn contexts(mut self, contexts: impl IntoIterator<Item = (impl Into<SharedString>, impl Into<SharedString>)>) -> Self {
        self.contexts = contexts.into_iter().map(|(value, label)| (value.into(), label.into())).collect();
        self
    }

    /// Draws the controls of a context under the header.
    pub fn context_toolbar<E: IntoElement>(
        mut self,
        toolbar: impl Fn(&SharedString, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.toolbar = Some(Rc::new(move |context, window, cx| toolbar(context, window, cx).into_any_element()));
        self
    }

    /// The contexts that have the toolbar. Without this, all of them.
    pub fn toolbar_contexts(mut self, contexts: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.toolbar_contexts = Some(contexts.into_iter().map(Into::into).collect());
        self
    }

    /// Controls in the header, before the panel's own.
    pub fn header_actions(mut self, actions: impl IntoElement) -> Self {
        self.actions = Some(actions.into_any_element());
        self
    }

    /// Called when the person opens or closes the panel.
    pub fn on_open_change(mut self, change: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_open_change = Some(Rc::new(change));
        self
    }
}

impl RenderOnce for DeveloperPanel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // Every control in the header stands one step below the panel.
        let controls = self.size.header();
        let a = &self.appearance.with_control_size(controls);
        let slots = spec::resolve(spec::Props { size: field_step!(spec, self.size) });
        let s = a.spatial();
        let id = self.id;
        let held = window.use_keyed_state((id.clone(), "held"), cx, |_, _| Held::default());
        // The web's `md`, where a desktop starts.
        if self.desktop_only && window.viewport_size().width < px(768.) {
            return div().id(id).into_any_element();
        }
        let state = held.read(cx);
        let open = self.open.unwrap_or(state.open);
        let maximized = state.maximized;
        let room = state.room.map(|room| room.size.height.as_f32());
        // Half of the window and 35rem at most, until the person says otherwise.
        let own = (window.viewport_size().height.as_f32() * 0.5).min(560.);
        let height = state.height.unwrap_or(own).min(room.unwrap_or(f32::MAX));
        let narrow = state.room.is_some_and(|room| room.size.width < a.container(ContainerStep::Lg));
        let context = match self.contexts.iter().find(|(value, _)| *value == state.context).or(self.contexts.first()) {
            Some((value, _)) => value.clone(),
            None => "content".into(),
        };

        let set = {
            let (held, change) = (held.clone(), self.on_open_change);
            Rc::new(move |open: bool, window: &mut Window, cx: &mut App| {
                held.update(cx, |held, cx| {
                    held.open = open;
                    cx.notify();
                });
                if let Some(change) = &change {
                    change(open, window, cx);
                }
            })
        };
        // Opened while it is watched, the panel rises from the bar it was, its header first, as
        // the web's `[data-dock-rising]`: its box is final at once and the frame cuts what is
        // still under the edge it stands on.
        let risen = motion::unfold_progress((id.clone(), "dock"), open, a, window, cx);
        let tall = if maximized { room.unwrap_or(height) } else { height };
        let under = px((tall - a.control_height(Some(controls)).as_f32()).max(0.) * (1. - risen));
        // Another context comes in from the side it was turned to, as the web's Tabs bring theirs.
        let place = self.contexts.iter().position(|(value, _)| *value == context).unwrap_or(0);
        let rtl = LayoutDirection::global(cx).is_rtl();
        let page = motion::page_turn((id.clone(), "context").into(), place as i64, rtl, a, window, cx);
        let turning = |part: Div| {
            part.when_some(page, |part, page| part.relative().left(page.shift).opacity(page.opacity))
        };
        let panel = slots
            .root
            .apply(div(), a)
            .id(id.clone())
            .test_support()
            .role(Role::Region)
            .aria_label(self.label.clone())
            .absolute()
            .left_0()
            .right_0()
            .bottom(-under)
            .occlude()
            .when(page.is_some(), |panel| panel.overflow_hidden())
            .shadow(a.elevation_shadow(Elevation::Overlay));
        // The room is the parent's box, so the panel never grows past it.
        let frame = {
            let held = held.clone();
            move |panel: AnyElement| {
                div()
                    .absolute()
                    .inset_0()
                    .when(risen < 1., |frame| frame.overflow_hidden())
                    .on_prepaint(move |bounds, _, cx| {
                        if held.read(cx).room != Some(bounds) {
                            held.update(cx, |held, cx| {
                                held.room = Some(bounds);
                                cx.notify();
                            });
                        }
                    })
                    .child(panel)
                    .into_any_element()
            }
        };
        // The room around a name, a Button's of its step.
        let inset = match self.size {
            FieldSize::Xs => s.gap_sm(),
            FieldSize::Sm => s.gap_md(),
            FieldSize::Md => s.inset_sm(),
            FieldSize::Lg => s.inset_md(),
            FieldSize::Xl => s.inset_lg(),
        };
        if !open {
            let bar = quiet(a, (id.clone(), "open"), self.label.clone(), None, move |window, cx| set(true, window, cx))
                .aria_expanded(false);
            let bar = slots
                .label
                .apply_styled(bar, a)
                .items_center()
                .w_full()
                .h(a.control_height(Some(controls)))
                .px(inset)
                .child(self.label);
            return frame(panel.child(slots.bar.apply(div(), a).child(bar)).into_any_element());
        }

        let title = {
            let set = set.clone();
            let title = quiet(a, (id.clone(), "title"), self.label.clone(), None, move |window, cx| {
                cx.stop_propagation();
                set(false, window, cx)
            })
            .aria_expanded(true);
            slots
                .title
                .apply_styled(title, a)
                .items_center()
                .flex_none()
                .max_w_full()
                .h(a.control_height(Some(controls)))
                .px(inset)
                .rounded(a.radius())
                .child(div().truncate().child(self.label))
        };
        let window_controls = {
            let (grown, icon) = if maximized {
                ("Restore panel size", IconName::Restore)
            } else {
                ("Maximize panel", IconName::Maximize)
            };
            // The glyph in a window control: a square under `Sm` has no room for the medium one.
            let glyph = match self.size {
                FieldSize::Xs | FieldSize::Sm => IconSize::Sm,
                FieldSize::Md | FieldSize::Lg => IconSize::Md,
                FieldSize::Xl => IconSize::Lg,
            };
            let (held, set) = (held.clone(), set.clone());
            slots
                .actions
                .apply(div(), a)
                // The header closes the panel; a press on a control is the control's.
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .children(self.actions)
                .child(
                    IconButton::new(a, (id.clone(), "maximize"), grown, icon)
                        .variant(ButtonVariant::Ghost)
                        .size(controls)
                        .glyph_size(glyph)
                        .on_click(move |_, _, cx| {
                            held.update(cx, |held, cx| {
                                held.maximized = !held.maximized;
                                cx.notify();
                            })
                        }),
                )
                .child(
                    IconButton::new(a, (id.clone(), "close"), "Close", IconName::X)
                        .variant(ButtonVariant::Ghost)
                        .size(controls)
                        .glyph_size(glyph)
                        .on_click(move |_, window, cx| set(false, window, cx)),
                )
        };
        let shut = move |_: &ClickEvent, window: &mut Window, cx: &mut App| set(false, window, cx);
        // The name starts where the closed bar starts it, over the text of the rows under it.
        let header = slots
            .header
            .apply(div(), a)
            .pl_0()
            .id((id.clone(), "header"))
            .test_support()
            .on_click(shut);
        let header = if self.contexts.is_empty() {
            header.justify_between().child(title).child(window_controls)
        } else {
            let held = held.clone();
            let items = self.contexts.into_iter().map(|(value, label)| TabItem::tab(value, label));
            let tabs = Tabs::new(a, (id.clone(), "contexts"), "Developer contexts", items)
                .size(controls.into())
                .list_only(true)
                .bare(true)
                .value(context.clone())
                .on_change(move |context, _, cx| {
                    held.update(cx, |held, cx| {
                        held.context = context.clone();
                        cx.notify();
                    })
                });
            let tabs = div().on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation()).child(tabs);
            let (title, window_controls) = (div().self_center().child(title), window_controls.self_center());
            let header = header.items_end().gap_y(px(0.)).child(title);
            if narrow {
                header.justify_between().child(window_controls).child(tabs.w_full())
            } else {
                header.flex_nowrap().child(tabs.min_w_0()).child(div().flex_1()).child(window_controls)
            }
        };
        let toolbar = self
            .toolbar
            .filter(|_| self.toolbar_contexts.as_ref().is_none_or(|contexts| contexts.contains(&context)))
            .map(|toolbar| turning(slots.toolbar.apply(div(), a)).items_center().child(toolbar(&context, window, cx)));
        let body = turning(slots.body.apply_text(div(), a))
            .id((id.clone(), "body"))
            .test_support()
            .overflow_y_scroll()
            .child((self.content)(&context, window, cx));
        let edge = (!maximized).then(|| resize(a, &id, &held, room.unwrap_or(height), height, window, cx));
        let panel = panel
            .map(|panel| if maximized { panel.top(under) } else { panel.h(px(height)) })
            .child(header)
            .children(toolbar)
            .child(body)
            .children(edge);
        frame(panel.into_any_element())
    }
}

/// The edge a person drags, or moves with the keyboard, to change the height.
fn resize(
    a: &Appearance,
    id: &ElementId,
    held: &Entity<Held>,
    room: f32,
    height: f32,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let drag = window
        .use_keyed_state((id.clone(), "drag"), cx, |_, _| Rc::new(Cell::new(None::<(Pixels, f32)>)))
        .read(cx)
        .clone();
    let go = {
        let held = held.clone();
        move |height: f32, cx: &mut App| {
            held.update(cx, |held, cx| {
                held.height = Some(height);
                cx.notify();
            })
        }
    };
    let (start, key) = (drag.clone(), go.clone());
    let focus = a.workspace_colors().focus.gpui();
    let hover = a.workspace_colors().edge.gpui();
    let bar = div()
        .h(px(4.))
        .w_full()
        .bg(a.palette().border_muted().gpui())
        .group_hover("developer-panel-edge", move |bar| bar.bg(hover));
    let follow = canvas(
        |_, _, _| {},
        move |_, (), window, _| {
            // A drag goes on outside the edge, until the button comes up.
            let from = drag.clone();
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
                let Some((y, height)) = from.get().filter(|_| phase.capture()) else { return };
                if event.pressed_button != Some(MouseButton::Left) {
                    return from.set(None);
                }
                go(clamp(height + (y - event.position.y).as_f32(), room), cx);
            });
            window.on_mouse_event(move |_: &MouseUpEvent, _, _, _| drag.set(None));
        },
    );
    div()
        .id((id.clone(), "resize"))
        .test_support()
        .role(Role::Splitter)
        .aria_label("Resize developer panel")
        .aria_min_numeric_value(f64::from(LEAST.min(room).round()))
        .aria_max_numeric_value(f64::from(room.round()))
        .aria_numeric_value(f64::from(height.round()))
        .tab_index(0)
        .group("developer-panel-edge")
        // The line is four pixels; ten more on each side take the pointer.
        .absolute()
        .top(px(-10.))
        .left_0()
        .right_0()
        .h(px(24.))
        .pt(px(10.))
        .cursor_row_resize()
        .focus_visible(move |style| crate::base::motion::focus_ring(style, focus))
        // What lies under the edge does not take the press, and the edge takes the focus.
        .occlude()
        .on_mouse_down(MouseButton::Left, move |event: &MouseDownEvent, _, _| {
            start.set(Some((event.position.y, height)));
        })
        .on_key_down(move |event: &KeyDownEvent, _, cx| {
            if let Some(height) = height_for(&event.keystroke.key, height, room) {
                cx.stop_propagation();
                key(height, cx);
            }
        })
        .child(bar)
        .child(follow.absolute().size_0())
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_height_stays_in_the_room_there_is() {
        assert_eq!([50., 300., 900.].map(|height| clamp(height, 600.)), [160., 300., 600.]);
        assert_eq!(clamp(50., 100.), 100.);
        let keys = ["up", "down", "home", "end", "a"].map(|key| height_for(key, 300., 600.));
        assert_eq!(keys, [Some(312.), Some(288.), Some(600.), Some(160.), None]);
    }
}
