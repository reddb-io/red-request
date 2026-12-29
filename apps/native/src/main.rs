#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod cloud_picker;
mod developer_console;
mod editor;
mod tones;
mod view;

use std::{
    collections::BTreeMap,
    path::PathBuf,
    sync::Arc,
    time::{Duration, Instant},
};

use anyhow::{Context as _, Result, ensure};
use cloud_picker::{CloudPicker, PickerEvent, PickerState};
use developer_console::{DeveloperConsole, Event as DeveloperEvent, Source as DeveloperSource};
use editor::{RequestEditor, RequestTab};
use red_request_native::{
    cloud::{self, Database, Environment, Session},
    http::{self, Response},
    migration,
    model::{self, LocalWorkspace, Request, Store},
    secrets, sync,
};
use reddb_design_system_gpui::base::{Select, SelectOption};
use reddb_design_system_gpui::data::JsonTreeEvent;
use reddb_design_system_gpui::gpui::component::input::{InputEvent, InputState};
use reddb_design_system_gpui::gpui::*;
use reddb_design_system_gpui::{Appearance, Assets, Density, MotionLevel, Scheme};

// GPUI allocates and frees thousands of layout nodes per frame; mimalloc avoids
// the Windows heap lock on that path.
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

/// Lucide icons come from the design system's asset source (`icons/<name>.svg`).
use tokio::runtime::Runtime;
use uuid::Uuid;
use zeroize::Zeroizing;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Home,
    Requests,
    Variables,
    Cloud,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum ResponseTab {
    #[default]
    Body,
    Request,
    Insights,
    Timings,
    Tls,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum ResponseMode {
    #[default]
    Raw,
    Tree,
    Hex,
}

struct RequestResult {
    request: Request,
    result: Result<Response>,
    /// The body as text, built once: the raw view hands the same string to its
    /// virtualized CodeBlock every frame, so the line index is kept.
    text: SharedString,
    /// DS JSON inspector for the body; `None` when it is not JSON or too large.
    tree: Option<(
        Entity<reddb_design_system_gpui::data::JsonTree>,
        Subscription,
    )>,
}

actions!(red_request, [SendRequest, SaveRequest]);

struct CloudConnection {
    session: Session,
    target: Option<Database>,
    key: Option<Zeroizing<String>>,
}

struct Desktop {
    skin: Appearance,
    developer: DeveloperConsole,
    runtime: Arc<Runtime>,
    store: Option<Store>,
    project: Option<PathBuf>,
    workspace_generation: u64,
    workspace: LocalWorkspace,
    current: Option<RequestEditor>,
    /// The DS method picker in the address bar. Its value follows the open editor.
    method_select: Select,
    /// The request and method the picker last showed, so a frame only syncs on change.
    method_synced: Option<(Uuid, String)>,
    _method_changes: Subscription,
    collection_name: Entity<InputState>,
    /// The collection-name field shows only while a collection is being created.
    creating_collection: bool,
    _collection_name_events: Subscription,
    variable_name: Entity<InputState>,
    variable_value: Entity<InputState>,
    secret_value: Entity<InputState>,
    passphrase: Entity<InputState>,
    response_search: Entity<InputState>,
    _response_field_observers: [Subscription; 3],
    response_path: Entity<InputState>,
    response_var_name: Entity<InputState>,
    page: Page,
    collapsed: std::collections::BTreeSet<Uuid>,
    sidebar_width: Pixels,
    request_fraction: f32,
    sidebar_divider: FocusHandle,
    request_divider: FocusHandle,
    status: String,
    cloud_status: String,
    cloud_picker: Entity<CloudPicker>,
    _cloud_events: Subscription,
    cloud_connection: Option<CloudConnection>,
    cloud_task: Option<Task<()>>,
    sending: Option<Uuid>,
    responses: BTreeMap<Uuid, RequestResult>,
    response_tab: ResponseTab,
    response_mode: ResponseMode,
    response_headers_open: bool,
    request_tab: RequestTab,
    save_task: Option<Task<()>>,
    _save_on_quit: Subscription,
}

impl Desktop {
    fn new(
        skin: Appearance,
        runtime: Arc<Runtime>,
        opened: Result<(Store, LocalWorkspace)>,
        open_elapsed: Duration,
        project: Option<PathBuf>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut developer = DeveloperConsole::default();
        developer.push(DeveloperEvent::operation(
            DeveloperSource::Reddb,
            "Open workspace",
            "Embedded RedDB · open workspace and read rr_native_workspace",
            open_elapsed,
            opened.is_ok(),
        ));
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
        let response_search =
            cx.new(|cx| InputState::new(window, cx).placeholder("Search in body…"));
        let response_path = cx.new(|cx| InputState::new(window, cx).placeholder("/data/0/id"));
        let response_var_name =
            cx.new(|cx| InputState::new(window, cx).placeholder("Variable name"));
        let response_field_observers = [&response_search, &response_path, &response_var_name]
            .map(|field| cx.observe(field, |_, _, cx| cx.notify()));
        let collection_name =
            cx.new(|cx| InputState::new(window, cx).placeholder("Collection name"));
        let collection_name_events = cx.subscribe_in(
            &collection_name,
            window,
            |app: &mut Self, _, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    app.add_collection(window, cx);
                }
            },
        );
        let method_select = Select::new(&skin, method_options(None), window, cx);
        let method_changes =
            method_select
                .selection()
                .on_change(window, cx, |app: &mut Self, value, _, cx| {
                    let Some(method) = value.map(ToString::to_string) else {
                        return;
                    };
                    if app.workspace_is_syncing() {
                        return;
                    }
                    let Some(editor) = app
                        .current
                        .as_mut()
                        .filter(|editor| editor.method != method)
                    else {
                        return;
                    };
                    editor.method = method;
                    app.method_synced = Some((editor.id, editor.method.clone()));
                    app.schedule_save(cx);
                    cx.notify();
                });
        let cloud_picker = cx.new(|cx| CloudPicker::new(&skin, window, cx));
        let cloud_events = cx.subscribe_in(
            &cloud_picker,
            window,
            |app: &mut Self, _, event, window, cx| {
                if app.store.is_none() || app.cloud_task.is_some() || app.cloud_target().is_some() {
                    return;
                }
                match event {
                    PickerEvent::Load => app.load_cloud(window, cx),
                    PickerEvent::Create(url) => {
                        cx.open_url(url.as_str());
                        app.cloud_status =
                            "After creating the database in RedDB Cloud, choose Refresh.".into();
                        cx.notify();
                    }
                    PickerEvent::Selected(database) => {
                        if let Some(connection) = &mut app.cloud_connection {
                            connection.target = Some(database.clone());
                            app.cloud_status.clear();
                            cx.notify();
                        }
                    }
                }
            },
        );
        let save_on_quit = cx.on_app_quit(|app, cx| {
            app.flush_before_close(cx);
            std::future::ready(())
        });
        Self {
            skin,
            developer,
            runtime,
            store,
            project,
            workspace_generation: 0,
            workspace,
            current,
            method_select,
            method_synced: None,
            _method_changes: method_changes,
            collection_name,
            creating_collection: false,
            _collection_name_events: collection_name_events,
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
            response_search,
            _response_field_observers: response_field_observers,
            response_path,
            response_var_name,
            page: Page::Requests,
            collapsed: Default::default(),
            sidebar_width: px(256.),
            request_fraction: 0.5,
            sidebar_divider: cx.focus_handle(),
            request_divider: cx.focus_handle(),
            status,
            cloud_status: String::new(),
            cloud_picker,
            _cloud_events: cloud_events,
            cloud_connection: None,
            cloud_task: None,
            sending: None,
            responses: BTreeMap::new(),
            response_tab: ResponseTab::Body,
            response_mode: ResponseMode::Raw,
            response_headers_open: true,
            request_tab: RequestTab::Params,
            save_task: None,
            _save_on_quit: save_on_quit,
        }
    }

    fn persist(&mut self, next: LocalWorkspace) -> Result<()> {
        if self.workspace != next {
            ensure!(
                !self.workspace_is_syncing(),
                "Wait for Cloud sync to finish before changing the workspace"
            );
            let store = self
                .store
                .as_mut()
                .context("Local database is unavailable")?;
            let start = Instant::now();
            let saved = self
                .runtime
                .block_on(store.save(&next))
                .context("Save workspace locally");
            self.developer.push(DeveloperEvent::operation(
                DeveloperSource::Reddb,
                "Save workspace",
                "Embedded RedDB · update rr_native_workspace",
                start.elapsed(),
                saved.is_ok(),
            ));
            saved?;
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

    fn schedule_save(&mut self, cx: &mut Context<Self>) {
        cx.notify();
        if self.workspace_is_syncing() {
            return;
        }
        let generation = self.workspace_generation;
        self.save_task = Some(cx.spawn(async move |owner, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(350))
                .await;
            let _ = owner.update(cx, |app, cx| {
                if app.workspace_generation == generation {
                    if let Err(error) = app.save_editor(cx) {
                        app.report(Err(error), cx);
                    } else {
                        cx.notify();
                    }
                }
            });
        }));
    }

    fn report(&mut self, result: Result<()>, cx: &mut Context<Self>) {
        self.status = match result {
            Ok(()) => "Saved locally".into(),
            Err(error) => format!("{error:#}"),
        };
        cx.notify();
    }

    fn workspace_is_syncing(&self) -> bool {
        self.cloud_task.is_some() && self.cloud_target().is_some()
    }

    fn flush_before_close(&mut self, cx: &mut Context<Self>) -> bool {
        let result = self.save_editor(cx);
        let saved = result.is_ok();
        if !saved {
            self.report(result, cx);
        }
        saved
    }

    /// Shows the open request's method in the DS picker when the request or its
    /// method changed since the last frame. A method outside the standard list is
    /// added as an option, so it can be shown and kept.
    fn sync_method_select(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(key) = self
            .current
            .as_ref()
            .map(|editor| (editor.id, editor.method.clone()))
        else {
            return;
        };
        if self.method_synced.as_ref() == Some(&key) {
            return;
        }
        let selection = self.method_select.selection();
        selection.set_options(method_options(Some(&key.1)), window, cx);
        selection.set_value(Some(&key.1), window, cx);
        self.method_synced = Some(key);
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
        self.response_search
            .update(cx, |field, cx| field.set_value("", window, cx));
        self.response_path
            .update(cx, |field, cx| field.set_value("", window, cx));
    }

    fn choose_project(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.cloud_task.is_some() {
            return;
        }
        let chooser = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Open Red Request project".into()),
        });
        let generation = self.workspace_generation;
        cx.spawn_in(window, async move |owner, cx| {
            let result = chooser
                .await
                .context("Project selection was interrupted")
                .and_then(|result| result);
            let _ = owner.update_in(cx, |app, window, cx| {
                if app.workspace_generation != generation {
                    return;
                }
                match result {
                    Ok(Some(paths)) => {
                        if let Some(path) = paths.into_iter().next() {
                            let opened = app.switch_project(Some(path), window, cx);
                            app.report(opened, cx);
                        }
                    }
                    Ok(None) => {}
                    Err(error) => app.report(Err(error), cx),
                }
            });
        })
        .detach();
    }

    fn switch_project(
        &mut self,
        project: Option<PathBuf>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<()> {
        ensure!(
            self.cloud_task.is_none(),
            "Wait for the Cloud operation to finish"
        );
        if self.store.is_some() && self.project == project {
            return Ok(());
        }
        self.save_editor(cx)?;
        let start = Instant::now();
        let opened = self.runtime.block_on(open_workspace(project.as_deref()));
        self.developer.push(DeveloperEvent::operation(
            DeveloperSource::Reddb,
            "Open workspace",
            "Embedded RedDB · open workspace and read rr_native_workspace",
            start.elapsed(),
            opened.is_ok(),
        ));
        let (store, workspace) = opened?;
        self.save_task = None;
        self.store = Some(store);
        self.workspace = workspace;
        self.project = project;
        self.workspace_generation += 1;
        self.disconnect_cloud(window, cx);
        self.cloud_status.clear();
        self.responses.clear();
        self.collapsed.clear();
        self.sending = None;
        self.load_editor(
            self.workspace.data.requests.keys().next().copied(),
            window,
            cx,
        );
        self.page = Page::Requests;
        Ok(())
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

    fn confirm_remove_request(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(editor) = &self.current else { return };
        let id = editor.id;
        let generation = self.workspace_generation;
        let name = editor.name.read(cx).value();
        let answer = window.prompt(
            PromptLevel::Warning,
            "Delete request?",
            Some(&name),
            &["Delete", "Cancel"],
            cx,
        );
        cx.spawn_in(window, async move |owner, cx| {
            if answer.await == Ok(0) {
                let _ = owner.update_in(cx, |app, window, cx| {
                    if app.workspace_generation == generation
                        && app.current.as_ref().is_some_and(|editor| editor.id == id)
                    {
                        app.remove_request(window, cx);
                    }
                });
            }
        })
        .detach();
    }

    fn remove_request(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self.current.as_ref().map(|editor| editor.id) else {
            return;
        };
        let mut next = self.workspace.clone();
        next.data.requests.remove(&id);
        let result = self.persist(next);
        if result.is_ok() {
            self.responses.remove(&id);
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
            self.creating_collection = false;
        }
        self.report(result, cx);
    }

    /// Opens or closes the collection-name field; opening focuses it.
    fn set_creating_collection(
        &mut self,
        creating: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.creating_collection = creating;
        if creating {
            self.collection_name
                .read(cx)
                .focus_handle(cx)
                .focus(window, cx);
        } else {
            self.collection_name
                .update(cx, |field, cx| field.set_value("", window, cx));
        }
        cx.notify();
    }

    fn import_yaml(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let generation = self.workspace_generation;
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
                if app.cloud_task.is_some() || app.workspace_generation != generation {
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
        if self.sending.is_some() || self.current.is_none() || self.workspace_is_syncing() {
            return;
        }
        let start = Instant::now();
        let result = self.save_editor(cx);
        if result.is_err() {
            self.report(result, cx);
            return;
        }
        let editor = self.current.as_ref().expect("active request");
        let request = editor.request(cx);
        let sent = request.clone();
        let id = editor.id;
        let generation = self.workspace_generation;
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
        self.responses.remove(&id);
        self.response_path
            .update(cx, |field, cx| field.set_value("", window, cx));
        cx.spawn_in(window, async move |owner, cx| {
            let result = task
                .await
                .context("Request task stopped")
                .and_then(|result| result);
            let _ = owner.update_in(cx, |app, window, cx| {
                if app.workspace_generation != generation {
                    return;
                }
                app.sending = None;
                app.developer
                    .push(DeveloperEvent::http(&sent.method, &result, start.elapsed()));
                if app.workspace.data.requests.contains_key(&id) {
                    let tree = app.json_tree(id, &result, window, cx);
                    let text = result
                        .as_ref()
                        .map(|response| String::from_utf8_lossy(&response.body).into_owned().into())
                        .unwrap_or_default();
                    app.responses.insert(
                        id,
                        RequestResult {
                            request: sent,
                            result,
                            text,
                            tree,
                        },
                    );
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    /// Builds the DS JSON inspector for a response and mirrors its selection
    /// into the JSON pointer field used by "Save var".
    fn json_tree(
        &mut self,
        id: Uuid,
        result: &Result<Response>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<(
        Entity<reddb_design_system_gpui::data::JsonTree>,
        Subscription,
    )> {
        let value = result.as_ref().ok()?.json.as_ref()?;
        let tree = reddb_design_system_gpui::data::JsonTree::create(
            SharedString::from(format!("response-json-{id}")),
            "Response JSON",
            self.skin.clone(),
            value,
            cx,
        )
        .ok()?;
        let subscription = cx.subscribe_in(&tree, window, |app, tree, event, window, cx| {
            if !matches!(event, JsonTreeEvent::SelectedChange(_)) {
                return;
            }
            let Some(pointer) = tree.read(cx).selected_pointer(cx).map(str::to_owned) else {
                return;
            };
            if app.response_path.read(cx).value() != pointer {
                app.response_path
                    .update(cx, |field, cx| field.set_value(pointer, window, cx));
            }
        });
        Some((tree, subscription))
    }

    fn cloud_target(&self) -> Option<&Database> {
        self.cloud_connection.as_ref()?.target.as_ref()
    }

    fn change_database(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.cloud_task.is_some() {
            return;
        }
        if let Some(connection) = &mut self.cloud_connection {
            connection.target = None;
            connection.key = None;
        }
        self.cloud_picker
            .update(cx, |picker, cx| picker.clear_selection(window, cx));
        self.passphrase
            .update(cx, |field, cx| field.set_value("", window, cx));
        self.cloud_status.clear();
        cx.notify();
    }

    fn disconnect_cloud(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.workspace_is_syncing() {
            return;
        }
        self.cloud_task = None;
        self.cloud_connection = None;
        self.cloud_picker.update(cx, |picker, cx| {
            picker.set_state(PickerState::SignedOut, window, cx)
        });
        self.passphrase
            .update(cx, |field, cx| field.set_value("", window, cx));
        self.cloud_status = "Disconnected".into();
        cx.notify();
    }

    fn load_cloud(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let start = Instant::now();
        let existing = self
            .cloud_connection
            .as_ref()
            .map(|connection| connection.session.clone());
        let refreshing = existing.is_some();
        let (browser, browser_url) = tokio::sync::oneshot::channel();
        let task = self.runtime.spawn(async move {
            let session = match existing {
                Some(session) => {
                    drop(browser);
                    session
                }
                None => {
                    cloud::sign_in(Environment::Production, |url| {
                        browser.send(url).ok().context("Sign-in was canceled")
                    })
                    .await?
                }
            };
            let inventory = session.inventory().await;
            Ok::<_, anyhow::Error>((session, inventory))
        });
        let abort = AbortOnDrop(task.abort_handle());
        self.cloud_picker.update(cx, |picker, cx| {
            picker.set_state(PickerState::Loading, window, cx)
        });
        self.cloud_status = if refreshing {
            "Refreshing organizations and databases…"
        } else {
            "Complete sign-in in your browser."
        }
        .into();
        self.cloud_task = Some(cx.spawn_in(window, async move |owner, cx| {
            let _abort_on_drop = abort;
            if let Ok(url) = browser_url.await {
                let _ = cx.update(|_, cx| cx.open_url(url.as_str()));
            }
            let result = task
                .await
                .context("Cloud request was interrupted")
                .and_then(|result| result);
            let _ = owner.update_in(cx, |app, window, cx| {
                app.cloud_task = None;
                app.cloud_status.clear();
                let inventory = result.and_then(|(session, inventory)| {
                    app.cloud_connection = Some(CloudConnection {
                        session,
                        target: None,
                        key: None,
                    });
                    inventory
                });
                app.developer.push(DeveloperEvent::operation(
                    DeveloperSource::Reddb,
                    if refreshing {
                        "Cloud refresh"
                    } else {
                        "Cloud sign-in"
                    },
                    "RedDB Cloud · list available organizations and databases",
                    start.elapsed(),
                    inventory.is_ok(),
                ));
                let state = match inventory {
                    Ok(orgs) => PickerState::Ready(orgs),
                    Err(error) if error.is::<cloud::SessionExpired>() => {
                        app.disconnect_cloud(window, cx);
                        app.cloud_status = error.to_string();
                        return;
                    }
                    Err(error) => PickerState::Error(format!("{error:#}")),
                };
                app.cloud_picker
                    .update(cx, |picker, cx| picker.set_state(state, window, cx));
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
        let start = Instant::now();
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
                app.developer.push(DeveloperEvent::operation(
                    DeveloperSource::Reddb,
                    "Cloud sync",
                    "RedDB Cloud · synchronize encrypted workspace",
                    start.elapsed(),
                    result.is_ok(),
                ));
                match result {
                    Ok(()) => {
                        app.cloud_status = "Workspace synced".into();
                        if let Some(connection) = &mut app.cloud_connection {
                            connection.key = Some(passphrase);
                        }
                    }
                    Err(error) => {
                        if error.is::<cloud::SessionExpired>() {
                            app.disconnect_cloud(window, cx);
                        } else if let Some(connection) = &mut app.cloud_connection {
                            connection.key = None;
                        }
                        app.cloud_status = format!("{error:#}");
                    }
                }
                cx.notify();
            });
        }));
        cx.notify();
    }
}

struct AbortOnDrop(tokio::task::AbortHandle);

impl Drop for AbortOnDrop {
    fn drop(&mut self) {
        self.0.abort();
    }
}

async fn open_workspace(project: Option<&std::path::Path>) -> Result<(Store, LocalWorkspace)> {
    let path = model::storage_path(project)?;
    Store::open(&path)
        .await
        .with_context(|| format!("Open {}", path.display()))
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
    let start = Instant::now();
    let opened = runtime.block_on(open_workspace(project.as_deref()));
    let open_elapsed = start.elapsed();
    // Developer tools open dark, at Tiny density, with calm motion.
    application().with_assets(Assets).run(move |cx| {
        let skin = Appearance::initialize(cx, Scheme::Dark)
            .region(Some(Density::Tiny))
            .with_motion(MotionLevel::Calm);
        cx.bind_keys([
            KeyBinding::new("ctrl-enter", SendRequest, None),
            KeyBinding::new("cmd-enter", SendRequest, None),
            KeyBinding::new("ctrl-s", SaveRequest, None),
            KeyBinding::new("cmd-s", SaveRequest, None),
        ]);
        let bounds = Bounds::centered(None, size(px(1170.), px(820.)), cx);
        if let Err(error) = reddb_design_system_gpui::gpui::open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(760.), px(620.))),
                // The app draws its own title bar and window buttons (DS Navbar).
                titlebar: Some(TitlebarOptions {
                    title: Some("Red Request".into()),
                    appears_transparent: true,
                    ..Default::default()
                }),
                window_decorations: Some(WindowDecorations::Client),
                ..Default::default()
            },
            cx,
            |window, cx| {
                let desktop = cx.new(|cx| {
                    Desktop::new(skin, runtime, opened, open_elapsed, project, window, cx)
                });
                let owner = desktop.downgrade();
                window.on_window_should_close(cx, move |_, cx| {
                    owner
                        .update(cx, |app, cx| app.flush_before_close(cx))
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

/// The address bar's method choices: the standard methods, plus `custom` when the
/// open request uses another one.
fn method_options(custom: Option<&str>) -> Vec<SelectOption> {
    let custom = custom.filter(|method| !view::HTTP_METHODS.contains(method));
    view::HTTP_METHODS
        .iter()
        .copied()
        .chain(custom)
        .map(|method| {
            let option = SelectOption::new(method.to_owned(), method.to_owned());
            // The DS tints the value and rows with the method-pill mapping.
            match tones::method_series(method) {
                Some(series) => option.series(series),
                None => option,
            }
        })
        .collect()
}
