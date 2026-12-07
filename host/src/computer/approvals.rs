//! Two-step approvals for anything that changes a bot's workspace, commits to git, or stops a process.
//!
//! The first call prepares a plan (it validates the paths and records a digest of what was reviewed);
//! nothing changes. The client shows the plan's summary and details, and the second call executes it
//! or cancels. A plan is bound to the bot that prepared it, expires after five minutes, and can be
//! executed once. An interrupted host loses its plans, which is safe: nothing was changed yet.

use crate::LockExt;
use anyhow::{Result, bail, ensure};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::Mutex;

const TTL_MS: i64 = 5 * 60 * 1000;
const MAX_PENDING: usize = 16;

pub struct Pending {
    pub id: String,
    pub bot: String,
    pub kind: String,
    pub summary: String,
    pub details: Value,
    pub actor: String,
    pub created_at: i64,
}

#[derive(Default)]
pub struct Approvals(Mutex<HashMap<String, Pending>>);

impl Approvals {
    /// Record a reviewed plan and return what the client shows.
    pub fn prepare(&self, bot: &str, kind: &str, summary: String, details: Value, actor: &str) -> Result<Value> {
        let now = crate::store::now_ms();
        let mut map = self.0.locked();
        map.retain(|_, pending| now - pending.created_at < TTL_MS);
        ensure!(map.len() < MAX_PENDING, "Too many approvals are waiting; answer one first");
        let id = uuid::Uuid::new_v4().to_string();
        map.insert(
            id.clone(),
            Pending {
                id: id.clone(),
                bot: bot.to_owned(),
                kind: kind.to_owned(),
                summary: summary.clone(),
                details: details.clone(),
                actor: actor.to_owned(),
                created_at: now,
            },
        );
        Ok(json!({
            "approvalId": id,
            "summary": summary,
            "kind": kind,
            "details": details,
            "expiresAt": now + TTL_MS,
        }))
    }

    /// Take a plan for execution or cancellation. The caller checks `bot` matches.
    pub fn take(&self, bot: &str, id: &str) -> Result<Pending> {
        let now = crate::store::now_ms();
        let mut map = self.0.locked();
        map.retain(|_, pending| now - pending.created_at < TTL_MS);
        let pending = map.get(id).ok_or_else(|| anyhow::anyhow!("That approval expired; review it again"))?;
        ensure!(pending.bot == bot, "That approval belongs to another bot");
        map.remove(id).ok_or_else(|| anyhow::anyhow!("That approval expired; review it again"))
    }

    /// The waiting plans for one bot, so a client that reconnects can show them again.
    pub fn waiting(&self, bot: &str) -> Vec<Value> {
        let now = crate::store::now_ms();
        let mut map = self.0.locked();
        map.retain(|_, pending| now - pending.created_at < TTL_MS);
        let mut rows: Vec<Value> = map
            .values()
            .filter(|pending| pending.bot == bot)
            .map(|pending| {
                json!({"approvalId": pending.id, "summary": pending.summary, "kind": pending.kind,
                    "details": pending.details, "createdAt": pending.created_at, "expiresAt": pending.created_at + TTL_MS})
            })
            .collect();
        rows.sort_by(|a, b| a["createdAt"].as_i64().cmp(&b["createdAt"].as_i64()));
        rows
    }

    /// Drop one plan without executing it.
    pub fn cancel(&self, bot: &str, id: &str) -> Result<Value> {
        let pending = self.take(bot, id)?;
        Ok(json!({"cancelled": true, "kind": pending.kind}))
    }
}

/// Cleanup is the one reviewed action a paired device may read but not prepare or execute.
pub fn cleanup_allowed(actor: &str) -> bool {
    actor.starts_with("owner:")
}
/// The kinds `resolveComputerAction` knows. A kind not listed here has no executor and is refused.
pub fn known(kind: &str) -> bool {
    matches!(
        kind,
        "file.rename"
            | "file.delete"
            | "snapshot.restore"
            | "snapshot.delete"
            | "snapshot.cleanup"
            | "git.commit"
            | "git.branch"
            | "git.checkout"
            | "git.push"
            | "git.pullRequest"
            | "terminal.close"
            | "cleanup"
    )
}

/// Refuse an action name that isn't prepared by one of the panel's builders.
pub fn ensure_known(kind: &str) -> Result<()> {
    if known(kind) { Ok(()) } else { bail!("That action isn't one Codync can prepare") }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plan_is_single_use_and_bound_to_its_bot() {
        let approvals = Approvals::default();
        let plan =
            approvals.prepare("b1", "file.delete", "Delete a file".into(), json!({"path": "a"}), "owner").unwrap();
        let id = plan["approvalId"].as_str().unwrap();
        assert!(approvals.take("b2", id).is_err(), "another bot can't take it");
        assert_eq!(approvals.waiting("b1").len(), 1, "a refused take leaves it for its bot");
        assert!(approvals.take("b1", id).is_ok(), "the owning bot can execute it");
        assert!(approvals.take("b1", id).is_err(), "a plan executes once");
    }

    #[test]
    fn only_known_actions_are_prepared() {
        assert!(ensure_known("file.delete").is_ok());
        assert!(ensure_known("file.chmod").is_err());
    }

    #[test]
    fn cleanup_is_reserved_for_the_computer_owner() {
        assert!(cleanup_allowed("owner:local"));
        assert!(!cleanup_allowed("device:phone-key"));
    }
}
