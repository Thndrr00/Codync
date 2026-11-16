//! An artifact's version history, Grok Bot's way: every publish that replaces an artifact keeps the HTML it replaces,
//! so the user can go back to an earlier version (and forward again, since restoring saves what it replaced). Versions
//! are plain files beside the current one (`artifacts/<id>.<at>.html`) and their details are a newest-first list in the
//! store; the newest ten are kept.

use crate::chat::artifacts::{self, Artifact};
use crate::chat::files;
use crate::hub::Hub;
use crate::store::{Store, now_ms};
use anyhow::{Context as _, Result, anyhow, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// How many versions of an artifact are kept; the oldest file goes when a new one pushes past this.
const MAX_VERSIONS: usize = 10;
const KEY_PREFIX: &str = "artifact.versions.";

/// One saved version of an artifact's HTML.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
struct Version {
    /// When it was published: the artifact's `updated_at` before it was replaced. Also names its file.
    at: i64,
    size: u64,
    sha256: String,
    title: String,
}

fn key(bot: &str, id: &str) -> String {
    format!("{KEY_PREFIX}{bot}.{id}")
}

/// Where a version's HTML lives: `<id>.<at>.html`, sorted beside the published `<id>.html`.
fn version_path(bot: &str, id: &str, at: i64) -> Result<PathBuf> {
    let id = uuid::Uuid::parse_str(id).context("invalid artifact id")?;
    Ok(artifacts::root(bot).join(format!("{id}.{at}.html")))
}

/// The saved versions, newest first (an empty list when none were saved or the record is unreadable).
fn versions(store: &Store, bot: &str, id: &str) -> Vec<Version> {
    store.kv_get(&key(bot, id)).and_then(|json| serde_json::from_str(&json).ok()).unwrap_or_default()
}

/// Saves the artifact's current HTML as a version. Call it before anything replaces that HTML: a publish, a restored
/// version, or the promotion of a staged check-in.
pub fn remember(store: &Store, bot: &str, artifact: &Artifact) -> Result<()> {
    let current = artifacts::html_path(bot, &artifact.id)?;
    if !current.is_file() {
        return Ok(());
    }
    let mut saved = versions(store, bot, &artifact.id);
    // Two save points in the same millisecond share a name: the later state moves to the next free stamp.
    let mut at = artifact.updated_at;
    while saved.iter().any(|kept| kept.at == at) || version_path(bot, &artifact.id, at)?.exists() {
        at += 1;
    }
    let version = Version { at, size: artifact.size, sha256: artifact.sha256.clone(), title: artifact.title.clone() };
    let target = version_path(bot, &artifact.id, version.at)?;
    std::fs::create_dir_all(artifacts::root(bot)).context("creating the artifacts folder")?;
    std::fs::copy(&current, &target)
        .with_context(|| format!("saving the artifact's version in {}", target.display()))?;
    saved.insert(0, version);
    saved.sort_by_key(|version| std::cmp::Reverse(version.at));
    let pruned: Vec<Version> =
        if saved.len() > MAX_VERSIONS { saved.drain(MAX_VERSIONS..).collect() } else { Vec::new() };
    // The list first: a crash may then leave a file without an entry, never an entry without its file.
    store.kv_set(&key(bot, &artifact.id), &serde_json::to_string(&saved)?)?;
    for oldest in pruned {
        remove_version(bot, &artifact.id, oldest.at)?;
    }
    Ok(())
}

/// `artifactVersions {botId, artifactId}` → the saved versions, newest first.
pub fn list(store: &Store, bot: &str, id: &str) -> Vec<Value> {
    versions(store, bot, id)
        .into_iter()
        .map(|version| {
            json!({
                "at": version.at,
                "size": version.size,
                "sha256": version.sha256,
                "title": version.title,
            })
        })
        .collect()
}

/// Makes the version published at `at` the artifact's current HTML again. The state it replaces is saved first, so a
/// restore can itself be undone.
pub fn restore(hub: &Arc<Hub>, bot: &str, id: &str, at: i64) -> Result<Artifact> {
    let mut artifact = artifacts::get(&hub.store, bot, id).ok_or_else(|| anyhow!("unknown artifact"))?;
    ensure!(artifact.is_public(), "artifact is not yet published");
    // Read before remembering: saving the current state may prune the oldest version, this one included.
    let source = version_path(bot, id, at)?;
    let html = std::fs::read(&source).with_context(|| format!("the artifact version at {at} is missing"))?;
    ensure!(!html.is_empty(), "the artifact version is empty");
    let max = crate::design_quotas::artifact_bytes(&hub.store);
    ensure!(
        u64::try_from(html.len())? <= max,
        "an artifact can be at most {} MiB (the design quota for artifacts)",
        max / (1024 * 1024)
    );
    remember(&hub.store, bot, &artifact)?;
    let dest = artifacts::html_path(bot, &artifact.id)?;
    std::fs::create_dir_all(artifacts::root(bot)).context("creating the artifacts folder")?;
    let partial = dest.with_extension("partial");
    std::fs::write(&partial, &html)?;
    std::fs::rename(&partial, &dest)?;
    artifact.size = u64::try_from(html.len())?;
    artifact.sha256 = files::digest_hex(&Sha256::digest(&html));
    artifact.updated_at = now_ms();
    artifacts::put(hub, &mut artifact)?;
    Ok(artifact)
}

/// Deletes every saved version, files and details: a deleted artifact leaves no history behind.
pub fn forget(store: &Store, bot: &str, id: &str) -> Result<()> {
    let artifact = uuid::Uuid::parse_str(id).context("invalid artifact id")?;
    match std::fs::read_dir(artifacts::root(bot)) {
        Ok(entries) => {
            for entry in entries {
                let path = entry?.path();
                if is_version_file(&path, &artifact) {
                    remove(&path)?;
                }
            }
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(e).with_context(|| format!("reading {}", artifacts::root(bot).display())),
    }
    store.kv_delete(&key(bot, id))
}

/// `<id>.<digits>.html`: a version's file, not the current `<id>.html` or a staged `<id>.staged.html`.
fn is_version_file(path: &Path, id: &uuid::Uuid) -> bool {
    let Some(name) = path.file_name().and_then(|name| name.to_str()) else { return false };
    let Some(stamp) = name.strip_prefix(&format!("{id}.")).and_then(|rest| rest.strip_suffix(".html")) else {
        return false;
    };
    !stamp.is_empty() && stamp.bytes().all(|byte| byte.is_ascii_digit())
}

fn remove_version(bot: &str, id: &str, at: i64) -> Result<()> {
    remove(&version_path(bot, id, at)?)
}

fn remove(path: &Path) -> Result<()> {
    match std::fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e).with_context(|| format!("removing {}", path.display())),
    }
}
