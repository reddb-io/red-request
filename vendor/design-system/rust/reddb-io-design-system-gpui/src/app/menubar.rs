//! A bar of menus over a workspace, as the web's `Menubar`.
use crate::base::menu_surface::{Menu, MenuFocus, MenuLook, Start, beside};
use crate::base::roving::RovingFocus;
use crate::base::{Button, ButtonVariant, DropdownMenuSize, MenuEntry};
use crate::{Appearance, ControlSize};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    App, Bounds, ClickEvent, ElementId, Entity, InteractiveElement as _, IntoElement, KeyDownEvent,
    ParentElement as _, Pixels, RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _,
    TestSupportExt as _, Window,
    base::{Align, ElementExt as _, Placement},
    div, px,
};
use std::{cell::RefCell, collections::HashMap, rc::Rc};

/// How wide an open menu is: the web's `w-80`.
const WIDTH: f32 = 320.;

/// One menu of the bar: its name and its rows.
#[derive(Clone)]
pub struct MenubarMenu {
    pub id: SharedString,
    pub label: SharedString,
    items: Vec<MenuEntry>,
    disabled: bool,
}

impl MenubarMenu {
    /// The rows in order. A [`MenuEntry::group`] stands apart from the rows around it.
    pub fn new(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        items: impl IntoIterator<Item = impl Into<MenuEntry>>,
    ) -> Self {
        Self { id: id.into(), label: label.into(), items: items.into_iter().map(Into::into).collect(), disabled: false }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

struct MenubarState {
    /// The open menu while the application does not hold it.
    open: Option<SharedString>,
    /// The menu drawn last, to move the focus once when it changes.
    drawn: Option<SharedString>,
    start: Start,
    focus: MenuFocus,
    triggers: RovingFocus<SharedString>,
    /// Where each menu's name is on the window.
    places: Rc<RefCell<HashMap<SharedString, Bounds<Pixels>>>>,
}

type Change = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// The names of a workspace's menus side by side. The arrows go along them, and with a menu
/// open they go from one menu to the next.
#[derive(IntoElement)]
pub struct Menubar {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    menus: Vec<MenubarMenu>,
    value: Option<SharedString>,
    size: DropdownMenuSize,
    wrap: bool,
    side_offset: Option<Pixels>,
    collision_padding: Pixels,
    on_value_change: Option<Change>,
}

impl Menubar {
    /// `label` names the bar for assistive technology. Every menu needs an id of its own.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        menus: impl IntoIterator<Item = MenubarMenu>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            menus: menus.into_iter().collect(),
            value: None,
            size: DropdownMenuSize::Md,
            wrap: true,
            side_offset: None,
            collision_padding: px(8.),
            on_value_change: None,
        }
    }

    /// The open menu, "" for none, when the application holds it.
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Reports the menu that opens, or "" when the last one closes.
    pub fn on_value_change(mut self, change: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_value_change = Some(Rc::new(change));
        self
    }

    /// The height of the names and of the menus' rows.
    pub fn size(mut self, size: DropdownMenuSize) -> Self {
        self.size = size;
        self
    }

    /// Whether the arrows go from the last menu to the first and back, as the web's `loop`.
    /// They do by default.
    pub fn wrap_focus(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    /// The distance from a name to its menu; the region's `gap-md` by default.
    pub fn side_offset(mut self, offset: impl Into<Pixels>) -> Self {
        self.side_offset = Some(offset.into());
        self
    }

    /// The distance a menu keeps from the window's edges; 8px by default.
    pub fn collision_padding(mut self, padding: impl Into<Pixels>) -> Self {
        self.collision_padding = padding.into();
        self
    }
}

/// What the bar's parts ask of it: another menu, or none.
#[derive(Clone)]
struct Asks {
    state: Entity<MenubarState>,
    open: SharedString,
    held: bool,
    change: Option<Change>,
}

impl Asks {
    fn go(&self, next: SharedString, start: Start, window: &mut Window, cx: &mut App) {
        if next == self.open {
            return;
        }
        // The focus goes back to the name whose menu closes before anything else runs.
        if next.is_empty() {
            let trigger = self.state.read(cx).triggers.ensure_target(self.open.clone(), cx);
            trigger.focus(window, cx);
        }
        self.state.update(cx, |state, cx| {
            state.start = start;
            if !self.held {
                state.open = Some(next.clone());
            }
            cx.notify();
        });
        if let Some(change) = &self.change {
            change(&next, window, cx);
        }
    }

    fn close(&self, window: &mut Window, cx: &mut App) {
        self.go(SharedString::default(), Start::Surface, window, cx);
    }
}

impl RenderOnce for Menubar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance.for_app(cx);
        let s = a.spatial();
        let state = window.use_keyed_state((self.id.clone(), "menubar"), cx, |_, cx| MenubarState {
            open: None,
            drawn: None,
            start: Start::Surface,
            focus: MenuFocus::new(cx),
            triggers: RovingFocus::default(),
            places: Rc::default(),
        });
        let open = self.value.clone().or_else(|| state.read(cx).open.clone()).unwrap_or_default();
        let shown = self.menus.iter().find(|menu| menu.id == open && !menu.disabled).cloned();
        let names: Vec<SharedString> = self.menus.iter().filter(|menu| !menu.disabled).map(|menu| menu.id.clone()).collect();
        let asks = Asks { state: state.clone(), open: open.clone(), held: self.value.is_some(), change: self.on_value_change };
        let places = state.read(cx).places.clone();
        let triggers = state.read(cx).triggers.prepare(names.clone(), shown.as_ref().map(|menu| menu.id.clone()), cx);
        let menu = shown.as_ref().map(|menu| Menu::new(&menu.items, &state.read(cx).focus, cx));

        // A menu that has just opened takes the focus; one the application closed gives it back.
        let drawn = shown.as_ref().map(|menu| menu.id.clone());
        let before = state.read(cx).drawn.clone();
        if drawn != before {
            let (start, held) = (state.read(cx).start, state.read(cx).focus.holds(window, cx));
            state.update(cx, |state, _| state.drawn = drawn);
            if let Some(menu) = &menu {
                menu.begin(start, window, cx);
            } else if let Some((trigger, _)) = before.filter(|_| held).and_then(|id| triggers.target(id)) {
                trigger.focus(window, cx);
            }
        }

        let step = ControlSize::from(self.size);
        let buttons: Vec<_> = self
            .menus
            .iter()
            .map(|menu| {
                let on = menu.id == open;
                let (click, over, id, places) = (asks.clone(), asks.clone(), menu.id.clone(), places.clone());
                let name = Button::new(a, (self.id.clone(), menu.id.clone()), menu.label.clone())
                    .variant(ButtonVariant::Ghost)
                    .size(step)
                    .still()
                    .disabled(menu.disabled)
                    .holds_menu(on)
                    .when_some(triggers.target(menu.id.clone()), |name, (focus, _)| name.managed_focus(focus))
                    .on_click({
                        let id = id.clone();
                        move |event, window, cx| {
                            let start = if matches!(event, ClickEvent::Keyboard(_)) { Start::First } else { Start::Surface };
                            if on { click.close(window, cx) } else { click.go(id.clone(), start, window, cx) }
                        }
                    });
                let disabled = menu.disabled;
                div()
                    .id((self.id.clone(), SharedString::from(format!("{id}-place"))))
                    .flex_none()
                    .child(name)
                    // With a menu open the pointer goes along the bar as the arrows do.
                    .when(!disabled && !on && !open.is_empty(), |place| {
                        let id = id.clone();
                        place.on_hover(move |hovered, window, cx| {
                            if *hovered {
                                over.go(id.clone(), Start::Surface, window, cx);
                            }
                        })
                    })
                    .on_prepaint(move |bounds, window, _| {
                        if places.borrow_mut().insert(id.clone(), bounds) != Some(bounds) {
                            window.refresh();
                        }
                    })
            })
            .collect();

        let along = {
            let (asks, names, state, wrap) = (asks.clone(), names.clone(), state.clone(), self.wrap);
            move |event: &KeyDownEvent, window: &mut Window, cx: &mut App| {
                if event.keystroke.modifiers.modified() {
                    return;
                }
                let key = event.keystroke.key.as_str();
                let handle = |id: &SharedString, cx: &App| state.read(cx).triggers.ensure_target(id.clone(), cx);
                let focused = names.iter().position(|id| handle(id, cx).is_focused(window));
                let menu = names.iter().position(|id| *id == asks.open);
                let Some(at) = menu.or(focused) else { return };
                let next = match key {
                    "left" => beside(at, -1, names.len(), wrap),
                    "right" => beside(at, 1, names.len(), wrap),
                    "home" if menu.is_none() => Some(0),
                    "end" if menu.is_none() => names.len().checked_sub(1),
                    "down" | "up" if menu.is_none() => {
                        cx.stop_propagation();
                        return asks.go(names[at].clone(), if key == "down" { Start::First } else { Start::Last }, window, cx);
                    }
                    _ => return,
                };
                cx.stop_propagation();
                let Some(next) = next else { return };
                if menu.is_some() {
                    asks.go(names[next].clone(), Start::First, window, cx);
                } else {
                    handle(&names[next], cx).focus(window, cx);
                    window.refresh();
                }
            }
        };

        let anchor = places.borrow().get(&open).copied();
        let popup = shown.zip(menu).zip(anchor).map(|((shown, menu), place)| {
            let look = MenuLook {
                id: self.id.clone(),
                rows: shown.id,
                label: format!("{} commands", shown.label).into(),
                size: self.size,
                width: Some(px(WIDTH)),
                from: place,
                side: Placement::Bottom,
                align: Align::Start,
                offset: self.side_offset.unwrap_or(s.gap_md()),
                margin: self.collision_padding,
            };
            let close = Rc::new(move |window: &mut Window, cx: &mut App| asks.close(window, cx));
            // A name of the bar answers its own click.
            menu.render(a, look, close, move |at| places.borrow().values().any(|place| place.contains(at)), window, cx)
        });

        div()
            .id(self.id.clone())
            .test_support()
            .role(Role::MenuBar)
            .aria_label(self.label)
            .on_key_down(along)
            .flex()
            .items_center()
            .gap(s.gap_sm())
            .children(buttons)
            .children(popup)
    }
}
