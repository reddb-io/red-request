//! The open menu that DropdownMenu, ContextMenu and Menubar share: its rows, its keys and where
//! the focus goes when it opens and closes.
use super::menu::{DropdownMenuSize, MenuAction, MenuEntry, menu_groups, menu_row};
use super::{layer, motion, overlays::overlay, roving::RovingFocus};
use crate::specs::popover as surface_spec;
use crate::{Appearance, Plane, TextRole};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, Bounds, ElementId, Entity, FocusHandle, FontWeight, InteractiveElement as _, IntoElement,
    KeyDownEvent, ParentElement as _, Pixels, Point, Role, SharedString, StatefulInteractiveElement as _, Styled as _,
    TestSupportExt as _, Toggled, Window,
    base::{Align, Placement, Positioner},
    deferred, div, px,
};
use std::rc::Rc;

pub(crate) type OpenChange = Rc<dyn Fn(&bool, &mut Window, &mut App)>;
type Close = Rc<dyn Fn(&mut Window, &mut App)>;

/// The narrowest a menu that follows its rows is: the web's `min-w-48`.
const NARROWEST: f32 = 192.;

/// Where an opened menu starts: under the pointer nothing is marked, from the keyboard an end is.
#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) enum Start {
    Surface,
    First,
    Last,
}

/// The place `step` away from `at` in a row of `count`, over the ends when it wraps.
pub(crate) fn beside(at: usize, step: isize, count: usize, wrap: bool) -> Option<usize> {
    let next = at as isize + step;
    if (0..count as isize).contains(&next) {
        return Some(next as usize);
    }
    (wrap && count > 0).then(|| next.rem_euclid(count as isize) as usize)
}

/// The focus of a menu from one opening to the next: its surface's, and one for each row.
pub(crate) struct MenuFocus {
    surface: FocusHandle,
    rows: RovingFocus<usize>,
}

impl MenuFocus {
    pub(crate) fn new(cx: &App) -> Self {
        Self { surface: cx.focus_handle(), rows: RovingFocus::default() }
    }

    /// Whether the focus is in the menu, or was when it was last drawn.
    pub(crate) fn holds(&self, window: &Window, cx: &App) -> bool {
        self.surface.contains_focused(window, cx)
    }
}

/// How an open menu is drawn and where.
pub(crate) struct MenuLook {
    pub id: ElementId,
    /// What the ids of the rows begin with: `(id, "{rows}-{place}")`.
    pub rows: SharedString,
    pub label: SharedString,
    pub size: DropdownMenuSize,
    /// The menu's own width; without one it is as wide as its rows.
    pub width: Option<Pixels>,
    /// What it opens from.
    pub from: Bounds<Pixels>,
    pub side: Placement,
    pub align: Align,
    pub offset: Pixels,
    pub margin: Pixels,
}

/// The rows of an open menu.
pub(crate) struct Menu {
    groups: Vec<(Option<SharedString>, Vec<MenuAction>)>,
    actions: Vec<MenuAction>,
    enabled: Vec<usize>,
    surface: FocusHandle,
    rows: Vec<FocusHandle>,
}

impl Menu {
    pub(crate) fn new(entries: &[MenuEntry], focus: &MenuFocus, cx: &App) -> Self {
        let groups = menu_groups(entries);
        let actions: Vec<MenuAction> = groups.iter().flat_map(|(_, actions)| actions.iter().cloned()).collect();
        let enabled = actions.iter().enumerate().filter(|(_, action)| !action.disabled).map(|(at, _)| at).collect();
        let rows = (0..actions.len()).map(|at| focus.rows.ensure_target(at, cx)).collect();
        Self { groups, actions, enabled, surface: focus.surface.clone(), rows }
    }

    /// Takes the focus as it opens.
    pub(crate) fn begin(&self, start: Start, window: &mut Window, cx: &mut App) {
        let end = match start {
            Start::Surface => None,
            Start::First => self.enabled.first(),
            Start::Last => self.enabled.last(),
        };
        end.map_or(&self.surface, |at| &self.rows[*at]).focus(window, cx);
    }

    /// `close` also gives the focus back. A press that `spares` says is not outside does not close.
    pub(crate) fn render(
        self,
        a: &Appearance,
        look: MenuLook,
        close: Close,
        spares: impl Fn(&Point<Pixels>) -> bool + 'static,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let (p, s) = (a.palette(), a.spatial());
        let Self { groups, actions, enabled, surface, rows } = self;
        let glyphs = actions.iter().any(|action| action.icon.is_some());
        let mut at = 0;
        let mut body = Vec::new();
        for (index, (heading, group)) in groups.into_iter().enumerate() {
            if index > 0 {
                body.push(div().flex_none().my(px(4.)).h(px(1.)).w_full().bg(p.border_muted().gpui()).into_any_element());
            }
            let title = heading.clone().map(|heading| {
                a.text(TextRole::Caption)
                    .px(s.inset_sm())
                    .py(px(4.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(p.muted.gpui())
                    .child(heading)
            });
            let mut lines = Vec::new();
            for action in group {
                let (row, surface, close) = (rows[at].clone(), surface.clone(), close.clone());
                let (here, lit) = (row.clone(), row.is_focused(window));
                let choose = action.invoke.clone();
                lines.push(
                    menu_row(a, look.size, &action, glyphs)
                        .id((look.id.clone(), SharedString::from(format!("{}-{at}", look.rows))))
                        .test_support()
                        .role(if action.checked.is_some() { Role::MenuItemCheckBox } else { Role::MenuItem })
                        .aria_label(action.label.clone())
                        .when_some(action.checked, |row, on| {
                            row.aria_toggled(if on { Toggled::True } else { Toggled::False })
                        })
                        .track_focus(&row)
                        .when(lit, |row| row.bg(p.selected.gpui()))
                        .when(!action.disabled, |row| {
                            row.on_hover(move |over, window, cx| {
                                if *over {
                                    here.focus(window, cx);
                                } else if here.is_focused(window) {
                                    surface.focus(window, cx);
                                }
                                window.refresh();
                            })
                            .on_click(move |_, window, cx| {
                                close(window, cx);
                                choose(window, cx);
                            })
                        }),
                );
                at += 1;
            }
            // A run with a name is announced by it.
            body.push(
                div()
                    .id((look.id.clone(), SharedString::from(format!("{}-group-{index}", look.rows))))
                    .flex_none()
                    .flex()
                    .flex_col()
                    .when_some(heading, |group, heading| group.role(Role::Group).aria_label(heading))
                    .children(title)
                    .children(lines)
                    .into_any_element(),
            );
        }
        let keys = {
            let close = close.clone();
            move |event: &KeyDownEvent, window: &mut Window, cx: &mut App| {
                let key = event.keystroke.key.as_str();
                if event.keystroke.modifiers.modified() {
                    return;
                }
                let marked = enabled.iter().position(|at| rows[*at].is_focused(window));
                let next = match key {
                    "down" => marked.map_or(Some(0), |at| beside(at, 1, enabled.len(), true)),
                    "up" => marked.map_or(enabled.len().checked_sub(1), |at| beside(at, -1, enabled.len(), true)),
                    "home" => Some(0),
                    "end" => enabled.len().checked_sub(1),
                    "escape" | "tab" => {
                        cx.stop_propagation();
                        return close(window, cx);
                    }
                    "enter" | "space" => {
                        cx.stop_propagation();
                        if let Some(at) = marked {
                            close(window, cx);
                            (actions[enabled[at]].invoke)(window, cx);
                        }
                        return;
                    }
                    // A letter goes to the next row it begins.
                    letter if letter.chars().count() == 1 => {
                        let from = marked.map_or(0, |at| at + 1);
                        (0..enabled.len()).map(|step| (from + step) % enabled.len().max(1)).find(|at| {
                            let first = actions[enabled[*at]].label.chars().next();
                            first.is_some_and(|first| first.to_lowercase().to_string() == letter)
                        })
                    }
                    _ => return,
                };
                if let Some(row) = next.and_then(|at| enabled.get(at)) {
                    cx.stop_propagation();
                    rows[*row].focus(window, cx);
                    window.refresh();
                }
            }
        };
        let view = window.viewport_size();
        let room = view.width - look.margin * 2.;
        let menu = surface_spec::resolve(surface_spec::Props::default())
            .root
            .apply_styled(overlay(a, cx), a)
            .id((look.id.clone(), "menu"))
            .test_support()
            .role(Role::Menu)
            .aria_label(look.label)
            .p(s.inset_sm())
            .flex_col()
            .map(|menu| match look.width {
                Some(width) => menu.w(width.min(room)),
                None => menu.min_w(px(NARROWEST).min(room)).max_w(room),
            })
            .max_h(view.height - look.margin * 2.)
            .overflow_y_scroll()
            .track_focus(&surface)
            .on_key_down(keys)
            .on_mouse_down_out(move |event, window, cx| {
                if !spares(&event.position) {
                    close(window, cx);
                }
            })
            .children(body);
        let menu = motion::surface_pop(div().child(menu), (look.id, "pop"), a);
        let over = layer::popup();
        deferred(
            Positioner::side(look.from)
                .placement(look.side)
                .align(look.align)
                .offset(look.offset)
                .margin(look.margin)
                .occlude()
                .child(crate::on_plane(Plane::Overlay, layer::within(over, menu))),
        )
        .with_priority(over)
        .into_any_element()
    }
}

/// A menu that opens and closes by itself, from a trigger or over a target.
pub(crate) struct MenuState {
    open: bool,
    /// Whether it was open when last drawn, to move the focus once when that changes.
    drawn: bool,
    start: Start,
    focus: MenuFocus,
    /// What the focus goes back to.
    back: Option<FocusHandle>,
    /// Where its trigger is on the window.
    pub place: Option<Bounds<Pixels>>,
    /// Where the pointer asked for it.
    pub at: Option<Point<Pixels>>,
}

impl MenuState {
    pub(crate) fn new(cx: &App) -> Self {
        let focus = MenuFocus::new(cx);
        Self { open: false, drawn: false, start: Start::Surface, focus, back: None, place: None, at: None }
    }
}

/// What a trigger and an open menu ask of [`MenuState`].
#[derive(Clone)]
pub(crate) struct MenuAsks {
    pub state: Entity<MenuState>,
    /// The application's own answer, when it holds one.
    pub held: Option<bool>,
    pub change: Option<OpenChange>,
}

impl MenuAsks {
    pub(crate) fn is_open(&self, cx: &App) -> bool {
        self.held.unwrap_or(self.state.read(cx).open)
    }

    fn set(&self, open: bool, window: &mut Window, cx: &mut App) {
        if self.held.is_none() {
            self.state.update(cx, |state, _| state.open = open);
        }
        if let Some(change) = &self.change {
            change(&open, window, cx);
        }
        window.refresh();
    }

    /// Opens at `at`, or beside the trigger. The focus comes back to `back`, or to where it was.
    pub(crate) fn show(
        &self,
        start: Start,
        at: Option<Point<Pixels>>,
        back: Option<FocusHandle>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let back = back.or_else(|| window.focused(cx));
        self.state.update(cx, |state, _| {
            state.start = start;
            state.at = at;
            state.back = back;
            // One that opens again elsewhere, by a second press, takes the focus again.
            state.drawn = false;
        });
        self.set(true, window, cx);
    }

    /// Closes, and gives the focus back before anything else runs.
    pub(crate) fn close(&self, window: &mut Window, cx: &mut App) {
        if let Some(back) = self.state.read(cx).back.clone() {
            back.focus(window, cx);
        }
        self.set(false, window, cx);
    }

    /// The menu to draw, once it has the focus. One the application closed gives it back.
    pub(crate) fn menu(&self, entries: &[MenuEntry], window: &mut Window, cx: &mut App) -> Option<Menu> {
        let open = self.is_open(cx);
        let state = self.state.read(cx);
        let (before, start) = (state.drawn, state.start);
        let menu = open.then(|| Menu::new(entries, &state.focus, cx));
        if open == before {
            return menu;
        }
        let back = state.back.clone();
        let held = state.focus.holds(window, cx);
        let focused = window.focused(cx);
        self.state.update(cx, |state, _| {
            state.drawn = open;
            if open && state.back.is_none() {
                state.back = focused;
            } else if !open {
                state.back = None;
                state.start = Start::Surface;
            }
        });
        match (&menu, back) {
            (Some(menu), _) => menu.begin(start, window, cx),
            (None, Some(back)) if held => back.focus(window, cx),
            _ => {}
        }
        menu
    }
}

#[cfg(test)]
mod tests {
    use super::beside;

    #[test]
    fn the_arrows_turn_at_the_ends_only_when_they_may() {
        assert_eq!(beside(0, 1, 3, true), Some(1));
        assert_eq!(beside(2, 1, 3, true), Some(0));
        assert_eq!(beside(0, -1, 3, true), Some(2));
        assert_eq!(beside(2, 1, 3, false), None);
        assert_eq!(beside(0, -1, 3, false), None);
        assert_eq!(beside(0, 1, 0, true), None);
    }
}
