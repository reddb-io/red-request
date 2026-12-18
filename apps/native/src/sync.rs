use std::{
    collections::{BTreeMap, BTreeSet},
    time::Duration,
};

use anyhow::{Context, Result, bail, ensure};
use reddb_client::{
    params::Value,
    redwire::RedWireClient,
    types::{QueryResult, ValueOut},
};
use serde::{Deserialize, Serialize};
use tokio::time::timeout;
use uuid::Uuid;
use zeroize::Zeroizing;

use crate::{
    model::{LocalWorkspace, Request, Workspace},
    secrets::{self, Sealed},
};

const TABLE: &str = "rr_native_sync_v1";
const MAX_PAYLOAD: usize = 1024 * 1024;

#[derive(Default, PartialEq, Serialize, Deserialize)]
struct PortableWorkspace {
    requests: BTreeMap<Uuid, Request>,
    collections: BTreeMap<Uuid, String>,
    variables: BTreeMap<String, String>,
    secrets: BTreeMap<String, String>,
}

impl Drop for PortableWorkspace {
    fn drop(&mut self) {
        use zeroize::Zeroize as _;
        for value in self.secrets.values_mut() {
            value.zeroize();
        }
    }
}

#[derive(Serialize, Deserialize)]
struct Snapshot {
    salt: [u8; 16],
    sealed: Sealed,
}

trait SyncDatabase {
    async fn statement(
        &mut self,
        sql: &str,
        params: &[Value],
    ) -> reddb_client::error::Result<QueryResult>;
}

impl SyncDatabase for RedWireClient {
    async fn statement(
        &mut self,
        sql: &str,
        params: &[Value],
    ) -> reddb_client::error::Result<QueryResult> {
        if params.is_empty() {
            self.query(sql).await
        } else {
            self.query_with(sql, params).await
        }
    }
}

pub async fn synchronize(
    connection: &mut RedWireClient,
    target: &str,
    passphrase: Zeroizing<String>,
    workspace: LocalWorkspace,
) -> Result<LocalWorkspace> {
    timeout(
        Duration::from_secs(35),
        sync(connection, target, &passphrase, workspace),
    )
    .await
    .context("Sync timed out. Your local workspace is still available.")?
}

async fn sync(
    database: &mut impl SyncDatabase,
    target: &str,
    passphrase: &str,
    mut local: LocalWorkspace,
) -> Result<LocalWorkspace> {
    ensure!(
        passphrase.chars().count() >= 12,
        "Use a sync passphrase of at least 12 characters"
    );
    database
        .statement(
            &format!(
                "CREATE TABLE IF NOT EXISTS {TABLE} (revision INTEGER PRIMARY KEY, payload TEXT)"
            ),
            &[],
        )
        .await
        .context("Could not prepare sync storage in the selected database")?;

    let head = database
        .statement(
            &format!("SELECT revision, payload FROM {TABLE} ORDER BY revision DESC LIMIT 1"),
            &[],
        )
        .await?;
    let (revision, snapshot) = match head.rows.first().map(Vec::as_slice) {
        Some(
            [
                (_, ValueOut::Integer(revision)),
                (_, ValueOut::String(payload)),
            ],
        ) => {
            ensure!(
                payload.len() <= 2 * MAX_PAYLOAD,
                "Remote snapshot is too large"
            );
            (*revision, Some(serde_json::from_str::<Snapshot>(payload)?))
        }
        None => (0, None),
        _ => bail!("The selected database returned an invalid sync revision"),
    };
    let salt = match snapshot.as_ref() {
        Some(snapshot) => snapshot.salt,
        None => secrets::random()?,
    };
    let key = secrets::sync_key(passphrase, &salt)?;
    let associated_data = |revision| format!("red-request/sync/v1/{target}/{revision}");
    let remote: Option<PortableWorkspace> = snapshot
        .as_ref()
        .map(|snapshot| {
            let plaintext =
                secrets::decrypt(&key, &snapshot.sealed, associated_data(revision).as_bytes())
                    .context("Could not unlock the snapshot. Check your sync passphrase.")?;
            serde_json::from_slice(&plaintext).context("Invalid or unsupported workspace in Cloud")
        })
        .transpose()?;

    let current = portable(&local.data)?;
    let baseline = local
        .sync_bases
        .get(target)
        .map(portable)
        .transpose()?
        .unwrap_or_default();
    let merged = match &remote {
        Some(remote) => merge(&baseline, &current, remote)?,
        None => current,
    };
    let merged_local = for_local(&merged, &local.data)?;
    if remote.as_ref() != Some(&merged) {
        let new_revision = revision.checked_add(1).context("Invalid sync revision")?;
        let plaintext = Zeroizing::new(serde_json::to_vec(&merged)?);
        ensure!(
            plaintext.len() <= MAX_PAYLOAD,
            "This workspace exceeds the 1 MiB sync limit"
        );
        let sealed = secrets::encrypt(&key, &plaintext, associated_data(new_revision).as_bytes())?;
        let payload = serde_json::to_string(&Snapshot { salt, sealed })?;
        // An atomic primary key insert lets exactly one writer publish this revision.
        // Retaining earlier revisions also keeps a failed local write safe to retry.
        let result = database
            .statement(
                &format!("INSERT INTO {TABLE} (revision, payload) VALUES ($1, $2)"),
                &[Value::Int(new_revision), Value::Text(payload)],
            )
            .await
            .context("Could not publish the revision. If another device synced, retry.")?;
        ensure!(result.affected == 1, "Sync revision was not published");
    }

    local
        .sync_bases
        .insert(target.to_owned(), merged_local.clone());
    local.data = merged_local;
    Ok(local)
}

fn portable(workspace: &Workspace) -> Result<PortableWorkspace> {
    let mut portable = PortableWorkspace {
        requests: workspace.requests.clone(),
        collections: workspace.collections.clone(),
        variables: workspace.variables.clone(),
        secrets: BTreeMap::new(),
    };
    if !workspace.secrets.is_empty() {
        let key = secrets::local_key(false)?;
        for (name, sealed) in &workspace.secrets {
            let bytes = secrets::decrypt(&key, sealed, name.as_bytes())?;
            portable
                .secrets
                .insert(name.clone(), str::from_utf8(&bytes)?.to_owned());
        }
    }
    Ok(portable)
}

fn for_local(portable: &PortableWorkspace, previous: &Workspace) -> Result<Workspace> {
    let mut workspace = Workspace {
        requests: portable.requests.clone(),
        collections: portable.collections.clone(),
        variables: portable.variables.clone(),
        ..Default::default()
    };
    if !portable.secrets.is_empty() {
        let key = secrets::local_key(previous.secrets.is_empty())?;
        for (name, value) in &portable.secrets {
            let existing = previous.secrets.get(name).filter(|sealed| {
                secrets::decrypt(&key, sealed, name.as_bytes())
                    .is_ok_and(|bytes| *bytes == value.as_bytes())
            });
            let sealed = match existing {
                Some(sealed) => sealed.clone(),
                None => secrets::encrypt(&key, value.as_bytes(), name.as_bytes())?,
            };
            workspace.secrets.insert(name.clone(), sealed);
        }
    }
    Ok(workspace)
}

fn merge(
    base: &PortableWorkspace,
    local: &PortableWorkspace,
    remote: &PortableWorkspace,
) -> Result<PortableWorkspace> {
    Ok(PortableWorkspace {
        requests: merge_map("request", &base.requests, &local.requests, &remote.requests)?,
        collections: merge_map(
            "collection",
            &base.collections,
            &local.collections,
            &remote.collections,
        )?,
        variables: merge_map(
            "variable",
            &base.variables,
            &local.variables,
            &remote.variables,
        )?,
        secrets: merge_map("secret", &base.secrets, &local.secrets, &remote.secrets)?,
    })
}

fn merge_map<K: Ord + Clone + std::fmt::Display, V: Clone + PartialEq>(
    label: &str,
    base: &BTreeMap<K, V>,
    local: &BTreeMap<K, V>,
    remote: &BTreeMap<K, V>,
) -> Result<BTreeMap<K, V>> {
    let mut merged = BTreeMap::new();
    for key in base
        .keys()
        .chain(local.keys())
        .chain(remote.keys())
        .collect::<BTreeSet<_>>()
    {
        let (before, here, there) = (base.get(key), local.get(key), remote.get(key));
        let value = if here == there || there == before {
            here
        } else if here == before {
            there
        } else {
            bail!(
                "Sync conflict for {label} {key}. Resolve the edits on both devices, then retry."
            );
        };
        if let Some(value) = value {
            merged.insert(key.clone(), value.clone());
        }
    }
    Ok(merged)
}

#[cfg(test)]
mod tests {
    use super::*;
    use reddb_client::Reddb;

    struct LosePublishReply<'a>(&'a mut Reddb);

    impl SyncDatabase for LosePublishReply<'_> {
        async fn statement(
            &mut self,
            sql: &str,
            params: &[Value],
        ) -> reddb_client::error::Result<QueryResult> {
            let response = self.0.query_with(sql, params).await?;
            if sql.starts_with("INSERT") {
                return Err(reddb_client::error::ClientError::new(
                    reddb_client::error::ErrorCode::IoError,
                    "Simulated failure after durable publish",
                ));
            }
            Ok(response)
        }
    }

    impl SyncDatabase for Reddb {
        async fn statement(
            &mut self,
            sql: &str,
            params: &[Value],
        ) -> reddb_client::error::Result<QueryResult> {
            self.query_with(sql, params).await
        }
    }

    #[tokio::test]
    async fn sync_merges_updates_and_rejects_wrong_key_or_conflicts() -> Result<()> {
        let mut database = Reddb::connect("memory://").await?;
        let mut first = LocalWorkspace::default();
        let request_id = Uuid::new_v4();
        first.data.requests.insert(request_id, Request::default());
        let first = sync(&mut database, "test-db", "good passphrase", first).await?;
        assert!(
            sync(
                &mut database,
                "test-db",
                "wrong passphrase",
                LocalWorkspace::default()
            )
            .await
            .is_err()
        );
        let mut second = sync(
            &mut database,
            "test-db",
            "good passphrase",
            LocalWorkspace::default(),
        )
        .await?;
        assert_eq!(first.data, second.data);
        second.data.variables.insert("base".into(), "new".into());
        let second = sync(&mut database, "test-db", "good passphrase", second).await?;

        let mut first = first;
        first.data.requests.remove(&request_id);
        let first = sync(&mut database, "test-db", "good passphrase", first).await?;
        assert!(first.data.requests.is_empty());
        assert_eq!(
            first.data.variables.get("base").map(String::as_str),
            Some("new")
        );
        assert_eq!(second.data.variables, first.data.variables);
        let rows = database
            .query(&format!("SELECT payload FROM {TABLE}"))
            .await?
            .rows;
        assert!(!format!("{rows:?}").contains("New request"));
        Ok(())
    }

    #[tokio::test]
    async fn retry_after_unacknowledged_remote_commit_keeps_both_devices_edits() -> Result<()> {
        let mut database = Reddb::connect("memory://").await?;
        let mut local = LocalWorkspace::default();
        let id = Uuid::new_v4();
        local.data.requests.insert(id, Request::default());
        let first = sync(&mut database, "fixture", "good passphrase", local).await?;
        let mut remote = first.clone();
        remote.data.variables.insert("remote".into(), "kept".into());
        sync(&mut database, "fixture", "good passphrase", remote).await?;

        let mut pending = first;
        pending.data.requests.get_mut(&id).unwrap().name = "Local edit".into();
        assert!(
            sync(
                &mut LosePublishReply(&mut database),
                "fixture",
                "good passphrase",
                pending.clone(),
            )
            .await
            .is_err()
        );
        assert_eq!(pending.data.requests[&id].name, "Local edit");
        let recovered = sync(&mut database, "fixture", "good passphrase", pending).await?;
        assert_eq!(recovered.data.requests[&id].name, "Local edit");
        assert_eq!(recovered.data.variables["remote"], "kept");
        assert_eq!(recovered.sync_bases["fixture"], recovered.data);
        Ok(())
    }

    #[test]
    fn conflicting_edits_and_deletions_never_silently_win() {
        let base = BTreeMap::from([("api", "original")]);
        let local = BTreeMap::from([("api", "local")]);
        let remote = BTreeMap::from([("api", "remote")]);
        assert!(merge_map("variable", &base, &local, &remote).is_err());
        assert!(merge_map("variable", &base, &BTreeMap::new(), &remote).is_err());
    }
}
