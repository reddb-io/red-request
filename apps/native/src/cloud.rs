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

#[cfg(all(feature = "cloud-staging", not(debug_assertions)))]
compile_error!("cloud-staging is only available in debug builds");

#[derive(Clone, Copy, Default)]
pub enum Environment {
    #[default]
    Production,
    #[cfg(all(debug_assertions, feature = "cloud-staging"))]
    Staging,
}

impl Environment {
    fn issuer(self) -> &'static str {
        match self {
            Self::Production => "https://auth.reddb.io",
            #[cfg(all(debug_assertions, feature = "cloud-staging"))]
            Self::Staging => "https://auth.reddb.dev",
        }
    }

    fn api(self) -> &'static str {
        match self {
            Self::Production => "https://api.reddb.io",
            #[cfg(all(debug_assertions, feature = "cloud-staging"))]
            Self::Staging => "https://api.reddb.dev",
        }
    }

    fn client_id(self) -> &'static str {
        match self {
            Self::Production => "red-request",
            #[cfg(all(debug_assertions, feature = "cloud-staging"))]
            Self::Staging => "red-request-staging",
        }
    }

    fn accepts_database_host(self, hostname: &str) -> bool {
        let suffix = match self {
            Self::Production => ".dbs.reddb.io",
            #[cfg(all(debug_assertions, feature = "cloud-staging"))]
            Self::Staging => ".dbs.reddb.dev",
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
    status: String,
    public_hostname_ready: bool,
    connection_host: Option<String>,
    connection_port: Option<u16>,
}

#[derive(Deserialize)]
struct Organization {
    id: String,
    name: String,
    role: Option<String>,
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
    let oidc = CoreClient::from_provider_metadata(
        metadata,
        ClientId::new(environment.client_id().into()),
        None,
    )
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
            #[cfg(all(debug_assertions, feature = "cloud-staging"))]
            Environment::Staging => "RedDB Cloud staging",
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
            bail!("RedDB Cloud sign-in expired. Sign in again.");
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

    pub async fn databases(&self) -> Result<Vec<Database>> {
        let organizations: Vec<Organization> = self.api(&["orgs"], false).await?;
        let mut databases = Vec::new();
        for organization in organizations {
            if !matches!(organization.role.as_deref(), Some("owner" | "admin")) {
                continue;
            }
            let choices: Vec<Database> = self
                .api(&["orgs", &organization.id, "databases"], false)
                .await?;
            databases.extend(choices.into_iter().filter_map(|mut database| {
                if database.org_id != organization.id
                    || database.status != "ready"
                    || !database.public_hostname_ready
                    || !database
                        .connection_host
                        .as_deref()
                        .is_some_and(|host| self.environment.accepts_database_host(host))
                {
                    return None;
                }
                database.organization.clone_from(&organization.name);
                Some(database)
            }));
        }
        databases.sort_by(|a, b| {
            (&a.organization, &a.name, &a.id).cmp(&(&b.organization, &b.name, &b.id))
        });
        Ok(databases)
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
    fn production_rejects_staging_database_and_suffix_spoofing() {
        let prod = Environment::Production;
        assert!(prod.accepts_database_host("main.acme.dbs.reddb.io"));
        assert!(!prod.accepts_database_host("main.acme.dbs.reddb.dev"));
        assert!(!prod.accepts_database_host("main.acme.dbs.reddb.io.invalid"));
        assert!(!prod.accepts_database_host("main.evil.acme.dbs.reddb.io"));
    }
}
