//! The frame of an application, as the web's `SidebarLayout`.
use super::bottom_navigation::{BottomNavigation, BottomNavigationItem};
use super::markers::Markers;
use super::filter_panel::SidebarMenu;
use super::sidebar_panel::{PanelSizing, SidebarEdge, WidthChange};
use super::nav_item::NavItem;
use super::sidebar_rail::{
    RailBox, RailState, RailTile, SidebarRail, SidebarRailIndicator, SidebarRailItem, SidebarRailSize, SidebarRailSizing,
};
use super::toolbar::{Toolbar, ToolbarItem, ToolbarOverflow};
use crate::base::parts::{Block, measured, own_width, refusal};
use crate::base::{
    Badge, ButtonVariant, Dialog, DialogSize, Drawer, DrawerSide, IconButton, StackGap, Tone, layer, motion, status_dot,
};
use crate::{Appearance, ContainerStep, ControlSize, IconName, Plane, TextRole};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, Div, ElementId, Entity, FocusHandle, InteractiveElement as _, IntoElement, KeyDownEvent,
    ParentElement, Pixels, RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _,
    TestSupportExt as _, WeakFocusHandle, Window,
    base::{FocusTrapElement as _, LayoutDirection, LogicalStyledExt as _},
    deferred, div, px,
};
use std::{collections::HashSet, rc::Rc};

/// A window narrower than this has a dock in place of the rail, and sheets in place of the menu and
/// the bottom panel: the web's `md`.
const COMPACT: Pixels = px(768.);
/// A window narrower than this has no room for a secondary panel beside the page: the web's `lg`.
const NARROW: Pixels = px(1024.);
/// How wide the menu is, beside the page and over it, and the secondary panel.
const MENU: Pixels = px(272.);
const SHEET: Pixels = px(320.);
const SECONDARY: Pixels = px(384.);
/// How many destinations a dock has room for. With more of them the last place is More.
const DOCKED: usize = 5;
/// More's place among the destinations. No area of an application has it.
const MORE: &str = "\0more";

type Press = Rc<dyn Fn(&mut Window, &mut App)>;
type OpenChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type Build<T> = Box<dyn FnOnce(T, &mut Window, &mut App) -> AnyElement>;

/// The edge of the window the rail and its menu take, as the web's `side`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SidebarSide {
    #[default]
    Start,
    End,
}

/// Where the commands at the foot of the menu stand, as the web's `menuFooterAlign`. They keep
/// their own size, so the line has room to spare.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SidebarFootAlign {
    /// All together at the start.
    Start,
    /// All together at the end.
    End,
    /// The commands at the start, and the status at the end.
    #[default]
    Between,
}

/// One area of the application, in the rail and in the dock of a narrow window.
///
/// Without [`Self::href`], or with [`Self::menu`], it owns a menu: the one
/// [`SidebarLayout::sidebar_with`] builds for it.
#[derive(Clone)]
pub struct PrimaryNavigationItem {
    id: SharedString,
    label: SharedString,
    link: bool,
    menu: Option<bool>,
    icon: Option<IconName>,
    fallback: Option<SharedString>,
    markers: Markers,
    disabled: bool,
    on_select: Option<Press>,
}

impl PrimaryNavigationItem {
    /// `label` is its name. Every area needs an `id` of its own, which the tools at the foot of the
    /// menu do not use either.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            link: false,
            menu: None,
            icon: None,
            fallback: None,
            markers: Markers::default(),
            disabled: false,
            on_select: None,
        }
    }

    /// The page it opens, which makes it a link. Without it the area only opens its menu.
    pub fn href(mut self, _: impl Into<SharedString>) -> Self {
        self.link = true;
        self
    }

    /// Gives an area with a page a menu too. It opens with the page, and choosing the current area
    /// again folds it away.
    pub fn menu(mut self, menu: bool) -> Self {
        self.menu = Some(menu);
        self
    }

    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Initials where there is no glyph.
    pub fn fallback(mut self, initials: impl Into<SharedString>) -> Self {
        self.fallback = Some(initials.into());
        self
    }

    /// How many notifications wait there. Above 99 it shows "99+" and still announces the number.
    pub fn badge(mut self, count: usize) -> Self {
        self.markers.count(count);
        self
    }

    /// A short word in place of a count.
    pub fn badge_text(mut self, text: impl Into<SharedString>) -> Self {
        self.markers.word(text.into());
        self
    }

    /// The whole notice for assistive technology, such as "91 unread conversations".
    pub fn badge_label(mut self, label: impl Into<SharedString>) -> Self {
        self.markers.label = Some(label.into());
        self
    }

    pub fn badge_tone(mut self, tone: Tone) -> Self {
        self.markers.tone = tone;
        self
    }

    /// Presence or health, with the words that carry its meaning beyond the color.
    pub fn status(mut self, label: impl Into<SharedString>, tone: Tone) -> Self {
        self.markers.status = Some((label.into(), tone));
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Runs when the area is chosen. The page and the current area stay the application's.
    pub fn on_select(mut self, select: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(select));
        self
    }

    fn owns_menu(&self) -> bool {
        !self.link || self.menu.unwrap_or(false)
    }

    fn in_rail(&self, open: bool) -> SidebarRailItem {
        let item = SidebarRailItem::new(self.id.clone(), self.label.clone())
            .with_markers(self.markers.clone())
            .disabled(self.disabled);
        let item = if self.link { item.href("") } else { item };
        let item = if self.owns_menu() { item.expanded(open) } else { item };
        let item = match self.icon {
            Some(icon) => item.icon(icon),
            None => item,
        };
        match self.fallback.clone() {
            Some(fallback) => item.fallback(fallback),
            None => item,
        }
    }

    fn in_dock(&self, open: bool) -> BottomNavigationItem {
        let item = BottomNavigationItem::new(self.id.clone(), self.label.clone())
            .with_markers(self.markers.clone())
            .disabled(self.disabled);
        let item = if self.link { item.href("") } else { item };
        let item = if self.owns_menu() { item.expanded(open) } else { item };
        let item = match self.icon {
            Some(icon) => item.icon(icon),
            None => item,
        };
        match self.fallback.clone() {
            Some(fallback) => item.fallback(fallback),
            None => item,
        }
    }
}

/// What choosing an area does to the menu, as the web's `primaryActivation`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Activation {
    /// The page it opens brings its own menu.
    Leave,
    Close,
    Open,
    Toggle,
}

fn activation(link: bool, menu: bool, current: bool, open: bool) -> Activation {
    match (link, menu) {
        (true, false) => Activation::Close,
        (true, true) if !current => Activation::Leave,
        _ if open => Activation::Toggle,
        _ => Activation::Open,
    }
}

/// A surface of a [`SidebarLayout`], for what is drawn in it.
#[derive(Clone)]
pub struct SidebarLayoutPanel {
    area: Option<SharedString>,
    dismiss: Press,
}

impl SidebarLayoutPanel {
    /// The area whose menu this is. `None` in the other surfaces, and beside a rail of the
    /// application's own.
    pub fn area(&self) -> Option<&SharedString> {
        self.area.as_ref()
    }

    /// Closes the surface. A menu over a narrow window closes when the current area changes; call
    /// this when a destination inside the same area is chosen.
    pub fn dismiss(&self, window: &mut Window, cx: &mut App) {
        (self.dismiss)(window, cx);
    }
}

/// What a header places when it lays its own row out.
pub struct SidebarLayoutHeader {
    pub page_title: Option<AnyElement>,
    pub tools: Option<AnyElement>,
}

enum Header {
    Row(AnyElement),
    Own(Box<dyn FnOnce(SidebarLayoutHeader) -> AnyElement>),
}

/// The surfaces that open and close, by their place in [`LayoutState`].
const PANEL: usize = 0;
const SECOND: usize = 1;
const BOTTOM: usize = 2;

/// What the layout keeps between frames.
struct LayoutState {
    /// Whether each surface is open, where the application leaves it to the layout.
    own: [bool; 3],
    /// Which of them were open when it was last drawn.
    was: [bool; 3],
    width: Option<Pixels>,
    rail_open: bool,
    had_menu: bool,
    restore: Option<SharedString>,
    current: Option<SharedString>,
    /// The area whose menu is open.
    area: Option<SharedString>,
    /// The menu over a narrow window lists the areas the dock has no room for.
    more: bool,
    compact: bool,
    /// Whether the menu is over the page; `None` before the first frame.
    sheet: Option<bool>,
    /// It opened while the layout was there to see, so it slides in.
    slides: bool,
    trap: FocusHandle,
    previous: Option<WeakFocusHandle>,
}

/// One surface's open state, the application's or the layout's own.
#[derive(Clone)]
struct Switch {
    state: Entity<LayoutState>,
    at: usize,
    held: Option<bool>,
    change: Option<OpenChange>,
}

impl Switch {
    fn open(&self, cx: &App) -> bool {
        self.held.unwrap_or(self.state.read(cx).own[self.at])
    }

    fn set(&self, open: bool, window: &mut Window, cx: &mut App) {
        if self.open(cx) == open {
            return;
        }
        if self.held.is_none() {
            self.state.update(cx, |state, cx| {
                state.own[self.at] = open;
                cx.notify();
            });
        }
        if let Some(change) = &self.change {
            change(open, window, cx);
        }
    }

    /// Closes it while the layout is drawing: the application hears of it after the frame.
    fn give_way(&self, window: &mut Window, cx: &mut App) {
        if self.held.is_none() {
            self.state.update(cx, |state, _| state.own[self.at] = false);
        }
        if let Some(change) = self.change.clone() {
            window.defer(cx, move |window, cx| change(false, window, cx));
        }
    }
}

/// The frame of an application: a header across the top, the rail, the menu of the open area, a
/// column with the title row, the page and a docked bottom panel, and a secondary panel on the far
/// edge.
///
/// The areas are [`Self::navigation`]: the layout draws their rail, opens their menus and, in a
/// window under 768px, moves them to a dock at the foot with the menu as a sheet over the page. Or
/// give it a [`Self::rail`] of the application's own beside a menu. With a menu and children alone
/// it is no frame but a part of a page: two regions side by side, one over the other where there is
/// no room.
///
/// The title row shares its line with the rail's first tile and the menu's title. With a header,
/// the title and the tools join the header's row, so the place and its commands always sit on the
/// highest row. The page does not scroll by itself. Its parts are `(id, "menu")`, `(id, "main")`,
/// `(id, "secondary-panel")`, `(id, "bottom-panel")`, `(id, "rail")` and `(id, "dock")`.
#[derive(IntoElement)]
pub struct SidebarLayout {
    a: Appearance,
    id: ElementId,
    side: SidebarSide,
    navigation: Vec<PrimaryNavigationItem>,
    footer_navigation: Vec<PrimaryNavigationItem>,
    current: Option<SharedString>,
    navigation_label: SharedString,
    more_label: SharedString,
    dockable: bool,
    show_rail_labels: bool,
    rail_sizing: SidebarRailSizing,
    rail_top: Option<AnyElement>,
    rail: Option<AnyElement>,
    rail_open: Option<bool>,
    on_rail: Option<OpenChange>,
    rail_id: Option<ElementId>,
    panel_id: Option<ElementId>,
    menu: Option<SidebarMenu>,
    resizable: Option<bool>,
    panel_sizing: PanelSizing,
    panel_width: Option<Pixels>,
    on_width: Option<WidthChange>,
    sidebar: Option<Build<SidebarLayoutPanel>>,
    sidebar_label: SharedString,
    sidebar_width: Option<Pixels>,
    menu_heading: bool,
    panel_open: Option<bool>,
    on_panel: Option<OpenChange>,
    foot_items: Vec<ToolbarItem>,
    foot_align: SidebarFootAlign,
    foot_status_items: Vec<ToolbarItem>,
    foot_status: Option<AnyElement>,
    header: Option<Header>,
    page_title: Option<AnyElement>,
    tools: Option<AnyElement>,
    main: bool,
    main_id: Option<ElementId>,
    gap: StackGap,
    secondary: Option<Build<SidebarLayoutPanel>>,
    secondary_label: SharedString,
    secondary_width: Pixels,
    secondary_open: Option<bool>,
    on_secondary: Option<OpenChange>,
    bottom: Option<Build<SidebarLayoutPanel>>,
    bottom_label: SharedString,
    bottom_open: Option<bool>,
    on_bottom: Option<OpenChange>,
    children: crate::Children,
}

impl SidebarLayout {
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>) -> Self {
        Self {
            a: appearance.clone(),
            id: id.into(),
            side: SidebarSide::Start,
            navigation: Vec::new(),
            footer_navigation: Vec::new(),
            current: None,
            navigation_label: "Main navigation".into(),
            more_label: "More".into(),
            dockable: true,
            show_rail_labels: false,
            rail_sizing: SidebarRailSizing::default(),
            rail_top: None,
            rail: None,
            rail_open: None,
            on_rail: None,
            rail_id: None,
            panel_id: None,
            menu: None,
            resizable: None,
            panel_sizing: PanelSizing::default(),
            panel_width: None,
            on_width: None,
            sidebar: None,
            sidebar_label: "Sidebar".into(),
            sidebar_width: None,
            menu_heading: true,
            panel_open: None,
            on_panel: None,
            foot_items: Vec::new(),
            foot_align: SidebarFootAlign::Between,
            foot_status_items: Vec::new(),
            foot_status: None,
            header: None,
            page_title: None,
            tools: None,
            main: true,
            main_id: None,
            gap: StackGap::LayoutMd,
            secondary: None,
            secondary_label: "Secondary panel".into(),
            secondary_width: SECONDARY,
            secondary_open: None,
            on_secondary: None,
            bottom: None,
            bottom_label: "Bottom panel".into(),
            bottom_open: None,
            on_bottom: None,
            children: crate::Children::new(),
        }
    }

    /// The edge the rail and the menu take. The secondary panel takes the other.
    pub fn side(mut self, side: SidebarSide) -> Self {
        self.side = side;
        self
    }

    /// The areas of the application. In a wide window they are a rail, and in one under 768px a
    /// dock at the foot.
    pub fn navigation(mut self, items: impl IntoIterator<Item = PrimaryNavigationItem>) -> Self {
        self.navigation = items.into_iter().collect();
        self
    }

    /// Notices, settings, the account and what else belongs to the whole product: at the foot of
    /// the rail below a line, and after the areas in the dock.
    pub fn footer_navigation(mut self, items: impl IntoIterator<Item = PrimaryNavigationItem>) -> Self {
        self.footer_navigation = items.into_iter().collect();
        self
    }

    /// The area the person is in, or one of the tools at the foot of the menu, such as Settings,
    /// which marks no area. Opening the menu of another area never changes it.
    pub fn current_id(mut self, id: impl Into<SharedString>) -> Self {
        self.current = Some(id.into());
        self
    }

    /// What the rail and the dock are called; "Main navigation" by default.
    pub fn navigation_label(mut self, label: impl Into<SharedString>) -> Self {
        self.navigation_label = label.into();
        self
    }

    /// The name of the menu that holds what does not fit, in the dock and at the foot of the menu;
    /// "More" by default.
    pub fn more_label(mut self, label: impl Into<SharedString>) -> Self {
        self.more_label = label.into();
        self
    }

    /// Whether a narrow window moves the areas to a dock. It does by default; otherwise the rail
    /// stays.
    pub fn dockable(mut self, dockable: bool) -> Self {
        self.dockable = dockable;
        self
    }

    /// Shows the name of each area under its glyph in the rail. The foot of the menu follows, also
    /// beside a rail of the application's own.
    pub fn show_rail_labels(mut self, show: bool) -> Self {
        self.show_rail_labels = show;
        self
    }

    /// Sizes in pixels for the rail and the foot of the menu beside it, in place of the Density's.
    pub fn rail_sizing(mut self, sizing: SidebarRailSizing) -> Self {
        self.rail_sizing = sizing;
        self
    }

    /// A mark or a home button over the areas in the rail. The dock leaves it out.
    pub fn rail_top(mut self, content: impl IntoElement) -> Self {
        self.rail_top = Some(content.into_any_element());
        self
    }

    /// A rail of the application's own, usually a [`SidebarRail`], in place of
    /// [`Self::navigation`].
    pub fn rail(mut self, rail: impl IntoElement) -> Self {
        self.rail = Some(rail.into_any_element());
        self
    }

    /// Whether the application's own rail shows. It does by default.
    pub fn rail_open(mut self, open: bool) -> Self {
        self.rail_open = Some(open);
        self
    }

    /// Reports the requested visibility of a custom rail.
    pub fn on_rail_open_change(mut self, change: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_rail = Some(Rc::new(change));
        self
    }

    /// Gives the rail and its floating control a stable identity.
    pub fn rail_id(mut self, id: impl Into<ElementId>) -> Self {
        self.rail_id = Some(id.into());
        self
    }

    /// Gives the menu and its floating control a stable identity.
    pub fn panel_id(mut self, id: impl Into<ElementId>) -> Self {
        self.panel_id = Some(id.into());
        self
    }

    /// Use with navigation. The current area's label supplies the default title.
    pub fn menu(mut self, menu: SidebarMenu) -> Self {
        self.menu = Some(menu);
        self
    }

    /// Enables a floating tab and splitter. Defaults to true with primary navigation.
    pub fn resizable(mut self, resizable: bool) -> Self {
        self.resizable = Some(resizable);
        self
    }

    /// The application's controlled expanded width.
    pub fn panel_width(mut self, width: impl Into<Pixels>) -> Self {
        self.panel_width = Some(width.into());
        self
    }

    /// The menu's limits, initial width and reset point in logical pixels.
    pub fn panel_sizing(mut self, sizing: PanelSizing) -> Self {
        self.panel_sizing = sizing;
        self
    }

    /// Receives the bounded width requested by a drag, reset or key.
    pub fn on_panel_width_change(mut self, change: impl Fn(Pixels, &mut Window, &mut App) + 'static) -> Self {
        self.on_width = Some(Rc::new(change));
        self
    }

    /// The menu beside the rail: the open area's links and filters.
    pub fn sidebar(self, content: impl IntoElement) -> Self {
        let content = content.into_any_element();
        self.sidebar_with(move |_, _, _| content)
    }

    /// [`Self::sidebar`] for the area whose menu is open, with a way to close it.
    pub fn sidebar_with<E: IntoElement>(
        mut self,
        build: impl FnOnce(SidebarLayoutPanel, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.sidebar = Some(Box::new(move |panel, window, cx| build(panel, window, cx).into_any_element()));
        self
    }

    /// What the menu is called where no area names it; "Sidebar" by default.
    pub fn sidebar_label(mut self, label: impl Into<SharedString>) -> Self {
        self.sidebar_label = label.into();
        self
    }

    /// How wide the menu is beside the page: 272px, or a quarter of a part of a page.
    pub fn sidebar_width(mut self, width: impl Into<Pixels>) -> Self {
        self.sidebar_width = Some(width.into());
        self
    }

    /// Draws the open area's name over its menu, with a control that folds it away. On by default;
    /// turn it off when the content brings its own heading, as a SidebarPanel does.
    pub fn menu_heading(mut self, show: bool) -> Self {
        self.menu_heading = show;
        self
    }

    /// Holds whether the menu is open over a narrow window. Beside a rail of the application's own
    /// it also says whether the menu shows in a wide one, where it does by default. Without it the
    /// layout opens and closes the menu by itself.
    pub fn panel_open(mut self, open: bool) -> Self {
        self.panel_open = Some(open);
        self
    }

    /// Asks for the menu to open or to close.
    pub fn on_panel_open_change(mut self, change: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_panel = Some(Rc::new(change));
        self
    }

    /// Permanent commands at the foot of the menu, such as Settings. They are the rail's own tiles
    /// on the rail's last line, so both columns end as one bar, and they stay while the menu
    /// scrolls.
    pub fn menu_footer_items(mut self, items: impl IntoIterator<Item = ToolbarItem>) -> Self {
        self.foot_items = items.into_iter().collect();
        self
    }

    /// Where the commands at the foot of the menu stand.
    pub fn menu_footer_align(mut self, align: SidebarFootAlign) -> Self {
        self.foot_align = align;
        self
    }

    /// Commands that say how things are, such as Preferences or an update that waits, as tiles at
    /// the end of the foot. They never move into More.
    pub fn menu_footer_status_items(mut self, items: impl IntoIterator<Item = ToolbarItem>) -> Self {
        self.foot_status_items = items.into_iter().collect();
        self
    }

    /// A status or a control that is no command, after the foot's commands.
    pub fn menu_footer_status(mut self, content: impl IntoElement) -> Self {
        self.foot_status = Some(content.into_any_element());
        self
    }

    /// A row of the whole product across the top. The title and the tools of the page follow it on
    /// the same line.
    pub fn header(mut self, content: impl IntoElement) -> Self {
        self.header = Some(Header::Row(content.into_any_element()));
        self
    }

    /// A header that lays its own row out, with the page's title and tools to place in it.
    pub fn header_with<E: IntoElement>(mut self, build: impl FnOnce(SidebarLayoutHeader) -> E + 'static) -> Self {
        self.header = Some(Header::Own(Box::new(move |parts| build(parts).into_any_element())));
        self
    }

    /// Where the person is, usually Breadcrumbs and the page's heading.
    pub fn page_title(mut self, content: impl IntoElement) -> Self {
        self.page_title = Some(content.into_any_element());
        self
    }

    /// Commands at the end of the title row, such as the toggles of the two panels.
    pub fn tools(mut self, content: impl IntoElement) -> Self {
        self.tools = Some(content.into_any_element());
        self
    }

    /// Whether the page is the window's main landmark. Turn it off inside a shell that already has
    /// one.
    pub fn main(mut self, main: bool) -> Self {
        self.main = main;
        self
    }

    /// The page's own id, in place of `(id, "main")`.
    pub fn main_id(mut self, id: impl Into<ElementId>) -> Self {
        self.main_id = Some(id.into());
        self
    }

    /// The room between the children of the page. `LayoutMd` by default.
    pub fn gap(mut self, gap: StackGap) -> Self {
        self.gap = gap;
        self
    }

    /// A second surface on the far edge: a record, a schema, documentation. In a window under
    /// 1024px it is a drawer from that edge.
    pub fn secondary_panel(self, content: impl IntoElement) -> Self {
        let content = content.into_any_element();
        self.secondary_panel_with(move |_, _, _| content)
    }

    /// [`Self::secondary_panel`], with a way to close it.
    pub fn secondary_panel_with<E: IntoElement>(
        mut self,
        build: impl FnOnce(SidebarLayoutPanel, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.secondary = Some(Box::new(move |panel, window, cx| build(panel, window, cx).into_any_element()));
        self
    }

    /// What the secondary panel is called; "Secondary panel" by default.
    pub fn secondary_panel_label(mut self, label: impl Into<SharedString>) -> Self {
        self.secondary_label = label.into();
        self
    }

    /// How wide the secondary panel is beside the page; 384px by default.
    pub fn secondary_panel_width(mut self, width: impl Into<Pixels>) -> Self {
        self.secondary_width = width.into();
        self
    }

    /// Whether the secondary panel is open. It is closed by default.
    pub fn secondary_panel_open(mut self, open: bool) -> Self {
        self.secondary_open = Some(open);
        self
    }

    /// Asks for the secondary panel to close: from the drawer, from
    /// [`SidebarLayoutPanel::dismiss`], or when another surface opens over a narrow window.
    pub fn on_secondary_panel_open_change(mut self, change: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_secondary = Some(Rc::new(change));
        self
    }

    /// A surface docked under the page, such as a terminal or a log. In a window under 768px it is
    /// a sheet from the foot.
    pub fn bottom_panel(self, content: impl IntoElement) -> Self {
        let content = content.into_any_element();
        self.bottom_panel_with(move |_, _, _| content)
    }

    /// [`Self::bottom_panel`], with a way to close it.
    pub fn bottom_panel_with<E: IntoElement>(
        mut self,
        build: impl FnOnce(SidebarLayoutPanel, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.bottom = Some(Box::new(move |panel, window, cx| build(panel, window, cx).into_any_element()));
        self
    }

    /// What the bottom panel is called; "Bottom panel" by default.
    pub fn bottom_panel_label(mut self, label: impl Into<SharedString>) -> Self {
        self.bottom_label = label.into();
        self
    }

    /// Whether the bottom panel is open. It is closed by default.
    pub fn bottom_panel_open(mut self, open: bool) -> Self {
        self.bottom_open = Some(open);
        self
    }

    /// Asks for the bottom panel to close, as [`Self::on_secondary_panel_open_change`].
    pub fn on_bottom_panel_open_change(mut self, change: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_bottom = Some(Rc::new(change));
        self
    }

    fn navigates(&self) -> bool {
        !self.navigation.is_empty() || !self.footer_navigation.is_empty()
    }

    /// Why it cannot be drawn.
    fn fault(&self) -> Option<String> {
        if self.navigates() && self.rail.is_some() {
            return Some("Give it navigation items or a rail of your own, not both.".into());
        }
        if self.menu.is_some() && (!self.navigates() || self.sidebar.is_some() || !self.foot_items.is_empty()
            || !self.foot_status_items.is_empty() || self.foot_status.is_some()) {
            return Some("A menu needs navigation and owns its sidebar and footer.".into());
        }
        if !self.panel_sizing.valid() {
            return Some("Panel widths must be finite, positive and ordered from minimum to initial to maximum.".into());
        }
        let areas = || self.navigation.iter().chain(&self.footer_navigation).map(|item| &item.id);
        let tools = || self.foot_items.iter().chain(&self.foot_status_items).map(ToolbarItem::id);
        let mut seen = HashSet::new();
        if let Some(twice) = areas().chain(tools()).find(|id| !seen.insert(*id)) {
            return Some(format!("Two areas or tools have the id \"{twice}\"."));
        }
        let current = self.current.as_ref().filter(|_| self.navigates())?;
        (!seen.contains(current)).then(|| format!("The current area \"{current}\" is none of its areas or tools."))
    }

    /// A menu and children alone are a part of a page, not a frame.
    fn is_part(&self) -> bool {
        !self.navigates()
            && self.rail.is_none()
            && self.header.is_none()
            && self.page_title.is_none()
            && self.tools.is_none()
            && self.secondary.is_none()
            && self.bottom.is_none()
            && self.foot_items.is_empty()
            && self.foot_status_items.is_empty()
            && self.foot_status.is_none()
    }

    /// The menu and the page side by side, a quarter and three, or one over the other.
    fn part(self, a: &Appearance, window: &mut Window, cx: &mut App) -> AnyElement {
        let gap = self.gap.room(a);
        let width = own_width(&self.id, window, cx);
        let stacked = width.read(cx).is_some_and(|width| width < a.container(ContainerStep::ThreeXl));
        let region = |share: f32, own: Option<Pixels>| {
            let region = div().flex().flex_col().gap(gap).min_w_0();
            match own {
                _ if stacked => region.w_full(),
                Some(width) => region.flex_none().w(width),
                None => region.flex_grow(share).flex_basis(px(0.)),
            }
        };
        let panel = SidebarLayoutPanel { area: None, dismiss: Rc::new(|_, _| ()) };
        let menu = self.sidebar.map(|build| {
            region(1., self.sidebar_width)
                .id(self.panel_id.unwrap_or_else(|| (self.id.clone(), "menu").into()))
                .test_support()
                .role(Role::Complementary)
                .aria_label(self.sidebar_label)
                .child(build(panel, window, cx))
        });
        let main = region(3., None)
            .id(self.main_id.unwrap_or_else(|| (self.id.clone(), "main").into()))
            .test_support()
            .role(if self.main { Role::Main } else { Role::Group })
            .children(self.children);
        let root = div().id(self.id).test_support().w_full().min_w_0().flex().gap(a.spatial().layout_gap_md());
        let root = if stacked { root.flex_col() } else { root.items_start() };
        let root = match self.side {
            SidebarSide::Start => root.children(menu).child(main),
            SidebarSide::End => root.child(main).children(menu),
        };
        measured(root, width).into_any_element()
    }

    fn frame(mut self, a: &Appearance, window: &mut Window, cx: &mut App) -> AnyElement {
        let (p, s) = (a.palette(), a.spatial());
        let rule = p.border_muted().gpui();
        let id = self.id.clone();
        let part = |name: &'static str| ElementId::from((id.clone(), name));
        let view = window.viewport_size();
        let (compact, narrow) = (view.width < COMPACT, view.width < NARROW);
        let navigates = self.navigates();
        let resizable = self.resizable.unwrap_or(navigates);
        let custom = self.rail.is_some();
        let has_menu = self.menu.is_some();
        let rail_id = self.rail_id.clone().unwrap_or_else(|| part("rail"));
        let panel_id = self.panel_id.clone().unwrap_or_else(|| part("menu"));
        let mirrored = LayoutDirection::global(cx).is_rtl() != (self.side == SidebarSide::End);
        if has_menu {
            for item in self.navigation.iter_mut().chain(&mut self.footer_navigation) {
                if Some(&item.id) == self.current.as_ref() {
                    item.menu.get_or_insert(true);
                }
            }
        }
        let areas: Rc<Vec<PrimaryNavigationItem>> =
            Rc::new(self.navigation.iter().chain(&self.footer_navigation).cloned().collect());
        // A tool at the foot of the menu, such as Settings, is no area.
        let current = self.current.clone().filter(|id| areas.iter().any(|area| area.id == *id));
        let with_menu = |id: &Option<SharedString>| {
            areas.iter().find(|area| Some(&area.id) == id.as_ref() && area.owns_menu()).map(|area| area.id.clone())
        };

        let state = window.use_keyed_state(part("layout"), cx, |_, cx| LayoutState {
            own: [!navigates && !compact, false, false],
            width: None,
            rail_open: true,
            had_menu: has_menu,
            restore: None,
            was: [false; 3],
            current: self.current.clone(),
            area: with_menu(&current),
            more: false,
            compact,
            sheet: None,
            slides: false,
            trap: cx.focus_handle(),
            previous: None,
        });
        let switch = |at, held, change: &Option<OpenChange>| Switch { state: state.clone(), at, held, change: change.clone() };
        // Beside a rail of the application's own the menu shows, unless it is told otherwise.
        let shown = self.panel_open.or((!navigates && !resizable).then_some(!compact));
        let panel = switch(PANEL, shown, &self.on_panel);
        let secondary = switch(SECOND, self.secondary_open, &self.on_secondary);
        let bottom = switch(BOTTOM, self.bottom_open, &self.on_bottom);
        let switches = [&panel, &secondary, &bottom];
        let mut open = switches.map(|switch| switch.open(cx));
        open[SECOND] &= self.secondary.is_some();
        open[BOTTOM] &= self.bottom.is_some();

        // Another page brings its own menu, and another shape of the window starts without one over
        // it.
        let left = state.read(cx).current != self.current || state.read(cx).had_menu != has_menu;
        let resized = state.read(cx).compact != compact;
        if left || resized {
            let area = with_menu(&current);
            state.update(cx, |state, _| {
                if left {
                    state.current = self.current.clone();
                    state.had_menu = has_menu;
                    state.restore = None;
                    state.area = area;
                }
                if resized && !navigates && self.panel_open.is_none() {
                    state.own[PANEL] = !compact;
                    open[PANEL] = !compact;
                }
                state.compact = compact;
                state.more = false;
            });
            if navigates && open[PANEL] {
                panel.give_way(window, cx);
                open[PANEL] = false;
            }
        }
        // Over a narrow window one surface shows at a time: the one that has just opened.
        let was = if resized { [false; 3] } else { state.read(cx).was };
        if compact && let Some(opened) = (0..3).find(|at| open[*at] && !was[*at]) {
            for at in (0..3).filter(|at| *at != opened) {
                if open[at] {
                    switches[at].give_way(window, cx);
                    open[at] = false;
                }
            }
        }

        let sheet = compact && open[PANEL] && (navigates || self.sidebar.is_some());
        let (trap, before) = (state.read(cx).trap.clone(), state.read(cx).sheet);
        if before != Some(sheet) {
            let previous = match before {
                Some(false) => {
                    let previous = window.focused(cx).map(|focus| focus.downgrade());
                    trap.focus(window, cx);
                    previous
                }
                Some(true) => {
                    let previous = state.update(cx, |state, _| state.previous.take()).and_then(|focus| focus.upgrade());
                    if trap.contains_focused(window, cx) {
                        match previous {
                            Some(previous) => previous.focus(window, cx),
                            None => window.blur(cx),
                        }
                    }
                    None
                }
                None => None,
            };
            state.update(cx, |state, _| {
                state.previous = previous;
                state.slides = before.is_some();
                state.sheet = Some(sheet);
            });
        }
        state.update(cx, |state, _| state.was = open);
        let (area, more, slides) = {
            let state = state.read(cx);
            (with_menu(&state.area), state.more, state.slides)
        };

        let close: Press = {
            let (state, panel) = (state.clone(), panel.clone());
            Rc::new(move |window, cx| {
                state.update(cx, |state, cx| {
                    state.more = false;
                    if !compact {
                        state.restore = state.area.take();
                    }
                    cx.notify();
                });
                panel.set(false, window, cx);
            })
        };
        let choose: Rc<dyn Fn(&SharedString, &mut Window, &mut App)> = {
            let (state, areas, panel, current) = (state.clone(), areas.clone(), panel.clone(), current.clone());
            Rc::new(move |id, window, cx| {
                if id.as_ref() == MORE {
                    state.update(cx, |state, cx| {
                        state.more = true;
                        cx.notify();
                    });
                    return panel.set(true, window, cx);
                }
                let Some(area) = areas.iter().find(|area| area.id == *id && !area.disabled) else { return };
                if let Some(select) = &area.on_select {
                    select(window, cx);
                }
                let shows = !compact && state.read(cx).area.as_ref() == Some(id);
                let next = activation(area.link, area.owns_menu(), current.as_ref() == Some(id), shows);
                state.update(cx, |state, cx| {
                    state.more = false;
                    match next {
                        Activation::Leave => {}
                        Activation::Open => {
                            state.area = Some(id.clone());
                            state.restore = None;
                        }
                        Activation::Toggle => state.restore = state.area.take(),
                        Activation::Close => {
                            state.area = None;
                            state.restore = None;
                        }
                    }
                    cx.notify();
                });
                match next {
                    Activation::Leave => {}
                    Activation::Open => panel.set(true, window, cx),
                    Activation::Close | Activation::Toggle => panel.set(false, window, cx),
                }
            })
        };

        let shows = |id: &SharedString| area.as_ref() == Some(id) && (!compact || open[PANEL] && !more);

        // The rail, and the foot of the menu that ends on its last line.
        let docked = navigates && self.dockable && compact;
        let names = self.show_rail_labels;
        let rail_state = window.use_keyed_state(part("rail-state"), cx, |_, _| RailState::new());
        let fit = names && (!navigates || rail_state.read(cx).names_fit());
        let tile = RailBox::new(a, SidebarRailSize::Md, SidebarRailIndicator::Bar, fit, &self.rail_sizing).foot(a, names);
        let rail_open = self.rail_open.unwrap_or(state.read(cx).rail_open);
        let rail = if navigates {
            let split = self.navigation.len();
            let mut items: Vec<_> = areas.iter().map(|item| item.in_rail(shows(&item.id))).collect();
            let footer = items.split_off(split);
            let choose = choose.clone();
            (!docked).then(|| {
                let rail = SidebarRail::new(a, rail_id.clone(), self.navigation_label.clone(), items)
                    .footer_items(footer)
                    .show_labels(names)
                    .sizing(self.rail_sizing)
                    .state(rail_state)
                    .on_select(move |id, window, cx| choose(id, window, cx));
                let rail = match current.clone() {
                    Some(current) => rail.current_id(current),
                    None => rail,
                };
                match self.rail_top.take() {
                    Some(top) => rail.top(top),
                    None => rail,
                }
                .into_any_element()
            })
        } else {
            self.rail.take().filter(|_| rail_open)
        };
        let rail = if custom && resizable && !compact {
            let (state, held, change) = (state.clone(), self.rail_open, self.on_rail.clone());
            let edge = SidebarEdge {
                id: rail_id.clone(),
                title: self.navigation_label.clone(),
                hidden: !rail_open,
                mirrored,
                flush: true,
                resize: None,
                toggle: Rc::new(move |window, cx| {
                    if held.is_none() {
                        state.update(cx, |state, cx| {
                            state.rail_open = !rail_open;
                            cx.notify();
                        });
                    }
                    if let Some(change) = &change {
                        change(!rail_open, window, cx);
                    }
                }),
            }.render(a, window, cx);
            Some(div().id(rail_id).test_support().relative().flex_none().h_full().min_h_0().children(rail).child(edge).into_any_element())
        } else {
            rail.map(|rail| {
                let region = div().flex_none().h_full().min_h_0().child(rail);
                if custom { region.id(rail_id).test_support().into_any_element() } else { region.into_any_element() }
            })
        };

        let end = self.side == SidebarSide::End;
        let restore = with_menu(&state.read(cx).restore);
        let section = area.as_ref().or(restore.as_ref());
        let label = section.and_then(|id| areas.iter().find(|area| area.id == *id)).map(|area| area.label.clone());
        let title = self.menu.as_ref().and_then(|menu| menu.title.clone()).or(label).unwrap_or(self.sidebar_label.clone());
        let content = self.menu.take().map(|menu| {
            let close = (compact || !resizable).then(|| close.clone());
            menu.panel(a, (panel_id.clone(), "panel").into(), title.clone(), close).remember(window, cx)
        });
        let title = if more && sheet { self.more_label.clone() } else { title };
        let foot = self.foot(a, tile);
        // Beside the page, or over it.
        let menu = |content: AnyElement, heading: bool, cx: &App| {
            div()
                .id(panel_id.clone())
                .test_support()
                .role(Role::Complementary)
                .aria_label(title.clone())
                .h_full()
                .min_h_0()
                .min_w_0()
                .flex()
                .flex_col()
                .overflow_hidden()
                .bg(p.sunken.gpui())
                .text_color(p.ink.gpui())
                .map(|menu| if end { menu.border_s(px(1.), cx) } else { menu.border_e(px(1.), cx) })
                .border_color(rule)
                .children(heading.then(|| {
                    let close = close.clone();
                    let glyph = if mirrored { IconName::ArrowRightFromLine } else { IconName::ArrowLeftFromLine };
                    div()
                        .flex_none()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(s.gap_md())
                        .min_h(s.control_height_lg() + s.inset_sm())
                        .pt(s.inset_sm())
                        .px(s.inset_sm())
                        .child(
                            a.text(TextRole::Heading)
                                .id(part("menu-title"))
                                .test_support()
                                .role(Role::Heading)
                                .aria_level(2)
                                .min_w_0()
                                .truncate()
                                .child(title.clone()),
                        )
                        .when(compact || !resizable, |row| row.child(
                            IconButton::new(a, part("menu-close"), format!("Close {title}"), glyph)
                                .variant(ButtonVariant::Ghost)
                                .size(ControlSize::Sm)
                                .on_click(move |_, window, cx| close(window, cx)),
                        ))
                }))
                .child(div().id(part("menu-content")).flex_1().min_h_0().min_w_0()
                    .map(|body| if has_menu && !more { body.overflow_hidden() } else { body.overflow_y_scroll() })
                    .child(content))
                .children(foot)
        };
        let built = |build: Option<Build<SidebarLayoutPanel>>, window: &mut Window, cx: &mut App| {
            let panel = SidebarLayoutPanel { area: area.clone(), dismiss: close.clone() };
            content.map(IntoElement::into_any_element)
                .or_else(|| build.map(|build| build(panel, window, cx)))
                .unwrap_or_else(|| div().into_any_element())
        };
        let beside = if navigates { !compact && area.is_some() } else { !compact && open[PANEL] && self.sidebar.is_some() };
        let sizing = self.panel_sizing;
        let width = self.panel_width.or(state.read(cx).width).or(self.sidebar_width).unwrap_or(sizing.initial);
        let width = if resizable { sizing.constrain(width) } else { self.panel_width.or(self.sidebar_width).unwrap_or(MENU) };
        let mut aside = None;
        let mut over = None;
        if beside {
            let content = built(self.sidebar.take(), window, cx);
            let menu = menu(content, navigates && self.menu_heading && !has_menu, cx);
            aside = Some(menu.flex_none().w(width).into_any_element());
        } else if sheet {
            let content = if more {
                let areas = areas.get(DOCKED - 1..).unwrap_or_default();
                rest(a, &part("rest"), areas, &self.more_label, current.as_ref(), &choose).into_any_element()
            } else {
                built(self.sidebar.take(), window, cx)
            };
            let width = SHEET.min(view.width - s.inset_lg());
            let from = if mirrored { width } else { -width };
            let escape = close.clone();
            let menu = menu(content, navigates && (more || !has_menu && self.menu_heading), cx)
                .size_full()
                .shadow(a.elevation_shadow(crate::Elevation::Overlay))
                .on_key_down(move |event, window, cx| on_escape(event, &escape, window, cx))
                .focus_trap(panel_id.clone(), &trap);
            let menu = crate::on_plane(Plane::Overlay, menu);
            let menu = if slides {
                motion::slide_reveal(div().size_full().child(menu), part("menu-slide"), a, from, px(0.))
            } else {
                menu.into_any_element()
            };
            over = Some(self.over_page(a, width, mirrored, menu, close.clone()));
        }

        if resizable && !compact && (navigates && section.is_some() || custom && self.sidebar.is_some() || beside) {
            let (resize_state, change, held) = (state.clone(), self.on_width.clone(), self.panel_width);
            let resize: WidthChange = Rc::new(move |next, window, cx| {
                if held.is_none() {
                    resize_state.update(cx, |state, cx| {
                        state.width = Some(next);
                        cx.notify();
                    });
                }
                if let Some(change) = &change {
                    change(next, window, cx);
                }
            });
            let (toggle_state, panel) = (state.clone(), panel.clone());
            let edge = SidebarEdge {
                id: panel_id,
                title,
                hidden: !beside,
                mirrored,
                flush: custom && !rail_open,
                resize: Some((width, sizing, resize)),
                toggle: Rc::new(move |window, cx| {
                    if navigates {
                        toggle_state.update(cx, |state, cx| {
                            std::mem::swap(&mut state.area, &mut state.restore);
                            cx.notify();
                        });
                    }
                    panel.set(!beside, window, cx);
                }),
            }.render(a, window, cx);
            aside = Some(div().relative().flex_none().h_full().min_h_0().w(if beside { width } else { px(0.) })
                .children(aside).child(edge).into_any_element());
        }

        // The page's own column.
        let (bar, row) = (self.page_title.take(), self.tools.take());
        let title_part = |content: AnyElement| {
            div()
                .id(part("title"))
                .test_support()
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .flex()
                .items_center()
                .gap(s.gap_sm())
                .child(content)
                .into_any_element()
        };
        let tools_part = |content: AnyElement| {
            div()
                .id(part("tools"))
                .test_support()
                .role(Role::Toolbar)
                .flex_none()
                .flex()
                .items_center()
                .gap(s.gap_sm())
                .child(content)
                .into_any_element()
        };
        let (page_title, tools) = (bar.map(title_part), row.map(tools_part));
        let mut title_row = None;
        let header = match self.header.take() {
            Some(Header::Row(content)) => Some(
                div()
                    .flex()
                    .items_center()
                    .gap(s.gap_md())
                    .border_b_1()
                    .border_color(rule)
                    .child(content)
                    .children(page_title)
                    .children(tools),
            ),
            Some(Header::Own(build)) => Some(div().child(build(SidebarLayoutHeader { page_title, tools }))),
            None => {
                title_row = (page_title.is_some() || tools.is_some()).then(|| {
                    // The rail's first tile sits inset-sm from the top, and this row shares its line.
                    div()
                        .flex_none()
                        .min_h(s.control_height_lg() + s.inset_sm())
                        .pt(s.inset_sm())
                        .px(s.inset_md())
                        .flex()
                        .items_center()
                        .gap(s.gap_md())
                        .child(page_title.unwrap_or_else(|| div().flex_1().into_any_element()))
                        .children(tools)
                });
                None
            }
        };
        let header = header.map(|header| header.id(part("header")).test_support().role(Role::Banner).flex_none().w_full());
        let main = div()
            .id(self.main_id.take().unwrap_or_else(|| part("main")))
            .test_support()
            .role(if self.main { Role::Main } else { Role::Group })
            .flex_1()
            .min_h_0()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(self.gap.room(a))
            .when(navigates, |main| main.p(s.inset_md()))
            .children(self.children);

        // The other two surfaces: docked, or a drawer and a sheet where there is no room.
        let shut = |switch: &Switch| {
            let switch = switch.clone();
            SidebarLayoutPanel { area: None, dismiss: Rc::new(move |window, cx| switch.set(false, window, cx)) }
        };
        let drawer = |name: &'static str, label: &SharedString, content: AnyElement, switch: &Switch| {
            let shown = open[switch.at];
            let switch = switch.clone();
            Dialog::new(a, part(name), label.clone())
                .size(DialogSize::Small)
                .content(content)
                .open(shown)
                .on_open_change(move |open, window, cx| switch.set(*open, window, cx))
        };
        // The web's min(38dvh, 22rem).
        let docked_height = (view.height * 0.38).min(px(352.));
        let mut terminal = None;
        let mut drawers: Vec<AnyElement> = Vec::new();
        if let Some(build) = self.bottom.take().filter(|_| compact || open[BOTTOM]) {
            let content = build(shut(&bottom), window, cx);
            if compact {
                let content = div().id(part("bottom-content")).w_full().max_h(view.height * 0.6).overflow_y_scroll().child(content);
                let dialog = drawer("bottom-panel", &self.bottom_label, content.into_any_element(), &bottom);
                drawers.push(Drawer::new(dialog, DrawerSide::Bottom).into_any_element());
            } else {
                terminal = Some(
                    div()
                        .id(part("bottom-panel"))
                        .test_support()
                        .role(Role::Region)
                        .aria_label(self.bottom_label.clone())
                        .flex_none()
                        .h(docked_height)
                        .min_w_0()
                        .overflow_y_scroll()
                        .border_t_1()
                        .border_color(rule)
                        .bg(p.sunken.gpui())
                        .child(content),
                );
            }
        }
        let mut second = None;
        if let Some(build) = self.secondary.take().filter(|_| narrow || open[SECOND]) {
            let content = build(shut(&secondary), window, cx);
            if narrow {
                let dialog = drawer("secondary-panel", &self.secondary_label, content, &secondary);
                let side = if mirrored { DrawerSide::Left } else { DrawerSide::Right };
                drawers.push(Drawer::new(dialog, side).into_any_element());
            } else {
                second = Some(
                    div()
                        .id(part("secondary-panel"))
                        .test_support()
                        .role(Role::Complementary)
                        .aria_label(self.secondary_label.clone())
                        .flex_none()
                        .w(self.secondary_width)
                        .h_full()
                        .overflow_y_scroll()
                        .map(|panel| if end { panel.border_e(px(1.), cx) } else { panel.border_s(px(1.), cx) })
                        .border_color(rule)
                        .bg(p.sunken.gpui())
                        .child(content),
                );
            }
        }

        let dock = docked.then(|| {
            let fits = if areas.len() > DOCKED { DOCKED - 1 } else { areas.len() };
            let mut items: Vec<_> = areas[..fits].iter().map(|area| area.in_dock(shows(&area.id))).collect();
            let rest = &areas[fits..];
            if !rest.is_empty() {
                let waiting: usize = rest.iter().filter_map(|area| area.markers.counted()).sum();
                let item = BottomNavigationItem::new(MORE, self.more_label.clone()).fallback("···").expanded(open[PANEL] && more);
                items.push(if waiting > 0 { item.badge(waiting) } else { item });
            }
            let here = current.as_ref().map(|id| {
                if rest.iter().any(|area| area.id == *id) { SharedString::new_static(MORE) } else { id.clone() }
            });
            let choose = choose.clone();
            let bar = BottomNavigation::new(a, part("dock"), self.navigation_label.clone(), items)
                .on_select(move |id, window, cx| choose(id, window, cx));
            let bar = match here {
                Some(here) => bar.current_id(here),
                None => bar,
            };
            // It stays in reach while the menu is over the page.
            let escape = close.clone();
            div()
                .flex_none()
                .w_full()
                .when(sheet, |dock| dock.on_key_down(move |event, window, cx| on_escape(event, &escape, window, cx)))
                .child(bar)
        });

        let line = |row: Div| {
            let row = row.flex().flex_1().min_h_0().min_w_0();
            if mirrored { row.flex_row_reverse() } else { row.flex_row() }
        };
        let column =
            div().flex_1().min_w_0().h_full().min_h_0().flex().flex_col().children(title_row).child(main).children(terminal);
        let page = line(div()).relative().h_full().children(aside).child(column).children(second).children(over);
        div()
            .id(id.clone())
            .test_support()
            .size_full()
            .min_h_0()
            .flex()
            .flex_col()
            .children(header)
            .child(line(div()).w_full().children(rail).child(page))
            .children(dock)
            .children(drawers)
            .into_any_element()
    }

    /// The foot of the menu, which ends on the rail's last line with the rail's own tiles.
    fn foot(&mut self, a: &Appearance, tile: RailTile) -> Option<Block> {
        let s = a.spatial();
        let (names, between) = (self.show_rail_labels, self.foot_align == SidebarFootAlign::Between);
        let mut items = std::mem::take(&mut self.foot_items);
        let ends = std::mem::take(&mut self.foot_status_items);
        items.extend(ends.into_iter().map(|item| if between { item.at_end() } else { item }));
        let status = self.foot_status.take();
        if items.is_empty() && status.is_none() {
            return None;
        }
        let tools = (!items.is_empty()).then(|| {
            Toolbar::new(a, (self.id.clone(), "menu-tools"), format!("{} tools", self.navigation_label), items)
                .plain()
                .size(if names { ControlSize::Md } else { ControlSize::Lg })
                // Tiles with names share the line. Glyphs alone keep their square, and the last
                // ones move into More.
                .overflow(if between && !names { ToolbarOverflow::Collapse } else { ToolbarOverflow::Wrap })
                .more_label(self.more_label.clone())
                .at_foot(tile, between)
        });
        let foot = div()
            .id((self.id.clone(), "menu-foot"))
            .test_support()
            .flex_none()
            .w_full()
            .min_h(px(1.) + tile.over_line + tile.height + tile.ends)
            .flex()
            .items_center()
            .gap(if names { s.gap_sm() } else { s.gap_md() })
            .px(s.inset_sm())
            .pt(tile.over_line)
            .pb(tile.ends)
            .border_t_1()
            .border_color(a.palette().border_muted().gpui())
            .when(self.foot_align == SidebarFootAlign::End, |foot| foot.justify_end())
            .children(tools)
            .children(status.map(|status| div().flex_none().when(between, |status| status.ml_auto()).child(status)));
        Some(foot)
    }

    /// Lays the menu over the page, from the rail's edge, on a shade that closes it.
    fn over_page(&self, a: &Appearance, width: Pixels, mirrored: bool, menu: AnyElement, close: Press) -> AnyElement {
        let p = a.palette();
        let over = layer::above(layer::OVER_PAGE);
        let shade = div()
            .id((self.id.clone(), "scrim"))
            .test_support()
            .absolute()
            .inset_0()
            .bg(p.scrim.unwrap_or(p.ink).gpui().opacity(0.6))
            .on_click(move |_, window, cx| close(window, cx));
        let sheet = div().absolute().top_0().bottom_0().w(width).occlude().map(|sheet| if mirrored { sheet.right_0() } else { sheet.left_0() });
        let cover = div().absolute().inset_0().overflow_hidden().occlude().child(shade).child(sheet.child(menu));
        deferred(layer::within(over, cover)).with_priority(over).into_any_element()
    }
}

fn on_escape(event: &KeyDownEvent, close: &Press, window: &mut Window, cx: &mut App) {
    if event.keystroke.key == "escape" && !event.keystroke.modifiers.modified() {
        cx.stop_propagation();
        close(window, cx);
    }
}

/// The areas the dock has no room for, as a list in the menu.
fn rest(
    a: &Appearance,
    id: &ElementId,
    areas: &[PrimaryNavigationItem],
    label: &SharedString,
    current: Option<&SharedString>,
    choose: &Rc<dyn Fn(&SharedString, &mut Window, &mut App)>,
) -> Block {
    let s = a.spatial();
    div()
        .id(id.clone())
        .test_support()
        .role(Role::Navigation)
        .aria_label(label.clone())
        .flex()
        .flex_col()
        .gap(s.gap_sm())
        .p(s.inset_sm())
        .children(areas.iter().map(|area| {
            let row = ElementId::from((id.clone(), area.id.clone()));
            let badge = area.markers.shown().map(|shown| Badge::new(a, (row.clone(), "badge"), shown).tone(area.markers.tone));
            let status = area.markers.status.as_ref().map(|(_, tone)| status_dot(a, *tone));
            let marks = (badge.is_some() || status.is_some())
                .then(|| div().flex().items_center().gap(s.gap_sm()).children(badge).children(status));
            let (choose, chosen) = (choose.clone(), area.id.clone());
            let item = NavItem::new(a, row, area.markers.announced(&area.label))
                .current(current == Some(&area.id))
                .disabled(area.disabled)
                .on_click(move |_, window, cx| choose(&chosen, window, cx))
                .child(div().truncate().child(area.label.clone()));
            let item = if area.link { item.href("") } else { item };
            let item = match area.icon {
                Some(icon) => item.icon(icon),
                None => item,
            };
            match marks {
                Some(marks) => item.trailing(marks),
                None => item,
            }
        }))
}

impl ParentElement for SidebarLayout {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for SidebarLayout {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.a.for_app(cx);
        if let Some(fault) = self.fault() {
            return refusal(a, self.id, self.sidebar_label, fault);
        }
        if self.is_part() {
            return self.part(a, window, cx);
        }
        // A hint inside reads this surface's plane.
        let frame = self.frame(a, window, cx);
        crate::on_plane(Plane::Canvas, frame).into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_area_does_to_the_menu_what_it_does_on_the_web() {
        // A page without a menu takes the open one away.
        assert_eq!(activation(true, false, false, true), Activation::Close);
        // Another page brings its own.
        assert_eq!(activation(true, true, false, false), Activation::Leave);
        // The area the person is in, and one that is a menu alone, open and fold theirs.
        assert_eq!(activation(true, true, true, false), Activation::Open);
        assert_eq!(activation(true, true, true, true), Activation::Toggle);
        assert_eq!(activation(false, false, false, false), Activation::Open);
        assert_eq!(activation(false, false, false, true), Activation::Toggle);
    }
}
