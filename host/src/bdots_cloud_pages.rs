#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's `apps/desktop/src/main/core/services/cloudPages.ts`
//! (Apache 2.0): page ids and paths, the local content fingerprint, kept-page entries and the
//! sweep gap. Only `botInsights` calls this.

use serde_json::{Value, json};

/// Version of a page file (VERSION).
pub const PAGE_VERSION: u64 = 1;

/// Name of the page file beside the copies (PAGE_FILE).
pub const PAGE_FILE: &str = ".page.json";

/// Longest page id.
pub const MAX_ID: usize = 128;

/// A computer's folder is swept at most this often after a save.
pub const SWEEP_GAP_MS: u64 = 30_000;

/// Largest HTML kept (CLOUD_PAGE_MAX_CHARS stand-in).
pub const MAX_PAGE_CHARS: usize = 4_000_000;

/// Characters in the local content fingerprint.
pub const HASH_LEN: usize = 16;

/// A stable 64-bit fingerprint of the HTML, as 16 lowercase hex chars (pageHash's shape).
pub fn page_hash(html: &str) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in html.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{hash:016x}")
}

/// Whether a page id is safe (`[A-Za-z0-9_-]` then `[A-Za-z0-9_.-]`, at most 128, not `.`/`..`).
pub fn is_valid_id(id: &str) -> bool {
    if id.is_empty() || id.len() > MAX_ID || id == "." || id == ".." {
        return false;
    }
    let mut chars = id.chars();
    let first = chars.next().unwrap_or(' ');
    if !(first.is_ascii_alphanumeric() || first == '_' || first == '-') {
        return false;
    }
    id.chars()
        .all(|character| character.is_ascii_alphanumeric() || character == '_' || character == '-' || character == '.')
}

/// Path of a page's file, or `None` when the computer or id is unsafe.
pub fn page_file(root: &str, computer: &str, id: &str) -> Option<String> {
    (crate::bdots_cloud_files::is_valid_computer(computer) && is_valid_id(id))
        .then(|| format!("{root}/{computer}/{id}/{PAGE_FILE}"))
}

/// Key name a page link carries (viewKey's inner name).
pub fn view_key_name(computer: &str, id: &str) -> String {
    format!("cloud-page:{computer}/{id}")
}

/// Path a gateway serves the page from (`/cloud-pages/<computer>/<id>?v=…&h=…`).
pub fn page_url(computer: &str, id: &str, hash: &str, view_key: &str) -> String {
    format!("/cloud-pages/{computer}/{id}?v={view_key}&h={hash}")
}

/// Whether HTML is too big to keep.
pub fn is_too_big(html: &str) -> bool {
    html.is_empty() || html.len() > MAX_PAGE_CHARS
}

/// Whether two saves carry the same content.
pub fn same_page(left: &str, right: &str) -> bool {
    left == right
}

/// A page file's JSON.
pub fn page_entry(owner: &Value, hash: &str, data: &str, sealed: bool, saved_at: u64, checked_at: u64) -> Value {
    json!({
        "v": PAGE_VERSION,
        "owner": owner,
        "savedAt": saved_at,
        "checkedAt": checked_at,
        "hash": hash,
        "sealed": sealed,
        "data": data,
    })
}

/// Whether a stored page still belongs to this owner (readFile's checks).
pub fn is_valid_page(entry: &Value, owner: &Value) -> bool {
    entry["v"].as_u64() == Some(PAGE_VERSION)
        && entry["data"].is_string()
        && entry["hash"].is_string()
        && crate::bdots_cloud_cache::same_owner(&entry["owner"], owner)
}

/// The kept page returned to the window.
pub fn kept_page(path: &str, saved_at: u64, checked_at: u64, hash: &str) -> Value {
    json!({"path": path, "savedAt": saved_at, "checkedAt": checked_at, "hash": hash})
}

/// Whether an entry's payload is sealed.
pub fn is_sealed(entry: &Value) -> bool {
    entry["sealed"].as_bool() == Some(true)
}

/// Whether a sweep may start now for a computer.
pub fn should_sweep(last_ms: u64, now_ms: u64) -> bool {
    now_ms.saturating_sub(last_ms) >= SWEEP_GAP_MS
}

/// One line describing a page.
pub fn page_line(id: &str, hash: &str) -> String {
    format!("{id} · {hash}")
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(pages: usize, sealed: bool, hash: &str) -> Vec<(&'static str, String)> {
    vec![
        ("pages", count_label(pages)),
        ("hash", hash.to_owned()),
        ("sealed", if sealed { "yes" } else { "no" }.to_owned()),
        ("sweep", format!("{SWEEP_GAP_MS}ms")),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_and_paths() {
        assert_eq!(PAGE_VERSION, 1);
        assert_eq!(PAGE_FILE, ".page.json");
        assert_eq!(MAX_ID, 128);
        assert_eq!(SWEEP_GAP_MS, 30_000);
        assert_eq!(MAX_PAGE_CHARS, 4_000_000);
        assert_eq!(HASH_LEN, 16);
        assert!(is_valid_id("page-1"));
        assert!(is_valid_id("a.b_c-d"));
        assert!(!is_valid_id(".hidden"));
        assert!(!is_valid_id(".."));
        assert!(!is_valid_id("bad/id"));
        assert!(!is_valid_id(""));
        assert!(is_valid_id(&"a".repeat(128)));
        assert!(!is_valid_id(&"a".repeat(129)));
        assert_eq!(page_file("/r", "own", "p1"), Some("/r/own/p1/.page.json".to_owned()));
        assert_eq!(page_file("/r", "bad", "p1"), None);
        assert_eq!(page_file("/r", "own", "../x"), None);
        assert_eq!(view_key_name("own", "p1"), "cloud-page:own/p1");
        assert_eq!(page_url("own", "p1", "h", "v"), "/cloud-pages/own/p1?v=v&h=h");
    }

    #[test]
    fn hashes_and_sizes() {
        let hash = page_hash("<h1>Hi</h1>");
        assert_eq!(hash.len(), HASH_LEN);
        assert_eq!(hash, page_hash("<h1>Hi</h1>"));
        assert_ne!(hash, page_hash("<h1>Bye</h1>"));
        assert!(hash.chars().all(|character| character.is_ascii_hexdigit()));
        assert!(same_page("a", "a"));
        assert!(!same_page("a", "b"));
        assert!(is_too_big(""));
        assert!(!is_too_big("<p>x</p>"));
        assert!(is_too_big(&"x".repeat(MAX_PAGE_CHARS + 1)));
    }

    #[test]
    fn entries_and_sweeping() {
        let owner = json!({"id":"a"});
        let entry = page_entry(&owner, "h", "<p>x</p>", true, 10, 20);
        assert!(is_valid_page(&entry, &owner));
        assert!(!is_valid_page(&entry, &json!({"id":"b"})));
        assert!(is_sealed(&entry));
        let kept = kept_page("/r/own/p/.page.json", 10, 20, "h");
        assert_eq!(kept["hash"], "h");
        assert!(should_sweep(0, SWEEP_GAP_MS));
        assert!(!should_sweep(0, SWEEP_GAP_MS - 1));
        assert!(page_line("p1", "h").contains("p1"));
        assert_eq!(count_label(1500), "1.5K");
        assert_eq!(summary(2, true, "h").len(), 4);
    }
}
