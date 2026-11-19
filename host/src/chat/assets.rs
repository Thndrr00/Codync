//! The bot's generated media, as the user sees it in the viewer: the images, audio files, videos
//! and GIFs the media tools wrote beside its work, with each one's size and time.
//!
//! Nothing is indexed: a file belongs to the library because of the name a media tool gives it
//! (`image-…png`, `audio-…mp3`, `video-…mp4`), so deleting one by hand in Finder or Explorer is
//! enough to remove it from the list, and a tool can never reach the bot's own source files.

use crate::hub::Hub;
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::path::Path;
use std::sync::Arc;

/// Methods this module answers (see `api::dispatch`): the list a viewer shows and deleting one.
pub const METHODS: &[&str] = &["assets", "deleteAsset"];

/// The `chat` MCP tools: the same list, and deleting one, for the bot itself.
pub const TOOLS: [&str; 2] = ["list_assets", "delete_asset"];

/// A workspace the user filled with renders may hold thousands; this keeps one answer small.
const MAX_LISTED: usize = 500;

pub fn tools() -> [Value; 2] {
    [
        json!({
            "name": TOOLS[0],
            "description": "List the images, audio files, videos and GIFs you generated in your workspace, newest first, with each one's size and time. Use it before making a new version of something, or when the user asks what you made. Only files the media tools wrote are listed.",
            "inputSchema": {"type": "object", "properties": {}},
            "annotations": {"readOnlyHint": true}
        }),
        json!({
            "name": TOOLS[1],
            "description": "Delete one generated image, audio file, video or GIF from your workspace by path, after the user asks for it. Only a file in the asset library can be deleted; anything else in your workspace is refused.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "path": {"type": "string", "description": "The file's path from list_assets, relative to your workspace or absolute inside it."}
                },
                "required": ["path"]
            },
            "annotations": {"readOnlyHint": false, "destructiveHint": true, "idempotentHint": false}
        }),
    ]
}

/// `assets {botId}` → the library; `deleteAsset {botId, path}` → what was removed.
pub fn call(hub: &Arc<Hub>, method: &str, b: &Value) -> Result<Value> {
    let bot = b["botId"].as_str().filter(|bot| !bot.is_empty()).context("botId is required")?;
    match method {
        "assets" => list(hub, bot),
        "deleteAsset" => delete(hub, bot, &b["path"]),
        other => bail!("unknown asset method {other}"),
    }
}

/// `list_assets` / `delete_asset` for the `chat` server, where the bot is the caller.
pub fn tool_call(hub: &Arc<Hub>, bot: &str, name: &str, args: &Value) -> Result<Value> {
    match name {
        "list_assets" => list(hub, bot),
        "delete_asset" => delete(hub, bot, &args["path"]),
        other => bail!("unknown asset tool: {other}"),
    }
}

/// The workspace a bot's generated media lives in; a group has none.
fn workspace(hub: &Hub, bot: &str) -> Result<(String, std::path::PathBuf)> {
    let cwd = crate::chat::media::workspace(hub, bot, "assets")?;
    let dir =
        Path::new(&cwd).canonicalize().with_context(|| format!("your working directory ({cwd}) doesn't exist"))?;
    Ok((cwd, dir))
}

/// Every generated file in the workspace, newest first.
fn list(hub: &Arc<Hub>, bot: &str) -> Result<Value> {
    let (_, dir) = workspace(hub, bot)?;
    let mut found = Vec::new();
    for entry in std::fs::read_dir(&dir).with_context(|| format!("reading {}", dir.display()))? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some(kind) = crate::chat::media::kind_of(&name) else { continue };
        // A symlink is skipped: it points somewhere the library doesn't own.
        let Ok(file_type) = entry.file_type() else { continue };
        if !file_type.is_file() {
            continue;
        }
        let Ok(meta) = entry.metadata() else { continue };
        let modified = meta.modified().ok().and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok());
        found.push(json!({
            "path": entry.path().display().to_string(),
            "name": name,
            "kind": kind,
            "size": meta.len(),
            "modified": modified.map_or(0, |since| i64::try_from(since.as_millis()).unwrap_or(i64::MAX)),
        }));
    }
    // Newest first, then by name so one millisecond's worth of files still has a stable order.
    found.sort_by(|a, b| {
        b["modified"]
            .as_i64()
            .unwrap_or(0)
            .cmp(&a["modified"].as_i64().unwrap_or(0))
            .then_with(|| a["name"].as_str().unwrap_or_default().cmp(b["name"].as_str().unwrap_or_default()))
    });
    let total: u64 = found.iter().filter_map(|item| item["size"].as_u64()).sum();
    found.truncate(MAX_LISTED);
    Ok(json!({"assets": found, "totalSize": total}))
}

/// Removes one generated file after checking it is inside the workspace and is one the media
/// tools wrote.
fn delete(hub: &Arc<Hub>, bot: &str, path: &Value) -> Result<Value> {
    let requested = path.as_str().map(str::trim).filter(|path| !path.is_empty()).context("path is required")?;
    let (cwd, _) = workspace(hub, bot)?;
    let file = crate::chat::media::workspace_file(&cwd, requested, "the asset")?;
    let name = file.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
    ensure!(
        crate::chat::media::kind_of(&name).is_some(),
        "{} isn't a generated asset; only files the media tools wrote can be deleted",
        file.display()
    );
    ensure!(std::fs::symlink_metadata(&file)?.file_type().is_file(), "{} isn't a regular file", file.display());
    std::fs::remove_file(&file).with_context(|| format!("deleting {}", file.display()))?;
    Ok(json!({"deleted": file.display().to_string(), "name": name}))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::remote::identity::Identity;
    use crate::store::{BotConfig, Store};

    /// A store with one bot whose workspace is a fresh folder holding `files`.
    fn hub(name: &str, files: &[&str]) -> (Arc<Hub>, std::path::PathBuf) {
        let dir = std::env::temp_dir().join(format!("codync-assets-{name}-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        for file in files {
            std::fs::write(dir.join(file), b"data").unwrap();
        }
        let store = Store::open(Path::new(":memory:")).unwrap();
        let config: BotConfig =
            serde_json::from_value(json!({"id": "bot", "name": "bot", "cwd": dir.to_string_lossy()})).unwrap();
        store.save_bot(&config).unwrap();
        let hub = Hub::new(store, "assets-test".into(), Identity::load_or_create(&dir).unwrap(), "test".into(), 0);
        (hub, dir)
    }

    #[test]
    fn only_an_asset_inside_the_workspace_is_deleted() {
        let (hub, dir) = hub("delete", &["image-1.png", "src.rs"]);
        let image = dir.join("image-1.png").canonicalize().unwrap();

        let error = call(&hub, "deleteAsset", &json!({"botId": "bot", "path": "src.rs"})).unwrap_err().to_string();
        assert!(error.contains("generated asset"), "{error}");
        assert!(dir.join("src.rs").is_file());

        let error =
            call(&hub, "deleteAsset", &json!({"botId": "bot", "path": "../outside.png"})).unwrap_err().to_string();
        assert!(error.contains("leave your workspace"), "{error}");

        let error = call(&hub, "deleteAsset", &json!({"botId": "bot"})).unwrap_err().to_string();
        assert!(error.contains("path is required"), "{error}");

        let deleted = call(&hub, "deleteAsset", &json!({"botId": "bot", "path": image.to_string_lossy()})).unwrap();
        assert_eq!(deleted["name"], "image-1.png");
        assert!(!image.exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_missing_bot_or_id_says_why() {
        let (hub, dir) = hub("bot", &[]);
        let error = call(&hub, "assets", &json!({"botId": "nobody"})).unwrap_err().to_string();
        assert!(error.contains("Unknown bot"), "{error}");
        let error = call(&hub, "assets", &json!({})).unwrap_err().to_string();
        assert!(error.contains("botId"), "{error}");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
