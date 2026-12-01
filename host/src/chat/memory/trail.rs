//! The person's decisions about beliefs, newest first: confirming, correcting, forgetting and restoring, with the
//! reason they gave and the version each decision made. The note's versions already keep every content change; this
//! trail keeps why the person changed it, and survives the note being forgotten.

use crate::store::Store;
use anyhow::Result;
use serde_json::{Value, json};

/// The person's corrections kept per bot.
const TRAIL_MAX: usize = 200;
/// Kept as long as the note versions the decisions point at.
const KEEP_MS: i64 = 30 * 24 * 60 * 60 * 1000;

fn key(bot_id: &str) -> String {
    format!("memory.provenance.{bot_id}")
}

/// The person's decisions, newest first. An unreadable trail is reported and read as empty.
pub fn list(store: &Store, bot_id: &str) -> Vec<Value> {
    let mut all: Vec<Value> = match store.kv_read(&key(bot_id)) {
        Ok(Some(text)) => serde_json::from_str(&text).unwrap_or_else(|error| {
            tracing::warn!(bot = bot_id, %error, "belief trail unreadable");
            Vec::new()
        }),
        Ok(None) => Vec::new(),
        Err(error) => {
            tracing::warn!(bot = bot_id, error = format!("{error:#}"), "belief trail read failed");
            Vec::new()
        }
    };
    let cutoff = crate::store::now_ms() - KEEP_MS;
    all.retain(|entry| entry["at"].as_i64().is_some_and(|at| at >= cutoff));
    all
}

/// One decision about a belief, before it is appended to the trail.
pub struct Decision<'a> {
    pub file: &'a str,
    pub shared: bool,
    pub action: &'a str,
    pub reason: &'a str,
    pub version: i64,
    pub at: i64,
}

/// Appends one decision: what the person did, why, and the version it made.
pub fn record(store: &Store, bot_id: &str, decision: Decision<'_>) -> Result<()> {
    let mut all = list(store, bot_id);
    let reason = crate::agent::acp::truncate(decision.reason.trim(), 500);
    all.insert(
        0,
        json!({
            "file": decision.file,
            "shared": decision.shared,
            "action": decision.action,
            "reason": reason,
            "version": decision.version,
            "at": decision.at,
        }),
    );
    all.truncate(TRAIL_MAX);
    store.kv_set(&key(bot_id), &serde_json::to_string(&all)?)
}
