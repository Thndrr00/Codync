//! This computer's plugin registry: `~/.codync/plugins/registry.json`.
//!
//! There is no cloud service behind it. The index lists what was installed here, at which hash,
//! and whether the owner approved it. It is a plain file the owner may edit (a revoked plugin
//! comes from there), so every read checks the folder again: a payload that changed on disk is
//! never treated as approved.

use super::manifest;
use crate::LockExt;
use anyhow::{Context, Result, anyhow, bail};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::Mutex;

static REGISTRY: Mutex<()> = Mutex::new(());

pub fn path() -> PathBuf {
    super::root().join("registry.json")
}

/// One plugin the computer knows: a quarantined payload and what was decided about it.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub id: String,
    pub version: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub kind: String,
    /// SHA-256 over the payload's files, as installed.
    #[serde(default)]
    pub sha256: String,
    /// Integrity signature over the manifest and payload (SHA-256 today). It proves the bytes are
    /// the ones that were reviewed, never who made them.
    #[serde(default)]
    pub signature: String,
    /// What produced `signature`: `sha256`, the host's own digest, never an identity.
    #[serde(default)]
    pub signed_by: String,
    /// The owner's signature made when they approved this plugin (`signArtifact`'s key): an identity,
    /// unlike `signature`'s integrity digest. Empty for one approved before owner signing existed.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub owner_signature: String,
    /// The public key that verifies `owner_signature`.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub owner_key_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner_signed_at: Option<i64>,
    #[serde(default)]
    pub installed: bool,
    #[serde(default)]
    pub approved: bool,
    #[serde(default)]
    pub revoked: bool,
}

impl Entry {
    pub fn folder(&self) -> PathBuf {
        super::folder(&self.id, &self.version)
    }

    /// What a client sees: the entry, with whatever the quarantined manifest still says.
    pub fn public(&self) -> Value {
        let mut value = json!({
            "id": self.id,
            "version": self.version,
            "title": self.title,
            "kind": self.kind,
            "sha256": self.sha256,
            "signature": self.signature,
            "signedBy": self.signed_by,
            "ownerSignature": self.owner_signature,
            "ownerKeyId": self.owner_key_id,
            "ownerSignedAt": self.owner_signed_at,
            "installed": self.installed,
            "approved": self.approved,
            "revoked": self.revoked,
            "path": self.folder().to_string_lossy(),
        });
        if let Ok(held) = manifest::load(&self.folder())
            && let Some(object) = value.as_object_mut()
        {
            for (key, field) in manifest::public(&held).as_object().into_iter().flatten() {
                object.insert(key.clone(), field.clone());
            }
        }
        value
    }
}

/// The index, or nothing when the file isn't there yet. Reads take the same lock as writes: Windows
/// lets a reader hold a handle across the remove-and-rename, which would make the rename fail and
/// leave the index missing.
pub fn entries() -> Result<Vec<Entry>> {
    let _guard = REGISTRY.locked();
    entries_unlocked()
}

fn entries_unlocked() -> Result<Vec<Entry>> {
    let path = path();
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e).with_context(|| format!("reading {}", path.display())),
    };
    if text.trim().is_empty() {
        return Ok(Vec::new());
    }
    serde_json::from_str(&text).with_context(|| format!("reading {}", path.display()))
}

fn write(entries: &[Entry]) -> Result<()> {
    let path = path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    // Written beside the index and moved over it, so a crash never leaves half a registry.
    let staged = path.with_extension("json.tmp");
    std::fs::write(&staged, format!("{}\n", serde_json::to_string_pretty(entries)?))
        .with_context(|| format!("writing {}", staged.display()))?;
    let _ = std::fs::remove_file(&path);
    std::fs::rename(&staged, &path).with_context(|| format!("writing {}", path.display()))
}

/// Read/modify/write, one at a time, so two installs can't drop each other's entry.
pub fn update<T>(change: impl FnOnce(&mut Vec<Entry>) -> Result<T>) -> Result<T> {
    let _guard = REGISTRY.locked();
    let mut all = entries_unlocked()?;
    let result = change(&mut all)?;
    write(&all)?;
    Ok(result)
}

/// Records (or replaces) one plugin's entry.
pub fn put(entry: &Entry) -> Result<()> {
    update(|all| {
        all.retain(|held| !(held.id == entry.id && held.version == entry.version));
        all.push(entry.clone());
        Ok(())
    })
}

/// The entry named by `id`, at `version` or at its newest one.
pub fn find(id: &str, version: Option<&str>) -> Result<Entry> {
    let mut matching: Vec<Entry> =
        entries()?.into_iter().filter(|e| e.id == id && version.is_none_or(|v| e.version == v)).collect();
    matching.sort_by_key(|entry| semver::Version::parse(&entry.version).ok());
    matching.pop().ok_or_else(|| anyhow!("this computer's registry has no plugin {id}"))
}

/// `plugins`: every entry, by id and newest version first.
pub fn list() -> Result<Value> {
    let mut entries = entries()?;
    entries.sort_by(|a, b| a.id.cmp(&b.id).then_with(|| b.version.cmp(&a.version)));
    Ok(json!({
        "items": entries.iter().map(Entry::public).collect::<Vec<_>>(),
        "registry": path().to_string_lossy(),
        "folder": super::root().to_string_lossy(),
    }))
}

/// Marks one entry revoked: it is never installed or approved again.
pub fn revoke(id: &str, version: Option<&str>) -> Result<Entry> {
    let wanted = find(id, version)?;
    update(|all| {
        let Some(entry) = all.iter_mut().find(|e| e.id == wanted.id && e.version == wanted.version) else {
            return Err(anyhow!("this computer's registry has no plugin {id}"));
        };
        entry.revoked = true;
        entry.approved = false;
        Ok(entry.clone())
    })
}

/// Refuses a version the owner revoked.
pub fn ensure_not_revoked(id: &str, version: &str) -> Result<()> {
    if let Ok(entry) = find(id, Some(version))
        && entry.revoked
    {
        bail!("{id} {version} was revoked: install a newer version instead");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_entry_round_trips_in_the_index_shape() {
        let entry: Entry = serde_json::from_value(json!({
            "id": "od-logo",
            "version": "1.2.0",
            "title": "Logo system",
            "kind": "skill",
            "sha256": "a".repeat(64),
            "installed": true,
        }))
        .expect("an entry");
        assert!(!entry.approved && !entry.revoked, "a new entry starts unapproved");
        let public = entry.public();
        assert_eq!(public["id"], "od-logo");
        assert_eq!(public["kind"], "skill", "the manifest loads when its folder is here, the entry otherwise");
        assert_eq!(entry.folder(), super::super::folder("od-logo", "1.2.0"));
    }
}
