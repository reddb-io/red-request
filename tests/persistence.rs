use std::{
    fs,
    path::Path,
    process::{Child, Command},
    time::{Duration, Instant},
};

use anyhow::{Context, Result, ensure};
use red_request_native::{
    model::{BodyKind, HttpField, LocalWorkspace, Request, RequestAuth, Store, storage_path},
    secrets,
};
use uuid::Uuid;

const CHILD_DIR: &str = "RED_REQUEST_TEST_CRASH_PROJECT";

fn fixture() -> Result<LocalWorkspace> {
    let collection = Uuid::from_u128(1);
    let request = Uuid::from_u128(2);
    let mut workspace = LocalWorkspace::default();
    workspace
        .data
        .collections
        .insert(collection, "Clientes".into());
    workspace.data.requests.insert(
        request,
        Request {
            collection: Some(collection),
            name: "Editar endereço — rua d'Água".into(),
            method: "PATCH".into(),
            url: "https://example.test/users/:id".into(),
            query: vec![
                HttpField::new("include", "profile"),
                HttpField {
                    enabled: false,
                    ..HttpField::new("include", "billing")
                },
            ],
            headers: vec![
                HttpField::new("Accept", "application/json"),
                HttpField {
                    enabled: false,
                    ..HttpField::new("X-Trace", "test")
                },
            ],
            path: [("id".into(), "42".into())].into(),
            auth: RequestAuth::Bearer {
                token: "{{api_token}}".into(),
            },
            body: "{\n  \"street\": \"d'Água 🌱\"\n}\n".into(),
            body_kind: Some(BodyKind::Json),
            timeout_ms: 12_345,
            redirects: 3,
            ..Default::default()
        },
    );
    workspace
        .data
        .variables
        .insert("region".into(), "São Paulo".into());
    workspace.data.secrets.insert(
        "api_token".into(),
        secrets::encrypt(&[7; 32], b"fixture-secret", b"api_token")?,
    );
    workspace
        .sync_bases
        .insert("fixture-db".into(), workspace.data.clone());
    Ok(workspace)
}

#[tokio::test]
async fn committed_edits_and_deletions_survive_repeated_reopens() -> Result<()> {
    let directory = tempfile::tempdir()?;
    let path = storage_path(Some(directory.path()))?;
    let (mut store, empty) = Store::open(&path).await?;
    assert!(empty == LocalWorkspace::default());
    let mut expected = fixture()?;
    let request = Uuid::from_u128(2);
    store.save(&expected).await?;
    drop(store);

    for version in 1..=12 {
        let (mut store, reopened) = Store::open(&path).await?;
        assert!(reopened == expected, "Snapshot changed on reopen {version}");
        expected
            .data
            .requests
            .get_mut(&request)
            .context("Request is missing")?
            .name = format!("Edit {version}");
        store.save(&expected).await?;
    }
    let (mut store, latest) = Store::open(&path).await?;
    assert!(latest == expected);
    expected.data.requests.remove(&request);
    store.save(&expected).await?;
    drop(store);
    let (_, reopened) = Store::open(&path).await?;
    assert!(reopened == expected);
    assert!(!reopened.data.requests.contains_key(&request));
    assert!(
        reopened.sync_bases["fixture-db"]
            .requests
            .contains_key(&request)
    );
    Ok(())
}

#[tokio::test]
async fn invalid_database_is_rejected_without_replacing_the_file() -> Result<()> {
    let directory = tempfile::tempdir()?;
    let malformed = directory.path().join("native.rdb");
    for bytes in [Vec::new(), vec![0xa5; 8192]] {
        fs::write(&malformed, &bytes)?;
        assert!(Store::open(&malformed).await.is_err());
        assert_eq!(fs::read(&malformed)?, bytes);
    }
    Ok(())
}

#[tokio::test]
async fn truncated_database_with_previous_requests_is_not_reinitialized() -> Result<()> {
    let directory = tempfile::tempdir()?;
    let path = storage_path(Some(directory.path()))?;
    let (mut store, _) = Store::open(&path).await?;
    store.save(&fixture()?).await?;
    drop(store);
    fs::OpenOptions::new()
        .write(true)
        .open(&path)?
        .set_len(128)?;
    let before = fs::read(&path)?;
    assert!(Store::open(&path).await.is_err());
    assert_eq!(fs::read(&path)?, before);
    Ok(())
}

#[tokio::test]
async fn opening_the_wrong_existing_database_leaves_its_contents_alone() -> Result<()> {
    use reddb_client::{Reddb, embedded::EmbeddedClient};

    let directory = tempfile::tempdir()?;
    let foreign = directory.path().join("native.rdb");
    let unrelated = Reddb::Embedded(EmbeddedClient::open(foreign.clone())?);
    unrelated.query("CREATE KV unrelated").await?;
    drop(unrelated);
    assert!(Store::open(&foreign).await.is_err());
    let unrelated = Reddb::Embedded(EmbeddedClient::open(foreign)?);
    assert!(
        unrelated
            .query("SELECT name FROM red.collections WHERE name = 'rr_native_workspace'")
            .await?
            .rows
            .is_empty()
    );
    assert_eq!(
        unrelated
            .query("SELECT name FROM red.collections WHERE name = 'unrelated'")
            .await?
            .rows
            .len(),
        1
    );
    Ok(())
}

struct Writer(Child);

impl Drop for Writer {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

// Run by the parent test in a separate process so ending it skips Store::drop.
#[tokio::test]
#[ignore = "subprocess fixture; invoked by the parent crash test"]
async fn crash_test_writer() -> Result<()> {
    let Some(project) = std::env::var_os(CHILD_DIR) else {
        return Ok(());
    };
    let project = Path::new(&project);
    let (mut store, _) = Store::open(&storage_path(Some(project))?).await?;
    let mut data = fixture()?;
    data.data
        .variables
        .insert("commit".into(), "initial".into());
    store.save(&data).await?;
    data.data
        .variables
        .insert("commit".into(), "acknowledged".into());
    store.save(&data).await?;
    // Keep the live writer open until the parent confirms contention and kills us.
    fs::write(project.join("committed"), b"")?;
    tokio::time::sleep(Duration::from_secs(30)).await;
    drop(store);
    Ok(())
}

#[tokio::test]
async fn exclusive_writer_and_acknowledged_commit_survive_process_kill() -> Result<()> {
    let directory = tempfile::tempdir()?;
    let path = storage_path(Some(directory.path()))?;
    let mut writer = Writer(
        Command::new(std::env::current_exe()?)
            .args(["--ignored", "--exact", "crash_test_writer", "--nocapture"])
            .env(CHILD_DIR, directory.path())
            .spawn()?,
    );
    let ready = directory.path().join("committed");
    let start = Instant::now();
    while !ready.exists() {
        ensure!(
            writer.0.try_wait()?.is_none(),
            "Writer exited before acknowledging the commit"
        );
        ensure!(
            start.elapsed() < Duration::from_secs(20),
            "Writer did not acknowledge the commit"
        );
        tokio::time::sleep(Duration::from_millis(15)).await;
    }

    let contested = Store::open(&path).await;
    let writer_conflict = contested
        .err()
        .context("Opened a second writer for the same database")?;
    assert!(
        format!("{writer_conflict:#}").contains("open for writing"),
        "Expected the embedded writer lock, got {writer_conflict:#}"
    );
    writer.0.kill()?;
    let exit = writer.0.wait()?;
    assert!(!exit.success(), "Expected an abrupt exit");

    let (_, recovered) = Store::open(&path).await?;
    let baseline = fixture()?;
    assert_eq!(
        recovered.data.variables.get("commit").map(String::as_str),
        Some("acknowledged")
    );
    assert_eq!(recovered.data.requests, baseline.data.requests);
    let secret = secrets::decrypt(&[7; 32], &recovered.data.secrets["api_token"], b"api_token")?;
    assert_eq!(&*secret, b"fixture-secret");
    Ok(())
}
