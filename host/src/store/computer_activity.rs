//! Metadata-only computer activity. Arguments, output and error text never enter this table beyond
//! the bounded summary a caller computes here: a saved file keeps its path and size, a secret keeps
//! its name and length, and a command keeps a short, bounded tail of what it printed.

use super::Store;
use crate::LockExt;
use anyhow::Result;
use rusqlite::params;
use serde::{Deserialize, Serialize};

const RETAINED_PER_BOT: i64 = 1_000;
/// Longest summary kept for one activity row.
pub const DETAIL_MAX: usize = 500;

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ComputerActivityResult {
    Success,
    Failed,
}

impl ComputerActivityResult {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Success => "success",
            Self::Failed => "failed",
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ComputerActivity {
    pub id: i64,
    pub bot_id: String,
    pub action: String,
    pub actor_kind: String,
    pub actor_id: String,
    pub result: ComputerActivityResult,
    pub created_at: i64,
    /// The conversation the action happened in; empty for work outside one (a panel).
    pub conversation_id: String,
    /// A bounded summary: never file contents, a secret's value or a full error.
    pub detail: String,
    /// The help request a control event belongs to; empty for ordinary actions.
    pub request_id: String,
}

/// One row to keep, with everything the trail shows.
pub struct ComputerActivityRecord<'a> {
    pub bot: &'a str,
    pub conversation: &'a str,
    pub action: &'a str,
    pub detail: &'a str,
    pub result: ComputerActivityResult,
    pub actor_kind: &'a str,
    pub actor_id: &'a str,
    pub request_id: &'a str,
    pub at: i64,
}

/// `text`, cut to [`DETAIL_MAX`] characters keeping its end (where an error usually is).
pub fn bounded(text: &str) -> String {
    let count = text.chars().count();
    if count <= DETAIL_MAX {
        return text.to_owned();
    }
    let tail: String = text.chars().skip(count - DETAIL_MAX).collect();
    format!("…{tail}")
}

/// A saved file in the trail: where it is and how big, never what it says.
pub fn file_detail(path: &str, bytes: usize) -> String {
    format!("{path} · {bytes} bytes")
}

impl Store {
    /// Keeps `record`; a control event with the same request id is kept once.
    pub(crate) fn record_computer_activity_full(&self, record: &ComputerActivityRecord<'_>) -> Result<()> {
        let detail = bounded(record.detail);
        let mut db = self.db.locked();
        let tx = db.transaction()?;
        // A bot deleted while the tool was running must not regain retained data.
        tx.execute(
            "INSERT OR IGNORE INTO computer_activity(bot_id, action, result, created_at, conversation_id, detail, request_id)
             SELECT ?1, ?2, ?3, ?4, ?5, ?6, ?7 WHERE EXISTS(SELECT 1 FROM bots WHERE id = ?1 AND deleted = 0)",
            params![
                record.bot,
                record.action,
                record.result.as_str(),
                record.at,
                record.conversation,
                detail,
                record.request_id
            ],
        )?;
        if tx.changes() > 0 {
            tx.execute(
                "INSERT INTO computer_activity_actors VALUES(?1,?2,?3)",
                params![tx.last_insert_rowid(), record.actor_kind, record.actor_id],
            )?;
        }
        tx.execute(
            "DELETE FROM computer_activity WHERE bot_id = ?1 AND id NOT IN
             (SELECT id FROM computer_activity WHERE bot_id = ?1 ORDER BY id DESC LIMIT ?2)",
            params![record.bot, RETAINED_PER_BOT],
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Newest first, bounded to the bot's retained history.
    pub fn computer_activity(&self, bot: &str) -> Result<Vec<ComputerActivity>> {
        let db = self.db.locked();
        let mut query = db.prepare(
            "SELECT a.id, a.bot_id, a.action, a.result, a.created_at,
             COALESCE(w.actor_kind,'bot'),COALESCE(w.actor_id,a.bot_id),
             a.conversation_id, a.detail, a.request_id
             FROM computer_activity a LEFT JOIN computer_activity_actors w ON w.activity_id=a.id
             WHERE a.bot_id = ?1 ORDER BY a.id DESC LIMIT ?2",
        )?;
        let rows = query.query_map(params![bot, RETAINED_PER_BOT], |row| {
            let result: String = row.get(3)?;
            let result = match result.as_str() {
                "success" => ComputerActivityResult::Success,
                "failed" => ComputerActivityResult::Failed,
                _ => return Err(rusqlite::Error::InvalidQuery),
            };
            let bot_id: String = row.get(1)?;
            Ok(ComputerActivity {
                id: row.get(0)?,
                actor_kind: row.get(5)?,
                actor_id: row.get(6)?,
                bot_id,
                action: row.get(2)?,
                result,
                created_at: row.get(4)?,
                conversation_id: row.get(7)?,
                detail: row.get(8)?,
                request_id: row.get(9)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bot(store: &Store, id: &str) {
        let config = serde_json::json!({"id": id, "name": id});
        store
            .db
            .locked()
            .execute("INSERT INTO bots(id, rev, config) VALUES(?1, 0, ?2)", params![id, config.to_string()])
            .unwrap();
    }

    fn record<'a>(bot: &'a str, action: &'a str, detail: &'a str, request: &'a str) -> ComputerActivityRecord<'a> {
        ComputerActivityRecord {
            bot,
            conversation: "b1",
            action,
            detail,
            result: ComputerActivityResult::Success,
            actor_kind: "bot",
            actor_id: bot,
            request_id: request,
            at: 1,
        }
    }

    fn record_activity(store: &Store, bot: &str, action: &str, result: ComputerActivityResult) {
        store.record_computer_activity_full(&ComputerActivityRecord { result, ..record(bot, action, "", "") }).unwrap();
    }

    #[test]
    fn retention_is_per_bot_and_deleting_a_bot_removes_its_activity() {
        let store = Store::open(std::path::Path::new(":memory:")).unwrap();
        bot(&store, "a");
        bot(&store, "b");
        record_activity(&store, "b", "click", ComputerActivityResult::Failed);
        for _ in 0..1_002 {
            record_activity(&store, "a", "click", ComputerActivityResult::Success);
        }
        let items = store.computer_activity("a").unwrap();
        assert_eq!(items.len(), 1_000);
        assert!(items.windows(2).all(|pair| pair[0].id > pair[1].id));
        assert_eq!(store.computer_activity("b").unwrap().len(), 1);
        store.delete_bot("a").unwrap();
        assert!(store.computer_activity("a").unwrap().is_empty());
        record_activity(&store, "a", "click", ComputerActivityResult::Success);
        assert!(store.computer_activity("a").unwrap().is_empty());
        assert_eq!(store.computer_activity("b").unwrap().len(), 1);
    }

    #[test]
    fn activity_survives_reopening_the_database() {
        let dir = std::env::temp_dir().join(format!("codync-activity-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("host.db");
        {
            let store = Store::open(&path).unwrap();
            bot(&store, "a");
            record_activity(&store, "a", "type_text", ComputerActivityResult::Success);
        }
        {
            let store = Store::open(&path).unwrap();
            let rows = store.computer_activity("a").unwrap();
            assert_eq!(rows.len(), 1);
            assert_eq!(rows[0].actor_id, "a");
            assert_eq!(rows[0].result, ComputerActivityResult::Success);
        }
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_control_event_is_kept_once_per_request() {
        let store = Store::open(std::path::Path::new(":memory:")).unwrap();
        bot(&store, "a");
        let mut taken = record("a", "computer.control_taken", "", "r1");
        taken.actor_kind = "person";
        taken.actor_id = "phone";
        store.record_computer_activity_full(&taken).unwrap();
        store.record_computer_activity_full(&taken).unwrap();
        let rows = store.computer_activity("a").unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].request_id, "r1");
        assert_eq!(rows[0].conversation_id, "b1");
        assert_eq!(rows[0].actor_kind, "person");
    }

    #[test]
    fn a_detail_keeps_its_bounded_end() {
        let long = format!("{}the error", "x".repeat(DETAIL_MAX * 2));
        let cut = bounded(&long);
        assert!(cut.ends_with("the error"));
        assert_eq!(cut.chars().count(), DETAIL_MAX + 1);
        assert_eq!(bounded("short"), "short");
    }

    #[test]
    fn a_saved_file_shows_its_path_and_size_only() {
        assert_eq!(file_detail("notes/report.md", 2048), "notes/report.md · 2048 bytes");
    }
}
