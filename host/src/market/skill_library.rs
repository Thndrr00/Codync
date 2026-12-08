//! The skill library: which agents hold each installed skill, and removing a skill from the library for
//! every agent that has it in one step. Ported from OpenBot 0.85.0 (`skill-library-v1`): the list names
//! the agents that lose a skill, so the confirmation can say so, and a skill that no agent has is the
//! "Not on any agent" group. A skill that an agent hidden from the client holds is neither listed nor
//! deleted, so a client can never remove what it cannot see (OpenBot t3-investigate-ui-github-issues).

use super::{Skill, remove_skill, skills};
use crate::hub::Hub;
use crate::store::{BotRow, Store};
use anyhow::{Result, bail};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::sync::Arc;

/// The most skills one delete may name. The client sends a large selection in batches of this size.
pub const MAX_PER_DELETE: usize = 100;

/// Which agents hold which skill: the ones the client may see, and the ones it may not.
#[derive(Default)]
struct Holders {
    visible: BTreeMap<String, Vec<String>>,
    hidden: BTreeMap<String, Vec<String>>,
}

impl Holders {
    fn of(bots: &[BotRow]) -> Self {
        let mut holders = Self::default();
        for row in bots.iter().filter(|row| !row.deleted && !row.config.is_group()) {
            let into = if row.config.hidden { &mut holders.hidden } else { &mut holders.visible };
            for id in &row.config.skills {
                into.entry(id.clone()).or_default().push(row.config.id.clone());
            }
        }
        holders
    }

    /// A skill a hidden agent holds is not the library's to show or to delete.
    fn viewable(&self, id: &str) -> bool {
        !self.hidden.contains_key(id)
    }
}

/// One library entry: the skill as the marketplace shows it, plus the agents that hold it. An entry with
/// no agents is the "Not on any agent" group.
fn entry(skill: &Skill, holders: &Holders) -> Value {
    json!({
        "id": skill.id,
        "name": skill.name,
        "description": skill.description,
        "source": skill.source,
        "agents": holders.visible.get(&skill.id).cloned().unwrap_or_default(),
    })
}

/// Every installed skill the client may see, with the agents that hold each one.
pub fn library(store: &Store) -> Result<Value> {
    let holders = Holders::of(&store.bots()?);
    let items: Vec<Value> =
        skills(store).iter().filter(|skill| holders.viewable(&skill.id)).map(|skill| entry(skill, &holders)).collect();
    Ok(json!({"items": items}))
}

/// Removes `skillIds` from the library: turns each one off for every visible agent that has it, then
/// deletes it, folder and versions. A skill only a hidden agent holds is refused rather than half-removed.
pub fn delete(hub: &Arc<Hub>, args: &Value) -> Result<Value> {
    let ids = requested(args)?;
    let holders = Holders::of(&hub.store.bots()?);
    for id in ids.iter().filter(|id| !holders.viewable(id)) {
        bail!("An agent that is not shown here has the skill {id}; it cannot be deleted from the library.");
    }
    for id in &ids {
        for bot in holders.visible.get(id).cloned().unwrap_or_default() {
            let Some(row) = hub.store.bot(&bot)?.filter(|row| !row.deleted) else { continue };
            let keep: Vec<String> = row.config.skills.iter().filter(|on| *on != id).cloned().collect();
            // The same compare-and-swap `chat::skills` uses, so a skill turned back on meanwhile is not lost.
            hub.update_bot(&json!({"id": bot, "skills": keep, "ifSkills": row.config.skills}))?;
        }
        remove_skill(&hub.store, id)?;
    }
    Ok(json!({}))
}

/// The skill ids one delete names: trimmed, in the order given, without repeats, at most [`MAX_PER_DELETE`].
fn requested(args: &Value) -> Result<Vec<String>> {
    let list = args["skillIds"].as_array().filter(|list| !list.is_empty()).ok_or_else(|| {
        anyhow::anyhow!("skillIds must list at least one skill, in batches of at most {MAX_PER_DELETE}")
    })?;
    if list.len() > MAX_PER_DELETE {
        bail!("Delete at most {MAX_PER_DELETE} skills at a time");
    }
    let mut ids: Vec<String> = Vec::new();
    for id in list {
        let Some(id) = id.as_str().map(str::trim).filter(|id| !id.is_empty()) else {
            bail!("skillIds must hold skill ids");
        };
        if !ids.iter().any(|seen| seen == id) {
            ids.push(id.to_owned());
        }
    }
    Ok(ids)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(id: &str, skills: &[&str], hidden: bool) -> BotRow {
        let config: crate::store::BotConfig = serde_json::from_value(json!({
            "id": id, "name": id, "backend": "fixture", "command": "true", "cwd": "/tmp",
            "skills": skills, "hidden": hidden, "notify": false,
        }))
        .expect("bot config");
        BotRow { config, rev: 0, deleted: false, session_id: None, read_rev: 0 }
    }

    fn skill(id: &str, by: Option<&str>) -> Skill {
        serde_json::from_value(json!({"id": id, "name": id, "source": "custom", "writtenBy": by})).expect("skill")
    }

    #[test]
    fn the_library_names_the_agents_that_lose_a_skill() {
        let bots = [row("a", &["shared", "a-only"], false), row("b", &["shared"], false), row("c", &["a-only"], true)];
        let holders = Holders::of(&bots);
        assert_eq!(holders.visible["shared"], ["a", "b"]);
        assert_eq!(holders.visible["a-only"], ["a"], "a hidden agent's hold is not listed");
        assert!(holders.hidden.contains_key("a-only"));
        assert!(!holders.viewable("a-only"));

        let all = [skill("shared", None), skill("a-only", None), skill("unused", None)];
        let unused = entry(&all[2], &holders);
        assert_eq!(unused["agents"], json!([]), "no agent has it: the \"Not on any agent\" group");
        assert_eq!(entry(&all[0], &holders)["agents"], json!(["a", "b"]));
    }

    #[test]
    fn a_delete_names_a_bounded_batch_without_repeats() {
        let ids = requested(&json!({"skillIds": ["one", " one ", "two"]})).expect("a batch");
        assert_eq!(ids, ["one", "two"]);
        assert!(requested(&json!({"skillIds": []})).is_err());
        assert!(requested(&json!({"skillIds": [""]})).is_err());
        assert!(requested(&json!({})).is_err());
        let many: Vec<String> = (0..=MAX_PER_DELETE).map(|n| format!("s{n}")).collect();
        assert!(requested(&json!({"skillIds": many})).is_err(), "the client sends batches of {MAX_PER_DELETE}");
    }
}
