//! A site's or an application's destinations, some behind a name that opens them, as the web's
//! `NavigationMenu`.
use super::overlays::overlay;
use super::parts::{Open, destination, destination_over};
use super::roving::RovingFocus;
use crate::specs::{navigation_menu as menu_spec, popover as surface_spec};
use crate::{Appearance, ContainerStep, Plane, TextRole, TypeRole as _};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{
    App, Axis, Bounds, ElementId, FocusHandle, FontWeight, InteractiveElement, IntoElement, KeyDownEvent,
    ParentElement as _, Pixels, RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled,
    TestSupportExt as _, Window,
    base::{Align, ElementExt as _, Placement, Positioner},
    deferred, div, px, transparent_black,
};
use std::{cell::RefCell, collections::HashMap, rc::Rc};

type Select = Rc<dyn Fn(&mut Window, &mut App)>;
type Change = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// One destination: its name, where it leads and a line about it.
#[derive(Clone)]
pub struct NavigationMenuLink {
    pub id: SharedString,
    pub label: SharedString,
    pub href: SharedString,
    pub(crate) description: Option<SharedString>,
    pub(crate) active: bool,
    pub(crate) on_select: Option<Select>,
}

impl NavigationMenuLink {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>, href: impl Into<SharedString>) -> Self {
        Self { id: id.into(), label: label.into(), href: href.into(), description: None, active: false, on_select: None }
    }

    /// Says more under the name, in an open section.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Marks the page the reader is on.
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    /// Runs as the link is followed.
    pub fn on_select(mut self, select: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(select));
        self
    }

    /// What following the link does: its own handler, then the menu's.
    pub(crate) fn follow(&self, open: Option<Open>) -> Option<Open> {
        let Some(select) = self.on_select.clone() else { return open };
        Some(Rc::new(move |href: &str, window: &mut Window, cx: &mut App| {
            select(window, cx);
            match &open {
                Some(open) => open(href, window, cx),
                None => cx.open_url(href),
            }
        }))
    }
}

/// Destinations behind one name, which opens them.
#[derive(Clone)]
pub struct NavigationMenuSection {
    pub id: SharedString,
    pub label: SharedString,
    links: Vec<NavigationMenuLink>,
}

impl NavigationMenuSection {
    pub fn new(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        links: impl IntoIterator<Item = NavigationMenuLink>,
    ) -> Self {
        Self { id: id.into(), label: label.into(), links: links.into_iter().collect() }
    }
}

/// What a menu shows side by side: a destination, or a section of them.
#[derive(Clone)]
pub enum NavigationMenuEntry {
    Link(NavigationMenuLink),
    Section(NavigationMenuSection),
}

impl NavigationMenuEntry {
    fn id(&self) -> &SharedString {
        match self {
            Self::Link(link) => &link.id,
            Self::Section(section) => &section.id,
        }
    }
}

impl From<NavigationMenuLink> for NavigationMenuEntry {
    fn from(link: NavigationMenuLink) -> Self {
        Self::Link(link)
    }
}

impl From<NavigationMenuSection> for NavigationMenuEntry {
    fn from(section: NavigationMenuSection) -> Self {
        Self::Section(section)
    }
}

/// The menu's five sizes, relative to Density: the height of its names, the room around them
/// and the links of an open section with them.
pub type NavigationMenuSize = menu_spec::Size;

struct MenuState {
    /// The open section while the application does not hold it.
    open: Option<SharedString>,
    /// Whether the section opened from the keyboard, whose first link then takes the focus.
    keyboard: bool,
    /// The section drawn last, to move the focus once when it changes.
    drawn: Option<SharedString>,
    surface: FocusHandle,
    names: RovingFocus<SharedString>,
    links: RovingFocus<usize>,
    /// Where each name is on the window.
    places: Rc<RefCell<HashMap<SharedString, Bounds<Pixels>>>>,
}

/// Destinations side by side or one under the other. The current page carries the shared
/// selection: a neutral surface, full ink and a 2px edge.
#[derive(IntoElement)]
pub struct NavigationMenu {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    items: Vec<NavigationMenuEntry>,
    value: Option<SharedString>,
    orientation: Axis,
    size: NavigationMenuSize,
    wide: bool,
    on_value_change: Option<Change>,
    on_open: Option<Open>,
}

impl NavigationMenu {
    /// `label` names the menu for assistive technology. Every entry needs an id of its own.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        items: impl IntoIterator<Item = impl Into<NavigationMenuEntry>>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            items: items.into_iter().map(Into::into).collect(),
            value: None,
            orientation: Axis::Horizontal,
            size: NavigationMenuSize::Md,
            wide: false,
            on_value_change: None,
            on_open: None,
        }
    }

    /// The open section, "" for none, when the application holds it.
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Reports the section that opens, or "" when it closes.
    pub fn on_value_change(mut self, change: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_value_change = Some(Rc::new(change));
        self
    }

    /// Side by side, or one under the other in a narrow panel.
    pub fn orientation(mut self, orientation: Axis) -> Self {
        self.orientation = orientation;
        self
    }

    /// Steps the names and the links of an open section, relative to Density; `Md` by default.
    pub fn size(mut self, size: NavigationMenuSize) -> Self {
        self.size = size;
        self
    }

    /// Opens a destination. Without it the system opens the address.
    pub fn on_open(mut self, open: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        self.on_open = Some(Rc::new(open));
        self
    }

    /// Opens the sections on a site header's wider surface.
    #[allow(dead_code)] // Only the Marketing kit asks for it.
    pub(crate) fn wide(mut self) -> Self {
        self.wide = true;
        self
    }

    pub(crate) fn routed(mut self, open: Option<Open>) -> Self {
        self.on_open = open;
        self
    }
}

/// What the parts of the menu ask of it: another section, or none.
#[derive(Clone)]
struct Asks {
    state: gpui_kit::Entity<MenuState>,
    open: SharedString,
    held: bool,
    change: Option<Change>,
}

impl Asks {
    fn go(&self, next: SharedString, keyboard: bool, window: &mut Window, cx: &mut App) {
        if next == self.open {
            return;
        }
        // The focus goes back to the name whose section closes before anything else runs.
        if next.is_empty() {
            let name = self.state.read(cx).names.ensure_target(self.open.clone(), cx);
            name.focus(window, cx);
        }
        self.state.update(cx, |state, cx| {
            state.keyboard = keyboard;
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
        self.go(SharedString::default(), false, window, cx);
    }
}

/// A name of the menu: the quiet control with the selection's edge on the side it shares with
/// what is under or beside it.
fn name<E: Styled + InteractiveElement + FluentBuilder>(
    control: E,
    a: &Appearance,
    size: NavigationMenuSize,
    axis: Axis,
    current: bool,
    section: Option<bool>,
) -> E {
    let p = a.palette();
    let slot = menu_spec::resolve(menu_spec::Props { size }).control;
    let height = slot.resolve_height(a).unwrap_or(a.spatial().control_height_md());
    let (inset, role) = (slot.resolve_padding_x(a), slot.resolve_role(a).unwrap_or(a.label_role()));
    let ink = p.ink.gpui();
    let edge = if current { ink } else { transparent_black() };
    control
        .flex_none()
        .flex()
        .items_center()
        .h(height)
        .px(inset)
        .rounded(a.radius())
        .map(|control| match axis {
            Axis::Horizontal => control.rounded_b(px(0.)).border_b_2(),
            Axis::Vertical => control.rounded_l(px(0.)).border_l_2(),
        })
        .border_color(edge)
        .font_family(a.sans_family())
        .type_role_tight(a, role)
        .font_weight(FontWeight::MEDIUM)
        .text_color(ink)
        .when(current || section == Some(true), |control| control.bg(p.selected.gpui()))
        // A section's name is a Button on the web, with a clear 1px border at its sides.
        .when(section.is_some(), |control| match axis {
            Axis::Horizontal => control.px(inset + px(1.)),
            Axis::Vertical => control.pr(inset + px(1.)),
        })
}

/// The place `step` away in a row of `count`, over its ends.
fn beside(at: usize, step: isize, count: usize) -> usize {
    (at as isize + step).rem_euclid(count.max(1) as isize) as usize
}

impl RenderOnce for NavigationMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance.for_app(cx);
        let s = a.spatial();
        let state = window.use_keyed_state((self.id.clone(), "navigation"), cx, |_, cx| MenuState {
            open: None,
            keyboard: false,
            drawn: None,
            surface: cx.focus_handle(),
            names: RovingFocus::default(),
            links: RovingFocus::default(),
            places: Rc::default(),
        });
        let surface = state.read(cx).surface.clone();
        let open = self.value.clone().or_else(|| state.read(cx).open.clone()).unwrap_or_default();
        let shown = self.items.iter().find_map(|item| match item {
            NavigationMenuEntry::Section(section) if section.id == open => Some(section.clone()),
            _ => None,
        });
        let order: Vec<SharedString> = self.items.iter().map(|item| item.id().clone()).collect();
        let names: HashMap<SharedString, FocusHandle> = order
            .iter()
            .map(|id| (id.clone(), state.read(cx).names.ensure_target(id.clone(), cx).tab_index(0).tab_stop(true)))
            .collect();
        let count = shown.as_ref().map_or(0, |section| section.links.len());
        let links: Vec<FocusHandle> =
            (0..count).map(|at| state.read(cx).links.ensure_target(at, cx).tab_index(0).tab_stop(true)).collect();
        let places = state.read(cx).places.clone();
        let asks = Asks { state: state.clone(), open: open.clone(), held: self.value.is_some(), change: self.on_value_change };

        // A section opened from the keyboard hands the focus to its first link; one the
        // application closed gives it back to its name.
        let drawn = shown.as_ref().map(|section| section.id.clone());
        let before = state.read(cx).drawn.clone();
        if drawn != before {
            let keyboard = state.read(cx).keyboard;
            state.update(cx, |state, _| state.drawn = drawn.clone());
            match (&drawn, before.and_then(|id| names.get(&id))) {
                (Some(_), _) if keyboard => {
                    if let Some(first) = links.first() {
                        first.focus(window, cx);
                    }
                }
                (None, Some(name)) if surface.contains_focused(window, cx) => name.focus(window, cx),
                _ => {}
            }
        }

        let (axis, size) = (self.orientation, self.size);
        let p = a.palette();
        let under_pointer = |on: bool| if on { p.selected.gpui() } else { p.hover.gpui() };
        let entries: Vec<_> = self
            .items
            .iter()
            .map(|item| {
                let id = item.id().clone();
                let focus = &names[&id];
                let element = ElementId::from((self.id.clone(), id.clone()));
                match item {
                    NavigationMenuEntry::Link(link) => {
                        let link = link.clone();
                        let (follow, fill) = (link.follow(self.on_open.clone()), under_pointer(link.active));
                        let control = destination_over(a, element, link.label.clone(), link.href.clone(), follow, fill);
                        name(control.track_focus(focus), a, size, axis, link.active, None)
                            .when(link.active, |control| control.aria_selected(true))
                            .child(link.label)
                            .into_any_element()
                    }
                    NavigationMenuEntry::Section(section) => {
                        let on = section.id == open;
                        let (press, places) = (asks.clone(), places.clone());
                        let (fill, focus_color) = (under_pointer(on), a.workspace_colors().focus.gpui());
                        let control = div()
                            .id(element)
                            .test_support()
                            .role(Role::Button)
                            .aria_label(section.label.clone())
                            .aria_expanded(on)
                            .track_focus(focus)
                            .cursor_pointer()
                            .hover(move |style| style.bg(fill))
                            .focus_visible(move |style| super::motion::focus_ring(style, focus_color))
                            .on_click({
                                let id = id.clone();
                                move |event, window, cx| {
                                    let keyboard = matches!(event, gpui_kit::ClickEvent::Keyboard(_));
                                    if on { press.close(window, cx) } else { press.go(id.clone(), keyboard, window, cx) }
                                }
                            });
                        name(control, a, size, axis, false, Some(on))
                            .child(section.label.clone())
                            .on_prepaint(move |mut bounds, window, _| {
                                // The mark's edge is outside what is measured.
                                match axis {
                                    Axis::Horizontal => bounds.size.height += px(2.),
                                    Axis::Vertical => {
                                        bounds.origin.x -= px(2.);
                                        bounds.size.width += px(2.);
                                    }
                                }
                                if places.borrow_mut().insert(id.clone(), bounds) != Some(bounds) {
                                    window.refresh();
                                }
                            })
                            .into_any_element()
                    }
                }
            })
            .collect();

        // The arrows go along the names, and down from an open one into its links.
        let along = {
            let (asks, order, names, links) = (asks.clone(), order.clone(), names.clone(), links.clone());
            let sections: Vec<bool> = self.items.iter().map(|item| matches!(item, NavigationMenuEntry::Section(_))).collect();
            move |event: &KeyDownEvent, window: &mut Window, cx: &mut App| {
                if event.keystroke.modifiers.modified() {
                    return;
                }
                let key = event.keystroke.key.as_str();
                if key == "escape" && !asks.open.is_empty() {
                    cx.stop_propagation();
                    return asks.close(window, cx);
                }
                let Some(at) = order.iter().position(|id| names[id].is_focused(window)) else { return };
                let (back, forth, into) = match axis {
                    Axis::Horizontal => ("left", "right", "down"),
                    Axis::Vertical => ("up", "down", "right"),
                };
                let next = match key {
                    _ if key == back => beside(at, -1, order.len()),
                    _ if key == forth => beside(at, 1, order.len()),
                    "home" => 0,
                    "end" => order.len() - 1,
                    _ if key == into && sections[at] => {
                        cx.stop_propagation();
                        if order[at] != asks.open {
                            asks.go(order[at].clone(), true, window, cx);
                        } else if let Some(first) = links.first() {
                            first.focus(window, cx);
                        }
                        return;
                    }
                    _ => return,
                };
                cx.stop_propagation();
                names[&order[next]].focus(window, cx);
                window.refresh();
            }
        };

        let anchor = places.borrow().get(&open).copied();
        let popup = shown.zip(anchor).map(|(section, place)| {
            let muted = a.palette().muted.gpui();
            let slots = menu_spec::resolve(menu_spec::Props { size });
            let link_role = slots.link.resolve_role(a).unwrap_or(TextRole::Body);
            let line_role = slots.description.resolve_role(a).unwrap_or(TextRole::Body);
            let rows: Vec<_> = section
                .links
                .iter()
                .enumerate()
                .map(|(at, link)| {
                    let (asks, follow, href) = (asks.clone(), link.follow(self.on_open.clone()), link.href.clone());
                    let choose: Open = Rc::new(move |_: &str, window: &mut Window, cx: &mut App| {
                        asks.close(window, cx);
                        match &follow {
                            Some(follow) => follow(&href, window, cx),
                            None => cx.open_url(&href),
                        }
                    });
                    let id = ElementId::from((self.id.clone(), SharedString::from(format!("{}/{}", section.id, link.id))));
                    let row = destination(a, id, link.label.clone(), link.href.clone(), Some(choose));
                    row.track_focus(&links[at])
                        .when(link.active, |row| row.aria_selected(true))
                        .w_full()
                        .rounded(a.radius())
                        .p(slots.link.resolve_inset(a))
                        .child(a.text(link_role).child(link.label.clone()))
                        .children(link.description.clone().map(|text| {
                            a.text(line_role).mt(px(4.)).text_color(muted).child(text)
                        }))
                })
                .collect();
            let down = {
                let links = links.clone();
                move |event: &KeyDownEvent, window: &mut Window, cx: &mut App| {
                    let Some(at) = links.iter().position(|link| link.is_focused(window)) else { return };
                    let next = match event.keystroke.key.as_str() {
                        _ if event.keystroke.modifiers.modified() => return,
                        "down" => beside(at, 1, links.len()),
                        "up" => beside(at, -1, links.len()),
                        "home" => 0,
                        "end" => links.len() - 1,
                        _ => return,
                    };
                    cx.stop_propagation();
                    links[next].focus(window, cx);
                    window.refresh();
                }
            };
            let view = window.viewport_size();
            let margin = px(8.);
            // The web's `w-80`, and `sm:min-w-xl` for a header's flyout from a 40rem window up.
            let width = match self.wide && axis == Axis::Horizontal && view.width >= px(640.) {
                true => a.container(ContainerStep::Xl),
                false => px(320.),
            };
            let away = asks.clone();
            let panel = surface_spec::resolve(surface_spec::Props::default())
                .root
                .apply_styled(overlay(a, cx), a)
                .id((self.id.clone(), "surface"))
                .test_support()
                .role(Role::Group)
                .aria_label(section.label.clone())
                .flex_col()
                .gap(s.gap_sm())
                .w(width.min(view.width - margin * 2.))
                .max_h(view.height - margin * 2.)
                .overflow_y_scroll()
                .track_focus(&surface)
                .on_key_down(down)
                .on_mouse_down_out(move |event, window, cx| {
                    // A name answers its own click.
                    if !places.borrow().values().any(|place| place.contains(&event.position)) {
                        away.close(window, cx);
                    }
                })
                .children(rows);
            let panel = super::motion::surface_pop(div().child(panel), (self.id.clone(), "pop"), a);
            deferred(
                Positioner::side(place)
                    .placement(if axis == Axis::Horizontal { Placement::Bottom } else { Placement::Right })
                    .align(Align::Start)
                    .offset(s.gap_md())
                    .margin(margin)
                    .occlude()
                    .child(crate::on_plane(Plane::Overlay, panel)),
            )
            .with_priority(crate::base::layer::popup())
        });

        div()
            .id(self.id.clone())
            .test_support()
            .role(Role::Navigation)
            .aria_label(self.label)
            .on_key_down(along)
            .flex()
            .map(|menu| match axis {
                Axis::Horizontal => menu.items_center(),
                Axis::Vertical => menu.flex_col(),
            })
            .gap(s.gap_sm())
            .children(entries)
            .children(popup)
    }
}
