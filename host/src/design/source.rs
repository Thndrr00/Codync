//! A local `OpenDesign` daemon as a design source: its projects and their live files.
//!
//! Only loopback HTTP is accepted. The pair (URL, token) lives in this host's kv store; the token never reaches a
//! client, except `designStudio`: loopback only, it hands the desktop's main process the address, the token and the
//! health so Codync can open the daemon's own web UI already signed in. While the studio Codync runs is up, it is the
//! source and the window's daemon; once it stops, the person's own connection comes back. Responses are passed
//! through as JSON so an `OpenDesign` change doesn't need a host release.

use crate::hub::Hub;
use anyhow::{Context, Result, bail, ensure};
use base64::Engine;
use serde_json::{Value, json};
use std::sync::Arc;

pub const METHODS: &[&str] = &[
    "designSource",
    "designStudio",
    "openDesignSources",
    "setDesignSource",
    "clearDesignSource",
    "designProjects",
    "designProjectFiles",
    "readDesignFile",
    "designFileVersions",
    "designFileVersion",
];

const KV: &str = "design.source";
const MAX_FILE: usize = 512 * 1024;

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct Source {
    pub(crate) url: String,
    pub(crate) token: String,
}

pub async fn call(hub: &Arc<Hub>, method: &str, b: &Value) -> Result<Value> {
    match method {
        "designSource" => status(hub).await,
        "designStudio" => studio(hub).await,
        "openDesignSources" => sources(hub).await,
        "setDesignSource" => set(hub, b).await,
        "clearDesignSource" => clear(hub),
        "designProjects" => {
            super::capabilities::require(super::capabilities::of(hub, "projects").await, "a project list")?;
            get(hub, "/api/projects").await
        }
        "designProjectFiles" => {
            super::capabilities::require(super::capabilities::of(hub, "files").await, "its project files")?;
            let id = id(b)?;
            get(hub, &format!("/api/projects/{}/files", urlencode(id))).await
        }
        "readDesignFile" => {
            super::capabilities::require(super::capabilities::of(hub, "files").await, "its project files")?;
            read(hub, b).await
        }
        "designFileVersions" => {
            super::capabilities::require(super::capabilities::of(hub, "versions").await, "file versions")?;
            let project = id(b)?;
            let path = file_path(b)?;
            get(hub, &versions_path(project, path, None)).await
        }
        "designFileVersion" => {
            super::capabilities::require(super::capabilities::of(hub, "versions").await, "file versions")?;
            let project = id(b)?;
            let path = file_path(b)?;
            let version = b["versionId"]
                .as_str()
                .map(str::trim)
                .filter(|version| !version.is_empty())
                .context("`versionId` is required")?;
            ensure!(
                version != "."
                    && version != ".."
                    && !version.contains('/')
                    && !version.contains('\\')
                    && !version.chars().any(char::is_control),
                "`versionId` can't be a path"
            );
            get(hub, &versions_path(project, path, Some(version))).await
        }
        other => bail!("unknown design source method {other}"),
    }
}

async fn status(hub: &Hub) -> Result<Value> {
    if let Some((url, _)) = hub.opendesign.studio() {
        return Ok(json!({"configured": true, "url": url, "healthy": true, "managed": true}));
    }
    let Some(source) = saved(hub)? else { return Ok(json!({"configured": false, "healthy": false})) };
    let healthy = health(&source).await;
    Ok(json!({"configured": true, "url": source.url, "healthy": healthy}))
}

/// What the desktop's main process needs to open the daemon's own web UI signed in: the address, its token and
/// whether it answers. The `OpenDesign` Codync runs wins while it's running; otherwise the person's own connection.
/// Loopback only (`api::devices::LOCAL_ONLY`), so no paired phone ever reads the token.
async fn studio(hub: &Hub) -> Result<Value> {
    if let Some((url, token)) = hub.opendesign.studio() {
        return Ok(json!({"configured": true, "url": url, "token": token, "healthy": true}));
    }
    let Some(source) = saved(hub)? else { return Ok(json!({"configured": false, "healthy": false})) };
    let healthy = health(&source).await;
    Ok(json!({"configured": true, "url": source.url, "token": source.token, "healthy": healthy}))
}

/// `openDesignSources {}`: every studio this computer can open, for the Settings picker: the one
/// Codync runs (active while it runs) and the person's own saved connection. No token is included.
async fn sources(hub: &Hub) -> Result<Value> {
    let state = hub.opendesign.state();
    let running = state["state"] == "running";
    let mut list = vec![json!({
        "id": "managed",
        "kind": "managed",
        "name": "Codync's OpenDesign",
        "configured": state["state"] != "missing",
        "url": state["url"],
        "healthy": running,
        "active": running,
    })];
    let saved = saved(hub)?;
    if let Some(source) = &saved {
        list.push(json!({
            "id": "user",
            "kind": "user",
            "name": source.url.clone(),
            "configured": true,
            "url": source.url.clone(),
            "healthy": health(source).await,
            "active": !running,
        }));
    }
    let active = if running {
        "managed"
    } else if saved.is_some() {
        "user"
    } else {
        "none"
    };
    Ok(json!({"sources": list, "active": active}))
}

/// The daemon the bot tools talk to: the `OpenDesign` Codync runs while it runs, else the person's own.
pub(crate) fn active(hub: &Hub) -> Result<Option<Source>> {
    if let Some((url, token)) = hub.opendesign.studio() {
        return Ok(Some(Source { url, token }));
    }
    saved(hub)
}

async fn set(hub: &Hub, b: &Value) -> Result<Value> {
    let url = normalize(b["url"].as_str().unwrap_or_default())?;
    let token = b["token"].as_str().unwrap_or_default().trim();
    ensure!(!token.is_empty(), "the OpenDesign token is required");
    let source = Source { url, token: token.to_owned() };
    ensure!(health(&source).await, "OpenDesign didn't answer /api/health at {}", source.url);
    hub.store.kv_set(KV, &serde_json::to_string(&source)?)?;
    super::capabilities::forget();
    Ok(json!({"configured": true, "url": source.url, "healthy": true}))
}

/// Forgets the address and token; the bot tools then say to connect `OpenDesign` again.
fn clear(hub: &Hub) -> Result<Value> {
    hub.store.kv_set(KV, "")?;
    super::capabilities::forget();
    Ok(json!({"configured": false, "healthy": false}))
}

fn saved(hub: &Hub) -> Result<Option<Source>> {
    Ok(hub.store.kv_get(KV).and_then(|text| serde_json::from_str(&text).ok()))
}

/// The daemon's `/api/health`, with the stored token.
async fn health(source: &Source) -> bool {
    match client() {
        Ok(c) => c
            .get(format!("{}/api/health", source.url))
            .bearer_auth(&source.token)
            .send()
            .await
            .is_ok_and(|r| r.status().is_success()),
        Err(_) => false,
    }
}

async fn get(hub: &Hub, path: &str) -> Result<Value> {
    let source = active(hub)?.context("connect OpenDesign first")?;
    let answer = client()?
        .get(format!("{}{path}", source.url))
        .bearer_auth(&source.token)
        .send()
        .await
        .context("talking to OpenDesign")?;
    ensure!(answer.status().is_success(), "OpenDesign answered {}", answer.status());
    answer.json().await.context("reading OpenDesign's answer")
}

/// `GET path` as JSON, for the design-system import's catalog reads.
pub(crate) async fn get_json(hub: &Hub, path: &str) -> Result<Value> {
    get(hub, path).await
}

/// `POST path` with a JSON body, answering the raw bytes; `None` when the studio doesn't offer the
/// route, so a caller can fall back to a read it already knows. An answer over `max` bytes is
/// refused rather than buffered.
pub(crate) async fn post_opt(hub: &Hub, path: &str, body: &Value, max: usize) -> Result<Option<Vec<u8>>> {
    let source = active(hub)?.context("connect OpenDesign first")?;
    let answer = client()?
        .post(format!("{}{path}", source.url))
        .bearer_auth(&source.token)
        .json(body)
        .timeout(std::time::Duration::from_secs(30))
        .send()
        .await
        .context("talking to OpenDesign")?;
    if matches!(answer.status(), reqwest::StatusCode::NOT_FOUND | reqwest::StatusCode::METHOD_NOT_ALLOWED) {
        return Ok(None);
    }
    ensure!(answer.status().is_success(), "OpenDesign answered {}", answer.status());
    let bytes = answer.bytes().await.context("reading OpenDesign's answer")?;
    ensure!(bytes.len() <= max, "the studio's export is larger than this computer's artifact quota");
    Ok(Some(bytes.to_vec()))
}

async fn read(hub: &Hub, b: &Value) -> Result<Value> {
    let project = id(b)?;
    let path = b["path"].as_str().filter(|p| !p.is_empty()).context("path is required")?;
    let bytes = read_file(hub, project, path).await?;
    Ok(json!({"data": base64::engine::general_purpose::STANDARD.encode(&bytes), "size": bytes.len()}))
}

/// One file of a studio project, refusing anything that leaves it or is larger than [`MAX_FILE`].
pub(crate) async fn read_file(hub: &Hub, project: &str, path: &str) -> Result<Vec<u8>> {
    read_file_opt(hub, project, path).await?.with_context(|| format!("the studio has no file {path}"))
}

/// The file's bytes, or `None` when the studio answered 404: a caller may try another layout.
pub(crate) async fn read_file_opt(hub: &Hub, project: &str, path: &str) -> Result<Option<Vec<u8>>> {
    let source = active(hub)?.context("connect OpenDesign first")?;
    ensure!(relative_path(path), "path can't leave the project");
    let encoded: Vec<String> = path.split('/').map(urlencode).collect();
    let answer = client()?
        .get(format!("{}/api/projects/{}/files/{}", source.url, urlencode(project), encoded.join("/")))
        .bearer_auth(&source.token)
        .send()
        .await
        .context("talking to OpenDesign")?;
    if answer.status() == reqwest::StatusCode::NOT_FOUND {
        return Ok(None);
    }
    ensure!(answer.status().is_success(), "OpenDesign answered {}", answer.status());
    let bytes = answer.bytes().await.context("reading the file")?;
    ensure!(bytes.len() <= MAX_FILE, "a design file can be at most 512 KiB");
    Ok(Some(bytes.to_vec()))
}

/// `GET /api/projects/<id>/files/<path>/versions[/<version>]`: 0.27 keeps history for HTML files.
fn versions_path(project: &str, path: &str, version: Option<&str>) -> String {
    let encoded: Vec<String> = path.split('/').map(urlencode).collect();
    let base = format!("/api/projects/{}/files/{}/versions", urlencode(project), encoded.join("/"));
    match version {
        Some(version) => format!("{base}/{}", urlencode(version)),
        None => base,
    }
}

/// A required project-relative file path that never names a parent.
fn file_path<'a>(b: &'a Value) -> Result<&'a str> {
    let path = b["path"].as_str().map(str::trim).filter(|path| !path.is_empty()).context("`path` is required")?;
    ensure!(relative_path(path), "path can't leave the project");
    Ok(path)
}

/// Whether `path` is a project-relative path: no parent, no absolute root, no Windows separator,
/// no control characters.
fn relative_path(path: &str) -> bool {
    !path.is_empty()
        && !path.starts_with('/')
        && !path.contains('\\')
        && !path.chars().any(char::is_control)
        && !path.split('/').any(|part| part == "..")
}

fn id(b: &Value) -> Result<&str> {
    b["projectId"].as_str().filter(|s| !s.is_empty()).context("projectId is required")
}

fn client() -> Result<reqwest::Client> {
    reqwest::Client::builder().timeout(std::time::Duration::from_secs(10)).build().context("building the HTTP client")
}

/// Loopback only, with no path or credentials: `http://127.0.0.1:7456` or `http://localhost:7456`.
fn normalize(value: &str) -> Result<String> {
    let value = value.trim().trim_end_matches('/');
    let rest = value
        .strip_prefix("http://")
        .context("OpenDesign's address must start with http:// (it runs on this computer)")?;
    let authority = rest.split('/').next().unwrap_or_default();
    let host = authority.split(':').next().unwrap_or_default();
    ensure!(
        matches!(host, "127.0.0.1" | "localhost" | "[::1]"),
        "OpenDesign must run on this computer (127.0.0.1 or localhost)"
    );
    ensure!(!rest.contains('/'), "use just the address, with no path");
    Ok(value.to_owned())
}

pub(crate) fn urlencode(part: &str) -> String {
    part.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (b as char).to_string(),
            other => format!("%{other:02X}"),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_loopback_addresses_are_accepted() {
        assert_eq!(normalize("http://127.0.0.1:7456/").unwrap(), "http://127.0.0.1:7456");
        assert_eq!(normalize(" http://localhost:7456 ").unwrap(), "http://localhost:7456");
        for bad in ["https://127.0.0.1:7456", "http://10.0.0.5:7456", "http://example.com", "127.0.0.1:7456"] {
            assert!(normalize(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn a_path_stays_inside_the_project() {
        assert_eq!(urlencode("a b"), "a%20b");
        assert_eq!(urlencode("tokens.css"), "tokens.css");
    }

    #[test]
    fn a_version_is_one_encoded_segment_after_the_file() {
        assert_eq!(
            versions_path("acme", "pages/index.html", None),
            "/api/projects/acme/files/pages/index.html/versions"
        );
        assert_eq!(
            versions_path("acme", "index.html", Some("v 1/2")),
            "/api/projects/acme/files/index.html/versions/v%201%2F2"
        );
        assert!(file_path(&json!({"path":"../secret"})).is_err());
        assert!(file_path(&json!({"path":"pages/index.html"})).is_ok());
        assert!(!relative_path("/etc/passwd"));
        assert!(!relative_path("pages\\index.html"));
        assert!(relative_path("pages/index.html"));
    }
}
