//! Workspace snapshots: one checked zip of a bot's folder, a diff against it, and a selective restore.
//!
//! A snapshot is written under `bots/<bot>/snapshots/<id>.zip`, never inside the workspace, so it can
//! never back itself up. Builds, dependencies, VCS data and caches are skipped by name at every level;
//! a workspace past the limits is refused rather than silently truncated. Restoring first writes a
//! "Before restore" snapshot of the current state, so the restore itself is reversible.

use crate::computer::files;
use anyhow::{Context, Result, anyhow, bail, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{Read as _, Write as _};
use std::path::{Component, Path, PathBuf};

const MANIFEST: &str = "snapshot.json";
const FORMAT: &str = "codync-workspace-snapshot";
const VERSION: u32 = 1;
const MAX_FILES: usize = 20_000;
const MAX_BYTES: u64 = 256 * 1024 * 1024;
const KEEP: usize = 60;
const KEEP_MAX: usize = 500;
const RETENTION: &str = "retention.json";
const SKIP: [&str; 14] = [
    ".git",
    "node_modules",
    "target",
    ".next",
    "dist",
    "build",
    ".cache",
    ".venv",
    "venv",
    "__pycache__",
    ".DS_Store",
    "snapshots",
    ".codync-sandbox-home",
    "uploads-tmp",
];

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct Entry {
    path: String,
    size: u64,
    sha256: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct Manifest {
    format: String,
    version: u32,
    bot_id: String,
    id: String,
    label: String,
    reason: String,
    created_at: i64,
    files: Vec<Entry>,
    bytes: u64,
    skipped: usize,
}

/// How long a bot keeps its snapshots. Saved beside the archives, so it moves with the bot's data
/// and a cleanup can say exactly which archives it would drop.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Retention {
    /// Newest archives kept; older ones are pruned when a snapshot is written.
    pub keep: usize,
    /// Archives older than this many days are dropped too; `None` keeps them by age.
    pub days: Option<u32>,
}

impl Default for Retention {
    fn default() -> Self {
        Self { keep: KEEP, days: None }
    }
}

impl Retention {
    fn parse(value: &Value) -> Result<Self> {
        let keep = value["keep"].as_u64().map_or(KEEP, |keep| usize::try_from(keep).unwrap_or(KEEP));
        ensure!((1..=KEEP_MAX).contains(&keep), "Keep between 1 and {KEEP_MAX} snapshots");
        let days = match value.get("days") {
            None | Some(Value::Null) => None,
            Some(days) => {
                let days = days.as_u64().context("days must be a whole number")?;
                ensure!((1..=3650).contains(&days), "Keep snapshots for 1 to 3650 days, or no limit");
                Some(u32::try_from(days).context("days is too large")?)
            }
        };
        Ok(Self { keep, days })
    }
}

/// `workspaceSnapshots`'s policy: 60 newest by default, with an optional age limit.
pub fn retention(bot: &str) -> Retention {
    let Ok(dir) = folder(bot) else { return Retention::default() };
    let Ok(text) = std::fs::read_to_string(dir.join(RETENTION)) else { return Retention::default() };
    serde_json::from_str::<Retention>(&text).unwrap_or_default()
}

/// `setSnapshotRetention {botId, keep, days?}`: validates and saves the policy, then prunes at once
/// so the answer is the list a client can show without a second call.
pub fn set_retention(bot: &str, body: &Value) -> Result<Value> {
    let policy = Retention::parse(body)?;
    let dir = folder(bot)?;
    std::fs::create_dir_all(&dir)?;
    std::fs::write(dir.join(RETENTION), serde_json::to_string(&policy)?)?;
    prune(bot)?;
    Ok(list(bot))
}

/// `createWorkspaceSnapshot {botId, label?}`. Runs on a blocking thread.
pub fn create(root: &Path, bot: &str, label: &str, reason: &str) -> Result<Value> {
    let manifest = scan(root, bot, label, reason)?;
    let dir = folder(bot)?;
    std::fs::create_dir_all(&dir)?;
    let path = dir.join(format!("{}.zip", manifest.id));
    let partial = dir.join(format!(".partial-{}", uuid::Uuid::new_v4()));
    if let Err(error) = write_zip(root, &partial, &manifest) {
        let _ = std::fs::remove_file(&partial);
        return Err(error);
    }
    std::fs::rename(&partial, &path).with_context(|| format!("keeping {}", path.display()))?;
    prune(bot)?;
    let bytes = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(manifest.bytes);
    Ok(json!({"id": manifest.id, "label": manifest.label, "files": manifest.files.len(),
        "bytes": manifest.bytes, "archiveBytes": bytes, "skipped": manifest.skipped,
        "createdAt": manifest.created_at, "reason": manifest.reason}))
}

/// `workspaceSnapshots {botId}`: newest first, with what each holds and the retention in force.
pub fn list(bot: &str) -> Value {
    let dir = folder(bot).ok();
    let mut snapshots = Vec::new();
    if let Some(dir) = &dir
        && let Ok(entries) = std::fs::read_dir(dir)
    {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("zip") {
                continue;
            }
            let Ok(meta) = read_manifest(&path) else { continue };
            snapshots.push(json!({
                "id": meta.id, "label": meta.label, "reason": meta.reason, "createdAt": meta.created_at,
                "files": meta.files.len(), "bytes": meta.bytes, "archiveBytes": entry.metadata().map(|m| m.len()).unwrap_or(0),
                "skipped": meta.skipped,
            }));
        }
    }
    snapshots.sort_by(|a, b| b["createdAt"].as_i64().cmp(&a["createdAt"].as_i64()));
    let policy = retention(bot);
    let archive_bytes: u64 = snapshots.iter().filter_map(|row| row["archiveBytes"].as_u64()).sum();
    json!({
        "snapshots": snapshots,
        "path": dir.map(|d| d.to_string_lossy().into_owned()),
        "retention": {"keep": policy.keep, "days": policy.days, "archiveBytes": archive_bytes},
    })
}

/// `workspaceSnapshotDiff {botId, snapshotId}`: added, modified and deleted paths since the snapshot.
pub fn diff(root: &Path, bot: &str, id: &str, path: Option<&str>) -> Result<Value> {
    let manifest = read_manifest(&snapshot_path(bot, id)?)?;
    ensure!(manifest.format == FORMAT, "That snapshot isn't a Codync workspace snapshot");
    let filter = path.map(files::normal_for_filter).transpose()?;
    let previous: BTreeMap<String, &Entry> = manifest.files.iter().map(|entry| (entry.path.clone(), entry)).collect();
    let current = scan(root, bot, "", "")?;
    let mut added = Vec::new();
    let mut modified = Vec::new();
    let mut deleted = Vec::new();
    for entry in &current.files {
        if filter.as_ref().is_some_and(|filter| !entry.path.starts_with(filter)) {
            continue;
        }
        match previous.get(&entry.path) {
            None => added.push(json!({"path": entry.path, "size": entry.size})),
            Some(before) if before.sha256 != entry.sha256 => {
                modified.push(json!({"path": entry.path, "size": entry.size, "before": before.size}));
            }
            Some(_) => {}
        }
    }
    for (path, before) in &previous {
        if filter.as_ref().is_some_and(|filter| !path.starts_with(filter)) {
            continue;
        }
        if !current.files.iter().any(|entry| &entry.path == path) {
            deleted.push(json!({"path": path, "size": before.size}));
        }
    }
    Ok(json!({
        "snapshotId": id, "added": added, "modified": modified, "deleted": deleted,
        "files": manifest.files.len(), "bytes": manifest.bytes,
    }))
}

/// A restore the person can approve: the snapshot, the paths that will be written back, and how many
/// files differ. An empty `paths` means every file in the snapshot.
pub fn plan_restore(root: &Path, bot: &str, body: &Value) -> Result<(String, Value)> {
    let id = body["snapshotId"].as_str().context("snapshotId is required")?;
    let manifest = read_manifest(&snapshot_path(bot, id)?)?;
    ensure!(manifest.format == FORMAT, "That snapshot isn't a Codync workspace snapshot");
    let mut paths: Vec<String> = body["paths"]
        .as_array()
        .map(|items| items.iter().filter_map(Value::as_str).map(str::to_owned).collect())
        .unwrap_or_default();
    if paths.is_empty() {
        paths = manifest.files.iter().map(|entry| entry.path.clone()).collect();
    }
    let known: BTreeSet<&str> = manifest.files.iter().map(|entry| entry.path.as_str()).collect();
    let mut selected = Vec::new();
    for path in paths {
        let path = files::normal_for_filter(&path)?;
        ensure!(known.contains(path.as_str()), "{path} isn't in that snapshot");
        selected.push(path);
    }
    selected.sort();
    selected.dedup();
    ensure!(!selected.is_empty(), "Choose at least one file to restore");
    let label = if manifest.label.is_empty() { manifest.id.clone() } else { manifest.label.clone() };
    Ok((
        format!("Restore {} file(s) from {label}", selected.len()),
        json!({"kind": "snapshot.restore", "bot": bot, "snapshotId": id, "paths": selected,
            "label": label, "createdAt": manifest.created_at}),
    ))
}

/// Apply a reviewed restore: snapshot the current workspace first, then copy the selected entries
/// back atomically. No other file is touched and nothing is deleted.
pub fn apply_restore(root: &Path, bot: &str, plan: &Value, actor: &str) -> Result<Value> {
    let id = plan["snapshotId"].as_str().context("invalid plan")?;
    let archive = snapshot_path(bot, id)?;
    let manifest = read_manifest(&archive)?;
    let selected: BTreeSet<&str> =
        plan["paths"].as_array().context("invalid plan")?.iter().filter_map(Value::as_str).collect();
    ensure!(!selected.is_empty(), "Choose at least one file to restore");
    let known: BTreeMap<&str, &Entry> = manifest.files.iter().map(|entry| (entry.path.as_str(), entry)).collect();
    for path in &selected {
        ensure!(known.contains_key(path), "{path} isn't in that snapshot");
    }
    let safety = create(root, bot, "Before restore", "beforeRestore")?;
    let base = std::fs::canonicalize(root).map_err(|_| anyhow!("This bot's folder is missing"))?;
    let mut zip = zip::ZipArchive::new(File::open(&archive)?)?;
    let mut restored = Vec::new();
    for path in selected {
        let entry = known.get(path).context("snapshot member is missing")?;
        let name = format!("files/{path}");
        let mut member = zip.by_name(&name).with_context(|| format!("{path} is missing from the snapshot"))?;
        ensure!(member.size() == entry.size, "{path} changed inside the snapshot");
        let mut bytes = Vec::with_capacity(usize::try_from(entry.size).unwrap_or(0));
        member.read_to_end(&mut bytes)?;
        ensure!(sha256(&bytes) == entry.sha256, "{path} failed its integrity check");
        drop(member);
        let target = target(&base, path)?;
        if let Ok(meta) = std::fs::symlink_metadata(&target) {
            ensure!(!meta.file_type().is_symlink(), "{path} is a link; restore would leave the workspace");
            ensure!(
                std::fs::canonicalize(&target).is_ok_and(|real| real.starts_with(&base)),
                "{path} points outside the workspace"
            );
        }
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let temp = target.with_file_name(format!(".{}.restore", uuid::Uuid::new_v4()));
        std::fs::write(&temp, &bytes)?;
        if std::fs::rename(&temp, &target).is_err() {
            // Windows refuses to rename over an existing file; copy replaces it and keeps the bytes checked.
            std::fs::copy(&temp, &target)?;
            let _ = std::fs::remove_file(&temp);
        }
        files::record(bot, path, "restored", entry.size, Some(&entry.sha256), actor)?;
        restored.push(json!({"path": path, "size": entry.size}));
    }
    Ok(json!({"snapshotId": id, "restored": restored, "safetySnapshot": safety["id"]}))
}

/// Delete one snapshot (through the approval queue). Its files are already in the workspace or other
/// snapshots; nothing in the workspace changes.
pub fn delete(bot: &str, id: &str) -> Result<Value> {
    let path = snapshot_path(bot, id)?;
    std::fs::remove_file(&path).with_context(|| format!("deleting {}", path.display()))?;
    Ok(json!({"deleted": id}))
}

fn folder(bot: &str) -> Result<PathBuf> {
    ensure!(bot.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_'), "invalid bot id");
    Ok(crate::service::data_dir().join("bots").join(bot).join("snapshots"))
}

fn snapshot_path(bot: &str, id: &str) -> Result<PathBuf> {
    ensure!(
        (8..=80).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_'),
        "invalid snapshot id"
    );
    let path = folder(bot)?.join(format!("{id}.zip"));
    ensure!(path.is_file(), "That snapshot no longer exists");
    Ok(path)
}

fn read_manifest(path: &Path) -> Result<Manifest> {
    let mut zip = zip::ZipArchive::new(File::open(path)?)?;
    let mut file = zip.by_name(MANIFEST).context("the snapshot has no manifest")?;
    let mut text = String::new();
    file.read_to_string(&mut text)?;
    Ok(serde_json::from_str(&text)?)
}

fn scan(root: &Path, bot: &str, label: &str, reason: &str) -> Result<Manifest> {
    let base = std::fs::canonicalize(root).map_err(|_| anyhow!("This bot's folder is missing"))?;
    ensure!(base.is_dir(), "This bot's folder is missing");
    let mut files = Vec::new();
    let mut bytes = 0u64;
    let mut skipped = 0usize;
    walk(&base, &base, 0, &mut files, &mut bytes, &mut skipped)?;
    files.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(Manifest {
        format: FORMAT.to_owned(),
        version: VERSION,
        bot_id: bot.to_owned(),
        id: uuid::Uuid::new_v4().to_string(),
        label: label.chars().take(120).collect(),
        reason: reason.chars().take(40).collect(),
        created_at: crate::store::now_ms(),
        files,
        bytes,
        skipped,
    })
}

fn walk(
    base: &Path,
    dir: &Path,
    depth: usize,
    files: &mut Vec<Entry>,
    bytes: &mut u64,
    skipped: &mut usize,
) -> Result<()> {
    ensure!(depth < 32, "This workspace is nested too deeply to snapshot");
    let mut children: Vec<_> = std::fs::read_dir(dir)?.flatten().collect();
    children.sort_by_key(|entry| entry.file_name());
    for entry in children {
        let name = entry.file_name().to_string_lossy().into_owned();
        if SKIP.contains(&name.as_str()) {
            *skipped += 1;
            continue;
        }
        let path = entry.path();
        let Ok(kind) = entry.file_type() else {
            *skipped += 1;
            continue;
        };
        if kind.is_symlink() {
            *skipped += 1;
            continue;
        }
        if kind.is_dir() {
            walk(base, &path, depth + 1, files, bytes, skipped)?;
            continue;
        }
        if !kind.is_file() {
            *skipped += 1;
            continue;
        }
        let size = entry.metadata()?.len();
        ensure!(
            files.len() < MAX_FILES,
            "This workspace has more than {MAX_FILES} files; narrow it before snapshotting"
        );
        ensure!(*bytes + size <= MAX_BYTES, "This workspace is larger than 256 MiB; snapshot a smaller folder");
        let relative = path.strip_prefix(base).context("workspace path escaped")?;
        let text = relative.components().map(|part| part.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/");
        let digest = sha256_path(&path)?;
        files.push(Entry { path: text, size, sha256: digest });
        *bytes += size;
    }
    Ok(())
}

fn write_zip(root: &Path, path: &Path, manifest: &Manifest) -> Result<()> {
    let file = File::create(path)?;
    let mut zip = zip::ZipWriter::new(file);
    let options = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    zip.start_file(MANIFEST, options)?;
    zip.write_all(serde_json::to_string(manifest)?.as_bytes())?;
    let base = std::fs::canonicalize(root)?;
    for entry in &manifest.files {
        let source = target(&base, &entry.path)?;
        zip.start_file(format!("files/{}", entry.path), options)?;
        let mut input = File::open(&source)?;
        std::io::copy(&mut input, &mut zip)?;
    }
    zip.finish()?;
    Ok(())
}

fn prune(bot: &str) -> Result<()> {
    for path in expired(bot).into_iter().filter_map(|row| row["path"].as_str().map(PathBuf::from)) {
        let _ = std::fs::remove_file(path);
    }
    Ok(())
}

/// The archives the retention policy drops right now: everything past `keep`, newest first, plus
/// anything older than `days`. Each row names the archive and its size so a reviewed cleanup shows
/// exactly what it removes. Both a write and an approved cleanup use this one rule.
fn expired(bot: &str) -> Vec<Value> {
    let Ok(dir) = folder(bot) else { return Vec::new() };
    let policy = retention(bot);
    let cutoff = policy.days.map(|days| crate::store::now_ms() - i64::from(days) * 24 * 60 * 60 * 1000);
    let mut zips: Vec<(i64, PathBuf, u64)> = Vec::new();
    if let Ok(entries) = std::fs::read_dir(&dir) {
        for entry in entries.flatten() {
            if entry.path().extension().and_then(|extension| extension.to_str()) != Some("zip") {
                continue;
            }
            let Ok(manifest) = read_manifest(&entry.path()) else { continue };
            let archive = entry.metadata().map(|meta| meta.len()).unwrap_or(0);
            zips.push((manifest.created_at, entry.path(), archive));
        }
    }
    zips.sort_by(|a, b| b.0.cmp(&a.0));
    zips.into_iter()
        .enumerate()
        .filter(|(index, (created, _, _))| *index >= policy.keep || cutoff.is_some_and(|cutoff| *created < cutoff))
        .map(|(_, (created, path, archive_bytes))| {
            json!({
                "id": path.file_stem().map(|stem| stem.to_string_lossy().into_owned()).unwrap_or_default(),
                "path": path.to_string_lossy(),
                "createdAt": created,
                "archiveBytes": archive_bytes,
            })
        })
        .collect()
}

/// `prepareComputerAction` with `snapshot.cleanup`: the retention policy as one reviewed plan.
pub fn plan_cleanup(bot: &str) -> Result<(String, Value)> {
    let rows = expired(bot);
    ensure!(!rows.is_empty(), "Every snapshot is inside the retention policy");
    let ids: Vec<String> = rows.iter().filter_map(|row| row["id"].as_str().map(str::to_owned)).collect();
    let bytes: u64 = rows.iter().filter_map(|row| row["archiveBytes"].as_u64()).sum();
    let policy = retention(bot);
    Ok((
        format!("Delete {} snapshot(s) outside the retention policy ({})", rows.len(), size(bytes)),
        json!({
            "kind": "snapshot.cleanup",
            "bot": bot,
            "snapshotIds": ids,
            "keep": policy.keep,
            "days": policy.days,
            "bytes": bytes,
        }),
    ))
}

/// Apply a reviewed retention cleanup. Only archives still outside the policy are removed, so a
/// snapshot taken or deleted while the dialog was open cannot be lost by a stale review.
pub fn apply_cleanup(bot: &str, plan: &Value) -> Result<Value> {
    let ids: Vec<&str> = plan["snapshotIds"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    ensure!(!ids.is_empty(), "Nothing was chosen");
    let rows = expired(bot);
    let mut deleted = Vec::new();
    let mut bytes = 0u64;
    for id in ids {
        let Some(row) = rows.iter().find(|row| row["id"].as_str() == Some(id)) else {
            bail!("That snapshot is now inside the retention policy; refresh and try again");
        };
        let path = PathBuf::from(row["path"].as_str().context("invalid snapshot")?);
        std::fs::remove_file(&path).with_context(|| format!("deleting {}", path.display()))?;
        bytes += row["archiveBytes"].as_u64().unwrap_or(0);
        deleted.push(id.to_owned());
    }
    Ok(json!({"deleted": deleted, "bytes": bytes}))
}

fn target(root: &Path, path: &str) -> Result<PathBuf> {
    let relative = files::normal_for_filter(path)?;
    let value = Path::new(&relative);
    ensure!(
        !value.is_absolute() && value.components().all(|part| matches!(part, Component::Normal(_) | Component::CurDir)),
        "invalid snapshot path"
    );
    let full = root.join(value);
    let mut ancestor = full.parent().context("invalid snapshot path")?;
    loop {
        match std::fs::canonicalize(ancestor) {
            Ok(real) => {
                ensure!(real.starts_with(root), "snapshot path leaves the workspace");
                break;
            }
            Err(_) => {
                // A missing parent is created on restore; the nearest existing ancestor must still be
                // inside the workspace. Otherwise a symlinked folder could carry the write outside.
                ancestor = ancestor.parent().context("invalid snapshot path")?;
            }
        }
    }
    Ok(full)
}

fn sha256_path(path: &Path) -> Result<String> {
    let mut file = File::open(path)?;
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

fn sha256(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn size(bytes: u64) -> String {
    const MB: u64 = 1024 * 1024;
    if bytes >= MB { format!("{:.1} MB", bytes as f64 / MB as f64) } else { format!("{} KB", bytes.div_ceil(1024)) }
}

/// A snapshot whose creation is forced, used by the panel's "snapshot before a dangerous run".
pub fn auto(root: &Path, bot: &str, label: &str) -> Result<Value> {
    create(root, bot, label, "automatic")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder() -> PathBuf {
        let dir = std::env::temp_dir().join(format!("codync-snapshot-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(dir.join("src/main.rs"), "fn main() {}").unwrap();
        std::fs::create_dir_all(dir.join("node_modules/pkg")).unwrap();
        std::fs::write(dir.join("node_modules/pkg/index.js"), "ignored").unwrap();
        dir
    }

    #[test]
    fn a_snapshot_skips_dependencies_and_diffs_changes() {
        let root = folder();
        let created = create(&root, "bot", "Before edit", "manual").unwrap();
        let id = created["id"].as_str().unwrap();
        assert_eq!(created["files"], 1);
        std::fs::write(root.join("src/main.rs"), "fn main() { }").unwrap();
        std::fs::write(root.join("src/new.rs"), "").unwrap();
        let diff = diff(&root, "bot", id, None).unwrap();
        assert_eq!(diff["modified"].as_array().unwrap().len(), 1);
        assert_eq!(diff["added"].as_array().unwrap().len(), 1);
        std::fs::remove_dir_all(root).ok();
    }

    #[test]
    fn a_selective_restore_brings_back_only_the_named_file() {
        let root = folder();
        let id = create(&root, "bot", "Before edit", "manual").unwrap()["id"].as_str().unwrap().to_owned();
        std::fs::write(root.join("src/main.rs"), "changed").unwrap();
        let plan = plan_restore(&root, "bot", &json!({"snapshotId": id, "paths": ["src/main.rs"]})).unwrap().1;
        apply_restore(&root, "bot", &plan, "owner").unwrap();
        assert_eq!(std::fs::read_to_string(root.join("src/main.rs")).unwrap(), "fn main() {}");
        std::fs::remove_dir_all(root).ok();
    }

    #[test]
    fn an_automatic_snapshot_keeps_its_reason() {
        let root = folder();
        let created = auto(&root, "bot", "Before command").unwrap();
        assert_eq!(created["reason"], "automatic");
        assert_eq!(created["label"], "Before command");
        std::fs::remove_dir_all(root).ok();
    }

    #[test]
    fn the_retention_policy_keeps_the_newest_and_a_cleanup_removes_the_rest() {
        let root = folder();
        let bot = format!("retention-{}", uuid::Uuid::new_v4());
        for label in ["one", "two", "three"] {
            create(&root, &bot, label, "manual").unwrap();
        }
        let saved = set_retention(&bot, &json!({"keep": 2})).unwrap();
        assert_eq!(saved["retention"]["keep"], 2);
        assert_eq!(saved["snapshots"].as_array().unwrap().len(), 2, "saving a policy prunes at once");
        assert_eq!(retention(&bot).keep, 2);
        assert!(set_retention(&bot, &json!({"keep": 0})).is_err(), "a policy keeps at least one");
        assert!(set_retention(&bot, &json!({"keep": 2, "days": 0})).is_err(), "an age limit is at least a day");
        std::fs::remove_dir_all(root).ok();
    }

    #[test]
    fn a_cleanup_plan_names_what_it_removes_and_refuses_nothing_when_empty() {
        let root = folder();
        let bot = format!("cleanup-{}", uuid::Uuid::new_v4());
        for label in ["one", "two"] {
            create(&root, &bot, label, "manual").unwrap();
        }
        assert!(plan_cleanup(&bot).is_err(), "nothing is outside a fresh policy");
        let dir = folder(&bot).unwrap();
        std::fs::write(dir.join(RETENTION), r#"{"keep":1,"days":null}"#).unwrap();
        let (summary, plan) = plan_cleanup(&bot).unwrap();
        assert!(summary.contains("1 snapshot"), "{summary}");
        assert_eq!(plan["snapshotIds"].as_array().unwrap().len(), 1);
        let applied = apply_cleanup(&bot, &plan).unwrap();
        assert_eq!(applied["deleted"].as_array().unwrap().len(), 1);
        assert!(applied["bytes"].as_u64().unwrap() > 0);
        assert_eq!(list(&bot)["snapshots"].as_array().unwrap().len(), 1);
        assert!(apply_cleanup(&bot, &plan).is_err(), "a cleanup plan is not repeatable");
        std::fs::remove_dir_all(root).ok();
    }

    #[cfg(unix)]
    #[test]
    fn target_refuses_a_missing_folder_behind_a_symlink() {
        let root = folder();
        let outside = std::env::temp_dir().join(format!("codync-outside-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&outside).unwrap();
        std::os::unix::fs::symlink(&outside, root.join("linked")).unwrap();
        let base = std::fs::canonicalize(&root).unwrap();
        assert!(target(&base, "linked/new/file.txt").is_err());
        std::fs::remove_dir_all(root).ok();
        std::fs::remove_dir_all(outside).ok();
    }
}
