#[path = "developer_view.rs"]
mod developer_view;
#[path = "response_view.rs"]
mod response_view;

use red_request_native::model::{BodyKind, HttpField, path_parameters};
use reddb_design_system_gpui::{
    Appearance, ButtonStyle, ControlSize, IconName as DsIcon, TextRole,
    app::{ListRow, ListRowSize, ListRowVariant, SidebarPanel, SidebarRailItem, SplitView},
    base::{
        Badge, Button as DsButton, ButtonVariant, EmptyState, EmptyStateSize, Eyebrow, IconButton,
        Input as DsInput, InputGroup, Navbar, SelectEmphasis, TabItem, Tabs, TabsSize, TabsVariant,
        Text, TextInk, WindowControlAction, WindowControls, perform_window_action,
    },
    data::{KeyValueRow, KeyValueTable},
    gpui::{
        component::{
            Disableable as _, Icon, IconName,
            input::InputState,
            menu::{DropdownMenu as _, PopupMenuItem},
        },
        prelude::FluentBuilder as _,
        *,
    },
};
use uuid::Uuid;

/// DS-bundled glyph for creating an item.
const ADD_ICON: &str = "reddb/icons/plus.svg";
/// DS-bundled glyph for deleting a stored item.
const DELETE_ICON: &str = "reddb/icons/trash.svg";

use super::{
    Desktop, Environment, Page, Request, SaveRequest, SendRequest,
    editor::{AuthMode, FieldList, RequestEditor, RequestTab},
};
use crate::tones::{Tones, method_series};

/// The method-tag column: the widest tag, the DS neutral pill around DELETE, measured
/// at Tiny (46 px). The row's own gap separates it from the title.
const METHOD_TAG_WIDTH: f32 = 46.;

pub(crate) const HTTP_METHODS: &[&str] =
    &["GET", "POST", "PUT", "PATCH", "DELETE", "HEAD", "OPTIONS"];

const BODY_TYPES: &[(BodyKind, &str)] = &[
    (BodyKind::None, "None"),
    (BodyKind::Json, "JSON"),
    (BodyKind::Raw, "Raw"),
    (BodyKind::Xml, "XML"),
];

const AUTH_MODES: &[(AuthMode, &str)] = &[
    (AuthMode::None, "No auth"),
    (AuthMode::Bearer, "Bearer token"),
    (AuthMode::Basic, "Basic auth"),
];

/// A DS eyebrow in a layout box, so call sites can pad, size or truncate it.
fn section_label(a: &Appearance, label: impl Into<SharedString>) -> Div {
    div().min_w_0().child(Eyebrow::new(a, label))
}

impl Desktop {
    pub(super) fn tones(&self) -> Tones {
        Tones::new(&self.skin)
    }

    fn titlebar(&self, cx: &mut Context<Self>) -> Navbar {
        let owner = cx.entity().downgrade();
        let account = self
            .command(
                "cloud-tab",
                if self.cloud_connection.is_some() {
                    "Cloud sync"
                } else {
                    "Sign in"
                },
            )
            .on_click(cx.listener(|app, _, _, cx| {
                app.page = Page::Cloud;
                cx.notify();
            }));
        Navbar::new(&self.skin, "title", "Red Request")
            .logo(true)
            .product("Red Request")
            .actions(account)
            .window_controls(WindowControls::new(&self.skin, "window").on_action(
                move |action, window, cx| {
                    // Closing flushes the open request first; the other buttons act directly.
                    if action == WindowControlAction::Close {
                        let flushed = owner
                            .update(cx, |app, cx| app.flush_before_close(cx))
                            .unwrap_or(true);
                        if !flushed {
                            return;
                        }
                    }
                    perform_window_action(action, window);
                },
            ))
    }

    /// A compact command, the DS Soft button at the extra-small control size.
    fn command(&self, id: impl Into<ElementId>, label: impl Into<SharedString>) -> DsButton {
        // Xs with no explicit variant: the DS gives the quiet Soft command (the
        // faint fill and subtle edge at row-xs), as Tauri's compact commands.
        DsButton::new(&self.skin, id, label).size(ControlSize::Xs)
    }

    /// A form field: the DS Input in the body family; code-like fields add `.mono(true)`.
    pub(super) fn product_field(
        &self,
        id: impl Into<ElementId>,
        state: &Entity<InputState>,
        label: &str,
    ) -> DsInput {
        DsInput::new(&self.skin, id, state, label.to_owned())
    }

    fn quiet(&self, text: impl Into<SharedString>) -> Div {
        let t = self.tones();
        self.skin
            .text(TextRole::Caption)
            .text_color(t.muted)
            .child(text.into())
    }

    /// A quiet reading: any element (a NumberTicker) in the caption size and muted ink.
    pub(super) fn reading(&self, content: impl IntoElement) -> Div {
        let t = self.tones();
        self.skin
            .text(TextRole::Caption)
            .text_color(t.muted)
            .child(content)
    }

    /// An explanatory hint: the caption in the DS hint ink, which the plane picks
    /// (ink-subtle on the panes, ink-muted on raised surfaces).
    fn hint(&self, text: impl Into<SharedString>) -> Text {
        Text::new(&self.skin, text)
            .role(TextRole::Caption)
            .ink(TextInk::Hint)
    }

    fn icon_button(
        &self,
        id: impl Into<ElementId>,
        label: &str,
        glyph: Icon,
        selected: bool,
    ) -> IconButton {
        IconButton::new(&self.skin, id, label.to_owned(), glyph)
            .size(ControlSize::Sm)
            .selected(selected)
    }

    fn primary_rail(&self, cx: &mut Context<Self>) -> AnyElement {
        const HOME: usize = 0;
        const REQUESTS: usize = 1;
        const SETTINGS: usize = 2;
        const ACCOUNT: usize = 3;
        const PROJECT: usize = 4;
        let selected = match self.page {
            Page::Home => HOME,
            Page::Requests => REQUESTS,
            Page::Variables => SETTINGS,
            Page::Cloud => ACCOUNT,
        };
        let account = if self.cloud_connection.is_some() {
            "Cloud sync"
        } else {
            "Sign in to RedDB Cloud"
        };
        let owner = cx.entity().downgrade();
        self.rail.render_between(
            &self.skin,
            None,
            vec![
                SidebarRailItem::new(HOME, "Home", Icon::from(IconName::LayoutDashboard)),
                SidebarRailItem::new(REQUESTS, "Requests", Icon::from(DsIcon::Send)),
            ],
            vec![
                SidebarRailItem::new(PROJECT, "Switch project", Icon::from(IconName::FolderOpen))
                    .disabled(self.cloud_task.is_some()),
                SidebarRailItem::new(SETTINGS, "Project settings", Icon::from(IconName::Settings)),
                SidebarRailItem::new(
                    ACCOUNT,
                    account,
                    Icon::default().path("icons/circle-user.svg"),
                ),
            ],
            Some(selected),
            move |id, window, cx| {
                let _ = owner.update(cx, |app, cx| {
                    app.page = match id {
                        HOME => Page::Home,
                        REQUESTS => Page::Requests,
                        SETTINGS => Page::Variables,
                        ACCOUNT => Page::Cloud,
                        _ => return app.choose_project(window, cx),
                    };
                    cx.notify();
                });
            },
            cx,
        )
    }

    /// An HTTP method tag: the DS xs Badge in the method's series colour.
    fn method_badge(&self, id: impl Into<ElementId>, method: &str) -> Badge {
        Badge::new(&self.skin, id, method.to_owned())
            .mono(true)
            .when_some(method_series(method), |badge, series| badge.series(series))
    }

    fn project_name(&self) -> String {
        self.project
            .as_ref()
            .and_then(|path| path.file_name())
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Local workspace".into())
    }

    fn request_sidebar(&self, busy: bool, cx: &mut Context<Self>) -> AnyElement {
        let t = self.tones();
        let a = &self.skin;
        let locked = busy || self.store.is_none();
        // The heading row's trailing actions, beside the project title, as Tauri's.
        let actions = div()
            .flex()
            .items_center()
            .gap(px(t.sp.gap_md))
            .child(
                self.command("import-yaml", "Import…")
                    .tooltip("Import requests from YAML")
                    .disabled(locked)
                    .on_click(cx.listener(|app, _, window, cx| app.import_yaml(window, cx))),
            )
            .child(
                self.command("new-collection", "Collection")
                    .icon(Icon::default().path(ADD_ICON))
                    .tooltip("New collection")
                    .disabled(locked)
                    .on_click(cx.listener(|app, _, window, cx| {
                        app.set_creating_collection(true, window, cx)
                    })),
            );
        let create = self.creating_collection.then(|| {
            // The panel's controls slot carries the insets.
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap(px(t.sp.gap_md))
                .child(
                    div().flex_1().min_w_0().child(
                        self.product_field(
                            "collection-name",
                            &self.collection_name,
                            "Collection name",
                        )
                        .disabled(locked),
                    ),
                )
                .child(
                    self.icon_button(
                        "add-collection",
                        "Add collection",
                        Icon::default().path(ADD_ICON),
                        false,
                    )
                    .tooltip("Add collection (Enter)")
                    .disabled(locked)
                    .on_click(cx.listener(|app, _, window, cx| app.add_collection(window, cx))),
                )
                .child(
                    self.icon_button("cancel-collection", "Cancel", Icon::from(DsIcon::X), false)
                        .tooltip("Cancel")
                        .on_click(cx.listener(|app, _, window, cx| {
                            app.set_creating_collection(false, window, cx)
                        })),
                )
        });
        // The panel body carries the side inset (inset-sm). The list leads with
        // inset-md so the panel heading reads apart from its content; the DS
        // panel puts the first group right under it (reported as a Tiny gap).
        let mut list = div()
            .pt(px(t.sp.inset_md))
            .pb(px(t.sp.gap_lg))
            .flex()
            .flex_col();
        let mut list_is_empty = true;
        for (&collection, name) in &self.workspace.data.collections {
            let collapsed = self.collapsed.contains(&collection);
            let count = self
                .workspace
                .data
                .requests
                .values()
                .filter(|request| request.collection == Some(collection))
                .count();
            let owner = cx.entity().downgrade();
            // Each later group opens with gap-lg above it, so a label sits closer to
            // its own rows than to the group before (reported as a Tiny gap).
            let first_group = list_is_empty;
            list_is_empty = false;
            list = list.child(
                div()
                    .when(!first_group, |group| group.pt(px(t.sp.gap_lg)))
                    .child(
                        ListRow::new(
                            &self.skin,
                            SharedString::from(format!("collection-{collection}")),
                            name.clone(),
                        )
                        .variant(ListRowVariant::Group)
                        // Sm: the default Md group row centres the label between groups.
                        .size(ListRowSize::Sm)
                        .count(count)
                        .expanded(!collapsed)
                        .on_toggle(move |open, _, cx| {
                            let _ = owner.update(cx, |app, cx| {
                                if *open {
                                    app.collapsed.remove(&collection);
                                } else {
                                    app.collapsed.insert(collection);
                                }
                                cx.notify();
                            });
                        })
                        .action(
                            self.icon_button(
                                SharedString::from(format!("new-in-{collection}")),
                                "New request here",
                                Icon::default().path(ADD_ICON),
                                false,
                            )
                            .tooltip("New request here")
                            .disabled(locked)
                            .on_click(cx.listener(
                                move |app, _, window, cx| {
                                    app.collapsed.remove(&collection);
                                    app.add_request(Some(collection), window, cx);
                                },
                            )),
                        ),
                    ),
            );
            if !collapsed {
                for (&id, request) in &self.workspace.data.requests {
                    if request.collection == Some(collection) {
                        list = list.child(self.request_row(id, request, busy, cx));
                    }
                }
            }
        }
        if self.workspace.data.collections.is_empty()
            || self
                .workspace
                .data
                .requests
                .values()
                .any(|request| request.collection.is_none())
        {
            list = list.child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .pl(px(t.sp.inset_md))
                    .pt(px(t.sp.gap_lg))
                    .child(section_label(&self.skin, "Requests"))
                    .child(
                        self.icon_button(
                            "new-request",
                            "New request",
                            Icon::default().path(ADD_ICON),
                            false,
                        )
                        .tooltip("New request")
                        .disabled(locked)
                        .on_click(
                            cx.listener(|app, _, window, cx| app.add_request(None, window, cx)),
                        ),
                    ),
            );
            for (&id, request) in &self.workspace.data.requests {
                if request.collection.is_none() {
                    list = list.child(self.request_row(id, request, busy, cx));
                }
            }
        }
        if self.workspace.data.requests.is_empty() {
            list = list.child(
                EmptyState::new(a, "requests-empty", "No requests yet")
                    .description("Create a request or import a YAML collection.")
                    .size(EmptyStateSize::Small),
            );
        }
        // The DS heading: the project title over the Collections eyebrow, with
        // the commands as its trailing actions.
        let panel = SidebarPanel::new("request-list", self.project_name(), list)
            .eyebrow("Collections")
            .actions(actions);
        match create {
            Some(create) => panel.controls(create),
            None => panel,
        }
        .render(a)
    }

    fn request_row(
        &self,
        id: Uuid,
        request: &Request,
        busy: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let selected = self.current.as_ref().is_some_and(|editor| editor.id == id);
        let live_name = self
            .current
            .as_ref()
            .filter(|editor| editor.id == id)
            .map(|editor| editor.name.read(cx).value())
            .unwrap_or_else(|| request.name.clone().into());
        let method = self
            .current
            .as_ref()
            .filter(|editor| editor.id == id)
            .map_or(request.method.as_str(), |editor| editor.method.as_str());
        ListRow::new(
            &self.skin,
            SharedString::from(format!("request-{id}")),
            live_name,
        )
        .variant(ListRowVariant::Nav)
        .selected(selected)
        .inert(busy)
        .leading_width(px(METHOD_TAG_WIDTH))
        .leading(self.method_badge(SharedString::from(format!("method-{id}")), method))
        .on_click(cx.listener(move |app, _, window, cx| app.select(Some(id), window, cx)))
    }

    /// A one-line row at the DS `row-sm` height, for rows with several columns or a
    /// section header that `ListRow`'s single title cannot carry; callers set `.h()`
    /// for another row role.
    pub(super) fn dense_row(&self, id: impl Into<ElementId>, selected: bool) -> Stateful<Div> {
        let t = self.tones();
        let hover = t.control;
        div()
            .id(id)
            .h(px(t.sp.row_sm))
            .flex_none()
            .flex()
            .items_center()
            .gap(px(t.sp.gap_lg))
            .px(px(t.sp.inset_sm))
            .rounded(self.skin.radius())
            .text_size(t.caption)
            .text_color(t.ink)
            .cursor_pointer()
            .when(selected, |row| row.bg(t.control))
            .hover(move |style| style.bg(hover))
    }

    fn requests_page(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
        busy: bool,
    ) -> impl IntoElement {
        let available = window.viewport_size().width - px(42.);
        let sidebar_max = (available - px(460.)).max(px(172.)).min(px(500.));
        let sidebar_width = self.sidebar_width.clamp(px(172.), sidebar_max);
        let panel_width = (available - sidebar_width - px(2.)).max(px(350.));
        let panel_min = (panel_width * 0.33).min(px(225.));
        let owner = cx.entity().downgrade();
        let response = self.response_panel(cx);
        let request = self.request_panel(window, cx, busy);
        let middle = SplitView::new(
            "request-response",
            "Resize request and response panels",
            Axis::Horizontal,
            panel_width * self.request_fraction,
            panel_min..=(panel_width - panel_min),
            self.request_divider.clone(),
        )
        .render(request, response, move |extent, _, cx| {
            let _ = owner.update(cx, |app, cx| {
                app.request_fraction = f32::from(extent) / f32::from(panel_width);
                cx.notify();
            });
        });
        let owner = cx.entity().downgrade();
        SplitView::new(
            "collections-workspace",
            "Resize collections sidebar",
            Axis::Horizontal,
            sidebar_width,
            px(172.)..=sidebar_max,
            self.sidebar_divider.clone(),
        )
        .render(
            self.request_sidebar(busy, cx),
            middle,
            move |width, _, cx| {
                let _ = owner.update(cx, |app, cx| {
                    app.sidebar_width = width;
                    cx.notify();
                });
            },
        )
    }

    fn choice<T: Clone + PartialEq + 'static>(
        &self,
        id: &'static str,
        label: &str,
        current: T,
        items: &[(T, &'static str)],
        disabled: bool,
        cx: &Context<Self>,
        select: impl Fn(&mut RequestEditor, T) + 'static,
    ) -> impl IntoElement {
        let words = items
            .iter()
            .find(|(value, _)| *value == current)
            .map_or(label, |(_, name)| *name)
            .to_owned();
        let options = items.to_vec();
        let owner = cx.entity().downgrade();
        let request = self.current.as_ref().map(|editor| editor.id);
        let generation = self.workspace_generation;
        let select = std::rc::Rc::new(select);
        self.skin
            .button(id, words, ButtonStyle::Outline, None)
            .disabled(disabled)
            .dropdown_menu(move |menu, _, _| {
                options.iter().fold(menu, |menu, (value, name)| {
                    let choice = value.clone();
                    let select = select.clone();
                    let owner = owner.clone();
                    menu.item(
                        PopupMenuItem::new(*name)
                            .checked(*value == current)
                            .on_click(move |_, _, cx| {
                                let _ = owner.update(cx, |app, cx| {
                                    if app.workspace_is_syncing()
                                        || app.workspace_generation != generation
                                    {
                                        return;
                                    }
                                    if let Some(editor) = app
                                        .current
                                        .as_mut()
                                        .filter(|editor| Some(editor.id) == request)
                                    {
                                        select(editor, choice.clone());
                                        app.schedule_save(cx);
                                    }
                                });
                            }),
                    )
                })
            })
    }

    fn request_panel(&self, window: &Window, cx: &mut Context<Self>, busy: bool) -> Div {
        let t = self.tones();
        let panel = div()
            .size_full()
            .flex()
            .flex_col()
            .overflow_hidden()
            .bg(t.canvas);
        let Some(editor) = &self.current else {
            return panel
                .items_center()
                .justify_center()
                .child(self.quiet("Select a request from the collection"));
        };
        let busy = busy || self.store.is_none();
        let id = editor.id;
        // The DS address bar: method Select, URL Input and Send Button joined at
        // the standard control height, after a quiet protocol label.
        let address = div()
            .h(t.control_height())
            .flex()
            .flex_none()
            .items_center()
            .gap(px(t.sp.gap_md))
            .px(px(t.sp.inset_md))
            .mb(px(t.sp.inset_sm))
            .child(
                self.skin
                    .text(TextRole::Caption)
                    .flex_none()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(t.muted)
                    .child("HTTP"),
            )
            .child(
                div().flex_1().min_w_0().child(
                    InputGroup::new(&self.skin, "request-address", "Request")
                        .mono(true)
                        .addon(
                            self.method_select
                                .render(&self.skin, "http-method", "HTTP method")
                                .emphasis(SelectEmphasis::Strong)
                                .disabled(busy),
                        )
                        .field(
                            DsInput::new(&self.skin, "request-url", &editor.url, "Request URL")
                                .disabled(busy),
                        )
                        .action(
                            DsButton::new(&self.skin, "send", "Send")
                                .variant(ButtonVariant::Primary)
                                .icon(Icon::from(DsIcon::Send))
                                .tooltip("Send request (Ctrl+Enter)")
                                .loading(self.sending == Some(id))
                                .disabled(busy || self.sending.is_some())
                                .on_click(cx.listener(|app, _, window, cx| app.send(window, cx))),
                        ),
                ),
            );

        const REQUEST_TABS: [(RequestTab, &str, &str); 4] = [
            (RequestTab::Params, "params", "Params"),
            (RequestTab::Headers, "headers", "Headers"),
            (RequestTab::Auth, "auth", "Auth"),
            (RequestTab::Body, "body", "Body"),
        ];
        let current = REQUEST_TABS
            .iter()
            .find(|(tab, _, _)| *tab == self.request_tab)
            .map_or("params", |(_, value, _)| *value);
        // List-only DS tabs: the request content below fills the remaining height.
        let tabs = div().flex_none().px(px(t.sp.inset_md)).child(
            Tabs::new(
                &self.skin,
                "request-sections",
                "Request sections",
                REQUEST_TABS
                    .iter()
                    .map(|(_, value, label)| TabItem::new(*value, *label, div())),
            )
            .variant(TabsVariant::Text)
            // Md (Label role, 12 at Tiny): the editor's primary navigation, a step
            // above the section eyebrows below it (reported as a Tiny gap).
            .size(TabsSize::Md)
            .list_only(true)
            .value(current)
            .on_change(cx.listener(|app, value: &SharedString, _, cx| {
                if let Some((tab, _, _)) = REQUEST_TABS
                    .iter()
                    .find(|(_, key, _)| *key == value.as_ref())
                {
                    app.request_tab = *tab;
                    cx.notify();
                }
            })),
        );
        let contents = match self.request_tab {
            RequestTab::Params => {
                let url = editor.url.read(cx).value();
                let mut params = div()
                    .flex()
                    .flex_col()
                    .gap(px(t.sp.gap_md))
                    .child(section_label(&self.skin, "PATH PARAMETERS"));
                if path_parameters(&url).next().is_none() {
                    params =
                        params.child(self.hint("Use :name in the URL to add a path parameter."));
                }
                for name in path_parameters(&url) {
                    if let Some(field) = editor.path.get(name) {
                        params = params.child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(t.sp.gap_lg))
                                .child(
                                    div()
                                        .w(px(112.))
                                        .flex_none()
                                        .text_size(t.caption)
                                        .text_color(t.ink)
                                        .child(format!(":{name}")),
                                )
                                .child(
                                    div().flex_1().min_w_0().child(
                                        self.product_field(
                                            ("path-param", field.value.entity_id()),
                                            &field.value,
                                            name,
                                        )
                                        .mono(true)
                                        .disabled(busy),
                                    ),
                                ),
                        );
                    }
                }
                div()
                    .flex()
                    .flex_col()
                    .gap(px(t.sp.layout_gap_md))
                    .child(params)
                    .child(self.field_table(editor, FieldList::Query, busy, cx))
            }
            RequestTab::Headers => self.field_table(editor, FieldList::Headers, busy, cx),
            RequestTab::Auth => self.auth_panel(editor, busy, cx),
            RequestTab::Body => self.body_panel(editor, window, busy, cx),
        };
        panel
            .child(
                div()
                    .h(t.pane_header())
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(t.sp.gap_lg))
                    .px(px(t.sp.inset_md))
                    .child(
                        div().flex_1().min_w_0().child(
                            // Flush: the title text starts on the column, as Tauri's.
                            self.product_field("request-name", &editor.name, "Request name")
                                .disabled(busy)
                                .flush(true),
                        ),
                    )
                    .child(
                        self.command("project-variables", "Variables")
                            .on_click(cx.listener(|app, _, _, cx| {
                                app.page = Page::Variables;
                                cx.notify();
                            })),
                    )
                    .child(
                        self.icon_button(
                            "remove-request",
                            "Delete request",
                            Icon::default().path(DELETE_ICON),
                            false,
                        )
                        .disabled(busy)
                        .on_click(cx.listener(
                            move |app, _, window, cx| {
                                if app.current.as_ref().is_some_and(|editor| editor.id == id) {
                                    app.confirm_remove_request(window, cx);
                                }
                            },
                        )),
                    ),
            )
            .child(address)
            .child(tabs)
            .child(
                div()
                    .id("request-content")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .p(px(t.sp.inset_md))
                    .child(contents),
            )
    }

    fn field_table(
        &self,
        editor: &RequestEditor,
        group: FieldList,
        busy: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let t = self.tones();
        let (title, label, add_label) = match group {
            FieldList::Query => ("QUERY PARAMETERS", "Query parameters", "Add parameter"),
            FieldList::Headers => ("REQUEST HEADERS", "Request headers", "Add header"),
        };
        let owner = cx.entity().downgrade();
        let (request, generation) = (editor.id, self.workspace_generation);
        let fields = editor.fields(group);
        let mut table = KeyValueTable::new(
            &self.skin,
            match group {
                FieldList::Query => "query-fields",
                FieldList::Headers => "header-fields",
            },
            label,
        )
        .editable(true)
        .disabled(busy)
        .toggleable(true)
        // No Name/Value heading row: the section titles it and empty inputs carry
        // the placeholders (reported as a Tiny gap).
        .header_hidden(true)
        .mono(true)
        .mono_keys(true)
        .add_label(add_label)
        .rows(fields.iter().map(|field| {
            KeyValueRow::new(
                field.id.to_string(),
                field.name.read(cx).value(),
                field.value.read(cx).value(),
            )
            .enabled(field.enabled)
        }))
        .on_rows_change(move |rows, window, cx| {
            let _ = owner.update(cx, |app, cx| {
                app.apply_field_rows(request, generation, group, rows, window, cx)
            });
        });
        for field in fields {
            table = table.inputs(field.id.to_string(), &field.name, &field.value);
        }
        div()
            .flex()
            .flex_col()
            .gap(px(t.sp.gap_lg))
            .child(section_label(&self.skin, title))
            .child(table)
    }

    /// Applies the DS table's next rows to the open editor: kept rows keep their
    /// fields and take the new enabled state, removed rows drop, and a new row gets
    /// blank fields with the name focused.
    fn apply_field_rows(
        &mut self,
        request: Uuid,
        generation: u64,
        group: FieldList,
        rows: &[KeyValueRow],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.workspace_is_syncing() || self.workspace_generation != generation {
            return;
        }
        let Some(editor) = self.current.as_mut().filter(|editor| editor.id == request) else {
            return;
        };
        let mut previous = std::mem::take(editor.fields_mut(group));
        let mut focus = None;
        let next = rows
            .iter()
            .map(|row| {
                match previous
                    .iter()
                    .position(|field| field.id.to_string() == row.id.as_ref())
                {
                    Some(index) => {
                        let mut field = previous.swap_remove(index);
                        field.enabled = row.enabled;
                        field
                    }
                    None => {
                        let field = super::editor::FieldEditor::new(
                            &HttpField {
                                name: row.name.to_string(),
                                value: row.value.to_string(),
                                enabled: row.enabled,
                            },
                            window,
                            cx,
                        );
                        focus = Some(field.name.clone());
                        field
                    }
                }
            })
            .collect();
        *editor.fields_mut(group) = next;
        if let Some(name) = focus {
            name.read(cx).focus_handle(cx).focus(window, cx);
        }
        self.schedule_save(cx);
        cx.notify();
    }

    fn auth_panel(&self, editor: &RequestEditor, busy: bool, cx: &mut Context<Self>) -> Div {
        let t = self.tones();
        div()
            .flex()
            .flex_col()
            .gap(px(t.sp.gap_lg))
            .child(section_label(&self.skin, "AUTHENTICATION"))
            .child(div().self_start().child(self.choice(
                "auth-mode",
                "Authentication type",
                editor.auth_mode,
                AUTH_MODES,
                busy,
                cx,
                |editor, mode| editor.auth_mode = mode,
            )))
            .when(editor.auth_mode == AuthMode::Bearer, |panel| {
                panel.child(
                    self.product_field("bearer-token", &editor.auth_token, "Bearer token")
                        .mono(true)
                        .disabled(busy),
                )
            })
            .when(editor.auth_mode == AuthMode::Basic, |panel| {
                panel
                    .child(
                        self.product_field("auth-username", &editor.auth_username, "Username")
                            .disabled(busy),
                    )
                    .child(
                        self.product_field("auth-password", &editor.auth_password, "Password")
                            .disabled(busy),
                    )
            })
            .when(editor.auth_mode != AuthMode::None, |panel| {
                panel.child(self.hint("Use {{name}} to reference a project variable or secret."))
            })
    }

    fn body_panel(
        &self,
        editor: &RequestEditor,
        window: &Window,
        busy: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let t = self.tones();
        div()
            .flex()
            .flex_col()
            .gap(px(t.sp.gap_lg))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(t.sp.gap_lg))
                    .child(div().child(self.choice(
                        "body-kind",
                        "Body type",
                        editor.body_kind,
                        BODY_TYPES,
                        busy,
                        cx,
                        |editor, mode| editor.body_kind = mode,
                    )))
                    .when(editor.body_kind == BodyKind::Json, |bar| {
                        bar.child(
                            self.command("format-json", "Format JSON")
                                .disabled(busy)
                                .on_click(cx.listener(|app, _, window, cx| {
                                    if let Some(editor) = &app.current {
                                        let value = editor.body.read(cx).value();
                                        match serde_json::from_str::<serde_json::Value>(&value)
                                            .and_then(|value| serde_json::to_string_pretty(&value))
                                        {
                                            Ok(formatted) => editor.body.update(cx, |field, cx| {
                                                field.set_value(formatted, window, cx)
                                            }),
                                            Err(error) => app.report(Err(error.into()), cx),
                                        }
                                    }
                                })),
                        )
                    }),
            )
            .when(editor.body_kind != BodyKind::None, |panel| {
                if busy {
                    panel.child(self.quiet(editor.body.read(cx).value()))
                } else {
                    panel.child(self.skin.code_editor(
                        "request-body",
                        &editor.body,
                        "Request body",
                        (window.viewport_size().height - px(245.)).max(px(200.)),
                        window,
                        cx,
                    ))
                }
            })
    }

    fn request_summary(&self, request: &Request) -> impl IntoElement {
        let t = self.tones();
        let mut headers = div()
            .flex()
            .flex_col()
            .gap(px(t.sp.gap_md))
            .child(section_label(&self.skin, "CONFIGURED HEADERS"));
        for field in request
            .headers
            .iter()
            .filter(|field| field.enabled && !field.name.trim().is_empty())
        {
            headers = headers.child(self.quiet(field.name.clone()));
        }
        div()
            .id("request-summary")
            .size_full()
            .overflow_y_scroll()
            .p(px(t.sp.inset_md))
            .flex()
            .flex_col()
            .gap(px(t.sp.layout_gap_sm))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(t.sp.gap_lg))
                    .flex_wrap()
                    .child(self.method_badge("summary-method", &request.method))
                    .child(self.quiet("Configured request")),
            )
            .child(self.quiet(request.name.clone()))
            .child(headers)
    }

    fn home_page(&self, cx: &mut Context<Self>) -> Div {
        let t = self.tones();
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .p(px(t.sp.layout_gap_lg))
            .bg(t.canvas)
            .child(
                EmptyState::new(&self.skin, "home", self.project_name())
                    .description(format!(
                        "{} requests stored offline in RedDB",
                        self.workspace.data.requests.len()
                    ))
                    .icon(DsIcon::Database)
                    .bordered(false)
                    .action(
                        DsButton::new(&self.skin, "home-open-requests", "Open requests")
                            .variant(ButtonVariant::Primary)
                            .on_click(cx.listener(|app, _, _, cx| {
                                app.page = Page::Requests;
                                cx.notify();
                            })),
                    ),
            )
    }

    fn local_database_error(&self, cx: &mut Context<Self>) -> Div {
        let t = self.tones();
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .p(px(t.sp.layout_gap_lg))
            .child(
                EmptyState::new(
                    &self.skin,
                    "local-database-error",
                    "Local database unavailable",
                )
                .description(self.status.clone())
                .icon(DsIcon::Database)
                .bordered(false)
                .action(
                    DsButton::new(&self.skin, "retry-local-database", "Retry")
                        .variant(ButtonVariant::Primary)
                        .on_click(cx.listener(|app, _, window, cx| {
                            let result = app.switch_project(app.project.clone(), window, cx);
                            app.report(result, cx);
                        })),
                ),
            )
    }

    fn variables_page(&self, cx: &mut Context<Self>, busy: bool) -> Div {
        let t = self.tones();
        let mut entries = div()
            .id("variable-list")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .flex()
            .flex_col();
        for (name, value) in self
            .workspace
            .data
            .variables
            .iter()
            .map(|(name, value)| (name, value.as_str()))
            .chain(
                self.workspace
                    .data
                    .secrets
                    .keys()
                    .map(|name| (name, "••••••••")),
            )
        {
            let name = name.clone();
            entries = entries.child(
                self.dense_row(SharedString::from(format!("variable-{name}")), false)
                    .cursor_default()
                    .child(
                        self.code_text(name.clone())
                            .w(relative(0.3))
                            .flex_none()
                            .truncate(),
                    )
                    .child(self.quiet(value.to_owned()).flex_1().min_w_0().truncate())
                    .child(
                        self.icon_button(
                            SharedString::from(format!("remove-{name}")),
                            &format!("Remove {name}"),
                            Icon::default().path(DELETE_ICON),
                            false,
                        )
                        .tooltip("Remove")
                        .disabled(busy)
                        .on_click(cx.listener(move |app, _, _, cx| app.remove_variable(&name, cx))),
                    ),
            );
        }
        if self.workspace.data.variables.is_empty() && self.workspace.data.secrets.is_empty() {
            entries = entries.child(
                EmptyState::new(&self.skin, "variables-empty", "No variables yet")
                    .description("Saved values appear here; secrets stay encrypted at rest.")
                    .size(EmptyStateSize::Small),
            );
        }
        let settings =
            div()
                .w_full()
                .max_w(px(690.))
                .min_h_0()
                .p(px(t.sp.inset_lg))
                .gap(px(t.sp.layout_gap_md))
                .flex()
                .flex_col()
                .child(
                    self.skin
                        .text(TextRole::Title)
                        .child("Variables and secrets"),
                )
                .child(self.hint("Use {{name}} in a request to reference a variable or secret."))
                .child(
                    self.skin
                        .field("variable-name", &self.variable_name, "Name")
                        .disabled(busy),
                )
                .child(
                    div()
                        .flex()
                        .gap(px(t.sp.gap_lg))
                        .child(
                            div().flex_1().child(
                                self.skin
                                    .field("variable-value", &self.variable_value, "Variable value")
                                    .disabled(busy),
                            ),
                        )
                        .child(
                            DsButton::new(&self.skin, "save-variable", "Save variable")
                                .variant(ButtonVariant::Secondary)
                                .disabled(busy)
                                .on_click(cx.listener(|app, _, window, cx| {
                                    app.put_variable(false, window, cx)
                                })),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .gap(px(t.sp.gap_lg))
                        .child(
                            div().flex_1().child(
                                self.skin
                                    .field("secret-value", &self.secret_value, "Secret value")
                                    .disabled(busy),
                            ),
                        )
                        .child(
                            DsButton::new(&self.skin, "save-secret", "Save secret")
                                .variant(ButtonVariant::Secondary)
                                .disabled(busy)
                                .on_click(cx.listener(|app, _, window, cx| {
                                    app.put_variable(true, window, cx)
                                })),
                        ),
                )
                .child(entries);
        div()
            .size_full()
            .flex()
            .justify_center()
            .pt(px(t.sp.inset_lg))
            .px(px(t.sp.inset_lg))
            .pb(px(t.sp.layout_gap_md))
            .child(settings)
    }

    fn cloud_page(&self, cx: &mut Context<Self>, busy: bool) -> Div {
        let t = self.tones();
        let label = self
            .cloud_connection
            .as_ref()
            .map(|connection| connection.session.environment_label())
            .unwrap_or("RedDB Cloud");
        let mut panel = self
            .skin
            .panel()
            .w_full()
            .max_w(px(480.))
            .max_h_full()
            .p(px(t.sp.layout_gap_lg))
            .gap(px(t.sp.layout_gap_md))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(40.))
                    .rounded_lg()
                    .bg(self.skin.palette().selected.gpui())
                    .child(DsIcon::Database.render(px(20.))),
            )
            .child(
                self.skin
                    .text(TextRole::Title)
                    .child(format!("{label} sync")),
            )
            .child(self.hint("Keep this workspace in sync with a RedDB database you choose."));
        if let Some(connection) = &self.cloud_connection {
            if let Some(target) = &connection.target {
                panel = panel.child(self.skin.text(TextRole::Heading).child(format!("{} / {}", target.organization, target.name)))
                    .child(self.skin.text(TextRole::Caption).child("Use the same passphrase on your other devices. RedDB Cloud stores an encrypted copy of this workspace."))
                    .child(self.product_field("sync-passphrase", &self.passphrase, "Sync passphrase").disabled(busy))
                    .child(div().flex().gap(px(t.sp.gap_lg))
                        .child(DsButton::new(&self.skin, "sync", "Sync now").variant(ButtonVariant::Primary).disabled(busy)
                            .on_click(cx.listener(|app, _, window, cx| app.sync_cloud(window, cx))))
                        .child(DsButton::new(&self.skin, "change-database", "Change database").variant(ButtonVariant::Secondary).disabled(busy)
                            .on_click(cx.listener(|app, _, window, cx| {
                                if let Some(connection) = &mut app.cloud_connection {
                                    connection.target = None;
                                    connection.key = None;
                                }
                                app.passphrase.update(cx, |field, cx| field.set_value("", window, cx));
                                app.cloud_status = "Choose a database for this workspace.".into();
                                cx.notify();
                            }))));
            } else {
                let mut databases = div()
                    .id("sync-databases")
                    .flex()
                    .flex_col()
                    .gap(px(t.sp.gap_lg))
                    .min_h_0()
                    .overflow_y_scroll();
                for database in &connection.databases {
                    let database = database.clone();
                    databases = databases.child(
                        self.dense_row(SharedString::from(format!("db-{}", database.id)), false)
                            .child(
                                DsIcon::Database
                                    .render(px(t.sp.icon_size_md))
                                    .text_color(t.muted),
                            )
                            .child(
                                div().flex_1().min_w_0().truncate().child(format!(
                                    "{} / {}",
                                    database.organization, database.name
                                )),
                            )
                            .when(!busy, |row| {
                                row.on_click(cx.listener(move |app, _, _, cx| {
                                    if let Some(connection) = &mut app.cloud_connection {
                                        connection.target = Some(database.clone());
                                    }
                                    app.cloud_status.clear();
                                    cx.notify();
                                }))
                            }),
                    );
                }
                panel = panel.child(databases);
            }
            panel = panel.child(
                DsButton::new(&self.skin, "sign-out", "Disconnect")
                    .variant(ButtonVariant::Secondary)
                    .disabled(busy)
                    .on_click(cx.listener(|app, _, window, cx| {
                        app.cloud_connection = None;
                        app.passphrase
                            .update(cx, |field, cx| field.set_value("", window, cx));
                        app.cloud_status = "Disconnected".into();
                        cx.notify();
                    })),
            );
        } else {
            panel = panel.child(
                div().flex().child(
                    DsButton::new(&self.skin, "sign-in", "Sign in to RedDB Cloud")
                        .variant(ButtonVariant::Primary)
                        .disabled(busy)
                        .on_click(cx.listener(|app, _, window, cx| {
                            app.launch_login(Environment::Production, window, cx)
                        })),
                ),
            );
            #[cfg(all(debug_assertions, feature = "cloud-staging"))]
            {
                panel = panel.child(
                    div().flex().child(
                        DsButton::new(&self.skin, "sign-in-staging", "Sign in to staging")
                            .variant(ButtonVariant::Secondary)
                            .disabled(busy)
                            .on_click(cx.listener(|app, _, window, cx| {
                                app.launch_login(Environment::Staging, window, cx)
                            })),
                    ),
                );
            }
            if busy {
                panel = panel.child(
                    DsButton::new(&self.skin, "cancel-sign-in", "Cancel sign-in")
                        .variant(ButtonVariant::Secondary)
                        .on_click(cx.listener(|app, _, _, cx| {
                            app.cloud_task = None;
                            app.cloud_status = "Sign-in canceled".into();
                            cx.notify();
                        })),
                );
            }
        }
        if !self.cloud_status.is_empty() {
            panel = panel.child(self.quiet(self.cloud_status.clone()));
        }
        div()
            .size_full()
            .flex()
            .justify_center()
            .items_start()
            .pt(px(t.sp.section_gap))
            .px(px(t.sp.inset_lg))
            .pb(px(t.sp.inset_lg))
            .child(panel)
    }
}

impl Render for Desktop {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.tones();
        self.sync_method_select(window, cx);
        if let Some(mut editor) = self.current.take() {
            editor.refresh_path(window, cx);
            self.current = Some(editor);
        }
        let syncing = self.workspace_is_syncing();
        let content = match self.page {
            Page::Home => self.home_page(cx).into_any_element(),
            Page::Requests if self.store.is_none() => {
                self.local_database_error(cx).into_any_element()
            }
            Page::Requests => self.requests_page(window, cx, syncing).into_any_element(),
            Page::Variables => self
                .variables_page(cx, syncing || self.store.is_none())
                .into_any_element(),
            Page::Cloud => self
                .cloud_page(cx, self.cloud_task.is_some() || self.store.is_none())
                .into_any_element(),
        };
        self.skin
            .canvas()
            .size_full()
            .flex()
            .flex_col()
            .bg(t.canvas)
            .text_color(t.ink)
            .on_action(cx.listener(|app, _: &SendRequest, window, cx| app.send(window, cx)))
            .on_action(cx.listener(|app, _: &SaveRequest, _, cx| {
                let result = app.save_editor(cx);
                app.report(result, cx);
            }))
            .child(self.titlebar(cx))
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .child(self.primary_rail(cx))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w_0()
                            .min_h_0()
                            .child(div().flex_1().min_h_0().child(content))
                            .child(self.developer_panel(window, cx)),
                    ),
            )
    }
}
