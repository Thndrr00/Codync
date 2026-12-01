//! Run comparison: what each run kept (its reply, the artifacts it touched, its duration, tokens
//! and cost), two runs side by side with what changed between them, and restoring an older run's
//! reply as the routine's latest output.
use super::{Arc, EntryKind, Hub, Lane, LockExt, Routines, Run, Status, Store, Value, json, now_ms};
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

/// How much of a run's reply is kept for comparing.
const MAX_OUTPUT: usize = 20_000;
/// How many artifacts a run keeps a record of.
const MAX_ARTIFACTS: usize = 20;
/// How many lines of each reply the line diff compares.
const MAX_DIFF_LINES: usize = 400;

/// An artifact a run created or changed, as it stood when the run ended.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RunArtifact {
    pub id: String,
    pub title: String,
    pub rev: i64,
}

/// `text` cut to at most `max` bytes on a character boundary, marked when cut.
pub fn bounded(text: &str, max: usize) -> String {
    if text.len() <= max {
        return text.to_owned();
    }
    let mut end = max;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}\u{2026}", &text[..end])
}

/// The reply a run keeps for comparing.
pub(super) fn kept_output(text: Option<&str>) -> Option<String> {
    text.map(str::trim).filter(|t| !t.is_empty()).map(|t| bounded(t, MAX_OUTPUT))
}

/// The artifacts of `bot`'s that changed since `since`, newest first.
pub(super) fn touched_artifacts(store: &Store, bot: &str, since: i64) -> Vec<RunArtifact> {
    let mut list: Vec<_> =
        crate::chat::artifacts::list(store, bot).into_iter().filter(|a| a.updated_at >= since).collect();
    list.sort_by_key(|a| std::cmp::Reverse(a.updated_at));
    list.into_iter().take(MAX_ARTIFACTS).map(|a| RunArtifact { id: a.id, title: a.title, rev: a.rev }).collect()
}

fn duration_ms(run: &Run) -> Option<i64> {
    Some(run.finished_at? - run.started_at?).filter(|d| *d >= 0)
}

pub(super) fn duration_text(ms: i64) -> String {
    let seconds = ms / 1000;
    if seconds < 60 {
        format!("{seconds}s")
    } else if seconds < 3600 {
        format!("{}m {}s", seconds / 60, seconds % 60)
    } else {
        format!("{}h {}m", seconds / 3600, seconds % 3600 / 60)
    }
}

pub(super) fn status_text(status: Status) -> &'static str {
    match status {
        Status::Pending => "Queued",
        Status::Starting => "Starting",
        Status::Running => "Running",
        Status::Recovering => "Resuming",
        Status::Succeeded => "Succeeded",
        Status::Failed => "Failed",
        Status::Interrupted => "Interrupted",
        Status::Cancelled => "Cancelled",
    }
}

fn cost_text(run: &Run) -> Option<String> {
    let amount = run.cost?;
    Some(match run.cost_currency.as_deref() {
        None | Some("USD") => format!("${amount:.4}"),
        Some(code) => format!("{amount:.4} {code}"),
    })
}

/// One run's side of the comparison.
pub(super) fn describe(run: &Run) -> String {
    let artifacts = if run.artifacts.is_empty() {
        "None".to_owned()
    } else {
        run.artifacts.iter().map(|a| format!("{} (v{})", a.title, a.rev)).collect::<Vec<_>>().join(", ")
    };
    format!(
        "Started: {}\nStatus: {}\nDuration: {}\nTokens: {}\nCost: {}\nArtifacts: {artifacts}\n\nOutput:\n{}",
        super::workbench::date(Some(run.started_at.unwrap_or(run.created_at))),
        status_text(run.status),
        duration_ms(run).map_or_else(|| "Not available".to_owned(), duration_text),
        run.tokens.map_or_else(|| "Not reported".to_owned(), |t| t.to_string()),
        cost_text(run).unwrap_or_else(|| "Not reported".to_owned()),
        run.output.as_deref().unwrap_or("No output kept for this run."),
    )
}

/// What changed from run `a` to run `b`: the numbers, the artifacts and the reply line by line.
pub(super) fn changes(a: &Run, b: &Run) -> String {
    let mut lines = Vec::new();
    if a.status != b.status {
        lines.push(format!("Status: {} \u{2192} {}", status_text(a.status), status_text(b.status)));
    }
    if let (Some(x), Some(y)) = (duration_ms(a), duration_ms(b))
        && x != y
    {
        let sign = if y > x { "+" } else { "\u{2212}" };
        lines.push(format!(
            "Duration: {} \u{2192} {} ({sign}{})",
            duration_text(x),
            duration_text(y),
            duration_text((y - x).abs())
        ));
    }
    if let (Some(x), Some(y)) = (a.tokens, b.tokens)
        && x != y
    {
        let delta = i128::from(y) - i128::from(x);
        lines.push(format!("Tokens: {x} \u{2192} {y} ({delta:+})"));
    }
    if let (Some(x), Some(y)) = (cost_text(a), cost_text(b))
        && x != y
    {
        lines.push(format!("Cost: {x} \u{2192} {y}"));
    }
    let changed: Vec<_> = b
        .artifacts
        .iter()
        .filter_map(|x| a.artifacts.iter().find(|y| y.id == x.id && y.rev != x.rev).map(|before| (before, x)))
        .collect();
    if !changed.is_empty() {
        let list =
            changed.iter().map(|(before, after)| format!("{} (v{} \u{2192} v{})", after.title, before.rev, after.rev));
        lines.push(format!("Changed artifacts: {}", list.collect::<Vec<_>>().join(", ")));
    }
    let added: Vec<_> = b.artifacts.iter().filter(|x| !a.artifacts.iter().any(|y| y.id == x.id)).collect();
    let removed: Vec<_> = a.artifacts.iter().filter(|x| !b.artifacts.iter().any(|y| y.id == x.id)).collect();
    if !added.is_empty() {
        lines.push(format!(
            "Only in the second run: {}",
            added.iter().map(|a| a.title.as_str()).collect::<Vec<_>>().join(", ")
        ));
    }
    if !removed.is_empty() {
        lines.push(format!(
            "Only in the first run: {}",
            removed.iter().map(|a| a.title.as_str()).collect::<Vec<_>>().join(", ")
        ));
    }
    let diff = line_diff(a.output.as_deref().unwrap_or_default(), b.output.as_deref().unwrap_or_default());
    if lines.is_empty() && diff.is_none() {
        return "Nothing changed between these runs.".to_owned();
    }
    let mut text = lines.join("\n");
    match diff {
        Some(diff) => {
            if !text.is_empty() {
                text.push_str("\n\n");
            }
            text.push_str("Output (\u{2212} first run, + second run):\n");
            text.push_str(&diff);
        }
        None => text.push_str("\nThe output is the same."),
    }
    text
}

/// The reply's lines that differ, marked `-`/`+`, with long unchanged stretches folded; `None`
/// when the replies match.
pub(super) fn line_diff(a: &str, b: &str) -> Option<String> {
    if a == b {
        return None;
    }
    let x: Vec<&str> = a.lines().take(MAX_DIFF_LINES).collect();
    let y: Vec<&str> = b.lines().take(MAX_DIFF_LINES).collect();
    // Longest common subsequence table, from the end.
    let mut table = vec![vec![0u16; y.len() + 1]; x.len() + 1];
    for i in (0..x.len()).rev() {
        for j in (0..y.len()).rev() {
            table[i][j] = if x[i] == y[j] { table[i + 1][j + 1] + 1 } else { table[i + 1][j].max(table[i][j + 1]) };
        }
    }
    let mut out: Vec<String> = Vec::new();
    let mut same = 0usize;
    let flush = |out: &mut Vec<String>, same: &mut usize| {
        if *same > 0 {
            out.push(format!("  \u{2026} {} unchanged line{}", same, if *same == 1 { "" } else { "s" }));
            *same = 0;
        }
    };
    let (mut i, mut j) = (0, 0);
    while i < x.len() || j < y.len() {
        if i < x.len() && j < y.len() && x[i] == y[j] {
            same += 1;
            i += 1;
            j += 1;
        } else if i < x.len() && (j == y.len() || table[i + 1][j] >= table[i][j + 1]) {
            flush(&mut out, &mut same);
            out.push(format!("\u{2212} {}", x[i]));
            i += 1;
        } else {
            flush(&mut out, &mut same);
            out.push(format!("+ {}", y[j]));
            j += 1;
        }
    }
    flush(&mut out, &mut same);
    if a.lines().count() > MAX_DIFF_LINES || b.lines().count() > MAX_DIFF_LINES {
        out.push(format!("Only the first {MAX_DIFF_LINES} lines were compared."));
    }
    Some(out.join("\n"))
}

impl Routines {
    /// Adds a turn's tokens to the routine run `run_id`.
    pub fn add_tokens(&self, store: &Store, run_id: &str, tokens: u64) -> Result<()> {
        if tokens == 0 {
            return Ok(());
        }
        self.change(store, |s| {
            if let Some(run) = s.runs.iter_mut().find(|r| r.id == run_id) {
                run.tokens = Some(run.tokens.unwrap_or(0).saturating_add(tokens));
            }
            Ok(())
        })
    }

    /// Sets what routine run `run_id` has cost so far: its own session's total, as the agent
    /// reports it.
    pub fn set_cost(&self, store: &Store, run_id: &str, amount: f64, currency: &str) -> Result<()> {
        if !amount.is_finite() || amount < 0.0 || currency.is_empty() || currency.len() > 8 {
            return Ok(());
        }
        let unchanged = self.state.locked().runs.iter().any(|r| {
            r.id == run_id
                && r.cost.is_some_and(|c| (c - amount).abs() < 1e-9)
                && r.cost_currency.as_deref() == Some(currency)
        });
        if unchanged {
            return Ok(());
        }
        self.change(store, |s| {
            if let Some(run) = s.runs.iter_mut().find(|r| r.id == run_id) {
                run.cost = Some(amount);
                run.cost_currency = Some(currency.to_owned());
            }
            Ok(())
        })
    }

    /// `bot`'s finished runs with something to compare, newest first.
    pub fn comparable_runs(&self, bot: &str, limit: usize) -> Vec<Run> {
        self.state
            .locked()
            .runs
            .iter()
            .rev()
            .filter(|r| r.bot_id == bot && r.finished_at.is_some() && r.started_at.is_some())
            .take(limit)
            .cloned()
            .collect()
    }

    pub fn find_run(&self, bot: &str, id: &str) -> Option<Run> {
        self.state.locked().runs.iter().find(|r| r.id == id && r.bot_id == bot).cloned()
    }

    /// Posts run `run_id`'s kept reply in its routine's chat as the latest output, and sends it
    /// to the routine's outputs again.
    pub fn restore_output(&self, hub: &Arc<Hub>, bot: &str, run_id: &str) -> Result<()> {
        let run = self.find_run(bot, run_id).context("run not found")?;
        let output = run.output.clone().context("this run kept no output to restore")?;
        let routine = self
            .state
            .locked()
            .routines
            .iter()
            .find(|r| r.id == run.routine_id && !r.deleted)
            .cloned()
            .context("routine not found")?;
        let when = super::workbench::date(Some(run.started_at.unwrap_or(run.created_at)));
        let text = format!("Restored output of {} from the run of {when}:\n\n{output}", routine.name);
        let lane = match &run.thread_root {
            Some(root) => Lane::in_thread(bot, root),
            None => Lane::main(bot),
        };
        hub.add_entry(
            &lane,
            EntryKind::Notice,
            0,
            &json!({"text": text, "style": "info", "routineId": routine.id.clone(),
            "runId": run.id.clone(), "restoredAt": now_ms(), "source": "scheduled_task"}),
        )
        .context("couldn't post the restored output")?;
        if !routine.outputs.is_empty() {
            let hub = Arc::clone(hub);
            let event = Value::Null;
            tokio::spawn(async move {
                super::outputs::deliver(&hub, &routine.id, &routine.outputs, &event, &output).await;
            });
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::super::{new_run, tests::routine};
    use super::*;

    fn finished(output: &str, ms: i64, tokens: u64) -> Run {
        let mut run = new_run(&routine(), Value::Null, None);
        run.status = Status::Succeeded;
        run.started_at = Some(1_000);
        run.finished_at = Some(1_000 + ms);
        run.output = Some(output.into());
        run.tokens = Some(tokens);
        run
    }

    #[test]
    fn the_diff_marks_changed_lines_and_folds_the_rest() {
        let diff = line_diff("a\nb\nc\nd", "a\nb\nC\nd").unwrap();
        assert_eq!(diff, "  \u{2026} 2 unchanged lines\n\u{2212} c\n+ C\n  \u{2026} 1 unchanged line");
        assert_eq!(line_diff("same", "same"), None);
    }

    #[test]
    fn changes_name_the_numbers_that_moved() {
        let a = finished("one", 60_000, 100);
        let mut b = finished("one", 90_000, 150);
        b.artifacts.push(RunArtifact { id: "x".into(), title: "Report".into(), rev: 2 });
        let text = changes(&a, &b);
        assert!(text.contains("Duration: 1m 0s \u{2192} 1m 30s (+30s)"), "{text}");
        assert!(text.contains("Tokens: 100 \u{2192} 150 (+50)"), "{text}");
        assert!(text.contains("Only in the second run: Report"), "{text}");
        assert!(text.contains("The output is the same."), "{text}");
        assert_eq!(changes(&a, &a), "Nothing changed between these runs.");
    }

    #[test]
    fn kept_output_is_bounded_on_a_character_boundary() {
        let long = "é".repeat(MAX_OUTPUT);
        let kept = kept_output(Some(&long)).unwrap();
        assert!(kept.len() <= MAX_OUTPUT + '\u{2026}'.len_utf8());
        assert!(kept.ends_with('\u{2026}'));
        assert_eq!(kept_output(Some("  ")), None);
    }
}
