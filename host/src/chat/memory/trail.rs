//! The person's decisions about beliefs, newest first: confirming, correcting, forgetting and restoring, with the
//! reason they gave and the version each decision made. The note's versions already keep every content change; this
//! trail keeps why the person changed it, and survives the note being forgotten.

use crate::store::Store;
use anyhow::Result;
use serde_json::{Value, json};

/// The person's corrections kept per bot.
const TRAIL_MAX: usize = 200;

fn key(bot_id: &str) -> String {
    format!("memory.provenance.{bot_id}")
}

/// The person's decisions, newest first. An unreadable trail is reported and read as empty.
pub fn list(store: &Store, bot_id: &str) -> Vec<Value> {
    match store.kv_read(&key(bot_id)) {
        Ok(Some(text)) => serde_json::from_str(&text).unwrap_or_else(|error| {
            tracing::warn!(bot = bot_id, %error, "belief trail unreadable");
            Vec::new()
        }),
        Ok(None) => Vec::new(),
        Err(error) => {
            tracing::warn!(bot = bot_id, error = format!("{error:#}"), "belief trail read failed");
            Vec::new()
        }
    }
}

/// Appends one decision: what the person did, why, and the version it made.
pub fn record(
    store: &Store,
    bot_id: &str,
    file: &str,
    shared: bool,
    action: &str,
    reason: &str,
    version: i64,
    at: i64,
) -> Result<()> {
    let mut all = list(store, bot_id);
    let reason = crate::agent::acp::truncate(reason.trim(), 500);
    all.insert(
        0,
        json!({
            "file": file, "shared": shared, "action": action, "reason": reason, "version": version, "at": at,
        }),
    );
    all.truncate(TRAIL_MAX);
    store.kv_set(&key(bot_id), &serde_json::to_string(&all)?)
}
