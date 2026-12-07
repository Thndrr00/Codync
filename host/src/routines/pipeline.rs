//! Pipelines between routines: when a run ends, each link of its routine starts the next routine
//! with the run's result (and the artifacts it touched) as the trigger data, or records why it
//! didn't. A link runs on a condition; a step may be tried again a few times before its own links
//! fire; a step that didn't run (skipped, cancelled) cascades that down the chain, so nothing after
//! it starts. Loops are refused when a link is made, and the chain is cut at [`MAX_DEPTH`] anyway.
use super::{LockExt, Routines, Run, State, Status, Store, Value, busy, cancel_run, json, new_run, now_ms};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// How many routines one routine may start.
pub const MAX_LINKS: usize = 10;
/// How many steps deep a pipeline may reach.
pub const MAX_DEPTH: u32 = 16;
/// How many times a step may be tried again.
pub const MAX_RETRIES: u32 = 5;
/// A step's retry waits this long.
const RETRY_DELAY_MS: i64 = 60_000;
/// How much of the upstream run's reply the next step sees.
const MAX_PASSED: usize = 16_000;

/// When a link starts the next routine, by how the run before it ended.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Condition {
    Succeeded,
    Failed,
    Finished,
    /// Succeeded, and its reply contains the link's text (any case).
    OutputContains,
}

impl Condition {
    pub const ALL: [Self; 4] = [Self::Succeeded, Self::Failed, Self::Finished, Self::OutputContains];

    pub fn id(self) -> &'static str {
        match self {
            Self::Succeeded => "succeeded",
            Self::Failed => "failed",
            Self::Finished => "finished",
            Self::OutputContains => "outputContains",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Succeeded => "When it succeeds",
            Self::Failed => "When it fails",
            Self::Finished => "When it ends either way",
            Self::OutputContains => "When its reply contains the text",
        }
    }

    pub fn parse(id: &str) -> Result<Self> {
        Self::ALL.into_iter().find(|c| c.id() == id).context("unknown pipeline condition")
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Link {
    pub routine_id: String,
    pub when: Condition,
    /// The text `OutputContains` looks for.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub text: String,
    /// Tries of the next step after its first, when it fails.
    #[serde(default)]
    pub retries: u32,
}

impl Link {
    /// Why this link doesn't start its routine after `run`, or `None` when it does.
    fn unmet(&self, run: &Run) -> Option<String> {
        let failed = matches!(run.status, Status::Failed | Status::Interrupted);
        let ok = match self.when {
            Condition::Succeeded => run.status == Status::Succeeded,
            Condition::Failed => failed,
            Condition::Finished => run.status == Status::Succeeded || failed,
            Condition::OutputContains => {
                run.status == Status::Succeeded
                    && run.output.as_deref().is_some_and(|o| o.to_lowercase().contains(&self.text.to_lowercase()))
            }
        };
        (!ok).then(|| match self.when {
            Condition::Succeeded => "Skipped: the step before it did not succeed".to_owned(),
            Condition::Failed => "Skipped: the step before it did not fail".to_owned(),
            Condition::Finished => "Skipped: the step before it did not finish".to_owned(),
            Condition::OutputContains => {
                format!("Skipped: the reply before it did not contain \u{201c}{}\u{201d}", self.text)
            }
        })
    }

    /// What the link reads like in a list.
    pub fn describe(&self, target: &str) -> String {
        let when = match self.when {
            Condition::OutputContains => format!("when the reply contains \u{201c}{}\u{201d}", self.text),
            other => other.label().to_lowercase(),
        };
        let retries = match self.retries {
            0 => String::new(),
            1 => ", 1 retry".to_owned(),
            n => format!(", {n} retries"),
        };
        format!("\u{2192} {target} {when}{retries}")
    }
}

/// The run of a pipeline that started this one.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Origin {
    pub run_id: String,
    pub routine_id: String,
    pub depth: u32,
    /// Tries of this step after its first.
    #[serde(default)]
    pub attempt: u32,
    pub retries: u32,
}

/// What follows the run at `index`, which just ended: a retry of this step while it has tries
/// left and may safely run again, else each link of its routine starts the next routine or records
/// why not.
pub(super) fn after_run(s: &mut State, index: usize, now: i64, safe: bool) {
    let mut run = s.runs[index].clone();
    // Its pipeline was cancelled while it ran: what comes after it doesn't run.
    if let Some(at) = s.cancelled_pipelines.iter().position(|id| id.as_str() == run.id.as_str()) {
        s.cancelled_pipelines.swap_remove(at);
        run.status = Status::Cancelled;
    }
    let failed = matches!(run.status, Status::Failed | Status::Interrupted);
    // An automatic retry is queued already (`retry.rs`): its outcome decides the links.
    if failed && run.retry_at.is_some() {
        return;
    }
    if failed
        && safe
        && let Some(origin) = run.pipeline.as_ref().filter(|o| o.attempt < o.retries)
        && let Some(routine) = s.routines.iter().find(|r| r.id == run.routine_id && !r.deleted && r.enabled)
    {
        let mut next = new_run(routine, run.event.clone(), None);
        next.not_before = Some(now + RETRY_DELAY_MS);
        next.pipeline = Some(Origin { attempt: origin.attempt + 1, ..origin.clone() });
        s.runs[index].retry_at = Some(now + RETRY_DELAY_MS);
        s.runs.push(next);
        return;
    }
    let Some(routine) = s.routines.iter().find(|r| r.id == run.routine_id) else { return };
    let (links, name) = (routine.pipeline.clone(), routine.name.clone());
    let depth = run.pipeline.as_ref().map_or(0, |o| o.depth) + 1;
    if depth > MAX_DEPTH {
        return;
    }
    for link in links {
        let Some(target) = s.routines.iter().find(|r| r.id == link.routine_id && !r.deleted) else { continue };
        let reason = if run.status == Status::Cancelled {
            Some("Skipped: the step before it did not run".to_owned())
        } else if let Some(unmet) = link.unmet(&run) {
            Some(unmet)
        } else if !target.enabled {
            Some("Skipped: the routine is paused".to_owned())
        } else if busy(s, &target.id) {
            Some("Skipped: the routine was already running".to_owned())
        } else {
            None
        };
        let mut next = new_run(target, Value::Null, None);
        next.pipeline = Some(Origin {
            run_id: run.id.clone(),
            routine_id: run.routine_id.clone(),
            depth,
            attempt: 0,
            retries: link.retries,
        });
        let skipped = reason.is_some();
        match reason {
            None => next.event = event(&run, &name),
            Some(reason) => {
                next.status = Status::Cancelled;
                next.finished_at = Some(now);
                next.detail = Some(reason);
            }
        }
        s.runs.push(next);
        if skipped {
            let last = s.runs.len() - 1;
            after_run(s, last, now, safe);
        }
    }
}

/// The trigger data the next step sees.
fn event(run: &Run, name: &str) -> Value {
    let output = run.output.as_deref().map(|o| super::compare::bounded(o, MAX_PASSED));
    json!({
        "source": "pipeline",
        "fromRoutine": name,
        "fromRoutineId": run.routine_id,
        "fromRunId": run.id,
        "status": run.status,
        "output": output,
        "artifacts": run.artifacts,
    })
}

/// Whether following links from `start` reaches `goal`.
fn reaches(s: &State, start: &str, goal: &str) -> bool {
    let mut seen = HashSet::new();
    let mut stack = vec![start.to_owned()];
    while let Some(id) = stack.pop() {
        if id == goal {
            return true;
        }
        if !seen.insert(id.clone()) {
            continue;
        }
        if let Some(r) = s.routines.iter().find(|r| r.id == id && !r.deleted) {
            stack.extend(r.pipeline.iter().map(|l| l.routine_id.clone()));
        }
    }
    false
}

/// The ids of `root` and every run a pipeline started from it, however deep.
fn descendants(s: &State, root: &str) -> HashSet<String> {
    let mut found = HashSet::from([root.to_owned()]);
    loop {
        let before = found.len();
        for run in &s.runs {
            if run.pipeline.as_ref().is_some_and(|o| found.contains(&o.run_id)) {
                found.insert(run.id.clone());
            }
        }
        if found.len() == before {
            return found;
        }
    }
}

impl Routines {
    /// Makes `from` (one of `bot`'s routines) start `link.routine_id` when a run of it ends.
    pub fn connect(&self, store: &Store, bot: &str, from: &str, link: Link) -> Result<()> {
        ensure!(link.retries <= MAX_RETRIES, "a step can be retried at most {MAX_RETRIES} times");
        if link.when == Condition::OutputContains {
            let text = link.text.trim();
            ensure!(
                !text.is_empty() && text.len() <= 200,
                "type the text the reply must contain (up to 200 characters)"
            );
        }
        let link = Link { text: link.text.trim().to_owned(), ..link };
        self.change(store, |s| {
            ensure!(from != link.routine_id.as_str(), "a routine can't start itself");
            ensure!(s.routines.iter().any(|r| r.id == link.routine_id && !r.deleted), "the next routine was not found");
            ensure!(!reaches(s, &link.routine_id, from), "this link would make a loop");
            let r = s
                .routines
                .iter_mut()
                .find(|r| r.id == from && r.bot_id == bot && !r.deleted)
                .context("routine not found")?;
            r.pipeline.retain(|l| l.routine_id.as_str() != link.routine_id.as_str());
            ensure!(r.pipeline.len() < MAX_LINKS, "a routine can start at most {MAX_LINKS} others");
            r.pipeline.push(link);
            r.updated_at = now_ms();
            Ok(())
        })
    }

    /// Removes the link from `from` to `to`.
    pub fn disconnect(&self, store: &Store, bot: &str, from: &str, to: &str) -> Result<()> {
        self.change(store, |s| {
            let r = s
                .routines
                .iter_mut()
                .find(|r| r.id == from && r.bot_id == bot && !r.deleted)
                .context("routine not found")?;
            let before = r.pipeline.len();
            r.pipeline.retain(|l| l.routine_id.as_str() != to);
            ensure!(r.pipeline.len() < before, "these routines are not linked");
            r.updated_at = now_ms();
            Ok(())
        })
    }

    /// Moves the link from `from` to `to` one place earlier (`up`) or later in the order its
    /// routine's links fire. Only the order on the page changes; conditions and retries stay.
    pub fn reorder_link(&self, store: &Store, bot: &str, from: &str, to: &str, up: bool) -> Result<()> {
        self.change(store, |s| {
            let r = s
                .routines
                .iter_mut()
                .find(|r| r.id == from && r.bot_id == bot && !r.deleted)
                .context("routine not found")?;
            let index = r.pipeline.iter().position(|l| l.routine_id == to).context("these routines are not linked")?;
            let target = if up { index.checked_sub(1) } else { (index + 1 < r.pipeline.len()).then_some(index + 1) };
            // The first link can't go up and the last can't go down: there it stays.
            if let Some(target) = target {
                r.pipeline.swap(index, target);
                r.updated_at = now_ms();
            }
            Ok(())
        })
    }

    /// Cancels the queued steps of the pipeline that run `run_id` (one of `bot`'s) started, and
    /// the run itself while it is queued; a step already running finishes, and its links then
    /// skip. Returns how many runs it cancelled.
    pub fn cancel_pipeline(&self, store: &Store, bot: &str, run_id: &str) -> Result<usize> {
        self.change(store, |s| {
            ensure!(s.runs.iter().any(|r| r.id == run_id && r.bot_id == bot), "run not found");
            let chain = descendants(s, run_id);
            let mut cancelled = 0;
            for run in s.runs.iter_mut().filter(|r| chain.contains(&r.id) && r.status == Status::Pending) {
                cancel_run(run);
                run.detail = Some("Cancelled with its pipeline".to_owned());
                cancelled += 1;
            }
            // Mark the chain so a running step's links skip when it ends.
            let running: Vec<String> =
                s.runs.iter().filter(|r| chain.contains(&r.id) && r.status.active()).map(|r| r.id.clone()).collect();
            s.cancelled_pipelines.extend(running);
            // Steps that never end (a removed bot) mustn't keep their mark forever.
            let excess = s.cancelled_pipelines.len().saturating_sub(1000);
            s.cancelled_pipelines.drain(..excess);
            Ok(cancelled)
        })
    }

    /// The pipeline runs of `bot`'s routines, newest first: each with the run that started it.
    pub fn pipeline_runs(&self, bot: &str, limit: usize) -> Vec<Run> {
        let s = self.state.locked();
        s.runs.iter().rev().filter(|r| r.bot_id == bot && r.pipeline.is_some()).take(limit).cloned().collect()
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::super::tests::routine;
    use super::*;

    fn state_with(links: Vec<Link>) -> State {
        let mut a = routine();
        a.id = "a".into();
        a.pipeline = links;
        let mut b = routine();
        b.id = "b".into();
        let mut c = routine();
        c.id = "c".into();
        c.pipeline = vec![Link { routine_id: "a".into(), when: Condition::Finished, text: String::new(), retries: 0 }];
        State { routines: vec![a, b, c], ..State::default() }
    }

    fn ended(s: &mut State, routine: &str, status: Status, output: Option<&str>) -> usize {
        let r = s.routines.iter().find(|r| r.id == routine).unwrap().clone();
        let mut run = new_run(&r, Value::Null, None);
        run.status = status;
        run.output = output.map(str::to_owned);
        s.runs.push(run);
        s.runs.len() - 1
    }

    fn link(when: Condition, text: &str, retries: u32) -> Link {
        Link { routine_id: "b".into(), when, text: text.into(), retries }
    }

    #[test]
    fn a_met_condition_queues_the_next_routine_with_the_result() {
        let mut s = state_with(vec![link(Condition::Succeeded, "", 0)]);
        let i = ended(&mut s, "a", Status::Succeeded, Some("report ready"));
        after_run(&mut s, i, 1_000, true);
        let next = s.runs.last().unwrap();
        assert_eq!(next.routine_id, "b");
        assert_eq!(next.status, Status::Pending);
        assert_eq!(next.event["source"], "pipeline");
        assert_eq!(next.event["output"], "report ready");
        assert_eq!(next.pipeline.as_ref().unwrap().run_id, s.runs[i].id);
    }

    #[test]
    fn an_unmet_condition_records_a_skip_and_cascades_it() {
        let mut s = state_with(vec![link(Condition::OutputContains, "ALERT", 0)]);
        s.routines[1].pipeline =
            vec![Link { routine_id: "c".into(), when: Condition::Finished, text: String::new(), retries: 0 }];
        s.routines[2].pipeline.clear();
        let i = ended(&mut s, "a", Status::Succeeded, Some("all quiet"));
        after_run(&mut s, i, 1_000, true);
        let skipped: Vec<_> = s.runs.iter().skip(1).map(|r| (r.routine_id.as_str(), r.status)).collect();
        assert_eq!(skipped, vec![("b", Status::Cancelled), ("c", Status::Cancelled)]);
        assert!(s.runs[1].detail.as_deref().unwrap().contains("ALERT"));
        assert_eq!(s.runs[2].detail.as_deref(), Some("Skipped: the step before it did not run"));
    }

    #[test]
    fn a_failed_step_is_retried_before_its_links_fire() {
        let mut s = state_with(vec![]);
        let i = ended(&mut s, "b", Status::Failed, None);
        s.runs[i].pipeline =
            Some(Origin { run_id: "up".into(), routine_id: "a".into(), depth: 1, attempt: 0, retries: 1 });
        after_run(&mut s, i, 1_000, true);
        let retry = s.runs.last().unwrap();
        assert_eq!((retry.routine_id.as_str(), retry.status), ("b", Status::Pending));
        assert_eq!(retry.pipeline.as_ref().unwrap().attempt, 1);
        assert_eq!(retry.not_before, Some(61_000));
        let count = s.runs.len();
        let last = count - 1;
        s.runs[last].status = Status::Failed;
        after_run(&mut s, last, 2_000, true);
        assert_eq!(s.runs.len(), count, "no tries left: nothing more is queued");
    }

    #[test]
    fn a_failed_step_that_acted_is_not_retried_by_its_pipeline() {
        let mut s = state_with(vec![]);
        let i = ended(&mut s, "b", Status::Failed, None);
        s.runs[i].pipeline =
            Some(Origin { run_id: "up".into(), routine_id: "a".into(), depth: 1, attempt: 0, retries: 2 });
        after_run(&mut s, i, 1_000, false);
        assert_eq!(s.runs.len(), 1, "only a step that did nothing is retried automatically");
    }

    #[test]
    fn loops_are_refused_and_cancel_reaches_the_whole_chain() {
        let s = state_with(vec![link(Condition::Succeeded, "", 0)]);
        assert!(reaches(&s, "c", "a"), "c starts a");
        assert!(!reaches(&s, "b", "a"), "b starts nothing");
        let store = Store::open(std::path::Path::new(":memory:")).unwrap();
        let routines = Routines::default();
        routines
            .change(&store, |st| {
                *st = state_with(vec![]);
                Ok(())
            })
            .unwrap();
        let back = Link { routine_id: "c".into(), when: Condition::Succeeded, text: String::new(), retries: 0 };
        assert!(routines.connect(&store, "bot", "a", back).is_err(), "a → c → a is a loop");
        let mut s = state_with(vec![link(Condition::Succeeded, "", 0)]);
        let i = ended(&mut s, "a", Status::Succeeded, Some("ok"));
        after_run(&mut s, i, 1_000, true);
        let root = s.runs[i].id.clone();
        routines
            .change(&store, |st| {
                *st = s.clone();
                Ok(())
            })
            .unwrap();
        assert_eq!(routines.cancel_pipeline(&store, "bot", &root).unwrap(), 1);
        assert_eq!(routines.state.locked().runs.last().unwrap().status, Status::Cancelled);
    }

    #[test]
    fn a_link_is_refused_when_it_would_start_itself_or_point_nowhere() {
        let store = Store::open(std::path::Path::new(":memory:")).unwrap();
        let routines = Routines::default();
        routines
            .change(&store, |st| {
                *st = state_with(vec![]);
                Ok(())
            })
            .unwrap();
        let itself = Link { routine_id: "a".into(), when: Condition::Succeeded, text: String::new(), retries: 0 };
        assert_eq!(
            routines.connect(&store, "bot", "a", itself).unwrap_err().to_string(),
            "a routine can't start itself"
        );
        let missing = Link { routine_id: "gone".into(), when: Condition::Succeeded, text: String::new(), retries: 0 };
        assert_eq!(
            routines.connect(&store, "bot", "a", missing).unwrap_err().to_string(),
            "the next routine was not found"
        );
        let empty_text =
            Link { routine_id: "b".into(), when: Condition::OutputContains, text: "  ".into(), retries: 0 };
        assert!(routines.connect(&store, "bot", "a", empty_text).unwrap_err().to_string().contains("type the text"));
        let too_many = Link { routine_id: "b".into(), when: Condition::Succeeded, text: String::new(), retries: 9 };
        assert!(routines.connect(&store, "bot", "a", too_many).unwrap_err().to_string().contains("at most 5"));
        assert!(routines.state.locked().routines[0].pipeline.is_empty(), "a refused link is not saved");
    }

    #[test]
    fn a_link_moves_in_the_order_its_routine_fires_them() {
        let store = Store::open(std::path::Path::new(":memory:")).unwrap();
        let routines = Routines::default();
        let mut root = routine();
        root.id = "root".into();
        root.pipeline = vec![
            Link { routine_id: "a".into(), when: Condition::Succeeded, text: String::new(), retries: 0 },
            Link { routine_id: "b".into(), when: Condition::Failed, text: String::new(), retries: 1 },
            Link { routine_id: "c".into(), when: Condition::Finished, text: String::new(), retries: 2 },
        ];
        routines
            .change(&store, |st| {
                st.routines.push(root);
                Ok(())
            })
            .unwrap();
        let order = || -> Vec<String> {
            routines.state.locked().routines[0].pipeline.iter().map(|l| l.routine_id.clone()).collect()
        };
        routines.reorder_link(&store, "bot", "root", "b", true).unwrap();
        assert_eq!(order(), ["b", "a", "c"], "up swaps with the link before it");
        routines.reorder_link(&store, "bot", "root", "b", false).unwrap();
        assert_eq!(order(), ["a", "b", "c"]);
        routines.reorder_link(&store, "bot", "root", "a", true).unwrap();
        assert_eq!(order(), ["a", "b", "c"], "the first link can't go up");
        routines.reorder_link(&store, "bot", "root", "c", false).unwrap();
        assert_eq!(order(), ["a", "b", "c"], "the last link can't go down");
        // A condition, retries and the rest of the link stay with the step.
        let b = routines.state.locked().routines[0].pipeline[1].clone();
        assert_eq!((b.when, b.retries), (Condition::Failed, 1));
        assert!(routines.reorder_link(&store, "bot", "root", "gone", true).is_err());
    }

    #[test]
    fn a_routine_starts_at_most_ten_others() {
        let store = Store::open(std::path::Path::new(":memory:")).unwrap();
        let routines = Routines::default();
        routines
            .change(&store, |st| {
                let mut root = routine();
                root.id = "root".into();
                st.routines.push(root);
                for i in 0..=MAX_LINKS {
                    let mut next = routine();
                    next.id = format!("r{i}");
                    st.routines.push(next);
                }
                Ok(())
            })
            .unwrap();
        for i in 0..=MAX_LINKS {
            let next =
                Link { routine_id: format!("r{i}"), when: Condition::Succeeded, text: String::new(), retries: 0 };
            let result = routines.connect(&store, "bot", "root", next);
            if i < MAX_LINKS {
                result.unwrap();
            } else {
                assert!(result.unwrap_err().to_string().contains("at most 10"), "the eleventh link is refused");
            }
        }
    }
}
