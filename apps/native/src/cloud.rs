use std::{collections::BTreeMap, time::Duration};

use anyhow::{Context, Result, bail, ensure};
use openidconnect::{
    AuthType, AuthorizationCode, ClientId, CsrfToken, IssuerUrl, Nonce, OAuth2TokenResponse,
    PkceCodeChallenge, RedirectUrl, Scope, TokenResponse,
    core::{CoreAuthenticationFlow, CoreClient, CoreProviderMetadata},
};
use reddb_client::redwire::{Auth, ConnectOptions, RedWireClient, TlsConfig};
use serde::Deserialize;
use subtle::ConstantTimeEq;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
    time::timeout,
};
use url::Url;
use zeroize::Zeroizing;

#[derive(Clone, Copy, Default)]
pub enum Environment {
    #[default]
    Production,
}

impl Environment {
    fn issuer(self) -> &'static str {
        match self {
            Self::Production => "https://auth.reddb.io",
        }
    }

    fn api(self) -> &'static str {
        match self {
            Self::Production => "https://api.reddb.io",
        }
    }

    fn accepts_database_host(self, hostname: &str) -> bool {
        let suffix = match self {
            Self::Production => ".dbs.reddb.io",
        };
        let Some(subdomain) = hostname.strip_suffix(suffix) else {
            return false;
        };
        let labels: Vec<_> = subdomain.split('.').collect();
        labels.len() == 2
            && labels.iter().all(|label| {
                !label.is_empty()
                    && label.len() <= 63
                    && !label.starts_with('-')
                    && !label.ends_with('-')
                    && label.bytes().all(|byte| {
                        byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-'
                    })
            })
    }
}

#[derive(Debug)]
pub struct SessionExpired;

impl std::fmt::Display for SessionExpired {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("RedDB Cloud sign-in expired. Sign in again.")
    }
}

impl std::error::Error for SessionExpired {}

#[derive(Clone)]
pub struct Session {
    environment: Environment,
    client: reqwest::Client,
    access_token: Zeroizing<String>,
}

#[derive(Clone, Deserialize)]
pub struct Database {
    pub id: String,
    pub name: String,
    org_id: String,
    #[serde(skip)]
    pub organization: String,
    #[serde(default)]
    pub region: Option<String>,
    status: String,
    public_hostname_ready: bool,
    connection_host: Option<String>,
    connection_port: Option<u16>,
}

#[derive(Deserialize)]
pub struct Organization {
    pub id: String,
    pub name: String,
    role: Option<String>,
    #[serde(skip)]
    pub databases: Vec<Database>,
}

fn valid_id(id: &str) -> bool {
    !id.trim().is_empty() && !matches!(id, "." | "..")
}

impl Organization {
    fn eligible(&self) -> bool {
        valid_id(&self.id) && matches!(self.role.as_deref(), Some("owner" | "admin"))
    }

    pub fn creation_url(&self) -> Option<Url> {
        if !self.eligible() {
            return None;
        }
        let mut url = Url::parse("https://app.reddb.io").ok()?;
        url.path_segments_mut()
            .ok()?
            .extend(["orgs", &self.id, "databases", "new"]);
        Some(url)
    }

    fn set_databases(&mut self, mut choices: Vec<Database>, environment: Environment) {
        choices.retain_mut(|db| {
            if db.org_id != self.id
                || !valid_id(&db.id)
                || db.status != "ready"
                || !db.public_hostname_ready
                || db.connection_port == Some(0)
                || !db
                    .connection_host
                    .as_deref()
                    .is_some_and(|host| environment.accepts_database_host(host))
            {
                return false;
            }
            db.organization.clone_from(&self.name);
            true
        });
        choices.sort_by(|a, b| (&a.name, &a.id).cmp(&(&b.name, &b.id)));
        self.databases = choices;
    }
}

#[derive(Deserialize)]
struct Envelope<T> {
    ok: bool,
    data: T,
}

#[derive(Deserialize)]
struct Credentials {
    username: String,
    password: String,
}

const CALLBACK_PATH: &str = "/oauth/callback";
const CLIENT_ID: &str = "red-request";

pub async fn sign_in(
    environment: Environment,
    open_browser: impl FnOnce(Url) -> Result<()>,
) -> Result<Session> {
    let client = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(15))
        .https_only(true)
        .build()?;
    let issuer = IssuerUrl::new(environment.issuer().into())?;
    let metadata = CoreProviderMetadata::discover_async(issuer, &client)
        .await
        .map_err(|_| anyhow::anyhow!("Could not reach the RedDB Cloud OIDC provider"))?;
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let redirect = RedirectUrl::new(format!("http://{}{CALLBACK_PATH}", listener.local_addr()?))?;
    let oidc = CoreClient::from_provider_metadata(metadata, ClientId::new(CLIENT_ID.into()), None)
        .set_auth_type(AuthType::RequestBody)
        .set_redirect_uri(redirect);
    let (challenge, verifier) = PkceCodeChallenge::new_random_sha256();
    let (authorization_url, state, nonce) = oidc
        .authorize_url(
            CoreAuthenticationFlow::AuthorizationCode,
            CsrfToken::new_random,
            Nonce::new_random,
        )
        .set_pkce_challenge(challenge)
        .add_scope(Scope::new("organization:read".into()))
        .add_scope(Scope::new("identity:read".into()))
        .add_extra_param("resource", environment.api())
        .url();

    open_browser(authorization_url)?;
    let code = timeout(
        Duration::from_secs(180),
        callback(&listener, state.secret()),
    )
    .await
    .context("RedDB sign-in timed out")??;

    let tokens = oidc.exchange_code(AuthorizationCode::new(code))?
        .set_pkce_verifier(verifier)
        .add_extra_param("resource", environment.api())
        .request_async(&client)
        .await
        .map_err(|_| anyhow::anyhow!("RedDB Cloud rejected the desktop sign-in. Check the native OIDC client registration."))?;
    tokens
        .id_token()
        .context("RedDB Cloud did not return an ID token")?
        .claims(&oidc.id_token_verifier(), &nonce)
        .context("Could not verify the RedDB Cloud identity")?;
    Ok(Session {
        environment,
        client,
        access_token: Zeroizing::new(tokens.access_token().secret().to_owned()),
    })
}

async fn callback(listener: &TcpListener, expected_state: &str) -> Result<String> {
    loop {
        let (mut stream, _) = listener.accept().await?;
        let request_line = timeout(Duration::from_secs(3), async {
            let mut line = Vec::new();
            while line.len() < 8192 {
                let byte = stream.read_u8().await?;
                if byte == b'\n' {
                    break;
                }
                line.push(byte);
            }
            Ok::<_, std::io::Error>(line)
        })
        .await;
        let Ok(Ok(line)) = request_line else {
            continue;
        };
        let target = std::str::from_utf8(&line)
            .ok()
            .and_then(|line| line.strip_prefix("GET "))
            .and_then(|line| line.split_once(' ').map(|(target, _)| target))
            .and_then(|target| parse_callback(target, expected_state));

        let (status, message) = match &target {
            Some(Ok(_)) => (
                "200 OK",
                "Code received. Return to Red Request to finish signing in.",
            ),
            Some(Err(_)) => ("200 OK", "Sign-in did not complete. Return to Red Request."),
            None => ("400 Bad Request", "Invalid callback."),
        };
        let response = format!(
            "HTTP/1.1 {status}\r\nContent-Type: text/plain; charset=utf-8\r\nCache-Control: no-store\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{message}",
            message.len(),
        );
        let _ = stream.write_all(response.as_bytes()).await;
        if let Some(result) = target {
            return result;
        }
    }
}

fn parse_callback(target: &str, expected_state: &str) -> Option<Result<String>> {
    if !target.starts_with("/oauth/callback?") {
        return None;
    }
    let url = Url::parse(&format!("http://127.0.0.1{target}")).ok()?;
    if url.path() != CALLBACK_PATH || url.fragment().is_some() {
        return None;
    }
    let mut fields = BTreeMap::new();
    for (key, value) in url.query_pairs() {
        if fields.insert(key, value).is_some() {
            return None;
        }
    }
    let state = fields.get("state")?;
    if !bool::from(state.as_bytes().ct_eq(expected_state.as_bytes())) {
        return None;
    }
    if fields.contains_key("error") {
        return Some(Err(anyhow::anyhow!(
            "RedDB Cloud sign-in was declined or unavailable"
        )));
    }
    let code = fields.get("code").filter(|code| !code.is_empty())?;
    Some(Ok(code.to_string()))
}

impl Session {
    pub fn environment_label(&self) -> &'static str {
        match self.environment {
            Environment::Production => "RedDB Cloud",
        }
    }

    pub fn sync_target(&self, database: &Database) -> String {
        format!(
            "{}/{}/{}",
            self.environment.api(),
            database.org_id,
            database.id
        )
    }

    async fn api<T: serde::de::DeserializeOwned>(&self, path: &[&str], write: bool) -> Result<T> {
        let mut url = Url::parse(self.environment.api())?;
        url.path_segments_mut()
            .map_err(|_| anyhow::anyhow!("Invalid Cloud API endpoint"))?
            .extend(["api", "v1"])
            .extend(path.iter().copied());
        let mut request = self
            .client
            .request(
                if write {
                    reqwest::Method::POST
                } else {
                    reqwest::Method::GET
                },
                url,
            )
            .bearer_auth(self.access_token.as_str());
        if write {
            request = request.json(&serde_json::json!({}));
        }
        let response = request.send().await.map_err(reqwest::Error::without_url)?;
        if response.status() == reqwest::StatusCode::UNAUTHORIZED {
            bail!(SessionExpired);
        }
        ensure!(
            response.status().is_success(),
            "RedDB Cloud returned HTTP {}",
            response.status()
        );
        let envelope: Envelope<T> = response
            .json()
            .await
            .context("Invalid Cloud API response")?;
        ensure!(envelope.ok, "RedDB Cloud could not complete the operation");
        Ok(envelope.data)
    }

    pub async fn inventory(&self) -> Result<Vec<Organization>> {
        let mut organizations: Vec<Organization> = self.api(&["orgs"], false).await?;
        organizations.retain(Organization::eligible);
        organizations.sort_by(|a, b| (&a.name, &a.id).cmp(&(&b.name, &b.id)));
        for organization in &mut organizations {
            let choices = self
                .api(&["orgs", &organization.id, "databases"], false)
                .await?;
            organization.set_databases(choices, self.environment);
        }
        Ok(organizations)
    }

    pub async fn databases(&self) -> Result<Vec<Database>> {
        Ok(self
            .inventory()
            .await?
            .into_iter()
            .flat_map(|org| org.databases)
            .collect())
    }

    pub async fn database_connection(&self, database: &Database) -> Result<RedWireClient> {
        let hostname = database
            .connection_host
            .as_deref()
            .filter(|host| self.environment.accepts_database_host(host))
            .context("Database has no TLS endpoint for this environment")?;
        let credentials: Credentials = self
            .api(
                &[
                    "orgs",
                    &database.org_id,
                    "databases",
                    &database.id,
                    "credentials",
                    "admin",
                    "reveal",
                ],
                true,
            )
            .await?;
        let mut options = ConnectOptions::new(hostname, database.connection_port.unwrap_or(5050))
            .with_tls(TlsConfig::new().with_servername(hostname));
        options.auth = Auth::Basic {
            user: credentials.username,
            pass: credentials.password,
        };
        timeout(Duration::from_secs(20), RedWireClient::connect(options))
            .await
            .context("Timed out connecting to the selected database")?
            .context("Could not connect to the selected database over TLS")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn callback_checks_path_state_and_duplicates() {
        let accepted = parse_callback("/oauth/callback?code=a&state=expected", "expected");
        assert_eq!(accepted.unwrap().unwrap(), "a");
        assert!(parse_callback("/oauth/callback?code=a&state=wrong", "expected").is_none());
        assert!(parse_callback("/other?code=a&state=expected", "expected").is_none());
        assert!(
            parse_callback("/oauth/callback?code=a&code=b&state=expected", "expected").is_none()
        );
    }

    #[test]
    fn production_accepts_only_its_database_hosts() {
        let prod = Environment::Production;
        assert!(prod.accepts_database_host("main.acme.dbs.reddb.io"));
        assert!(!prod.accepts_database_host("main.acme.dbs.example.com"));
        assert!(!prod.accepts_database_host("main.acme.dbs.reddb.io.invalid"));
        assert!(!prod.accepts_database_host("main.evil.acme.dbs.reddb.io"));
    }

    #[test]
    fn creation_is_scoped_to_an_administered_organization_even_when_empty() {
        let mut org: Organization = serde_json::from_value(serde_json::json!({
            "id": "one/two?other", "name": "Studio", "role": "admin"
        }))
        .unwrap();
        assert!(org.databases.is_empty());
        assert_eq!(
            org.creation_url().unwrap().as_str(),
            "https://app.reddb.io/orgs/one%2Ftwo%3Fother/databases/new"
        );
        org.role = Some("member".into());
        assert!(org.creation_url().is_none());
        org.role = Some("owner".into());
        for id in ["", " ", ".", ".."] {
            org.id = id.into();
            assert!(org.creation_url().is_none());
        }
    }

    #[test]
    fn inventory_keeps_only_ready_tls_databases_in_the_selected_organization() {
        let mut org: Organization = serde_json::from_value(serde_json::json!({
            "id": "a", "name": "Studio", "role": "owner"
        }))
        .unwrap();
        let db: Database = serde_json::from_value(serde_json::json!({
            "org_id": "a", "id": "db", "name": "Notes", "region": "Paris",
            "status": "ready", "public_hostname_ready": true, "connection_host": "notes.studio.dbs.reddb.io"
        })).unwrap();
        org.set_databases(
            vec![
                Database {
                    org_id: "b".into(),
                    ..db.clone()
                },
                Database {
                    status: "paused".into(),
                    ..db.clone()
                },
                Database {
                    public_hostname_ready: false,
                    ..db.clone()
                },
                Database {
                    connection_host: Some("example.org".into()),
                    ..db.clone()
                },
                Database {
                    connection_port: Some(0),
                    ..db.clone()
                },
                db,
            ],
            Environment::Production,
        );
        assert_eq!(org.databases.len(), 1);
        assert_eq!(org.databases[0].organization, "Studio");
        assert_eq!(org.databases[0].region.as_deref(), Some("Paris"));
    }
}
