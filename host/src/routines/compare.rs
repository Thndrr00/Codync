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
/// How many runs the comparison export lists: the same page's rows, bounded.
const RUNS_EXPORT_MAX: usize = 200;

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

/// A spreadsheet cell: quoted, its own quotes doubled, and a leading formula character neutralized
/// so a spreadsheet program doesn't evaluate a run id or an artifact name.
fn cell(value: &str) -> String {
    let prefix = if value.starts_with(['=', '+', '-', '@', '\t', '\r', '\n']) { "'" } else { "" };
    format!("\"{prefix}{}\"", value.replace('"', "\"\""))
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

    /// `bot`'s comparison page as a spreadsheet: one row per finished run, so a run's numbers can
    /// be charted or kept outside Codync. Cells are quoted and formula-safe like the activity export.
    pub fn comparison_csv(&self, bot: &str) -> String {
        const HEADER: &str =
            "runId,routineId,status,startedAt,finishedAt,durationMs,tokens,cost,currency,artifacts,outputChars";
        let mut text = String::from(HEADER);
        text.push_str("\r\n");
        for run in self.comparable_runs(bot, RUNS_EXPORT_MAX) {
            let cells = [
                cell(&run.id),
                cell(&run.routine_id),
                cell(status_text(run.status)),
                run.started_at.map(|at| at.to_string()).unwrap_or_default(),
                run.finished_at.map(|at| at.to_string()).unwrap_or_default(),
                duration_ms(&run).map(|ms| ms.to_string()).unwrap_or_default(),
                run.tokens.map(|t| t.to_string()).unwrap_or_default(),
                run.cost.map(|c| format!("{c:.6}")).unwrap_or_default(),
                cell(run.cost_currency.as_deref().unwrap_or_default()),
                cell(&run.artifacts.iter().map(|a| a.title.as_str()).collect::<Vec<_>>().join("; ")),
                cell(&run.output.as_deref().map_or(0, |o| o.chars().count()).to_string()),
            ];
            text.push_str(&cells.join(","));
            text.push_str("\r\n");
        }
        text
    }

    /// The same rows as JSON: a list of run summaries, the shape the page shows.
    pub fn comparison_json(&self, bot: &str) -> Value {
        let rows: Vec<Value> = self
            .comparable_runs(bot, RUNS_EXPORT_MAX)
            .iter()
            .map(|run| {
                json!({
                    "id": run.id,
                    "routineId": run.routine_id,
                    "status": status_text(run.status),
                    "startedAt": run.started_at,
                    "finishedAt": run.finished_at,
                    "durationMs": duration_ms(run),
                    "tokens": run.tokens,
                    "cost": run.cost,
                    "currency": run.cost_currency,
                    "artifacts": run.artifacts,
                    "outputCharacters": run.output.as_deref().map_or(0, |o| o.chars().count()),
                })
            })
            .collect();
        json!({"runs": rows})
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
    use super::super::{Output, new_run, tests::routine};
    use super::*;
    use crate::remote::identity::Identity;
    use crate::store::BotConfig;
    use std::path::PathBuf;

    fn finished(output: &str, ms: i64, tokens: u64) -> Run {
        let mut run = new_run(&routine(), Value::Null, None);
        run.status = Status::Succeeded;
        run.started_at = Some(1_000);
        run.finished_at = Some(1_000 + ms);
        run.output = Some(output.into());
        run.tokens = Some(tokens);
        run
    }

    /// A hub with two agent bots and one routine (`routine`) on `bot`.
    fn hub(name: &str) -> (Arc<Hub>, PathBuf) {
        let dir = std::env::temp_dir().join(format!("codync-compare-{name}-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let store = Store::open(std::path::Path::new(":memory:")).unwrap();
        for (id, bot) in [("bot", "Mika"), ("other", "Nori")] {
            let cfg: BotConfig =
                serde_json::from_value(json!({"id": id, "name": bot, "cwd": dir.display().to_string()})).unwrap();
            store.save_bot(&cfg).unwrap();
        }
        let hub = Hub::new(store, format!("compare-{name}"), Identity::load_or_create(&dir).unwrap(), "t".into(), 0);
        hub.routines
            .change(&hub.store, |s| {
                s.routines.push(routine());
                Ok(())
            })
            .unwrap();
        (hub, dir)
    }

    fn keep(hub: &Hub, run: Run) -> String {
        let id = run.id.clone();
        hub.routines
            .change(&hub.store, |s| {
                s.runs.push(run);
                Ok(())
            })
            .unwrap();
        id
    }

    fn artifact(store: &Store, bot: &str, id: &str, title: &str, rev: i64, updated_at: i64) {
        let value = json!({"id": id, "botId": bot, "title": title, "size": 10, "sha256": "",
            "createdAt": updated_at, "updatedAt": updated_at, "rev": rev});
        store.kv_set(&format!("artifact.{bot}.{id}"), &value.to_string()).unwrap();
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

    #[test]
    fn touched_artifacts_lists_only_what_the_run_changed() {
        let store = Store::open(std::path::Path::new(":memory:")).unwrap();
        let changed = uuid::Uuid::new_v4().to_string();
        artifact(&store, "bot", &changed, "Report", 2, 1_500);
        artifact(&store, "bot", &uuid::Uuid::new_v4().to_string(), "Before the run", 1, 500);
        artifact(&store, "other", &uuid::Uuid::new_v4().to_string(), "Another bot's", 1, 2_000);
        let touched = touched_artifacts(&store, "bot", 1_000);
        assert_eq!(touched, [RunArtifact { id: changed, title: "Report".into(), rev: 2 }]);
    }

    #[test]
    fn a_run_keeps_the_tokens_it_used_and_the_cost_it_was_reported() {
        let store = Store::open(std::path::Path::new(":memory:")).unwrap();
        let routines = Routines::default();
        routines
            .change(&store, |s| {
                s.runs.push(finished("out", 1_000, 0));
                Ok(())
            })
            .unwrap();
        let id = routines.state.locked().runs[0].id.clone();
        assert_eq!(routines.find_run("bot", &id).unwrap().tokens, Some(0));
        routines.add_tokens(&store, &id, 40).unwrap();
        routines.add_tokens(&store, &id, 60).unwrap();
        routines.add_tokens(&store, &id, 0).unwrap();
        assert_eq!(routines.find_run("bot", &id).unwrap().tokens, Some(100));
        // A cost the agent didn't report as a real amount is ignored.
        routines.set_cost(&store, &id, f64::NAN, "USD").unwrap();
        routines.set_cost(&store, &id, -0.5, "USD").unwrap();
        routines.set_cost(&store, &id, 0.5, "").unwrap();
        routines.set_cost(&store, &id, 0.5, "usdollars").unwrap();
        assert!(routines.find_run("bot", &id).unwrap().cost.is_none(), "an amount that isn't a real cost is ignored");
        routines.set_cost(&store, &id, 0.0123, "EUR").unwrap();
        let kept = routines.find_run("bot", &id).unwrap();
        assert_eq!(kept.cost_currency.as_deref(), Some("EUR"));
        assert!(kept.cost.is_some_and(|amount| (amount - 0.0123).abs() < 1e-9), "the run keeps its reported cost");
        assert!(describe(&kept).contains("Cost: 0.0123 EUR"));
    }

    #[tokio::test]
    async fn a_restored_output_reaches_the_chat_and_is_sent_to_the_outputs() {
        let (hub, dir) = hub("restore");
        let id = keep(&hub, finished("the old report", 1_000, 10));
        hub.routines
            .change(&hub.store, |s| {
                s.routines[0].outputs = vec![Output {
                    kind: "discordReact".into(),
                    target: "\u{1f44d}".into(),
                    account: None,
                    value: None,
                }];
                Ok(())
            })
            .unwrap();
        hub.routines.restore_output(&hub, "bot", &id).unwrap();
        let entries = hub.store.history("bot", i64::MAX, 10).unwrap();
        assert_eq!(entries.len(), 1, "one notice in the chat");
        assert_eq!(entries[0].kind, EntryKind::Notice.as_str());
        let data = &entries[0].data;
        let text = data["text"].as_str().unwrap();
        assert!(text.starts_with("Restored output of Check from the run of "), "{text}");
        assert!(text.contains("the old report"), "{text}");
        assert_eq!((data["routineId"].as_str(), data["runId"].as_str()), (Some("routine"), Some(id.as_str())));
        assert_eq!(data["source"], "scheduled_task");
        assert!(data["restoredAt"].as_i64().is_some());
        // The re-send is fire-and-forget: let its task start (no Discord is set up here, so it
        // fails on its own and retries later without failing the restore).
        tokio::task::yield_now().await;
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_restored_output_of_a_threaded_run_stays_in_its_thread() {
        let (hub, dir) = hub("thread");
        let mut run = finished("threaded reply", 1_000, 10);
        run.thread_root = Some("root-1".into());
        let id = keep(&hub, run);
        hub.routines.restore_output(&hub, "bot", &id).unwrap();
        assert!(hub.store.history("bot", i64::MAX, 10).unwrap().is_empty(), "not in the main chat");
        let thread = hub.store.thread("bot", "root-1", 10).unwrap();
        assert_eq!(thread.len(), 1);
        assert!(thread[0].data["text"].as_str().unwrap().contains("threaded reply"));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn the_comparison_exports_its_runs_as_csv_and_json() {
        let (hub, dir) = hub("export");
        let mut run = finished("=cmd(\"x\")", 1_000, 120);
        run.cost = Some(0.0123);
        run.cost_currency = Some("EUR".into());
        let id = keep(&hub, run);
        let csv = hub.routines.comparison_csv("bot");
        assert!(csv.starts_with(
            "runId,routineId,status,startedAt,finishedAt,durationMs,tokens,cost,currency,artifacts,outputChars\r\n"
        ));
        assert!(csv.contains(&format!("\"{id}\"")), "{csv}");
        // Numbers stay bare so a spreadsheet reads them as numbers; text is quoted.
        assert!(csv.contains("\"Succeeded\""), "{csv}");
        assert!(csv.contains(",0.012300,\"EUR\""), "the cost is a number, not a formatted string: {csv}");
        assert!(csv.contains(",1000,2000,1000,120,"), "the times, duration and tokens are numbers: {csv}");
        let json = hub.routines.comparison_json("bot");
        let rows = json["runs"].as_array().unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["id"], id.as_str());
        assert_eq!(rows[0]["tokens"], 120);
        assert_eq!(hub.routines.comparison_csv("other").lines().count(), 1, "another bot's page is empty");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn an_export_cell_neutralizes_a_formula_and_quotes_its_quotes() {
        assert_eq!(cell("plain"), "\"plain\"");
        assert_eq!(cell("say \"hi\""), "\"say \"\"hi\"\"\"");
        assert_eq!(cell("=1+1"), "\"'=1+1\"");
    }

    #[test]
    fn a_run_without_a_kept_output_or_another_bots_run_cannot_be_restored() {
        let (hub, dir) = hub("empty");
        let mut run = finished("", 1_000, 10);
        run.output = None;
        let id = keep(&hub, run);
        let message = hub.routines.restore_output(&hub, "bot", &id).unwrap_err().to_string();
        assert!(message.contains("kept no output"), "{message}");
        assert!(hub.routines.restore_output(&hub, "bot", "missing").is_err());
        let kept = keep(&hub, finished("mine", 1_000, 10));
        assert!(hub.routines.restore_output(&hub, "other", &kept).is_err(), "only the run's own bot can restore it");
        assert!(hub.store.history("bot", i64::MAX, 10).unwrap().is_empty());
        let _ = std::fs::remove_dir_all(dir);
    }
}
