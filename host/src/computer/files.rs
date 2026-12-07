//! A bot's workspace as a file manager: browse, preview, upload in chunks, download in chunks, and the
//! rename/delete plans a person approves before anything changes.
//!
//! Every path is relative to the bot's folder and canonicalized back inside it, so a symlink or `..`
//! never leaves the workspace. Uploads write beside the workspace and move into place only when the
//! last chunk arrives; a failed upload leaves the original file untouched. Mutations append one line
//! to `bots/<bot>/workspace-history.jsonl`, which is what the per-file history shows.

use crate::LockExt;
use anyhow::{Context, Result, anyhow, bail, ensure};
use base64::Engine as _;
use image::GenericImageView as _;
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};
use std::collections::HashMap;
use std::io::{Read as _, Seek as _, SeekFrom, Write as _};
use std::path::{Component, Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// The largest workspace file the manager reads, writes or lists as downloadable.
pub const MAX_FILE: u64 = 100 * 1024 * 1024;
/// One transfer chunk: the same size as a chat attachment chunk.
pub const CHUNK: u64 = 384 * 1024;
/// How long an unfinished upload keeps its temporary file.
const UPLOAD_TTL: Duration = Duration::from_hours(6);
/// A preview is text up to this size; images are previewed by the client from their chunks.
const PREVIEW: u64 = 128 * 1024;
/// Change events one page of a file's history holds.
pub const HISTORY_PAGE: usize = 50;
/// The most a client may ask for in one page.
const HISTORY_MAX: usize = 200;
/// Lines of the change log one page reads from the end; the log is append-only and unbounded.
const HISTORY_SCAN: usize = 5_000;

/// One workspace's in-progress uploads, keyed by the client's upload id.
#[derive(Default)]
pub struct Uploads(Mutex<HashMap<String, Pending>>);

struct Pending {
    bot: String,
    relative: String,
    temp: PathBuf,
    size: u64,
    started: Instant,
}

impl Uploads {
    fn insert(&self, id: &str, pending: Pending) -> Result<()> {
        let mut map = self.0.locked();
        map.retain(|_, upload| upload.started.elapsed() < UPLOAD_TTL);
        ensure!(!map.contains_key(id), "That upload id is already in use");
        map.insert(id.to_owned(), pending);
        Ok(())
    }

    fn write(&self, id: &str, offset: u64, bytes: &[u8]) -> Result<(String, String, u64)> {
        let mut map = self.0.locked();
        let upload = map.get_mut(id).ok_or_else(|| anyhow!("That upload is gone; start it again"))?;
        ensure!(upload.size == offset, "Upload chunks arrived out of order");
        let next = upload.size + bytes.len() as u64;
        ensure!(next <= MAX_FILE, "A workspace file is at most 100 MiB");
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .open(&upload.temp)
            .with_context(|| format!("writing {}", upload.temp.display()))?;
        file.seek(SeekFrom::Start(offset))?;
        file.write_all(bytes)?;
        upload.size = next;
        Ok((upload.bot.clone(), upload.relative.clone(), next))
    }

    /// Where an unfinished upload stands, so a client that lost its place can resume from `size`
    /// instead of starting the file over. A retry at the current offset is a no-op.
    fn position(&self, id: &str, bot: &str, relative: &str) -> Option<u64> {
        let map = self.0.locked();
        let upload = map.get(id)?;
        (upload.bot == bot && upload.relative == relative).then_some(upload.size)
    }

    fn take(&self, id: &str) -> Option<Pending> {
        self.0.locked().remove(id)
    }
}

/// `listComputerFiles`'s data: folders first, with size and modified time for the manager.
pub fn list(root: &Path, relative: &str) -> Result<Value> {
    let dir = resolve_dir(root, relative)?;
    let mut rows = Vec::new();
    for entry in std::fs::read_dir(&dir)?.flatten().take(500) {
        let Ok(kind) = entry.file_type() else { continue };
        let Ok(meta) = entry.metadata() else { continue };
        let name = entry.file_name().to_string_lossy().into_owned();
        rows.push(json!({
            "name": name,
            "directory": kind.is_dir(),
            "link": kind.is_symlink(),
            "size": if kind.is_file() { meta.len() } else { 0 },
            "modified": modified(&meta),
        }));
    }
    rows.sort_by(|a, b| {
        b["directory"].as_bool().cmp(&a["directory"].as_bool()).then_with(|| {
            a["name"]
                .as_str()
                .unwrap_or_default()
                .to_lowercase()
                .cmp(&b["name"].as_str().unwrap_or_default().to_lowercase())
        })
    });
    Ok(json!({"items": rows, "truncated": rows.len() == 500}))
}

/// A display name and what the viewer can do with it. `image` names the browser-readable formats the
/// desktop, iPhone and Android viewers show inline.
pub fn info(root: &Path, relative: &str) -> Result<Value> {
    let file = resolve_file(root, relative)?;
    let meta = std::fs::metadata(&file)?;
    ensure!(meta.is_file(), "Only files can be opened");
    let name = file.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let sha256 = sha256(&file)?;
    Ok(json!({
        "name": name,
        "path": relative.trim_matches('/'),
        "size": meta.len(),
        "sha256": sha256,
        "modified": modified(&meta),
        "mime": mime(&name),
        "image": matches!(mime(&name), Some("image/png" | "image/jpeg" | "image/webp")),
        "text": is_text(&name),
    }))
}

/// Up to 128 KiB of UTF-8 text, or a marker for anything else. Binary files never reach a text view.
pub fn preview(root: &Path, relative: &str) -> Result<Value> {
    let file = resolve_file(root, relative)?;
    let meta = std::fs::metadata(&file)?;
    ensure!(meta.is_file(), "Only files can be previewed");
    let mut handle = std::fs::File::open(&file)?;
    let mut bytes = Vec::new();
    handle.by_ref().take(PREVIEW + 1).read_to_end(&mut bytes)?;
    let truncated = bytes.len() as u64 > PREVIEW;
    bytes.truncate(PREVIEW as usize);
    let name = file.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let mime = mime(&name);
    let image = matches!(mime, Some("image/png" | "image/jpeg" | "image/webp"));
    let binary = || {
        Ok(json!({"text": null, "binary": true, "image": image, "mime": mime,
            "truncated": truncated, "size": meta.len()}))
    };
    if mime.is_some() || bytes.contains(&0) {
        return binary();
    }
    match String::from_utf8(bytes) {
        Ok(text) => Ok(json!({"text": text, "binary": false, "image": false, "mime": null,
            "truncated": truncated, "size": meta.len()})),
        Err(_) => binary(),
    }
}

/// A small PNG of an image workspace file for the terminal UI's half-block preview. The host
/// resizes it, so a 20 MiB photo never travels as a 20 MiB base64 answer.
pub fn image_preview(root: &Path, relative: &str) -> Result<Value> {
    const MAX_IMAGE: u64 = 20 * 1024 * 1024;
    let file = resolve_file(root, relative)?;
    let meta = std::fs::metadata(&file)?;
    ensure!(meta.is_file() && meta.len() <= MAX_IMAGE, "Image previews are limited to 20 MiB");
    let mime = mime(&file.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default())
        .filter(|mime| matches!(*mime, "image/png" | "image/jpeg" | "image/webp"))
        .context("That file is not a previewable image")?;
    let bytes = std::fs::read(&file)?;
    let decoded = image::load_from_memory(&bytes).context("That image could not be decoded")?;
    let thumbnail = decoded.thumbnail(480, 480);
    let mut png = std::io::Cursor::new(Vec::new());
    thumbnail.write_to(&mut png, image::ImageFormat::Png)?;
    Ok(json!({
        "data": base64::engine::general_purpose::STANDARD.encode(png.into_inner()),
        "mime": mime,
        "name": file.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
        "width": thumbnail.width(),
        "height": thumbnail.height(),
    }))
}

/// The chunk at `offset`, at most [`CHUNK`] bytes, base64 encoded.
pub fn download(root: &Path, relative: &str, offset: u64) -> Result<Value> {
    let file = resolve_file(root, relative)?;
    let meta = std::fs::metadata(&file)?;
    ensure!(meta.is_file(), "Only files can be downloaded");
    ensure!(meta.len() <= MAX_FILE, "A workspace download is at most 100 MiB");
    ensure!(offset <= meta.len(), "The offset is past the end of the file");
    let mut handle = std::fs::File::open(&file)?;
    handle.seek(SeekFrom::Start(offset))?;
    let mut bytes = Vec::new();
    handle.take(CHUNK).read_to_end(&mut bytes)?;
    let name = file.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    Ok(json!({
        "data": base64::engine::general_purpose::STANDARD.encode(&bytes),
        "offset": offset,
        "size": meta.len(),
        "mime": mime(&name),
    }))
}

/// The first chunk of a new upload, or the next chunk of one already started.
///
/// A client that lost track of an upload (its reply was lost, or the app restarted) asks with the
/// same `uploadId` and `path`, offset 0 and no data: the answer carries `resume`, the byte count the
/// host already holds, so the client continues from there instead of starting the file over. A chunk
/// the host already wrote is accepted as a retry rather than failing as out of order.
pub fn upload(uploads: &Uploads, bot: &str, root: &Path, body: &Value, actor: &str) -> Result<Value> {
    let path = body["path"].as_str().unwrap_or_default().trim_matches('/');
    ensure!(!path.is_empty(), "Name the file to upload");
    let relative = normal(path)?;
    let id = body["uploadId"].as_str().context("uploadId is required")?;
    ensure!(
        (8..=80).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_'),
        "Use a plain upload id"
    );
    let offset = body["offset"].as_u64().context("offset must be a nonnegative integer")?;
    let data = body["data"].as_str().unwrap_or_default();
    let bytes = base64::engine::general_purpose::STANDARD.decode(data)?;
    ensure!(bytes.len() as u64 <= CHUNK + 4096, "An upload chunk is at most 384 KiB");
    let done = body["done"].as_bool().unwrap_or(false);
    if offset == 0 && bytes.is_empty() && !done {
        // A client asking where to resume an upload it already started.
        let size = uploads.position(id, bot, &relative);
        return Ok(json!({
            "uploadId": id,
            "resume": size,
            "size": size.unwrap_or(0),
            "done": false,
        }));
    }
    if offset == 0 && uploads.position(id, bot, &relative).is_none() {
        let target = resolve_new(root, &relative)?;
        ensure!(std::fs::symlink_metadata(&target).is_err(), "That file already exists; rename or delete it first");
        ensure!(target.parent().is_some_and(|parent| parent.is_dir()), "That folder doesn't exist");
        let temp = temporary(bot)?;
        std::fs::File::create(&temp)?;
        uploads.insert(
            id,
            Pending { bot: bot.to_owned(), relative: relative.clone(), temp, size: 0, started: Instant::now() },
        )?;
    }
    // A retried chunk the host already wrote is not an error: report the position and go on.
    if let Some(size) = uploads.position(id, bot, &relative)
        && offset < size
        && offset + bytes.len() as u64 <= size
    {
        return Ok(json!({"uploadId": id, "size": size, "done": false, "retried": true}));
    }
    let (owner, stored, size) = uploads.write(id, offset, &bytes)?;
    ensure!(owner == bot && stored == relative, "That upload belongs to another file");
    if !done {
        return Ok(json!({"uploadId": id, "size": size, "done": false}));
    }
    let pending = uploads.take(id).context("That upload is gone; start it again")?;
    let target = resolve_new(root, &pending.relative)?;
    ensure!(
        std::fs::symlink_metadata(&target).is_err(),
        "That file appeared while it was uploading; rename or delete it first"
    );
    let sha256 = sha256(&pending.temp)?;
    finish_upload(&pending.temp, &target, root)?;
    record(bot, &pending.relative, "uploaded", size, Some(&sha256), actor)?;
    Ok(json!({
        "uploadId": id,
        "path": pending.relative,
        "size": size,
        "sha256": sha256,
        "done": true,
    }))
}

fn temporary(bot: &str) -> Result<PathBuf> {
    let dir = crate::service::data_dir().join("bots").join(bot).join("uploads-tmp");
    std::fs::create_dir_all(&dir)?;
    Ok(dir.join(uuid::Uuid::new_v4().to_string()))
}

/// Move an upload across volumes: a rename when it can, a copy and remove otherwise.
fn finish_upload(temp: &Path, target: &Path, root: &Path) -> Result<()> {
    if std::fs::rename(temp, target).is_ok() {
        return Ok(());
    }
    let copy = target.with_file_name(format!(".{}.partial", uuid::Uuid::new_v4()));
    std::fs::copy(temp, &copy).with_context(|| format!("copying into {}", root.display()))?;
    std::fs::rename(&copy, target)?;
    std::fs::remove_file(temp).ok();
    Ok(())
}

/// The per-file change log, newest last. A renamed file keeps both its old and new paths in one row.
///
/// Pages from the newest event: `before` is the number of matching events to skip (what the previous
/// page's `next` returned). `next` is `null` once the end of the log is in sight.
pub fn history(root: &Path, bot: &str, relative: &str, before: Option<usize>, limit: Option<usize>) -> Result<Value> {
    let file = resolve_file(root, relative).unwrap_or_else(|_| root.join(relative));
    let name = file.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let log = crate::service::data_dir().join("bots").join(bot).join("workspace-history.jsonl");
    let page = limit.unwrap_or(HISTORY_PAGE).clamp(1, HISTORY_MAX);
    let skip = before.unwrap_or(0);
    let mut matched = Vec::new();
    let mut scanned = 0usize;
    if let Ok(text) = std::fs::read_to_string(&log) {
        for line in text.lines().rev() {
            if scanned == HISTORY_SCAN {
                break;
            }
            scanned += 1;
            let Ok(event) = serde_json::from_str::<Value>(line) else { continue };
            let path = event["path"].as_str().unwrap_or_default();
            let from = event["from"].as_str().unwrap_or_default();
            if path == relative || from == relative {
                matched.push(event);
            }
        }
    }
    let events: Vec<Value> = matched.iter().skip(skip).take(page).cloned().collect();
    let next = skip + events.len();
    Ok(json!({
        "path": relative,
        "name": name,
        "events": events,
        "total": matched.len(),
        "page": page,
        "next": (next < matched.len()).then_some(next),
    }))
}

/// Append one change. Synchronous because every caller already runs off the async runtime.
pub fn record(bot: &str, path: &str, action: &str, size: u64, sha256: Option<&str>, actor: &str) -> Result<()> {
    record_move(bot, path, None, action, size, sha256, actor)
}

/// A rename records both names so either file's history shows it.
pub fn record_move(
    bot: &str,
    path: &str,
    from: Option<&str>,
    action: &str,
    size: u64,
    sha256: Option<&str>,
    actor: &str,
) -> Result<()> {
    let dir = crate::service::data_dir().join("bots").join(bot);
    std::fs::create_dir_all(&dir)?;
    let line = json!({
        "at": crate::store::now_ms(),
        "path": path,
        "from": from,
        "action": action,
        "size": size,
        "sha256": sha256,
        "actor": actor,
    });
    let mut file = std::fs::OpenOptions::new().create(true).append(true).open(dir.join("workspace-history.jsonl"))?;
    writeln!(file, "{line}")?;
    Ok(())
}

/// A validated rename the person can approve. The source's digest is bound into the plan, so a file
/// that changed while the dialog was open is refused rather than renamed under a stale name.
pub fn plan_rename(bot: &str, root: &Path, body: &Value) -> Result<(String, Value)> {
    let from = normal(body["path"].as_str().context("path is required")?)?;
    let name = body["name"].as_str().context("name is required")?.trim().to_owned();
    ensure!(!name.is_empty() && name.len() <= 200, "Use a file name of 1 to 200 characters");
    ensure!(!name.contains(['/', '\\', '\0']) && name != "." && name != "..", "A file name can't contain a folder");
    let source = resolve_file(root, &from)?;
    let meta = std::fs::metadata(&source)?;
    ensure!(meta.len() <= MAX_FILE, "A workspace file is at most 100 MiB");
    let parent = source.parent().context("The file has no folder")?;
    let target = resolve_new(root, &join(&from, &name))?;
    ensure!(std::fs::symlink_metadata(&target).is_err(), "A file with that name already exists");
    ensure!(target.parent() == Some(parent), "A rename stays in the same folder");
    let sha256 = sha256(&source)?;
    Ok((
        format!("Rename {from} to {name}"),
        json!({"kind": "file.rename", "path": from, "from": from, "to": join(&from, &name), "name": name,
            "size": meta.len(), "sha256": sha256, "bot": bot}),
    ))
}

/// A validated delete. Only a regular file inside the workspace is ever removed.
pub fn plan_delete(bot: &str, root: &Path, body: &Value) -> Result<(String, Value)> {
    let path = normal(body["path"].as_str().context("path is required")?)?;
    let file = resolve_file(root, &path)?;
    let meta = std::fs::metadata(&file)?;
    ensure!(meta.is_file(), "Only a file can be deleted here");
    ensure!(meta.len() <= MAX_FILE, "A workspace file is at most 100 MiB");
    let sha256 = sha256(&file)?;
    Ok((
        format!("Delete {path}"),
        json!({"kind": "file.delete", "path": path, "size": meta.len(), "sha256": sha256, "bot": bot}),
    ))
}

/// Apply a reviewed rename. Returns the event the history now holds.
pub fn apply_rename(bot: &str, root: &Path, plan: &Value, actor: &str) -> Result<Value> {
    let from = normal(plan["from"].as_str().context("invalid plan")?)?;
    let to = normal(plan["to"].as_str().context("invalid plan")?)?;
    ensure!(plan["sha256"].as_str().is_some_and(|sha| sha.len() == 64), "invalid plan");
    let source = resolve_file(root, &from)?;
    let expected = plan["sha256"].as_str().unwrap_or_default();
    ensure!(sha256(&source)? == expected, "The file changed after you reviewed it; reopen the rename");
    let target = resolve_new(root, &to)?;
    ensure!(std::fs::symlink_metadata(&target).is_err(), "A file with that name already exists");
    std::fs::rename(&source, &target).with_context(|| format!("renaming {from}"))?;
    let size = std::fs::metadata(&target)?.len();
    record_move(bot, &to, Some(&from), "renamed", size, Some(expected), actor)?;
    Ok(json!({"path": to, "from": from, "size": size}))
}

/// Apply a reviewed delete.
pub fn apply_delete(bot: &str, root: &Path, plan: &Value, actor: &str) -> Result<Value> {
    let path = normal(plan["path"].as_str().context("invalid plan")?)?;
    let file = resolve_file(root, &path)?;
    let expected = plan["sha256"].as_str().unwrap_or_default();
    let meta = std::fs::metadata(&file)?;
    ensure!(sha256(&file)? == expected, "The file changed after you reviewed it; reopen the delete");
    std::fs::remove_file(&file).with_context(|| format!("deleting {path}"))?;
    record(bot, &path, "deleted", meta.len(), Some(expected), actor)?;
    Ok(json!({"path": path, "size": meta.len()}))
}

/// A normalized relative path, for the snapshot module's manifest and filter checks.
pub fn normal_for_filter(path: &str) -> Result<String> {
    normal(path)
}

/// Refuse a path that isn't relative, or that walks up.
fn normal(path: &str) -> Result<String> {
    ensure!(!path.is_empty(), "Use a path inside the workspace");
    ensure!(path.len() <= 4096, "The path is too long");
    let value = Path::new(path);
    ensure!(!value.is_absolute(), "Use a relative workspace path");
    let mut parts = Vec::new();
    for part in value.components() {
        match part {
            Component::Normal(part) => parts.push(part.to_string_lossy().into_owned()),
            Component::CurDir => {}
            _ => bail!("Use a relative workspace path without parent traversal"),
        }
    }
    ensure!(!parts.is_empty(), "Use a path inside the workspace");
    Ok(parts.join("/"))
}

fn join(path: &str, name: &str) -> String {
    match path.rsplit_once('/') {
        Some((folder, _)) => format!("{folder}/{name}"),
        None => name.to_owned(),
    }
}

fn resolve_dir(root: &Path, relative: &str) -> Result<PathBuf> {
    let base = std::fs::canonicalize(root).map_err(|_| anyhow!("This bot's folder is missing"))?;
    let clean = if relative.trim_matches('/').is_empty() { String::new() } else { normal(relative)? };
    let path = if clean.is_empty() { base.clone() } else { base.join(clean) };
    let path = std::fs::canonicalize(&path).map_err(|_| anyhow!("That folder no longer exists"))?;
    ensure!(path.starts_with(&base), "That path is outside this bot's folder");
    ensure!(path.is_dir(), "That path is not a folder");
    Ok(path)
}

fn resolve_file(root: &Path, relative: &str) -> Result<PathBuf> {
    let base = std::fs::canonicalize(root).map_err(|_| anyhow!("This bot's folder is missing"))?;
    let clean = normal(relative)?;
    let path = base.join(clean);
    let path = std::fs::canonicalize(&path).map_err(|_| anyhow!("That file no longer exists"))?;
    ensure!(path.starts_with(&base), "That path is outside this bot's folder");
    ensure!(path.is_file(), "That path is not a regular file");
    Ok(path)
}

/// A path whose parent exists and stays inside the workspace; the file itself may not exist yet.
fn resolve_new(root: &Path, relative: &str) -> Result<PathBuf> {
    let base = std::fs::canonicalize(root).map_err(|_| anyhow!("This bot's folder is missing"))?;
    let clean = normal(relative)?;
    let path = Path::new(&clean);
    let parent = path.parent().context("Use a file inside the workspace")?;
    let parent = std::fs::canonicalize(base.join(parent)).map_err(|_| anyhow!("That folder no longer exists"))?;
    ensure!(parent.starts_with(&base), "That path is outside this bot's folder");
    ensure!(parent.is_dir(), "That path is not a folder");
    let name = path.file_name().context("Use a file name")?;
    Ok(parent.join(name))
}

fn sha256(path: &Path) -> Result<String> {
    let mut file = std::fs::File::open(path)?;
    let mut hash = Sha256::new();
    let mut buffer = vec![0u8; 64 * 1024];
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hash.update(&buffer[..read]);
    }
    Ok(format!("{:x}", hash.finalize()))
}

fn modified(meta: &std::fs::Metadata) -> Option<u64> {
    meta.modified()
        .ok()
        .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|age| u64::try_from(age.as_millis()).unwrap_or(u64::MAX))
}

/// The browser MIME type for the formats Codync previews; everything else downloads as bytes.
pub fn mime(name: &str) -> Option<&'static str> {
    let extension = name.rsplit_once('.')?.1.to_ascii_lowercase();
    Some(match extension.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        "pdf" => "application/pdf",
        _ => return None,
    })
}

fn is_text(name: &str) -> bool {
    let Some((_, extension)) = name.rsplit_once('.') else { return true };
    !matches!(
        extension.to_ascii_lowercase().as_str(),
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "pdf" | "zip" | "gz" | "tar" | "mp4" | "mov" | "mp3" | "wav"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use base64::Engine as _;

    fn folder() -> PathBuf {
        let dir = std::env::temp_dir().join(format!("codync-workspace-files-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(dir.join("notes")).unwrap();
        std::fs::write(dir.join("notes/today.md"), "hola").unwrap();
        dir
    }

    #[test]
    fn refuses_paths_that_leave_the_workspace() {
        assert!(normal("../secret").is_err());
        assert!(normal("/etc/passwd").is_err());
        assert_eq!(normal("./notes/today.md").unwrap(), "notes/today.md");
        let root = folder();
        assert!(resolve_file(&root, "notes/today.md").is_ok());
        assert!(resolve_file(&root, "../../etc/passwd").is_err());
        std::fs::remove_dir_all(root).ok();
    }

    #[test]
    fn lists_folders_first_with_metadata() {
        let root = folder();
        let page = list(&root, "").unwrap();
        let items = page["items"].as_array().unwrap();
        assert_eq!(items[0]["name"], "notes");
        assert_eq!(items[0]["directory"], true);
        let inside = list(&root, "notes").unwrap();
        assert_eq!(inside["items"][0]["size"], 4);
        std::fs::remove_dir_all(root).ok();
    }

    #[test]
    fn previews_text_and_refuses_binary_as_text() {
        let root = folder();
        assert_eq!(preview(&root, "notes/today.md").unwrap()["text"], "hola");
        std::fs::write(root.join("blob.bin"), [0u8, 1, 2]).unwrap();
        assert_eq!(preview(&root, "blob.bin").unwrap()["binary"], true);
        std::fs::remove_dir_all(root).ok();
    }

    #[test]
    fn a_plan_is_bound_to_the_file_it_reviewed() {
        let root = folder();
        let plan = plan_delete("bot", &root, &json!({"path": "notes/today.md"})).unwrap().1;
        std::fs::write(root.join("notes/today.md"), "changed").unwrap();
        assert!(apply_delete("bot", &root, &plan, "owner").is_err());
        std::fs::remove_dir_all(root).ok();
    }

    fn chunk(data: &[u8]) -> String {
        base64::engine::general_purpose::STANDARD.encode(data)
    }

    #[test]
    fn upload_chunks_must_be_in_order_and_finalize_once() {
        let root = folder();
        let uploads = Uploads::default();
        let id = "upload-1234";
        upload(
            &uploads,
            "bot",
            &root,
            &json!({"path":"new.txt","uploadId":id,"offset":0,"data":chunk(b"abc"),"done":false}),
            "owner:local",
        )
        .unwrap();
        assert!(
            upload(
                &uploads,
                "bot",
                &root,
                &json!({"path":"new.txt","uploadId":id,"offset":4,"data":chunk(b"x"),"done":false}),
                "owner:local"
            )
            .is_err()
        );
        upload(
            &uploads,
            "bot",
            &root,
            &json!({"path":"new.txt","uploadId":id,"offset":3,"data":chunk(b"def"),"done":true}),
            "owner:local",
        )
        .unwrap();
        assert_eq!(std::fs::read_to_string(root.join("new.txt")).unwrap(), "abcdef");
        std::fs::remove_dir_all(root).ok();
    }

    #[test]
    fn upload_refuses_an_oversized_chunk_and_does_not_replace_a_file() {
        let root = folder();
        let uploads = Uploads::default();
        assert!(upload(
            &uploads,
            "bot",
            &root,
            &json!({"path":"huge.bin","uploadId":"upload-5678","offset":0,"data":chunk(&vec![0u8; 400_000]),"done":false}),
            "owner:local"
        )
        .is_err());
        assert!(
            upload(
                &uploads,
                "bot",
                &root,
                &json!({"path":"notes/today.md","uploadId":"upload-9012","offset":0,"data":"","done":true}),
                "owner:local"
            )
            .is_err()
        );
        assert_eq!(std::fs::read_to_string(root.join("notes/today.md")).unwrap(), "hola");
        std::fs::remove_dir_all(root).ok();
    }

    #[test]
    fn download_refuses_an_offset_past_the_end() {
        let root = folder();
        assert!(download(&root, "notes/today.md", 5).is_err());
        let page = download(&root, "notes/today.md", 0).unwrap();
        assert_eq!(page["size"], 4);
        std::fs::remove_dir_all(root).ok();
    }

    #[test]
    fn download_refuses_a_file_above_the_limit() {
        let root = folder();
        let huge = std::fs::File::create(root.join("huge.bin")).unwrap();
        huge.set_len(MAX_FILE + 1).unwrap();
        assert!(download(&root, "huge.bin", 0).is_err());
        std::fs::remove_dir_all(root).ok();
    }

    #[test]
    fn an_image_preview_is_a_small_png() {
        let root = folder();
        let image = image::RgbaImage::from_pixel(640, 480, image::Rgba([10, 20, 30, 255]));
        image.save(root.join("photo.png")).unwrap();
        let preview = image_preview(&root, "photo.png").unwrap();
        let png = base64::engine::general_purpose::STANDARD.decode(preview["data"].as_str().unwrap()).unwrap();
        assert!(png.starts_with(b"\x89PNG"));
        assert!(preview["width"].as_u64().unwrap() <= 480);
        std::fs::remove_dir_all(root).ok();
    }

    #[test]
    fn an_image_preview_names_a_file_that_is_not_an_image() {
        let root = folder();
        std::fs::write(root.join("notes.txt"), "hola").unwrap();
        let error = image_preview(&root, "notes.txt").unwrap_err().to_string();
        assert!(error.contains("not a previewable image"), "{error}");
        std::fs::remove_dir_all(root).ok();
    }

    #[test]
    fn history_lists_only_the_named_file() {
        let root = folder();
        let bot = format!("history-{}", uuid::Uuid::new_v4());
        record(&bot, "notes/today.md", "uploaded", 4, None, "owner:local").unwrap();
        record(&bot, "notes/other.md", "deleted", 1, None, "owner:local").unwrap();
        let events = history(&root, &bot, "notes/today.md", None, None).unwrap();
        assert_eq!(events["events"].as_array().unwrap().len(), 1);
        assert_eq!(events["events"][0]["path"], "notes/today.md");
        std::fs::remove_dir_all(root).ok();
    }

    #[test]
    fn history_pages_newest_first_until_the_end() {
        let root = folder();
        let bot = format!("paged-{}", uuid::Uuid::new_v4());
        for index in 0..7 {
            record(&bot, "notes/today.md", "uploaded", index, None, "owner:local").unwrap();
        }
        let first = history(&root, &bot, "notes/today.md", None, Some(3)).unwrap();
        let sizes: Vec<u64> =
            first["events"].as_array().unwrap().iter().map(|event| event["size"].as_u64().unwrap()).collect();
        assert_eq!(sizes, [6, 5, 4], "newest event first");
        assert_eq!(first["total"], 7);
        assert_eq!(first["next"], 3);
        let second = history(&root, &bot, "notes/today.md", Some(3), Some(3)).unwrap();
        assert_eq!(second["next"], 6);
        let last = history(&root, &bot, "notes/today.md", Some(6), Some(3)).unwrap();
        assert_eq!(last["events"].as_array().unwrap().len(), 1);
        assert!(last["next"].is_null(), "the last page has nothing after it");
        std::fs::remove_dir_all(root).ok();
    }

    #[test]
    fn an_upload_reports_where_to_resume_and_accepts_a_repeated_chunk() {
        let root = folder();
        let uploads = Uploads::default();
        let id = "resume-1234";
        upload(
            &uploads,
            "bot",
            &root,
            &json!({"path":"big.bin","uploadId":id,"offset":0,"data":chunk(b"abc"),"done":false}),
            "owner:local",
        )
        .unwrap();
        let asked = upload(
            &uploads,
            "bot",
            &root,
            &json!({"path":"big.bin","uploadId":id,"offset":0,"data":"","done":false}),
            "owner:local",
        )
        .unwrap();
        assert_eq!(asked["resume"], 3, "the host names the byte it already holds");
        let retried = upload(
            &uploads,
            "bot",
            &root,
            &json!({"path":"big.bin","uploadId":id,"offset":0,"data":chunk(b"abc"),"done":false}),
            "owner:local",
        )
        .unwrap();
        assert_eq!(retried["retried"], true);
        assert_eq!(retried["size"], 3);
        upload(
            &uploads,
            "bot",
            &root,
            &json!({"path":"big.bin","uploadId":id,"offset":3,"data":chunk(b"def"),"done":true}),
            "owner:local",
        )
        .unwrap();
        assert_eq!(std::fs::read_to_string(root.join("big.bin")).unwrap(), "abcdef");
        let gone = upload(
            &uploads,
            "bot",
            &root,
            &json!({"path":"big.bin","uploadId":id,"offset":0,"data":"","done":false}),
            "owner:local",
        )
        .unwrap();
        assert!(gone["resume"].is_null(), "a finished upload has nothing to resume");
        std::fs::remove_dir_all(root).ok();
    }
}
