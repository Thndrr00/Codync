#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's `apps/desktop/src/main/core/services/cloudFiles.ts`
//! (Apache 2.0): per-computer file/page copies, their budget and the LRU sweep plan. Only
//! `botInsights` calls this.

use serde_json::{Map, Value, json};

/// Folder that holds the per-computer copies.
pub const CLOUD_FILES_DIR: &str = "cloud-files";

/// Copy budget when the setting is absent, in MB.
pub const DEFAULT_COPY_MB: u64 = 500;

/// Smallest copy budget, in MB.
pub const MIN_COPY_MB: u64 = 50;

/// Copies untouched for this long go (30 days).
pub const MAX_AGE_MS: u64 = 30 * 86_400_000;

/// Bytes in a megabyte.
pub const MB: u64 = 1024 * 1024;

/// Copy budget in bytes (copyBytes).
pub fn copy_bytes(mb: Option<u64>) -> u64 {
    mb.unwrap_or(DEFAULT_COPY_MB).max(MIN_COPY_MB) * MB
}

/// Whether a computer folder name is one the app writes (`own` or `team-<id>`).
pub fn is_valid_computer(name: &str) -> bool {
    if name == "own" {
        return true;
    }
    let Some(rest) = name.strip_prefix("team-") else {
        return false;
    };
    !rest.is_empty()
        && rest.len() <= 80
        && rest.chars().all(|character| character.is_ascii_alphanumeric() || character == '_' || character == '-')
}

/// A computer's folder under the root (`forgetCloudFiles`'s guard).
pub fn computer_dir(root: &str, computer: &str) -> Option<String> {
    is_valid_computer(computer).then(|| format!("{root}/{computer}"))
}

/// A file id's entry folder.
pub fn entry_dir(root: &str, computer: &str, id: &str) -> String {
    format!("{root}/{computer}/{id}")
}

/// Whether an entry is older than the age limit.
pub fn is_expired(age_ms: u64, max_age_ms: u64) -> bool {
    age_ms > max_age_ms
}

/// Whether an entry has no bytes.
pub fn is_empty(size: u64) -> bool {
    size == 0
}

/// Whether the sweep drops an entry before budgeting.
pub fn should_drop(entry: &Value, now_ms: u64, max_age_ms: u64) -> bool {
    let at = entry["at"].as_u64().unwrap_or(0);
    let size = entry["size"].as_u64().unwrap_or(0);
    is_expired(now_ms.saturating_sub(at), max_age_ms) || is_empty(size)
}

/// Entries ordered least recently used first.
pub fn sort_lru(entries: &[Value]) -> Vec<Value> {
    let mut out = entries.to_vec();
    out.sort_by_key(|entry| entry["at"].as_u64().unwrap_or(0));
    out
}

/// Total bytes of a set of entries.
pub fn total_bytes(entries: &[Value]) -> u64 {
    entries.iter().map(|entry| entry["size"].as_u64().unwrap_or(0)).sum()
}

/// Whether the total is over a budget.
pub fn over_budget(total: u64, max_bytes: u64) -> bool {
    total > max_bytes
}

/// What the sweep would do: removed count, freed bytes and kept entries.
pub fn sweep_plan(entries: &[Value], max_bytes: u64, max_age_ms: u64, now_ms: u64) -> Value {
    let mut removed = 0u64;
    let mut freed = 0u64;
    let mut groups: Vec<(String, Vec<Value>)> = Vec::new();
    for entry in entries {
        if should_drop(entry, now_ms, max_age_ms) {
            removed += 1;
            freed += entry["size"].as_u64().unwrap_or(0);
            continue;
        }
        let computer = entry["computer"].as_str().unwrap_or("").to_owned();
        if let Some((_, list)) = groups.iter_mut().find(|(name, _)| *name == computer) {
            list.push(entry.clone());
        } else {
            groups.push((computer, vec![entry.clone()]));
        }
    }
    let mut kept: Vec<Value> = Vec::new();
    for (_, list) in groups {
        let mut total = total_bytes(&list);
        for entry in sort_lru(&list) {
            if !over_budget(total, max_bytes) {
                kept.push(entry);
                continue;
            }
            removed += 1;
            freed += entry["size"].as_u64().unwrap_or(0);
            total -= entry["size"].as_u64().unwrap_or(0);
        }
    }
    json!({"removed": removed, "freed": freed, "kept": kept})
}

/// Size and count of the kept copies (cloudFilesSize).
pub fn files_size(entries: &[Value]) -> Value {
    json!({"bytes": total_bytes(entries), "count": entries.len()})
}

/// Human label of a byte count.
pub fn size_label(bytes: u64) -> String {
    format!("{:.1} MB", bytes as f64 / MB as f64)
}

/// One line describing an entry.
pub fn entry_line(entry: &Value) -> String {
    format!("{} · {}", entry["computer"].as_str().unwrap_or(""), size_label(entry["size"].as_u64().unwrap_or(0)))
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(entries: &[Value], max_bytes: u64) -> Vec<(&'static str, String)> {
    let size = files_size(entries);
    vec![
        ("copies", count_label(entries.len())),
        ("size", size_label(size["bytes"].as_u64().unwrap_or(0))),
        ("budget", size_label(max_bytes)),
        ("days", count_label((MAX_AGE_MS / 86_400_000) as usize)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entries() -> Vec<Value> {
        json!([
            {"computer":"own","dir":"/r/own/a","size":100,"at":10},
            {"computer":"own","dir":"/r/own/b","size":100,"at":20},
            {"computer":"team-x","dir":"/r/team-x/c","size":100,"at":30},
            {"computer":"team-x","dir":"/r/team-x/d","size":0,"at":40}
        ])
        .as_array()
        .unwrap()
        .clone()
    }

    #[test]
    fn budgets_and_names() {
        assert_eq!(CLOUD_FILES_DIR, "cloud-files");
        assert_eq!(DEFAULT_COPY_MB, 500);
        assert_eq!(MIN_COPY_MB, 50);
        assert_eq!(MAX_AGE_MS, 2_592_000_000);
        assert_eq!(MB, 1_048_576);
        assert_eq!(copy_bytes(None), 500 * MB);
        assert_eq!(copy_bytes(Some(10)), 50 * MB);
        assert_eq!(copy_bytes(Some(200)), 200 * MB);
        assert!(is_valid_computer("own"));
        assert!(is_valid_computer("team-x_1"));
        assert!(!is_valid_computer("team-"));
        assert!(!is_valid_computer("other"));
        assert!(!is_valid_computer("team-a/b"));
        assert_eq!(computer_dir("/r", "own"), Some("/r/own".to_owned()));
        assert_eq!(computer_dir("/r", "bad"), None);
        assert_eq!(entry_dir("/r", "own", "id1"), "/r/own/id1");
    }

    #[test]
    fn expiry_and_totals() {
        assert!(is_expired(31, 30));
        assert!(!is_expired(30, 30));
        assert!(is_empty(0));
        assert!(!is_empty(1));
        let now = 100;
        assert!(should_drop(&json!({"at":10,"size":10}), now, 50));
        assert!(!should_drop(&json!({"at":60,"size":10}), now, 50));
        assert!(should_drop(&json!({"at":99,"size":0}), now, 50));
        assert_eq!(total_bytes(&entries()), 300);
        assert!(over_budget(301, 300));
        assert!(!over_budget(300, 300));
        let sorted = sort_lru(&entries());
        assert_eq!(sorted[0]["at"], 10);
        assert_eq!(sorted[3]["at"], 40);
    }

    #[test]
    fn sweep_and_labels() {
        let entries = entries();
        let plan = sweep_plan(&entries, 120, MAX_AGE_MS, 100);
        // the empty entry goes; own still over budget drops its oldest
        assert_eq!(plan["removed"], 2);
        assert_eq!(plan["freed"], 100);
        assert_eq!(plan["kept"].as_array().map_or(0, Vec::len), 2);
        let expired = sweep_plan(&entries, 1000, 50, 100);
        assert!(expired["removed"].as_u64().unwrap_or(0) >= 3);
        let size = files_size(&entries);
        assert_eq!(size["count"], 4);
        assert_eq!(size["bytes"], 300);
        assert_eq!(size_label(MB), "1.0 MB");
        assert!(entry_line(&entries[0]).contains("own"));
        assert_eq!(count_label(1500), "1.5K");
        assert_eq!(summary(&entries, 100 * MB).len(), 4);
    }
}
