#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's `apps/desktop/src/main/core/services/cloudCache.ts`
//! (Apache 2.0): cache keys and file names, owner checks and pruning when a computer is no longer
//! the person's. Only `botInsights` calls this.

use serde_json::{Value, json};

/// Version of the cache file format (VERSION).
pub const CACHE_VERSION: u64 = 1;

/// Folder that holds the per-computer copies.
pub const CACHE_DIR: &str = "cloud-cache";

/// Key of the person's own computer.
pub const OWN_KEY: &str = "own";

/// Prefix of a team computer's key.
pub const TEAM_PREFIX: &str = "team:";

/// Largest data kept in a copy (CLOUD_CACHE_MAX_CHARS stand-in).
pub const MAX_CHARS: usize = 4_000_000;

/// Two owners are the same person when no field they both know differs (sameOwner).
pub fn same_owner(left: &Value, right: &Value) -> bool {
    for field in ["id", "email"] {
        let a = left[field].as_str().filter(|value| !value.is_empty());
        let b = right[field].as_str().filter(|value| !value.is_empty());
        if let (Some(a), Some(b)) = (a, b) {
            if field == "email" {
                if !a.eq_ignore_ascii_case(b) {
                    return false;
                }
            } else if a != b {
                return false;
            }
        }
    }
    true
}

/// Cache key of a computer (`team` absent: the person's own).
pub fn cache_key(team: Option<&str>) -> String {
    team.filter(|id| !id.is_empty()).map_or_else(|| OWN_KEY.to_owned(), |id| format!("{TEAM_PREFIX}{id}"))
}

/// Whether a key names the person's own computer.
pub fn is_own_key(key: &str) -> bool {
    key == OWN_KEY
}

/// Team id of a key, if it names a team's computer.
pub fn team_of_key(key: &str) -> Option<&str> {
    key.strip_prefix(TEAM_PREFIX).filter(|id| !id.is_empty())
}

/// File name of a key: letters, digits, `_` and `-` only (fileName).
pub fn file_name(key: &str) -> String {
    let mut out = String::with_capacity(key.len() + 5);
    for character in key.chars() {
        if character == ':' {
            out.push('-');
        } else if character.is_ascii_alphanumeric() || character == '_' || character == '-' {
            out.push(character);
        } else {
            out.push('_');
        }
    }
    out.push_str(".json");
    out
}

/// Path of a key's file under a data directory.
pub fn cache_file(dir: &str, key: &str) -> String {
    format!("{dir}/{CACHE_DIR}/{}", file_name(key))
}

/// Whether a stored file still belongs to this key and owner (get's checks).
pub fn is_valid_entry(entry: &Value, key: &str, owner: &Value) -> bool {
    entry["v"].as_u64() == Some(CACHE_VERSION)
        && entry["key"].as_str() == Some(key)
        && entry["data"].is_string()
        && same_owner(&entry["owner"], owner)
}

/// Whether a copy is too large to keep.
pub fn is_too_large(data: &str) -> bool {
    data.len() > MAX_CHARS
}

/// How a copy is stored: sealed with the keychain or plain.
pub fn seal_hint(sealed: bool) -> &'static str {
    if sealed { "sealed" } else { "plain" }
}

/// A cache file's JSON (set's body).
pub fn entry_json(key: &str, owner: &Value, data: &str, sealed: bool, saved_at: i64) -> Value {
    json!({
        "v": CACHE_VERSION,
        "key": key,
        "owner": owner,
        "savedAt": saved_at,
        "sealed": sealed,
        "data": data,
    })
}

/// Whether a computer state means the copy must be dropped.
pub fn is_lost_state(state: &str) -> bool {
    matches!(state, "lost" | "missing" | "gone" | "deleted" | "removed")
}

/// Keys that are no longer the person's (lostCloudCaches).
pub fn pruned_keys(view: &Value, keys: &[String]) -> Vec<String> {
    if view["signedIn"].as_bool() != Some(true) || view["read"].as_bool() != Some(true) {
        return keys.to_vec();
    }
    if let Some(status) = view["accountStatus"].as_str() {
        if !status.eq_ignore_ascii_case("active") {
            return keys.to_vec();
        }
    }
    keys.iter()
        .filter(|key| {
            if let Some(team_id) = team_of_key(key) {
                view["teams"]
                    .as_array()
                    .map(|teams| {
                        teams.iter().any(|team| {
                            team["id"].as_str() == Some(team_id) && is_lost_state(team["state"].as_str().unwrap_or(""))
                        })
                    })
                    .unwrap_or(false)
            } else {
                is_lost_state(view["ownState"].as_str().unwrap_or(""))
            }
        })
        .cloned()
        .collect()
}

/// Keys kept after pruning.
pub fn kept_keys(view: &Value, keys: &[String]) -> Vec<String> {
    let gone = pruned_keys(view, keys);
    keys.iter().filter(|key| !gone.contains(*key)).cloned().collect()
}

/// Owner as one line.
pub fn owner_line(owner: &Value) -> String {
    let email = owner["email"].as_str().unwrap_or("");
    let id = owner["id"].as_str().unwrap_or("");
    if !email.is_empty() { email.to_owned() } else { id.to_owned() }
}

/// Whether an owner has anything known.
pub fn owner_known(owner: &Value) -> bool {
    !owner_line(owner).is_empty()
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(view: &Value, keys: &[String]) -> Vec<(&'static str, String)> {
    vec![
        ("keys", count_label(keys.len())),
        ("pruned", count_label(pruned_keys(view, keys).len())),
        ("own", count_label(keys.iter().filter(|key| is_own_key(key.as_str())).count())),
        ("teams", count_label(keys.iter().filter(|key| team_of_key(key.as_str()).is_some()).count())),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys() -> Vec<String> {
        vec![OWN_KEY.to_owned(), "team:a".to_owned(), "team:b".to_owned()]
    }

    #[test]
    fn keys_and_files() {
        assert_eq!(CACHE_VERSION, 1);
        assert_eq!(CACHE_DIR, "cloud-cache");
        assert_eq!(OWN_KEY, "own");
        assert_eq!(TEAM_PREFIX, "team:");
        assert_eq!(cache_key(None), "own");
        assert_eq!(cache_key(Some("a")), "team:a");
        assert_eq!(cache_key(Some("")), "own");
        assert!(is_own_key("own"));
        assert_eq!(team_of_key("team:a"), Some("a"));
        assert_eq!(team_of_key("own"), None);
        assert_eq!(file_name("team:a"), "team-a.json");
        assert_eq!(file_name("own"), "own.json");
        assert_eq!(file_name("a/b c"), "a_b_c.json");
        assert_eq!(cache_file("/data", "team:a"), "/data/cloud-cache/team-a.json");
        assert!(!is_too_large("x"));
        assert_eq!(seal_hint(true), "sealed");
        assert_eq!(seal_hint(false), "plain");
    }

    #[test]
    fn owners_and_entries() {
        assert!(same_owner(&json!({"id":"a","email":"A@x.com"}), &json!({"id":"a","email":"a@x.com"})));
        assert!(!same_owner(&json!({"id":"a"}), &json!({"id":"b"})));
        assert!(!same_owner(&json!({"email":"a@x"}), &json!({"email":"b@x"})));
        assert!(same_owner(&json!({"id":"a"}), &json!({"email":"b@x"})));
        let owner = json!({"id":"a"});
        let entry = entry_json("own", &owner, "{}", true, 10);
        assert!(is_valid_entry(&entry, "own", &owner));
        assert!(!is_valid_entry(&entry, "team:a", &owner));
        assert!(!is_valid_entry(&entry, "own", &json!({"id":"b"})));
        assert!(owner_known(&owner));
        assert!(!owner_known(&json!({})));
        assert_eq!(owner_line(&json!({"email":"a@x"})), "a@x");
    }

    #[test]
    fn pruning() {
        let keys = keys();
        let ok = json!({"signedIn":true,"read":true,"accountStatus":"active","ownState":"ready",
            "teams":[{"id":"a","state":"ready"},{"id":"b","state":"lost"}]});
        assert_eq!(pruned_keys(&ok, &keys), ["team:b"]);
        assert_eq!(kept_keys(&ok, &keys), ["own", "team:a"]);
        let signed_out = json!({"signedIn":false});
        assert_eq!(pruned_keys(&signed_out, &keys).len(), 3);
        let inactive = json!({"signedIn":true,"read":true,"accountStatus":"expired"});
        assert_eq!(pruned_keys(&inactive, &keys).len(), 3);
        let own_lost = json!({"signedIn":true,"read":true,"ownState":"gone","teams":[]});
        assert_eq!(pruned_keys(&own_lost, &keys), ["own"]);
        assert!(is_lost_state("missing"));
        assert!(!is_lost_state("ready"));
        assert_eq!(count_label(1500), "1.5K");
        assert_eq!(summary(&ok, &keys).len(), 4);
    }
}
