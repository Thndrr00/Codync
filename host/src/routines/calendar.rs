//! Bounded calendar projection; persisted next deadlines also reflect planner deferrals.
use super::{LockExt, Routines, Status, Trigger, Value, json, now_ms, public};
use anyhow::{Context, Result, bail};
use std::collections::{HashMap, HashSet};

/// Marks each run and occurrence with how many different routines share its minute: more than one
/// is a schedule conflict. A run and the occurrence it stood for count once.
pub(super) fn mark_conflicts(runs: &mut [Value], scheduled: &mut [Value]) {
    let mut by_at: HashMap<i64, HashSet<String>> = HashMap::new();
    for run in runs.iter() {
        let (Some(routine), Some(at)) = (run["routineId"].as_str(), at_of(run)) else { continue };
        by_at.entry(at.div_euclid(60_000)).or_default().insert(routine.to_owned());
    }
    for occurrence in scheduled.iter() {
        let (Some(routine), Some(at)) = (occurrence["routineId"].as_str(), at_of(occurrence)) else { continue };
        by_at.entry(at.div_euclid(60_000)).or_default().insert(routine.to_owned());
    }
    for run in runs.iter_mut() {
        if let Some(at) = at_of(run) {
            run["conflict"] = json!(by_at.get(&at.div_euclid(60_000)).map_or(1, HashSet::len));
        }
    }
    for occurrence in scheduled.iter_mut() {
        if let Some(at) = at_of(occurrence) {
            occurrence["conflict"] = json!(by_at.get(&at.div_euclid(60_000)).map_or(1, HashSet::len));
        }
    }
}

fn at_of(value: &Value) -> Option<i64> {
    value["scheduledFor"].as_i64().or_else(|| value["at"].as_i64()).or_else(|| value["createdAt"].as_i64())
}

impl Routines {
    /// The bot's calendar for [from, to]: the runs that stand for moments in the window, and the
    /// clock occurrences of its enabled routines that are still to come.
    pub fn calendar(&self, bot: &str, from: i64, to: i64) -> Result<Value> {
        if to < from || to.saturating_sub(from) > 60 * 86_400_000 {
            bail!("the calendar window must be at most 60 days");
        }
        let state = self.state.locked();
        let mut runs = state
            .runs
            .iter()
            .filter(|r| r.bot_id == bot)
            .filter_map(|run| {
                let at = run.scheduled_for.unwrap_or(run.created_at);
                (from..=to).contains(&at).then(|| {
                    json!({"id": run.id, "routineId": run.routine_id, "at": at, "status": run.status,
                            "skipped": run.status == Status::Cancelled && run.scheduled_for.is_some()})
                })
            })
            .collect::<Vec<_>>();
        let now = now_ms();
        let mut scheduled: Vec<Value> = vec![];
        for r in state.routines.iter().filter(|r| r.bot_id == bot && !r.deleted && r.enabled) {
            for (trigger, next) in r.triggers.iter().zip(&r.next_runs) {
                match trigger {
                    Trigger::Interval { seconds } => {
                        let Some(step) = seconds.checked_mul(1000).filter(|s| *s > 0) else {
                            continue;
                        };
                        let mut at = next.unwrap_or(now);
                        let lower = now.max(from.saturating_sub(1));
                        if at <= lower {
                            at = trigger.advance(at, lower)?.context("interval has no next run")?;
                        }
                        while at <= to && scheduled.len() < 1000 {
                            scheduled.push(json!({"routineId": r.id, "at": at}));
                            at += step;
                        }
                    }
                    Trigger::Once { at } => {
                        let at = next.unwrap_or(*at);
                        if at > now && (from..=to).contains(&at) {
                            scheduled.push(json!({"routineId": r.id, "at": at}));
                        }
                    }
                    Trigger::Cron { .. } => {
                        let mut at = next.or(trigger.next(now)?);
                        while let Some(time) = at {
                            if time > to || scheduled.len() >= 1000 {
                                break;
                            }
                            if time > now && time >= from {
                                scheduled.push(json!({"routineId": r.id, "at": time}));
                            }
                            at = trigger.next(time.max(now).max(from.saturating_sub(1)))?;
                        }
                    }
                    Trigger::Webhook | Trigger::Event { .. } | Trigger::Watch { .. } => {}
                }
            }
        }
        scheduled.sort_by_key(|e| e["at"].as_i64().unwrap_or(0));
        mark_conflicts(&mut runs, &mut scheduled);
        Ok(json!({
            "routines": state.routines.iter().filter(|r| r.bot_id == bot && !r.deleted).map(public).collect::<Vec<_>>(),
            "runs": runs,
            "truncated": scheduled.len() >= 1000,
            "scheduled": scheduled,
        }))
    }
}
