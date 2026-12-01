//! Load estimates use actual run durations, calendar deadlines and provider usage windows.
use super::*;
use anyhow::{Context, Result, ensure};
use std::collections::HashSet;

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
    Ok(json!({"suggestions":suggestions,"truncated":calendar["truncated"],"usage":usage}))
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

pub(super) fn apply(hub: &Hub, bot: &str, changes: &Value) -> Result<()> {
    let items = changes.as_array().context("changes must be a list")?;
    ensure!(!items.is_empty() && items.len() <= 100, "choose 1 to 100 changes");
    let bots = hub.store.bots()?;
    hub.routines.change(&hub.store, |state| {
        let mut seen = HashSet::new();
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
        }
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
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
}
