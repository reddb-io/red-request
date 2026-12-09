use std::{collections::BTreeMap, fs, path::Path};

use anyhow::{Context, Result, anyhow, bail};
use reddb_client::{
    Reddb,
    embedded::EmbeddedClient,
    types::{JsonValue, ValueOut},
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::secrets::Sealed;

const COLLECTION: &str = "rr_native_workspace";
const STATE: &str = "state";

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Workspace {
    pub requests: BTreeMap<Uuid, Request>,
    pub collections: BTreeMap<Uuid, String>,
    pub variables: BTreeMap<String, String>,
    pub secrets: BTreeMap<String, Sealed>,
}

#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LocalWorkspace {
    pub data: Workspace,
    pub sync_bases: BTreeMap<String, Workspace>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Request {
    pub collection: Option<Uuid>,
    pub name: String,
    pub method: String,
    pub url: String,
    pub headers: String,
    pub body: String,
    pub query: Vec<(String, String)>,
    pub variables: BTreeMap<String, String>,
    pub timeout_ms: u64,
    pub redirects: usize,
}

impl Default for Request {
    fn default() -> Self {
        Self {
            collection: None,
            name: "New request".into(),
            method: "GET".into(),
            url: String::new(),
            headers: String::new(),
            body: String::new(),
            query: Vec::new(),
            variables: BTreeMap::new(),
            timeout_ms: 30_000,
            redirects: 0,
        }
    }
}

pub struct Store(Reddb);

impl Store {
    pub async fn open(path: &Path) -> Result<Self> {
        fs::create_dir_all(path.parent().context("Database directory is missing")?)?;
        let client = Reddb::Embedded(EmbeddedClient::open(path.to_owned())?);
        if client
            .query("SELECT name FROM red.collections WHERE name = 'rr_native_workspace'")
            .await?
            .rows
            .is_empty()
        {
            client
                .query("CREATE KV rr_native_workspace")
                .await
                .context("Create local RedDB collection")?;
        }
        Ok(Self(client))
    }

    pub async fn load(&self) -> Result<LocalWorkspace> {
        let item = self.0.kv_collection(COLLECTION).get(STATE).await?;
        match item {
            Some(item) => match item.value {
                ValueOut::String(value) => Ok(serde_json::from_str(&value)?),
                _ => bail!("Invalid local Red Request workspace"),
            },
            None => Ok(LocalWorkspace::default()),
        }
    }

    pub async fn save(&self, workspace: &LocalWorkspace) -> Result<()> {
        self.0
            .kv_collection(COLLECTION)
            .set(STATE, JsonValue::String(serde_json::to_string(workspace)?))
            .await?;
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
        let store = Store::open(&path).await?;
        assert!(store.load().await? == LocalWorkspace::default());
        store.save(&workspace).await?;
        drop(store);
        assert!(Store::open(&path).await?.load().await? == workspace);
        Ok(())
    }
}
