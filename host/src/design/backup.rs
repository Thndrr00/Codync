//! A bot's Library as one zip, and back again: `backupLibrary` writes the metadata, each artifact's
//! current HTML and its saved versions; `restoreLibrary` checks the whole file before it writes a
//! byte, then restores every artifact and version or none of them.
//!
//! The archive is the host's own (`library.json` plus `artifacts/<id>.html` and
//! `artifacts/<id>.<at>.html`), so a person can also open it and read the HTML. Nothing from another
//! computer is trusted: paths stay below the archive's `artifacts/` folder, and every file's size
//! and SHA-256 must match what the manifest says.

use super::{bot_id, bot_row};
use crate::chat::artifact_versions::{self, Version};
use crate::chat::artifacts::{self, Artifact};
use crate::hub::Hub;
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::sync::Arc;

const FORMAT: &str = "codync-artifact-library";
const VERSION: u32 = 1;
const MANIFEST: &str = "library.json";
/// A library backup at most this large, on disk and once unpacked.
const MAX_BYTES: u64 = 200 * 1024 * 1024;
/// Enough entries for every artifact and every version it may keep.
const MAX_ENTRIES: usize = 4096;
const MAX_ARTIFACTS: usize = 200;

/// What `library.json` says the archive holds.
#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct Manifest {
    format: String,
    version: u32,
    bot_id: String,
    artifacts: Vec<BackedUp>,
}

/// One artifact's details and the versions beside its current HTML.
#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct BackedUp {
    artifact: Artifact,
    #[serde(default)]
    versions: Vec<Version>,
}

/// A checked archive: its manifest and every file, still in memory.
struct Restored {
    manifest: Manifest,
    files: BTreeMap<String, Vec<u8>>,
}

/// `backupLibrary {botId}`: writes `artifacts-backup-<stamp>.zip` in the bot's workspace and
/// answers with its path and what it holds.
pub async fn backup(hub: &Arc<Hub>, b: &Value) -> Result<Value> {
    let bot = bot_id(b)?;
    let row = bot_row(hub, bot)?;
    ensure!(!row.config.is_group(), "a group has no Library to back up");
    let cwd = row.config.cwd.clone();
    ensure!(!cwd.trim().is_empty(), "this bot has no folder yet");
    let artifacts: Vec<Artifact> = artifacts::list(&hub.store, bot).into_iter().filter(Artifact::is_public).collect();
    ensure!(artifacts.len() <= MAX_ARTIFACTS, "a backup holds at most {MAX_ARTIFACTS} artifacts");
    let mut entries = Vec::with_capacity(artifacts.len());
    for mut artifact in artifacts {
        let versions: Vec<Version> = artifact_versions::saved_versions(&hub.store, bot, &artifact.id)
            .into_iter()
            .filter(|version| {
                artifact_versions::version_path(bot, &artifact.id, version.at).is_ok_and(|path| path.is_file())
            })
            .collect();
        artifact.path = None;
        entries.push(BackedUp { artifact, versions });
    }
    let manifest = Manifest { format: FORMAT.to_owned(), version: VERSION, bot_id: bot.to_owned(), artifacts: entries };
    let count = manifest.artifacts.len();
    let owner = bot.to_owned();
    let path = tokio::task::spawn_blocking(move || write_archive(&cwd, &owner, manifest)).await??;
    let bytes = std::fs::metadata(&path).with_context(|| format!("reading {}", path.display()))?.len();
    Ok(json!({
        "path": path.display().to_string(),
        "botId": bot,
        "artifacts": count,
        "bytes": bytes,
    }))
}

/// Blocking: writes the archive whole, so a failed backup leaves no half file.
fn write_archive(cwd: &str, bot: &str, manifest: Manifest) -> Result<PathBuf> {
    let dir = Path::new(cwd);
    ensure!(dir.is_dir(), "your working folder ({cwd}) doesn't exist");
    let stamp = crate::store::now_ms();
    let path = (0..8u32)
        .find_map(|attempt| {
            let name = if attempt == 0 {
                format!("artifacts-backup-{stamp}.zip")
            } else {
                format!("artifacts-backup-{stamp}-{attempt}.zip")
            };
            let path = dir.join(name);
            File::create_new(&path).ok().map(|file| (path, file))
        })
        .context("couldn't create the backup in your workspace")?;
    let (path, file) = path;
    let write = (|| -> Result<()> {
        let mut zip = zip::ZipWriter::new(file);
        let options = zip::write::SimpleFileOptions::default();
        zip.start_file(MANIFEST, options)?;
        zip.write_all(serde_json::to_string(&manifest)?.as_bytes())?;
        let mut total = 0u64;
        for entry in &manifest.artifacts {
            let id = &entry.artifact.id;
            let current = artifacts::html_path(bot, id)?;
            total += write_member(&mut zip, options, &format!("artifacts/{id}.html"), &current, total)?;
            for version in &entry.versions {
                let source = artifact_versions::version_path(bot, id, version.at)?;
                let name = format!("artifacts/{id}.{}.html", version.at);
                total += write_member(&mut zip, options, &name, &source, total)?;
            }
        }
        zip.finish()?;
        Ok(())
    })();
    if let Err(error) = write {
        let _ = std::fs::remove_file(&path);
        return Err(error);
    }
    Ok(path)
}

/// One file into the archive, after checking the running total stays inside the cap.
fn write_member(
    zip: &mut zip::ZipWriter<File>,
    options: zip::write::SimpleFileOptions,
    name: &str,
    source: &Path,
    total: u64,
) -> Result<u64> {
    let bytes = std::fs::read(source).with_context(|| format!("reading {}", source.display()))?;
    let size = u64::try_from(bytes.len())?;
    ensure!(total.saturating_add(size) <= MAX_BYTES, "the Library is larger than 200 MB");
    zip.start_file(name, options)?;
    zip.write_all(&bytes)?;
    Ok(size)
}

/// `restoreLibrary {botId, path}`: checks the whole archive first, then restores every artifact,
/// its HTML and its versions; a file that fails a check restores nothing.
pub async fn restore(hub: &Arc<Hub>, b: &Value) -> Result<Value> {
    let bot = bot_id(b)?;
    let row = bot_row(hub, bot)?;
    ensure!(!row.config.is_group(), "a group has no Library to restore");
    let requested = b["path"].as_str().map(str::trim).filter(|path| !path.is_empty()).context("`path` is required")?;
    let cwd = row.config.cwd.clone();
    let requested = requested.to_owned();
    let restored = tokio::task::spawn_blocking(move || read_archive(&cwd, &requested)).await??;
    ensure!(restored.manifest.bot_id == bot, "this backup belongs to another bot");
    let hub = hub.clone();
    let bot = bot.to_owned();
    tokio::task::spawn_blocking(move || write_restored(&hub, &bot, restored)).await?
}

/// The zip named by `requested`: absolute, or relative to the bot's workspace and never above it.
fn input_path(cwd: &str, requested: &str) -> Result<PathBuf> {
    ensure!(requested.len() <= 2048, "path must be at most 2048 bytes");
    let root = Path::new(cwd).canonicalize().with_context(|| format!("opening {cwd}"))?;
    let requested = Path::new(requested);
    let candidate = if requested.is_absolute() { requested.to_path_buf() } else { root.join(requested) };
    let path = candidate.canonicalize().with_context(|| format!("opening {}", candidate.display()))?;
    if !requested.is_absolute() {
        ensure!(path.starts_with(&root), "path can't leave the bot's workspace");
    }
    ensure!(path.is_file(), "the backup path isn't a file");
    ensure!(
        path.extension().is_some_and(|extension| extension.eq_ignore_ascii_case("zip")),
        "a Library backup is a .zip file"
    );
    Ok(path)
}

/// Blocking: every entry is read into memory and checked before the caller writes anything.
fn read_archive(cwd: &str, requested: &str) -> Result<Restored> {
    let path = input_path(cwd, requested)?;
    let file = File::open(&path).with_context(|| format!("opening {}", path.display()))?;
    let mut zip = zip::ZipArchive::new(file).context("this isn't a Library backup")?;
    ensure!(zip.len() <= MAX_ENTRIES, "the backup has more than {MAX_ENTRIES} files");
    let mut files = BTreeMap::new();
    let mut total = 0u64;
    for index in 0..zip.len() {
        let mut entry = zip.by_index(index)?;
        if entry.is_dir() {
            continue;
        }
        let name = entry.name().map(str::to_owned).unwrap_or_default();
        let Some(path) = entry.enclosed_name() else {
            bail!("the backup holds a path that leaves it: {name}");
        };
        let relative = path.to_string_lossy().replace('\\', "/");
        ensure!(
            relative == MANIFEST || relative.starts_with("artifacts/"),
            "the backup holds an unexpected file: {relative}"
        );
        ensure!(entry.size() <= MAX_BYTES, "{relative} is larger than 200 MB");
        let mut data = Vec::new();
        entry.take(MAX_BYTES + 1).read_to_end(&mut data)?;
        let size = u64::try_from(data.len())?;
        ensure!(size <= MAX_BYTES, "{relative} is larger than 200 MB");
        total = total.saturating_add(size);
        ensure!(total <= MAX_BYTES, "the backup holds more than 200 MB once unpacked");
        files.insert(relative, data);
    }
    let manifest: Manifest =
        serde_json::from_slice(files.get(MANIFEST).with_context(|| format!("the backup has no {MANIFEST}"))?)
            .context("the backup's manifest isn't a Codync Library backup")?;
    ensure!(manifest.format == FORMAT, "the backup's manifest isn't a Codync Library backup");
    ensure!(manifest.version == VERSION, "this backup was made by a newer Codync");
    ensure!(manifest.artifacts.len() <= MAX_ARTIFACTS, "a backup holds at most {MAX_ARTIFACTS} artifacts");
    let mut ids = std::collections::HashSet::new();
    for entry in &manifest.artifacts {
        let id = check_artifact(entry)?;
        ensure!(ids.insert(id.clone()), "the backup repeats an artifact");
        ensure!(entry.artifact.bot_id == manifest.bot_id, "an artifact in the backup belongs to another bot");
        let current =
            files.get(&format!("artifacts/{id}.html")).with_context(|| format!("the backup is missing {id}.html"))?;
        check_file(current, entry.artifact.size, &entry.artifact.sha256, &format!("artifacts/{id}.html"))?;
        for version in &entry.versions {
            let name = format!("artifacts/{id}.{}.html", version.at);
            let bytes = files.get(&name).with_context(|| format!("the backup is missing {name}"))?;
            check_file(bytes, version.size, &version.sha256, &name)?;
        }
    }
    Ok(Restored { manifest, files })
}

/// The artifact's id, checked as one this host can store.
fn check_artifact(entry: &BackedUp) -> Result<String> {
    let id = entry.artifact.id.clone();
    ensure!(uuid::Uuid::parse_str(&id).is_ok(), "the backup holds an invalid artifact id");
    ensure!(
        entry.versions.len() <= artifact_versions::MAX_VERSIONS,
        "an artifact keeps at most {} versions",
        artifact_versions::MAX_VERSIONS
    );
    let mut seen = std::collections::HashSet::new();
    for version in &entry.versions {
        ensure!(seen.insert(version.at), "the backup repeats a version of {id}");
    }
    Ok(id)
}

fn check_file(bytes: &[u8], size: u64, sha256: &str, name: &str) -> Result<()> {
    ensure!(!bytes.is_empty(), "{name} is empty");
    ensure!(u64::try_from(bytes.len())? == size, "{name} isn't the size its manifest names");
    ensure!(
        crate::chat::files::digest_hex(&Sha256::digest(bytes)) == sha256,
        "{name} isn't the file its manifest names"
    );
    Ok(())
}

/// Blocking: writes the files first and the metadata last; a failure removes the files this restore
/// created (a file that was already there is left as the restore wrote it, never deleted).
fn write_restored(hub: &Hub, bot: &str, restored: Restored) -> Result<Value> {
    let root = artifacts::root(bot);
    std::fs::create_dir_all(&root).with_context(|| format!("creating {}", root.display()))?;
    let mut created: Vec<PathBuf> = Vec::new();
    let mut versions = 0usize;
    let outcome = (|| -> Result<()> {
        for entry in &restored.manifest.artifacts {
            let id = &entry.artifact.id;
            let name = format!("artifacts/{id}.html");
            let current = root.join(format!("{id}.html"));
            let existed = current.is_file();
            write_atomic(&current, restored.files.get(&name).context("the backup changed while it was read")?)?;
            if !existed {
                created.push(current);
            }
            for version in &entry.versions {
                let source = format!("artifacts/{id}.{}.html", version.at);
                let dest = artifact_versions::version_path(bot, id, version.at)?;
                let existed = dest.is_file();
                write_atomic(&dest, restored.files.get(&source).context("the backup changed while it was read")?)?;
                if !existed {
                    created.push(dest);
                }
                versions += 1;
            }
        }
        for entry in &restored.manifest.artifacts {
            artifact_versions::replace_versions(&hub.store, bot, &entry.artifact.id, entry.versions.clone())?;
            let mut artifact = entry.artifact.clone();
            artifact.bot_id = bot.to_owned();
            artifact.path = None;
            artifacts::put(hub, &mut artifact)?;
        }
        Ok(())
    })();
    if let Err(error) = outcome {
        for path in created {
            let _ = std::fs::remove_file(path);
        }
        return Err(error);
    }
    Ok(json!({
        "restored": restored.manifest.artifacts.len(),
        "versions": versions,
        "botId": bot,
    }))
}

/// A file whole: a partial file and one rename, as a publish writes its HTML.
fn write_atomic(path: &Path, bytes: &[u8]) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).with_context(|| format!("creating {}", parent.display()))?;
    }
    let partial = path.with_extension("partial");
    std::fs::write(&partial, bytes)?;
    std::fs::rename(&partial, path).with_context(|| format!("writing {}", path.display()))
}
