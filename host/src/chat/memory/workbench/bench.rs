//! The memory benchmark: the fixed conversation of `bench_fixture` loaded into a throwaway in-memory memory store
//! (the real `codync_mem` schema, writes and search), each question answered by a retrieval strategy, and scored
//! for recall, precision, tokens read per question and latency. Runs are kept per bot, so a table shows the
//! history and the strategies side by side; the bot's own opening size is recorded with each run.

use super::bench_fixture::{MEMORY, NOTES, QUESTIONS, STOP_WORDS};
use super::{action, choice, field, item};
use crate::chat::memory::dates::ymd;
use crate::hub::Hub;
use crate::store::{BotConfig, now_ms};
use anyhow::{Context, Result, bail};
use codync_mem::files::{self as mf, Author, Cause, Change, MAIN};
use codync_mem::tokens;
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::time::Instant;

pub(super) const ACTIONS: &[&str] = &["benchRun"];
const HISTORY_MAX: usize = 30;
const LAYER: &str = "bench";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Strategy {
    /// Lines holding a question's words (`search_memory`).
    Lines,
    /// Notes whose description holds a question's words (what the notes index tells the bot).
    Descriptions,
    /// Both.
    Combined,
}

impl Strategy {
    pub const ALL: [Self; 3] = [Self::Lines, Self::Descriptions, Self::Combined];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Lines => "Line search",
            Self::Descriptions => "Note descriptions",
            Self::Combined => "Both",
        }
    }

    fn id(self) -> String {
        serde_json::to_value(self).ok().and_then(|v| v.as_str().map(str::to_owned)).unwrap_or_default()
    }

    fn parse(text: &str) -> Option<Self> {
        serde_json::from_value(Value::String(text.to_owned())).ok()
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Run {
    pub at: i64,
    pub strategy: Strategy,
    /// Share of the answering notes found, averaged over the questions.
    pub recall: f64,
    /// Share of the notes found that answer, averaged over the questions.
    pub precision: f64,
    /// Estimated tokens read per question: `MEMORY.md` and the notes found.
    pub tokens: usize,
    /// The bot's own opening at the time, in estimated tokens.
    pub opening_tokens: usize,
    /// Retrieval time per question, microseconds.
    pub latency_us: u64,
    /// The questions whose answering notes weren't all found.
    pub misses: Vec<String>,
}

fn ratio(part: usize, whole: usize) -> f64 {
    let as_f64 = |n: usize| f64::from(u32::try_from(n).unwrap_or(u32::MAX));
    if whole == 0 { 0.0 } else { as_f64(part) / as_f64(whole) }
}

/// The words of a question worth searching for.
pub(super) fn terms(question: &str) -> Vec<String> {
    question
        .split(|c: char| !c.is_alphanumeric())
        .map(str::to_lowercase)
        .filter(|w| w.len() >= 3 && !STOP_WORDS.contains(&w.as_str()))
        .collect()
}

/// The fixed memory, in a database of its own.
pub(super) fn fixture() -> Result<Connection> {
    let conn = Connection::open_in_memory()?;
    codync_mem::schema::migrate(&conn)?;
    let notes = NOTES.iter().map(|(name, about, body)| (*name, format!("---\ndescription: {about}\n---\n{body}")));
    for (name, content) in std::iter::once((MAIN, MEMORY.to_owned())).chain(notes) {
        let change = Change {
            bot: Some(LAYER),
            name,
            content: Some(content.as_str()),
            author: Author::User,
            author_bot: None,
            cause: Cause::Edit,
            message: None,
            mtime: 0,
            size: u64::try_from(content.len()).unwrap_or(u64::MAX),
        };
        mf::record(&conn, &change, 0, 1)?;
    }
    Ok(conn)
}

/// The notes a strategy reads for a question.
pub(super) fn retrieve(conn: &Connection, strategy: Strategy, words: &[String]) -> Result<BTreeSet<String>> {
    let mut found = BTreeSet::new();
    if matches!(strategy, Strategy::Lines | Strategy::Combined) {
        for word in words {
            found.extend(mf::search(conn, LAYER, false, word, 200)?.into_iter().map(|hit| hit.name));
        }
    }
    if matches!(strategy, Strategy::Descriptions | Strategy::Combined) {
        for file in mf::layer(conn, Some(LAYER))? {
            let about = file.description.unwrap_or_default().to_lowercase();
            if words.iter().any(|w| about.contains(w.as_str())) {
                found.insert(file.name);
            }
        }
    }
    found.remove(MAIN);
    Ok(found)
}

pub(super) fn run(strategy: Strategy, opening_tokens: usize) -> Result<Run> {
    let conn = fixture()?;
    let sizes: Vec<(String, usize)> = mf::layer(&conn, Some(LAYER))?.into_iter().map(|f| (f.name, f.tokens)).collect();
    let (mut recall, mut precision, mut read, mut micros) = (0.0, 0.0, 0, 0u128);
    let mut misses = Vec::new();
    for (question, answers) in QUESTIONS {
        let started = Instant::now();
        let found = retrieve(&conn, strategy, &terms(question))?;
        micros += started.elapsed().as_micros();
        let hits = answers.iter().filter(|a| found.contains(**a)).count();
        recall += ratio(hits, answers.len());
        precision += ratio(hits, found.len());
        let found_tokens: usize = sizes.iter().filter(|entry| found.contains(&entry.0)).map(|entry| entry.1).sum();
        read += tokens::estimate(MEMORY) + found_tokens;
        if hits < answers.len() {
            misses.push(question.to_owned());
        }
    }
    let n = QUESTIONS.len();
    let per_question = u128::try_from(n).unwrap_or(1);
    Ok(Run {
        at: now_ms(),
        strategy,
        recall: recall / ratio(n, 1),
        precision: precision / ratio(n, 1),
        tokens: read / n,
        opening_tokens,
        latency_us: u64::try_from(micros / per_question).unwrap_or(u64::MAX),
        misses,
    })
}

fn key(cfg: &BotConfig) -> String {
    format!("memory.bench.{}", cfg.id)
}

fn history(hub: &Hub, cfg: &BotConfig) -> Result<Vec<Run>> {
    Ok(match hub.store.kv_read(&key(cfg))? {
        Some(text) => serde_json::from_str(&text).context("The benchmark history is unreadable.")?,
        None => Vec::new(),
    })
}

fn row(run: &Run) -> String {
    format!(
        "{:<18} recall {:>3.0}%  precision {:>3.0}%  {:>4} tok/question  {:>5} µs  opening {} tok",
        run.strategy.label(),
        run.recall * 100.0,
        run.precision * 100.0,
        run.tokens,
        run.latency_us,
        run.opening_tokens
    )
}

pub(super) fn section(hub: &Hub, cfg: &BotConfig) -> Value {
    let mut items = Vec::new();
    match history(hub, cfg) {
        Err(error) => items.push(item("error", "History unreadable", &format!("{error:#}"), "", vec![], vec![])),
        Ok(runs) if runs.is_empty() => {}
        Ok(runs) => {
            let mut compare = String::from("Latest run of each strategy:\n");
            for strategy in Strategy::ALL {
                if let Some(run) = runs.iter().find(|r| r.strategy == strategy) {
                    let _ = writeln!(compare, "{}", row(run));
                    if !run.misses.is_empty() {
                        let _ = writeln!(compare, "  missed: {}", run.misses.join(" · "));
                    }
                }
            }
            let latest = runs
                .first()
                .map(|r| {
                    format!(
                        "{} · recall {:.0}% · precision {:.0}% · {} tok · {} µs",
                        ymd(r.at),
                        r.recall * 100.0,
                        r.precision * 100.0,
                        r.tokens,
                        r.latency_us
                    )
                })
                .unwrap_or_default();
            items.push(item("compare", "Strategies compared", &latest, &compare, vec![], vec![]));
            let table: Vec<String> = runs.iter().map(|r| format!("{}  {}", ymd(r.at), row(r))).collect();
            items.push(item("history", "History", &format!("{} runs", runs.len()), &table.join("\n"), vec![], vec![]));
        }
    }
    let questions: Vec<String> = QUESTIONS.iter().map(|(q, a)| format!("- {q} → {}", a.join(", "))).collect();
    items.push(item(
        "fixture",
        "What is tested",
        &format!("{} notes · {} questions", NOTES.len(), QUESTIONS.len()),
        &format!(
            "A fixed, synthetic memory (MEMORY.md and {} notes); your own memory isn't read or changed.\n\n{}",
            NOTES.len(),
            questions.join("\n")
        ),
        vec![],
        vec![],
    ));
    let mut options = vec![choice("all", "Every strategy")];
    options.extend(Strategy::ALL.iter().map(|s| choice(&(*s).id(), (*s).label())));
    super::section(
        "bench",
        "Benchmark",
        "Recall, precision, tokens and latency of memory retrieval on a fixed conversation, per strategy, kept as a history for this bot.",
        items,
        vec![action(
            "benchRun",
            "Run benchmark",
            serde_json::json!({}),
            vec![field("strategy", "Strategy", "all", false, options)],
            "",
        )],
    )
}

pub(super) fn act(hub: &Hub, cfg: &BotConfig, name: &str, args: &Value) -> Result<()> {
    if name != "benchRun" {
        bail!("Unknown benchmark action.");
    }
    let wanted = args["strategy"].as_str().unwrap_or("all");
    let strategies: Vec<Strategy> = if wanted == "all" {
        Strategy::ALL.to_vec()
    } else {
        vec![Strategy::parse(wanted).context("Choose a strategy.")?]
    };
    let opening = tokens::estimate(&crate::chat::context::render(&hub.store, cfg));
    let mut runs = history(hub, cfg).unwrap_or_else(|error| {
        tracing::warn!(bot = %cfg.id, error = format!("{error:#}"), "benchmark history reset");
        Vec::new()
    });
    for strategy in strategies {
        runs.insert(0, run(strategy, opening)?);
    }
    runs.truncate(HISTORY_MAX);
    hub.store.kv_set(&key(cfg), &serde_json::to_string(&runs)?)
}
