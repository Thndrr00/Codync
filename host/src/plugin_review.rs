//! The plugin review queue: what waits for the owner's approval, what each payload may do, the
//! files it brings, and the difference between two versions.
//!
//! Approval is the only path to install a payload (`approvePlugin`), and this module never approves
//! anything. A bot has no method that can approve a plugin or mark one reviewed: staging always
//! records `approved: false`, and `approvePlugin` re-reads the folder and its digest first.

use crate::market::plugins::{self, Kind, manifest, registry};
use anyhow::{Context, Result};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};
use std::collections::BTreeMap;
use std::path::Path;

/// `pluginReviewQueue {}`: every installed payload still waiting for the owner.
pub fn queue() -> Result<Value> {
    let mut items: Vec<Value> = registry::entries()?
        .into_iter()
        .filter(|entry| entry.installed && !entry.approved && !entry.revoked)
        .filter_map(|entry| summary(&entry.id, &entry.version).ok())
        .collect();
    items.sort_by(|a, b| {
        (a["title"].as_str(), a["version"].as_str()).cmp(&(b["title"].as_str(), b["version"].as_str()))
    });
    let count = items.len();
    Ok(json!({"items": items, "count": count}))
}

/// The terminal's one-answer queue: each row also carries its files and diff, so the review never
/// needs a second round trip.
pub fn detailed_queue() -> Result<Value> {
    let mut queue = queue()?;
    let mut items = Vec::new();
    for item in queue["items"].as_array().cloned().unwrap_or_default() {
        let id = item["id"].as_str().unwrap_or_default();
        let version = item["version"].as_str().unwrap_or_default();
        items.push(review(id, version).unwrap_or(item));
    }
    queue["items"] = json!(items);
    Ok(queue)
}

/// `pluginReview {id, version}`: the whole payload and how it differs from the last approved version.
pub fn review(id: &str, version: &str) -> Result<Value> {
    let held = plugins::staged(id, version)?;
    let files = file_map(&held.dir)?;
    let mut value = summary(id, version)?;
    value["files"] = json!(
        files
            .iter()
            .map(|(path, file)| json!({"path": path, "size": file.size, "sha256": file.sha256}))
            .collect::<Vec<_>>()
    );
    value["permissions"] = permissions(&held.manifest);
    value["approved"] = json!(held.approved);
    value["signature"] = json!(held.signature);
    value["sha256"] = json!(held.sha256);
    if let Some((from, diff)) = previous_diff(id, version, &files)? {
        value["diff"] = diff;
        value["diffFrom"] = json!(from);
    }
    Ok(value)
}

/// `pluginDiff {id, from, to}`: what changes between two installed versions, by file and permission.
pub fn diff(id: &str, from: &str, to: &str) -> Result<Value> {
    let before = plugins::staged(id, from)?;
    let after = plugins::staged(id, to)?;
    let before_files = file_map(&before.dir)?;
    let after_files = file_map(&after.dir)?;
    Ok(json!({
        "id": id,
        "from": from,
        "to": to,
        "files": compare_files(&before_files, &after_files),
        "manifest": manifest_diff(&before.manifest, &after.manifest),
        "permissions": {
            "from": permissions(&before.manifest),
            "to": permissions(&after.manifest),
        },
    }))
}

/// The queue's row and the review's head: no absolute path, no environment, no value.
fn summary(id: &str, version: &str) -> Result<Value> {
    let held = plugins::staged(id, version)?;
    let files = file_map(&held.dir)?;
    let public = manifest::public(&held.manifest);
    Ok(json!({
        "id": id,
        "version": version,
        "title": public["title"],
        "description": public["description"],
        "kind": public["kind"],
        "capabilities": public["capabilities"],
        "inputs": public["inputs"],
        "designSystem": public["designSystem"],
        "fileCount": files.len(),
        "permissions": permissions(&held.manifest),
        "approved": held.approved,
    }))
}

/// What approving the payload does, in the person's terms.
fn permissions(manifest: &manifest::Manifest) -> Value {
    let capabilities = if manifest.od.capabilities.is_empty() {
        manifest::CAPABILITIES.iter().map(|capability| (*capability).to_owned()).collect::<Vec<_>>()
    } else {
        manifest.od.capabilities.clone()
    };
    let actions = match manifest.od.kind {
        Kind::Skill => vec!["Copies its skill folders into this computer's skills and turns them on for every bot"],
        Kind::Scenario => vec!["Creates a bot with the plugin's instructions", "Installs its skills and routines"],
        Kind::Bundle => vec!["Creates a team of bots and their group", "Installs their skills and routines"],
        Kind::Atom => vec!["Records prompt text only; installs nothing"],
    };
    json!({
        "capabilities": capabilities,
        "actions": actions,
        "files": "Reads only the files listed below; nothing in a plugin is executed.",
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct FileInfo {
    size: u64,
    sha256: String,
}

fn file_map(root: &Path) -> Result<BTreeMap<String, FileInfo>> {
    let mut files = BTreeMap::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).with_context(|| format!("reading {}", dir.display()))? {
            let entry = entry.with_context(|| format!("reading {}", dir.display()))?;
            let name = entry.file_name();
            if name.to_str().is_some_and(|name| name.starts_with('.')) {
                continue;
            }
            let path = entry.path();
            let meta = std::fs::symlink_metadata(&path)?;
            if meta.file_type().is_symlink() {
                continue;
            }
            if meta.is_dir() {
                stack.push(path);
                continue;
            }
            if !meta.is_file() {
                continue;
            }
            let relative = path
                .strip_prefix(root)
                .with_context(|| format!("naming {}", path.display()))?
                .to_string_lossy()
                .replace('\\', "/");
            let bytes = std::fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
            let sha256 = STANDARD.encode(Sha256::digest(&bytes));
            files.insert(relative, FileInfo { size: meta.len(), sha256: sha256.chars().take(16).collect() });
        }
    }
    Ok(files)
}

fn compare_files(before: &BTreeMap<String, FileInfo>, after: &BTreeMap<String, FileInfo>) -> Value {
    let mut added = Vec::new();
    let mut removed = Vec::new();
    let mut changed = Vec::new();
    for (path, file) in after {
        match before.get(path) {
            None => added.push(path.clone()),
            Some(previous) if previous != file => changed.push(path.clone()),
            Some(_) => {}
        }
    }
    for path in before.keys() {
        if !after.contains_key(path) {
            removed.push(path.clone());
        }
    }
    json!({"added": added, "removed": removed, "changed": changed})
}

fn manifest_diff(before: &manifest::Manifest, after: &manifest::Manifest) -> Value {
    let before_public = manifest::public(before);
    let after_public = manifest::public(after);
    let list = |value: &Value, key: &str| -> Vec<String> {
        value[key].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()
    };
    let before_caps = list(&before_public, "capabilities");
    let after_caps = list(&after_public, "capabilities");
    json!({
        "kind": changed(&before_public["kind"], &after_public["kind"]),
        "title": changed(&before_public["title"], &after_public["title"]),
        "description": changed(&before_public["description"], &after_public["description"]),
        "designSystem": changed(&before_public["designSystem"], &after_public["designSystem"]),
        "capabilitiesAdded": after_caps.iter().filter(|capability| !before_caps.contains(capability)).cloned().collect::<Vec<_>>(),
        "capabilitiesRemoved": before_caps.iter().filter(|capability| !after_caps.contains(capability)).cloned().collect::<Vec<_>>(),
    })
}

fn changed(before: &Value, after: &Value) -> Value {
    if before == after { Value::Null } else { json!({"from": before, "to": after}) }
}

/// The newest approved version of `id` before `version`, with the file diff.
fn previous_diff(id: &str, version: &str, after: &BTreeMap<String, FileInfo>) -> Result<Option<(String, Value)>> {
    let current = semver::Version::parse(version).ok();
    let mut previous: Vec<registry::Entry> = registry::entries()?
        .into_iter()
        .filter(|entry| {
            entry.id == id && entry.installed && entry.approved && !entry.revoked && entry.version != version
        })
        .filter(|entry| {
            current.as_ref().is_none_or(|current| {
                semver::Version::parse(&entry.version).is_ok_and(|candidate| candidate < current.clone())
            })
        })
        .collect();
    previous.sort_by_key(|entry| semver::Version::parse(&entry.version).ok());
    let Some(entry) = previous.pop() else { return Ok(None) };
    let held = plugins::staged(id, &entry.version)?;
    let before = file_map(&held.dir)?;
    Ok(Some((
        entry.version.clone(),
        json!({
            "files": compare_files(&before, after),
            "manifest": manifest_diff(&held.manifest, &plugins::staged(id, version)?.manifest),
        }),
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plugin_dir(name: &str, version: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("codync-plugin-review-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(dir.join("skill")).expect("skill dir");
        std::fs::write(dir.join("skill/SKILL.md"), "# Mode\n").expect("skill");
        std::fs::write(
            dir.join(manifest::FILE),
            serde_json::to_string(&json!({
                "specVersion": "1.0",
                "name": name,
                "version": version,
                "title": "Review me",
                "od": {"kind": "skill"},
                "compat": {"agentSkills": [{"path": "skill"}]}
            }))
            .expect("json"),
        )
        .expect("manifest");
        dir
    }

    #[test]
    fn files_are_listed_with_a_digest_but_no_absolute_path() {
        let dir = plugin_dir("review-me", "1.0.0");
        let files = file_map(&dir).expect("files");
        assert!(files.contains_key("skill/SKILL.md"));
        assert!(!files.keys().any(|path| path.contains("codync-plugin-review")));
    }

    #[test]
    fn a_diff_names_added_removed_and_changed_files() {
        let before = BTreeMap::from([("a".to_owned(), FileInfo { size: 1, sha256: "one".into() })]);
        let after = BTreeMap::from([
            ("a".to_owned(), FileInfo { size: 1, sha256: "two".into() }),
            ("b".to_owned(), FileInfo { size: 2, sha256: "three".into() }),
        ]);
        let answer = compare_files(&before, &after);
        assert_eq!(answer["changed"], json!(["a"]));
        assert_eq!(answer["added"], json!(["b"]));
        assert_eq!(answer["removed"], json!([]));
    }

    #[test]
    fn permissions_say_what_approval_installs() {
        let dir = plugin_dir("review-me", "1.0.0");
        let held = manifest::load(&dir).expect("manifest");
        let permissions = permissions(&held);
        assert_eq!(permissions["capabilities"], json!(["prompt:inject"]));
        assert!(permissions["actions"][0].as_str().is_some_and(|action| action.contains("skills")));
    }
}
