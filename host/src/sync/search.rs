//! One search across the things a person looks for: bots, messages, artifacts,
//! workspace files, routines and settings. The result carries the action that opens it,
//! so every client runs the same result without re-deciding what a row means.

use crate::hub::Hub;
use crate::store::search_terms;
use anyhow::Result;
use serde_json::{Value, json};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// Per group, before the client's own cap.
const GROUP_LIMIT: usize = 6;
/// Files scanned per bot: a search stays quick in a large workspace.
const MAX_FILES: usize = 400;
const MAX_DEPTH: usize = 4;

fn terms(query: &str) -> Result<Vec<String>> {
    let query = query.trim();
    if query.is_empty() { Ok(Vec::new()) } else { search_terms(query) }
}

fn contains_all(haystack: &str, terms: &[String]) -> bool {
    let haystack = haystack.to_lowercase();
    terms.iter().all(|term| haystack.contains(&term.to_lowercase()))
}

fn bots(hub: &Hub, terms: &[String]) -> Result<Vec<Value>> {
    let mut found = Vec::new();
    for row in hub.store.bots()? {
        if row.deleted
            || row.config.hidden
            || !contains_all(&format!("{} {}", row.config.name, row.config.description), terms)
        {
            continue;
        }
        found.push(json!({
            "id": row.config.id,
            "kind": row.config.kind,
            "name": row.config.name,
            "description": row.config.description,
            "avatarColor": row.config.avatar_color,
            "avatarShape": row.config.avatar_shape,
            "action": {"kind": "openBot", "botId": row.config.id},
        }));
        if found.len() >= GROUP_LIMIT {
            break;
        }
    }
    Ok(found)
}

fn messages(hub: &Hub, terms: &[String]) -> Result<Vec<Value>> {
    if terms.is_empty() {
        return Ok(Vec::new());
    }
    let mut found = Vec::new();
    for row in hub.store.bots()? {
        if row.deleted || row.config.hidden || found.len() >= GROUP_LIMIT {
            continue;
        }
        for entry in hub.store.search_messages(&row.config.id, terms, None, 4)? {
            if found.len() >= GROUP_LIMIT {
                break;
            }
            let text: String = entry.data["text"].as_str().unwrap_or_default().chars().take(200).collect();
            found.push(json!({
                "id": entry.id,
                "botId": entry.bot_id,
                "botName": row.config.name,
                "seq": entry.seq,
                "text": text,
                "createdAt": entry.created_at,
                "action": {"kind": "openMessage", "botId": entry.bot_id, "entryId": entry.id},
            }));
        }
    }
    Ok(found)
}

fn artifacts(hub: &Hub, terms: &[String]) -> Vec<Value> {
    let mut found = Vec::new();
    let mut seen = HashSet::new();
    for row in hub.store.bots().unwrap_or_default() {
        if row.deleted || row.config.hidden {
            continue;
        }
        for artifact in crate::chat::artifacts::list(&hub.store, &row.config.id) {
            if !seen.insert(artifact.id.clone()) || !contains_all(&artifact.title, terms) {
                continue;
            }
            found.push(json!({
                "id": artifact.id,
                "botId": artifact.bot_id,
                "botName": row.config.name,
                "title": artifact.title,
                "updatedAt": artifact.updated_at,
                "approval": artifact.approval,
                "action": {"kind": "openArtifact", "botId": artifact.bot_id, "artifactId": artifact.id},
            }));
            if found.len() >= GROUP_LIMIT {
                return found;
            }
        }
    }
    found
}

fn routines(hub: &Hub, terms: &[String]) -> Vec<Value> {
    let mut found = Vec::new();
    for row in hub.store.bots().unwrap_or_default() {
        if row.deleted || row.config.hidden {
            continue;
        }
        let listed = hub.routines.list(&row.config.id, |_| false);
        for routine in listed["routines"].as_array().into_iter().flatten() {
            let name = routine["name"].as_str().unwrap_or_default();
            let instruction = routine["instruction"].as_str().unwrap_or_default();
            if !contains_all(&format!("{name} {instruction}"), terms) {
                continue;
            }
            found.push(json!({
                "id": routine["id"],
                "botId": row.config.id,
                "botName": row.config.name,
                "name": name,
                "enabled": routine["enabled"],
                "nextRuns": routine["nextRuns"],
                "action": {"kind": "openRoutine", "botId": row.config.id, "routineId": routine["id"]},
            }));
            if found.len() >= GROUP_LIMIT {
                return found;
            }
        }
    }
    found
}

fn settings(terms: &[String]) -> Vec<Value> {
    crate::store::Store::searchable_settings()
        .into_iter()
        .filter(|setting| {
            contains_all(
                &format!(
                    "{} {}",
                    setting["label"].as_str().unwrap_or_default(),
                    setting["detail"].as_str().unwrap_or_default()
                ),
                terms,
            )
        })
        .take(GROUP_LIMIT)
        .map(|setting| {
            json!({
                "id": setting["id"],
                "label": setting["label"],
                "detail": setting["detail"],
                "action": {"kind": "openSettings", "settingsId": setting["id"]},
            })
        })
        .collect()
}

fn scan_files(
    root: &Path,
    terms: &[String],
    found: &mut Vec<Value>,
    seen: &mut HashSet<PathBuf>,
    budget: &mut usize,
    depth: usize,
) {
    if depth > MAX_DEPTH || *budget == 0 {
        return;
    }
    let Ok(entries) = std::fs::read_dir(root) else { return };
    let mut entries: Vec<_> = entries.flatten().collect();
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        if *budget == 0 || found.len() >= GROUP_LIMIT {
            return;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.') || matches!(name.as_str(), "node_modules" | "target" | "dist" | "build") {
            continue;
        }
        *budget -= 1;
        let path = entry.path();
        if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            scan_files(&path, terms, found, seen, budget, depth + 1);
        } else if contains_all(&name, terms) && seen.insert(path.clone()) {
            found.push(json!({"name": name, "path": path.to_string_lossy(), "action": {"kind": "openFile", "path": path.to_string_lossy()}}));
        }
    }
}

fn files(hub: &Hub, terms: &[String]) -> Vec<Value> {
    if terms.is_empty() {
        return Vec::new();
    }
    let mut found = Vec::new();
    let mut seen = HashSet::new();
    for row in hub.store.bots().unwrap_or_default() {
        if row.deleted || row.config.hidden || row.config.cwd.is_empty() {
            continue;
        }
        let before = found.len();
        let mut budget = MAX_FILES;
        scan_files(Path::new(&row.config.cwd), terms, &mut found, &mut seen, &mut budget, 0);
        // The owning chat is what the action opens; the host adds it here because the
        // file walker only knows paths.
        for item in &mut found[before..] {
            item["botId"] = json!(row.config.id);
            item["action"]["botId"] = json!(row.config.id);
        }
        if found.len() >= GROUP_LIMIT {
            break;
        }
    }
    found
}

/// `globalSearch {query}`. An empty query lists the roster, routines and settings, which is
/// what the palette shows before the person types.
pub fn global(hub: &Hub, query: &str) -> Result<Value> {
    let terms = terms(query)?;
    Ok(json!({
        "query": query.trim(),
        "bots": bots(hub, &terms)?,
        "messages": messages(hub, &terms)?,
        "artifacts": artifacts(hub, &terms),
        "files": files(hub, &terms),
        "routines": routines(hub, &terms),
        "settings": settings(&terms),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_term_must_appear_and_case_does_not_matter() {
        let terms = vec!["Design".to_string(), "review".into()];
        assert!(contains_all("Design review notes", &terms));
        assert!(!contains_all("Design notes", &terms));
    }

    #[test]
    fn empty_queries_do_not_reject_the_palette() {
        assert!(terms("   ").unwrap().is_empty());
        assert_eq!(terms("release notes").unwrap().len(), 2);
        assert!(terms(&"x".repeat(300)).is_err());
    }
}
