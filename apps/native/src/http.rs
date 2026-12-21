use std::{
    collections::BTreeMap,
    net::SocketAddr,
    time::{Duration, Instant},
};

use anyhow::{Context, Result, ensure};
use reqwest::{
    Method, Url, Version,
    header::{AUTHORIZATION, CONTENT_TYPE, HeaderMap, HeaderName, HeaderValue},
    tls::TlsInfo,
};
use x509_parser::prelude::{GeneralName, parse_x509_certificate};

use crate::model::{BodyKind, Request, RequestAuth, interpolate, path_parameters};

const MAX_RESPONSE: usize = 4 * 1024 * 1024;
const MAX_JSON_TREE: usize = 1024 * 1024;

pub struct Response {
    pub status: reqwest::StatusCode,
    pub destination: String,
    pub https: bool,
    pub version: Version,
    pub remote: Option<SocketAddr>,
    pub certificate: Option<PeerCertificate>,
    pub headers_elapsed: Duration,
    pub elapsed: Duration,
    pub truncated: bool,
    /// Shared, so a viewer can hold it without copying the body every frame.
    pub body: std::sync::Arc<[u8]>,
    pub json: Option<serde_json::Value>,
    pub headers: HeaderMap,
}

pub struct PeerCertificate {
    pub subject: String,
    pub issuer: String,
    pub valid_from: String,
    pub valid_to: String,
    pub names: Vec<String>,
    pub days_remaining: Option<i64>,
}

impl PeerCertificate {
    fn from_der(der: &[u8]) -> Option<Self> {
        let (_, cert) = parse_x509_certificate(der).ok()?;
        let validity = cert.validity();
        let names = cert
            .subject_alternative_name()
            .ok()
            .flatten()
            .map(|extension| {
                extension
                    .value
                    .general_names
                    .iter()
                    .filter_map(|name| match name {
                        GeneralName::DNSName(name) => Some(name.to_string()),
                        GeneralName::IPAddress(address) => match *address {
                            [a, b, c, d] => {
                                Some(std::net::Ipv4Addr::new(*a, *b, *c, *d).to_string())
                            }
                            address => <[u8; 16]>::try_from(address)
                                .ok()
                                .map(|ip| std::net::Ipv6Addr::from(ip).to_string()),
                        },
                        _ => None,
                    })
                    .collect()
            })
            .unwrap_or_default();
        Some(Self {
            subject: cert.subject().to_string(),
            issuer: cert.issuer().to_string(),
            valid_from: validity
                .not_before
                .to_rfc2822()
                .unwrap_or_else(|_| validity.not_before.to_string()),
            valid_to: validity
                .not_after
                .to_rfc2822()
                .unwrap_or_else(|_| validity.not_after.to_string()),
            names,
            days_remaining: validity
                .time_to_expiration()
                .map(|duration| duration.whole_days()),
        })
    }
}

pub async fn send(request: Request, mut variables: BTreeMap<String, String>) -> Result<Response> {
    variables.extend(request.variables);
    let mut url = Url::parse(&interpolate(request.url.trim(), &variables)?)
        .context("Enter a valid HTTP or HTTPS URL")?;
    ensure!(
        matches!(url.scheme(), "http" | "https"),
        "Use an HTTP or HTTPS URL"
    );

    let path = url.path().to_owned();
    for parameter in path_parameters(&path) {
        let value = request
            .path
            .get(parameter)
            .filter(|value| !value.is_empty())
            .with_context(|| format!("Set a value for :{parameter} in Params"))?;
        let value = interpolate(value, &variables)?;
        let encoded = url::form_urlencoded::byte_serialize(value.as_bytes())
            .collect::<String>()
            .replace('+', "%20");
        let updated = url
            .path()
            .split('/')
            .map(|part| {
                if part.strip_prefix(':') == Some(parameter) {
                    encoded.as_str()
                } else {
                    part
                }
            })
            .collect::<Vec<_>>()
            .join("/");
        url.set_path(&updated);
    }
    for field in request
        .query
        .iter()
        .filter(|field| field.enabled && !field.name.trim().is_empty())
    {
        let name = interpolate(&field.name, &variables)?;
        let value = interpolate(&field.value, &variables)?;
        url.query_pairs_mut().append_pair(&name, &value);
    }
    let redirects = if request.redirects == 0 {
        reqwest::redirect::Policy::none()
    } else {
        reqwest::redirect::Policy::limited(request.redirects.min(50))
    };
    let client = reqwest::Client::builder()
        .timeout(Duration::from_millis(
            request.timeout_ms.clamp(100, 600_000),
        ))
        .redirect(redirects)
        .tls_info(true)
        .build()?;
    let method =
        Method::from_bytes(request.method.trim().as_bytes()).context("Invalid HTTP method")?;
    let mut outgoing = client.request(method, url);
    let mut custom_auth = false;
    let mut custom_content_type = false;
    for field in request
        .headers
        .iter()
        .filter(|field| field.enabled && !field.name.trim().is_empty())
    {
        let name = HeaderName::try_from(interpolate(field.name.trim(), &variables)?.as_str())
            .context("Invalid header name")?;
        let value = HeaderValue::try_from(interpolate(field.value.trim(), &variables)?)
            .context("Invalid header value")?;
        custom_auth |= name == AUTHORIZATION;
        custom_content_type |= name == CONTENT_TYPE;
        outgoing = outgoing.header(name, value);
    }
    if !custom_auth {
        outgoing = match request.auth {
            RequestAuth::None => outgoing,
            RequestAuth::Bearer { token } => outgoing.bearer_auth(interpolate(&token, &variables)?),
            RequestAuth::Basic { username, password } => outgoing.basic_auth(
                interpolate(&username, &variables)?,
                Some(interpolate(&password, &variables)?),
            ),
        };
    }
    let kind = request.body_kind.unwrap_or_default();
    if kind != BodyKind::None && !request.body.is_empty() {
        if !custom_content_type {
            match kind {
                BodyKind::Json => outgoing = outgoing.header(CONTENT_TYPE, "application/json"),
                BodyKind::Xml => outgoing = outgoing.header(CONTENT_TYPE, "application/xml"),
                BodyKind::None | BodyKind::Raw => {}
            }
        }
        outgoing = outgoing.body(interpolate(&request.body, &variables)?);
    }

    let start = Instant::now();
    let incoming = outgoing.send().await.map_err(reqwest::Error::without_url)?;
    read_response(incoming, start).await
}

async fn read_response(mut incoming: reqwest::Response, start: Instant) -> Result<Response> {
    let headers_elapsed = start.elapsed();
    let status = incoming.status();
    let headers = incoming.headers().clone();
    let version = incoming.version();
    let remote = incoming.remote_addr();
    let https = incoming.url().scheme() == "https";
    // Keep credentials, query parameters and path values out of diagnostics.
    let destination = incoming.url().origin().ascii_serialization();
    let mut bytes = Vec::new();
    let mut truncated = false;
    while let Some(chunk) = incoming
        .chunk()
        .await
        .map_err(reqwest::Error::without_url)?
    {
        let remaining = MAX_RESPONSE - bytes.len();
        bytes.extend_from_slice(&chunk[..chunk.len().min(remaining)]);
        if chunk.len() > remaining {
            truncated = true;
            break;
        }
    }
    let elapsed = start.elapsed();
    let certificate = incoming
        .extensions()
        .get::<TlsInfo>()
        .and_then(TlsInfo::peer_certificate)
        .and_then(PeerCertificate::from_der);
    let json = (!truncated && bytes.len() <= MAX_JSON_TREE)
        .then(|| serde_json::from_slice(&bytes).ok())
        .flatten();
    Ok(Response {
        status,
        destination,
        https,
        version,
        remote,
        certificate,
        headers_elapsed,
        elapsed,
        truncated,
        body: bytes.into(),
        json,
        headers,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::HttpField;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    #[tokio::test]
    async fn captures_the_certificate_from_the_https_response() -> Result<()> {
        use tokio_rustls::rustls::{
            ServerConfig, crypto::aws_lc_rs, pki_types::PrivatePkcs8KeyDer,
        };

        let key = rcgen::generate_simple_self_signed(vec!["127.0.0.1".into()])?;
        let certificate = reqwest::Certificate::from_der(key.cert.der())?;
        let config =
            ServerConfig::builder_with_provider(std::sync::Arc::new(aws_lc_rs::default_provider()))
                .with_safe_default_protocol_versions()?
                .with_no_client_auth()
                .with_single_cert(
                    vec![key.cert.der().clone()],
                    PrivatePkcs8KeyDer::from(key.signing_key.serialize_der()).into(),
                )?;
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let address = listener.local_addr()?;
        let acceptor = tokio_rustls::TlsAcceptor::from(std::sync::Arc::new(config));
        let server = tokio::spawn(async move {
            let mut connection = acceptor.accept(listener.accept().await?.0).await?;
            let mut data = Vec::new();
            while !data.ends_with(b"\r\n\r\n") {
                data.push(connection.read_u8().await?);
            }
            connection
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{}")
                .await?;
            connection.shutdown().await?;
            Ok::<_, anyhow::Error>(())
        });
        let client = reqwest::Client::builder()
            .no_proxy()
            .tls_info(true)
            .add_root_certificate(certificate)
            .build()?;
        let start = Instant::now();
        let response = read_response(
            client
                .get(format!("https://{address}/hidden?token=test"))
                .send()
                .await?,
            start,
        )
        .await?;
        assert!(response.https);
        assert_eq!(response.destination, format!("https://{address}"));
        assert_eq!(response.remote, Some(address));
        assert_eq!(
            response
                .certificate
                .context("Missing peer certificate")?
                .names,
            ["127.0.0.1"]
        );
        assert_eq!(response.json, Some(serde_json::json!({})));
        server.await??;
        Ok(())
    }

    #[tokio::test]
    async fn sends_to_loopback_without_cloud() -> Result<()> {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let address = listener.local_addr()?;
        let server = tokio::spawn(async move {
            let (mut connection, _) = listener.accept().await?;
            let mut data = Vec::new();
            while !data.ends_with(b"\r\n\r\n") {
                data.push(connection.read_u8().await?);
            }
            let text = String::from_utf8(data)?;
            assert!(text.starts_with("GET /ping/two%20words%2Fand%252F?q=yes HTTP/1.1\r\n"));
            assert!(text.contains("x-rr: a-secret\r\n"));
            assert!(text.contains("authorization: Bearer a-secret\r\n"));
            assert!(!text.contains("x-disabled"));
            connection
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 4\r\nConnection: close\r\nSet-Cookie: a=1\r\nSet-Cookie: b=2\r\n\r\npong")
                .await?;
            Ok::<_, anyhow::Error>(())
        });
        let request = Request {
            url: "http://{{address}}/ping/:id".into(),
            path: BTreeMap::from([("id".into(), "two words/and%2F".into())]),
            query: vec![HttpField::new("q", "yes")],
            headers: vec![
                HttpField::new("x-rr", "{{token}}"),
                HttpField {
                    enabled: false,
                    ..HttpField::new("x-disabled", "never")
                },
            ],
            auth: RequestAuth::Bearer {
                token: "{{token}}".into(),
            },
            ..Default::default()
        };
        let response = send(
            request,
            BTreeMap::from([
                ("address".into(), address.to_string()),
                ("token".into(), "a-secret".into()),
            ]),
        )
        .await?;
        assert_eq!(&*response.body, b"pong");
        assert_eq!(response.destination, format!("http://{address}"));
        assert!(!response.https);
        assert!(response.certificate.is_none());
        assert_eq!(response.headers.get_all("set-cookie").iter().count(), 2);
        server.await??;
        Ok(())
    }
}
