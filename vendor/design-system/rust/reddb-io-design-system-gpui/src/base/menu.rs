use super::menu_surface::{MenuAsks, MenuLook, MenuState, OpenChange, Start};
use super::{Button, ButtonVariant, IconButton, Kbd, KbdSize};
use crate::{Appearance, ControlSize, IconName, specs::dropdown_menu as menu_spec};
use gpui_kit::{
    AnyElement, App, ClickEvent, ElementId, FocusHandle, InteractiveElement as _, IntoElement, KeyDownEvent,
    ParentElement as _, Pixels, RenderOnce, SharedString, Styled as _, TestSupportExt as _, Window,
    base::{Align, ElementExt as _, Placement},
    component::Icon,
    div,
    prelude::FluentBuilder as _,
    px,
};
use std::rc::Rc;

/// A menu or palette command. The app owns its behavior and availability.
#[derive(Clone)]
pub struct MenuAction {
    pub(crate) label: SharedString,
    pub(crate) icon: Option<IconName>,
    pub(crate) keywords: Vec<SharedString>,
    pub(crate) shortcut: Vec<SharedString>,
    pub(crate) disabled: bool,
    pub(crate) checked: Option<bool>,
    pub(crate) invoke: Rc<dyn Fn(&mut Window, &mut App)>,
}
impl MenuAction {
    pub fn new(
        label: impl Into<SharedString>,
        invoke: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            icon: None,
            invoke: Rc::new(invoke),
            disabled: false,
            checked: None,
            keywords: Vec::new(),
            shortcut: Vec::new(),
        }
    }
    /// A glyph before the label, in a menu that shows them.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }
    /// Makes the row a checkable option and marks it when `true`, for a menu
    /// that picks a value or toggles a setting. Unset rows are plain actions.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    /// The keys that run the command, shown as key caps after its label in a menu that shows
    /// them. The application still binds them.
    pub fn shortcut(mut self, keys: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.shortcut = keys.into_iter().map(Into::into).collect();
        self
    }
    pub fn keywords(mut self, keywords: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.keywords = keywords.into_iter().map(Into::into).collect();
        self
    }
}
/// A menu's rows in order: a command, or a run of related ones that stands apart.
#[derive(Clone)]
pub enum MenuEntry {
    Action(MenuAction),
    Group { heading: Option<SharedString>, actions: Vec<MenuAction> },
}

impl MenuEntry {
    /// Related commands under their name.
    pub fn group(heading: impl Into<SharedString>, actions: impl IntoIterator<Item = MenuAction>) -> Self {
        Self::Group { heading: Some(heading.into()), actions: actions.into_iter().collect() }
    }

    /// Related commands with no name, between lines.
    pub fn section(actions: impl IntoIterator<Item = MenuAction>) -> Self {
        Self::Group { heading: None, actions: actions.into_iter().collect() }
    }
}

impl From<MenuAction> for MenuEntry {
    fn from(action: MenuAction) -> Self {
        Self::Action(action)
    }
}

/// The runs of rows between a menu's lines: single commands in a row are one run.
pub(crate) fn menu_groups(entries: &[MenuEntry]) -> Vec<(Option<SharedString>, Vec<MenuAction>)> {
    let mut groups: Vec<(Option<SharedString>, Vec<MenuAction>)> = Vec::new();
    let mut running = false;
    for entry in entries {
        match entry {
            MenuEntry::Action(action) if running => {
                groups.last_mut().expect("a run has begun").1.push(action.clone());
            }
            MenuEntry::Action(action) => {
                groups.push((None, vec![action.clone()]));
                running = true;
            }
            MenuEntry::Group { heading, actions } => {
                if !actions.is_empty() {
                    groups.push((heading.clone(), actions.clone()));
                }
                running = false;
            }
        }
    }
    groups
}

/// A menu's row as the shared Spec draws it, at its size's exact height. `glyphs` keeps the
/// glyphs' column, so the labels of a menu that has some stay on one line.
pub(crate) fn menu_row(a: &Appearance, size: DropdownMenuSize, action: &MenuAction, glyphs: bool) -> gpui_kit::Div {
    let slots = menu_spec::resolve(menu_spec::Props { size });
    let s = a.spatial();
    let (height, glyph) = match size {
        DropdownMenuSize::Xs => (s.control_height_xs(), a.caption_glyph()),
        DropdownMenuSize::Sm => (s.control_height_sm(), a.label_glyph()),
        DropdownMenuSize::Md => (s.control_height_md(), a.label_glyph()),
        DropdownMenuSize::Lg => (s.control_height_lg(), a.label_glyph()),
        DropdownMenuSize::Xl => (s.control_height_xl(), a.body_glyph()),
    };
    slots
        .item
        .apply(div(), a)
        .h(height)
        .flex_none()
        .cursor_default()
        .when(action.disabled, |row| row.opacity(0.5))
        .when(glyphs, |row| {
            let mark = action.icon.as_ref().map(|icon| icon.render(px(glyph.size)));
            row.child(div().flex_none().size(px(glyph.size)).mr(px(glyph.gap)).children(mark))
        })
        .child(div().min_w_0().truncate().child(action.label.clone()))
        .when(!action.shortcut.is_empty(), |row| {
            let keys = Kbd::text(a, "shortcut", "").keys(action.shortcut.clone()).size(KbdSize::ExtraSmall);
            row.child(div().flex_none().ml_auto().pl(s.inset_md()).child(keys))
        })
        .when(action.checked == Some(true), |row| {
            row.child(div().flex_none().ml_auto().pl(px(glyph.gap)).child(IconName::Check.render(px(glyph.size))))
        })
}

/// A DropdownMenu's size, relative to Density: `Xs` for a dense tool strip,
/// then `Sm`, `Md` (default), `Lg` and `Xl`. The shared Spec owns each row's height,
/// inset and type role; the trigger is a Button of the same step.
pub type DropdownMenuSize = menu_spec::Size;

/// The Button step of a menu that names its rows' size.
impl From<DropdownMenuSize> for ControlSize {
    fn from(size: DropdownMenuSize) -> Self {
        match size {
            DropdownMenuSize::Xs => Self::Xs,
            DropdownMenuSize::Sm => Self::Sm,
            DropdownMenuSize::Md => Self::Md,
            DropdownMenuSize::Lg => Self::Lg,
            DropdownMenuSize::Xl => Self::Xl,
        }
    }
}

/// The rows under a trigger of each step: smaller ones read at `Xs`, larger at `Xl`.
fn rows_size(step: ControlSize) -> DropdownMenuSize {
    match step {
        ControlSize::ThreeXs | ControlSize::TwoXs | ControlSize::Xs => DropdownMenuSize::Xs,
        ControlSize::Sm => DropdownMenuSize::Sm,
        ControlSize::Md => DropdownMenuSize::Md,
        ControlSize::Lg => DropdownMenuSize::Lg,
        ControlSize::Xl | ControlSize::TwoXl => DropdownMenuSize::Xl,
    }
}

/// The actions behind a named Button.
///
/// Enter, Space, Down or a click opens it and Escape closes it; the arrows, Home, End and a
/// letter go along the rows. The focus comes back to the Button. A disabled row fades to half and
/// cannot be chosen, and a checked one carries its mark at its end.
#[derive(IntoElement)]
pub struct DropdownMenu {
    a: Appearance,
    id: ElementId,
    trigger_label: SharedString,
    content_label: Option<SharedString>,
    items: Vec<MenuEntry>,
    open: Option<bool>,
    size: Option<ControlSize>,
    variant: ButtonVariant,
    disabled: bool,
    side: Placement,
    align: Align,
    side_offset: Option<Pixels>,
    collision_padding: Pixels,
    trigger: Option<AnyElement>,
    trigger_icon: Option<Icon>,
    focus: Option<(FocusHandle, bool)>,
    on_open_change: Option<OpenChange>,
}

impl DropdownMenu {
    /// `trigger_label` names the Button. `items` are the rows in order: [`MenuAction`]s, or
    /// [`MenuEntry`] groups that stand apart. The Button has the ID `(id, "trigger")`, the open
    /// menu `(id, "menu")` and its rows `(id, "item-0")`, `(id, "item-1")` and so on.
    pub fn new(
        a: &Appearance,
        id: impl Into<ElementId>,
        trigger_label: impl Into<SharedString>,
        items: impl IntoIterator<Item = impl Into<MenuEntry>>,
    ) -> Self {
        Self {
            a: a.clone(),
            id: id.into(),
            trigger_label: trigger_label.into(),
            content_label: None,
            items: items.into_iter().map(Into::into).collect(),
            open: None,
            size: None,
            variant: ButtonVariant::Secondary,
            disabled: false,
            side: Placement::Bottom,
            align: Align::Start,
            side_offset: None,
            collision_padding: px(8.),
            trigger: None,
            trigger_icon: None,
            focus: None,
            on_open_change: None,
        }
    }

    /// The accessible name of the open menu; the Button's by default.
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

    /// Sets the trigger Button's step; its group's by default. The rows follow it from
    /// `Xs` to `Xl`, and a [`DropdownMenuSize`] names both.
    pub fn size(mut self, size: impl Into<ControlSize>) -> Self {
        self.size = Some(size.into());
        self
    }

    /// Sets the trigger Button's emphasis; `Secondary` by default.
    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Disables the trigger, so the menu cannot open.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The preferred side of the Button; the other one when it has no room. `Bottom` by default.
    pub fn side(mut self, side: Placement) -> Self {
        self.side = side;
        self
    }

    /// The preferred alignment along the side. `Start` by default.
    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    /// The distance from the Button to the menu; the region's `gap-md` by default.
    pub fn side_offset(mut self, offset: impl Into<Pixels>) -> Self {
        self.side_offset = Some(offset.into());
        self
    }

    /// The distance the menu keeps from the window's edges; 8px by default.
    pub fn collision_padding(mut self, padding: impl Into<Pixels>) -> Self {
        self.collision_padding = padding.into();
        self
    }

    /// What the Button draws in place of its label, which stays its accessible name.
    pub fn trigger(mut self, content: impl IntoElement) -> Self {
        self.trigger = Some(content.into_any_element());
        self
    }

    /// A square Button with a glyph in place of the label, which stays its name and its hint.
    pub fn trigger_icon(mut self, icon: impl Into<Icon>) -> Self {
        self.trigger_icon = Some(icon.into());
        self
    }

    /// Focuses through a bar's own handle, and whether Tab stops at it.
    pub(crate) fn managed_focus(mut self, focus: &FocusHandle, stop: bool) -> Self {
        self.focus = Some((focus.clone(), stop));
        self
    }
}

impl RenderOnce for DropdownMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.a.for_app(cx);
        let step = self.size.unwrap_or(a.control_size());
        let state = window.use_keyed_state((self.id.clone(), "menu-state"), cx, |_, cx| MenuState::new(cx));
        let own = window.use_keyed_state((self.id.clone(), "menu-trigger"), cx, |_, cx| cx.focus_handle()).read(cx).clone();
        let (focus, stop) = self.focus.unwrap_or((own.tab_index(0), true));
        let stop = stop && !self.disabled;
        let asks = MenuAsks { state: state.clone(), held: self.open, change: self.on_open_change };
        let menu = asks.menu(&self.items, window, cx);
        let open = menu.is_some();

        let click = {
            let (asks, focus) = (asks.clone(), focus.clone());
            move |event: &ClickEvent, window: &mut Window, cx: &mut App| {
                let start = if matches!(event, ClickEvent::Keyboard(_)) { Start::First } else { Start::Surface };
                if asks.is_open(cx) {
                    asks.close(window, cx);
                } else {
                    asks.show(start, None, Some(focus.clone()), window, cx);
                }
            }
        };
        let button = if let Some(icon) = self.trigger_icon {
            IconButton::new(a, (self.id.clone(), "trigger"), self.trigger_label.clone(), icon)
                .variant(self.variant)
                .size(step)
                .disabled(self.disabled)
                .held(open)
                .expanded(open)
                .managed_focus(&focus, stop)
                .on_click(click)
                .into_any_element()
        } else {
            Button::new(a, (self.id.clone(), "trigger"), self.trigger_label.clone())
                .variant(self.variant)
                .size(step)
                .disabled(self.disabled)
                .holds_menu(open)
                .managed_focus(&focus.clone().tab_stop(stop))
                .when_some(self.trigger, |button, content| button.contents([content]))
                .on_click(click)
                .into_any_element()
        };
        // The keyboard opens it at the end nearest the key.
        let keys = {
            let (asks, focus, disabled) = (asks.clone(), focus.clone(), self.disabled);
            move |event: &KeyDownEvent, window: &mut Window, cx: &mut App| {
                if disabled || event.keystroke.modifiers.modified() || !focus.is_focused(window) || asks.is_open(cx) {
                    return;
                }
                let start = match event.keystroke.key.as_str() {
                    "down" => Start::First,
                    "up" => Start::Last,
                    _ => return,
                };
                cx.stop_propagation();
                asks.show(start, None, Some(focus.clone()), window, cx);
            }
        };
        let place = state.read(cx).place;
        let popup = menu.zip(place).map(|(menu, place)| {
            let look = MenuLook {
                id: self.id.clone(),
                rows: "item".into(),
                label: self.content_label.unwrap_or(self.trigger_label),
                size: rows_size(step),
                width: None,
                from: place,
                side: self.side,
                align: self.align,
                offset: self.side_offset.unwrap_or(a.spatial().gap_md()),
                margin: self.collision_padding,
            };
            let close = Rc::new(move |window: &mut Window, cx: &mut App| asks.close(window, cx));
            // The Button answers its own click.
            menu.render(a, look, close, move |at| place.contains(at), window, cx)
        });
        div()
            .id(self.id)
            .test_support()
            .relative()
            .flex_none()
            .on_key_down(keys)
            .child(div().child(button).on_prepaint(move |bounds, _, cx| {
                if state.read(cx).place != Some(bounds) {
                    state.update(cx, |state, cx| {
                        state.place = Some(bounds);
                        cx.notify();
                    });
                }
            }))
            .children(popup)
    }
}
