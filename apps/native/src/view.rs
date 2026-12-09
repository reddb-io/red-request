use std::sync::{Arc, OnceLock};

use reddb_design_system_gpui::gpui::component::Disableable as _;
use reddb_design_system_gpui::gpui::prelude::FluentBuilder as _;
use reddb_design_system_gpui::gpui::*;
use reddb_design_system_gpui::{ButtonStyle, IconName, TextRole};

use super::{Desktop, Environment, Page, Request, Uuid};

static PRODUCT_MARK: OnceLock<Arc<Image>> = OnceLock::new();

impl Desktop {
    fn toolbar(&self, cx: &mut Context<Self>) -> Div {
        let mark = PRODUCT_MARK.get_or_init(|| {
            Arc::new(Image::from_bytes(
                ImageFormat::Svg,
                include_bytes!("../../../brand/assets/logo.svg").to_vec(),
            ))
        });
        let brand = div()
            .flex()
            .items_center()
            .gap_2()
            .child(img(mark.clone()).size(px(27.)))
            .child(self.skin.text(TextRole::Heading).child("Red Request"));
        let mut navigation = div().flex().items_center().gap_2();
        for (page, label, id) in [
            (Page::Requests, "Requests", "requests-tab"),
            (Page::Variables, "Variables", "variables-tab"),
        ] {
            navigation = navigation.child(
                self.skin
                    .button(
                        id,
                        label,
                        ButtonStyle::Segment {
                            selected: self.page == page,
                        },
                        None,
                    )
                    .on_click(cx.listener(move |app, _, _, cx| {
                        app.page = page;
                        cx.notify();
                    })),
            );
        }
        let cloud_label = if self.cloud_connection.is_some() {
            "Cloud sync"
        } else {
            "Sign in"
        };
        self.surface_row()
            .h(px(56.))
            .px_4()
            .gap_6()
            .child(brand)
            .child(navigation)
            .child(div().flex_1())
            .child(
                self.skin
                    .button(
                        "cloud-tab",
                        cloud_label,
                        ButtonStyle::Outline,
                        Some(IconName::Database.render(px(14.))),
                    )
                    .on_click(cx.listener(|app, _, _, cx| {
                        app.page = Page::Cloud;
                        cx.notify();
                    })),
            )
    }

    fn surface_row(&self) -> Div {
        div()
            .flex()
            .flex_none()
            .items_center()
            .border_b_1()
            .border_color(self.skin.palette().border.gpui())
    }

    fn quiet(&self, text: impl Into<SharedString>) -> Div {
        self.skin
            .text(TextRole::Body)
            .text_color(self.skin.palette().muted.gpui())
            .child(text.into())
    }

    fn request_sidebar(&self, busy: bool, cx: &mut Context<Self>) -> Div {
        let mut list = div()
            .id("request-list")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .p_2()
            .flex()
            .flex_col()
            .gap_1();
        for (&id, request) in &self.workspace.data.requests {
            if request.collection.is_none() {
                list = list.child(self.request_row(id, request, busy, cx));
            }
        }
        for (&id, name) in &self.workspace.data.collections {
            list = list.child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .mt_2()
                    .px_2()
                    .gap_2()
                    .child(self.quiet(name.clone()).truncate())
                    .child(
                        self.skin
                            .button(
                                SharedString::from(format!("new-in-{id}")),
                                "+",
                                ButtonStyle::Outline,
                                None,
                            )
                            .disabled(busy)
                            .on_click(cx.listener(move |app, _, window, cx| {
                                app.add_request(Some(id), window, cx)
                            })),
                    ),
            );
            for (&request_id, request) in &self.workspace.data.requests {
                if request.collection == Some(id) {
                    list = list.child(self.request_row(request_id, request, busy, cx));
                }
            }
        }
        let locked = busy || self.store.is_none();
        let commands = self
            .surface_row()
            .h(px(49.))
            .px_3()
            .gap_2()
            .child(
                self.skin
                    .text(TextRole::Heading)
                    .flex_1()
                    .child("Collections"),
            )
            .child(
                self.skin
                    .button("new-request", "New", ButtonStyle::Outline, None)
                    .disabled(locked)
                    .on_click(cx.listener(|app, _, window, cx| app.add_request(None, window, cx))),
            );
        let footer = div()
            .flex()
            .flex_col()
            .gap_2()
            .p_3()
            .border_t_1()
            .border_color(self.skin.palette().border.gpui())
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div().flex_1().min_w_0().child(
                            self.skin
                                .field("collection-name", &self.collection_name, "Collection name")
                                .disabled(locked),
                        ),
                    )
                    .child(
                        self.skin
                            .button("add-collection", "Add", ButtonStyle::Outline, None)
                            .disabled(locked)
                            .on_click(
                                cx.listener(|app, _, window, cx| app.add_collection(window, cx)),
                            ),
                    ),
            )
            .child(
                div().flex().child(
                    self.skin
                        .button("import-yaml", "Import YAML", ButtonStyle::Outline, None)
                        .disabled(locked)
                        .on_click(cx.listener(|app, _, window, cx| app.import_yaml(window, cx))),
                ),
            );
        div()
            .w(px(242.))
            .h_full()
            .flex_none()
            .flex()
            .flex_col()
            .bg(self.skin.palette().navigation.gpui())
            .border_r_1()
            .border_color(self.skin.palette().border.gpui())
            .child(commands)
            .child(list)
            .child(footer)
    }

    fn request_row(
        &self,
        id: Uuid,
        request: &Request,
        busy: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let selected = self.current.as_ref().is_some_and(|editor| editor.id == id);
        let palette = self.skin.palette();
        let hover = palette.hover.gpui();
        div()
            .id(SharedString::from(format!("request-{id}")))
            .h(px(34.))
            .px_2()
            .rounded_md()
            .flex()
            .items_center()
            .gap_2()
            .overflow_hidden()
            .when(selected, |row| row.bg(palette.selected.gpui()))
            .when(!busy, |row| {
                row.cursor_pointer()
                    .hover(move |row| row.bg(hover))
                    .on_click(
                        cx.listener(move |app, _, window, cx| app.select(Some(id), window, cx)),
                    )
            })
            .child(
                self.skin
                    .text(TextRole::Code)
                    .w(px(44.))
                    .flex_none()
                    .text_color(palette.primary.gpui())
                    .truncate()
                    .child(request.method.clone()),
            )
            .child(
                self.skin
                    .text(TextRole::Body)
                    .truncate()
                    .child(request.name.clone()),
            )
    }

    fn requests_page(&self, window: &Window, cx: &mut Context<Self>, busy: bool) -> Div {
        let workspace = div()
            .size_full()
            .flex()
            .min_h_0()
            .child(self.request_sidebar(busy, cx));
        let Some(editor) = &self.current else {
            return workspace.child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .justify_center()
                    .items_center()
                    .gap_3()
                    .child(
                        div()
                            .size(px(48.))
                            .rounded_lg()
                            .flex()
                            .items_center()
                            .justify_center()
                            .bg(self.skin.palette().raised.gpui())
                            .child(IconName::Code.render(px(22.))),
                    )
                    .child(
                        self.skin
                            .text(TextRole::Title)
                            .child("Send your first request"),
                    )
                    .child(self.quiet("Create a request or import a collection."))
                    .child(
                        div().flex().mt_2().child(
                            self.skin
                                .button("start-request", "New request", ButtonStyle::Primary, None)
                                .disabled(busy || self.store.is_none())
                                .on_click(cx.listener(|app, _, window, cx| {
                                    app.add_request(None, window, cx)
                                })),
                        ),
                    ),
            );
        };

        let toolbar = self
            .surface_row()
            .px_4()
            .h(px(49.))
            .gap_2()
            .child(
                div().w(px(240.)).max_w_full().child(
                    self.skin
                        .field("request-name", &editor.name, "Request name")
                        .border_color(self.skin.palette().border.gpui())
                        .disabled(busy),
                ),
            )
            .child(div().flex_1())
            .child(
                self.skin
                    .button("save-request", "Save", ButtonStyle::Outline, None)
                    .disabled(busy)
                    .on_click(cx.listener(|app, _, _, cx| {
                        let result = app.save_editor(cx);
                        app.report(result, cx);
                    })),
            )
            .child(
                self.skin
                    .button("remove-request", "Delete", ButtonStyle::Outline, None)
                    .disabled(busy)
                    .on_click(cx.listener(|app, _, window, cx| app.remove_request(window, cx))),
            );
        let bar = div()
            .flex()
            .flex_none()
            .items_center()
            .gap_2()
            .px_4()
            .py_3()
            .child(
                div().w(px(82.)).flex_none().child(
                    self.skin
                        .field("method", &editor.method, "HTTP method")
                        .border_color(self.skin.palette().border.gpui())
                        .disabled(busy),
                ),
            )
            .child(
                div().flex_1().min_w_0().child(
                    self.skin
                        .field("url", &editor.url, "Request URL")
                        .border_color(self.skin.palette().border.gpui())
                        .disabled(busy),
                ),
            )
            .child(
                self.skin
                    .button(
                        "send",
                        if self.sending == Some(editor.id) {
                            "Sending…"
                        } else {
                            "Send"
                        },
                        ButtonStyle::Primary,
                        Some(IconName::Play.render(px(13.))),
                    )
                    .disabled(busy || self.sending.is_some())
                    .on_click(cx.listener(|app, _, window, cx| app.send(window, cx))),
            );

        let wide = window.viewport_size().width >= px(1050.);
        let height = f32::from(window.viewport_size().height);
        let editor_height = if wide {
            height - 300.
        } else {
            (height - 320.) / 2.
        };
        let request_tabs = self
            .surface_row()
            .gap_3()
            .h(px(42.))
            .child(
                self.skin
                    .text(TextRole::Heading)
                    .flex_1()
                    .truncate()
                    .child("Request"),
            )
            .child(
                self.skin
                    .button(
                        "request-headers-tab",
                        "Headers",
                        ButtonStyle::Segment {
                            selected: !self.request_body,
                        },
                        None,
                    )
                    .on_click(cx.listener(|app, _, _, cx| {
                        app.request_body = false;
                        cx.notify();
                    })),
            )
            .child(
                self.skin
                    .button(
                        "request-body-tab",
                        "Body",
                        ButtonStyle::Segment {
                            selected: self.request_body,
                        },
                        None,
                    )
                    .on_click(cx.listener(|app, _, _, cx| {
                        app.request_body = true;
                        cx.notify();
                    })),
            );
        let (kind, state, label) = if self.request_body {
            ("request-body", &editor.body, "Request body")
        } else {
            (
                "request-headers",
                &editor.headers,
                "Request headers, one per line",
            )
        };
        let draft = div()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .flex()
            .flex_col()
            .overflow_hidden()
            .child(div().px_3().child(request_tabs))
            .when(!busy, |panel| {
                panel.child(div().px_3().py_2().child(self.skin.code_editor(
                    kind,
                    state,
                    label,
                    px(editor_height.max(115.)),
                    window,
                    cx,
                )))
            });
        let views = div()
            .flex()
            .flex_1()
            .min_h_0()
            .border_t_1()
            .border_color(self.skin.palette().border.gpui())
            .when(!wide, |panel| panel.flex_col())
            .child(draft)
            .child(self.response_panel(wide, cx));
        workspace.child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(toolbar)
                .child(bar)
                .child(views),
        )
    }

    fn response_panel(&self, wide: bool, cx: &mut Context<Self>) -> Div {
        let mut header = self
            .surface_row()
            .h(px(42.))
            .gap_2()
            .child(self.skin.text(TextRole::Heading).flex_1().child("Response"));
        let mut content = div()
            .id("response-content")
            .flex_1()
            .min_h_0()
            .px_3()
            .py_2()
            .overflow_scroll();
        match &self.response {
            Some(Ok(response)) => {
                let text = if self.response_headers {
                    &response.headers
                } else {
                    &response.body
                };
                let copy = text.clone();
                for (show_headers, id, label) in [
                    (false, "response-body", "Body"),
                    (true, "response-headers", "Headers"),
                ] {
                    header = header.child(
                        self.skin
                            .button(
                                id,
                                label,
                                ButtonStyle::Segment {
                                    selected: self.response_headers == show_headers,
                                },
                                None,
                            )
                            .on_click(cx.listener(move |app, _, _, cx| {
                                app.response_headers = show_headers;
                                cx.notify();
                            })),
                    );
                }
                header = header.child(
                    self.skin
                        .button("copy-response", "Copy", ButtonStyle::Outline, None)
                        .on_click(move |_, _, cx| {
                            cx.write_to_clipboard(ClipboardItem::new_string(copy.clone()))
                        }),
                );
                content = content
                    .child(
                        self.skin
                            .text(TextRole::Caption)
                            .text_color(self.skin.palette().muted.gpui())
                            .mb_3()
                            .child(response.summary.clone()),
                    )
                    .child(
                        self.skin
                            .text(TextRole::Code)
                            .whitespace_nowrap()
                            .child(text.clone()),
                    );
            }
            Some(Err(error)) => {
                content = content.child(
                    self.skin
                        .text(TextRole::Body)
                        .text_color(self.skin.palette().danger.gpui())
                        .child(format!("{error:#}")),
                )
            }
            None => {
                content = content
                    .flex()
                    .justify_center()
                    .items_center()
                    .child(self.quiet(if self.sending.is_some() {
                        "Waiting for response…"
                    } else {
                        "Send the request to see a response."
                    }))
            }
        }
        div()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .flex()
            .flex_col()
            .bg(self.skin.palette().raised.gpui())
            .border_color(self.skin.palette().border.gpui())
            .when(wide, |panel| panel.border_l_1())
            .when(!wide, |panel| panel.border_t_1())
            .child(div().px_3().child(header))
            .child(content)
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
                    .child(IconName::Database.render(px(20.))),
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
        let syncing = self.cloud_task.is_some() && self.cloud_connection.is_some();
        let content = match self.page {
            Page::Requests => self.requests_page(window, cx, syncing),
            Page::Variables => self.variables_page(cx, syncing || self.store.is_none()),
            Page::Cloud => self.cloud_page(cx, self.cloud_task.is_some() || self.store.is_none()),
        };
        let status_color = if self.store.is_some() {
            self.skin.palette().success.gpui()
        } else {
            self.skin.palette().danger.gpui()
        };
        self.skin
            .canvas()
            .size_full()
            .flex()
            .flex_col()
            .child(self.toolbar(cx))
            .child(div().flex().flex_1().min_h_0().child(content))
            .child(
                div()
                    .h(px(29.))
                    .px_4()
                    .gap_2()
                    .flex()
                    .flex_none()
                    .items_center()
                    .border_t_1()
                    .border_color(self.skin.palette().border.gpui())
                    .child(div().size(px(6.)).rounded_full().bg(status_color))
                    .child(
                        self.skin
                            .text(TextRole::Caption)
                            .text_color(self.skin.palette().muted.gpui())
                            .truncate()
                            .child(self.status.clone()),
                    ),
            )
    }
}
