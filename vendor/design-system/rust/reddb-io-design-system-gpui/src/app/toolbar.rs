use super::sidebar_rail::RailTile;
use crate::base::roving::{FocusSet, RovingFocus};
use crate::base::{Button, ButtonVariant, DropdownMenu, IconButton, MenuAction, focus::KitFocusRing as _};
use crate::specs::{SpecSlot, toolbar as spec};
use crate::{Appearance, ControlSize, IconName, TextRole};
use gpui_kit::component::{Disableable as _, button::Button as KitButton, tooltip::Tooltip};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, Axis, ElementId, Entity, FocusHandle, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, Pixels, RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _,
    TestSupportExt as _, Window,
    accesskit::{Orientation, Toggled},
    base::{Align, ElementExt as _},
    div, px,
};
use std::{collections::HashMap, rc::Rc};

type Select = Rc<dyn Fn(&mut Window, &mut App)>;

/// More's place among the items. No item of an application has it.
const MORE: &str = "\0more";

/// A command the toolbar draws.
struct Command {
    label: SharedString,
    icon: Option<IconName>,
    show_label: bool,
    pressed: Option<bool>,
    expanded: Option<bool>,
    on_select: Option<Select>,
}

enum Control {
    Command(Command),
    Button(KitButton),
    Icon(IconButton),
}

/// One action of a [`Toolbar`], as the web's `ToolbarItem`.
pub struct ToolbarItem {
    id: SharedString,
    control: Control,
    disabled: bool,
    separator: bool,
    /// At the end of the foot of a menu, where it stays.
    end: bool,
}

impl ToolbarItem {
    fn of(id: impl Into<SharedString>, control: Control) -> Self {
        Self { id: id.into(), control, disabled: false, separator: false, end: false }
    }

    /// An action by its name, with a stable `id` inside its toolbar. The toolbar draws it, at its
    /// own size, and moves it into More when it does not fit.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self::of(
            id,
            Control::Command(Command {
                label: label.into(),
                icon: None,
                show_label: false,
                pressed: None,
                expanded: None,
                on_select: None,
            }),
        )
    }

    /// A Button of the application's own. It stays in the bar when others move into More.
    pub fn button(id: impl Into<SharedString>, button: KitButton) -> Self {
        Self::of(id, Control::Button(button))
    }

    /// An IconButton of the application's own. It stays in the bar when others move into More.
    pub fn icon_button(id: impl Into<SharedString>, button: IconButton) -> Self {
        Self::of(id, Control::Icon(button))
    }

    fn command(mut self, change: impl FnOnce(&mut Command)) -> Self {
        if let Control::Command(command) = &mut self.control {
            change(command);
        }
        self
    }

    /// Draws a glyph in place of the name, which becomes its accessible name and its tooltip.
    pub fn icon(self, icon: IconName) -> Self {
        self.command(|command| command.icon = Some(icon))
    }

    /// Keeps the name beside the glyph. An item without a glyph always shows it.
    pub fn show_label(self, show: bool) -> Self {
        self.command(|command| command.show_label = show)
    }

    /// Makes it a toggle, on or off.
    pub fn pressed(self, pressed: bool) -> Self {
        self.command(|command| command.pressed = Some(pressed))
    }

    /// Announces whether the region it shows or hides is open.
    pub fn expanded(self, expanded: bool) -> Self {
        self.command(|command| command.expanded = Some(expanded))
    }

    /// Runs when the item is chosen, in the bar or in More.
    pub fn on_select(self, select: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.command(|command| command.on_select = Some(Rc::new(select)))
    }

    /// Draws a divider before this item to separate groups. It adds no focus stop.
    pub fn separator_before(mut self) -> Self {
        self.separator = true;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub(super) fn id(&self) -> &SharedString {
        &self.id
    }

    pub(super) fn at_end(mut self) -> Self {
        self.end = true;
        self
    }
}

/// Whether a toolbar draws its own box, as the web's `appearance`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ToolbarAppearance {
    /// Its own box: an `inset-sm` padding, `md` radius and the muted edge on the page ground.
    #[default]
    Outline,
    /// No box, for a toolbar inside a panel, header or footer bar that already has one.
    Plain,
}

/// Where an item's name goes, as the web's `labels`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ToolbarLabels {
    /// After the glyph, and only for an item with `show_label`.
    #[default]
    Beside,
    /// Every name under its glyph, in tiles that wrap instead of moving into More.
    Below,
}

/// What a horizontal toolbar does when its items do not fit, as the web's `overflow`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ToolbarOverflow {
    /// Adds lines.
    #[default]
    Wrap,
    /// Keeps one line as wide as its container, and moves the last items into a More menu.
    Collapse,
}

/// A named group of actions with one tab stop and arrow navigation between them.
///
/// It keeps the focus and what it measures by its `id`. An item is found by `(id, item id)` and
/// More by `((id, "toolbar-more"), "trigger")`.
#[derive(IntoElement)]
pub struct Toolbar {
    a: Appearance,
    id: ElementId,
    label: SharedString,
    items: Vec<ToolbarItem>,
    axis: Axis,
    appearance: ToolbarAppearance,
    labels: ToolbarLabels,
    overflow: ToolbarOverflow,
    more_label: SharedString,
    wrap: bool,
    size: Option<ControlSize>,
    /// The foot of a menu beside a rail: every item is the rail's own tile, on one line.
    foot: Option<Foot>,
}

/// How a toolbar at the foot of a menu draws.
#[derive(Clone, Copy)]
struct Foot {
    tile: RailTile,
    /// Takes the whole line, or only what its tiles need.
    fills: bool,
}

impl Toolbar {
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        items: impl IntoIterator<Item = ToolbarItem>,
    ) -> Self {
        Self {
            a: appearance.clone(),
            id: id.into(),
            label: label.into(),
            items: items.into_iter().collect(),
            axis: Axis::Horizontal,
            appearance: ToolbarAppearance::Outline,
            labels: ToolbarLabels::Beside,
            overflow: ToolbarOverflow::Wrap,
            more_label: "More".into(),
            wrap: true,
            size: None,
            foot: None,
        }
    }

    pub fn vertical(mut self) -> Self {
        self.axis = Axis::Vertical;
        self
    }

    /// Every item at one size, `ThreeXs` to `TwoXl`, as the web's `size`. Unset, the toolbar's own
    /// items take their group's size and the application's keep theirs.
    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Draws its own box (`Outline`, the default) or none (`Plain`).
    pub fn appearance(mut self, appearance: ToolbarAppearance) -> Self {
        self.appearance = appearance;
        self
    }

    /// No box: for a toolbar inside a panel, header or footer bar that already has one.
    pub fn plain(self) -> Self {
        self.appearance(ToolbarAppearance::Plain)
    }

    /// Where the items' names go. `Beside` the glyph by default.
    pub fn labels(mut self, labels: ToolbarLabels) -> Self {
        self.labels = labels;
        self
    }

    /// What a horizontal toolbar does when its items do not fit. It wraps by default.
    pub fn overflow(mut self, overflow: ToolbarOverflow) -> Self {
        self.overflow = overflow;
        self
    }

    /// The name of the menu that holds the items that do not fit; "More" by default.
    pub fn more_label(mut self, label: impl Into<SharedString>) -> Self {
        self.more_label = label.into();
        self
    }

    /// Whether the arrows go from the last item to the first and back, as the web's `loop`.
    /// They do by default.
    pub fn wrap_focus(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    /// Draws its commands as the tiles of the rail beside it, on one line. One that `fills` its
    /// line has room to push its end items away.
    pub(super) fn at_foot(mut self, tile: RailTile, fills: bool) -> Self {
        self.foot = Some(Foot { tile, fills });
        self
    }
}

/// What a toolbar keeps between frames.
#[derive(Default)]
struct ToolbarState {
    focus: RovingFocus<SharedString>,
    /// How wide the row is, and each item in it at the current size, by its id and name.
    room: Option<Pixels>,
    widths: HashMap<SharedString, Pixels>,
    measured_at: Option<(Pixels, Pixels)>,
    /// The items in More when it was last drawn.
    hidden: Vec<SharedString>,
}

/// One item of a row that can collapse: its width with what stands before it, and whether it may
/// move into More.
struct Fit {
    width: Pixels,
    moves: bool,
}

/// The places of the items that move into More: the last ones, until the others fit beside it.
/// None when they all fit.
fn past_the_fit(items: &[Fit], room: Pixels, more: Pixels, gap: Pixels) -> Vec<usize> {
    // What a fraction of a pixel hides is not worth a menu.
    let room = room + px(0.5);
    let mut used = items.iter().map(|item| item.width).fold(-gap, |sum, width| sum + gap + width);
    if used <= room {
        return Vec::new();
    }
    used += gap + more;
    let mut hidden = Vec::new();
    for (at, item) in items.iter().enumerate().rev().filter(|(_, item)| item.moves) {
        if used <= room {
            break;
        }
        used -= gap + item.width;
        hidden.push(at);
    }
    hidden.reverse();
    hidden
}

impl ToolbarItem {
    /// What its width is remembered by: a new name is a new width.
    fn measure(&self) -> SharedString {
        match &self.control {
            Control::Command(command) => format!("{}\n{}", self.id, command.label).into(),
            _ => self.id.clone(),
        }
    }

    fn into_action(self) -> Option<MenuAction> {
        let Control::Command(command) = self.control else { return None };
        let select = command.on_select;
        let action = MenuAction::new(command.label, move |window, cx| {
            if let Some(select) = &select {
                select(window, cx);
            }
        });
        let action = match command.icon {
            Some(icon) => action.icon(icon),
            None => action,
        };
        let action = match command.pressed {
            Some(pressed) => action.checked(pressed),
            None => action,
        };
        Some(action.disabled(self.disabled))
    }

    fn draw(
        self,
        a: &Appearance,
        bar: &ElementId,
        size: Option<ControlSize>,
        labels: ToolbarLabels,
        rail: Option<RailTile>,
        item: &SpecSlot,
        focus: &FocusSet<SharedString>,
    ) -> AnyElement {
        let target = focus.target(self.id.clone());
        let step = size.unwrap_or(a.control_size());
        match self.control {
            Control::Command(command) if rail.is_some() || labels == ToolbarLabels::Below => {
                tile(a, (bar.clone(), self.id).into(), command, self.disabled, target, rail)
            }
            Control::Command(command) => {
                let id = (bar.clone(), self.id);
                let on = command.pressed == Some(true) || command.expanded == Some(true);
                let select = command.on_select;
                let run = move |_: &gpui_kit::ClickEvent, window: &mut Window, cx: &mut App| {
                    if let Some(select) = &select {
                        select(window, cx);
                    }
                };
                match command.icon {
                    Some(icon) if !command.show_label => IconButton::new(a, id, command.label, icon)
                        .variant(ButtonVariant::Ghost)
                        // As tall as the named ones beside it; its width stays a target's.
                        .size(step)
                        .h(a.control_height(Some(step)))
                        .disabled(self.disabled)
                        .when_some(command.pressed, |button, pressed| button.selected(pressed))
                        .when_some(command.expanded, |button, open| button.expanded(open))
                        .held(on)
                        .when_some(target, |button, (handle, stop)| button.managed_focus(handle, stop))
                        .on_click(run)
                        .into_any_element(),
                    icon => Button::new(a, id, command.label)
                        .variant(ButtonVariant::Ghost)
                        .size(step)
                        .disabled(self.disabled)
                        .when_some(icon, |button, icon| button.icon(icon))
                        .when_some(command.pressed, |button, pressed| button.pressed(pressed))
                        .when_some(command.expanded, |button, open| button.expanded(open))
                        .held(on)
                        .when_some(target, |button, (handle, _)| button.managed_focus(handle))
                        .on_click(run)
                        .into_any_element(),
                }
            }
            Control::Button(button) => {
                let button = match size {
                    Some(size) => item.apply_styled(button, a).h(a.control_height(Some(size))),
                    None => button,
                }
                .disabled(self.disabled)
                .keyboard_focus_ring(a.workspace_colors().focus.gpui());
                match target {
                    Some((handle, stop)) => button.track_focus(handle).tab_stop(stop),
                    None => button.tab_stop(false),
                }
                .into_any_element()
            }
            Control::Icon(button) => {
                let button = match size {
                    Some(size) => button.size(size).h(a.control_height(Some(size))),
                    None => button,
                }
                .disabled(self.disabled);
                match target {
                    Some((handle, stop)) => button.managed_focus(handle, stop),
                    None => button,
                }
                .into_any_element()
            }
        }
    }
}

/// A command with its name under its glyph: the tile the web draws for `labels="below"`, or the one
/// of the `rail` beside the menu it stands under.
fn tile(
    a: &Appearance,
    id: ElementId,
    command: Command,
    disabled: bool,
    target: Option<(&FocusHandle, bool)>,
    rail: Option<RailTile>,
) -> AnyElement {
    let (p, s) = (a.palette(), a.spatial());
    let focus_color = a.workspace_colors().focus.gpui();
    let on = command.pressed == Some(true) || command.expanded == Some(true);
    let select = command.on_select;
    // The rail says whether its names show. A command without a glyph has nothing else to show.
    let named = command.icon.is_none() || rail.is_none_or(|rail| rail.name.is_some());
    let own = (a.text_size(TextRole::Caption), a.text_size(TextRole::Caption) * 1.25);
    let (text, line) = rail.and_then(|rail| rail.name).unwrap_or(own);
    let glyph = rail.map_or(s.icon_size_md(), |rail| rail.glyph);
    let whole = command.label.clone();
    div()
        .id(id)
        .test_support()
        .role(Role::Button)
        .aria_label(command.label.clone())
        .when_some(command.pressed, |el, on| el.aria_toggled(if on { Toggled::True } else { Toggled::False }))
        .when_some(command.expanded, |el, open| el.aria_expanded(open))
        .flex()
        .items_center()
        .justify_center()
        .map(|el| match rail {
            None => el
                .flex_none()
                .flex_col()
                .gap(s.gap_sm())
                .min_w(s.control_height_lg())
                .min_h(s.control_height_lg())
                .py(s.gap_sm()),
            // Tiles that do not fit give up the same width each.
            Some(rail) => el
                .flex_initial()
                .min_w_0()
                .h(rail.height)
                .gap(rail.gap)
                .when(rail.under, |el| el.flex_col())
                .map(|el| match rail.width {
                    Some(width) => el.w(width),
                    None => el.px(s.gap_sm()),
                }),
        })
        .rounded(a.radius())
        .border_1()
        .border_color(gpui_kit::transparent_black())
        .text_color(if on { p.ink.gpui() } else { p.muted.gpui() })
        .when(on, |el| el.bg(p.selected.gpui()))
        .when(disabled, |el| el.opacity(0.5))
        .children(command.icon.map(|icon| icon.render(glyph).flex_none()))
        .when(named, |el| {
            el.child(
                a.text(TextRole::Caption)
                    .text_size(text)
                    .line_height(line)
                    .font_weight(FontWeight::MEDIUM)
                    .whitespace_nowrap()
                    .when(rail.is_some(), |name| name.min_w_0().max_w_full().text_ellipsis())
                    .child(command.label),
            )
        })
        // The name whole, where the rail's tile leaves it out or cuts it.
        .when(rail.is_some(), |el| el.tooltip(move |window, cx| Tooltip::new(whole.clone()).build(window, cx)))
        .when_some(target, |el, (handle, _)| {
            el.track_focus(handle)
                .cursor_pointer()
                .when(!on, |el| el.hover(|style| style.bg(p.hover.gpui()).text_color(p.ink.gpui())))
                .focus_visible(move |style| crate::base::motion::focus_ring(style, focus_color))
                .on_click(move |_, window, cx| {
                    if let Some(select) = &select {
                        select(window, cx);
                    }
                })
        })
        .into_any_element()
}

/// Remembers the width a part of the row is drawn at.
fn measured(part: AnyElement, name: SharedString, state: &Entity<ToolbarState>) -> AnyElement {
    let state = state.clone();
    div()
        .flex_none()
        .child(part)
        .on_prepaint(move |bounds, _, cx| {
            if state.read(cx).widths.get(&name) != Some(&bounds.size.width) {
                state.update(cx, |state, cx| {
                    state.widths.insert(name, bounds.size.width);
                    cx.notify();
                });
            }
        })
        .into_any_element()
}

impl RenderOnce for Toolbar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.a.for_app(cx);
        let axis = self.axis;
        let size = self.size;
        let step = size.unwrap_or(a.control_size());
        let below = self.labels == ToolbarLabels::Below;
        // Only a row with its names beside the glyphs collapses; a column stacks and tiles wrap.
        let collapse = self.overflow == ToolbarOverflow::Collapse && axis == Axis::Horizontal && !below;
        let state = window.use_keyed_state((self.id.clone(), "toolbar"), cx, |_, _| ToolbarState::default());
        let slots = spec::resolve(spec::Props {
            appearance: match self.appearance {
                ToolbarAppearance::Outline => spec::Appearance::Outline,
                ToolbarAppearance::Plain => spec::Appearance::Plain,
            },
            orientation: if axis == Axis::Horizontal {
                spec::Orientation::Horizontal
            } else {
                spec::Orientation::Vertical
            },
            size: match step {
                ControlSize::ThreeXs => spec::Size::ThreeXs,
                ControlSize::TwoXs => spec::Size::TwoXs,
                ControlSize::Xs => spec::Size::Xs,
                ControlSize::Sm => spec::Size::Sm,
                ControlSize::Md => spec::Size::Md,
                ControlSize::Lg => spec::Size::Lg,
                ControlSize::Xl => spec::Size::Xl,
                ControlSize::TwoXl => spec::Size::TwoXl,
            },
        });
        let foot = self.foot;
        let gap = match foot {
            Some(Foot { tile, .. }) if tile.name.is_some() => a.spatial().gap_sm(),
            _ => slots.root.resolve_gap(a).unwrap_or_default(),
        };
        // The room read below leaves its edge out, not its padding.
        let inset = match self.appearance {
            ToolbarAppearance::Outline => a.spatial().inset_sm(),
            ToolbarAppearance::Plain => px(0.),
        };

        let more_id = SharedString::new_static(MORE);
        // What does not fit moves into More, once every width at this size is known.
        let mut hidden = Vec::new();
        if collapse {
            let now = match foot {
                Some(Foot { tile, .. }) => (tile.width.unwrap_or_default(), tile.height),
                None => (a.control_height(Some(step)), a.text_size(a.label_role())),
            };
            // Names that come and go, such as a count, leave their widths behind.
            let full = state.read(cx).widths.len() > self.items.len() * 2 + 8;
            if full || state.read(cx).measured_at != Some(now) {
                state.update(cx, |state, _| {
                    state.measured_at = Some(now);
                    state.widths.clear();
                });
            }
            let known = state.read(cx);
            let fits: Option<Vec<Fit>> = self
                .items
                .iter()
                .enumerate()
                .map(|(at, item)| {
                    let line = if item.separator && at > 0 { px(1.) + gap } else { px(0.) };
                    let width = *known.widths.get(&item.measure())? + line;
                    Some(Fit { width, moves: matches!(item.control, Control::Command(_)) && !item.end })
                })
                .collect();
            if let (Some(fits), Some(room)) = (fits, known.room) {
                let more = known.widths.get(&more_id).copied().unwrap_or(a.control_height(Some(step)) * 2.);
                hidden = past_the_fit(&fits, room - inset * 2., more, gap);
            }
        }

        // One tab stop among what is drawn. The focus follows an item into More and out of it.
        let hidden_ids: Vec<SharedString> = hidden.iter().map(|at| self.items[*at].id.clone()).collect();
        let mut stops: Vec<SharedString> = self
            .items
            .iter()
            .filter(|item| !item.disabled && !hidden_ids.contains(&item.id))
            .map(|item| item.id.clone())
            .collect();
        if let Some(first) = hidden.first() {
            let before = self.items[..*first].iter().filter(|item| !item.disabled && !hidden_ids.contains(&item.id)).count();
            stops.insert(before, more_id.clone());
        }
        let was_hidden = state.read(cx).hidden.clone();
        let next = match state.read(cx).focus.focused(window) {
            Some(id) if id == more_id && hidden.is_empty() => {
                stops.iter().find(|stop| was_hidden.contains(*stop)).or(stops.last()).cloned()
            }
            Some(id) if hidden_ids.contains(&id) => Some(more_id.clone()),
            _ => None,
        };
        let focus = state.read(cx).focus.prepare(stops, next.clone(), cx);
        if let Some((handle, _)) = next.and_then(|id| focus.target(id)) {
            handle.focus(window, cx);
        }
        if was_hidden != hidden_ids {
            state.update(cx, |state, _| state.hidden = hidden_ids);
        }

        let (away, shown): (Vec<_>, Vec<_>) = self.items.into_iter().enumerate().partition(|(at, _)| hidden.contains(at));
        let mut more = (!away.is_empty()).then(|| {
            let rows = away.into_iter().filter_map(|(_, item)| item.into_action());
            let menu = DropdownMenu::new(a, (self.id.clone(), "toolbar-more"), self.more_label.clone(), rows)
                .content_label(format!("{}: {}", self.label, self.more_label))
                .variant(ButtonVariant::Ghost)
                .size(step)
                .align(Align::End)
                .when_some(focus.target(more_id.clone()), |menu, (handle, stop)| menu.managed_focus(handle, stop));
            measured(menu.into_any_element(), more_id, &state)
        });
        let mut children: Vec<AnyElement> = Vec::new();
        let mut pushed = false;
        for (at, item) in shown {
            // More stands where the first of what it holds stood.
            if hidden.first().is_some_and(|first| at > *first) {
                children.extend(more.take());
            }
            if item.separator && at > 0 {
                let line = div().flex_none().bg(a.palette().border.gpui());
                let length = a.spatial().icon_size_md();
                let line = if axis == Axis::Horizontal { line.w(px(1.)).h(length) } else { line.h(px(1.)).w(length) };
                children.push(line.into_any_element());
            }
            if item.end && !pushed {
                // The room to spare stands before the first item at the end, without the gap it adds.
                pushed = true;
                children.push(div().flex_1().ml(-gap).into_any_element());
            }
            let name = item.measure();
            let part = item.draw(a, &self.id, size, self.labels, foot.map(|foot| foot.tile), &slots.item, &focus);
            children.push(if collapse { measured(part, name, &state) } else { part });
        }
        children.extend(more);

        let wrap = self.wrap;
        slots
            .root
            .apply(div(), a)
            .id(self.id)
            .test_support()
            .role(Role::Toolbar)
            .aria_label(self.label)
            .aria_orientation(if axis == Axis::Horizontal { Orientation::Horizontal } else { Orientation::Vertical })
            .min_w_0()
            .when_some(foot, |row, foot| {
                let row = row.flex_nowrap().gap(gap);
                if foot.fills { row.flex_1() } else { row.flex_initial() }
            })
            .when(collapse, |row| {
                row.w_full().flex_nowrap().overflow_x_hidden().on_prepaint(move |bounds, _, cx| {
                    if state.read(cx).room != Some(bounds.size.width) {
                        state.update(cx, |state, cx| {
                            state.room = Some(bounds.size.width);
                            cx.notify();
                        });
                    }
                })
            })
            .on_key_down(move |event, window, cx| {
                focus.move_along(axis, wrap, event, window, cx);
            })
            .children(children)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        Density, MotionLevel, Scheme,
        base::status_size_tests::{CONTROLS, headless, window},
        base::test_page::{look, step},
    };
    use gpui_kit::{
        AppContext as _, Bounds, Context, HeadlessAppContext, Render, Window, WindowBounds,
        WindowOptions, open_window, platform, point, size, test::TestWindowExt as _,
    };
    use std::{cell::Cell, cell::RefCell, sync::Arc};

    struct Bars(Appearance);

    impl Render for Bars {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let a = &self.0;
            let item = |id: &'static str| [ToolbarItem::icon_button("refresh", IconButton::new(a, id, "Refresh", IconName::Refresh))];
            div()
                .flex()
                .flex_col()
                .items_start()
                .child(Toolbar::new(a, "outline", "Outline", item("in-outline")))
                .child(Toolbar::new(a, "plain", "Plain", item("in-plain")).plain())
        }
    }

    #[test]
    fn outline_is_the_default_box_and_plain_draws_none() {
        let text = platform::current_platform(true).text_system();
        let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
        let (handle, inset) = app.update(|cx| {
            let a = Appearance::initialize(cx, Scheme::Light);
            let inset = a.spatial().inset_sm();
            let (handle, _) = open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds {
                        origin: point(px(0.), px(0.)),
                        size: size(px(400.), px(200.)),
                    })),
                    focus: false,
                    show: false,
                    ..Default::default()
                },
                cx,
                |_, cx| cx.new(|_| Bars(a)),
            )
            .unwrap();
            (handle, inset)
        });
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            let offset = |bar: &'static str, item: &'static str| {
                let (bar, item) = (window.find(bar).bounds(), window.find(item).bounds());
                (item.left() - bar.left(), item.top() - bar.top())
            };
            // Inside the 1px muted edge and the `inset-sm` padding, as the web's outline.
            let boxed = inset + px(1.);
            assert_eq!(offset("outline", "in-outline"), (boxed, boxed));
            assert_eq!(offset("plain", "in-plain"), (px(0.), px(0.)));
        })
        .unwrap();
    }

    /// A bar at every size: the application's own glyph and Button, and a command of its own.
    struct Sizes(Appearance);

    impl Render for Sizes {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let a = &self.0;
            div().flex().flex_col().items_start().children(CONTROLS.iter().enumerate().map(|(i, &size)| {
                let id = |name: &str| SharedString::from(format!("{name}-{i}"));
                let items = [
                    ToolbarItem::icon_button("glyph", IconButton::new(a, id("glyph"), "Refresh", IconName::Refresh)),
                    ToolbarItem::button("named", a.button(id("named"), "Export", crate::ButtonStyle::Outline, None)),
                    ToolbarItem::new(id("icon"), "Copy").icon(IconName::Copy),
                    ToolbarItem::new(id("words"), "Rename").icon(IconName::Pencil).show_label(true),
                ];
                Toolbar::new(a, id("bar"), "Tools", items).plain().size(size)
            }))
        }
    }

    #[test]
    fn a_sized_toolbar_draws_every_item_at_that_size_at_every_density() {
        let mut app = headless();
        for density in Density::ALL {
            let (handle, a) = window(&mut app, Sizes, density, MotionLevel::Tactile);
            app.update_window(handle, |_, window, cx| {
                window.render_frame(cx);
                for (i, &size) in CONTROLS.iter().enumerate() {
                    let id = |name: &str| SharedString::from(format!("{name}-{i}"));
                    let tall = |id: ElementId| window.find(id).bounds().size.height;
                    let own = |name: &str| tall(ElementId::from((ElementId::from(id("bar")), id(name))));
                    let height = a.control_height(Some(size));
                    let drawn = [tall(id("glyph").into()), tall(id("named").into()), own("icon"), own("words")];
                    assert_eq!(drawn, [height; 4], "{density:?} {size:?}");
                }
            })
            .unwrap();
        }
    }

    #[test]
    fn the_last_items_go_first_and_only_as_many_as_it_takes() {
        let row = |widths: &[(f32, bool)]| widths.iter().map(|&(width, moves)| Fit { width: px(width), moves }).collect::<Vec<_>>();
        let four = row(&[(40., true), (40., true), (40., true), (40., true)]);
        // 4 x 40 and 3 gaps of 4.
        assert!(past_the_fit(&four, px(172.), px(50.), px(4.)).is_empty());
        assert_eq!(past_the_fit(&four, px(171.), px(50.), px(4.)), [2, 3], "More takes a place of its own");
        assert_eq!(past_the_fit(&four, px(94.), px(50.), px(4.)), [1, 2, 3]);
        assert_eq!(past_the_fit(&four, px(10.), px(50.), px(4.)), [0, 1, 2, 3]);
        // An application's own control stays.
        let mixed = row(&[(40., true), (40., false), (40., true)]);
        assert_eq!(past_the_fit(&mixed, px(94.), px(50.), px(4.)), [0, 2]);
    }

    /// A bar of five commands in a column as wide as the application says.
    struct Narrow {
        a: Appearance,
        width: Rc<Cell<f32>>,
        told: Rc<RefCell<Vec<&'static str>>>,
        below: bool,
    }

    const COMMANDS: [&str; 5] = ["Run", "Format", "Explain", "Share", "Export"];

    impl Render for Narrow {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let items = COMMANDS.map(|name| {
                let told = self.told.clone();
                ToolbarItem::new(name, name).disabled(name == "Format").on_select(move |_, _| told.borrow_mut().push(name))
            });
            let bar = Toolbar::new(&self.a, "bar", "Query", items).plain().size(ControlSize::Sm).overflow(ToolbarOverflow::Collapse);
            let bar = if self.below { bar.labels(ToolbarLabels::Below) } else { bar };
            div().w(px(self.width.get())).child(bar)
        }
    }

    fn item(name: &'static str) -> ElementId {
        ElementId::from((ElementId::from("bar"), name))
    }

    fn more() -> ElementId {
        ElementId::from((item("toolbar-more"), "trigger"))
    }

    fn in_bar(app: &mut HeadlessAppContext, handle: gpui_kit::AnyWindowHandle) -> Vec<&'static str> {
        look(app, handle, |window| COMMANDS.into_iter().filter(|name| window.try_find(item(*name)).is_some()).collect())
    }

    #[test]
    fn what_does_not_fit_moves_into_more_and_comes_back() {
        let mut app = headless();
        let (width, told) = (Rc::new(Cell::new(600.)), Rc::new(RefCell::new(Vec::new())));
        let (wide, heard) = (width.clone(), told.clone());
        let (handle, _) = window(&mut app, |a| Narrow { a, width: wide, told: heard, below: false }, Density::Compact, MotionLevel::Tactile);
        let settle = |app: &mut HeadlessAppContext| {
            for _ in 0..3 {
                step(app, handle, |_, _| {});
            }
        };
        settle(&mut app);
        assert_eq!(in_bar(&mut app, handle), COMMANDS);
        assert!(look(&mut app, handle, |window| window.try_find(more()).is_none()));

        // The focus on the last item follows it into More.
        step(&mut app, handle, |window, cx| window.focus_next(cx));
        step(&mut app, handle, |window, cx| window.press("end", cx));
        assert!(look(&mut app, handle, |window| window.find(item("Export")).focused() == Some(true)));
        width.set(170.);
        settle(&mut app);
        let left = in_bar(&mut app, handle);
        assert!(!left.is_empty() && left.len() < COMMANDS.len() && left == COMMANDS[..left.len()], "{left:?}");
        look(&mut app, handle, |window| {
            let (bar, more) = (window.find("bar").bounds(), window.find(more()));
            assert!(more.bounds().right() <= bar.right() + px(0.5), "the row fits: {:?} in {bar:?}", more.bounds());
            assert_eq!(more.focused(), Some(true));
        });

        // What it holds runs from the menu.
        step(&mut app, handle, |window, cx| window.press("up", cx));
        step(&mut app, handle, |window, cx| window.press("enter", cx));
        assert_eq!(*told.borrow(), ["Export"]);

        // Room again: More goes, and the focus is on the first item that was in it.
        width.set(600.);
        settle(&mut app);
        assert_eq!(in_bar(&mut app, handle), COMMANDS);
        let back = COMMANDS[left.len()..].iter().find(|name| **name != "Format").copied().unwrap();
        assert!(look(&mut app, handle, |window| window.find(item(back)).focused() == Some(true)), "{back}");
    }

    #[test]
    fn names_under_their_glyphs_wrap_and_never_collapse() {
        let mut app = headless();
        let width = Rc::new(Cell::new(120.));
        let (handle, a) =
            window(&mut app, |a| Narrow { a, width, told: Rc::default(), below: true }, Density::Compact, MotionLevel::Tactile);
        step(&mut app, handle, |_, _| {});
        assert_eq!(in_bar(&mut app, handle), COMMANDS);
        look(&mut app, handle, |window| {
            let (first, last) = (window.find(item("Run")).bounds(), window.find(item("Export")).bounds());
            assert!(last.top() >= first.bottom(), "the row breaks");
            assert!(first.size.height >= a.spatial().control_height_lg());
        });
    }
}
