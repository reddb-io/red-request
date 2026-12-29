//! The actions of what is under the pointer, as the web's `ContextMenu`.
use crate::base::menu_surface::{MenuAsks, MenuLook, MenuState, OpenChange, Start};
use crate::base::{Button, DropdownMenuSize, MenuEntry};
use crate::{Appearance, ControlSize};
use gpui_kit::{
    AnyElement, App, Bounds, ElementId, InteractiveElement as _, IntoElement, KeyDownEvent, MouseButton,
    MouseDownEvent, ParentElement, Pixels, RenderOnce, Role, SharedString,
    StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window,
    base::{Align, ElementExt as _, Placement},
    div,
    prelude::FluentBuilder as _,
    px, size,
};
use std::rc::Rc;

/// The menu's distance from the pointer, as the web's.
const FROM_POINTER: f32 = 2.;

/// A menu on the secondary click of its children: a table row, a chart, a region.
///
/// The menu key and Shift+F10 open it too, while the focus is in the children. When they take no
/// focus, offer the same actions in a [`crate::base::DropdownMenu`]. Without children it draws a
/// Button with its name. The open menu has the ID `(id, "menu")` and its rows `(id, "item-0")`,
/// `(id, "item-1")` and so on.
#[derive(IntoElement)]
pub struct ContextMenu {
    appearance: Appearance,
    id: ElementId,
    trigger_label: SharedString,
    content_label: Option<SharedString>,
    items: Vec<MenuEntry>,
    open: Option<bool>,
    disabled: bool,
    size: DropdownMenuSize,
    collision_padding: Pixels,
    on_open_change: Option<OpenChange>,
    children: crate::Children,
}

impl ContextMenu {
    /// `trigger_label` names what the actions are about. `items` are the rows in order:
    /// [`crate::base::MenuAction`]s, or [`MenuEntry`] groups that stand apart.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        trigger_label: impl Into<SharedString>,
        items: impl IntoIterator<Item = impl Into<MenuEntry>>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            trigger_label: trigger_label.into(),
            content_label: None,
            items: items.into_iter().map(Into::into).collect(),
            open: None,
            disabled: false,
            size: DropdownMenuSize::Md,
            collision_padding: px(8.),
            on_open_change: None,
            children: crate::Children::new(),
        }
    }

    /// The accessible name of the open menu; `trigger_label` by default.
    pub fn content_label(mut self, label: impl Into<SharedString>) -> Self {
        self.content_label = Some(label.into());
        self
    }

    /// Whether the menu is open, when the application holds it.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Reports each opening and closing. Store the value when the application holds it.
    pub fn on_open_change(mut self, change: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_open_change = Some(Rc::new(change));
        self
    }

    /// Keeps the menu closed.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The height of the rows, and of the Button when there are no children. `Md` by default.
    pub fn size(mut self, size: DropdownMenuSize) -> Self {
        self.size = size;
        self
    }

    /// The distance the menu keeps from the window's edges; 8px by default.
    pub fn collision_padding(mut self, padding: impl Into<Pixels>) -> Self {
        self.collision_padding = padding.into();
        self
    }
}

impl ParentElement for ContextMenu {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ContextMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance.for_app(cx);
        let state = window.use_keyed_state((self.id.clone(), "menu-state"), cx, |_, cx| MenuState::new(cx));
        let asks = MenuAsks { state: state.clone(), held: self.open, change: self.on_open_change };
        let menu = asks.menu(&self.items, window, cx);
        let bare = self.children.is_empty();
        let disabled = self.disabled;
        let button = bare.then(|| {
            let focus = window.use_keyed_state((self.id.clone(), "menu-trigger"), cx, |_, cx| cx.focus_handle());
            let focus = focus.read(cx).clone().tab_index(0).tab_stop(!disabled);
            Button::new(a, (self.id.clone(), "trigger"), self.trigger_label.clone())
                .size(ControlSize::from(self.size))
                .disabled(disabled)
                .holds_menu(menu.is_some())
                .managed_focus(&focus)
        });
        let press = {
            let asks = asks.clone();
            move |event: &MouseDownEvent, window: &mut Window, cx: &mut App| {
                // The nearest menu answers, not the one around it.
                cx.stop_propagation();
                asks.show(Start::Surface, Some(event.position), None, window, cx);
            }
        };
        let keys = {
            let (asks, state) = (asks.clone(), state.clone());
            move |event: &KeyDownEvent, window: &mut Window, cx: &mut App| {
                let key = &event.keystroke;
                let asked = key.key == "menu" || (key.key == "f10" && key.modifiers.shift);
                if !asked || asks.is_open(cx) {
                    return;
                }
                cx.stop_propagation();
                let corner = state.read(cx).place.map(|place| place.bottom_left());
                asks.show(Start::First, corner, None, window, cx);
            }
        };
        let (at, place) = (state.read(cx).at, state.read(cx).place);
        let from = at.or(place.map(|place| place.bottom_left()));
        let popup = menu.zip(from).map(|(menu, from)| {
            let look = MenuLook {
                id: self.id.clone(),
                rows: "item".into(),
                label: self.content_label.unwrap_or_else(|| self.trigger_label.clone()),
                size: self.size,
                width: None,
                from: Bounds::new(from, size(px(0.), px(0.))),
                side: Placement::Right,
                align: Align::Start,
                offset: px(FROM_POINTER),
                margin: self.collision_padding,
            };
            let close = Rc::new(move |window: &mut Window, cx: &mut App| asks.close(window, cx));
            menu.render(a, look, close, |_| false, window, cx)
        });
        div()
            .id(self.id)
            .test_support()
            .when(!bare, |target| target.role(Role::Group).aria_label(self.trigger_label))
            .when(bare, |target| target.flex().items_start())
            .when(!disabled, |target| target.on_mouse_down(MouseButton::Right, press).on_key_down(keys))
            .children(button)
            .children(self.children)
            .children(popup)
            .on_prepaint(move |bounds, _, cx| {
                if state.read(cx).place != Some(bounds) {
                    state.update(cx, |state, cx| {
                        state.place = Some(bounds);
                        cx.notify();
                    });
                }
            })
    }
}
