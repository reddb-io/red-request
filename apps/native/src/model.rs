use std::{collections::BTreeMap, fs, path::Path};

use anyhow::{Context, Result, anyhow, bail, ensure};
use base64::{Engine, engine::general_purpose::STANDARD};
use reddb_client::{
    Reddb,
    embedded::EmbeddedClient,
    types::{JsonValue, ValueOut},
};
use serde::{Deserialize, Deserializer, Serialize};
use uuid::Uuid;

use crate::secrets::Sealed;

const COLLECTION: &str = "rr_native_workspace";
const STATE: &str = "state";
const STATE_ENCODING: &str = "rr-workspace:1:";

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Workspace {
    pub requests: BTreeMap<Uuid, Request>,
    pub collections: BTreeMap<Uuid, String>,
    pub variables: BTreeMap<String, String>,
    pub secrets: BTreeMap<String, Sealed>,
}

#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LocalWorkspace {
    pub data: Workspace,
    #[serde(default)]
    pub sync_bases: BTreeMap<String, Workspace>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HttpField {
    pub name: String,
    pub value: String,
    pub enabled: bool,
}

impl HttpField {
    pub fn new(name: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            value: value.into(),
            enabled: true,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BodyKind {
    None,
    Json,
    #[default]
    Raw,
    Xml,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum RequestAuth {
    #[default]
    None,
    Bearer {
        token: String,
    },
    Basic {
        username: String,
        password: String,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub collection: Option<Uuid>,
    pub name: String,
    pub method: String,
    pub url: String,
    #[serde(deserialize_with = "read_headers")]
    pub headers: Vec<HttpField>,
    pub body: String,
    // Missing in early native files. In that format a nonempty body was raw.
    pub body_kind: Option<BodyKind>,
    #[serde(default, deserialize_with = "read_query")]
    pub query: Vec<HttpField>,
    #[serde(default)]
    pub path: BTreeMap<String, String>,
    #[serde(default)]
    pub auth: RequestAuth,
    #[serde(default)]
    pub variables: BTreeMap<String, String>,
    #[serde(default = "default_timeout_ms")]
    pub timeout_ms: u64,
    #[serde(default)]
    pub redirects: usize,
}

fn default_timeout_ms() -> u64 {
    30_000
}

impl Default for Request {
    fn default() -> Self {
        Self {
            collection: None,
            name: "New request".into(),
            method: "GET".into(),
            url: String::new(),
            headers: Vec::new(),
            body: String::new(),
            body_kind: None,
            query: Vec::new(),
            path: BTreeMap::new(),
            auth: RequestAuth::None,
            variables: BTreeMap::new(),
            timeout_ms: default_timeout_ms(),
            redirects: 0,
        }
    }
}

fn read_headers<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec<HttpField>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Headers {
        Rows(Vec<HttpField>),
        Text(String),
    }
    Ok(match Headers::deserialize(deserializer)? {
        Headers::Rows(rows) => rows,
        Headers::Text(text) => text
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(|line| match line.split_once(':') {
                Some((name, value)) => HttpField::new(name.trim(), value.trim()),
                None => HttpField::new(line.trim(), ""),
            })
            .collect(),
    })
}

fn read_query<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec<HttpField>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Query {
        Rows(Vec<HttpField>),
        Pairs(Vec<(String, String)>),
    }
    Ok(match Query::deserialize(deserializer)? {
        Query::Rows(rows) => rows,
        Query::Pairs(pairs) => pairs
            .into_iter()
            .map(|(name, value)| HttpField::new(name, value))
            .collect(),
    })
}

pub fn path_parameters(url: &str) -> impl Iterator<Item = &str> {
    let url = url.split(['?', '#']).next().unwrap_or_default();
    let path = url.split_once("://").map_or(url, |(_, rest)| {
        rest.split_once('/').map_or("", |(_, path)| path)
    });
    path.split('/')
        .filter_map(|segment| segment.strip_prefix(':'))
        .filter(|name| {
            !name.is_empty()
                && name
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || b"-_".contains(&byte))
        })
}

pub struct Store(Reddb);

impl Store {
    pub async fn open(path: &Path) -> Result<(Self, LocalWorkspace)> {
        fs::create_dir_all(path.parent().context("Database directory is missing")?)?;
        let exists = match fs::metadata(path) {
            Ok(metadata) => {
                ensure!(
                    metadata.is_file() && metadata.len() > 0,
                    "Existing local database is empty or is not a file"
                );
                true
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => false,
            Err(error) => return Err(error).context("Inspect local database"),
        };
        let client = Reddb::Embedded(EmbeddedClient::open(path.to_owned())?);
        if client
            .query("SELECT name FROM red.collections WHERE name = 'rr_native_workspace'")
            .await?
            .rows
            .is_empty()
        {
            ensure!(
                !exists,
                "Existing local database has no Red Request workspace collection"
            );
            client
                .query("CREATE KV rr_native_workspace")
                .await
                .context("Create local RedDB collection")?;
        }
        let store = Self(client);
        let workspace = store.load().await?;
        Ok((store, workspace))
    }

    pub async fn load(&self) -> Result<LocalWorkspace> {
        let result = self.0.query("KV GET rr_native_workspace.'state'").await?;
        let [row] = result.rows.as_slice() else {
            bail!("Unexpected response while reading the local workspace");
        };
        let field = |name| {
            row.iter()
                .find(|(key, _)| key == name)
                .map(|(_, value)| value)
        };
        match (field("rid"), field("value")) {
            (Some(ValueOut::Null), Some(ValueOut::Null)) => Ok(LocalWorkspace::default()),
            (Some(id), Some(ValueOut::String(value))) if *id != ValueOut::Null => {
                if let Some(encoded) = value.strip_prefix(STATE_ENCODING) {
                    let serialized = STANDARD
                        .decode(encoded)
                        .context("Invalid local workspace encoding")?;
                    serde_json::from_slice(&serialized)
                        .context("Invalid local Red Request workspace")
                } else {
                    serde_json::from_str(value).context("Invalid local Red Request workspace")
                }
            }
            _ => bail!("Unexpected response while reading the local workspace"),
        }
    }

    pub async fn save(&mut self, workspace: &LocalWorkspace) -> Result<()> {
        // KV PUT turns strings into RQL literals, whose parser interprets JSON
        // backslash escapes before writing. Keep the envelope in an escape-free alphabet.
        let value = format!(
            "{STATE_ENCODING}{}",
            STANDARD.encode(serde_json::to_vec(workspace)?)
        );
        let result = self
            .0
            .kv_collection(COLLECTION)
            .set(STATE, JsonValue::String(value))
            .await?;
        ensure!(
            result.affected == 1,
            "RedDB did not confirm the local workspace write"
        );
        Ok(())
    }
}

pub fn storage_path(project: Option<&Path>) -> Result<std::path::PathBuf> {
    let root = match project {
        Some(path) if path.is_dir() => path.join(".red").join("request"),
        Some(_) => bail!("The project path must be an existing directory"),
        None => directories::BaseDirs::new()
            .ok_or_else(|| anyhow!("Could not locate the home directory"))?
            .home_dir()
            .join(".red")
            .join("request"),
    };
    // A separate DB keeps the old application's data available during the port.
    Ok(root.join("native.rdb"))
}

pub fn interpolate(value: &str, variables: &BTreeMap<String, String>) -> Result<String> {
    let mut rest = value;
    let mut result = String::with_capacity(value.len());
    while let Some((before, after_open)) = rest.split_once("{{") {
        result.push_str(before);
        let (name, after_close) = after_open.split_once("}}").context("Unclosed variable")?;
        let name = name.trim();
        result.push_str(
            variables
                .get(name)
                .with_context(|| format!("Unknown variable {name}"))?,
        );
        rest = after_close;
    }
    result.push_str(rest);
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_http_fields_written_by_the_first_native_preview() -> Result<()> {
        let request: Request = serde_json::from_str(
            r#"{
            "name": "Old request",
            "method": "GET",
            "url": "https://example.test",
            "headers": "Accept: application/json\nX-Label: a:b",
            "query": [["page", "2"], ["page", "3"]],
            "body": "plain content"
        }"#,
        )?;
        assert_eq!(
            request.headers,
            [
                HttpField::new("Accept", "application/json"),
                HttpField::new("X-Label", "a:b")
            ]
        );
        assert_eq!(
            request.query,
            [HttpField::new("page", "2"), HttpField::new("page", "3")]
        );
        assert_eq!(request.body, "plain content");
        assert_eq!(request.body_kind, None);
        assert_eq!(
            serde_json::from_str::<Request>(&serde_json::to_string(&request)?)?,
            request
        );
        Ok(())
    }

    #[tokio::test]
    async fn saves_and_reopens_native_database() -> Result<()> {
        let folder = tempfile::tempdir()?;
        let path = storage_path(Some(folder.path()))?;
        let mut workspace = LocalWorkspace::default();
        workspace
            .data
            .requests
            .insert(Uuid::new_v4(), Request::default());
        workspace
            .data
            .variables
            .insert("base".into(), "http://localhost".into());
        let (mut store, loaded) = Store::open(&path).await?;
        assert!(loaded == LocalWorkspace::default());
        store.save(&workspace).await?;
        drop(store);
        assert!(Store::open(&path).await?.1 == workspace);
        Ok(())
    }

    #[tokio::test]
    async fn an_incomplete_snapshot_cannot_open_as_an_empty_workspace() -> Result<()> {
        let directory = tempfile::tempdir()?;
        let path = storage_path(Some(directory.path()))?;
        let (store, _) = Store::open(&path).await?;
        let incomplete = r#"{"data":{"collections":{},"variables":{},"secrets":{}}}"#;
        store
            .0
            .kv_collection(COLLECTION)
            .set(STATE, JsonValue::String(incomplete.into()))
            .await?;
        drop(store);
        for _ in 0..2 {
            assert!(Store::open(&path).await.is_err());
        }
        let reader = Reddb::Embedded(EmbeddedClient::open(path)?);
        let entry = reader
            .kv_collection(COLLECTION)
            .get(STATE)
            .await?
            .context("Fixture snapshot disappeared")?;
        assert_eq!(entry.value, ValueOut::String(incomplete.into()));
        Ok(())
    }

    #[tokio::test]
    async fn existing_plain_json_snapshot_is_read_and_upgrades_on_save() -> Result<()> {
        let directory = tempfile::tempdir()?;
        let path = storage_path(Some(directory.path()))?;
        let (store, _) = Store::open(&path).await?;
        let request = Uuid::from_u128(11);
        let old = serde_json::json!({
            "data": {
                "requests": {(request.to_string()): {
                    "name": "Saved before the update", "method": "POST",
                    "url": "https://example.test", "headers": "Accept: text/plain",
                    "body": "first preview"
                }},
                "collections": {}, "variables": {}, "secrets": {}
            },
            "sync_bases": {}
        });
        store
            .0
            .kv_collection(COLLECTION)
            .set(STATE, JsonValue::String(old.to_string()))
            .await?;
        drop(store);

        let (mut store, workspace) = Store::open(&path).await?;
        assert_eq!(
            workspace.data.requests[&request].name,
            "Saved before the update"
        );
        assert_eq!(workspace.data.requests[&request].timeout_ms, 30_000);
        store.save(&workspace).await?;
        let entry = store
            .0
            .kv_collection(COLLECTION)
            .get(STATE)
            .await?
            .context("Upgrade lost the stored state")?;
        assert!(
            matches!(entry.value, ValueOut::String(value) if value.starts_with(STATE_ENCODING))
        );
        assert!(store.load().await? == workspace);
        Ok(())
    }
}
