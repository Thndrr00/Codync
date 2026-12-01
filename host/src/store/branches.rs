//! Conversation branches: named side conversations of one bot, with their own agent session and their own
//! state, kept apart from the main chat.

use super::{Store, now_ms};
use crate::LockExt;
use anyhow::{Context, Result, ensure};
use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};

/// At most this many branches stay open on one bot; archived and merged ones don't count.
const LIMIT: usize = 50;

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum BranchState {
    /// Work in progress, or ready to come back.
    Open,
    /// Its result was posted in the main chat.
    Merged,
    /// Put away without posting it.
    Archived,
}

impl BranchState {
    fn as_str(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Merged => "merged",
            Self::Archived => "archived",
        }
    }

    fn parse(value: &str) -> Self {
        match value {
            "merged" => Self::Merged,
            "archived" => Self::Archived,
            _ => Self::Open,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Branch {
    pub id: String,
    pub bot_id: String,
    pub name: String,
    /// One of `store::AVATAR_COLORS`, so every client knows the palette.
    pub color: String,
    pub state: BranchState,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_entry_id: Option<String>,
    /// Where in the main chat it branched; 0 for the newest message at the time it opened.
    pub parent_seq: i64,
    /// The message the branch grew from, kept even if that message is deleted later.
    pub parent_text: String,
    pub created_at: i64,
    pub updated_at: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub merged_at: Option<i64>,
    /// The summary the branch came back with.
    pub summary: String,
}

impl Branch {
    /// The `threadId` its entries carry.
    pub fn thread_id(&self) -> String {
        format!("branch:{}", self.id)
    }

    pub fn is_open(&self) -> bool {
        self.state == BranchState::Open
    }
}

pub(super) fn open(c: &rusqlite::Connection) -> Result<()> {
    c.execute_batch(
        "CREATE TABLE IF NOT EXISTS branches(
            id TEXT PRIMARY KEY, bot_id TEXT NOT NULL, name TEXT NOT NULL, color TEXT NOT NULL,
            state TEXT NOT NULL, parent_entry_id TEXT, parent_seq INTEGER NOT NULL DEFAULT 0,
            parent_text TEXT NOT NULL DEFAULT '', created_at INTEGER NOT NULL, updated_at INTEGER NOT NULL,
            merged_at INTEGER, summary TEXT NOT NULL DEFAULT '');
         CREATE INDEX IF NOT EXISTS branches_bot ON branches(bot_id, updated_at DESC);",
    )?;
    Ok(())
}

fn row_branch(r: &rusqlite::Row) -> rusqlite::Result<Branch> {
    let state: String = r.get(4)?;
    Ok(Branch {
        id: r.get(0)?,
        bot_id: r.get(1)?,
        name: r.get(2)?,
        color: r.get(3)?,
        state: BranchState::parse(&state),
        parent_entry_id: r.get(5)?,
        parent_seq: r.get(6)?,
        parent_text: r.get(7)?,
        created_at: r.get(8)?,
        updated_at: r.get(9)?,
        merged_at: r.get(10)?,
        summary: r.get(11)?,
    })
}

const COLS: &str = "id, bot_id, name, color, state, parent_entry_id, parent_seq, parent_text, created_at, updated_at, merged_at, summary";

impl Store {
    /// A bot's branches, most recently used first.
    pub fn branches(&self, bot_id: &str) -> Result<Vec<Branch>> {
        let c = self.db.locked();
        let mut st = c.prepare(&format!("SELECT {COLS} FROM branches WHERE bot_id = ?1 ORDER BY updated_at DESC"))?;
        Ok(st.query_map([bot_id], row_branch)?.collect::<rusqlite::Result<_>>()?)
    }

    pub fn branch(&self, id: &str) -> Result<Option<Branch>> {
        let c = self.db.locked();
        Ok(c.query_row(&format!("SELECT {COLS} FROM branches WHERE id = ?1"), [id], row_branch).optional()?)
    }

    /// A branch that belongs to `bot_id`, so a caller can't reach another bot's conversation.
    pub fn branch_for(&self, bot_id: &str, id: &str) -> Result<Option<Branch>> {
        Ok(self.branch(id)?.filter(|branch| branch.bot_id == bot_id))
    }

    /// Opens a branch. `name` is trimmed and made unique among the bot's open branches; `color` falls back to
    /// the palette's first color.
    pub fn create_branch(
        &self,
        bot_id: &str,
        parent_entry_id: Option<String>,
        parent_seq: i64,
        parent_text: &str,
        name: &str,
        color: &str,
    ) -> Result<Branch> {
        let c = self.db.locked();
        let open: i64 =
            c.query_row("SELECT COUNT(*) FROM branches WHERE bot_id = ?1 AND state = 'open'", [bot_id], |r| r.get(0))?;
        ensure!(
            usize::try_from(open).unwrap_or(usize::MAX) < LIMIT,
            "You can keep {LIMIT} branches open. Bring one back or archive it first."
        );
        let taken: Vec<String> = c
            .prepare("SELECT name FROM branches WHERE bot_id = ?1")?
            .query_map([bot_id], |r| r.get(0))?
            .collect::<rusqlite::Result<_>>()?;
        let name = unique_name(&taken, name);
        let color = crate::store::AVATAR_COLORS
            .contains(&color)
            .then(|| color.to_owned())
            .unwrap_or_else(|| crate::store::AVATAR_COLORS[0].to_owned());
        let now = now_ms();
        let id = uuid::Uuid::new_v4().to_string();
        let branch = Branch {
            id,
            bot_id: bot_id.to_owned(),
            name,
            color,
            state: BranchState::Open,
            parent_entry_id,
            parent_seq,
            parent_text: parent_text.to_owned(),
            created_at: now,
            updated_at: now,
            merged_at: None,
            summary: String::new(),
        };
        c.execute(
            &format!("INSERT INTO branches({COLS}) VALUES(?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, NULL, '')"),
            params![
                branch.id,
                branch.bot_id,
                branch.name,
                branch.color,
                branch.state.as_str(),
                branch.parent_entry_id,
                branch.parent_seq,
                branch.parent_text,
                branch.created_at,
                branch.updated_at
            ],
        )?;
        Ok(branch)
    }

    /// Renames and/or recolors an open branch. A merged or archived branch keeps the name it came back with.
    pub fn update_branch(&self, bot_id: &str, id: &str, name: Option<&str>, color: Option<&str>) -> Result<Branch> {
        let c = self.db.locked();
        let mut branch = c
            .query_row(
                &format!("SELECT {COLS} FROM branches WHERE id = ?1 AND bot_id = ?2"),
                params![id, bot_id],
                row_branch,
            )
            .optional()?
            .context("unknown branch")?;
        ensure!(branch.is_open(), "This branch is already closed");
        if let Some(name) = name {
            let trimmed = name.trim();
            ensure!(!trimmed.is_empty() && trimmed.chars().count() <= 60, "name the branch in 1–60 characters");
            let taken: Vec<String> = c
                .prepare("SELECT name FROM branches WHERE bot_id = ?1 AND id != ?2")?
                .query_map(params![bot_id, id], |r| r.get(0))?
                .collect::<rusqlite::Result<_>>()?;
            branch.name = unique_name(&taken, trimmed);
        }
        if let Some(color) = color {
            ensure!(crate::store::AVATAR_COLORS.contains(&color), "unknown branch color");
            branch.color = color.to_owned();
        }
        branch.updated_at = now_ms();
        c.execute(
            "UPDATE branches SET name = ?3, color = ?4, updated_at = ?5 WHERE id = ?1 AND bot_id = ?2",
            params![id, bot_id, branch.name, branch.color, branch.updated_at],
        )?;
        Ok(branch)
    }

    /// Marks a branch merged with the summary the main chat received.
    pub fn merge_branch(&self, bot_id: &str, id: &str, summary: &str) -> Result<Branch> {
        let c = self.db.locked();
        let now = now_ms();
        let changed = c.execute(
            "UPDATE branches SET state = 'merged', summary = ?3, merged_at = ?4, updated_at = ?4
             WHERE id = ?1 AND bot_id = ?2 AND state = 'open'",
            params![id, bot_id, summary, now],
        )?;
        ensure!(changed == 1, "only an open branch can come back");

        c.query_row(
            &format!("SELECT {COLS} FROM branches WHERE id = ?1 AND bot_id = ?2"),
            params![id, bot_id],
            row_branch,
        )
        .map_err(Into::into)
    }

    /// Puts a branch away without posting it in the main chat; its conversation stays readable.
    pub fn archive_branch(&self, bot_id: &str, id: &str) -> Result<Branch> {
        let c = self.db.locked();
        let changed = c.execute(
            "UPDATE branches SET state = 'archived', updated_at = ?3 WHERE id = ?1 AND bot_id = ?2 AND state = 'open'",
            params![id, bot_id, now_ms()],
        )?;
        ensure!(changed == 1, "only an open branch can be archived");
        c.query_row(
            &format!("SELECT {COLS} FROM branches WHERE id = ?1 AND bot_id = ?2"),
            params![id, bot_id],
            row_branch,
        )
        .map_err(Into::into)
    }

    /// Reopens a merged or archived branch, keeping its conversation and summary.
    pub fn reopen_branch(&self, bot_id: &str, id: &str) -> Result<Branch> {
        let c = self.db.locked();
        let changed = c.execute(
            "UPDATE branches SET state = 'open', merged_at = NULL, updated_at = ?3
             WHERE id = ?1 AND bot_id = ?2 AND state != 'open'",
            params![id, bot_id, now_ms()],
        )?;
        ensure!(changed == 1, "This branch is already open");
        c.query_row(
            &format!("SELECT {COLS} FROM branches WHERE id = ?1 AND bot_id = ?2"),
            params![id, bot_id],
            row_branch,
        )
        .map_err(Into::into)
    }

    /// Touches a branch after one of its turns, so its list order follows the work.
    pub fn touch_branch(&self, bot_id: &str, id: &str) -> Result<()> {
        let c = self.db.locked();
        c.execute("UPDATE branches SET updated_at = ?3 WHERE id = ?1 AND bot_id = ?2", params![id, bot_id, now_ms()])?;
        Ok(())
    }
}

fn unique_name(taken: &[String], name: &str) -> String {
    let base = if name.trim().is_empty() { "Branch" } else { name.trim() };
    if !taken.iter().any(|value| value == base) {
        return base.to_owned();
    }
    for n in 2..1000 {
        let candidate = format!("{base} ({n})");
        if !taken.iter().any(|value| value == &candidate) {
            return candidate;
        }
    }
    base.to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn branches_are_named_apart_and_come_back_once() {
        let store = Store::open(std::path::Path::new(":memory:")).unwrap();
        let first = store.create_branch("b", None, 0, "", "Review", "blue").unwrap();
        let second = store.create_branch("b", None, 0, "", "Review", "violet").unwrap();
        assert_eq!(second.name, "Review (2)");
        assert_eq!(second.thread_id(), format!("branch:{}", second.id));
        let merged = store.merge_branch("b", &first.id, "Done").unwrap();
        assert_eq!(merged.state, BranchState::Merged);
        assert_eq!(merged.summary, "Done");
        assert!(store.merge_branch("b", &first.id, "Again").is_err(), "only an open branch comes back");
        assert!(store.branch_for("other", &second.id).unwrap().is_none());
        assert_eq!(store.branches("b").unwrap().len(), 2);
        let archived = store.archive_branch("b", &second.id).unwrap();
        assert_eq!(archived.state, BranchState::Archived);
        assert!(store.reopen_branch("b", &second.id).unwrap().is_open());
    }

    #[test]
    fn branch_validation_keeps_names_and_colors_sane() {
        let store = Store::open(std::path::Path::new(":memory:")).unwrap();
        let branch = store.create_branch("b", None, 0, "", "  ", "chartreuse").unwrap();
        assert_eq!((branch.name.as_str(), branch.color.as_str()), ("Branch", "black"));
        assert!(store.update_branch("b", &branch.id, Some(" "), None).is_err());
        assert!(store.update_branch("b", &branch.id, None, Some("chartreuse")).is_err());
    }
}
