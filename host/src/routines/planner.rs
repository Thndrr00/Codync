//! Load estimates use actual run durations, calendar deadlines and provider usage windows.
use super::*;
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// How many changes one batch may carry; a plan offers no more than this.
const MAX_CHANGES: usize = 100;
/// Where the batch last applied from one bot's page is kept, so it can be undone.
const UNDO_KEY: &str = "routines.plannerUndo.v1";

/// What one applied change replaced, so the batch can be undone while nothing else touched those
/// routines. `applied_at` is the routine's `updatedAt` right after the change: any later edit makes
/// the undo refuse rather than overwrite it.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Replaced {
    pub routine_id: String,
    pub name: String,
    pub applied_at: i64,
    /// The next runs the routine had before the batch.
    pub next_runs: Vec<Option<i64>>,
    /// The bot the routine belonged to before the batch.
    pub bot_id: String,
}

fn undo_key(bot: &str) -> String {
    format!("{UNDO_KEY}.{bot}")
}

pub(super) fn plan(hub: &Hub, bot: &str) -> Result<Value> {
    let now = now_ms();
    let calendar = hub.routines.calendar(bot, now, now + 7 * 86_400_000)?;
    let bots = hub.store.bots()?;
    let usage = hub.usage.locked().clone();
    let state = hub.routines.state.locked().clone();
    let mut slots: Vec<(String, String, i64, i64)> = Vec::new();
    for owner in bots.iter().filter(|b| !b.deleted && !b.config.is_group()) {
        let projection = hub.routines.calendar(&owner.config.id, now, now + 7 * 86_400_000)?;
        for item in projection["scheduled"].as_array().into_iter().flatten() {
            let Some(id) = item["routineId"].as_str() else { continue };
            let Some(at) = item["at"].as_i64() else { continue };
            let duration = estimate(&state, id);
            slots.push((id.into(), owner.config.id.clone(), at, at.saturating_add(duration)));
        }
    }
    for run in state.runs.iter().filter(|r| r.status.active()) {
        let at = run.started_at.unwrap_or(run.created_at);
        slots.push((run.routine_id.clone(), run.bot_id.clone(), at, now.max(at + estimate(&state, &run.routine_id))));
    }
    let mut suggestions = Vec::new();
    let mut seen = HashSet::new();
    for item in calendar["scheduled"].as_array().into_iter().flatten() {
        let Some(id) = item["routineId"].as_str() else { continue };
        if !seen.insert(id.to_owned()) {
            continue;
        }
        let Some(routine) = state.routines.iter().find(|r| r.id == id) else { continue };
        let owner = bots.iter().find(|b| b.config.id == bot).context("bot not found")?;
        let at = item["at"].as_i64().context("calendar deadline missing")?;
        let duration = estimate(&state, id);
        let peers: Vec<_> =
            slots.iter().filter(|slot| slot.0.as_str() != id && slot.2 < at + duration && slot.3 > at).collect();
        let same_bot = peers.iter().filter(|slot| slot.1.as_str() == bot).count();
        let same_model = peers
            .iter()
            .filter(|slot| {
                let owner_id = slot.1.as_str();
                bots.iter().any(|x| {
                    x.config.id.as_str() == owner_id
                        && x.config.backend == owner.config.backend
                        && x.config.model == owner.config.model
                })
            })
            .count();
        let provider_prefix = format!("{}:", owner.config.backend);
        let exact_provider = owner.config.account.as_ref().map(|account| format!("{provider_prefix}{account}"));
        let blocked_until = usage
            .providers
            .iter()
            .filter(|p| {
                let mine = p.id == owner.config.backend
                    || exact_provider.as_deref() == Some(p.id.as_str())
                    || (exact_provider.is_none() && p.id.starts_with(&provider_prefix));
                mine && now - p.updated_at < 15 * 60_000
            })
            .flat_map(|p| &p.windows)
            .filter(|w| w.text.is_none() && w.percent >= 90.0)
            .filter_map(|w| w.resets_at)
            .filter(|reset| *reset > at)
            .max();
        if same_bot == 0 && same_model < 2 && blocked_until.is_none() {
            continue;
        }
        let mut proposed = blocked_until.unwrap_or(at + duration).max(at + 60_000);
        for _ in 0..1000 {
            let end = slots
                .iter()
                .filter(|slot| {
                    slot.0.as_str() != id && slot.1.as_str() == bot && slot.2 < proposed + duration && slot.3 > proposed
                })
                .map(|slot| slot.3)
                .max();
            match end {
                Some(end) => proposed = end + 60_000,
                None => break,
            }
        }
        suggestions.push(json!({"routineId":id,"name":routine.name,"updatedAt":routine.updated_at,"from":at,"to":proposed,
            "reason":format!("{same_bot} overlapping runs on this bot; {same_model} on this model{}", if blocked_until.is_some() { "; usage window near capacity" } else { "" }),
            "durationMs":duration}));
        // Reserve each proposal so the batch does not create new overlaps.
        for slot in slots.iter_mut().filter(|slot| slot.0.as_str() == id && slot.2 == at) {
            slot.2 = proposed;
            slot.3 = proposed + duration;
        }
    }
    let (suggestions, too_many) = batched(suggestions);
    let cut = calendar["truncated"].as_bool().unwrap_or(false) || too_many;
    Ok(json!({"suggestions":suggestions,"truncated":cut}))
}

/// The proposals one batch can carry: the first [`MAX_CHANGES`], with whether any were left for the
/// next plan. A page never offers a batch `apply` would refuse.
fn batched(mut suggestions: Vec<Value>) -> (Vec<Value>, bool) {
    let left = suggestions.len() > MAX_CHANGES;
    suggestions.truncate(MAX_CHANGES);
    (suggestions, left)
}

fn estimate(state: &State, id: &str) -> i64 {
    let mut durations: Vec<i64> = state
        .runs
        .iter()
        .filter(|r| r.routine_id == id)
        .filter_map(|r| Some(r.finished_at? - r.started_at?))
        .filter(|d| *d > 0)
        .collect();
    durations.sort_unstable();
    durations.get(durations.len() / 2).copied().unwrap_or(5 * 60_000).clamp(60_000, 86_400_000)
}

pub(super) fn apply(hub: &Hub, bot: &str, changes: &Value) -> Result<Vec<Replaced>> {
    let items = changes.as_array().context("changes must be a list")?;
    ensure!(!items.is_empty() && items.len() <= MAX_CHANGES, "choose 1 to {MAX_CHANGES} changes");
    let bots = hub.store.bots()?;
    let replaced = hub.routines.change(&hub.store, |state| {
        let mut seen = HashSet::new();
        let mut changed = Vec::new();
        for item in items {
            let id = required(item, "routineId")?;
            ensure!(seen.insert(id), "duplicate routine in batch");
            ensure!(
                !state.runs.iter().any(|r| r.routine_id == id && r.status.active()),
                "an active routine cannot be moved or rescheduled"
            );
            let routine = state
                .routines
                .iter_mut()
                .find(|r| r.id == id && r.bot_id == bot && !r.deleted)
                .context("routine not found")?;
            ensure!(item["updatedAt"].as_i64() == Some(routine.updated_at), "routine changed; refresh the plan");
            let before = Replaced {
                routine_id: routine.id.clone(),
                name: routine.name.clone(),
                applied_at: routine.updated_at,
                next_runs: routine.next_runs.clone(),
                bot_id: routine.bot_id.clone(),
            };
            if let Some(target) = item["targetBotId"].as_str() {
                ensure!(
                    bots.iter().any(|b| b.config.id == target
                        && !b.deleted
                        && !b.config.hidden
                        && !b.config.is_group()
                        && !crate::external::is_external(&b.config)),
                    "choose an agent bot"
                );
                ensure!(
                    hub.store.flow_links(&routine.id)?.is_empty(),
                    "disconnect this routine's bot flow before moving it"
                );
                routine.bot_id = target.into();
            }
            if let Some(at) = item["to"].as_i64() {
                ensure!(at > now_ms() && at <= now_ms() + 60 * 86_400_000, "choose a time in the next 60 days");
                let index = routine
                    .next_runs
                    .iter()
                    .enumerate()
                    .filter_map(|(i, at)| at.map(|at| (i, at)))
                    .min_by_key(|(_, at)| *at)
                    .map(|(i, _)| i)
                    .context("routine has no next scheduled run")?;
                routine.next_runs[index] = Some(at);
            }
            routine.updated_at = now_ms().max(routine.updated_at + 1);
            changed.push(Replaced { applied_at: routine.updated_at, ..before });
        }
        Ok(changed)
    })?;
    Ok(restored)
}

/// Remembers the batch just applied from `bot`'s page, so it can be undone.
pub(super) fn remember(hub: &Hub, bot: &str, replaced: &[Replaced]) -> Result<()> {
    if replaced.is_empty() {
        return hub.store.kv_delete(&undo_key(bot));
    }
    hub.store.kv_set(&undo_key(bot), &serde_json::to_string(replaced)?)
}

/// What the batch would change, as lines a client tints like a diff: `−` what each routine has,
/// `+` what it would get.
pub(super) fn batch_diff(suggestions: &[Value]) -> String {
    let mut lines =
        vec![format!("{} run{} would move:", suggestions.len(), if suggestions.len() == 1 { "" } else { "s" })];
    for suggestion in suggestions {
        let name = suggestion["name"].as_str().unwrap_or("Routine");
        lines.push(format!("\u{2212} {name}: {}", super::workbench::date(suggestion["from"].as_i64())));
        lines.push(format!("+ {name}: {}", super::workbench::date(suggestion["to"].as_i64())));
        if let Some(reason) = suggestion["reason"].as_str().filter(|r| !r.is_empty()) {
            lines.push(format!("  {reason}"));
        }
    }
    lines.join("\n")
}

/// Whether `bot`'s page has an applied plan that can still be undone.
pub(super) fn has_undo(hub: &Hub, bot: &str) -> bool {
    hub.store.kv_read(&undo_key(bot)).ok().flatten().is_some_and(|raw| !raw.is_empty() && raw != "[]")
}

impl Routines {
    /// Undoes the batch last applied from `bot`'s page while nothing else touched those routines.
    /// Returns the routines put back.
    pub(super) fn undo_plan(&self, hub: &Hub, bot: &str) -> Result<Vec<String>> {
        let Some(raw) = hub.store.kv_read(&undo_key(bot))? else {
            anyhow::bail!("there is no applied plan to undo");
        };
        let replaced: Vec<Replaced> = serde_json::from_str(&raw).context("unreadable applied plan")?;
        let restored = self.change(&hub.store, |state| {
            // A routine edited since the batch keeps that edit: the whole undo is refused.
            let moved: Vec<&Replaced> = replaced
                .iter()
                .filter(|r| state.routines.iter().any(|x| x.id == r.routine_id && x.updated_at != r.applied_at))
                .collect();
            ensure!(moved.is_empty(), "a routine changed since the plan; apply a new plan instead");
            for entry in &replaced {
                if let Some(routine) = state.routines.iter_mut().find(|r| r.id == entry.routine_id && !r.deleted) {
                    routine.next_runs.clone_from(&entry.next_runs);
                    routine.bot_id.clone_from(&entry.bot_id);
                    routine.updated_at = now_ms().max(routine.updated_at + 1);
                }
            }
            Ok(replaced.iter().map(|r| r.name.clone()).collect::<Vec<_>>())
        })?;
        hub.store.kv_delete(&undo_key(bot))?;
        Ok(restored)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use crate::remote::identity::Identity;
    use crate::store::BotConfig;
    use std::path::PathBuf;

    /// A hub with two agent bots and one routine (`routine`) on `bot`, ready for the calendar.
    fn hub(name: &str) -> (Arc<Hub>, PathBuf) {
        let dir = std::env::temp_dir().join(format!("codync-planner-{name}-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let store = Store::open(std::path::Path::new(":memory:")).unwrap();
        for (id, bot) in [("bot", "Mika"), ("other", "Nori")] {
            let cfg: BotConfig =
                serde_json::from_value(json!({"id": id, "name": bot, "cwd": dir.display().to_string()})).unwrap();
            store.save_bot(&cfg).unwrap();
        }
        let hub = Hub::new(store, format!("planner-{name}"), Identity::load_or_create(&dir).unwrap(), "t".into(), 0);
        hub.routines
            .change(&hub.store, |s| {
                s.routines.push(super::super::tests::routine());
                Ok(())
            })
            .unwrap();
        (hub, dir)
    }

    fn updated_at(hub: &Hub, id: &str) -> i64 {
        hub.routines.state.locked().routines.iter().find(|r| r.id == id).unwrap().updated_at
    }

    fn next_runs(hub: &Hub, id: &str) -> Vec<Option<i64>> {
        hub.routines.state.locked().routines.iter().find(|r| r.id == id).unwrap().next_runs.clone()
    }

    #[test]
    fn duration_estimate_ignores_unfinished_runs_and_uses_median() {
        let r = super::super::tests::routine();
        let mut state = State::default();
        for duration in [60_000, 120_000, 900_000] {
            let mut run = new_run(&r, Value::Null, None);
            run.started_at = Some(1);
            run.finished_at = Some(duration + 1);
            state.runs.push(run);
        }
        assert_eq!(estimate(&state, &r.id), 120_000);
    }

    #[test]
    fn a_plan_names_its_suggestions_without_the_usage_report() {
        let (hub, dir) = hub("plan");
        hub.routines
            .change(&hub.store, |s| {
                s.routines[0].triggers = vec![Trigger::Interval { seconds: 3600 }];
                Ok(())
            })
            .unwrap();
        let plan = plan(&hub, "bot").unwrap();
        assert!(plan["suggestions"].is_array());
        assert_eq!(plan["truncated"], false, "nothing was cut with one routine");
        assert!(plan.get("usage").is_none(), "the page shows proposals, not the whole usage report");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_plan_carries_no_more_than_one_batch() {
        let many: Vec<Value> = (0..=MAX_CHANGES).map(|i| json!({"routineId": format!("r{i}")})).collect();
        let (kept, cut) = batched(many);
        assert_eq!(kept.len(), MAX_CHANGES, "apply would refuse a larger batch");
        assert!(cut, "the rest waits for the next plan");
        let (kept, cut) = batched(vec![json!({"routineId": "r"})]);
        assert_eq!(kept.len(), 1);
        assert!(!cut);
    }

    #[test]
    fn a_batch_keeps_between_one_and_a_hundred_changes() {
        let (hub, dir) = hub("cap");
        let at = now_ms() + 3_600_000;
        let item = json!({"routineId": "routine", "updatedAt": 0, "to": at});
        assert_eq!(apply(&hub, "bot", &json!([])).unwrap_err().to_string(), "choose 1 to 100 changes");
        assert_eq!(
            apply(&hub, "bot", &Value::Array(vec![item.clone(); 101])).unwrap_err().to_string(),
            "choose 1 to 100 changes"
        );
        let repeated = apply(&hub, "bot", &Value::Array(vec![item; 2])).unwrap_err().to_string();
        assert!(repeated.contains("duplicate routine"), "{repeated}");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_plan_made_before_an_edit_is_refused() {
        let (hub, dir) = hub("stale");
        let stale = json!([{"routineId": "routine", "updatedAt": updated_at(&hub, "routine") + 1,
            "to": now_ms() + 3_600_000}]);
        let message = apply(&hub, "bot", &stale).unwrap_err().to_string();
        assert!(message.contains("refresh the plan"), "{message}");
        assert_eq!(next_runs(&hub, "routine"), [Some(60_000)], "a refused plan changes nothing");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_batch_that_fails_partway_changes_nothing() {
        let (hub, dir) = hub("atomic");
        let mut later = super::super::tests::routine();
        later.id = "later".into();
        later.next_runs = vec![Some(120_000)];
        later.updated_at = 5;
        hub.routines
            .change(&hub.store, |s| {
                s.routines.push(later);
                Ok(())
            })
            .unwrap();
        let at = now_ms() + 3_600_000;
        let batch = json!([
            {"routineId": "routine", "updatedAt": 0, "to": at},
            {"routineId": "later", "updatedAt": 4, "to": at},
        ]);
        assert!(apply(&hub, "bot", &batch).is_err(), "the second change is stale");
        assert_eq!(next_runs(&hub, "routine"), [Some(60_000)], "the first change is not kept");
        assert_eq!(updated_at(&hub, "routine"), 0);
        assert_eq!(next_runs(&hub, "later"), [Some(120_000)]);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn an_approved_batch_reschedules_and_moves() {
        let (hub, dir) = hub("apply");
        let at = now_ms() + 3_600_000;
        let batch = json!([{"routineId": "routine", "updatedAt": 0, "to": at, "targetBotId": "other"}]);
        apply(&hub, "bot", &batch).unwrap();
        let state = hub.routines.state.locked();
        let routine = state.routines.iter().find(|r| r.id == "routine").unwrap();
        assert_eq!(routine.next_runs, [Some(at)]);
        assert_eq!(routine.bot_id, "other");
        assert!(routine.updated_at > 0);
        drop(state);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_plan_diff_marks_what_each_routine_gives_up_and_gets() {
        let suggestions = vec![json!({"name": "Check", "from": 0, "to": 3_600_000, "reason": "1 overlapping run"})];
        let diff = batch_diff(&suggestions);
        assert!(diff.starts_with("1 run would move:"), "{diff}");
        assert!(diff.contains("\u{2212} Check: 1970-01-01 00:00 UTC"), "{diff}");
        assert!(diff.contains("+ Check: 1970-01-01 01:00 UTC"), "{diff}");
        assert!(diff.contains("  1 overlapping run"), "{diff}");
        assert_eq!(
            batch_diff(&[json!({"name": "A"}), json!({"name": "B"})]).lines().next(),
            Some("2 runs would move:")
        );
    }

    #[test]
    fn an_applied_plan_can_be_undone_once_while_nothing_else_edits_it() {
        let (hub, dir) = hub("undo");
        let at = now_ms() + 3_600_000;
        let replaced =
            apply(&hub, "bot", &json!([{"routineId": "routine", "updatedAt": 0, "to": at, "targetBotId": "other"}]))
                .unwrap();
        remember(&hub, "bot", &replaced).unwrap();
        assert_eq!(next_runs(&hub, "routine"), [Some(at)], "the batch applied");
        assert_eq!(hub.routines.undo_plan(&hub, "bot").unwrap(), vec!["Check".to_owned()]);
        assert_eq!(next_runs(&hub, "routine"), [Some(60_000)], "the next run comes back");
        assert_eq!(hub.routines.state.locked().routines[0].bot_id, "bot", "and its bot too");
        assert!(hub.routines.undo_plan(&hub, "bot").is_err(), "the undo is used once");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn an_undo_is_refused_after_someone_edits_a_routine() {
        let (hub, dir) = hub("undo-stale");
        let at = now_ms() + 3_600_000;
        let replaced = apply(&hub, "bot", &json!([{"routineId": "routine", "updatedAt": 0, "to": at}])).unwrap();
        remember(&hub, "bot", &replaced).unwrap();
        hub.routines
            .change(&hub.store, |s| {
                s.routines[0].updated_at += 5;
                Ok(())
            })
            .unwrap();
        let message = hub.routines.undo_plan(&hub, "bot").unwrap_err().to_string();
        assert!(message.contains("apply a new plan instead"), "{message}");
        assert_eq!(next_runs(&hub, "routine"), [Some(at)], "the refused undo changes nothing");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_move_only_goes_to_an_agent_bot() {
        let (hub, dir) = hub("move");
        let group: BotConfig = serde_json::from_value(
            json!({"id": "team", "kind": "group", "name": "Team", "cwd": dir.display().to_string()}),
        )
        .unwrap();
        hub.store.save_bot(&group).unwrap();
        let batch = json!([{"routineId": "routine", "updatedAt": 0, "targetBotId": "team"}]);
        assert_eq!(apply(&hub, "bot", &batch).unwrap_err().to_string(), "choose an agent bot");
        let missing = json!([{"routineId": "routine", "updatedAt": 0, "targetBotId": "removed"}]);
        assert_eq!(apply(&hub, "bot", &missing).unwrap_err().to_string(), "choose an agent bot");
        assert_eq!(
            hub.routines.state.locked().routines[0].bot_id,
            "bot",
            "a refused move leaves the routine where it was"
        );
        let _ = std::fs::remove_dir_all(dir);
    }
}
