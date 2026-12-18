#[path = "developer_view.rs"]
mod developer_view;
#[path = "response_view.rs"]
mod response_view;

use red_request_native::model::{BodyKind, HttpField, path_parameters};
use reddb_design_system_gpui::{
    Appearance, ButtonStyle, ControlSize, TextRole,
    app::{SidebarPanel, SidebarRailItem, SplitView},
    base::{
        Badge, BadgeSize, Button as DsButton, ButtonVariant, EmptyState, EmptyStateSize, Eyebrow,
        IconButton, Navbar, TabItem, Tabs, Text, WindowControlAction, WindowControls,
        perform_window_action,
    },
    gpui::{
        component::{
            Disableable as _, Icon, IconName,
            checkbox::Checkbox,
            input::{Input, InputState},
            menu::{DropdownMenu as _, PopupMenuItem},
        },
        prelude::FluentBuilder as _,
        *,
    },
};
use uuid::Uuid;

/// DS-bundled glyph for removing a row.
const REMOVE_ICON: &str = "reddb/icons/x.svg";
/// DS-bundled glyph for creating an item.
const ADD_ICON: &str = "reddb/icons/plus.svg";
/// DS-bundled glyph for deleting a stored item.
const DELETE_ICON: &str = "reddb/icons/trash.svg";

use super::{
    Desktop, Environment, Page, Request, SaveRequest, SendRequest,
    editor::{AuthMode, FieldList, RequestEditor, RequestTab},
};
use crate::tones::{Tones, method_series};

const HTTP_METHODS: &[(&str, &str)] = &[
    ("GET", "GET"),
    ("POST", "POST"),
    ("PUT", "PUT"),
    ("PATCH", "PATCH"),
    ("DELETE", "DELETE"),
    ("HEAD", "HEAD"),
    ("OPTIONS", "OPTIONS"),
];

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
        let t = self.tones();
        // The product monogram and name, as the Tauri app had; the DS logo slot only
        // offers the full RedDB wordmark, which doubled the brand next to the name.
        Navbar::new(&self.skin, "title", "Red Request")
            .leading(
                div()
                    .flex()
                    .items_center()
                    .gap(px(t.sp.gap_md))
                    .child(
                        img(crate::BRAND_MARK)
                            .size(px(t.sp.icon_size_lg))
                            .flex_none(),
                    )
                    .child(
                        self.skin
                            .text(TextRole::Caption)
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(t.muted)
                            .child("Red Request"),
                    ),
            )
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

    /// A quiet text command, the DS ghost button at the small control size.
    fn command(&self, id: impl Into<ElementId>, label: impl Into<SharedString>) -> DsButton {
        DsButton::new(&self.skin, id, label)
            .variant(ButtonVariant::Ghost)
            .size(ControlSize::Sm)
    }

    fn product_field(
        &self,
        id: impl Into<ElementId>,
        state: &Entity<InputState>,
        label: &str,
    ) -> Input {
        self.skin.field(id, state, label)
    }

    fn quiet(&self, text: impl Into<SharedString>) -> Div {
        let t = self.tones();
        self.skin
            .text(TextRole::Caption)
            .text_color(t.muted)
            .child(text.into())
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
                SidebarRailItem::new(REQUESTS, "Requests", Icon::default().path(crate::SEND_ICON)),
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
            .size(BadgeSize::Xs)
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
        let header = div()
            .h(t.pane_header())
            .flex()
            .flex_none()
            .items_center()
            .gap(px(t.sp.gap_lg))
            .px(px(t.sp.inset_md))
            .child(
                div().min_w_0().flex_1().child(
                    Text::new(a, self.project_name())
                        .role(TextRole::Body)
                        .medium(true),
                ),
            )
            .child(
                self.command("import-yaml", "Import…")
                    .tooltip("Import requests from YAML")
                    .disabled(locked)
                    .on_click(cx.listener(|app, _, window, cx| app.import_yaml(window, cx))),
            );
        let create = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(t.sp.gap_md))
            .px(px(t.sp.inset_md))
            .pb(px(t.sp.inset_sm))
            .child(
                div().flex_1().min_w_0().child(
                    self.product_field("collection-name", &self.collection_name, "Collection name")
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
                .tooltip("Add collection")
                .disabled(locked)
                .on_click(cx.listener(|app, _, window, cx| app.add_collection(window, cx))),
            );
        let mut list = div().p(px(t.sp.gap_lg)).flex().flex_col();
        for (&collection, name) in &self.workspace.data.collections {
            let collapsed = self.collapsed.contains(&collection);
            let count = self
                .workspace
                .data
                .requests
                .values()
                .filter(|request| request.collection == Some(collection))
                .count();
            list = list.child(
                self.dense_row(
                    SharedString::from(format!("collection-{collection}")),
                    false,
                )
                .child(
                    reddb_design_system_gpui::IconName::render(
                        if collapsed {
                            reddb_design_system_gpui::IconName::ChevronRight
                        } else {
                            reddb_design_system_gpui::IconName::ChevronDown
                        },
                        px(t.sp.icon_size_sm),
                    )
                    .text_color(t.muted),
                )
                .child(section_label(&self.skin, name.clone()).flex_1().truncate())
                .child(self.quiet(count.to_string()))
                .child(
                    self.icon_button(
                        SharedString::from(format!("new-in-{collection}")),
                        "New request here",
                        Icon::default().path(ADD_ICON),
                        false,
                    )
                    .tooltip("New request here")
                    .disabled(locked)
                    .on_click(cx.listener(move |app, _, window, cx| {
                        // The row toggles the collection; this action must not.
                        cx.stop_propagation();
                        app.collapsed.remove(&collection);
                        app.add_request(Some(collection), window, cx);
                    })),
                )
                .on_click(cx.listener(move |app, _, _, cx| {
                    if !app.collapsed.remove(&collection) {
                        app.collapsed.insert(collection);
                    }
                    cx.notify();
                })),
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
        SidebarPanel::new("request-list", "Collections", list)
            .header(header)
            .controls(create)
            .render(a)
    }

    fn request_row(
        &self,
        id: Uuid,
        request: &Request,
        busy: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let t = self.tones();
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
        self.dense_row(SharedString::from(format!("request-{id}")), selected)
            .pl(px(t.sp.inset_md + t.sp.gap_lg))
            .child(
                div()
                    .w(px(t.sp.section_gap + t.sp.gap_lg))
                    .flex_none()
                    .flex()
                    .child(self.method_badge(SharedString::from(format!("method-{id}")), method)),
            )
            .child(div().flex_1().min_w_0().truncate().child(live_name))
            .when(!busy, |row| {
                row.on_click(
                    cx.listener(move |app, _, window, cx| app.select(Some(id), window, cx)),
                )
            })
    }

    /// A one-line list row at the density's table row height with caption text.
    ///
    /// The DS `ListRow` pads and stacks two lines at every density (about 40 px at
    /// Tiny), so dense lists compose this from DS tokens until a dense variant ships.
    pub(super) fn dense_row(&self, id: impl Into<ElementId>, selected: bool) -> Stateful<Div> {
        let t = self.tones();
        let hover = t.control;
        div()
            .id(id)
            .h(px(t.sp.table_row))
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
            .bg(t.pane);
        let Some(editor) = &self.current else {
            return panel
                .items_center()
                .justify_center()
                .child(self.quiet("Select a request from the collection"));
        };
        let busy = busy || self.store.is_none();
        let id = editor.id;
        let methods = HTTP_METHODS
            .iter()
            .map(|(method, label)| (method.to_string(), *label))
            .collect::<Vec<_>>();
        // Three standard controls side by side, so the row is exactly one control
        // high and lines up with the send button; no wrapper border adds pixels.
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
            .child(self.choice(
                "http-method",
                "HTTP method",
                editor.method.clone(),
                &methods,
                busy,
                cx,
                |editor, method| editor.method = method,
            ))
            .child(
                div().flex_1().min_w_0().child(
                    self.product_field("request-url", &editor.url, "Request URL")
                        .disabled(busy),
                ),
            )
            .child(
                IconButton::new(
                    &self.skin,
                    "send",
                    "Send request",
                    Icon::default().path(crate::SEND_ICON),
                )
                .variant(ButtonVariant::Primary)
                .tooltip("Send request (Ctrl+Enter)")
                .loading(self.sending == Some(id))
                .disabled(busy || self.sending.is_some())
                .on_click(cx.listener(|app, _, window, cx| app.send(window, cx))),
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
        // List-only DS tabs: the panel below must fill the remaining height.
        let tabs = div().flex_none().px(px(t.sp.inset_md)).child(
            Tabs::new(
                &self.skin,
                "request-sections",
                "Request sections",
                REQUEST_TABS
                    .iter()
                    .map(|(_, value, label)| TabItem::new(*value, *label, div())),
            )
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
                        params.child(self.quiet("Use :name in the URL to add a path parameter."));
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
                            self.product_field("request-name", &editor.name, "Request name")
                                .disabled(busy)
                                .border_0()
                                .bg(t.pane),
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
        let (title, add_id, add_label) = match group {
            FieldList::Query => ("QUERY PARAMETERS", "add-query-param", "+ Add parameter"),
            FieldList::Headers => ("REQUEST HEADERS", "add-header", "+ Add header"),
        };
        // Same geometry as the DS table: a sunken Caption-medium heading and
        // one-line rows of exactly `table_row`, borders included. Heading text is
        // inset like the field text so both columns line up to the pixel.
        let heading = |label: &'static str| {
            div()
                .flex_1()
                .min_w_0()
                .pl(self.skin.control_inset())
                .truncate()
                .child(label)
        };
        let mut table = div()
            .flex()
            .flex_col()
            .overflow_hidden()
            .rounded(self.skin.radius())
            .border_1()
            .border_color(t.border)
            .child(
                div()
                    .h(t.row())
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(t.sp.gap_md))
                    .px(px(t.sp.gap_md))
                    .bg(t.sunken)
                    .text_size(t.caption)
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(t.ink)
                    .child(div().w(t.slot()).flex_none())
                    .child(heading("Name"))
                    .child(heading("Value"))
                    .child(div().w(t.slot()).flex_none()),
            );
        for field in editor.fields(group) {
            let id = field.id;
            table = table.child(
                div()
                    .h(t.row())
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(t.sp.gap_md))
                    .px(px(t.sp.gap_md))
                    .border_t_1()
                    .border_color(t.border)
                    .child(
                        div().w(t.slot()).flex_none().flex().justify_center().child(
                            Checkbox::new(("enable-field", field.name.entity_id()))
                                .checked(field.enabled)
                                .disabled(busy)
                                .on_click(cx.listener(move |app, checked: &bool, _, cx| {
                                    if let Some(row) = app.current.as_mut().and_then(|editor| {
                                        editor.fields_mut(group).iter_mut().find(|row| row.id == id)
                                    }) {
                                        row.enabled = *checked;
                                        app.schedule_save(cx);
                                    }
                                })),
                        ),
                    )
                    .child(
                        div().flex_1().min_w_0().child(
                            self.product_field(
                                ("field-name", field.name.entity_id()),
                                &field.name,
                                "Name",
                            )
                            .disabled(busy)
                            .border_0()
                            .bg(t.pane),
                        ),
                    )
                    .child(
                        div().flex_1().min_w_0().child(
                            self.product_field(
                                ("field-value", field.value.entity_id()),
                                &field.value,
                                "Value",
                            )
                            .disabled(busy)
                            .border_0()
                            .bg(t.pane),
                        ),
                    )
                    .child(
                        self.icon_button(
                            ("remove-field", field.name.entity_id()),
                            "Remove row",
                            Icon::default().path(REMOVE_ICON),
                            false,
                        )
                        .disabled(busy)
                        .on_click(cx.listener(move |app, _, _, cx| {
                            if let Some(editor) = &mut app.current {
                                editor.fields_mut(group).retain(|row| row.id != id);
                                app.schedule_save(cx);
                            }
                        })),
                    ),
            );
        }
        let id = editor.id;
        div()
            .flex()
            .flex_col()
            .gap(px(t.sp.gap_lg))
            .child(section_label(&self.skin, title))
            .child(
                table.child(
                    div()
                        .h(t.row())
                        .flex()
                        .flex_none()
                        .items_center()
                        .px(px(t.sp.gap_md))
                        .border_t_1()
                        .border_color(t.border)
                        .child(self.command(add_id, add_label).disabled(busy).on_click(
                            cx.listener(move |app, _, window, cx| {
                                if let Some(editor) =
                                    app.current.as_mut().filter(|editor| editor.id == id)
                                {
                                    let row = super::editor::FieldEditor::new(
                                        &HttpField {
                                            name: String::new(),
                                            value: String::new(),
                                            enabled: true,
                                        },
                                        window,
                                        cx,
                                    );
                                    row.name.read(cx).focus_handle(cx).focus(window, cx);
                                    editor.fields_mut(group).push(row);
                                    cx.notify();
                                }
                            }),
                        )),
                ),
            )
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
                panel.child(self.quiet("Use {{name}} to reference a project variable or secret."))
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
                    .icon(reddb_design_system_gpui::IconName::Database)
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
                .icon(reddb_design_system_gpui::IconName::Database)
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
                .child(self.quiet("Use {{name}} in a request to reference a variable or secret."))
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
                    .child(reddb_design_system_gpui::IconName::Database.render(px(20.))),
            )
            .child(
                self.skin
                    .text(TextRole::Title)
                    .child(format!("{label} sync")),
            )
            .child(self.quiet("Keep this workspace in sync with a RedDB database you choose."));
        if let Some(connection) = &self.cloud_connection {
            if let Some(target) = &connection.target {
                panel = panel.child(self.skin.text(TextRole::Heading).child(format!("{} / {}", target.organization, target.name)))
                    .child(self.skin.text(TextRole::Caption).child("Use the same passphrase on your other devices. RedDB Cloud stores an encrypted copy of this workspace."))
                    .child(self.skin.field("sync-passphrase", &self.passphrase, "Sync passphrase").disabled(busy))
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
                                reddb_design_system_gpui::IconName::Database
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
