use crate::base::{Badge, Button, ButtonVariant, Card, Text};
use crate::{Appearance, ControlSize, IconName, TextRole, specs::page_frame as page_frame_spec};
use gpui_kit::base::LogicalStyledExt as _;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, Bounds, ClickEvent, ElementId, InteractiveElement as _, IntoElement,
    ParentElement, Pixels, RenderOnce, Role, SharedString, Stateful, StatefulInteractiveElement as _,
    Styled as _, TestSupportExt as _, Window, canvas, div, px, transparent_black,
};
use std::{cell::RefCell, rc::Rc};

/// Full-viewport application shell composing header, optional sidebar, main canvas, and inspector.
#[derive(IntoElement)]
pub struct ApplicationShell {
    appearance: Appearance,
    header: Option<AnyElement>,
    sidebar: Option<AnyElement>,
    inspector: Option<AnyElement>,
    children: crate::Children,
}

impl ApplicationShell {
    pub fn new(appearance: &Appearance) -> Self {
        Self {
            appearance: appearance.clone(),
            header: None,
            sidebar: None,
            inspector: None,
            children: crate::Children::new(),
        }
    }

    pub fn header(mut self, element: impl IntoElement) -> Self {
        self.header = Some(element.into_any_element());
        self
    }

    pub fn sidebar(mut self, element: impl IntoElement) -> Self {
        self.sidebar = Some(element.into_any_element());
        self
    }

    pub fn inspector(mut self, element: impl IntoElement) -> Self {
        self.inspector = Some(element.into_any_element());
        self
    }
}

impl ParentElement for ApplicationShell {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ApplicationShell {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // A hint inside reads this surface's plane.
        let plane = crate::Plane::Canvas;
        crate::on_plane(plane, self.render_on_plane(window, cx))
    }
}

impl ApplicationShell {
    fn render_on_plane(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let p = a.palette();
        let mut body = div().flex_1().min_h_0().w_full().flex().flex_row();
        if let Some(sidebar) = self.sidebar {
            body = body.child(
                div()
                    .flex_none()
                    .border_r_1()
                    .border_color(p.border.gpui())
                    .child(sidebar),
            );
        }
        body = body.child(
            div()
                .flex_1()
                .min_w_0()
                .min_h_0()
                .flex()
                .flex_col()
                .children(self.children),
        );
        if let Some(inspector) = self.inspector {
            body = body.child(
                div()
                    .flex_none()
                    .border_l_1()
                    .border_color(p.border.gpui())
                    .child(inspector),
            );
        }

        let mut root = div().size_full().bg(p.canvas.gpui()).flex().flex_col();
        if let Some(header) = self.header {
            root = root.child(
                div()
                    .flex_none()
                    .border_b_1()
                    .border_color(p.border.gpui())
                    .child(header),
            );
        }
        root.child(body)
    }
}

/// The application frame. An optional header crosses the top; below it sit the rail, the
/// contextual menu, a column with the title row, the main content and a docked bottom panel,
/// and a secondary panel on the far edge. The title row shares its line with the rail's first
/// tile and the menu's title; with a header, the title and the tools join the header's row
/// instead, so the place and its commands always sit on the highest row.
#[derive(IntoElement)]
pub struct SidebarLayout {
    appearance: Appearance,
    sidebar_width: Pixels,
    sidebar_label: SharedString,
    sidebar: Option<AnyElement>,
    menu_footer: Option<AnyElement>,
    header: Option<AnyElement>,
    rail: Option<AnyElement>,
    main: bool,
    page_title: Option<AnyElement>,
    tools: Option<AnyElement>,
    secondary_panel: Option<AnyElement>,
    secondary_panel_label: SharedString,
    secondary_panel_open: bool,
    secondary_panel_width: Pixels,
    bottom_panel: Option<AnyElement>,
    bottom_panel_label: SharedString,
    bottom_panel_open: bool,
    children: crate::Children,
}

impl SidebarLayout {
    pub fn new(appearance: &Appearance) -> Self {
        Self {
            appearance: appearance.clone(),
            sidebar_width: px(240.),
            sidebar_label: "Sidebar".into(),
            sidebar: None,
            menu_footer: None,
            header: None,
            rail: None,
            main: true,
            page_title: None,
            tools: None,
            secondary_panel: None,
            secondary_panel_label: "Secondary panel".into(),
            secondary_panel_open: false,
            secondary_panel_width: px(320.),
            bottom_panel: None,
            bottom_panel_label: "Bottom panel".into(),
            bottom_panel_open: false,
            children: crate::Children::new(),
        }
    }

    pub fn sidebar_width(mut self, width: Pixels) -> Self {
        self.sidebar_width = width;
        self
    }

    /// The contextual menu beside the rail: the open area's links and filters.
    pub fn sidebar(mut self, element: impl IntoElement) -> Self {
        self.sidebar = Some(element.into_any_element());
        self
    }

    /// Permanent commands at the foot of the contextual menu, such as Settings: usually a
    /// `Toolbar::new(..).plain()`. It stays at the foot while the menu above it scrolls, as on the web.
    pub fn menu_footer(mut self, element: impl IntoElement) -> Self {
        self.menu_footer = Some(element.into_any_element());
        self
    }

    /// Accessible name of the contextual menu. Defaults to `Sidebar`.
    pub fn sidebar_label(mut self, label: impl Into<SharedString>) -> Self {
        self.sidebar_label = label.into();
        self
    }

    /// A product-wide row across the top, such as a navbar with a context switcher.
    pub fn header(mut self, element: impl IntoElement) -> Self {
        self.header = Some(element.into_any_element());
        self
    }

    /// The navigation rail at the start edge, usually a rendered [`super::SidebarRail`].
    pub fn rail(mut self, element: impl IntoElement) -> Self {
        self.rail = Some(element.into_any_element());
        self
    }

    /// Whether the content is the window's main landmark (default) or a plain group,
    /// when a surrounding workspace already owns it.
    pub fn main(mut self, main: bool) -> Self {
        self.main = main;
        self
    }

    /// Where the person is, usually a breadcrumb and the page's heading.
    pub fn page_title(mut self, element: impl IntoElement) -> Self {
        self.page_title = Some(element.into_any_element());
        self
    }

    /// Commands at the end of the title row, such as the toggles of the two panels.
    pub fn tools(mut self, element: impl IntoElement) -> Self {
        self.tools = Some(element.into_any_element());
        self
    }

    /// A second surface on the far edge: a record, a schema, documentation.
    pub fn secondary_panel(mut self, element: impl IntoElement) -> Self {
        self.secondary_panel = Some(element.into_any_element());
        self
    }

    /// Accessible name of the secondary panel. Defaults to `Secondary panel`.
    pub fn secondary_panel_label(mut self, label: impl Into<SharedString>) -> Self {
        self.secondary_panel_label = label.into();
        self
    }

    /// Shows the secondary panel. The caller owns the state; defaults to closed.
    pub fn secondary_panel_open(mut self, open: bool) -> Self {
        self.secondary_panel_open = open;
        self
    }

    /// Width of the secondary panel (default 320 px, the web's 18 to 24 rem range).
    pub fn secondary_panel_width(mut self, width: Pixels) -> Self {
        self.secondary_panel_width = width;
        self
    }

    /// A surface docked under the main content, such as a terminal or a log.
    pub fn bottom_panel(mut self, element: impl IntoElement) -> Self {
        self.bottom_panel = Some(element.into_any_element());
        self
    }

    /// Accessible name of the bottom panel. Defaults to `Bottom panel`.
    pub fn bottom_panel_label(mut self, label: impl Into<SharedString>) -> Self {
        self.bottom_panel_label = label.into();
        self
    }

    /// Shows the bottom panel. The caller owns the state; defaults to closed.
    pub fn bottom_panel_open(mut self, open: bool) -> Self {
        self.bottom_panel_open = open;
        self
    }
}

impl ParentElement for SidebarLayout {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for SidebarLayout {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // A hint inside reads this surface's plane.
        let plane = crate::Plane::Canvas;
        crate::on_plane(plane, self.render_on_plane(window, cx))
    }
}

impl SidebarLayout {
    fn render_on_plane(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let p = a.palette();
        let s = a.spatial();
        // The rail's first tile sits inset-sm from the top; every frame row shares that line.
        let line = |row: gpui_kit::Div| {
            row.flex_none()
                .min_h(s.control_height_lg() + s.inset_sm())
                .pt(s.inset_sm())
                .px(s.inset_md())
                .flex()
                .flex_row()
                .items_center()
                .gap(s.gap_md())
        };
        let title = |element: Option<AnyElement>| {
            div()
                .id("sidebar-layout-title")
                .test_support()
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .flex()
                .flex_row()
                .items_center()
                .gap(s.gap_sm())
                .children(element)
        };
        let tools = |element: AnyElement| {
            div()
                .id("sidebar-layout-tools")
                .test_support()
                .role(Role::Toolbar)
                .flex_none()
                .flex()
                .flex_row()
                .items_center()
                .gap(s.gap_sm())
                .child(element)
        };
        // With a header, the place and its commands join the header's row.
        let (bar_title, bar_tools, row_title, row_tools) = if self.header.is_some() {
            (self.page_title, self.tools, None, None)
        } else {
            (None, None, self.page_title, self.tools)
        };
        let mut row = div().flex_1().min_h_0().w_full().flex().flex_row();
        if let Some(rail) = self.rail {
            row = row.child(div().flex_none().h_full().child(rail));
        }
        if let Some(sidebar) = self.sidebar {
            row = row.child(
                div()
                    .id("sidebar-layout-sidebar")
                    .test_support()
                    .role(Role::Complementary)
                    .aria_label(self.sidebar_label.clone())
                    .flex_none()
                    .w(self.sidebar_width)
                    .h_full()
                    .border_r_1()
                    .border_color(p.border.gpui())
                    .bg(p.sunken.gpui())
                    .flex()
                    .flex_col()
                    .child(div().flex_1().min_h_0().min_w_0().child(sidebar))
                    .children(self.menu_footer.map(|footer| {
                        div()
                            .id("sidebar-layout-menu-footer")
                            .test_support()
                            .flex_none()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(s.gap_md())
                            .p(s.inset_sm())
                            .border_t_1()
                            .border_color(p.border.gpui())
                            .child(footer)
                    })),
            );
        }
        let mut column = div().flex_1().min_w_0().h_full().flex().flex_col();
        if row_title.is_some() || row_tools.is_some() {
            column = column.child(
                line(div())
                    .child(title(row_title))
                    .children(row_tools.map(tools)),
            );
        }
        column = column.child(
            div()
                .id("sidebar-layout-main")
                .test_support()
                .role(if self.main { Role::Main } else { Role::Group })
                .flex_1()
                .min_h_0()
                .min_w_0()
                .flex()
                .flex_col()
                .children(self.children),
        );
        if let (Some(panel), true) = (self.bottom_panel, self.bottom_panel_open) {
            // The web's min(38dvh, 22rem).
            let height = (window.viewport_size().height * 0.38).min(px(352.));
            column = column.child(
                div()
                    .id("sidebar-layout-bottom-panel")
                    .test_support()
                    .role(Role::Region)
                    .aria_label(self.bottom_panel_label)
                    .flex_none()
                    .h(height)
                    .min_w_0()
                    .overflow_hidden()
                    .border_t_1()
                    .border_color(p.border.gpui())
                    .bg(p.sunken.gpui())
                    .child(panel),
            );
        }
        row = row.child(column);
        if let (Some(panel), true) = (self.secondary_panel, self.secondary_panel_open) {
            row = row.child(
                div()
                    .id("sidebar-layout-secondary-panel")
                    .test_support()
                    .role(Role::Complementary)
                    .aria_label(self.secondary_panel_label)
                    .flex_none()
                    .w(self.secondary_panel_width)
                    .h_full()
                    .overflow_hidden()
                    .border_l_1()
                    .border_color(p.border.gpui())
                    .bg(p.sunken.gpui())
                    .child(panel),
            );
        }
        let mut root = div().size_full().flex().flex_col();
        if let Some(header) = self.header {
            let mut bar = div()
                .id("sidebar-layout-header")
                .test_support()
                .role(Role::Banner)
                .flex_none()
                .w_full()
                .flex()
                .flex_row()
                .items_center()
                .gap(s.gap_md())
                .border_b_1()
                .border_color(p.border.gpui())
                .child(header);
            if bar_title.is_some() || bar_tools.is_some() {
                bar = bar.child(title(bar_title)).children(bar_tools.map(tools));
            }
            root = root.child(bar);
        }
        root.child(row)
    }
}

/// Single interactive navigation item for sidebars, bars, and drawers.
#[derive(IntoElement)]
pub struct NavItem {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    icon: Option<IconName>,
    badge: Option<SharedString>,
    active: bool,
    on_click: Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>>,
}

impl NavItem {
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            icon: None,
            badge: None,
            active: false,
            on_click: None,
        }
    }

    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn badge(mut self, badge: impl Into<SharedString>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for NavItem {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let clickable = self.on_click.is_some();
        let row = nav_row(&self.appearance, self.id, self.label, self.icon, self.badge, self.active, false, clickable, cx);
        match self.on_click {
            Some(cb) => row.on_click(move |ev, win, cx| cb(ev, win, cx)),
            None => row,
        }
        .test_support()
    }
}

/// A destination row in the web NavItem's anatomy: the shared selection language
/// when current (the selected surface, full-weight foreground ink and a 2px ink
/// bar on the start edge), muted ink and a transparent edge elsewhere, so moving
/// the current destination shifts nothing. Callers finish it with `test_support`.
#[allow(clippy::too_many_arguments)]
fn nav_row(
    a: &Appearance,
    id: ElementId,
    label: SharedString,
    icon: Option<IconName>,
    badge: Option<SharedString>,
    current: bool,
    disabled: bool,
    clickable: bool,
    cx: &App,
) -> Stateful<gpui_kit::Div> {
    let s = a.spatial();
    let p = a.palette();
    // The label role's glyph, as the web NavItem's `--reddb-glyph-size` and gap.
    let glyph = a.label_glyph();
    let mut row = div()
        .id(id.clone())
        .role(Role::Link)
        .aria_label(label.clone())
        .aria_selected(current)
        .w_full()
        .min_h(s.control_height_md())
        .px(s.inset_sm())
        .border_s(px(2.), cx)
        .rounded_e(a.radius(), cx)
        .border_color(if current { p.ink.gpui() } else { transparent_black() })
        .when(current, |row| row.bg(p.selected.gpui()))
        .flex()
        .flex_row()
        .items_center()
        .gap(px(glyph.gap));
    if let Some(icon) = icon {
        let ink = if current { p.ink } else { p.muted };
        row = row.child(icon.render(px(glyph.size)).text_color(ink.gpui()));
    }
    row = row.child(
        div().flex_1().min_w_0().child(
            Text::new(a, label)
                .role(TextRole::Body)
                .medium(current)
                .muted(!current),
        ),
    );
    if let Some(badge) = badge {
        row = row.child(Badge::new(a, (id, "badge"), badge));
    }
    if disabled {
        row.opacity(0.5)
    } else if clickable {
        row.cursor_pointer().when(!current, |row| row.hover(|st| st.bg(p.hover.gpui())))
    } else {
        row
    }
}

/// One destination in a `SidebarNavigation`, as the web's `ApplicationNavigationItem`.
pub struct SidebarNavigationItem {
    id: SharedString,
    label: SharedString,
    icon: Option<IconName>,
    badge: Option<SharedString>,
    group: Option<SharedString>,
    disabled: bool,
}

impl SidebarNavigationItem {
    /// A destination: `id` is its stable identity, matched by `SidebarNavigation::current`.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self { id: id.into(), label: label.into(), icon: None, badge: None, group: None, disabled: false }
    }

    /// A decorative glyph beside the label.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// A trailing count or short marker.
    pub fn badge(mut self, badge: impl Into<SharedString>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    /// The section title shared by consecutive destinations.
    pub fn group(mut self, group: impl Into<SharedString>) -> Self {
        self.group = Some(group.into());
        self
    }

    /// Present but unavailable: drawn at half strength and never chosen.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

type OnNavigate = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// Vertical sidebar navigation. Give it `items` and the `current` destination's id,
/// as the web's `items` and `currentId`; or compose `NavItem`s yourself as children,
/// grouped with `section`.
#[derive(IntoElement)]
pub struct SidebarNavigation {
    appearance: Appearance,
    id: ElementId,
    title: Option<SharedString>,
    label: Option<SharedString>,
    items: Vec<SidebarNavigationItem>,
    current: Option<SharedString>,
    on_select: Option<OnNavigate>,
    children: crate::Children,
}

impl SidebarNavigation {
    /// Append a titled group of links under a single vertical rule.
    pub fn section(mut self, title: impl AsRef<str>, links: impl IntoElement) -> Self {
        let a = &self.appearance;
        let group = div().flex().flex_col().gap(a.small_gap())
            .child(a.text(TextRole::Caption).text_color(a.palette().ink_subtle().gpui()).child(title.as_ref().to_uppercase()))
            .child(div().border_l_1().border_color(a.palette().border.gpui()).pl(a.spatial().inset_sm()).child(links));
        self.children.push(group.into_any_element());
        self
    }

    pub fn new(appearance: &Appearance, id: impl Into<ElementId>) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            title: None,
            label: None,
            items: Vec::new(),
            current: None,
            on_select: None,
            children: crate::Children::new(),
        }
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// The accessible name of the navigation landmark.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The destinations, one row each in the given order, under a section title
    /// wherever consecutive items share a `group`. Each `id` must be unique.
    pub fn items(mut self, items: impl IntoIterator<Item = SidebarNavigationItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// The `id` of the current destination, as the web's `currentId`; it must match
    /// one of `items`. When it changes, the selected surface glides from the row it
    /// left on the motion level's settle spring, as on the web. Calm, reduced motion
    /// and a row it left out of sight swap at once.
    pub fn current(mut self, id: impl Into<SharedString>) -> Self {
        self.current = Some(id.into());
        self
    }

    /// Called with a destination's `id` when the person chooses it.
    pub fn on_select(mut self, handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

/// A row's box as laid out last frame, and the region it was seen through.
type RowBox = Option<(Bounds<Pixels>, Bounds<Pixels>)>;

/// Whether `row` shows through `clip` by more than a pixel each way, as the web's `selectionBoxVisible`.
fn row_seen(row: Bounds<Pixels>, clip: Bounds<Pixels>) -> bool {
    let one = px(1.);
    row.size.width > px(0.)
        && row.size.height > px(0.)
        && row.origin.x + row.size.width > clip.origin.x + one
        && row.origin.x < clip.origin.x + clip.size.width - one
        && row.origin.y + row.size.height > clip.origin.y + one
        && row.origin.y < clip.origin.y + clip.size.height - one
}

/// Records `found`, the boxes of consecutive rows from `first`, with the region they are seen through.
fn record(boxes: &RefCell<Vec<RowBox>>, first: usize, found: Vec<Bounds<Pixels>>, clip: Bounds<Pixels>) {
    let mut boxes = boxes.borrow_mut();
    if boxes.len() < first + found.len() {
        boxes.resize(first + found.len(), None);
    }
    for (offset, row) in found.into_iter().enumerate() {
        boxes[first + offset] = Some((row, clip));
    }
}

impl ParentElement for SidebarNavigation {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for SidebarNavigation {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        if !self.items.is_empty() {
            return self.render_items(window, cx).into_any_element();
        }
        let a = &self.appearance;
        let s = a.spatial();
        let mut root = div()
            .id(self.id)
            .test_support()
            .role(Role::Navigation)
            .w_full()
            .p(s.inset_sm())
            .flex()
            .flex_col()
            .gap(s.gap_sm());
        if let Some(title) = self.title {
            root = root.child(
                div()
                    .px(s.inset_sm())
                    .pb(s.gap_sm())
                    .child(Text::new(a, title).role(TextRole::Caption).muted(true).medium(true)),
            );
        }
        root.children(self.children).into_any_element()
    }
}

impl SidebarNavigation {
    /// The web's anatomy: section titles in the eyebrow role, each run of rows a list
    /// with the small gap, a grouped run under a muted start rule.
    fn render_items(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // The host's reduced-motion preference, as it is now.
        let a = &self.appearance.for_app(cx);
        let s = a.spatial();
        let p = a.palette();
        let index = self.current.as_ref().and_then(|id| self.items.iter().position(|item| &item.id == id));
        debug_assert!(
            self.current.is_none() || index.is_some(),
            "SidebarNavigation: current {:?} matches none of its items",
            self.current
        );
        // Every row's box as laid out last frame, then the root's at the end.
        let total = self.items.len();
        let boxes = window
            .use_keyed_state((self.id.clone(), "row-boxes"), cx, |_, _| Rc::new(RefCell::new(Vec::<RowBox>::new())))
            .read(cx)
            .clone();
        let last = window.use_keyed_state((self.id.clone(), "row-current"), cx, |_, _| RefCell::new(index));
        let left = last.read(cx).replace(index);
        let (to, seen, origin) = {
            let measured = boxes.borrow();
            let row = |i: Option<usize>| i.and_then(|i| measured.get(i).copied().flatten());
            // The row it left glides only while it was in sight.
            let seen = left == index || row(left).is_some_and(|(row, clip)| row_seen(row, clip));
            (row(index).map(|(row, _)| row), seen, row(Some(total)).map(|(root, _)| root.origin))
        };
        let drawn = crate::base::motion::settle_edge_seen(
            self.id.clone(),
            index.unwrap_or(0),
            to,
            seen,
            a,
            window,
            cx,
        );
        // While it moves, a layer beneath every row carries the surface and the edge;
        // the current row's own wait under it, transparent, until it lands.
        let gliding = drawn.zip(origin).filter(|_| drawn != to);
        let mut root = div()
            .id(self.id.clone())
            .test_support()
            .role(Role::Navigation)
            .when_some(self.label.clone(), |root, label| root.aria_label(label))
            .relative()
            .w_full()
            .flex()
            .flex_col()
            .bg(p.sunken.gpui())
            .child({
                let boxes = boxes.clone();
                canvas(
                    move |root, window, _| record(&boxes, total, vec![root], window.content_mask().bounds),
                    |_, (), _, _| {},
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full()
            })
            .when_some(gliding, |root, (at, origin)| {
                root.child(
                    div()
                        .absolute()
                        .left(at.origin.x - origin.x)
                        .top(at.origin.y - origin.y)
                        .w(at.size.width)
                        .h(at.size.height)
                        .bg(p.selected.gpui())
                        .border_s(px(2.), cx)
                        .border_color(p.ink.gpui())
                        .rounded_e(a.radius(), cx),
                )
            });
        let on_select = self.on_select;
        let mut group: Option<SharedString> = None;
        let mut list: Option<gpui_kit::Div> = None;
        let mut first = true;
        for (i, item) in self.items.into_iter().enumerate() {
            if list.is_none() || item.group != group {
                if let Some(done) = list.take() {
                    root = root.child(done);
                }
                if let Some(title) = item.group.as_ref() {
                    root = root.child(
                        a.text(TextRole::Eyebrow)
                            .text_color(p.ink_subtle().gpui())
                            .mb(s.gap_sm())
                            .when(!first, |heading| heading.mt(s.inset_sm()))
                            .child(title.to_uppercase()),
                    );
                }
                let boxes = boxes.clone();
                list = Some(
                    div()
                        .on_children_prepainted(move |rows, window, _| {
                            record(&boxes, i, rows, window.content_mask().bounds)
                        })
                        .flex()
                        .flex_col()
                        .gap(s.gap_sm())
                        .when(item.group.is_some(), |list| list.border_s(px(1.), cx).border_color(p.border_muted().gpui())),
                );
                group = item.group.clone();
                first = false;
            }
            let current = index == Some(i);
            let clickable = on_select.is_some() && !item.disabled;
            let mut row = nav_row(
                a,
                ElementId::from((self.id.clone(), item.id.to_string())),
                item.label,
                item.icon,
                item.badge,
                current,
                item.disabled,
                clickable,
                cx,
            );
            if current && gliding.is_some() {
                row = row.bg(transparent_black()).border_color(transparent_black());
            }
            if let Some(select) = on_select.clone().filter(|_| clickable && !current) {
                let id = item.id;
                row = row.on_click(move |_, window, cx| select(&id, window, cx));
            }
            list = list.map(|list| list.child(row.test_support()));
        }
        root.children(list)
    }
}

/// Three-column desktop layout composing list, detail, and optional inspector columns.
#[derive(IntoElement)]
pub struct MultiColumnLayout {
    appearance: Appearance,
    primary: Option<AnyElement>,
    secondary: Option<AnyElement>,
    tertiary: Option<AnyElement>,
}

impl MultiColumnLayout {
    pub fn new(appearance: &Appearance) -> Self {
        Self {
            appearance: appearance.clone(),
            primary: None,
            secondary: None,
            tertiary: None,
        }
    }

    pub fn primary(mut self, element: impl IntoElement) -> Self {
        self.primary = Some(element.into_any_element());
        self
    }

    pub fn secondary(mut self, element: impl IntoElement) -> Self {
        self.secondary = Some(element.into_any_element());
        self
    }

    pub fn tertiary(mut self, element: impl IntoElement) -> Self {
        self.tertiary = Some(element.into_any_element());
        self
    }
}

impl RenderOnce for MultiColumnLayout {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let border = a.palette().border.gpui();
        let mut row = div().size_full().flex().flex_row();
        if let Some(primary) = self.primary {
            row = row.child(
                div()
                    .w(px(260.))
                    .flex_none()
                    .h_full()
                    .border_r_1()
                    .border_color(border)
                    .child(primary),
            );
        }
        if let Some(secondary) = self.secondary {
            row = row.child(div().flex_1().min_w_0().h_full().child(secondary));
        }
        if let Some(tertiary) = self.tertiary {
            row = row.child(
                div()
                    .w(px(300.))
                    .flex_none()
                    .h_full()
                    .border_l_1()
                    .border_color(border)
                    .child(tertiary),
            );
        }
        row
    }
}

/// Horizontal desktop menubar hosting top-level menu triggers.
#[derive(IntoElement)]
pub struct Menubar {
    appearance: Appearance,
    id: ElementId,
    children: crate::Children,
}

impl Menubar {
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            children: crate::Children::new(),
        }
    }
}

impl ParentElement for Menubar {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Menubar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let s = a.spatial();
        div()
            .id(self.id)
            .test_support()
            .role(Role::MenuBar)
            .w_full()
            .min_h(s.control_height_sm())
            .px(s.inset_sm())
            .py(px(2.))
            .bg(a.palette().raised.gpui())
            .border_b_1()
            .border_color(a.palette().border.gpui())
            .flex()
            .flex_row()
            .items_center()
            .gap(s.gap_sm())
            .children(self.children)
    }
}

/// Compact bottom navigation bar for narrow panes and split views.
#[derive(IntoElement)]
pub struct BottomNavigation {
    appearance: Appearance,
    id: ElementId,
    children: crate::Children,
}

impl BottomNavigation {
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            children: crate::Children::new(),
        }
    }
}

impl ParentElement for BottomNavigation {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for BottomNavigation {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let s = a.spatial();
        div()
            .id(self.id)
            .test_support()
            .role(Role::Navigation)
            .w_full()
            .px(s.inset_md())
            .py(s.inset_sm())
            .bg(a.palette().raised.gpui())
            .border_t_1()
            .border_color(a.palette().border.gpui())
            .flex()
            .flex_row()
            .items_center()
            .justify_around()
            .gap(s.gap_sm())
            .children(self.children)
    }
}

/// Floating quick-action speed dial exposing a primary trigger and expandable secondary actions.
#[derive(IntoElement)]
pub struct SpeedDial {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    open: bool,
    actions: crate::Children,
    on_toggle: Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>>,
}

impl SpeedDial {
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            open: false,
            actions: crate::Children::new(),
            on_toggle: None,
        }
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn action(mut self, element: impl IntoElement) -> Self {
        self.actions.push(element.into_any_element());
        self
    }

    pub fn on_toggle(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_toggle = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for SpeedDial {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let s = a.spatial();
        let mut col = div().flex().flex_col().items_end().gap(s.gap_sm());
        if self.open {
            col = col.children(self.actions);
        }
        let mut trigger = Button::new(a, self.id, self.label).variant(ButtonVariant::Primary);
        if let Some(cb) = self.on_toggle {
            trigger = trigger.on_click(move |ev, win, cx| cb(ev, win, cx));
        }
        col.child(trigger)
    }
}

/// Keyboard shortcut reference sheet rendering categorized key chords.
#[derive(IntoElement)]
pub struct ShortcutHelp {
    appearance: Appearance,
    title: SharedString,
    shortcuts: Vec<(SharedString, SharedString)>,
}

impl ShortcutHelp {
    pub fn new(appearance: &Appearance) -> Self {
        Self {
            appearance: appearance.clone(),
            title: "Keyboard Shortcuts".into(),
            shortcuts: Vec::new(),
        }
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = title.into();
        self
    }

    pub fn shortcut(
        mut self,
        action: impl Into<SharedString>,
        chord: impl Into<SharedString>,
    ) -> Self {
        self.shortcuts.push((action.into(), chord.into()));
        self
    }
}

impl RenderOnce for ShortcutHelp {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let s = a.spatial();
        let mut list = div().w_full().flex().flex_col().gap(s.gap_sm());
        for (action, chord) in self.shortcuts {
            list = list.child(
                div()
                    .w_full()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(s.gap_md())
                    .child(Text::new(a, action).role(TextRole::Body))
                    .child(
                        div()
                            .px(s.inset_sm())
                            .py(px(2.))
                            .rounded(a.radius())
                            .border_1()
                            .border_color(a.palette().border.gpui())
                            .bg(a.palette().sunken.gpui())
                            .child(Text::new(a, chord).role(TextRole::Code)),
                    ),
            );
        }
        Card::new(a)
            .child(Text::new(a, self.title).role(TextRole::Heading).medium(true))
            .child(list)
    }
}

/// Media/timeline playback transport bar (previous, play/pause, next, position readout).
#[derive(IntoElement)]
pub struct PlaybackControls {
    appearance: Appearance,
    id: ElementId,
    playing: bool,
    position: SharedString,
    duration: SharedString,
    on_toggle: Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>>,
}

impl PlaybackControls {
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            playing: false,
            position: "00:00".into(),
            duration: "00:00".into(),
            on_toggle: None,
        }
    }

    pub fn playing(mut self, playing: bool) -> Self {
        self.playing = playing;
        self
    }

    pub fn time(
        mut self,
        position: impl Into<SharedString>,
        duration: impl Into<SharedString>,
    ) -> Self {
        self.position = position.into();
        self.duration = duration.into();
        self
    }

    pub fn on_toggle(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_toggle = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for PlaybackControls {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let s = a.spatial();
        let mut toggle = Button::new(
            a,
            (self.id.clone(), "toggle"),
            if self.playing { "Pause" } else { "Play" },
        )
        .variant(ButtonVariant::Primary)
        .size(ControlSize::Sm);
        if let Some(cb) = self.on_toggle {
            toggle = toggle.on_click(move |ev, win, cx| cb(ev, win, cx));
        }
        div()
            .id(self.id.clone())
            .test_support()
            .role(Role::Toolbar)
            .px(s.inset_sm())
            .py(s.inset_sm())
            .rounded(a.radius())
            .border_1()
            .border_color(a.palette().border.gpui())
            .bg(a.palette().raised.gpui())
            .flex()
            .flex_row()
            .items_center()
            .gap(s.gap_sm())
            .child(
                Button::new(a, (self.id.clone(), "prev"), "Prev")
                    .variant(ButtonVariant::Ghost)
                    .size(ControlSize::Sm),
            )
            .child(toggle)
            .child(
                Button::new(a, (self.id, "next"), "Next")
                    .variant(ButtonVariant::Ghost)
                    .size(ControlSize::Sm),
            )
            .child(
                Text::new(a, format!("{} / {}", self.position, self.duration))
                    .role(TextRole::Code)
                    .muted(true),
            )
    }
}

/// Canonical page archetype governing max-width, vertical rhythm, and optional aside rail.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum PageFrameLayout {
    #[default]
    Settings,
    List,
    Dashboard,
    Detail,
}

/// Canonical application page container matching Svelte & React `PageFrame`.
#[derive(IntoElement)]
pub struct PageFrame {
    appearance: Appearance,
    title: SharedString,
    description: Option<SharedString>,
    layout: PageFrameLayout,
    context: Option<AnyElement>,
    actions: Option<AnyElement>,
    aside: Option<AnyElement>,
    children: crate::Children,
}

impl PageFrame {
    pub fn new(appearance: &Appearance, title: impl Into<SharedString>) -> Self {
        Self {
            appearance: appearance.clone(),
            title: title.into(),
            description: None,
            layout: PageFrameLayout::Settings,
            context: None,
            actions: None,
            aside: None,
            children: crate::Children::new(),
        }
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn layout(mut self, layout: PageFrameLayout) -> Self {
        self.layout = layout;
        self
    }

    pub fn context(mut self, element: impl IntoElement) -> Self {
        self.context = Some(element.into_any_element());
        self
    }

    pub fn actions(mut self, element: impl IntoElement) -> Self {
        self.actions = Some(element.into_any_element());
        self
    }

    pub fn aside(mut self, element: impl IntoElement) -> Self {
        self.aside = Some(element.into_any_element());
        self
    }
}

impl ParentElement for PageFrame {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for PageFrame {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // A hint inside reads this surface's plane.
        let plane = crate::Plane::Canvas;
        crate::on_plane(plane, self.render_on_plane(window, cx))
    }
}

impl PageFrame {
    fn render_on_plane(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let p = a.palette();
        let s = a.spatial();
        let slots = page_frame_spec::resolve(page_frame_spec::Props {
            layout: match self.layout {
                PageFrameLayout::Settings => page_frame_spec::Layout::Settings,
                PageFrameLayout::List => page_frame_spec::Layout::List,
                PageFrameLayout::Dashboard => page_frame_spec::Layout::Dashboard,
                PageFrameLayout::Detail => page_frame_spec::Layout::Detail,
            },
        });
        let section_gap = slots
            .inner
            .resolve_gap(a)
            .unwrap_or_else(|| s.layout_gap_md());
        let max_w = match self.layout {
            PageFrameLayout::Settings => Some(px(896.0)),
            PageFrameLayout::List | PageFrameLayout::Detail => Some(px(1152.0)),
            PageFrameLayout::Dashboard => None,
        };

        let mut heading_col = div().flex_1().min_w_0().flex().flex_col().gap(s.gap_sm());
        if let Some(ctx) = self.context {
            heading_col = heading_col.child(ctx);
        }
        heading_col = heading_col.child(Text::new(a, self.title).role(TextRole::Title));
        if let Some(desc) = self.description {
            heading_col = heading_col.child(Text::new(a, desc).role(TextRole::Body).muted(true));
        }

        let mut header_row = slots
            .header
            .apply(div(), a)
            .w_full()
            .pb(s.inset_md())
            .border_b_1()
            .border_color(p.border.gpui())
            .child(heading_col);
        if let Some(actions) = self.actions {
            header_row = header_row.child(
                div()
                    .flex_none()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(s.gap_sm())
                    .child(actions),
            );
        }

        let body = if let Some(aside) = self.aside {
            div()
                .w_full()
                .min_w_0()
                .flex()
                .flex_row()
                .items_start()
                .gap(section_gap)
                .child(slots.body.apply(div(), a).flex_1().children(self.children))
                .child(slots.aside.apply(div(), a).w(px(320.0)).flex_none().child(aside))
        } else {
            slots.body.apply(div(), a).w_full().children(self.children)
        };

        let mut inner = slots
            .inner
            .apply(div(), a)
            .mx_auto()
            .child(header_row)
            .child(body);
        if let Some(w) = max_w {
            inner = inner.max_w(w);
        }

        slots.root.apply(div(), a).child(inner)
    }
}

#[cfg(test)]
mod sidebar_navigation_tests {
    use super::*;
    use crate::{Density, Scheme};
    use gpui_kit::{Context, Render, TestAppContext, point, size};

    fn bounds(y: f32, height: f32) -> Bounds<Pixels> {
        Bounds { origin: point(px(0.), px(y)), size: size(px(200.), px(height)) }
    }

    /// The row a selection left glides only while it shows through its region,
    /// as the web's `selectionBoxVisible`.
    #[test]
    fn a_row_out_of_its_region_is_not_seen() {
        let region = bounds(0., 400.);
        assert!(row_seen(bounds(100., 32.), region));
        assert!(!row_seen(bounds(-40., 32.), region));
        assert!(!row_seen(bounds(-31.5, 32.), region));
        assert!(!row_seen(bounds(400., 32.), region));
        assert!(!row_seen(bounds(100., 0.), region));
    }

    struct Host {
        appearance: Appearance,
        current: &'static str,
        bounds: Rc<RefCell<Vec<Bounds<Pixels>>>>,
    }

    impl Render for Host {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let bounds = self.bounds.clone();
            div()
                .w(px(240.))
                .flex()
                .flex_col()
                .on_children_prepainted(move |children, _, _| *bounds.borrow_mut() = children)
                .child(
                    SidebarNavigation::new(&self.appearance, "destinations")
                        .label("Workspace")
                        .items(["Overview", "Requests", "Settings"].map(|label| {
                            SidebarNavigationItem::new(label.to_lowercase(), label)
                        }))
                        .current(self.current),
                )
        }
    }

    /// Items draw the web's anatomy: rows one medium control high, the small gap
    /// apart; moving the current destination shifts nothing.
    #[gpui_kit::test]
    fn items_lay_out_as_the_web_and_a_new_current_shifts_nothing(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let bounds = Rc::new(RefCell::new(Vec::new()));
        let spots = bounds.clone();
        let (host, cx) = cx.add_window_view(move |_, cx| Host {
            appearance: Appearance::initialize(cx, Scheme::Dark).region(Some(Density::Comfortable)),
            current: "overview",
            bounds: spots,
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
        let before = bounds.borrow()[0];
        let s = cx.update(|_, cx| Appearance::initialize(cx, Scheme::Dark).region(Some(Density::Comfortable)).spatial());
        assert_eq!(before.size.height, s.control_height_md() * 3. + s.gap_sm() * 2.);
        host.update(cx, |host, cx| {
            host.current = "settings";
            cx.notify();
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(bounds.borrow()[0], before);
    }
}
