//! A presentation timer for a bot's decks: the minutes a viewer counts down when the user presents.
//! The host only remembers the setting per bot (`setPresentationTimer`); each client runs its own
//! clock, so no timer keeps running on the computer when nobody is looking at it.

use crate::store::{Store, now_ms};
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};

pub const METHODS: &[&str] = &["setPresentationTimer", "presentationTimer"];

/// The longest timer a presentation may set, in minutes.
pub const MAX_MINUTES: u64 = 180;
const KV_PREFIX: &str = "design.presentation.";

fn key(bot: &str) -> String {
    format!("{KV_PREFIX}{bot}")
}

/// `setPresentationTimer {botId, minutes}` and `presentationTimer {botId}`. `minutes: 0` turns the
/// timer off; a bot starts with none.
pub fn call(store: &Store, method: &str, b: &Value) -> Result<Value> {
    let bot = b["botId"].as_str().context("`botId` is required")?;
    ensure!(store.bot(bot)?.is_some_and(|row| !row.deleted), "unknown bot");
    match method {
        "presentationTimer" => Ok(json!({"botId": bot, "minutes": minutes(store, bot)})),
        "setPresentationTimer" => {
            let value = b["minutes"].as_u64().context("`minutes` must be a whole number")?;
            ensure!(value <= MAX_MINUTES, "a presentation timer is 0 to {MAX_MINUTES} minutes");
            store.kv_set(&key(bot), &json!({"minutes": value, "at": now_ms()}).to_string())?;
            Ok(json!({"botId": bot, "minutes": value}))
        }
        other => bail!("unknown presentation method {other}"),
    }
}

/// The timer `bot` presents with, in minutes; 0 when none.
pub fn minutes(store: &Store, bot: &str) -> u64 {
    store
        .kv_get(&key(bot))
        .and_then(|saved| serde_json::from_str::<Value>(&saved).ok())
        .and_then(|value| value["minutes"].as_u64())
        .unwrap_or(0)
        .min(MAX_MINUTES)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn store_with_bot() -> Store {
        let store = crate::store::tests::temp_store();
        let cfg: crate::store::BotConfig =
            serde_json::from_value(json!({"id": "b1", "name": "Mika", "cwd": "/tmp"})).unwrap();
        store.save_bot(&cfg).unwrap();
        store
    }

    #[test]
    fn a_timer_is_stored_per_bot_and_zero_turns_it_off() {
        let store = store_with_bot();
        assert_eq!(minutes(&store, "b1"), 0);
        call(&store, "setPresentationTimer", &json!({"botId": "b1", "minutes": 12})).unwrap();
        assert_eq!(minutes(&store, "b1"), 12);
        assert_eq!(minutes(&store, "other"), 0, "another bot has its own");
        call(&store, "setPresentationTimer", &json!({"botId": "b1", "minutes": 0})).unwrap();
        assert_eq!(minutes(&store, "b1"), 0);
        assert!(call(&store, "setPresentationTimer", &json!({"botId": "b1", "minutes": MAX_MINUTES + 1})).is_err());
        assert!(call(&store, "setPresentationTimer", &json!({"botId": "b1"})).is_err());
        assert!(call(&store, "presentationTimer", &json!({"botId": "nope"})).is_err());
    }
}
