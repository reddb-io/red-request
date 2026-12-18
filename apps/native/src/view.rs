#[path = "developer_view.rs"]
mod developer_view;
#[path = "response_view.rs"]
mod response_view;

use red_request_native::model::{BodyKind, HttpField, path_parameters};
use reddb_design_system_gpui::{
    ButtonStyle, TextRole,
    app::SplitView,
    gpui::{
        component::{
            Disableable as _, Icon, IconName, Sizable as _, TitleBar,
            button::{Button, ButtonVariants as _},
            checkbox::Checkbox,
            input::{Input, InputState},
            menu::{DropdownMenu as _, PopupMenuItem},
        },
        prelude::FluentBuilder as _,
        *,
    },
};
use uuid::Uuid;

use super::{
    Desktop, Environment, Page, Request, SaveRequest, SendRequest,
    editor::{AuthMode, FieldList, RequestEditor, RequestTab},
};

const CANVAS: u32 = 0x0b0b0d;
const PANE: u32 = 0x141417;
const CONTROL: u32 = 0x1c1c21;
const BORDER: u32 = 0x26262d;
const INK: u32 = 0xe4e4e7;
const MUTED: u32 = 0xa1a1aa;
const FAINT: u32 = 0x71717a;
const BRAND: u32 = 0xff2056;
const POSITIVE: u32 = 0x34d399;
const SEND_ICON: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M22 2L11 13"/><path d="M22 2L15 22L11 13L2 9L22 2Z"/></svg>"#;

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

fn method_color(method: &str) -> Rgba {
    rgb(match method {
        "GET" => POSITIVE,
        "POST" => 0xfbbf24,
        "PUT" | "PATCH" => 0x60a5fa,
        "DELETE" => 0xf87171,
        _ => MUTED,
    })
}

fn section_label(label: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(10.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(FAINT))
        .child(label.into())
}

impl Desktop {
    fn titlebar(&self, cx: &mut Context<Self>) -> TitleBar {
        TitleBar::new()
            .h(px(29.))
            .bg(rgb(CANVAS))
            .border_color(rgb(BORDER))
            .on_close_window(cx.listener(|app, _, window, cx| {
                if app.flush_before_close(cx) {
                    window.remove_window();
                }
            }))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .text_size(px(11.))
                    .text_color(rgb(MUTED))
                    .child(
                        div()
                            .size(px(17.))
                            .rounded_sm()
                            .flex()
                            .items_center()
                            .justify_center()
                            .bg(rgb(BRAND))
                            .text_color(rgb(CANVAS))
                            .font_weight(FontWeight::BOLD)
                            .child("R"),
                    )
                    .child("Red Request"),
            )
            .child(
                self.command(
                    "cloud-tab",
                    if self.cloud_connection.is_some() {
                        "Cloud sync"
                    } else {
                        "Sign in"
                    },
                )
                .mr_2()
                .on_click(cx.listener(|app, _, _, cx| {
                    app.page = Page::Cloud;
                    cx.notify();
                })),
            )
    }

    fn command(&self, id: impl Into<ElementId>, label: impl Into<SharedString>) -> Button {
        let label = label.into();
        Button::new(id)
            .ghost()
            .h(px(23.))
            .px_2()
            .rounded_sm()
            .accessibility_label(label.clone())
            .child(div().text_size(px(11.)).text_color(rgb(INK)).child(label))
    }

    fn product_field(
        &self,
        id: impl Into<ElementId>,
        state: &Entity<InputState>,
        label: &str,
    ) -> Input {
        self.skin
            .field(id, state, label)
            .bg(rgb(CONTROL))
            .border_color(rgb(BORDER))
            .text_color(rgb(INK))
            .text_size(px(12.))
    }

    fn quiet(&self, text: impl Into<SharedString>) -> Div {
        div()
            .text_size(px(11.))
            .text_color(rgb(MUTED))
            .child(text.into())
    }

    fn icon_button(
        &self,
        id: impl Into<ElementId>,
        label: &str,
        glyph: Icon,
        selected: bool,
    ) -> Button {
        Button::new(id)
            .ghost()
            .size(px(30.))
            .rounded_md()
            .accessibility_label(label.to_owned())
            .tooltip(label.to_owned())
            .when(selected, |button| button.bg(rgb(CONTROL)))
            .child(glyph.with_size(px(16.)).text_color(if selected {
                rgb(BRAND)
            } else {
                rgb(MUTED)
            }))
    }

    fn primary_rail(&self, cx: &mut Context<Self>) -> Div {
        let mut rail = div()
            .w(px(42.))
            .h_full()
            .flex_none()
            .flex()
            .flex_col()
            .items_center()
            .gap_1()
            .py_2()
            .bg(rgb(CANVAS))
            .border_r_1()
            .border_color(rgb(BORDER));
        for (page, id, label, icon) in [
            (
                Page::Home,
                "home-tab",
                "Home",
                Icon::from(IconName::LayoutDashboard),
            ),
            (
                Page::Requests,
                "requests-tab",
                "Requests",
                Icon::default().data(SEND_ICON),
            ),
            (
                Page::Variables,
                "variables-tab",
                "Project settings",
                Icon::from(IconName::Settings),
            ),
        ] {
            rail = rail.child(
                self.icon_button(id, label, icon, self.page == page)
                    .on_click(cx.listener(move |app, _, _, cx| {
                        app.page = page;
                        cx.notify();
                    })),
            );
        }
        rail.child(div().flex_1()).child(
            self.icon_button(
                "switch-project",
                "Switch project",
                Icon::from(IconName::FolderOpen),
                false,
            )
            .disabled(self.cloud_task.is_some())
            .on_click(cx.listener(|app, _, window, cx| app.choose_project(window, cx))),
        )
    }

    fn project_name(&self) -> String {
        self.project
            .as_ref()
            .and_then(|path| path.file_name())
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Local workspace".into())
    }

    fn request_sidebar(&self, busy: bool, cx: &mut Context<Self>) -> Div {
        let locked = busy || self.store.is_none();
        let header = div()
            .flex()
            .flex_none()
            .items_start()
            .gap_2()
            .px_3()
            .py_2()
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .child(
                        div()
                            .text_size(px(12.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .truncate()
                            .child(self.project_name()),
                    )
                    .child(section_label("COLLECTIONS")),
            )
            .child(
                self.command("import-yaml", "Import…")
                    .disabled(locked)
                    .on_click(cx.listener(|app, _, window, cx| app.import_yaml(window, cx))),
            );
        let create = div()
            .flex()
            .flex_none()
            .items_center()
            .gap_1()
            .px_3()
            .pb_2()
            .child(
                div().flex_1().min_w_0().child(
                    self.product_field("collection-name", &self.collection_name, "Collection name")
                        .disabled(locked),
                ),
            )
            .child(
                self.command("add-collection", "+ Collection")
                    .disabled(locked)
                    .on_click(cx.listener(|app, _, window, cx| app.add_collection(window, cx))),
            );
        let mut list = div()
            .id("request-list")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .p_2()
            .flex()
            .flex_col()
            .gap_1();
        for (&collection, name) in &self.workspace.data.collections {
            let collapsed = self.collapsed.contains(&collection);
            let caption = SharedString::from(name.to_uppercase());
            let expand_label = if collapsed {
                format!("Expand {name}")
            } else {
                format!("Collapse {name}")
            };
            let chevron = if collapsed {
                IconName::ChevronRight
            } else {
                IconName::ChevronDown
            };
            list = list.child(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .pl_1()
                    .child(
                        div().flex_1().min_w_0().child(
                            Button::new(SharedString::from(format!("collection-{collection}")))
                                .ghost()
                                .h(px(23.))
                                .w_full()
                                .accessibility_label(expand_label)
                                .child(
                                    div()
                                        .flex()
                                        .w_full()
                                        .items_center()
                                        .gap_2()
                                        .text_color(rgb(MUTED))
                                        .child(Icon::from(chevron).with_size(px(11.)))
                                        .child(section_label(caption).truncate()),
                                )
                                .on_click(cx.listener(move |app, _, _, cx| {
                                    if !app.collapsed.remove(&collection) {
                                        app.collapsed.insert(collection);
                                    }
                                    cx.notify();
                                })),
                        ),
                    )
                    .child(
                        self.command(SharedString::from(format!("new-in-{collection}")), "+")
                            .tooltip("New request here")
                            .disabled(locked)
                            .on_click(cx.listener(move |app, _, window, cx| {
                                app.collapsed.remove(&collection);
                                app.add_request(Some(collection), window, cx);
                            })),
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
                    .px_1()
                    .child(section_label("REQUESTS"))
                    .child(
                        self.command("new-request", "+")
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
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(PANE))
            .child(header)
            .child(create)
            .child(list)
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
        Button::new(SharedString::from(format!("request-{id}")))
            .ghost()
            .h(px(25.))
            .w_full()
            .accessibility_label(live_name.clone())
            .disabled(busy)
            .when(selected, |button| button.bg(rgb(CONTROL)))
            .child(
                div()
                    .flex()
                    .w_full()
                    .items_center()
                    .gap_2()
                    .text_size(px(11.))
                    .text_color(rgb(INK))
                    .child(
                        div()
                            .w(px(43.))
                            .flex_none()
                            .font_family(self.skin.mono_family())
                            .text_size(px(10.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(method_color(method))
                            .child(method.to_owned()),
                    )
                    .child(div().truncate().child(live_name)),
            )
            .on_click(cx.listener(move |app, _, window, cx| app.select(Some(id), window, cx)))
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
        color: Rgba,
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
        Button::new(id)
            .ghost()
            .h(px(25.))
            .px_2()
            .accessibility_label(label.to_owned())
            .disabled(disabled)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .text_color(color)
                    .child(
                        div()
                            .text_size(px(12.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(words),
                    )
                    .child(Icon::from(IconName::ChevronDown).with_size(px(11.))),
            )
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

    fn tab(&self, id: &'static str, label: &'static str, active: bool) -> Button {
        self.command(id, label)
            .h(px(29.))
            .rounded_none()
            .when(active, |button| {
                button
                    .bg(rgb(CONTROL))
                    .border_b_1()
                    .border_color(rgb(BRAND))
            })
    }

    fn request_panel(&self, window: &Window, cx: &mut Context<Self>, busy: bool) -> Div {
        let panel = div()
            .size_full()
            .flex()
            .flex_col()
            .overflow_hidden()
            .bg(rgb(PANE));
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
        let address = div()
            .flex()
            .items_center()
            .gap_2()
            .px_3()
            .pb_2()
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_w_0()
                    .items_center()
                    .rounded_md()
                    .border_1()
                    .border_color(rgb(BORDER))
                    .bg(rgb(CONTROL))
                    .child(
                        div()
                            .flex_none()
                            .px_2()
                            .text_size(px(10.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(MUTED))
                            .child("HTTP"),
                    )
                    .child(
                        div()
                            .flex_none()
                            .border_l_1()
                            .border_r_1()
                            .border_color(rgb(BORDER))
                            .child(self.choice(
                                "http-method",
                                "HTTP method",
                                editor.method.clone(),
                                &methods,
                                method_color(&editor.method),
                                busy,
                                cx,
                                |editor, method| editor.method = method,
                            )),
                    )
                    .child(
                        div().flex_1().min_w_0().child(
                            self.product_field("request-url", &editor.url, "Request URL")
                                .disabled(busy)
                                .border_0()
                                .bg(rgb(CONTROL)),
                        ),
                    ),
            )
            .child(
                Button::new("send")
                    .primary()
                    .bg(rgb(BRAND))
                    .size(px(29.))
                    .rounded_md()
                    .accessibility_label("Send request")
                    .tooltip("Send request")
                    .disabled(busy || self.sending.is_some())
                    .child(
                        Icon::default()
                            .data(SEND_ICON)
                            .with_size(px(15.))
                            .text_color(rgb(CANVAS)),
                    )
                    .on_click(cx.listener(|app, _, window, cx| app.send(window, cx))),
            );

        let mut tabs = div()
            .flex()
            .flex_none()
            .items_center()
            .px_3()
            .border_b_1()
            .border_color(rgb(BORDER));
        for (tab, key, label) in [
            (RequestTab::Params, "params", "Params"),
            (RequestTab::Headers, "headers", "Headers"),
            (RequestTab::Auth, "auth", "Auth"),
            (RequestTab::Body, "body", "Body"),
        ] {
            tabs = tabs.child(
                self.tab(key, label, self.request_tab == tab)
                    .on_click(cx.listener(move |app, _, _, cx| {
                        app.request_tab = tab;
                        cx.notify();
                    })),
            );
        }
        let contents = match self.request_tab {
            RequestTab::Params => {
                let url = editor.url.read(cx).value();
                let mut params = div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(section_label("PATH PARAMETERS"));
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
                                .gap_2()
                                .child(
                                    div()
                                        .w(px(112.))
                                        .flex_none()
                                        .text_size(px(11.))
                                        .text_color(rgb(INK))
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
                    .gap_4()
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
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap_2()
                    .px_3()
                    .py_2()
                    .child(
                        div().flex_1().min_w_0().child(
                            self.product_field("request-name", &editor.name, "Request name")
                                .disabled(busy)
                                .border_0()
                                .bg(rgb(PANE)),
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
                            IconName::Close.into(),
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
                    .p_3()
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
        let (title, add_id, add_label) = match group {
            FieldList::Query => ("QUERY PARAMETERS", "add-query-param", "+ Add parameter"),
            FieldList::Headers => ("REQUEST HEADERS", "add-header", "+ Add header"),
        };
        let mut table = div()
            .flex()
            .flex_col()
            .rounded_md()
            .border_1()
            .border_color(rgb(BORDER))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .h(px(23.))
                    .px_1()
                    .bg(rgb(CONTROL))
                    .child(div().w(px(24.)).flex_none())
                    .child(section_label("NAME").flex_1())
                    .child(section_label("VALUE").flex_1())
                    .child(div().w(px(24.)).flex_none()),
            );
        for field in editor.fields(group) {
            let id = field.id;
            table = table.child(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .px_1()
                    .py_px()
                    .border_t_1()
                    .border_color(rgb(BORDER))
                    .child(
                        div().w(px(24.)).flex_none().flex().justify_center().child(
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
                            .bg(rgb(PANE)),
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
                            .bg(rgb(PANE)),
                        ),
                    )
                    .child(
                        self.icon_button(
                            ("remove-field", field.name.entity_id()),
                            "Remove row",
                            IconName::Close.into(),
                            false,
                        )
                        .size(px(24.))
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
            .gap_2()
            .child(section_label(title))
            .child(
                table.child(
                    self.command(add_id, add_label)
                        .disabled(busy)
                        .self_start()
                        .on_click(cx.listener(move |app, _, window, cx| {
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
                        })),
                ),
            )
    }

    fn auth_panel(&self, editor: &RequestEditor, busy: bool, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(section_label("AUTHENTICATION"))
            .child(
                div()
                    .self_start()
                    .rounded_md()
                    .bg(rgb(CONTROL))
                    .border_1()
                    .border_color(rgb(BORDER))
                    .child(self.choice(
                        "auth-mode",
                        "Authentication type",
                        editor.auth_mode,
                        AUTH_MODES,
                        rgb(INK),
                        busy,
                        cx,
                        |editor, mode| editor.auth_mode = mode,
                    )),
            )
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
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(
                        div()
                            .rounded_md()
                            .bg(rgb(CONTROL))
                            .border_1()
                            .border_color(rgb(BORDER))
                            .child(self.choice(
                                "body-kind",
                                "Body type",
                                editor.body_kind,
                                BODY_TYPES,
                                rgb(INK),
                                busy,
                                cx,
                                |editor, mode| editor.body_kind = mode,
                            )),
                    )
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
        let mut headers = div()
            .flex()
            .flex_col()
            .gap_1()
            .child(section_label("CONFIGURED HEADERS"));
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
            .p_3()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .flex_wrap()
                    .child(
                        div()
                            .text_size(px(11.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(method_color(&request.method))
                            .child(request.method.clone()),
                    )
                    .child(self.quiet("Configured request")),
            )
            .child(self.quiet(request.name.clone()))
            .child(headers)
    }

    fn home_page(&self, cx: &mut Context<Self>) -> Div {
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_start()
            .gap_3()
            .p_6()
            .bg(rgb(CANVAS))
            .child(
                div()
                    .text_size(px(20.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(self.project_name()),
            )
            .child(
                self.command("home-open-requests", "Open requests")
                    .bg(rgb(CONTROL))
                    .on_click(cx.listener(|app, _, _, cx| {
                        app.page = Page::Requests;
                        cx.notify();
                    })),
            )
    }

    fn local_database_error(&self, cx: &mut Context<Self>) -> Div {
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_start()
            .gap_3()
            .p_6()
            .child(
                div()
                    .text_size(px(15.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Local database unavailable"),
            )
            .child(self.quiet(self.status.clone()))
            .child(
                self.command("retry-local-database", "Retry")
                    .bg(rgb(CONTROL))
                    .on_click(cx.listener(|app, _, window, cx| {
                        let result = app.switch_project(app.project.clone(), window, cx);
                        app.report(result, cx);
                    })),
            )
    }

    fn variables_page(&self, cx: &mut Context<Self>, busy: bool) -> Div {
        let mut entries = div()
            .id("variable-list")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap_1();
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
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        self.skin
                            .text(TextRole::Code)
                            .w(px(160.))
                            .child(name.clone()),
                    )
                    .child(
                        self.skin
                            .text(TextRole::Body)
                            .flex_1()
                            .truncate()
                            .child(value.to_owned()),
                    )
                    .child(
                        self.skin
                            .button(
                                SharedString::from(format!("remove-{name}")),
                                "Remove",
                                ButtonStyle::Outline,
                                None,
                            )
                            .disabled(busy)
                            .on_click(
                                cx.listener(move |app, _, _, cx| app.remove_variable(&name, cx)),
                            ),
                    ),
            );
        }
        let settings = div()
            .w_full()
            .max_w(px(690.))
            .min_h_0()
            .p_5()
            .gap_4()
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
                    .gap_2()
                    .child(
                        div().flex_1().child(
                            self.skin
                                .field("variable-value", &self.variable_value, "Variable value")
                                .disabled(busy),
                        ),
                    )
                    .child(
                        self.skin
                            .button("save-variable", "Save variable", ButtonStyle::Outline, None)
                            .disabled(busy)
                            .on_click(cx.listener(|app, _, window, cx| {
                                app.put_variable(false, window, cx)
                            })),
                    ),
            )
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(
                        div().flex_1().child(
                            self.skin
                                .field("secret-value", &self.secret_value, "Secret value")
                                .disabled(busy),
                        ),
                    )
                    .child(
                        self.skin
                            .button("save-secret", "Save secret", ButtonStyle::Outline, None)
                            .disabled(busy)
                            .on_click(
                                cx.listener(|app, _, window, cx| {
                                    app.put_variable(true, window, cx)
                                }),
                            ),
                    ),
            )
            .child(entries);
        div()
            .size_full()
            .flex()
            .justify_center()
            .pt_5()
            .px_5()
            .pb_4()
            .child(settings)
    }

    fn cloud_page(&self, cx: &mut Context<Self>, busy: bool) -> Div {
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
            .p_6()
            .gap_4()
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
                    .child(div().flex().gap_2()
                        .child(self.skin.button("sync", "Sync now", ButtonStyle::Primary, None).disabled(busy)
                            .on_click(cx.listener(|app, _, window, cx| app.sync_cloud(window, cx))))
                        .child(self.skin.button("change-database", "Change database", ButtonStyle::Outline, None).disabled(busy)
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
                    .gap_2()
                    .min_h_0()
                    .overflow_y_scroll();
                for database in &connection.databases {
                    let database = database.clone();
                    databases = databases.child(
                        self.skin
                            .button(
                                SharedString::from(format!("db-{}", database.id)),
                                format!("{} / {}", database.organization, database.name),
                                ButtonStyle::Outline,
                                None,
                            )
                            .disabled(busy)
                            .on_click(cx.listener(move |app, _, _, cx| {
                                if let Some(connection) = &mut app.cloud_connection {
                                    connection.target = Some(database.clone());
                                }
                                app.cloud_status.clear();
                                cx.notify();
                            })),
                    );
                }
                panel = panel.child(databases);
            }
            panel = panel.child(
                self.skin
                    .button("sign-out", "Disconnect", ButtonStyle::Outline, None)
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
                    self.skin
                        .button(
                            "sign-in",
                            "Sign in to RedDB Cloud",
                            ButtonStyle::Primary,
                            None,
                        )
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
                        self.skin
                            .button(
                                "sign-in-staging",
                                "Sign in to staging",
                                ButtonStyle::Outline,
                                None,
                            )
                            .disabled(busy)
                            .on_click(cx.listener(|app, _, window, cx| {
                                app.launch_login(Environment::Staging, window, cx)
                            })),
                    ),
                );
            }
            if busy {
                panel = panel.child(
                    self.skin
                        .button(
                            "cancel-sign-in",
                            "Cancel sign-in",
                            ButtonStyle::Outline,
                            None,
                        )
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
            .pt_12()
            .px_5()
            .pb_5()
            .child(panel)
    }
}

impl Render for Desktop {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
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
            .bg(rgb(CANVAS))
            .text_color(rgb(INK))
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
