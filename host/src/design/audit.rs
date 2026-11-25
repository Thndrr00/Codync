//! `artifactAudit` and `artifactMetrics`: how accessible one artifact is and what it costs, measured
//! where it renders.
//!
//! The host doesn't run axe-core: the desktop app vendors it and injects it into the artifact's own
//! frame (`apps/desktop/src/main/artifacts-audit.ts`), then reports the violations here.
//! `artifactAudit` merges them with the publish lint (`design::lint`) into one list and says which
//! answered (`source`); a client that can't run axe still gets the lint, and the answer says so.
//!
//! `artifactMetrics` keeps the numbers the viewer measured (transferred bytes, DOM nodes, images and
//! their bytes, fonts, largest contentful paint) beside the artifact in kv
//! `design.metrics.<bot>.<artifact>`, with the run before it, so the next one shows what moved.

use super::{artifact_id, bot_id, bot_row, published, read_html};
use crate::design::{custom, lint};
use crate::hub::Hub;
use crate::store::BotRow;
use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::sync::Arc;

/// Methods this module answers (see `api::dispatch`).
pub const METHODS: &[&str] = &["artifactAudit", "artifactMetrics"];

/// The most violations a report merges; axe stops long before this, and so does the lint.
const MAX_VIOLATIONS: usize = 40;
/// The longest text kept from one violation, in characters.
const MAX_TEXT: usize = 300;
/// The metrics key: one record per artifact.
const METRICS_PREFIX: &str = "design.metrics.";
/// Ceilings that turn a broken measurement into the biggest plausible number, never a wild one.
const MAX_BYTES: u64 = 10_000_000_000;
const MAX_COUNT: u64 = 10_000_000;
const MAX_LCP_MS: f64 = 600_000.0;

/// `artifactAudit {botId, artifactId, violations?}` and `artifactMetrics {botId, artifactId, metrics?}`.
pub fn call(hub: &Arc<Hub>, method: &str, b: &Value) -> Result<Value> {
    match method {
        "artifactAudit" => audit(hub, b),
        "artifactMetrics" => metrics(hub, b),
        other => bail!("unknown design audit method {other}"),
    }
}

/// The lint's findings for this bot's artifact, with the design system's palette and font advice
/// when the bot follows one. `branded` says whether it does.
pub(super) fn lint_issues(hub: &Hub, row: &BotRow, html: &str) -> (Vec<lint::Issue>, bool) {
    let mut issues = lint::check(html);
    let mut branded = false;
    if let Some(id) = crate::design::effective_system(&hub.store, &row.config) {
        if let Some(system) = crate::design::get(&id) {
            issues.extend(lint::check_brand(html, system));
            branded = true;
        } else if let (Some(imported), Some(base)) = (custom::get(&hub.store, &id), crate::design::SYSTEMS.first()) {
            issues.extend(lint::brand_issues(html, &lint::Brand::of_imported(base, &imported.name, &imported.swatch)));
            branded = true;
        }
    }
    issues.truncate(lint::MAX_ISSUES);
    (issues, branded)
}

/// One finding a client draws: the lint's, or a violation axe-core found in the rendered page.
#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AuditIssue {
    pub level: lint::Level,
    pub rule: String,
    pub message: String,
    /// The CSS selector of the element the finding is about; `None` for the lint's page-wide advice.
    pub selector: Option<String>,
    /// `axe` when the page was audited, `lint` when the host's own check answered.
    pub source: &'static str,
}

impl AuditIssue {
    fn of_lint(issue: lint::Issue) -> Self {
        Self { level: issue.level, rule: issue.rule.to_owned(), message: issue.message, selector: None, source: "lint" }
    }

    /// One axe-core violation: its first offending element names the selector, and the help line is
    /// the message. Anything unreadable is left out rather than guessed at.
    fn of_axe(violation: &Value) -> Option<Self> {
        let rule = text(&violation["id"], MAX_TEXT)?;
        let level = match violation["impact"].as_str() {
            Some("critical" | "serious") => lint::Level::Error,
            _ => lint::Level::Warning,
        };
        let message = text(&violation["help"], MAX_TEXT).unwrap_or_else(|| rule.clone());
        let selector = violation["nodes"].as_array().and_then(|nodes| nodes.first()).and_then(selector);
        Some(Self { level, rule, message, selector, source: "axe" })
    }
}

/// `artifactAudit {botId, artifactId, violations?}`: the reported axe-core violations (from the
/// desktop's frame) merged with the lint, most severe part first, and `source` naming what answered.
fn audit(hub: &Arc<Hub>, b: &Value) -> Result<Value> {
    let bot = bot_id(b)?;
    let id = artifact_id(b)?;
    let row = bot_row(hub, bot)?;
    let artifact = published(hub, bot, id)?;
    let html = read_html(&artifact)?;
    let (linted, _) = lint_issues(hub, &row, &html);
    let reported = b.get("violations").and_then(Value::as_array);
    let mut issues = match reported {
        Some(violations) => axe_issues(violations),
        None => Vec::new(),
    };
    let source = if reported.is_some() { "axe" } else { "lint" };
    issues.extend(linted.into_iter().map(AuditIssue::of_lint));
    issues.truncate(lint::MAX_ISSUES);
    Ok(json!({"issues": issues, "source": source, "artifactId": artifact.id}))
}

/// The violations a client reported, capped and normalized into issues.
fn axe_issues(violations: &[Value]) -> Vec<AuditIssue> {
    violations.iter().take(MAX_VIOLATIONS).filter_map(AuditIssue::of_axe).collect()
}

/// The first selector axe names for a node: its `target` array joined, since axe walks up from it.
fn selector(node: &Value) -> Option<String> {
    let target = &node["target"];
    let selector = match target {
        Value::Array(parts) => parts.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(" "),
        Value::String(text) => text.clone(),
        _ => String::new(),
    };
    let selector = selector.trim();
    (!selector.is_empty()).then(|| selector.chars().take(MAX_TEXT).collect())
}

/// A trimmed, non-empty string of at most `max` characters.
fn text(value: &Value, max: usize) -> Option<String> {
    let text = value.as_str()?.trim();
    (!text.is_empty()).then(|| text.chars().take(max).collect())
}

/// One measurement of a rendered artifact, as the viewer reports it.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Metrics {
    /// The document and everything it loaded, in bytes.
    pub bytes: u64,
    /// The DOM element count.
    pub nodes: u64,
    pub images: u64,
    /// The bytes the page's images took.
    pub image_bytes: u64,
    /// Font faces the page has: its stylesheet's plus the ones it loaded.
    pub fonts: u64,
    /// Largest contentful paint, in milliseconds; 0 when the page reported none.
    pub lcp: f64,
}

/// One run and when it was reported.
#[derive(Clone, Debug, Deserialize, Serialize)]
struct Run {
    metrics: Metrics,
    at: i64,
}

/// What kv keeps per artifact: the last run and the one before it, which the deltas are measured from.
#[derive(Debug, Deserialize, Serialize)]
struct Stored {
    last: Run,
    #[serde(default)]
    previous: Option<Run>,
}

/// `artifactMetrics {botId, artifactId, metrics?}`: stores a run and answers it with the deltas from
/// the run before; with no metrics it answers the last run and its deltas as they were stored.
fn metrics(hub: &Arc<Hub>, b: &Value) -> Result<Value> {
    let bot = bot_id(b)?;
    let id = artifact_id(b)?;
    bot_row(hub, bot)?;
    let artifact = published(hub, bot, id)?;
    let key = format!("{METRICS_PREFIX}{bot}.{}", artifact.id);
    let stored: Option<Stored> = hub.store.kv_get(&key).and_then(|text| serde_json::from_str(&text).ok());
    let Some(reported) = b.get("metrics").filter(|value| value.is_object()) else {
        let Some(stored) = stored else {
            return Ok(json!({
                "artifactId": artifact.id,
                "metrics": Value::Null,
                "at": Value::Null,
                "previous": Value::Null,
                "deltas": Value::Null,
            }));
        };
        return Ok(report(&stored.last, stored.previous.as_ref(), &artifact.id));
    };
    let last = Run { metrics: measured(reported), at: crate::store::now_ms() };
    let previous = stored.map(|stored| stored.last);
    let record = Stored { last: last.clone(), previous: previous.clone() };
    hub.store.kv_set(&key, &serde_json::to_string(&record).context("saving the artifact's metrics")?)?;
    Ok(report(&last, previous.as_ref(), &artifact.id))
}

/// The answer a measurement gets: the run, what came before it and how each number moved.
fn report(last: &Run, previous: Option<&Run>, artifact: &str) -> Value {
    let deltas = previous.map(|previous| {
        let before = previous.metrics;
        json!({
            "bytes": delta(last.metrics.bytes, before.bytes),
            "nodes": delta(last.metrics.nodes, before.nodes),
            "images": delta(last.metrics.images, before.images),
            "imageBytes": delta(last.metrics.image_bytes, before.image_bytes),
            "fonts": delta(last.metrics.fonts, before.fonts),
            "lcp": round1(last.metrics.lcp - before.lcp),
        })
    });
    json!({
        "artifactId": artifact,
        "metrics": last.metrics,
        "at": last.at,
        "previous": previous.map(|run| json!({"metrics": run.metrics, "at": run.at})),
        "deltas": deltas,
    })
}

/// The reported numbers, each kept inside what a page can plausibly be; a missing one is 0.
fn measured(value: &Value) -> Metrics {
    Metrics {
        bytes: count(&value["bytes"], MAX_BYTES),
        nodes: count(&value["nodes"], MAX_COUNT),
        images: count(&value["images"], MAX_COUNT),
        image_bytes: count(&value["imageBytes"], MAX_BYTES),
        fonts: count(&value["fonts"], MAX_COUNT),
        lcp: round1(value["lcp"].as_f64().filter(|lcp| lcp.is_finite() && *lcp > 0.0).unwrap_or(0.0).min(MAX_LCP_MS)),
    }
}

/// A whole, non-negative number of at most `max`; anything else is 0.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_precision_loss)] // bounded by `max`
fn count(value: &Value, max: u64) -> u64 {
    let Some(number) = value.as_f64().filter(|number| number.is_finite() && *number > 0.0) else {
        return 0;
    };
    number.min(max as f64).round() as u64
}

/// `now - before`, which may be negative: the number shrank.
fn delta(now: u64, before: u64) -> i64 {
    i64::try_from(now).unwrap_or(i64::MAX) - i64::try_from(before).unwrap_or(i64::MAX)
}

/// One decimal, so a millisecond delta doesn't read like a float's whole tail.
fn round1(value: f64) -> f64 {
    (value * 10.0).round() / 10.0
}
