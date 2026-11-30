//! Saved composer text shared by the clients of this computer.
use super::{OptionalExtension, Store};
use crate::LockExt;
use anyhow::{Context, Result, ensure};
use rusqlite::params;
use serde::{Deserialize, Serialize};

const KEY: &str = "saved-replies.v1";
const LIMIT: usize = 200;

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedReply {
    pub id: String,
    pub bot_id: Option<String>,
    pub name: String,
    pub text: String,
}

impl Store {
    pub fn saved_replies(&self, bot: &str) -> Result<Vec<SavedReply>> {
        let saved: Vec<SavedReply> =
            self.kv_read(KEY)?.map(|s| serde_json::from_str(&s)).transpose()?.unwrap_or_default();
        Ok(saved.into_iter().filter(|r| r.bot_id.as_deref().is_none_or(|id| id == bot)).collect())
    }

    /// Keep the read/modify/write under one lock so two devices cannot lose each other's saves.
    pub fn save_reply(&self, id: Option<&str>, bot: Option<&str>, name: &str, text: &str) -> Result<SavedReply> {
        let name = name.trim();
        ensure!(!name.is_empty() && name.chars().count() <= 80, "Name must contain 1–80 characters.");
        ensure!(!text.trim().is_empty() && text.len() <= 64 * 1024, "Reply must contain text and fit within 64 KB.");
        let c = self.db.locked();
        let raw: Option<String> = c.query_row("SELECT v FROM kv WHERE k = ?1", [KEY], |r| r.get(0)).optional()?;
        let mut saved: Vec<SavedReply> = raw.map(|s| serde_json::from_str(&s)).transpose()?.unwrap_or_default();
        ensure!(
            !saved.iter().any(|r| r.bot_id.as_deref() == bot
                && r.name.to_lowercase() == name.to_lowercase()
                && Some(r.id.as_str()) != id),
            "A reply with this name already exists in this scope."
        );
        let reply = SavedReply {
            id: id.map_or_else(|| uuid::Uuid::new_v4().to_string(), str::to_owned),
            bot_id: bot.map(str::to_owned),
            name: name.into(),
            text: text.into(),
        };
        if let Some(id) = id {
            let current = saved.iter_mut().find(|r| r.id == id).context("Saved reply no longer exists.")?;
            *current = reply.clone();
        } else {
            ensure!(saved.len() < LIMIT, "Remove a saved reply before adding another (limit: 200).");
            saved.push(reply.clone());
        }
        c.execute(
            "INSERT INTO kv(k,v) VALUES(?1,?2) ON CONFLICT(k) DO UPDATE SET v = excluded.v",
            params![KEY, serde_json::to_string(&saved)?],
        )?;
        Ok(reply)
    }

    pub fn delete_reply(&self, id: &str) -> Result<()> {
        let c = self.db.locked();
        let raw: Option<String> = c.query_row("SELECT v FROM kv WHERE k = ?1", [KEY], |r| r.get(0)).optional()?;
        let mut saved: Vec<SavedReply> = raw.map(|s| serde_json::from_str(&s)).transpose()?.unwrap_or_default();
        saved.retain(|r| r.id != id);
        c.execute(
            "INSERT INTO kv(k,v) VALUES(?1,?2) ON CONFLICT(k) DO UPDATE SET v = excluded.v",
            params![KEY, serde_json::to_string(&saved)?],
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn replies_preserve_code_scope_and_identity() {
        let s = Store::open(std::path::Path::new(":memory:")).unwrap();
        let text = "```rust\nlet x = 1;\n```\n";
        let global = s.save_reply(None, None, "Code", text).unwrap();
        let local = s.save_reply(None, Some("a"), "Code", "Local").unwrap();
        assert_eq!(s.saved_replies("a").unwrap().len(), 2);
        assert_eq!(s.saved_replies("b").unwrap().len(), 1);
        assert_eq!(s.saved_replies("b").unwrap()[0].text, text);
        assert!(s.save_reply(None, None, " code ", "duplicate").is_err());
        assert!(s.save_reply(Some("missing"), None, "other", "text").is_err());
        assert_eq!(s.save_reply(Some(&local.id), Some("a"), "Updated", "new").unwrap().id, local.id);
        s.delete_reply(&global.id).unwrap();
        assert!(s.saved_replies("b").unwrap().is_empty());
    }
    #[test]
    fn corrupt_storage_and_invalid_input_are_not_overwritten() {
        let s = Store::open(std::path::Path::new(":memory:")).unwrap();
        assert!(s.save_reply(None, None, " ", "text").is_err());
        assert!(s.save_reply(None, None, "name", " ").is_err());
        s.kv_set(KEY, "broken").unwrap();
        assert!(s.save_reply(None, None, "name", "text").is_err());
        assert!(s.delete_reply("id").is_err());
        assert_eq!(s.kv_read(KEY).unwrap().as_deref(), Some("broken"));
    }
}
