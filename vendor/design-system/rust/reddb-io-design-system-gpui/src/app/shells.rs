use super::nav_item::{NavRow, count_badge};
use super::selection_glide::SelectionGlide;
use crate::base::{ControlGroup, Text};
use crate::{Appearance, IconName, TextRole, app::PageHeading, specs::nav_item, specs::page_frame as page_frame_spec};
use gpui_kit::base::LogicalStyledExt as _;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, ElementId, InteractiveElement as _, IntoElement,
    ParentElement, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    Styled as _, TestSupportExt as _, Window, div, px, transparent_black,
};
use std::rc::Rc;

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

/// SidebarNavigation's row size relative to Density, from its Component Spec:
/// `Md` (the default) is a sidebar's row, `Sm` and `Xs` a tool window's denser
/// list, `Lg` a touch-first sidebar and `Xl` a menu that leads its page.
pub use crate::specs::sidebar_navigation::Size as SidebarNavigationSize;

/// The rows of a list of each size, from the NavItem Spec.
fn row_slots(size: SidebarNavigationSize) -> nav_item::Slots {
    nav_item::resolve(nav_item::Props {
        size: match size {
            SidebarNavigationSize::Xs => nav_item::Size::Xs,
            SidebarNavigationSize::Sm => nav_item::Size::Sm,
            SidebarNavigationSize::Md => nav_item::Size::Md,
            SidebarNavigationSize::Lg => nav_item::Size::Lg,
            SidebarNavigationSize::Xl => nav_item::Size::Xl,
        },
    })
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
    size: SidebarNavigationSize,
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
            size: SidebarNavigationSize::Md,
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

    /// The rows' size: `Md` by default, as the web's `size`.
    pub fn size(mut self, size: SidebarNavigationSize) -> Self {
        self.size = size;
        self
    }

    /// Called with a destination's `id` when the person chooses it.
    pub fn on_select(mut self, handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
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

/// The Spec's root: the sunken plane, a column the width of its host. The list is
/// content, so it casts no shadow, and in a SidebarPanel it takes the panel's ground:
/// either would draw it as a box in the panel. The web's variants say the same.
fn navigation_ground(slots: &crate::specs::sidebar_navigation::Slots, a: &Appearance) -> gpui_kit::Div {
    let on_panel = crate::plane::current() == Some(crate::Plane::Navigation);
    slots.root.apply(div(), a).when(on_panel, |root| root.bg(transparent_black()))
}

impl SidebarNavigation {
    /// The web's anatomy: section titles in the eyebrow role, each run of rows a list
    /// with the small gap, a grouped run under a muted start rule.
    fn render_items(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // The host's reduced-motion preference, as it is now.
        let a = &self.appearance.for_app(cx);
        let s = a.spatial();
        let p = a.palette();
        let slots = crate::specs::sidebar_navigation::resolve(crate::specs::sidebar_navigation::Props { size: self.size });
        let rows = row_slots(self.size);
        let index = self.current.as_ref().and_then(|id| self.items.iter().position(|item| &item.id == id));
        debug_assert!(
            self.current.is_none() || index.is_some(),
            "SidebarNavigation: current {:?} matches none of its items",
            self.current
        );
        let glide = SelectionGlide::new(a, &self.id, index, self.items.len(), window, cx);
        let gliding = glide.at;
        let mut root = navigation_ground(&slots, a)
            .id(self.id.clone())
            .test_support()
            .role(Role::Navigation)
            .when_some(self.label.clone(), |root, label| root.aria_label(label))
            .relative()
            .child(glide.root())
            .when_some(gliding, |root, at| {
                root.child(
                    div()
                        .absolute()
                        .left(at.origin.x)
                        .top(at.origin.y)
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
                        slots
                            .heading
                            .apply_text(div(), a)
                            .mb(s.gap_sm())
                            .when(!first, |heading| heading.mt(s.inset_sm()))
                            .child(title.to_uppercase()),
                    );
                }
                list = Some(
                    slots
                        .list
                        .apply(div(), a)
                        .on_children_prepainted(glide.rows(i))
                        .when(item.group.is_some(), |list| list.border_s(px(1.), cx).border_color(p.border_muted().gpui())),
                );
                group = item.group.clone();
                first = false;
            }
            let current = index == Some(i);
            let clickable = on_select.is_some() && !item.disabled;
            let id = ElementId::from((self.id.clone(), item.id.to_string()));
            let row = NavRow {
                label: item.label,
                icon: item.icon,
                content: None,
                trailing: item.badge.map(|badge| count_badge(a, &id, badge)),
                current,
                disabled: item.disabled,
                link: true,
                clickable,
            };
            let mut row = row.render(a, &rows, id, cx);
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
        let slots = page_frame_spec::resolve(page_frame_spec::Props {
            layout: match self.layout {
                PageFrameLayout::Settings => page_frame_spec::Layout::Settings,
                PageFrameLayout::List => page_frame_spec::Layout::List,
                PageFrameLayout::Dashboard => page_frame_spec::Layout::Dashboard,
                PageFrameLayout::Detail => page_frame_spec::Layout::Detail,
            },
        });
        let max_w = match self.layout {
            PageFrameLayout::Settings => Some(px(896.0)),
            PageFrameLayout::List | PageFrameLayout::Detail => Some(px(1152.0)),
            PageFrameLayout::Dashboard => None,
        };

        // The web's header: the Spec's bottom rule and padding under the
        // page's PageHeading, which owns the title row and its actions.
        let mut heading = PageHeading::new(a, self.title.clone()).id("page-frame-heading");
        if let Some(ctx) = self.context {
            heading = heading.context(ctx);
        }
        if let Some(desc) = self.description {
            heading = heading.description(desc);
        }
        if let Some(actions) = self.actions {
            heading = heading.action(
                ControlGroup::new(a, "page-frame-actions", format!("{} actions", self.title))
                    .child(actions),
            );
        }
        let header_row = slots.header.apply(div(), a).w_full().child(heading);

        let body = if let Some(aside) = self.aside {
            slots
                .body
                .apply(div(), a)
                .w_full()
                .flex_row()
                .items_start()
                .child(slots.main.apply(div(), a).flex_1().children(self.children))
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
    use gpui_kit::{Bounds, Context, Pixels, Render, TestAppContext};
    use std::cell::RefCell;

    struct Host {
        appearance: Appearance,
        current: &'static str,
        size: SidebarNavigationSize,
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
                        .current(self.current)
                        .size(self.size),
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
            size: SidebarNavigationSize::Md,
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

    struct Grounds {
        appearance: Appearance,
        panel: Option<super::super::SidebarSurface>,
        bounds: Rc<RefCell<Vec<Bounds<Pixels>>>>,
    }

    impl Render for Grounds {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let a = &self.appearance;
            let bounds = self.bounds.clone();
            let list = div()
                .flex()
                .flex_col()
                .on_children_prepainted(move |children, _, _| *bounds.borrow_mut() = children)
                .child(
                    SidebarNavigation::new(a, "destinations")
                        .items(["Overview", "Requests"].map(|label| SidebarNavigationItem::new(label, label))),
                );
            div().w(px(240.)).h(px(320.)).child(match self.panel {
                Some(surface) => super::super::SidebarPanel::new(a, "panel", "Menu").surface(surface).child(list).into_any_element(),
                None => list.into_any_element(),
            })
        }
    }

    /// The list draws no box inside a SidebarPanel: the panel's ground shows through
    /// it, and it casts no shadow anywhere. On its own it keeps the sunken plane.
    #[gpui_kit::test]
    fn the_list_takes_its_panels_ground(cx: &mut TestAppContext) {
        use super::super::SidebarSurface;
        cx.update(gpui_kit::init);
        for scheme in [Scheme::Light, Scheme::Dark] {
            for panel in [Some(SidebarSurface::Base), Some(SidebarSurface::Sunken), None] {
                let bounds = Rc::new(RefCell::new(Vec::new()));
                let spots = bounds.clone();
                let (_, cx) = cx.add_window_view(move |_, cx| Grounds {
                    appearance: Appearance::initialize(cx, scheme).region(Some(Density::Comfortable)),
                    panel,
                    bounds: spots,
                });
                cx.update(|window, cx| window.draw(cx).clear(cx));
                let (grounds, sunken) = cx.update(|window, cx| {
                    let list = bounds.borrow()[0].scale(window.scale_factor());
                    let grounds: Vec<_> = window
                        .painted_quads()
                        .iter()
                        .filter(|quad| quad.bounds == list)
                        .filter_map(|quad| quad.background.as_solid())
                        .filter(|colour| colour.a > 0.)
                        .collect();
                    (grounds, Appearance::initialize(cx, scheme).palette().sunken.gpui())
                });
                let expected = if panel.is_some() { vec![] } else { vec![sunken] };
                assert_eq!(grounds, expected, "{scheme:?} {panel:?}");
            }
        }
        cx.update(|cx| {
            let a = Appearance::initialize(cx, Scheme::Light);
            let slots = crate::specs::sidebar_navigation::resolve(Default::default());
            assert!(navigation_ground(&slots, &a).style().box_shadow.is_none());
        });
    }

    /// Each size's rows are a control of that size, the small gap apart, as the
    /// NavItem Spec's `root` sets them on the web; an `Xl` list spaces them wider.
    #[gpui_kit::test]
    fn each_size_lays_its_rows_on_its_control_height(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let sizes = [
            SidebarNavigationSize::Xs,
            SidebarNavigationSize::Sm,
            SidebarNavigationSize::Md,
            SidebarNavigationSize::Lg,
            SidebarNavigationSize::Xl,
        ];
        for size in sizes {
            let bounds = Rc::new(RefCell::new(Vec::new()));
            let spots = bounds.clone();
            let (_, cx) = cx.add_window_view(move |_, cx| Host {
                appearance: Appearance::initialize(cx, Scheme::Light).region(Some(Density::Tiny)),
                current: "requests",
                size,
                bounds: spots,
            });
            cx.update(|window, cx| window.draw(cx).clear(cx));
            let s = cx.update(|_, cx| Appearance::initialize(cx, Scheme::Light).region(Some(Density::Tiny)).spatial());
            let control = match size {
                SidebarNavigationSize::Xs => s.control_height_xs(),
                SidebarNavigationSize::Sm => s.control_height_sm(),
                SidebarNavigationSize::Md => s.control_height_md(),
                SidebarNavigationSize::Lg => s.control_height_lg(),
                SidebarNavigationSize::Xl => s.control_height_xl(),
            };
            let gap = if size == SidebarNavigationSize::Xl { s.gap_md() } else { s.gap_sm() };
            assert_eq!(bounds.borrow()[0].size.height, control * 3. + gap * 2., "{size:?}");
        }
    }
}

#[cfg(test)]
mod page_frame_tests {
    use super::*;
    use crate::Scheme;
    use gpui_kit::{
        AppContext as _, Bounds, Context, HeadlessAppContext, Render, WindowBounds, WindowOptions, open_window, platform, point, size, test::TestWindowExt as _,
    };
    use std::sync::Arc;

    struct Page {
        appearance: Appearance,
    }

    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let a = &self.appearance;
            let tag = |id: &'static str| div().id(id).test_support().w(px(40.)).h(px(24.));
            a.canvas().size_full().child(
                PageFrame::new(a, "Project overview")
                    .context(tag("context"))
                    .actions(tag("share"))
                    .child(tag("first")),
            )
        }
    }

    #[test]
    fn the_page_header_draws_only_its_bottom_rule_under_the_heading() {
        let text = platform::current_platform(true).text_system();
        let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
        let (handle, s) = app.update(|cx| {
            let appearance = Appearance::initialize(cx, Scheme::Light);
            let s = appearance.spatial();
            let (handle, _) = open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds {
                        origin: point(px(0.), px(0.)),
                        size: size(px(800.), px(600.)),
                    })),
                    focus: false,
                    show: false,
                    ..Default::default()
                },
                cx,
                |_, cx| cx.new(|_| Page { appearance }),
            )
            .unwrap();
            (handle, s)
        });
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            let find = |id: &'static str| window.find(id).bounds();
            let (context, share, first) = (find("context"), find("share"), find("first"));
            // No top padding or edge: the heading starts at the page's own padding.
            assert_eq!(context.top(), s.inset_lg());
            // The heading's padding and rule, then the header's, then the section gap.
            let below = s.inset_md() + px(1.) + s.inset_md() + px(1.) + s.layout_gap_md();
            assert_eq!(first.top() - share.bottom(), below);
        })
        .unwrap();
    }
}
