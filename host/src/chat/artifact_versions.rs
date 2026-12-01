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
pub(crate) const MAX_VERSIONS: usize = 10;
const KEY_PREFIX: &str = "artifact.versions.";
/// How long versions are kept by default, in days; `0` keeps every version until the ten-version cap.
pub const DEFAULT_RETENTION_DAYS: u64 = 30;
/// A retention longer than this is a hand-edited store, not a setting.
const MAX_RETENTION_DAYS: u64 = 3650;
const RETENTION_KEY: &str = "artifact.retention.days";
const DAY_MS: u64 = 24 * 60 * 60 * 1000;

/// One saved version of an artifact's HTML.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Version {
    /// When it was published: the artifact's `updated_at` before it was replaced. Also names its file.
    pub(crate) at: i64,
    pub(crate) size: u64,
    pub(crate) sha256: String,
    pub(crate) title: String,
    /// The bot turn that published this version, when it was recorded: the attribution the versions
    /// sheet and the turn's trace share.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) turn: Option<i64>,
}

fn key(bot: &str, id: &str) -> String {
    format!("{KEY_PREFIX}{bot}.{id}")
}

/// Where a version's HTML lives: `<id>.<at>.html`, sorted beside the published `<id>.html`.
pub(crate) fn version_path(bot: &str, id: &str, at: i64) -> Result<PathBuf> {
    let id = uuid::Uuid::parse_str(id).context("invalid artifact id")?;
    Ok(artifacts::root(bot).join(format!("{id}.{at}.html")))
}

/// The saved versions, newest first (an empty list when none were saved or the record is unreadable).
fn versions(store: &Store, bot: &str, id: &str) -> Vec<Version> {
    store.kv_get(&key(bot, id)).and_then(|json| serde_json::from_str(&json).ok()).unwrap_or_default()
}

/// The versions a backup writes and a restore reads back.
pub(crate) fn saved_versions(store: &Store, bot: &str, id: &str) -> Vec<Version> {
    versions(store, bot, id)
}

/// Replaces an artifact's version list, as a restore does; files stay the caller's.
pub(crate) fn replace_versions(store: &Store, bot: &str, id: &str, mut saved: Vec<Version>) -> Result<()> {
    saved.sort_by_key(|version| std::cmp::Reverse(version.at));
    saved.truncate(MAX_VERSIONS);
    store.kv_set(&key(bot, id), &serde_json::to_string(&saved)?)
}

/// How long versions are kept (`setArtifactRetention`): days, `0` for every version the cap allows.
pub fn retention_days(store: &Store) -> u64 {
    store.kv_get(RETENTION_KEY).and_then(|value| value.parse().ok()).unwrap_or(DEFAULT_RETENTION_DAYS)
}

/// `setArtifactRetention {days}`: the setting, kept for the next publish and the next host start.
pub fn set_retention(store: &Store, days: u64) -> Result<u64> {
    ensure!(days <= MAX_RETENTION_DAYS, "retention must be at most {MAX_RETENTION_DAYS} days");
    store.kv_set(RETENTION_KEY, &days.to_string())?;
    Ok(days)
}

/// Drops the versions published more than `days` ago, files first removed after their entry (the
/// other order would leave an entry with no file). `0` keeps every version the cap allows.
pub fn prune(store: &Store, bot: &str, days: u64, now: i64) -> Result<usize> {
    if days == 0 {
        return Ok(0);
    }
    let cutoff = now.saturating_sub(i64::try_from(days.saturating_mul(DAY_MS))?);
    let mut removed = 0;
    let prefix = format!("{KEY_PREFIX}{bot}.");
    for key in store.kv_prefix(&prefix) {
        let Some(id) = key.rsplit('.').next().filter(|id| uuid::Uuid::parse_str(id).is_ok()) else { continue };
        let saved = versions(store, bot, id);
        let (kept, old): (Vec<Version>, Vec<Version>) = saved.into_iter().partition(|version| version.at >= cutoff);
        if old.is_empty() {
            continue;
        }
        store.kv_set(&key, &serde_json::to_string(&kept)?)?;
        for version in old {
            remove_version(bot, id, version.at)?;
            removed += 1;
        }
    }
    Ok(removed)
}

/// [`prune`] for every bot on this host, as a host start does.
pub fn prune_all(store: &Store, days: u64) -> Result<usize> {
    if days == 0 {
        return Ok(0);
    }
    let now = now_ms();
    let mut removed = 0;
    for row in store.bots()? {
        removed += prune(store, &row.config.id, days, now)?;
    }
    Ok(removed)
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
    let version = Version {
        at,
        size: artifact.size,
        sha256: artifact.sha256.clone(),
        title: artifact.title.clone(),
        turn: artifact.turn,
    };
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
                "turn": version.turn,
            })
        })
        .collect()
}

/// `readArtifactVersion {botId, artifactId, at}` → the HTML of one saved version, for a diff or a
/// look at what it held. Refused for a version this artifact doesn't keep.
pub fn read(store: &Store, bot: &str, id: &str, at: i64) -> Result<Vec<u8>> {
    ensure!(versions(store, bot, id).iter().any(|version| version.at == at), "this artifact has no version then");
    let path = version_path(bot, id, at)?;
    std::fs::read(&path).with_context(|| format!("the artifact version at {at} is missing"))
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
    let turn = hub.store.max_turn(bot);
    artifact.turn = (turn > 0).then_some(turn);
    artifact.signature = None;
    artifact.approval = artifacts::Approval::Draft;
    artifact.slide_approval.clear();
    artifacts::put(hub, &mut artifact)?;
    if let Err(error) = crate::design::activity::record_artifact(
        &hub.store,
        crate::design::activity::Kind::Restore,
        "You",
        bot,
        &artifact.id,
        &artifact.title,
    ) {
        tracing::warn!(artifact = artifact.id.as_str(), error = format!("{error:#}"), "couldn't record the restore");
    }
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
    // A visual baseline lives in the artifact's own folder (`design::library::visual_test`).
    let extra = artifacts::root(bot).join(artifact.to_string());
    if extra.is_dir() {
        let _ = std::fs::remove_dir_all(&extra);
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
