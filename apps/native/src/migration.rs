use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result, bail, ensure};
use serde::Deserialize;
use uuid::Uuid;

use crate::model::{BodyKind, HttpField, LocalWorkspace, Request, RequestAuth};

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Collection {
    name: String,
    base_url: String,
    vars: BTreeMap<String, String>,
    default_headers: Vec<Entry>,
    default_profile_id: String,
    auth: Auth,
    cookie_jar: bool,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Auth {
    #[serde(rename = "type")]
    kind: String,
    token: String,
    username: String,
    password: String,
}

#[derive(Deserialize)]
struct Entry {
    name: String,
    #[serde(default)]
    value: String,
    #[serde(default = "enabled")]
    enabled: bool,
}

impl From<&Entry> for HttpField {
    fn from(entry: &Entry) -> Self {
        Self {
            name: entry.name.clone(),
            value: entry.value.clone(),
            enabled: entry.enabled,
        }
    }
}

fn enabled() -> bool {
    true
}

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct LegacyRequest {
    id: String,
    name: String,
    kind: String,
    method: String,
    url: String,
    headers: Vec<Entry>,
    disabled_inherited_headers: Vec<String>,
    query: Vec<Entry>,
    path_params: Vec<Entry>,
    body: Body,
    auth: Auth,
    scripts: Scripts,
    vars: BTreeMap<String, String>,
    profile_id: String,
    preset_name: String,
    folder: String,
    proxy: String,
    insecure: bool,
    timeout: Option<u64>,
    follow_redirects: Option<bool>,
    max_redirects: Option<usize>,
    retry: Retry,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Body {
    #[serde(rename = "type")]
    kind: String,
    content: String,
}

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Scripts {
    pre_request: String,
    post_response: String,
}

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Retry {
    max_attempts: u32,
}

pub struct Import {
    pub workspace: LocalWorkspace,
    pub requests: usize,
    pub skipped: Vec<String>,
}

pub fn import(root: &Path, existing: &LocalWorkspace) -> Result<Import> {
    ensure!(
        root.is_dir(),
        "The export path must be an existing directory"
    );
    let mut result = Import {
        workspace: existing.clone(),
        requests: 0,
        skipped: Vec::new(),
    };
    for collection_path in children(root)? {
        let metadata = collection_path.join("collection.yaml");
        if !metadata.is_file() {
            continue;
        }
        let directory = collection_path
            .file_name()
            .and_then(|value| value.to_str())
            .context("Invalid collection directory name")?;
        let collection: Collection = read_yaml(&metadata)?;
        let collection_id = Uuid::new_v5(
            &Uuid::NAMESPACE_URL,
            format!("red-request/legacy/{directory}").as_bytes(),
        );
        result
            .workspace
            .data
            .collections
            .entry(collection_id)
            .or_insert(collection.name.clone());
        let requests_path = collection_path.join("requests");
        if !requests_path.is_dir() {
            continue;
        }
        for request_path in children(&requests_path)? {
            if !request_path
                .extension()
                .is_some_and(|value| value == "yaml")
            {
                continue;
            }
            let request: LegacyRequest = read_yaml(&request_path)?;
            let id = Uuid::new_v5(&collection_id, request.id.as_bytes());
            if result.workspace.data.requests.contains_key(&id) {
                continue;
            }
            match convert(request, collection_id, &collection) {
                Ok(request) => {
                    result.workspace.data.requests.insert(id, request);
                    result.requests += 1;
                }
                Err(error) => result
                    .skipped
                    .push(format!("{} ({error})", request_path.display())),
            }
        }
    }
    Ok(result)
}

fn children(path: &Path) -> Result<Vec<PathBuf>> {
    let mut entries = fs::read_dir(path)?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<std::io::Result<Vec<_>>>()?;
    entries.sort();
    Ok(entries)
}

fn read_yaml<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T> {
    ensure!(
        fs::metadata(path)?.len() <= 4 * 1024 * 1024,
        "Export file exceeds 4 MiB: {}",
        path.display()
    );
    let bytes = fs::read(path)?;
    // Parse errors can include scalar contents, including a literal Authorization value.
    yaml_serde::from_slice(&bytes)
        .map_err(|_| anyhow::anyhow!("Invalid YAML export: {}", path.display()))
}

fn convert(legacy: LegacyRequest, id: Uuid, collection: &Collection) -> Result<Request> {
    ensure!(!legacy.id.is_empty(), "missing request ID");
    ensure!(
        matches!(legacy.kind.as_str(), "" | "http"),
        "protocol requires the legacy client"
    );
    ensure!(
        !collection.cookie_jar
            && legacy.profile_id.is_empty()
            && collection.default_profile_id.is_empty()
            && legacy.preset_name.is_empty(),
        "cookies or profiles require the legacy client"
    );
    ensure!(
        legacy.folder.is_empty(),
        "folder inheritance requires the legacy client"
    );
    ensure!(
        legacy.scripts.pre_request.is_empty() && legacy.scripts.post_response.is_empty(),
        "scripts require the legacy client"
    );
    ensure!(
        legacy.proxy.is_empty() && !legacy.insecure && legacy.retry.max_attempts == 0,
        "network configuration requires the legacy client"
    );
    let header_overridden = |name: &str| {
        legacy
            .headers
            .iter()
            .any(|entry| entry.name.eq_ignore_ascii_case(name))
            || legacy
                .disabled_inherited_headers
                .iter()
                .any(|entry| entry.eq_ignore_ascii_case(name))
    };
    let mut headers: Vec<_> = collection
        .default_headers
        .iter()
        .filter(|entry| !header_overridden(&entry.name))
        .chain(&legacy.headers)
        .filter(|entry| !entry.name.trim().is_empty())
        .map(HttpField::from)
        .collect();
    let auth = if matches!(legacy.auth.kind.as_str(), "" | "inherit") {
        &collection.auth
    } else {
        &legacy.auth
    };
    let auth = match auth.kind.as_str() {
        "" | "none" | "inherit" => RequestAuth::None,
        "bearer" => RequestAuth::Bearer {
            token: auth.token.clone(),
        },
        "basic" => RequestAuth::Basic {
            username: auth.username.clone(),
            password: auth.password.clone(),
        },
        _ => bail!("authentication configuration requires the legacy client"),
    };

    let body_kind = match legacy.body.kind.as_str() {
        "" | "none" => BodyKind::None,
        "raw" | "text" => BodyKind::Raw,
        "json" => BodyKind::Json,
        "xml" => BodyKind::Xml,
        _ => bail!("body type requires the legacy client"),
    };
    if body_kind == BodyKind::Raw
        && !headers
            .iter()
            .any(|header| header.enabled && header.name.eq_ignore_ascii_case("content-type"))
    {
        headers.push(HttpField::new("Content-Type", "text/plain"));
    }

    let mut variables = collection.vars.clone();
    variables.extend(legacy.vars);
    let url = if !collection.base_url.is_empty() && legacy.url.starts_with('/') {
        format!(
            "{}{}",
            collection.base_url.trim_end_matches('/'),
            legacy.url
        )
    } else {
        legacy.url
    };
    Ok(Request {
        collection: Some(id),
        name: legacy.name,
        method: if legacy.method.is_empty() {
            "GET".into()
        } else {
            legacy.method
        },
        url,
        headers,
        body: legacy.body.content,
        body_kind: Some(body_kind),
        query: legacy.query.iter().map(HttpField::from).collect(),
        path: legacy
            .path_params
            .into_iter()
            .filter(|entry| entry.enabled)
            .map(|entry| (entry.name, entry.value))
            .collect(),
        auth,
        variables,
        timeout_ms: legacy.timeout.unwrap_or(30_000),
        redirects: if legacy.follow_redirects.unwrap_or(true) {
            legacy.max_redirects.unwrap_or(5)
        } else {
            0
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn imports_export_tree_and_preserves_local_edits_on_retry() -> Result<()> {
        let folder = tempfile::tempdir()?;
        let collection = folder.path().join("api");
        fs::create_dir_all(collection.join("requests"))?;
        fs::write(
            collection.join("collection.yaml"),
            "name: API\nbaseUrl: http://127.0.0.1\nvars:\n  key: value\n",
        )?;
        fs::write(
            collection.join("requests/one.yaml"),
            "id: one\nname: One\nmethod: POST\nurl: /v1\nbody:\n  type: json\n  content: '{}'\n",
        )?;
        fs::write(
            collection.join("requests/two.yaml"),
            "id: two\nkind: grpc\n",
        )?;
        let mut imported = import(folder.path(), &LocalWorkspace::default())?;
        assert_eq!(imported.requests, 1);
        assert_eq!(imported.skipped.len(), 1);
        let request = imported
            .workspace
            .data
            .requests
            .values_mut()
            .next()
            .unwrap();
        assert_eq!(request.url, "http://127.0.0.1/v1");
        assert_eq!(request.body_kind, Some(BodyKind::Json));
        request.name = "Edited".into();
        let retry = import(folder.path(), &imported.workspace)?;
        assert!(retry.workspace == imported.workspace);
        Ok(())
    }

    #[tokio::test]
    async fn invalid_file_late_in_an_import_does_not_change_the_saved_workspace() -> Result<()> {
        use crate::model::{Store, storage_path};

        let project = tempfile::tempdir()?;
        let path = storage_path(Some(project.path()))?;
        let (mut store, mut existing) = Store::open(&path).await?;
        existing
            .data
            .requests
            .insert(Uuid::new_v4(), Request::default());
        store.save(&existing).await?;

        let export = tempfile::tempdir()?;
        let collection = export.path().join("api");
        fs::create_dir_all(collection.join("requests"))?;
        fs::write(collection.join("collection.yaml"), "name: API\n")?;
        fs::write(
            collection.join("requests/a.yaml"),
            "id: a\nname: First\nurl: https://example.test\n",
        )?;
        fs::write(collection.join("requests/b.yaml"), "id: [invalid\n")?;
        assert!(import(export.path(), &existing).is_err());
        drop(store);
        let (_, reopened) = Store::open(&path).await?;
        assert!(reopened == existing);
        Ok(())
    }
}
