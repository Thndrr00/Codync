#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's `apps/desktop/src/main/core/services/characters.ts`
//! (Apache 2.0): character photos, agent choice, generation limits and names. Only `botInsights`
//! calls this.

use serde_json::{Value, json};

/// Whole generation budget.
pub const GENERATE_TIMEOUT_MS: u64 = 90_000;

/// Tries per generation.
pub const GENERATE_TRIES: usize = 3;

/// Generations started in any minute.
pub const GENERATE_PER_MINUTE: usize = 6;

/// Generations running at once.
pub const GENERATE_AT_ONCE: usize = 2;

/// Agents asked first.
pub const PREFERRED: [&str; 2] = ["claude-code", "codex"];

/// Most characters in the library.
pub const CHARACTERS_MAX: usize = 50;

/// Smallest photo side.
pub const PHOTO_MIN: u64 = 64;

/// Largest photo side.
pub const PHOTO_MAX: u64 = 1024;

/// Largest photo accepted, in bytes.
pub const PHOTO_BYTES_MAX: usize = 4 * 1024 * 1024;

/// First bytes of a JPEG.
pub const JPEG_MAGIC: [u8; 3] = [0xff, 0xd8, 0xff];

/// Whether bytes start like a JPEG.
pub fn is_jpeg(bytes: &[u8]) -> bool {
    bytes.starts_with(&JPEG_MAGIC)
}

/// Whether a picture is a usable character photo.
pub fn is_photo_ok(width: u64, height: u64, bytes: usize) -> bool {
    bytes > 0 && bytes <= PHOTO_BYTES_MAX && width.min(height) >= PHOTO_MIN && width.max(height) <= PHOTO_MAX
}

/// Where the library lives.
pub fn characters_file(data_dir: &str) -> String {
    format!("{data_dir}/characters.json")
}

/// Where a picture character's JPEG lives.
pub fn photo_file(data_dir: &str, id: &str) -> String {
    format!("{data_dir}/character-photos/{id}.jpg")
}

/// Whether an agent can draw now (usable).
pub fn is_usable(provider: &Value) -> bool {
    provider["installed"].as_bool() == Some(true)
        && provider["enabled"].as_bool() == Some(true)
        && !matches!(provider["authStatus"].as_str(), Some("needs_auth" | "not_installed"))
        && provider["auth"]["state"].as_str() != Some("logged_out")
}

/// Rank of an agent: preferred ones first.
pub fn provider_rank(provider: &str) -> usize {
    let base = provider.split(':').next().unwrap_or(provider);
    PREFERRED.iter().position(|preferred| *preferred == base).unwrap_or(PREFERRED.len())
}

/// Providers ordered by rank, preferred first.
pub fn sorted_by_rank(providers: &[Value]) -> Vec<Value> {
    let mut out = providers.to_vec();
    out.sort_by_key(|provider| provider_rank(provider["id"].as_str().unwrap_or("")));
    out
}

/// The agent to draw with: the wanted ones, else the best usable one (agentFor).
pub fn pick_agent(providers: &[Value], wanted: &[Option<&str>]) -> Option<String> {
    for id in wanted.iter().flatten() {
        if let Some(found) =
            providers.iter().find(|provider| provider["id"].as_str() == Some(id) && is_usable(provider))
        {
            return found["id"].as_str().map(str::to_owned);
        }
    }
    sorted_by_rank(providers)
        .into_iter()
        .find(is_usable)
        .and_then(|provider| provider["id"].as_str().map(str::to_owned))
}

/// Starts in the last minute, after dropping older ones.
pub fn recent_starts(started: &[u64], now: u64) -> Vec<u64> {
    started.iter().copied().filter(|at| *at <= now && now - *at < 60_000).collect()
}

/// Whether another generation may start (rate, then concurrency).
pub fn can_start(started: &[u64], now: u64, running: usize) -> bool {
    recent_starts(started, now).len() < GENERATE_PER_MINUTE && running < GENERATE_AT_ONCE
}

/// Whether a reply has anything usable, or another try is worth it.
pub fn should_retry(drafts: usize, attempt: usize) -> bool {
    drafts == 0 && attempt + 1 < GENERATE_TRIES
}

/// Whether an attempt is the last one.
pub fn is_last_attempt(attempt: usize) -> bool {
    attempt + 1 >= GENERATE_TRIES
}

/// A character name: trimmed, single-spaced and capped, with a fallback.
pub fn clean_name(name: &str, fallback: &str) -> String {
    let collapsed = name.split_whitespace().collect::<Vec<_>>().join(" ");
    let trimmed: String = collapsed.chars().take(40).collect();
    if trimmed.is_empty() { fallback.to_owned() } else { trimmed }
}

/// A character entry as stored.
pub fn character_entry(id: &str, name: &str, source: &str, photo: bool, created_at: u64) -> Value {
    json!({
        "id": id,
        "name": clean_name(name, "Character"),
        "source": source,
        "photo": photo,
        "createdAt": created_at,
    })
}

/// Whether the library is full.
pub fn is_full(count: usize) -> bool {
    count >= CHARACTERS_MAX
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(count: usize, started: &[u64], now: u64) -> Vec<(&'static str, String)> {
    vec![
        ("library", count_label(count)),
        ("max", count_label(CHARACTERS_MAX)),
        ("minute", count_label(recent_starts(started, now).len())),
        ("tries", count_label(GENERATE_TRIES)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn photos_and_files() {
        assert_eq!(GENERATE_TIMEOUT_MS, 90_000);
        assert_eq!(PHOTO_MIN, 64);
        assert_eq!(PHOTO_MAX, 1024);
        assert_eq!(PHOTO_BYTES_MAX, 4 * 1024 * 1024);
        assert!(is_jpeg(&[0xff, 0xd8, 0xff, 0xe0]));
        assert!(!is_jpeg(&[0x89, 0x50]));
        assert!(is_photo_ok(512, 512, 1000));
        assert!(is_photo_ok(64, 1024, 1000));
        assert!(!is_photo_ok(32, 512, 1000));
        assert!(!is_photo_ok(512, 2048, 1000));
        assert!(!is_photo_ok(512, 512, 0));
        assert!(!is_photo_ok(512, 512, PHOTO_BYTES_MAX + 1));
        assert_eq!(characters_file("/d"), "/d/characters.json");
        assert_eq!(photo_file("/d", "chr1"), "/d/character-photos/chr1.jpg");
    }

    #[test]
    fn agents() {
        assert_eq!(PREFERRED.len(), 2);
        assert_eq!(provider_rank("claude-code"), 0);
        assert_eq!(provider_rank("codex:work"), 1);
        assert_eq!(provider_rank("gemini"), 2);
        let ready =
            json!({"id":"gemini","installed":true,"enabled":true,"authStatus":"ok","auth":{"state":"logged_in"}});
        let signed_out = json!({"id":"claude-code","installed":true,"enabled":true,"auth":{"state":"logged_out"}});
        let claude =
            json!({"id":"claude-code","installed":true,"enabled":true,"authStatus":"ok","auth":{"state":"logged_in"}});
        assert!(is_usable(&ready));
        assert!(!is_usable(&signed_out));
        assert!(!is_usable(&json!({"installed":false})));
        let providers = vec![ready.clone(), signed_out, claude.clone()];
        assert_eq!(pick_agent(&providers, &[Some("claude-code")]).as_deref(), Some("claude-code"));
        assert_eq!(pick_agent(&providers, &[Some("missing"), None]).as_deref(), Some("claude-code"));
        let only_ready = vec![ready.clone()];
        assert_eq!(pick_agent(&only_ready, &[]).as_deref(), Some("gemini"));
        assert!(pick_agent(&[], &[]).is_none());
    }

    #[test]
    fn limits_and_names() {
        assert_eq!(GENERATE_PER_MINUTE, 6);
        assert_eq!(GENERATE_AT_ONCE, 2);
        assert_eq!(GENERATE_TRIES, 3);
        assert_eq!(CHARACTERS_MAX, 50);
        assert_eq!(recent_starts(&[0, 30_000, 90_000], 60_000), [30_000]);
        assert!(can_start(&[], 1_000, 0));
        assert!(!can_start(&[0, 1, 2, 3, 4, 5], 1_000, 0));
        assert!(!can_start(&[], 1_000, 2));
        assert!(should_retry(0, 0));
        assert!(!should_retry(1, 0));
        assert!(!should_retry(0, 2));
        assert!(is_last_attempt(2));
        assert!(!is_last_attempt(1));
        assert_eq!(clean_name("  Mochi   Bot  ", "Character"), "Mochi Bot");
        assert_eq!(clean_name("", "Character"), "Character");
        assert_eq!(clean_name(&"x".repeat(60), "f").len(), 40);
        assert!(!is_full(CHARACTERS_MAX - 1));
        assert!(is_full(CHARACTERS_MAX));
        let entry = character_entry("c1", "Mochi", "imported", true, 10);
        assert_eq!(entry["name"], "Mochi");
        assert_eq!(count_label(1500), "1.5K");
        assert_eq!(summary(1, &[0], 1_000).len(), 4);
    }
}
