//! `exportDesign {botId, artifactId, format}`: an SVG for Figma or a Penpot JSON skeleton.

use super::{artifact_id, bot_id, slug, workspace};
use crate::chat::artifacts;
use crate::design::library::published;
use crate::hub::Hub;
use anyhow::{Context, Result, ensure};
use base64::Engine as _;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Where an export lands in the bot's workspace.
const EXPORTS: &str = "design-exports";
/// The export window: the desktop's own first frame and a video still's.
const WIDTH: u32 = 1440;
const HEIGHT: u32 = 900;

/// `exportDesign {botId, artifactId, format}`: `svg` writes the artifact's render (or a vector
/// skeleton when the host can't capture it) and `penpot` writes a Penpot-compatible JSON skeleton,
/// both under `design-exports/<slug>/` in the bot's workspace.
pub(super) async fn export_design(hub: &Arc<Hub>, b: &Value) -> Result<Value> {
    let bot = bot_id(b)?;
    let id = artifact_id(b)?;
    let format = b["format"].as_str().map(str::trim).map(str::to_ascii_lowercase).unwrap_or_default();
    ensure!(matches!(format.as_str(), "svg" | "penpot"), "`format` must be \"svg\" or \"penpot\"");
    let artifact = published(hub, bot, id)?;
    let workspace = workspace(hub, bot)?;
    let path = export_path(&workspace.path, &artifact.title, &format);
    let folder = path.parent().context("the export has no folder")?;
    std::fs::create_dir_all(folder).with_context(|| format!("creating {}", folder.display()))?;
    let mut captured = false;
    let bytes = match format.as_str() {
        "svg" => {
            let html = artifacts::html_path(bot, id)?;
            let still = std::env::temp_dir().join(format!("codync-export-{}.png", uuid::Uuid::new_v4()));
            let screenshot = match crate::chat::video::capture_still(hub, &html, &still, WIDTH, HEIGHT).await {
                Ok(()) => std::fs::read(&still).ok(),
                Err(_) => None,
            };
            let _ = std::fs::remove_file(&still);
            captured = screenshot.is_some();
            let svg = svg_document(&artifact.title, screenshot.as_deref());
            std::fs::write(&path, svg.as_bytes()).with_context(|| format!("writing {}", path.display()))?;
            svg.len()
        }
        _ => {
            let skeleton = penpot_skeleton(&artifact.title, &artifact.id);
            let text = serde_json::to_string_pretty(&skeleton)?;
            std::fs::write(&path, text.as_bytes()).with_context(|| format!("writing {}", path.display()))?;
            text.len()
        }
    };
    crate::design::webhooks::notify(&hub.store, crate::design::webhooks::Event::Export, bot, id);
    Ok(json!({
        "format": format,
        "path": path.to_string_lossy(),
        "bytes": bytes,
        "screenshot": captured,
        "artifactId": artifact.id,
    }))
}

/// Where an export for `title` in `workspace` lands; the format names its extension.
pub(super) fn export_path(workspace: &Path, title: &str, format: &str) -> PathBuf {
    let slug = slug(title);
    let file = match format {
        "penpot" => format!("{slug}.penpot.json"),
        _ => format!("{slug}.svg"),
    };
    workspace.join(EXPORTS).join(slug).join(file)
}

/// The SVG export: the rendered page when the host captured it, else a titled vector board that
/// keeps the size and points at the artifact instead of pretending to be the page.
pub(super) fn svg_document(title: &str, screenshot: Option<&[u8]>) -> String {
    let title = super::escape(title);
    match screenshot {
        Some(png) => {
            let encoded = base64::engine::general_purpose::STANDARD.encode(png);
            format!(
                "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{WIDTH}\" height=\"{HEIGHT}\" \
                 viewBox=\"0 0 {WIDTH} {HEIGHT}\"><title>{title}</title>\
                 <image width=\"{WIDTH}\" height=\"{HEIGHT}\" href=\"data:image/png;base64,{encoded}\"/></svg>"
            )
        }
        None => format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{WIDTH}\" height=\"{HEIGHT}\" \
             viewBox=\"0 0 {WIDTH} {HEIGHT}\"><title>{title}</title>\
             <rect width=\"{WIDTH}\" height=\"{HEIGHT}\" fill=\"#ffffff\"/>\
             <rect x=\"48\" y=\"48\" width=\"1344\" height=\"804\" rx=\"16\" fill=\"none\" stroke=\"#d0d4da\"/>\
             <text x=\"96\" y=\"140\" font-family=\"system-ui, sans-serif\" font-size=\"40\" fill=\"#16181d\">{title}</text>\
             <text x=\"96\" y=\"184\" font-family=\"system-ui, sans-serif\" font-size=\"18\" fill=\"#666\">\
             OpenDesign export · {WIDTH} × {HEIGHT}</text></svg>"
        ),
    }
}

/// A Penpot file skeleton: the shape its importer reads (a name, one page and a board), with no
/// binary data and no dependency on a Penpot release.
pub(super) fn penpot_skeleton(title: &str, artifact_id: &str) -> Value {
    let page = uuid::Uuid::new_v4().to_string();
    let board = uuid::Uuid::new_v4().to_string();
    let mut objects = serde_json::Map::new();
    objects.insert(
        board.clone(),
        json!({
            "id": board,
            "type": "frame",
            "name": title,
            "x": 0,
            "y": 0,
            "width": WIDTH,
            "height": HEIGHT,
        }),
    );
    json!({
        "version": 1,
        "name": title,
        "fileId": uuid::Uuid::new_v4().to_string(),
        "source": "codync",
        "artifactId": artifact_id,
        "pages": [{
            "id": page,
            "name": "Page 1",
            "objects": Value::Object(objects),
        }]
    })
}
