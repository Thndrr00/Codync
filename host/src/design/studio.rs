//! Shared artifacts between Codync and the `OpenDesign` studio Codync runs (`publishToStudio`,
//! `importFromStudio`, `openInStudio`), plus the studio's project folders (`studioProjects`) and the
//! render queue it writes (`studioRenders`).
//!
//! A shared file is plain HTML on both sides: `artifact-<n>.html` inside one of the studio's project
//! folders for the studio to open, and a normal published artifact for the Library. Only the studio
//! whose data folder this computer owns is shared with; a daemon that keeps its projects elsewhere
//! answers with one sentence instead of writing files nobody reads.

use crate::chat::artifacts;
use crate::design::capabilities::{self, Capability};
use crate::design::source;
use crate::hub::Hub;
use anyhow::{Context, Result, bail, ensure};
use base64::Engine as _;
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};
use std::path::{Component, Path};
use std::sync::Arc;

/// Where a studio file waits while it is published: beside the studio's own data, not the bot's workspace.
const IMPORT_FOLDER: &str = "imports";
/// The largest project export the host answers; a base64 answer is larger than the file.
const MAX_EXPORT_BYTES: usize = 64 * 1024 * 1024;

pub async fn call(hub: &Arc<Hub>, method: &str, b: &Value) -> Result<Value> {
    match method {
        "publishToStudio" => publish(hub, b).await,
        "importFromStudio" => import(hub, b).await,
        "openInStudio" => open_in(hub, b).await,
        "exportStudioProject" => export_project(hub, b).await,
        "studioComments" => comments(hub, b).await,
        "studioConversations" => conversations(hub, b).await,
        "studioOverview" => overview(hub).await,
        "studioCatalog" => catalog(hub).await,
        "studioProjects" => projects(hub),
        "studioRenders" => renders(hub),
        other => bail!("unknown OpenDesign sharing method: {other}"),
    }
}

/// `publishToStudio {botId, artifactId}`: the artifact's current HTML as the studio's next
/// `artifact-<n>.html` in the bot's project (the only one when the studio has just one).
async fn publish(hub: &Arc<Hub>, b: &Value) -> Result<Value> {
    let bot = bot_id(b)?;
    let id = b["artifactId"].as_str().filter(|id| !id.is_empty()).context("`artifactId` is required")?;
    let row = hub.store.bot(bot)?.filter(|row| !row.deleted).context("unknown bot")?;
    let artifact = artifacts::get(&hub.store, bot, id).context("unknown artifact")?;
    ensure!(artifact.is_public(), "artifact is not yet published");
    let data = hub.opendesign.studio_data()?;
    let projects = data.join("projects");
    let project = project_for(&projects, row.config.design_project.as_deref())?;
    let folder = projects.join(&project);
    let source = artifacts::html_path(bot, id)?;
    let html = tokio::task::spawn_blocking(move || std::fs::read(&source)).await??;
    let bytes = u64::try_from(html.len())?;
    let number = next_number(&folder)?;
    let name = format!("artifact-{number}.html");
    let dest = folder.join(&name);
    let written = dest.clone();
    tokio::task::spawn_blocking(move || write_atomic(&written, &html)).await??;
    Ok(json!({
        "projectId": project,
        "path": dest.to_string_lossy(),
        "name": name,
        "bytes": bytes,
    }))
}

/// `importFromStudio {botId, projectId, path}`: reads one HTML file from the studio and publishes it
/// as an artifact in that bot's chat and Library. A 0.27 project page is first bundled with
/// `POST /api/projects/<id>/export/html`, so the artifact keeps its linked CSS and scripts; a build
/// without the route, or a file it refuses, falls back to the single file. The title is the
/// document's `<title>`, else the file name.
async fn import(hub: &Arc<Hub>, b: &Value) -> Result<Value> {
    let bot = bot_id(b)?;
    ensure!(hub.store.bot(bot)?.is_some_and(|row| !row.deleted), "unknown bot");
    let project = b["projectId"].as_str().filter(|id| !id.is_empty()).context("`projectId` is required")?;
    let path = b["path"].as_str().filter(|path| !path.is_empty()).context("`path` is required")?;
    let (bytes, bundled) = match export_html(hub, project, path).await {
        Some(bytes) => (bytes, true),
        None => {
            // The design source refuses anything larger, so a decoded file can't exceed it either.
            let file = source::call(hub, "readDesignFile", &json!({"projectId": project, "path": path})).await?;
            let encoded = file["data"].as_str().context("OpenDesign returned no file data")?;
            let bytes =
                base64::engine::general_purpose::STANDARD.decode(encoded).context("decoding the studio file")?;
            (bytes, false)
        }
    };
    ensure!(!bytes.is_empty(), "that file is empty");
    let title = title_for(&bytes, path);
    let folder = hub.opendesign.data_folder().join(IMPORT_FOLDER);
    let temp = folder.join(format!("{}.html", uuid::Uuid::new_v4()));
    let written = temp.clone();
    tokio::task::spawn_blocking(move || -> Result<()> {
        std::fs::create_dir_all(&folder).with_context(|| format!("creating {}", folder.display()))?;
        write_atomic(&written, &bytes)
    })
    .await??;
    let source = temp.to_string_lossy().to_string();
    let answer = artifacts::call(hub, bot, "publish_artifact", &json!({"path": source, "title": title})).await;
    let _ = std::fs::remove_file(&temp);
    let answer = answer?;
    Ok(json!({
        "artifact": answer["artifact"],
        "title": title,
        "projectId": project,
        "path": path,
        "bundled": bundled,
    }))
}

/// The project page as one self-contained document. 0.27's bundle embeds same-project stylesheets
/// and scripts; remote and image URLs stay external, as the studio's own export leaves them. Any
/// refusal is logged and the caller falls back to reading the single file.
async fn export_html(hub: &Hub, project: &str, path: &str) -> Option<Vec<u8>> {
    if !is_html_path(path) {
        return None;
    }
    if capabilities::of(hub, "export").await == Capability::No {
        return None;
    }
    let max = usize::try_from(crate::design_quotas::artifact_bytes(&hub.store)).ok()?;
    let route = format!("/api/projects/{}/export/html", source::urlencode(project));
    match source::post_opt(hub, &route, &json!({"fileName": path}), max).await {
        Ok(Some(bytes)) if !bytes.is_empty() => Some(bytes),
        Ok(_) => None,
        Err(error) => {
            tracing::info!(error = format!("{error:#}"), "bundling the studio page; importing the single file instead");
            None
        }
    }
}

/// `openInStudio {botId, artifactId}`: publishes the artifact exactly as `publishToStudio` does and
/// answers with the route the desktop's window opens, so a deep link and a manual share write one file.
async fn open_in(hub: &Arc<Hub>, b: &Value) -> Result<Value> {
    let shared = publish(hub, b).await?;
    let project = shared["projectId"].as_str().context("the studio share has no project")?;
    Ok(json!({
        "projectId": project,
        "route": format!("/projects/{project}"),
        "path": shared["path"],
        "name": shared["name"],
        "bytes": shared["bytes"],
    }))
}

/// `exportStudioProject {projectId, fileName, format: "pptx"|"pdf"|"png", deck?}`: asks the studio
/// to render one of its project files and answers the bytes. `pdf` uses the pixel-perfect
/// `/export/pdf-image` route, because `/export/pdf` is desktop-only in the `serve` runtime.
async fn export_project(hub: &Arc<Hub>, b: &Value) -> Result<Value> {
    let project = b["projectId"]
        .as_str()
        .map(str::trim)
        .filter(|id| !id.is_empty() && *id != "." && *id != ".." && !id.chars().any(|c| matches!(c, '/' | '\\' | '\0')))
        .context("`projectId` is required")?;
    let file = b["fileName"]
        .as_str()
        .map(str::trim)
        .filter(|file| safe_project_file(file))
        .context("`fileName` must be a project-relative file")?;
    let format = ExportFormat::parse(b.get("format"))?;
    let mut body = json!({"fileName": file});
    if let Some(deck) = b.get("deck").and_then(Value::as_bool) {
        body["deck"] = json!(deck);
    }
    if format == ExportFormat::Png {
        body["imageFormat"] = json!("png");
    }
    let route = format!("/api/projects/{}/export/{}", source::urlencode(project), format.route());
    let Some(bytes) = source::post_opt(hub, &route, &body, MAX_EXPORT_BYTES).await? else {
        bail!("This OpenDesign studio doesn't export {}.", format.label());
    };
    ensure!(!bytes.is_empty(), "OpenDesign answered an empty {}", format.label());
    let size = u64::try_from(bytes.len()).context("the export is too large")?;
    let sha256 = crate::chat::files::digest_hex(&Sha256::digest(&bytes));
    Ok(json!({
        "data": base64::engine::general_purpose::STANDARD.encode(&bytes),
        "size": size,
        "sha256": sha256,
        "format": format.as_str(),
        "projectId": project,
        "fileName": file,
    }))
}

/// What a project export may ask for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ExportFormat {
    Pptx,
    Pdf,
    Png,
}

impl ExportFormat {
    fn parse(value: Option<&Value>) -> Result<Self> {
        match value.and_then(Value::as_str).map(str::trim).map(str::to_ascii_lowercase).as_deref() {
            Some("pptx") => Ok(Self::Pptx),
            Some("pdf") | Some("pdf-image") => Ok(Self::Pdf),
            Some("png") | Some("image") => Ok(Self::Png),
            _ => bail!("`format` must be \"pptx\", \"pdf\" or \"png\""),
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Pptx => "pptx",
            Self::Pdf => "pdf",
            Self::Png => "png",
        }
    }

    fn route(self) -> &'static str {
        match self {
            Self::Pptx => "pptx",
            Self::Pdf => "pdf-image",
            Self::Png => "image",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Pptx => "PowerPoint",
            Self::Pdf => "PDF",
            Self::Png => "PNG",
        }
    }
}

/// A file the studio can export: a project-relative path with no parent, empty segment or
/// Windows separator.
fn safe_project_file(file: &str) -> bool {
    !file.is_empty()
        && !file.chars().any(|c| matches!(c, '\\' | '\0'))
        && !file.starts_with('/')
        && file.split('/').all(|part| !part.is_empty() && part != "." && part != "..")
}

/// `studioConversations {projectId}`: the project's conversations, so Settings can offer the ones a
/// comment thread belongs to. A build whose route answers a bare list or `{conversations}` works.
async fn conversations(hub: &Arc<Hub>, b: &Value) -> Result<Value> {
    let project = project_id(b)?;
    let body = source::get_json(hub, &format!("/api/projects/{}/conversations", source::urlencode(project))).await?;
    Ok(conversations_of(body))
}

/// A studio's conversation answer as `{conversations}`: a bare list or the object that wraps it.
fn conversations_of(body: Value) -> Value {
    let list = match body.get("conversations") {
        Some(value) => value.clone(),
        None => body,
    };
    json!({"conversations": list})
}

/// `studioComments {projectId, conversationId}`: the comments pinned to one of the studio's project
/// conversations, passed through as the studio sends them. 0.27 has no standalone comments route.
async fn comments(hub: &Arc<Hub>, b: &Value) -> Result<Value> {
    let project = project_id(b)?;
    let conversation = b["conversationId"]
        .as_str()
        .map(str::trim)
        .filter(|id| !id.is_empty() && !id.chars().any(|c| matches!(c, '/' | '\\' | '\0')))
        .context("`conversationId` is required")?;
    source::get_json(
        hub,
        &format!(
            "/api/projects/{}/conversations/{}/comments",
            source::urlencode(project),
            source::urlencode(conversation)
        ),
    )
    .await
}

/// `studioOverview {}`: one read-only answer for every client, with no local paths: the studio's
/// state and version, its projects, catalog, render queue, kept backups and update status. A phone
/// reads it through its encrypted channel; only the desktop reads files, comments or backs up.
async fn overview(hub: &Arc<Hub>) -> Result<Value> {
    let state = hub.opendesign.state();
    let running = state["state"] == "running";
    let projects = if running { projects(hub).map(public_projects).unwrap_or_else(|_| json!([])) } else { json!([]) };
    let catalog = if running { catalog(hub).await.unwrap_or_else(|_| json!({})) } else { json!({}) };
    let renders = public_renders(renders(hub));
    let backups = public_backups(hub.opendesign.backups()["backups"].clone());
    let backups_message = if backups.as_array().is_none_or(|rows| rows.is_empty()) {
        Some("No studio data has been backed up yet; Codync writes one before each managed update.")
    } else {
        None
    };
    let update = hub.opendesign.update_policy();
    // The state's own error can name the install or data folder, so a phone gets one fixed sentence.
    let error = match state["state"].as_str() {
        Some("missing") => Some("OpenDesign isn't installed on this computer."),
        Some("error") => Some("OpenDesign isn't running; check it in Settings on the computer."),
        _ => None,
    };
    Ok(json!({
        "state": state["state"],
        "version": state["version"],
        "space": state["space"],
        "error": error,
        "projects": projects,
        "catalog": catalog,
        "renders": renders,
        "backups": backups,
        "backupsMessage": backups_message,
        "update": {
            "installed": update["installed"],
            "latest": update["latest"],
            "available": update["available"],
            "phase": update["phase"],
        },
    }))
}

/// The projects a phone may see: ids and names, never the folder each one lives in.
fn public_projects(value: Value) -> Value {
    let projects: Vec<Value> = value["projects"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|project| {
            let id = project["id"].as_str()?;
            Some(json!({"id": id, "name": project["name"].as_str().unwrap_or(id)}))
        })
        .collect();
    json!(projects)
}

/// The render queue without any local path an entry may carry.
fn public_renders(value: Value) -> Value {
    let renders: Vec<Value> = value["renders"]
        .as_array()
        .into_iter()
        .flatten()
        .enumerate()
        .map(|(index, row)| {
            let id = row["id"]
                .as_str()
                .map(str::to_owned)
                .or_else(|| row["id"].as_u64().map(|id| id.to_string()))
                .or_else(|| row["renderId"].as_str().map(str::to_owned))
                .unwrap_or_else(|| index.to_string());
            json!({
                "id": id,
                "projectName": row["projectName"].as_str().or_else(|| row["project"].as_str()),
                "projectId": row["projectId"].as_str(),
                "kind": row["kind"].as_str().or_else(|| row["format"].as_str()).or_else(|| row["type"].as_str()),
                "state": row["state"].as_str().or_else(|| row["status"].as_str()),
                "progress": row["progress"].as_f64(),
            })
        })
        .collect();
    json!(renders)
}

/// The kept backups without their full paths.
fn public_backups(value: Value) -> Value {
    let backups: Vec<Value> = value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|backup| {
            let name = backup["name"].as_str()?;
            Some(json!({
                "name": name,
                "size": backup["size"].as_u64(),
                "createdAt": backup["createdAt"].as_u64(),
            }))
        })
        .collect();
    json!(backups)
}

/// `studioCatalog {}`: how many skills, templates, plugins and media models the connected studio
/// reports. A route the build doesn't offer stays `null` instead of failing the whole answer.
async fn catalog(hub: &Arc<Hub>) -> Result<Value> {
    let (skills, templates, plugins, media) = tokio::join!(
        listing(hub, "/api/skills", &["skills"]),
        listing(hub, "/api/design-templates", &["designTemplates", "templates"]),
        count(hub, "/api/plugins", &["plugins"]),
        media_counts(hub),
    );
    Ok(json!({
        "skills": skills.as_ref().map(|listing| listing.len),
        "skillNames": skills.map(|listing| listing.names).unwrap_or_default(),
        "templates": templates.as_ref().map(|listing| listing.len),
        "templateNames": templates.map(|listing| listing.names).unwrap_or_default(),
        "plugins": plugins,
        "media": media,
    }))
}

/// One route's list: how many entries and the first few names, for the catalog card. The shape
/// differs between builds, so a plain string or `name`/`title` counts, and anything else is skipped.
struct Listing {
    len: usize,
    names: Vec<String>,
}

async fn listing(hub: &Arc<Hub>, path: &str, keys: &[&str]) -> Option<Listing> {
    let body = source::get_json(hub, path).await.ok()?;
    let items = keys.iter().find_map(|key| body.get(*key).and_then(Value::as_array))?;
    let names = items.iter().filter_map(name_of).take(30).collect();
    Some(Listing { len: items.len(), names })
}

fn name_of(value: &Value) -> Option<String> {
    value
        .as_str()
        .map(str::to_owned)
        .or_else(|| value.get("name").and_then(Value::as_str).map(str::to_owned))
        .or_else(|| value.get("title").and_then(Value::as_str).map(str::to_owned))
        .map(|name| name.trim().to_owned())
        .filter(|name| !name.is_empty())
}

async fn count(hub: &Arc<Hub>, path: &str, keys: &[&str]) -> Option<usize> {
    let body = source::get_json(hub, path).await.ok()?;
    keys.iter().find_map(|key| body.get(*key).and_then(Value::as_array).map(Vec::len))
}

async fn media_counts(hub: &Arc<Hub>) -> Option<Value> {
    let body = source::get_json(hub, "/api/media/models").await.ok()?;
    Some(json!({
        "images": body["image"].as_array().map(Vec::len),
        "videos": body["video"].as_array().map(Vec::len),
    }))
}

/// `studioProjects {}`: the project folders the running studio keeps in the data folder Codync owns.
/// Each project is `{id, name, path}`; the answer also names the folder they live in.
fn projects(hub: &Hub) -> Result<Value> {
    let data = hub.opendesign.studio_data()?;
    projects_at(&data.join("projects"), &data)
}

/// The projects under `projects`, sorted by name; one sentence when the studio has made none yet.
fn projects_at(projects: &Path, data: &Path) -> Result<Value> {
    ensure!(projects.is_dir(), "The studio has no project folders yet; make one in OpenDesign, then try again.");
    let mut list: Vec<Value> = std::fs::read_dir(projects)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .filter_map(|entry| entry.file_name().into_string().ok())
        .map(|id| {
            let path = projects.join(&id).to_string_lossy().to_string();
            json!({"id": id.clone(), "name": id, "path": path})
        })
        .collect();
    list.sort_by(|a, b| {
        a["name"]
            .as_str()
            .unwrap_or_default()
            .to_ascii_lowercase()
            .cmp(&b["name"].as_str().unwrap_or_default().to_ascii_lowercase())
    });
    Ok(json!({"projects": list, "dataPath": data.to_string_lossy()}))
}

/// `studioRenders {}`: the queue the studio writes to `renders.json` in its data folder. A studio that
/// hasn't written one answers with an empty list and one sentence, never an error.
fn renders(hub: &Hub) -> Result<Value> {
    Ok(renders_at(&hub.opendesign.data_folder().join("renders.json")))
}

/// Reads a `renders.json`: a list, or an object with a `renders` list. Anything else is one sentence.
fn renders_at(path: &Path) -> Value {
    if !path.is_file() {
        return json!({
            "renders": [],
            "path": path.to_string_lossy(),
            "message": "The studio hasn't written a render queue yet; render a project in OpenDesign first.",
        });
    }
    let parsed = std::fs::read_to_string(path).ok().and_then(|text| serde_json::from_str::<Value>(&text).ok());
    match parsed {
        Some(Value::Array(list)) => json!({"renders": list, "path": path.to_string_lossy()}),
        Some(value) if value["renders"].is_array() => {
            json!({"renders": value["renders"], "path": path.to_string_lossy()})
        }
        _ => json!({
            "renders": [],
            "path": path.to_string_lossy(),
            "message": "The studio's renders.json isn't a list of renders; render the project again.",
        }),
    }
}

fn bot_id(b: &Value) -> Result<&str> {
    b["botId"].as_str().filter(|id| !id.is_empty()).context("`botId` is required")
}

/// A project or conversation id: one non-empty folder-name-like segment, never a path.
fn project_id(b: &Value) -> Result<&str> {
    b["projectId"]
        .as_str()
        .map(str::trim)
        .filter(|id| !id.is_empty() && *id != "." && *id != ".." && !id.chars().any(|c| matches!(c, '/' | '\\' | '\0')))
        .context("`projectId` is required")
}

/// The project a studio share uses: the bot's own, or the studio's only project when the bot follows
/// none. One clear sentence when neither applies.
fn project_for(projects: &Path, chosen: Option<&str>) -> Result<String> {
    if let Some(id) = chosen.map(str::trim).filter(|id| !id.is_empty()) {
        ensure!(single_component(id), "the OpenDesign project id can't be a path");
        ensure!(
            projects.join(id).is_dir(),
            "The bot's OpenDesign project `{id}` isn't in the studio's folder; open it in the studio, then send again."
        );
        return Ok(id.to_owned());
    }
    let mut found: Vec<String> = std::fs::read_dir(projects)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .filter_map(|entry| entry.file_name().into_string().ok())
        .collect();
    found.sort();
    match found.as_slice() {
        [only] => Ok(only.clone()),
        _ => bail!("This bot follows no OpenDesign project; pick one in the bot's settings first."),
    }
}

/// Whether `id` is one folder name, never a path.
fn single_component(id: &str) -> bool {
    let mut parts = Path::new(id).components();
    matches!(parts.next(), Some(Component::Normal(_))) && parts.next().is_none()
}

/// The next `artifact-<n>.html` in `folder`, so a share never replaces an earlier one.
fn next_number(folder: &Path) -> Result<u64> {
    let mut highest = 0;
    for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        let Some(name) = entry.file_name().to_str().map(str::to_owned) else { continue };
        let Some(number) = name.strip_prefix("artifact-").and_then(|rest| rest.strip_suffix(".html")) else {
            continue;
        };
        if let Ok(number) = number.parse::<u64>() {
            highest = highest.max(number);
        }
    }
    Ok(highest + 1)
}

/// Writes `bytes` whole: a partial file and one rename, so the studio never reads half an artifact.
fn write_atomic(path: &Path, bytes: &[u8]) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).with_context(|| format!("creating {}", parent.display()))?;
    }
    let partial = path.with_extension("partial");
    std::fs::write(&partial, bytes)?;
    std::fs::rename(&partial, path)?;
    Ok(())
}

/// Whether the studio's standalone export can bundle a file: only an HTML entry has one.
fn is_html_path(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    lower.ends_with(".html") || lower.ends_with(".htm")
}

/// The document's `<title>`, else its file name. Both are shortened to what an artifact title allows.
fn title_for(bytes: &[u8], path: &str) -> String {
    let text = String::from_utf8_lossy(bytes);
    if let Some(title) = html_title(&text) {
        return title;
    }
    let stem = Path::new(path).file_stem().and_then(|stem| stem.to_str()).unwrap_or_default();
    let fallback = stem.split(['-', '_']).filter(|part| !part.is_empty()).collect::<Vec<_>>().join(" ");
    let title = if fallback.trim().is_empty() { "OpenDesign import".to_owned() } else { fallback };
    clamp_title(&title).unwrap_or_else(|| "OpenDesign import".to_owned())
}

fn html_title(html: &str) -> Option<String> {
    // `<title>` is ASCII, so a byte-for-byte lowercase keeps every index in place.
    let lower = html.to_ascii_lowercase();
    let start = lower.find("<title")? + "<title".len();
    let open = lower[start..].find('>')? + start;
    let end = lower[open..].find("</title>")? + open;
    clamp_title(&html[open + 1..end])
}

/// A title the artifact publisher accepts: no control characters, at most 200 bytes.
fn clamp_title(raw: &str) -> Option<String> {
    let text = raw.split_whitespace().collect::<Vec<_>>().join(" ").trim().to_owned();
    if text.is_empty() {
        return None;
    }
    let mut kept = String::new();
    for character in text.chars() {
        if character.is_control() {
            continue;
        }
        if kept.len() + character.len_utf8() > 200 {
            break;
        }
        kept.push(character);
    }
    (!kept.is_empty()).then_some(kept)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn an_import_takes_its_title_from_the_document_or_the_file() {
        assert_eq!(title_for(b"<!doctype html><title>  Q1\n report </title>", "acme/home.html"), "Q1 report");
        assert_eq!(title_for(b"<h1>No title</h1>", "weekly-report_v2.html"), "weekly report v2");
        assert_eq!(title_for(b"<h1>No title</h1>", "page.html"), "page");
        assert_eq!(title_for(b"", ""), "OpenDesign import");
        // A document title longer than an artifact title is shortened, not refused.
        let long = format!("<title>{}</title>", "x".repeat(300));
        assert_eq!(title_for(long.as_bytes(), "a.html").len(), 200);
        assert!(clamp_title("\n\t ").is_none());
    }

    #[test]
    fn a_project_export_names_a_format_and_a_relative_file() {
        assert_eq!(ExportFormat::parse(Some(&json!("PPTX"))).unwrap(), ExportFormat::Pptx);
        assert_eq!(ExportFormat::parse(Some(&json!("pdf"))).unwrap(), ExportFormat::Pdf);
        assert_eq!(ExportFormat::parse(Some(&json!("pdf-image"))).unwrap(), ExportFormat::Pdf);
        assert_eq!(ExportFormat::parse(Some(&json!(" png "))).unwrap(), ExportFormat::Png);
        assert!(ExportFormat::parse(Some(&json!("jpg"))).is_err());
        assert_eq!(ExportFormat::Pptx.route(), "pptx");
        assert_eq!(ExportFormat::Pdf.route(), "pdf-image");
        assert_eq!(ExportFormat::Png.route(), "image");
        assert!(safe_project_file("pages/index.html"));
        assert!(!safe_project_file("../secret.html"));
        assert!(!safe_project_file("pages/../index.html"));
        assert!(!safe_project_file("C:\\secret.html"));
        assert!(!safe_project_file("/etc/passwd"));
    }

    #[test]
    fn a_conversation_answer_is_a_list_either_way_the_studio_sends_it() {
        let bare = conversations_of(json!([{"id": "c1"}]));
        assert_eq!(bare["conversations"].as_array().map(Vec::len), Some(1));
        let wrapped = conversations_of(json!({"conversations": [{"id": "c2"}], "total": 1}));
        assert_eq!(wrapped["conversations"][0]["id"], "c2");
        assert_eq!(wrapped["total"], serde_json::Value::Null);
    }

    #[test]
    fn a_phone_overview_names_projects_renders_and_backups_without_paths() {
        let projects = public_projects(json!({"projects": [
            {"id": "acme", "name": "Acme", "path": "/home/me/opendesign/acme"}
        ]}));
        assert_eq!(projects[0]["name"], "Acme");
        assert!(projects[0].get("path").is_none());

        let renders = public_renders(json!({"renders": [
            {"id": 7, "projectName": "Acme", "kind": "pdf", "state": "running", "progress": 0.5,
             "path": "/home/me/opendesign/acme/out.pdf"}
        ]}));
        assert_eq!(renders[0]["id"], "7");
        assert_eq!(renders[0]["progress"].as_f64(), Some(0.5));
        assert!(renders[0].get("path").is_none());

        let backups = public_backups(json!([{"name": "1-manual.zip", "path": "/secret", "size": 9}]));
        assert_eq!(backups[0]["name"], "1-manual.zip");
        assert!(backups[0].get("path").is_none());
    }

    #[test]
    fn a_catalog_name_reads_a_string_or_a_name_field() {
        assert_eq!(name_of(&json!("Logo kit")).as_deref(), Some("Logo kit"));
        assert_eq!(name_of(&json!({"name": " Deck "})).as_deref(), Some("Deck"));
        assert_eq!(name_of(&json!({"title": "Poster"})).as_deref(), Some("Poster"));
        assert_eq!(name_of(&json!({"id": "no-name"})), None);
        assert_eq!(name_of(&json!("  ")), None);
    }

    #[test]
    fn a_project_id_is_one_folder_name_and_never_a_path() {
        assert_eq!(project_id(&json!({"projectId": "acme"})).unwrap(), "acme");
        assert!(project_id(&json!({"projectId": "acme/site"})).is_err());
        assert!(project_id(&json!({"projectId": ".."})).is_err());
        assert!(project_id(&json!({"projectId": "."})).is_err());
        assert!(project_id(&json!({"projectId": " "})).is_err());
        assert!(project_id(&json!({})).is_err());
    }

    #[test]
    fn only_an_html_page_has_a_bundle_export() {
        assert!(is_html_path("index.html"));
        assert!(is_html_path("pages/Hero.HTM"));
        assert!(!is_html_path("tokens.css"));
        assert!(!is_html_path("notes.html.bak"));
    }

    #[test]
    fn a_share_numbers_itself_beside_the_earlier_ones() {
        let dir = std::env::temp_dir().join(format!("codync-studio-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(next_number(&dir).unwrap(), 1);
        std::fs::write(dir.join("artifact-2.html"), "").unwrap();
        std::fs::write(dir.join("notes.html"), "").unwrap();
        assert_eq!(next_number(&dir).unwrap(), 3);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_project_is_one_folder_name_and_a_single_project_needs_no_choice() {
        assert!(single_component("acme"));
        assert!(!single_component("../acme"));
        assert!(!single_component("a/b"));
        let dir = std::env::temp_dir().join(format!("codync-studio-projects-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(dir.join("acme")).unwrap();
        assert_eq!(project_for(&dir, None).unwrap(), "acme");
        assert_eq!(project_for(&dir, Some("acme")).unwrap(), "acme");
        assert!(project_for(&dir, None).is_ok());
        std::fs::create_dir_all(dir.join("beta")).unwrap();
        assert!(project_for(&dir, None).unwrap_err().to_string().contains("pick one"));
        assert!(project_for(&dir, Some("nope")).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn studio_projects_and_renders_explain_an_empty_studio_in_one_sentence() {
        let dir = std::env::temp_dir().join(format!("codync-studio-empty-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let missing = projects_at(&dir.join("projects"), &dir).unwrap_err().to_string();
        assert_eq!(missing, "The studio has no project folders yet; make one in OpenDesign, then try again.");

        let empty = renders_at(&dir.join("renders.json"));
        assert_eq!(empty["renders"].as_array().unwrap().len(), 0);
        assert!(empty["message"].as_str().is_some_and(|text| text.ends_with('.')));

        std::fs::create_dir_all(dir.join("projects/acme")).unwrap();
        let listed = projects_at(&dir.join("projects"), &dir).unwrap();
        assert_eq!(listed["projects"][0]["id"], "acme");
        assert!(listed["projects"][0]["path"].as_str().is_some_and(|path| path.ends_with("acme")));

        std::fs::write(dir.join("renders.json"), json!([{"id": 1, "state": "queued"}]).to_string()).unwrap();
        let queue = renders_at(&dir.join("renders.json"));
        assert_eq!(queue["renders"][0]["state"], "queued");

        std::fs::write(dir.join("renders.json"), "not json").unwrap();
        let broken = renders_at(&dir.join("renders.json"));
        assert!(broken["message"].as_str().is_some_and(|text| text.ends_with('.')));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_project_list_is_sorted_by_name() {
        let dir = std::env::temp_dir().join(format!("codync-studio-sorted-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(dir.join("projects/Zebra")).unwrap();
        std::fs::create_dir_all(dir.join("projects/apple")).unwrap();
        let listed = projects_at(&dir.join("projects"), &dir).unwrap();
        let names: Vec<&str> =
            listed["projects"].as_array().unwrap().iter().map(|p| p["name"].as_str().unwrap()).collect();
        assert_eq!(names, vec!["apple", "Zebra"]);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
