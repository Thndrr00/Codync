#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's
//! `apps/desktop/src/main/core/services/outsideApi.ts` (Apache 2.0): the bots reached from outside
//! the app — a bot's own key (shown once, kept as its hash), the MCP mode's key that opens every
//! bot, where each key is allowed to count from, and what a card may show of one.
//!
//! `bdots_links` makes the `codync://bot/…` links and `bdots_access` an access blob; neither has
//! the keys. Only `botInsights` uses this.

use serde_json::{Value, json};

/// The prefix a bot's key carries.
pub const BOT_KEY_PREFIX: &str = "ck_bot_";

/// The prefix the MCP mode's key carries.
pub const MCP_KEY_PREFIX: &str = "ck_mcp_";

/// The random bytes behind a key (32, hex once written).
pub const KEY_BYTES: usize = 32;

/// The file the keys live in, beside the devices.
pub const API_FILE: &str = "api.json";

/// The file the MCP server reads the gateway and its key from.
pub const MCP_ACCESS_FILE: &str = "mcp-access.json";

/// The mode the key files are written with (owner only).
pub const KEY_FILE_MODE: u32 = 0o600;

/// How often a key's last use is written.
pub const USED_EVERY_MS: u64 = 60_000;

/// The file the gateway serves the API at.
pub const API_PATH: &str = "/api";

/// The routes a key may count from.
pub const ROUTES: [&str; 3] = ["local", "tailscale", "public"];

/// How many characters of a key its hint keeps at the end.
pub const HINT_TAIL: usize = 4;

/// The key a bot's API calls carry: its prefix and 32 random bytes in hex.
pub fn new_bot_key(random: &[u8]) -> String {
    format!("{BOT_KEY_PREFIX}{}", hex(random))
}

/// The MCP mode's key: its own prefix and the same bytes.
pub fn new_mcp_key(random: &[u8]) -> String {
    format!("{MCP_KEY_PREFIX}{}", hex(random))
}

/// Bytes as lowercase hex.
pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// A key's hash, as the file keeps it (never the key itself).
pub fn key_hash(key: &str) -> String {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(key.as_bytes());
    hasher.finalize().iter().map(|byte| format!("{byte:02x}")).collect()
}

/// What a card may show of a key: its prefix and its last four characters.
pub fn key_hint(key: &str) -> String {
    let prefix = if key.starts_with(BOT_KEY_PREFIX) {
        BOT_KEY_PREFIX
    } else if key.starts_with(MCP_KEY_PREFIX) {
        MCP_KEY_PREFIX
    } else {
        key.get(..3).unwrap_or(key)
    };
    let tail: String = key.chars().rev().take(HINT_TAIL).collect::<Vec<_>>().into_iter().rev().collect();
    format!("{prefix}…{tail}")
}

/// Whether a key has the shape one of ours has (a prefix and enough left after it).
pub fn is_key(key: &str) -> bool {
    (key.starts_with(BOT_KEY_PREFIX) || key.starts_with(MCP_KEY_PREFIX))
        && key.len() > BOT_KEY_PREFIX.len() + KEY_BYTES
        && key.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
}

/// Whether a key is a bot's or the MCP mode's.
pub fn key_kind(key: &str) -> &'static str {
    if key.starts_with(MCP_KEY_PREFIX) {
        "mcp"
    } else if key.starts_with(BOT_KEY_PREFIX) {
        "bot"
    } else {
        "unknown"
    }
}

/// Whether two keys are the same, comparing every byte (a short one is never equal).
pub fn same_key(left: &str, right: &str) -> bool {
    if left.len() != right.len() || left.is_empty() {
        return false;
    }
    left.bytes().zip(right.bytes()).fold(0_u8, |acc, (a, b)| acc | (a ^ b)) == 0
}

/// Whether a route may use the keys at all: this computer, or Tailscale while it is on.
pub fn route_allowed(route: &str, tailscale: bool) -> bool {
    route == "local" || (route == "tailscale" && tailscale)
}

/// Why a key opens nothing from a route, or nothing when it may.
pub fn route_refusal(route: &str, tailscale: bool) -> Option<&'static str> {
    if !ROUTES.contains(&route) {
        return Some("That is not a route a key counts from");
    }
    if route_allowed(route, tailscale) {
        return None;
    }
    if route == "tailscale" {
        Some("Tailscale is off, so its keys open nothing")
    } else {
        Some("Keys never count from the public internet")
    }
}

/// Whether a key's last use is worth writing again.
pub fn should_touch(last_used: Option<u64>, now: u64) -> bool {
    last_used.is_none_or(|used| now.saturating_sub(used) > USED_EVERY_MS)
}

/// The address the API answers at.
pub fn api_url(port: u16) -> String {
    format!("http://127.0.0.1:{port}{API_PATH}")
}

/// What the MCP server reads: where the gateway is and the key it answers with.
pub fn mcp_access(port: u16, key: &str) -> Value {
    json!({ "url": format!("http://127.0.0.1:{port}"), "key": key })
}

/// The MCP server's configuration for an MCP client, pointing at the access file.
pub fn mcp_config(command: &str, server_path: &str, access_path: &str) -> String {
    let config = json!({
        "mcpServers": {
            "codync": {
                "command": command,
                "args": [server_path],
                "env": { "CODYNC_MCP_ACCESS": access_path },
            }
        }
    });
    serde_json::to_string_pretty(&config).unwrap_or_default()
}

/// The keys a card shows: one row per bot that still exists, with the hint and when it was made.
pub fn key_rows(keys: &[Value], existing: &[String]) -> Vec<Value> {
    keys.iter()
        .filter(|key| key["botId"].as_str().is_some_and(|bot| existing.iter().any(|seen| seen == bot)))
        .map(|key| {
            let mut row = json!({
                "botId": key["botId"],
                "hint": key["hint"],
                "createdAt": key["createdAt"].as_u64().unwrap_or(0),
            });
            if let Some(used) = key["lastUsedAt"].as_u64().filter(|used| *used > 0) {
                row["lastUsedAt"] = Value::from(used);
            }
            if let Some(used) = key["lastUsedAt"].as_u64() {
                row["idle"] = Value::String(idle_line(used, key["createdAt"].as_u64().unwrap_or(0)));
            }
            row
        })
        .collect()
}

/// How long a key has gone unused, in words.
pub fn idle_line(last_used: u64, created_at: u64) -> String {
    if last_used <= created_at {
        return "Never used".to_owned();
    }
    let seconds = (last_used - created_at) / 1_000;
    if seconds < 60 {
        return "Used in the first minute".to_owned();
    }
    let minutes = seconds / 60;
    if minutes < 60 {
        return format!("Used {minutes} min after it was made");
    }
    format!("Used {} h after it was made", minutes / 60)
}

/// The keys left after one bot's key was made again (a new key replaces the old one).
pub fn replaced(keys: &[Value], bot_id: &str, next: Value) -> Vec<Value> {
    let mut out: Vec<Value> = keys.iter().filter(|key| key["botId"].as_str() != Some(bot_id)).cloned().collect();
    out.push(next);
    out
}

/// The keys left after revoking one bot's, or all of them when no bot is named.
pub fn revoked(keys: &[Value], bot_id: Option<&str>) -> Vec<Value> {
    keys.iter().filter(|key| bot_id.is_some_and(|bot| key["botId"].as_str() != Some(bot))).cloned().collect()
}

/// Whether the MCP switch is on: the access file exists only while it is.
pub fn mcp_on(access: Option<&Value>) -> bool {
    access.is_some_and(|file| file["key"].as_str().is_some_and(|key| !key.is_empty()))
}

/// Summary rows for the card.
pub fn summary(keys: usize, mcp: bool, tailscale: bool) -> Vec<(&'static str, String)> {
    vec![
        ("keys", crate::bdots_desk::compact_count(keys as u64)),
        ("mcp", if mcp { "on" } else { "off" }.to_owned()),
        ("tailscale", if tailscale { "on" } else { "off" }.to_owned()),
        ("routes", ROUTES.len().to_string()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bytes() -> Vec<u8> {
        (0..KEY_BYTES as u8).collect()
    }

    #[test]
    fn constants() {
        assert_eq!(BOT_KEY_PREFIX, "ck_bot_");
        assert_eq!(MCP_KEY_PREFIX, "ck_mcp_");
        assert_eq!(KEY_BYTES, 32);
        assert_eq!(API_FILE, "api.json");
        assert_eq!(MCP_ACCESS_FILE, "mcp-access.json");
        assert_eq!(KEY_FILE_MODE, 0o600);
        assert_eq!(ROUTES.len(), 3);
        assert_eq!(API_PATH, "/api");
    }

    #[test]
    fn making_keys() {
        let bot = new_bot_key(&bytes());
        assert!(bot.starts_with(BOT_KEY_PREFIX));
        assert_eq!(bot.len(), BOT_KEY_PREFIX.len() + 64);
        let mcp = new_mcp_key(&bytes());
        assert!(mcp.starts_with(MCP_KEY_PREFIX));
        assert_eq!(hex(&[0, 15, 255]), "000fff");
        assert_eq!(hex(&[]), "");
        assert!(is_key(&bot));
        assert!(is_key(&mcp));
        assert!(!is_key("ck_bot_short"));
        assert!(!is_key("nope"));
        assert!(!is_key(""));
        assert_eq!(key_kind(&bot), "bot");
        assert_eq!(key_kind(&mcp), "mcp");
        assert_eq!(key_kind("other"), "unknown");
    }

    #[test]
    fn hashing_and_hints() {
        // the hash is stable and never the key
        assert_eq!(key_hash("abc"), key_hash("abc"));
        assert_ne!(key_hash("abc"), key_hash("abd"));
        assert_eq!(key_hash("abc").len(), 64);
        let bot = format!("{BOT_KEY_PREFIX}0123456789abcdef");
        assert_eq!(key_hint(&bot), "ck_bot_…cdef");
        let mcp = format!("{MCP_KEY_PREFIX}0123456789abcdef");
        assert_eq!(key_hint(&mcp), "ck_mcp_…cdef");
        assert_eq!(key_hint("xy"), "xy…xy");
    }

    #[test]
    fn comparing() {
        assert!(same_key("abcdef", "abcdef"));
        assert!(!same_key("abcdef", "abcdeg"));
        assert!(!same_key("abc", "abcdef"));
        assert!(!same_key("", ""));
        assert!(!same_key("", "a"));
    }

    #[test]
    fn routes() {
        assert!(route_allowed("local", false));
        assert!(!route_allowed("tailscale", false));
        assert!(route_allowed("tailscale", true));
        assert!(!route_allowed("public", true));
        assert!(route_refusal("local", false).is_none());
        assert_eq!(route_refusal("public", true), Some("Keys never count from the public internet"));
        assert_eq!(route_refusal("tailscale", false), Some("Tailscale is off, so its keys open nothing"));
        assert_eq!(route_refusal("gonzo", false), Some("That is not a route a key counts from"));
    }

    #[test]
    fn touches_and_access() {
        assert!(should_touch(None, 1_000));
        assert!(should_touch(Some(0), USED_EVERY_MS + 1));
        assert!(!should_touch(Some(USED_EVERY_MS), USED_EVERY_MS + 1));
        assert_eq!(api_url(4317), "http://127.0.0.1:4317/api");
        let access = mcp_access(4317, "ck_mcp_x");
        assert_eq!(access["url"], "http://127.0.0.1:4317");
        assert_eq!(access["key"], "ck_mcp_x");
        assert!(mcp_on(Some(&access)));
        assert!(!mcp_on(None));
        assert!(!mcp_on(Some(&json!({"key": ""}))));
        let config = mcp_config("node", "/x/outside.mjs", "/data/mcp-access.json");
        assert!(config.contains("mcpServers"));
        assert!(config.contains("CODYNC_MCP_ACCESS"));
        assert!(config.contains("/x/outside.mjs"));
    }

    #[test]
    fn rows_and_revoking() {
        let keys = vec![
            json!({"botId": "b1", "hint": "ck_bot_…abcd", "createdAt": 1_000}),
            json!({"botId": "gone", "hint": "ck_bot_…zzzz", "createdAt": 2_000}),
            json!({"botId": "b2", "hint": "ck_bot_…efgh", "createdAt": 1_000, "lastUsedAt": 301_000}),
        ];
        let rows = key_rows(&keys, &["b1".to_owned(), "b2".to_owned()]);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0]["botId"], "b1");
        assert!(rows[0].get("lastUsedAt").is_none());
        assert!(rows[0].get("idle").is_none());
        assert_eq!(rows[1]["lastUsedAt"], 301_000);
        assert_eq!(rows[1]["idle"], "Used 5 min after it was made");
        assert_eq!(idle_line(500, 1_000), "Never used");
        assert_eq!(idle_line(20_000, 1_000), "Used in the first minute");
        assert_eq!(idle_line(3_601_000, 1_000), "Used 60 min after it was made");
        assert_eq!(idle_line(7_201_000, 1_000), "Used 2 h after it was made");
        // a new key for a bot replaces the old one
        let replaced_keys = replaced(&keys, "b1", json!({"botId": "b1", "hint": "ck_bot_…new"}));
        assert_eq!(replaced_keys.len(), 3);
        assert_eq!(replaced_keys.iter().filter(|key| key["botId"] == "b1").count(), 1);
        // revoking one, then all
        assert_eq!(revoked(&keys, Some("b1")).len(), 2);
        assert_eq!(revoked(&keys, None).len(), 0);
        assert_eq!(summary(2, true, false).len(), 4);
        assert_eq!(summary(2, false, true)[2].1, "on");
    }
}
