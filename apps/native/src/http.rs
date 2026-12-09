use std::{
    collections::BTreeMap,
    time::{Duration, Instant},
};

use anyhow::{Context, Result, ensure};
use reqwest::{
    Method, Url,
    header::{HeaderName, HeaderValue},
};

use crate::model::{Request, interpolate};

const MAX_RESPONSE: usize = 4 * 1024 * 1024;

pub struct Response {
    pub summary: String,
    pub body: String,
    pub headers: String,
}

pub async fn send(request: Request, variables: BTreeMap<String, String>) -> Result<Response> {
    let url = Url::parse(&interpolate(request.url.trim(), &variables)?)
        .context("Enter a valid HTTP or HTTPS URL")?;
    ensure!(
        matches!(url.scheme(), "http" | "https"),
        "Use an HTTP or HTTPS URL"
    );

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(30))
        .redirect(reqwest::redirect::Policy::none())
        .build()?;
    let method =
        Method::from_bytes(request.method.trim().as_bytes()).context("Invalid HTTP method")?;
    let mut outgoing = client.request(method, url);
    for (index, line) in request.headers.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let (name, value) = line
            .split_once(':')
            .with_context(|| format!("Header line {} needs a name and a value", index + 1))?;
        let name = HeaderName::try_from(name.trim()).context("Invalid header name")?;
        let value = HeaderValue::try_from(interpolate(value.trim(), &variables)?)
            .context("Invalid header value")?;
        outgoing = outgoing.header(name, value);
    }
    if !request.body.is_empty() {
        outgoing = outgoing.body(interpolate(&request.body, &variables)?);
    }

    let start = Instant::now();
    let mut incoming = outgoing.send().await.map_err(reqwest::Error::without_url)?;
    let status = incoming.status();
    let headers = incoming
        .headers()
        .iter()
        .map(|(name, value)| format!("{name}: {}", String::from_utf8_lossy(value.as_bytes())))
        .collect::<Vec<_>>()
        .join("\n");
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
    let limit = if truncated {
        " · Preview truncated"
    } else {
        ""
    };
    Ok(Response {
        summary: format!(
            "{status} · {} ms · {} bytes{limit}",
            start.elapsed().as_millis(),
            bytes.len()
        ),
        body: String::from_utf8_lossy(&bytes).into_owned(),
        headers,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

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
            assert!(text.starts_with("GET /ping HTTP/1.1\r\n"));
            assert!(text.contains("x-rr: a-secret\r\n"));
            connection
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 4\r\nConnection: close\r\n\r\npong")
                .await?;
            Ok::<_, anyhow::Error>(())
        });
        let request = Request {
            url: "http://{{address}}/ping".into(),
            headers: "x-rr: {{token}}".into(),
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
        assert_eq!(response.body, "pong");
        server.await??;
        Ok(())
    }
}
