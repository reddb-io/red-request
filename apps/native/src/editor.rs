use std::collections::BTreeMap;

use red_request_native::model::{BodyKind, HttpField, Request, RequestAuth, path_parameters};
use reddb_design_system_gpui::gpui::component::input::{EditorState, InputState};
use reddb_design_system_gpui::gpui::*;
use uuid::Uuid;

use super::Desktop;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum RequestTab {
    #[default]
    Params,
    Headers,
    Body,
    Auth,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum FieldList {
    Query,
    Headers,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum AuthMode {
    None,
    Bearer,
    Basic,
}

pub(super) struct FieldEditor {
    pub(super) id: Uuid,
    pub(super) name: Entity<InputState>,
    pub(super) value: Entity<InputState>,
    pub(super) enabled: bool,
    _subscriptions: [Subscription; 2],
}

impl FieldEditor {
    pub(super) fn new(field: &HttpField, window: &mut Window, cx: &mut Context<Desktop>) -> Self {
        let name = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(field.name.as_str())
                .placeholder("Name")
        });
        let value = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(field.value.as_str())
                .placeholder("Value")
        });
        Self {
            _subscriptions: [watch(&name, cx), watch(&value, cx)],
            id: Uuid::new_v4(),
            name,
            value,
            enabled: field.enabled,
        }
    }

    fn value(&self, cx: &App) -> HttpField {
        HttpField {
            name: self.name.read(cx).value().to_string(),
            value: self.value.read(cx).value().to_string(),
            enabled: self.enabled,
        }
    }
}

pub(super) struct PathEditor {
    pub(super) value: Entity<InputState>,
    _subscription: Subscription,
}

pub(super) struct RequestEditor {
    pub(super) id: Uuid,
    pub(super) name: Entity<InputState>,
    pub(super) method: String,
    pub(super) url: Entity<InputState>,
    pub(super) body: Entity<EditorState>,
    pub(super) body_kind: BodyKind,
    pub(super) headers: Vec<FieldEditor>,
    pub(super) query: Vec<FieldEditor>,
    pub(super) path: BTreeMap<String, PathEditor>,
    pub(super) auth_mode: AuthMode,
    pub(super) auth_token: Entity<InputState>,
    pub(super) auth_username: Entity<InputState>,
    pub(super) auth_password: Entity<InputState>,
    original: Request,
    _subscriptions: [Subscription; 6],
}

impl RequestEditor {
    pub(super) fn new(
        id: Uuid,
        request: &Request,
        window: &mut Window,
        cx: &mut Context<Desktop>,
    ) -> Self {
        let name = cx.new(|cx| InputState::new(window, cx).default_value(request.name.as_str()));
        let url = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(request.url.as_str())
                .placeholder("https://{{host}}/users/:id")
        });
        let body = cx.new(|cx| {
            EditorState::new(window, cx)
                .language("json")
                .folding(false)
                .default_value(request.body.as_str())
        });
        let (auth_mode, token, username, password) = match &request.auth {
            RequestAuth::Bearer { token } => (AuthMode::Bearer, token.as_str(), "", ""),
            RequestAuth::Basic { username, password } => {
                (AuthMode::Basic, "", username.as_str(), password.as_str())
            }
            RequestAuth::None => (AuthMode::None, "", "", ""),
        };
        let auth_token = cx.new(|cx| {
            InputState::new(window, cx)
                .masked(true)
                .default_value(token)
                .placeholder("{{token}}")
        });
        let auth_username = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(username)
                .placeholder("Username")
        });
        let auth_password = cx.new(|cx| {
            InputState::new(window, cx)
                .masked(true)
                .default_value(password)
                .placeholder("{{password}}")
        });
        let mut editor = Self {
            _subscriptions: [
                watch(&name, cx),
                watch(&url, cx),
                watch(&body, cx),
                watch(&auth_token, cx),
                watch(&auth_username, cx),
                watch(&auth_password, cx),
            ],
            id,
            name,
            method: request.method.clone(),
            url,
            body,
            body_kind: request.body_kind.unwrap_or(if request.body.is_empty() {
                BodyKind::None
            } else {
                BodyKind::Raw
            }),
            headers: request
                .headers
                .iter()
                .map(|field| FieldEditor::new(field, window, cx))
                .collect(),
            query: request
                .query
                .iter()
                .map(|field| FieldEditor::new(field, window, cx))
                .collect(),
            path: BTreeMap::new(),
            auth_mode,
            auth_token,
            auth_username,
            auth_password,
            original: request.clone(),
        };
        for (name, previous) in &request.path {
            editor
                .path
                .insert(name.clone(), path_field(previous, window, cx));
        }
        editor.refresh_path(window, cx);
        editor
    }

    pub(super) fn refresh_path(&mut self, window: &mut Window, cx: &mut Context<Desktop>) {
        let url = self.url.read(cx).value();
        for name in path_parameters(&url) {
            self.path
                .entry(name.into())
                .or_insert_with(|| path_field("", window, cx));
        }
    }

    pub(super) fn fields(&self, group: FieldList) -> &[FieldEditor] {
        match group {
            FieldList::Query => &self.query,
            FieldList::Headers => &self.headers,
        }
    }

    pub(super) fn fields_mut(&mut self, group: FieldList) -> &mut Vec<FieldEditor> {
        match group {
            FieldList::Query => &mut self.query,
            FieldList::Headers => &mut self.headers,
        }
    }

    pub(super) fn request(&self, cx: &App) -> Request {
        let original_body_kind =
            self.original
                .body_kind
                .unwrap_or(if self.original.body.is_empty() {
                    BodyKind::None
                } else {
                    BodyKind::Raw
                });
        let auth = match self.auth_mode {
            AuthMode::None => RequestAuth::None,
            AuthMode::Bearer => RequestAuth::Bearer {
                token: self.auth_token.read(cx).value().to_string(),
            },
            AuthMode::Basic => RequestAuth::Basic {
                username: self.auth_username.read(cx).value().to_string(),
                password: self.auth_password.read(cx).value().to_string(),
            },
        };
        Request {
            name: self.name.read(cx).value().to_string(),
            method: self.method.clone(),
            url: self.url.read(cx).value().to_string(),
            headers: read_fields(&self.headers, cx),
            query: read_fields(&self.query, cx),
            path: self
                .path
                .iter()
                .filter_map(|(name, field)| {
                    let value = field.value.read(cx).value();
                    (!value.is_empty()).then(|| (name.clone(), value.to_string()))
                })
                .collect(),
            body: self.body.read(cx).value().to_string(),
            body_kind: if self.body_kind == original_body_kind {
                self.original.body_kind
            } else {
                Some(self.body_kind)
            },
            auth,
            ..self.original.clone()
        }
    }
}

fn path_field(initial: &str, window: &mut Window, cx: &mut Context<Desktop>) -> PathEditor {
    let value = cx.new(|cx| {
        InputState::new(window, cx)
            .default_value(initial)
            .placeholder("Value")
    });
    PathEditor {
        _subscription: watch(&value, cx),
        value,
    }
}

fn read_fields(fields: &[FieldEditor], cx: &App) -> Vec<HttpField> {
    fields
        .iter()
        .map(|field| field.value(cx))
        .filter(|field| !field.name.is_empty() || !field.value.is_empty())
        .collect()
}

fn watch<T: 'static>(entity: &Entity<T>, cx: &mut Context<Desktop>) -> Subscription {
    cx.observe(entity, |app, _, cx| app.schedule_save(cx))
}
