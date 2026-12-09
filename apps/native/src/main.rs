#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use std::{path::PathBuf, sync::Arc};

use anyhow::{Context as _, Result, ensure};
use red_request_native::{
    cloud::{self, Database, Environment, Session},
    http::{self, Response},
    migration,
    model::{self, LocalWorkspace, Request, Store},
    secrets, sync,
};
use reddb_design_system_gpui::gpui::component::{
    Disableable as _,
    input::{EditorState, InputState},
};
use reddb_design_system_gpui::gpui::prelude::FluentBuilder as _;
use reddb_design_system_gpui::gpui::*;
use reddb_design_system_gpui::{Appearance, ButtonStyle, Scheme, TextRole};
use tokio::runtime::Runtime;
use uuid::Uuid;
use zeroize::Zeroizing;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Requests,
    Variables,
    Cloud,
}

struct RequestEditor {
    id: Uuid,
    name: Entity<InputState>,
    method: Entity<InputState>,
    url: Entity<InputState>,
    headers: Entity<EditorState>,
    body: Entity<EditorState>,
    original: Request,
}

impl RequestEditor {
    fn new(id: Uuid, request: &Request, window: &mut Window, cx: &mut Context<Desktop>) -> Self {
        Self {
            id,
            name: cx.new(|cx| InputState::new(window, cx).default_value(request.name.as_str())),
            method: cx.new(|cx| InputState::new(window, cx).default_value(request.method.as_str())),
            url: cx.new(|cx| {
                InputState::new(window, cx)
                    .default_value(request.url.as_str())
                    .placeholder("https://")
            }),
            headers: cx.new(|cx| {
                EditorState::new(window, cx)
                    .folding(false)
                    .default_value(request.headers.as_str())
            }),
            body: cx.new(|cx| {
                EditorState::new(window, cx)
                    .folding(false)
                    .default_value(request.body.as_str())
            }),
            original: request.clone(),
        }
    }

    fn request(&self, cx: &App) -> Request {
        Request {
            name: self.name.read(cx).value().to_string(),
            method: self.method.read(cx).value().to_string(),
            url: self.url.read(cx).value().to_string(),
            headers: self.headers.read(cx).value().to_string(),
            body: self.body.read(cx).value().to_string(),
            ..self.original.clone()
        }
    }
}

struct CloudConnection {
    session: Session,
    databases: Vec<Database>,
    target: Option<Database>,
    key: Option<Zeroizing<String>>,
}

struct Desktop {
    skin: Appearance,
    runtime: Arc<Runtime>,
    store: Option<Store>,
    workspace: LocalWorkspace,
    current: Option<RequestEditor>,
    collection_name: Entity<InputState>,
    variable_name: Entity<InputState>,
    variable_value: Entity<InputState>,
    secret_value: Entity<InputState>,
    passphrase: Entity<InputState>,
    page: Page,
    status: String,
    cloud_status: String,
    cloud_connection: Option<CloudConnection>,
    cloud_task: Option<Task<()>>,
    sending: Option<Uuid>,
    response: Option<Result<Response>>,
    response_headers: bool,
}

impl Desktop {
    fn new(
        skin: Appearance,
        runtime: Arc<Runtime>,
        opened: Result<(Store, LocalWorkspace)>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let (store, workspace, status) = match opened {
            Ok((store, workspace)) => (Some(store), workspace, "Saved locally".into()),
            Err(error) => (
                None,
                LocalWorkspace::default(),
                format!("Could not open the local database. {error:#}"),
            ),
        };
        let current = workspace
            .data
            .requests
            .first_key_value()
            .map(|(&id, request)| RequestEditor::new(id, request, window, cx));
        Self {
            skin,
            runtime,
            store,
            workspace,
            current,
            collection_name: cx
                .new(|cx| InputState::new(window, cx).placeholder("Collection name")),
            variable_name: cx.new(|cx| InputState::new(window, cx).placeholder("Name")),
            variable_value: cx.new(|cx| InputState::new(window, cx).placeholder("Value")),
            secret_value: cx.new(|cx| {
                InputState::new(window, cx)
                    .masked(true)
                    .placeholder("Secret value")
            }),
            passphrase: cx.new(|cx| {
                InputState::new(window, cx)
                    .masked(true)
                    .placeholder("Sync passphrase")
            }),
            page: Page::Requests,
            status,
            cloud_status: String::new(),
            cloud_connection: None,
            cloud_task: None,
            sending: None,
            response: None,
            response_headers: false,
        }
    }

    fn persist(&mut self, next: LocalWorkspace) -> Result<()> {
        if self.workspace != next {
            let store = self
                .store
                .as_ref()
                .context("Local database is unavailable")?;
            self.runtime
                .block_on(store.save(&next))
                .context("Save workspace locally")?;
            self.workspace = next;
        }
        Ok(())
    }

    fn save_editor(&mut self, cx: &App) -> Result<()> {
        if let Some(editor) = self.current.as_ref() {
            let request = editor.request(cx);
            if self.workspace.data.requests.get(&editor.id) != Some(&request) {
                let mut next = self.workspace.clone();
                next.data.requests.insert(editor.id, request);
                self.persist(next)?;
            }
        }
        Ok(())
    }

    fn report(&mut self, result: Result<()>, cx: &mut Context<Self>) {
        self.status = match result {
            Ok(()) => "Saved locally".into(),
            Err(error) => format!("{error:#}"),
        };
        cx.notify();
    }

    fn select(&mut self, request: Option<Uuid>, window: &mut Window, cx: &mut Context<Self>) {
        let result = self.save_editor(cx);
        if result.is_ok() {
            self.load_editor(request, window, cx);
        }
        self.report(result, cx);
    }

    fn load_editor(&mut self, request: Option<Uuid>, window: &mut Window, cx: &mut Context<Self>) {
        self.current = request.and_then(|id| {
            self.workspace
                .data
                .requests
                .get(&id)
                .map(|value| RequestEditor::new(id, value, window, cx))
        });
        self.response = None;
    }

    fn add_request(
        &mut self,
        collection: Option<Uuid>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let id = Uuid::new_v4();
        let result = self.save_editor(cx).and_then(|()| {
            let mut next = self.workspace.clone();
            next.data.requests.insert(
                id,
                Request {
                    collection,
                    ..Default::default()
                },
            );
            self.persist(next)
        });
        if result.is_ok() {
            self.load_editor(Some(id), window, cx);
        }
        self.report(result, cx);
    }

    fn remove_request(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self.current.as_ref().map(|editor| editor.id) else {
            return;
        };
        let mut next = self.workspace.clone();
        next.data.requests.remove(&id);
        let result = self.persist(next);
        if result.is_ok() {
            self.load_editor(
                self.workspace.data.requests.keys().next().copied(),
                window,
                cx,
            );
        }
        self.report(result, cx);
    }

    fn add_collection(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.collection_name.read(cx).value().trim().to_owned();
        let result = (|| {
            ensure!(!name.is_empty(), "Enter a collection name");
            let mut next = self.workspace.clone();
            next.data.collections.insert(Uuid::new_v4(), name);
            self.persist(next)
        })();
        if result.is_ok() {
            self.collection_name
                .update(cx, |field, cx| field.set_value("", window, cx));
        }
        self.report(result, cx);
    }

    fn import_yaml(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let paths = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Choose the Red Request exports folder".into()),
        });
        cx.spawn_in(window, async move |owner, cx| {
            let chosen = paths
                .await
                .context("Import selection was interrupted")
                .and_then(|result| result);
            let _ = owner.update_in(cx, |app, window, cx| {
                if app.cloud_task.is_some() {
                    return;
                }
                let result = (|| {
                    let Some(path) = chosen?.and_then(|paths| paths.into_iter().next()) else {
                        return Ok(None);
                    };
                    app.save_editor(cx)?;
                    let imported = migration::import(&path, &app.workspace)?;
                    app.persist(imported.workspace)?;
                    if app.current.is_none() {
                        app.load_editor(
                            app.workspace.data.requests.keys().next().copied(),
                            window,
                            cx,
                        );
                    }
                    let mut status = format!("Imported {} requests", imported.requests);
                    if !imported.skipped.is_empty() {
                        status.push_str(&format!(" · {} skipped", imported.skipped.len()));
                        let prompt = window.prompt(
                            PromptLevel::Warning,
                            "Some requests still require the legacy app",
                            Some(&imported.skipped.join("\n")),
                            &["OK"],
                            cx,
                        );
                        cx.spawn(async move |_, _| {
                            let _ = prompt.await;
                        })
                        .detach();
                    }
                    Ok::<_, anyhow::Error>(Some(status))
                })();
                match result {
                    Ok(Some(status)) => app.status = status,
                    Ok(None) => {}
                    Err(error) => app.status = format!("{error:#}"),
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn put_variable(&mut self, secret: bool, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.variable_name.read(cx).value().trim().to_owned();
        let result = (|| {
            ensure!(
                !name.is_empty() && !name.contains(['{', '}']),
                "Enter a valid variable name"
            );
            let mut next = self.workspace.clone();
            if secret {
                let value = Zeroizing::new(self.secret_value.read(cx).value().to_string());
                ensure!(!value.is_empty(), "Enter a secret value");
                let key = secrets::local_key(next.data.secrets.is_empty())?;
                next.data.variables.remove(&name);
                next.data.secrets.insert(
                    name.clone(),
                    secrets::encrypt(&key, value.as_bytes(), name.as_bytes())?,
                );
            } else {
                let value = self.variable_value.read(cx).value().to_string();
                next.data.secrets.remove(&name);
                next.data.variables.insert(name, value);
            }
            self.persist(next)
        })();
        if result.is_ok() {
            self.variable_name
                .update(cx, |field, cx| field.set_value("", window, cx));
            self.variable_value
                .update(cx, |field, cx| field.set_value("", window, cx));
            self.secret_value
                .update(cx, |field, cx| field.set_value("", window, cx));
        }
        self.report(result, cx);
    }

    fn remove_variable(&mut self, name: &str, cx: &mut Context<Self>) {
        let mut next = self.workspace.clone();
        next.data.secrets.remove(name);
        next.data.variables.remove(name);
        let result = self.persist(next);
        self.report(result, cx);
    }

    fn send(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.sending.is_some() || self.current.is_none() {
            return;
        }
        let result = self.save_editor(cx);
        if result.is_err() {
            self.report(result, cx);
            return;
        }
        let editor = self.current.as_ref().expect("active request");
        let request = editor.request(cx);
        let id = editor.id;
        let mut variables = self.workspace.data.variables.clone();
        let sealed = self.workspace.data.secrets.clone();
        let task = self.runtime.spawn(async move {
            if !sealed.is_empty() {
                let key = secrets::local_key(false)?;
                for (name, value) in sealed {
                    let bytes = secrets::decrypt(&key, &value, name.as_bytes())?;
                    variables.insert(name, str::from_utf8(&bytes)?.to_owned());
                }
            }
            http::send(request, variables).await
        });
        self.sending = Some(id);
        self.response = None;
        cx.spawn_in(window, async move |owner, cx| {
            let result = task
                .await
                .context("Request task stopped")
                .and_then(|result| result);
            let _ = owner.update_in(cx, |app, _, cx| {
                app.sending = None;
                if app.current.as_ref().is_some_and(|editor| editor.id == id) {
                    app.response = Some(result);
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn launch_login(
        &mut self,
        environment: Environment,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (browser, browser_url) = tokio::sync::oneshot::channel();
        let task = self.runtime.spawn(async move {
            let session = cloud::sign_in(environment, |url| {
                browser.send(url).ok().context("Sign-in was canceled")
            })
            .await?;
            let databases = session.databases().await?;
            Ok::<_, anyhow::Error>((session, databases))
        });
        let abort = AbortOnDrop(task.abort_handle());
        self.cloud_status = "Opening browser for RedDB Cloud sign-in…".into();
        self.cloud_task = Some(cx.spawn_in(window, async move |owner, cx| {
            // Dropping the UI task should also cancel the listener and token exchange.
            let _abort_on_drop = abort;
            if let Ok(url) = browser_url.await {
                let _ = cx.update(|_, cx| cx.open_url(url.as_str()));
            }
            let result = task
                .await
                .context("Sign-in was interrupted")
                .and_then(|result| result);
            let _ = owner.update_in(cx, |app, _, cx| {
                app.cloud_task = None;
                match result {
                    Ok((session, databases)) => {
                        app.cloud_status = if databases.is_empty() {
                            "No ready databases found in organizations you administer.".into()
                        } else {
                            "Choose a database for this workspace.".into()
                        };
                        app.cloud_connection = Some(CloudConnection {
                            session,
                            databases,
                            target: None,
                            key: None,
                        });
                    }
                    Err(error) => app.cloud_status = format!("{error:#}"),
                }
                cx.notify();
            });
        }));
        cx.notify();
    }

    fn sync_cloud(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.cloud_task.is_some() {
            return;
        }
        if let Err(error) = self.save_editor(cx) {
            self.cloud_status = format!("{error:#}");
            cx.notify();
            return;
        }
        let Some(connection) = self.cloud_connection.as_mut() else {
            return;
        };
        let Some(database) = connection.target.clone() else {
            return;
        };
        let entered = Zeroizing::new(self.passphrase.read(cx).value().to_string());
        let passphrase = if entered.is_empty() {
            connection.key.clone().unwrap_or(entered)
        } else {
            entered
        };
        if passphrase.chars().count() < 12 {
            self.cloud_status = "Enter a sync passphrase of at least 12 characters.".into();
            cx.notify();
            return;
        }
        let snapshot = self.workspace.clone();
        let session = connection.session.clone();
        let sync_key = passphrase.clone();
        let task = self.runtime.spawn(async move {
            let mut remote = session.database_connection(&database).await?;
            sync::synchronize(
                &mut remote,
                &session.sync_target(&database),
                sync_key,
                snapshot,
            )
            .await
        });
        let abort = AbortOnDrop(task.abort_handle());
        self.cloud_status = "Syncing with RedDB Cloud…".into();
        self.passphrase
            .update(cx, |field, cx| field.set_value("", window, cx));
        self.cloud_task = Some(cx.spawn_in(window, async move |owner, cx| {
            let _abort_on_drop = abort;
            let result = task
                .await
                .context("Sync was interrupted")
                .and_then(|result| result);
            let _ = owner.update_in(cx, |app, window, cx| {
                app.cloud_task = None;
                let result = result.and_then(|next| {
                    let changed = next.data != app.workspace.data;
                    app.persist(next)?;
                    if changed {
                        let id = app.current.as_ref().map(|editor| editor.id);
                        app.load_editor(id, window, cx);
                    }
                    Ok(())
                });
                match result {
                    Ok(()) => {
                        app.cloud_status = "Workspace synced".into();
                        if let Some(connection) = &mut app.cloud_connection {
                            connection.key = Some(passphrase);
                        }
                    }
                    Err(error) => {
                        app.cloud_status = format!("{error:#}");
                        if let Some(connection) = &mut app.cloud_connection {
                            connection.key = None;
                        }
                    }
                }
                cx.notify();
            });
        }));
        cx.notify();
    }

    fn request_list(&self, cx: &mut Context<Self>, busy: bool) -> Div {
        let mut list = self.skin.panel().w(px(246.)).flex_none().child(
            div()
                .p_3()
                .flex()
                .items_center()
                .justify_between()
                .child(self.skin.text(TextRole::Heading).child("Collections"))
                .child(
                    self.skin
                        .button("new-request", "New", ButtonStyle::Outline, None)
                        .disabled(busy || self.store.is_none())
                        .on_click(
                            cx.listener(|app, _, window, cx| app.add_request(None, window, cx)),
                        ),
                )
                .child(
                    self.skin
                        .button("import-yaml", "Import", ButtonStyle::Outline, None)
                        .disabled(busy || self.store.is_none())
                        .on_click(cx.listener(|app, _, window, cx| app.import_yaml(window, cx))),
                ),
        );
        let mut tree = div()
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
                tree = tree.child(self.request_row(id, request, cx, busy));
            }
        }
        for (&id, name) in &self.workspace.data.collections {
            tree = tree.child(
                div()
                    .mt_3()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(
                        self.skin
                            .text(TextRole::Caption)
                            .truncate()
                            .child(name.clone()),
                    )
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
                    tree = tree.child(self.request_row(request_id, request, cx, busy));
                }
            }
        }
        list = list.child(tree).child(
            div()
                .p_2()
                .flex()
                .gap_2()
                .items_center()
                .child(
                    div().min_w_0().flex_1().child(
                        self.skin
                            .field("collection-name", &self.collection_name, "Collection name")
                            .disabled(busy),
                    ),
                )
                .child(
                    self.skin
                        .button("add-collection", "Add", ButtonStyle::Outline, None)
                        .disabled(busy || self.store.is_none())
                        .on_click(cx.listener(|app, _, window, cx| app.add_collection(window, cx))),
                ),
        );
        list
    }

    fn request_row(
        &self,
        id: Uuid,
        request: &Request,
        cx: &mut Context<Self>,
        busy: bool,
    ) -> impl IntoElement {
        let selected = self.current.as_ref().is_some_and(|editor| editor.id == id);
        let appearance = self.skin.clone();
        div()
            .id(SharedString::from(format!("request-{id}")))
            .p_2()
            .rounded_md()
            .flex()
            .gap_2()
            .items_center()
            .overflow_hidden()
            .when(selected, |el| el.bg(appearance.palette().selected.gpui()))
            .when(!busy, |el| {
                el.cursor_pointer()
                    .hover(|el| el.bg(appearance.palette().selected.gpui()))
                    .on_click(
                        cx.listener(move |app, _, window, cx| app.select(Some(id), window, cx)),
                    )
            })
            .child(
                self.skin
                    .text(TextRole::Code)
                    .flex_none()
                    .text_color(self.skin.palette().primary.gpui())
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
        let page = div()
            .size_full()
            .min_h_0()
            .flex()
            .gap_3()
            .child(self.request_list(cx, busy));
        let Some(editor) = &self.current else {
            return page.child(
                self.skin
                    .panel()
                    .flex_1()
                    .items_center()
                    .justify_center()
                    .child(
                        self.skin
                            .text(TextRole::Heading)
                            .child("Select or create a request"),
                    ),
            );
        };
        let editor_height = px((f32::from(window.viewport_size().height) * 0.22).clamp(110., 260.));
        let url = div()
            .flex()
            .items_center()
            .gap_2()
            .child(
                div().w(px(80.)).child(
                    self.skin
                        .field("method", &editor.method, "HTTP method")
                        .disabled(busy),
                ),
            )
            .child(
                div().flex_1().min_w_0().child(
                    self.skin
                        .field("url", &editor.url, "Request URL")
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
                        None,
                    )
                    .disabled(busy || self.sending.is_some())
                    .on_click(cx.listener(|app, _, window, cx| app.send(window, cx))),
            );
        let toolbar = div()
            .flex()
            .items_center()
            .gap_2()
            .child(
                div().flex_1().min_w_0().child(
                    self.skin
                        .field("request-name", &editor.name, "Request name")
                        .disabled(busy),
                ),
            )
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
        let editors = div()
            .id("request-editors")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap_2()
            .child(self.skin.text(TextRole::Caption).child("Headers"))
            .child(self.skin.code_editor(
                "request-headers",
                &editor.headers,
                "Request headers, one per line",
                editor_height,
                window,
                cx,
            ))
            .child(self.skin.text(TextRole::Caption).child("Body"))
            .child(self.skin.code_editor(
                "request-body",
                &editor.body,
                "Request body",
                editor_height,
                window,
                cx,
            ));
        page.child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap_3()
                .child(
                    self.skin
                        .panel()
                        .p_3()
                        .flex_1()
                        .min_h_0()
                        .gap_2()
                        .child(toolbar)
                        .child(url)
                        .when(!busy, |panel| panel.child(editors)),
                )
                .child(self.response_panel(cx)),
        )
    }

    fn response_panel(&self, cx: &mut Context<Self>) -> Div {
        let panel = self.skin.panel().p_3().flex_1().min_h_0().gap_2();
        let title = self.skin.text(TextRole::Heading).child("Response");
        match &self.response {
            Some(Ok(response)) => {
                let text = if self.response_headers {
                    &response.headers
                } else {
                    &response.body
                };
                let copy = text.clone();
                panel
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(title)
                            .child(
                                self.skin
                                    .text(TextRole::Caption)
                                    .flex_1()
                                    .child(response.summary.clone()),
                            )
                            .child(
                                self.skin
                                    .button(
                                        "response-view",
                                        if self.response_headers {
                                            "Body"
                                        } else {
                                            "Headers"
                                        },
                                        ButtonStyle::Outline,
                                        None,
                                    )
                                    .on_click(cx.listener(|app, _, _, cx| {
                                        app.response_headers = !app.response_headers;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                self.skin
                                    .button("copy-response", "Copy", ButtonStyle::Outline, None)
                                    .on_click(move |_, _, cx| {
                                        cx.write_to_clipboard(ClipboardItem::new_string(
                                            copy.clone(),
                                        ))
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .id("response-content")
                            .flex_1()
                            .min_h_0()
                            .overflow_scroll()
                            .child(
                                self.skin
                                    .text(TextRole::Code)
                                    .whitespace_nowrap()
                                    .child(text.clone()),
                            ),
                    )
            }
            Some(Err(error)) => panel
                .child(title)
                .child(self.skin.text(TextRole::Body).child(format!("{error:#}"))),
            None => panel.child(title).child(
                self.skin
                    .text(TextRole::Caption)
                    .child("Send a request to see its response."),
            ),
        }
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
        self.skin
            .panel()
            .flex_1()
            .min_h_0()
            .p_4()
            .gap_3()
            .child(
                self.skin
                    .text(TextRole::Heading)
                    .child("Variables and secrets"),
            )
            .child(
                self.skin
                    .text(TextRole::Caption)
                    .child("Reference values with {{name}} in a request."),
            )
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
            .child(entries)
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
            .flex_1()
            .min_h_0()
            .p_4()
            .gap_3()
            .child(
                self.skin
                    .text(TextRole::Heading)
                    .child(format!("{label} sync")),
            )
            .child(self.skin.text(TextRole::Body).child(
                "Sync requests, collections, variables, and secrets with a database you choose.",
            ));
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
            );
            #[cfg(all(debug_assertions, feature = "cloud-staging"))]
            {
                panel = panel.child(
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
        panel.child(
            self.skin
                .text(TextRole::Caption)
                .child(self.cloud_status.clone()),
        )
    }
}

struct AbortOnDrop(tokio::task::AbortHandle);

impl Drop for AbortOnDrop {
    fn drop(&mut self) {
        self.0.abort();
    }
}

impl Render for Desktop {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let syncing = self.cloud_task.is_some() && self.cloud_connection.is_some();
        let mut bar = div()
            .flex()
            .items_center()
            .gap_3()
            .child(self.skin.brand_mark())
            .child(
                self.skin
                    .text(TextRole::Title)
                    .flex_1()
                    .child("Red Request"),
            );
        for (page, label, id) in [
            (Page::Requests, "Requests", "requests-tab"),
            (Page::Variables, "Variables", "variables-tab"),
            (
                Page::Cloud,
                if self.cloud_connection.is_some() {
                    "Cloud sync"
                } else {
                    "Sign in"
                },
                "cloud-tab",
            ),
        ] {
            bar = bar.child(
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
        let content = match self.page {
            Page::Requests => self.requests_page(window, cx, syncing),
            Page::Variables => self.variables_page(cx, syncing || self.store.is_none()),
            Page::Cloud => self.cloud_page(cx, self.cloud_task.is_some() || self.store.is_none()),
        };
        self.skin
            .canvas()
            .size_full()
            .p_3()
            .flex()
            .flex_col()
            .gap_3()
            .child(bar)
            .child(div().flex_1().min_h_0().child(content))
            .child(self.skin.text(TextRole::Caption).child(self.status.clone()))
    }
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    ensure!(args.len() <= 1, "Usage: red-request [project-directory]");
    let project = args.first().map(PathBuf::from);
    let runtime = Arc::new(
        tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()?,
    );
    let opened = runtime.block_on(async {
        let path = model::storage_path(project.as_deref())?;
        let store = Store::open(&path).await?;
        let workspace = store.load().await?;
        Ok((store, workspace))
    });
    reddb_design_system_gpui::run(Scheme::Dark, move |cx, skin| {
        let bounds = Bounds::centered(None, size(px(1170.), px(820.)), cx);
        if let Err(error) = reddb_design_system_gpui::gpui::open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(760.), px(620.))),
                titlebar: Some(TitlebarOptions {
                    title: Some("Red Request".into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            cx,
            |window, cx| {
                let desktop = cx.new(|cx| Desktop::new(skin, runtime, opened, window, cx));
                let owner = desktop.downgrade();
                window.on_window_should_close(cx, move |_, cx| {
                    owner
                        .update(cx, |app, cx| {
                            let result = app.save_editor(cx);
                            let saved = result.is_ok();
                            if !saved {
                                app.report(result, cx);
                            }
                            saved
                        })
                        .unwrap_or(true)
                });
                desktop
            },
        ) {
            eprintln!("Could not open Red Request: {error}");
            cx.quit();
        }
        cx.activate(true);
    });
    Ok(())
}
