use super::{SplitView, WorkspaceTab, WorkspaceTabEvent, WorkspaceTabs, WorkspaceTabsSize};
use crate::{Appearance, ContainerStep, TextRole, TypeRole as _};
use gpui_kit::{
    AnyElement, App, Axis, ElementId, Entity, FocusHandle, InteractiveElement, IntoElement,
    ParentElement, Pixels, Render, Role, SharedString, StatefulInteractiveElement, StyleRefinement,
    Styled, TestSupportExt, Window, div, px,
};
use std::{ops::RangeInclusive, sync::Arc};

/// Embeds a persistent `Entity<V>` view with GPUI Fast's retained sub-view cache
/// (`AnyView::cached`) when `feature = "gpui-fast"` is enabled, providing Blink-style
/// layout/paint containment so unchanged panels skip `render()` during sibling updates.
/// Falls back transparently to a regular view element under default `gpui-pre`.
pub fn cached_view<V: Render + 'static>(view: Entity<V>) -> AnyElement {
    cached_view_with(view, StyleRefinement::default().size_full())
}

/// Same as [`cached_view`], with an explicit [`StyleRefinement`] for the cached container.
pub fn cached_view_with<V: Render + 'static>(
    view: Entity<V>,
    style: StyleRefinement,
) -> AnyElement {
    #[cfg(feature = "gpui-fast")]
    {
        gpui_kit::AnyView::from(view)
            .cached(style)
            .into_any_element()
    }
    #[cfg(not(feature = "gpui-fast"))]
    {
        let _ = style;
        view.into_any_element()
    }
}

/// A workspace shell with optional resource navigation and controlled document tabs.
///
/// Keep one per workspace. The host owns document contents, selection, closing
/// decisions and any persisted layout settings.
///
/// Its regions answer to the workspace's own width, as the web's container
/// queries do: below the `3xl` container step the navigation stacks above the
/// content, full width over a rule; from it, the two sit side by side.
pub struct ApplicationWorkspace {
    id: ElementId,
    label: SharedString,
    landmarks: bool,
    tabs: WorkspaceTabs,
    navigation_focus: FocusHandle,
}

impl ApplicationWorkspace {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        document_label: impl Into<SharedString>,
        cx: &App,
    ) -> Self {
        let id = id.into();
        Self {
            tabs: WorkspaceTabs::new(child_id(&id, "tabs"), document_label),
            id,
            label: label.into(),
            landmarks: true,
            navigation_focus: cx.focus_handle(),
        }
    }

    /// Use named groups inside a host that already owns the landmarks.
    pub fn embedded(mut self) -> Self {
        self.landmarks = false;
        self
    }

    /// The document tabs' size; see [`WorkspaceTabs::size`].
    pub fn tab_size(mut self, size: WorkspaceTabsSize) -> Self {
        self.tabs = self.tabs.size(size);
        self
    }

    /// The document tabs' close target name; see [`WorkspaceTabs::close_label`].
    pub fn close_label(mut self, label: impl Into<SharedString>) -> Self {
        self.tabs = self.tabs.close_label(label);
        self
    }

    /// How a document with unsaved changes is described; see [`WorkspaceTabs::dirty_label`].
    pub fn dirty_label(mut self, label: impl Into<SharedString>) -> Self {
        self.tabs = self.tabs.dirty_label(label);
        self
    }

    /// The word for a running document; see [`WorkspaceTabs::busy_label`].
    pub fn busy_label(mut self, label: impl Into<SharedString>) -> Self {
        self.tabs = self.tabs.busy_label(label);
        self
    }

    pub fn frame<'a>(&'a mut self, appearance: &'a Appearance) -> WorkspaceFrame<'a> {
        WorkspaceFrame {
            workspace: self,
            appearance,
            rail: None,
            navigation: None,
            toolbar: None,
        }
    }

    /// Restores focus after the host accepts a close request.
    pub fn focus_document(&self, id: usize, window: &mut Window, cx: &mut App) {
        self.tabs.focus(id, window, cx);
    }

    pub fn navigation_divider_id(id: impl Into<ElementId>) -> ElementId {
        SplitView::divider_id(child_id(&id.into(), "navigation-split"))
    }
}

type TabHandler = Box<dyn Fn(WorkspaceTabEvent, &mut Window, &mut App)>;
type ResizeHandler = Box<dyn Fn(Pixels, &mut Window, &mut App)>;

/// Document data and content supplied for a single frame.
pub struct WorkspaceDocuments<'a> {
    items: &'a [WorkspaceTab],
    selected: Option<usize>,
    panel: Option<(usize, AnyElement)>,
    empty: AnyElement,
    tab_height: Option<Pixels>,
    on_event: TabHandler,
}

impl<'a> WorkspaceDocuments<'a> {
    pub fn new(
        items: &'a [WorkspaceTab],
        selected: Option<usize>,
        empty: impl IntoElement,
        on_event: impl Fn(WorkspaceTabEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            items,
            selected,
            panel: None,
            empty: empty.into_any_element(),
            tab_height: None,
            on_event: Box::new(on_event),
        }
    }

    pub fn panel(mut self, id: usize, content: impl IntoElement) -> Self {
        self.panel = Some((id, content.into_any_element()));
        self
    }

    pub fn tab_height(mut self, height: Pixels) -> Self {
        self.tab_height = Some(height);
        self
    }
}

struct Navigation {
    label: SharedString,
    content: AnyElement,
    width: Pixels,
    resize: Option<NavigationResize>,
}

struct NavigationResize {
    label: SharedString,
    limits: RangeInclusive<Pixels>,
    on_resize: ResizeHandler,
}

/// Composes the frame's optional slots before rendering documents or custom content.
pub struct WorkspaceFrame<'a> {
    workspace: &'a mut ApplicationWorkspace,
    appearance: &'a Appearance,
    rail: Option<AnyElement>,
    navigation: Option<Navigation>,
    toolbar: Option<AnyElement>,
}

impl WorkspaceFrame<'_> {
    pub fn rail(mut self, rail: impl IntoElement) -> Self {
        self.rail = Some(rail.into_any_element());
        self
    }

    /// Mounts a persistent `Entity` rail wrapped in [`cached_view`] containment.
    pub fn rail_view<V: Render + 'static>(self, view: Entity<V>) -> Self {
        self.rail(cached_view_with(
            view,
            StyleRefinement::default().h_full().flex_none(),
        ))
    }

    pub fn navigation(
        mut self,
        label: impl Into<SharedString>,
        width: Pixels,
        content: impl IntoElement,
    ) -> Self {
        self.navigation = Some(Navigation {
            label: label.into(),
            content: content.into_any_element(),
            width,
            resize: None,
        });
        self
    }

    /// Mounts a persistent `Entity` navigation pane wrapped in [`cached_view`] containment.
    pub fn navigation_view<V: Render + 'static>(
        self,
        label: impl Into<SharedString>,
        width: Pixels,
        view: Entity<V>,
    ) -> Self {
        self.navigation(label, width, cached_view(view))
    }

    /// Installs the navigation region with a SplitView divider. The host
    /// supplies the current width and limits for the available space.
    pub fn resizable_navigation(
        mut self,
        label: impl Into<SharedString>,
        divider_label: impl Into<SharedString>,
        width: Pixels,
        limits: RangeInclusive<Pixels>,
        content: impl IntoElement,
        on_resize: impl Fn(Pixels, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.navigation = Some(Navigation {
            label: label.into(),
            content: content.into_any_element(),
            width,
            resize: Some(NavigationResize {
                label: divider_label.into(),
                limits,
                on_resize: Box::new(on_resize),
            }),
        });
        self
    }

    /// Mounts a resizable persistent `Entity` navigation pane wrapped in [`cached_view`] containment.
    pub fn resizable_navigation_view<V: Render + 'static>(
        self,
        label: impl Into<SharedString>,
        divider_label: impl Into<SharedString>,
        width: Pixels,
        limits: RangeInclusive<Pixels>,
        view: Entity<V>,
        on_resize: impl Fn(Pixels, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.resizable_navigation(
            label,
            divider_label,
            width,
            limits,
            cached_view(view),
            on_resize,
        )
    }

    pub fn toolbar(mut self, toolbar: impl IntoElement) -> Self {
        self.toolbar = Some(toolbar.into_any_element());
        self
    }

    /// Renders the host's active document with the shared tab strip.
    pub fn documents(
        self,
        docs: WorkspaceDocuments<'_>,
        tab_appearance: &Appearance,
        cx: &App,
    ) -> AnyElement {
        let active = docs
            .items
            .iter()
            .find(|item| Some(item.id) == docs.selected && !item.disabled);
        let height = docs
            .tab_height
            // The web's tab row and the rule under it.
            .unwrap_or_else(|| self.workspace.tabs.row_height(tab_appearance) + px(1.))
            .max(px(1.));
        let strip = self.workspace.tabs.render(
            tab_appearance,
            docs.items,
            active.map(|item| item.id),
            height - px(1.),
            docs.on_event,
            cx,
        );
        let slots = crate::specs::workspace_tabs::resolve(Default::default());
        // The Spec's header band: the sunken plane over its edge rule.
        let strip = slots
            .header
            .apply(div(), self.appearance)
            .h(height)
            .w_full()
            .items_center()
            .child(strip)
            .into_any_element();
        let content = match (active, docs.panel) {
            // The Spec's panel, inset on every side; a block, as the web's.
            (Some(item), Some((id, content))) if item.id == id => slots
                .panel
                .apply(div(), self.appearance)
                .block()
                .id(("workspace-document", id))
                .test_support()
                .role(Role::TabPanel)
                .aria_label(item.label.clone())
                .size_full()
                .child(content)
                .into_any_element(),
            // The Spec's empty line: inset, in the body role, muted.
            _ => slots
                .empty
                .apply_text(div(), self.appearance)
                .child(docs.empty)
                .into_any_element(),
        };
        self.finish(Some(strip), content)
    }

    /// Renders caller-owned content without a tab strip.
    pub fn content(self, content: impl IntoElement) -> AnyElement {
        self.finish(None, content.into_any_element())
    }

    /// Renders a persistent `Entity` main content view wrapped in [`cached_view`] containment.
    pub fn content_view<V: Render + 'static>(self, view: Entity<V>) -> AnyElement {
        self.finish(None, cached_view(view))
    }

    fn finish(self, tabs: Option<AnyElement>, content: AnyElement) -> AnyElement {
        // A hint in the workspace reads the page's plane.
        crate::on_plane(crate::Plane::Canvas, self.finish_on_plane(tabs, content)).into_any_element()
    }

    fn finish_on_plane(self, tabs: Option<AnyElement>, content: AnyElement) -> AnyElement {
        let workspace = self.workspace;
        let a = self.appearance;
        let group = |role| {
            if workspace.landmarks {
                role
            } else {
                Role::Group
            }
        };
        let main = div()
            .id("workspace-content")
            .test_support()
            .role(group(Role::Main))
            .aria_label(workspace.label.clone())
            .size_full()
            .min_h_0()
            .min_w_0()
            .flex()
            .flex_col()
            .children(self.toolbar)
            .children(tabs)
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(content),
            );
        let palette = a.palette();
        let split_id = child_id(&workspace.id, "navigation-split");
        let navigation_focus = workspace.navigation_focus.clone();
        let navigation = self.navigation;
        let body = if let Some(navigation) = navigation {
            let side = div()
                .id("workspace-navigation")
                .test_support()
                .role(group(Role::Complementary))
                .aria_label(navigation.label)
                .bg(palette.sunken.gpui())
                .size_full()
                .min_h_0()
                .min_w_0()
                .overflow_hidden()
                .child(navigation.content);
            let rule = palette.border.gpui();
            let layout = move |width: Option<Pixels>, a: &Appearance| {
                let narrow = width.is_some_and(|width| width < a.container(ContainerStep::ThreeXl));
                if narrow {
                    // Stacked, as the web's below `3xl`: the navigation full width
                    // and as tall as it is, over a rule, the content below.
                    div()
                        .size_full()
                        .flex()
                        .flex_col()
                        .child(side.h_auto().flex_none().border_b_1().border_color(rule))
                        .child(div().flex_1().min_h_0().min_w_0().child(main))
                        .into_any_element()
                } else if let Some(resize) = navigation.resize {
                    SplitView::new(
                        split_id,
                        resize.label,
                        Axis::Horizontal,
                        navigation.width,
                        resize.limits,
                        navigation_focus,
                    )
                    .appearance(a)
                    .render(side, main, resize.on_resize)
                    .into_any_element()
                } else {
                    div()
                        .size_full()
                        .flex()
                        .child(
                            side.w(navigation.width.max(px(0.)))
                                .flex_none()
                                .border_r_1()
                                .border_color(rule),
                        )
                        .child(div().flex_1().min_w_0().h_full().child(main))
                        .into_any_element()
                }
            };
            let appearance = a.clone();
            OwnWidth::new("workspace-body", move |width| layout(width, &appearance))
                .into_any_element()
        } else {
            main.into_any_element()
        };
        div()
            .id(workspace.id.clone())
            .test_support()
            .role(group(Role::Region))
            .aria_label(workspace.label.clone())
            .size_full()
            .min_h_0()
            .min_w_0()
            // The web root's `text-foreground` over the page's body text.
            .type_role(a, TextRole::Body)
            .text_color(a.palette().ink.gpui())
            .flex()
            .children(self.rail)
            .child(div().flex_1().min_w_0().h_full().child(body))
            .into_any_element()
    }
}

fn child_id(parent: &ElementId, name: &'static str) -> ElementId {
    ElementId::NamedChild(Arc::new(parent.clone()), name.into())
}

type WidthLayout = Box<dyn FnOnce(Option<Pixels>) -> AnyElement>;

/// Lays out what `layout` builds for the width this element had at its last
/// frame (`None` before the first), the web's container query: the width is
/// kept in the element's state, so a host that rebuilds the workspace every
/// frame keeps it too, and a changed width asks for one more frame.
pub(super) struct OwnWidth {
    id: ElementId,
    layout: Option<WidthLayout>,
}

impl OwnWidth {
    pub(super) fn new(id: impl Into<ElementId>, layout: impl FnOnce(Option<Pixels>) -> AnyElement + 'static) -> Self {
        Self { id: id.into(), layout: Some(Box::new(layout)) }
    }
}

impl gpui_kit::Element for OwnWidth {
    type RequestLayoutState = AnyElement;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        id: Option<&gpui_kit::GlobalElementId>,
        _: Option<&gpui_kit::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (gpui_kit::LayoutId, AnyElement) {
        let width = window.with_element_state(id.unwrap(), |width: Option<Option<Pixels>>, _| {
            let width = width.flatten();
            (width, width)
        });
        let layout = self.layout.take().expect("laid out once per frame");
        let mut element = div().size_full().min_h_0().min_w_0().child(layout(width)).into_any_element();
        (element.request_layout(window, cx), element)
    }

    fn prepaint(
        &mut self,
        id: Option<&gpui_kit::GlobalElementId>,
        _: Option<&gpui_kit::InspectorElementId>,
        bounds: gpui_kit::Bounds<Pixels>,
        element: &mut AnyElement,
        window: &mut Window,
        cx: &mut App,
    ) {
        element.prepaint(window, cx);
        let width = bounds.size.width;
        window.with_element_state(id.unwrap(), |last: Option<Option<Pixels>>, window| {
            if last.flatten() != Some(width) {
                window.refresh();
            }
            ((), Some(width))
        });
    }

    fn paint(
        &mut self,
        _: Option<&gpui_kit::GlobalElementId>,
        _: Option<&gpui_kit::InspectorElementId>,
        _: gpui_kit::Bounds<Pixels>,
        element: &mut AnyElement,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        element.paint(window, cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Scheme;
    use gpui_kit::{Bounds, Context, TestAppContext, canvas, px};
    use std::{cell::Cell, rc::Rc};

    type Spot = Rc<Cell<Option<Bounds<Pixels>>>>;

    /// A workspace `width` wide whose navigation and page report where they landed.
    struct Host {
        appearance: Appearance,
        workspace: ApplicationWorkspace,
        width: Pixels,
        navigation: Spot,
        page: Spot,
    }

    fn spot(at: &Spot) -> impl IntoElement {
        let at = at.clone();
        canvas(move |bounds, _, _| at.set(Some(bounds)), |_, _, _, _| {}).w_full().h(px(20.))
    }

    impl Render for Host {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let (navigation, page) = (spot(&self.navigation), spot(&self.page));
            div().w(self.width).h(px(400.)).child(
                self.workspace
                    .frame(&self.appearance)
                    .navigation("Navigation", px(200.), navigation)
                    .content(page),
            )
        }
    }

    /// Below the `3xl` container step the navigation stacks over the page, full
    /// width, as the web's; from it, the two sit side by side.
    #[gpui_kit::test]
    fn the_navigation_stacks_below_the_3xl_container(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        for (width, stacked) in [(600., true), (1200., false)] {
            let (navigation, page) = (Spot::default(), Spot::default());
            let (spots, cx) = (
                (navigation.clone(), page.clone()),
                cx.add_window_view(move |_, cx| Host {
                    appearance: Appearance::initialize(cx, Scheme::Light),
                    workspace: ApplicationWorkspace::new("workspace", "Workspace", "Documents", cx),
                    width: px(width),
                    navigation,
                    page,
                })
                .1,
            );
            // The first frame measures the workspace; the second lays it out.
            for _ in 0..2 {
                cx.update(|window, cx| window.draw(cx).clear(cx));
            }
            let (navigation, page) = (spots.0.get().unwrap(), spots.1.get().unwrap());
            if stacked {
                assert_eq!(navigation.size.width, px(width));
                assert!(page.top() >= navigation.bottom(), "{navigation:?} over {page:?}");
            } else {
                assert!(navigation.size.width < px(200.));
                assert!(page.left() >= px(200.) && page.top() == navigation.top(), "{navigation:?} beside {page:?}");
            }
        }
    }
}
