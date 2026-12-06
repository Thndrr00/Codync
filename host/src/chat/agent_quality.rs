//! An agent's week is compared with its own usual, not with a global average (agentes.chat, HASH 7fc315a4bf).
//!
//! Four prior seven-day weeks form the baseline; at least two must be measurable, or there is no
//! opinion yet. For each measure we test a per-measure minimum, a gap and an "enough evidence" rule,
//! then report exactly ONE flag: the measure whose value stands out most from its own usual. A week
//! without a flag means the agent worked as usual. The host measures, stores one row per agent/week,
//! and a client only renders what the host answered.

#![allow(clippy::cast_precision_loss)] // week counts and nano-costs exceed f64's exact-integer range

use serde_json::{Value, json};

pub const USUAL_WEEKS: usize = 4;
pub const USUAL_MIN_WEEKS: usize = 2;
pub const DAY_MS: i64 = 86_400_000;
pub const WEEK_MS: i64 = 7 * DAY_MS;

/// The numbers a single week contributes, in the units the original engine uses.
#[derive(Clone, Copy, Default)]
pub struct Numbers {
    pub runs: u64,
    pub failed: u64,
    pub reply_seconds: Option<f64>,
    pub approvals_asked: u64,
    pub approvals_refused: u64,
    pub setbacks: u64,
    pub redo_asks: u64,
    pub cost_nano_usd: u64,
    pub tasks_closed: u64,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Fix {
    Instructions,
    Settings,
}

impl Fix {
    fn as_str(self) -> &'static str {
        match self {
            Fix::Instructions => "instructions",
            Fix::Settings => "settings",
        }
    }
}

/// The Monday 00:00 UTC at or before `now`.
pub fn week_of(now: i64) -> i64 {
    let day = now.div_euclid(DAY_MS);
    (day - (day + 3).rem_euclid(7)) * DAY_MS
}

fn measure(name: &str, n: &Numbers) -> Option<f64> {
    match name {
        "redo" | "setbacks" if n.runs == 0 && n.failed == 0 => None,
        "redo" => Some(n.redo_asks as f64),
        "setbacks" => Some(n.setbacks as f64),
        "failed" if n.runs == 0 => None,
        "failed" => Some(100.0 * n.failed as f64 / (n.runs + n.failed) as f64),
        "refused" if n.approvals_asked == 0 => None,
        "refused" => Some(100.0 * n.approvals_refused as f64 / n.approvals_asked as f64),
        "slow" => n.reply_seconds,
        "cost" if n.tasks_closed == 0 => None,
        "cost" => Some(n.cost_nano_usd as f64 / n.tasks_closed as f64 / 1_000_000_000.0),
        _ => None,
    }
}

/// Mean of the measurable prior weeks; `None` until at least two of them have a value.
pub fn usual(name: &str, prior: &[Numbers]) -> Option<f64> {
    let prior = &prior[..prior.len().min(USUAL_WEEKS)];
    let values: Vec<f64> = prior.iter().filter_map(|n| measure(name, n)).collect();
    if values.len() < USUAL_MIN_WEEKS {
        return None;
    }
    Some(values.iter().sum::<f64>() / values.len() as f64)
}

struct Rule {
    name: &'static str,
    min: f64,
    gap: f64,
    fix: Fix,
    enough: fn(&Numbers) -> bool,
}

const RULES: [Rule; 6] = [
    Rule { name: "redo", min: 3.0, gap: 2.0, fix: Fix::Instructions, enough: |_| true },
    Rule { name: "setbacks", min: 3.0, gap: 2.0, fix: Fix::Instructions, enough: |_| true },
    Rule { name: "refused", min: 25.0, gap: 20.0, fix: Fix::Instructions, enough: |n| n.approvals_refused >= 2 },
    Rule { name: "failed", min: 20.0, gap: 15.0, fix: Fix::Settings, enough: |n| n.failed >= 3 },
    Rule { name: "slow", min: 120.0, gap: 120.0, fix: Fix::Settings, enough: |n| n.runs >= 5 },
    Rule { name: "cost", min: 0.5, gap: 0.25, fix: Fix::Settings, enough: |n| n.tasks_closed >= 2 },
];

/// The single standout measure of this week, if any.
pub fn flag(now: &Numbers, prior: &[Numbers]) -> Option<Value> {
    let mut best: Option<(f64, &Rule, f64)> = None;
    for rule in &RULES {
        let (Some(value), Some(usual)) = (measure(rule.name, now), usual(rule.name, prior)) else {
            continue;
        };
        if !(rule.enough)(now) || value < rule.min || value <= usual {
            continue;
        }
        if value < usual * 2.0 || value - usual < rule.gap {
            continue;
        }
        let score = value / usual.max(rule.gap / 2.0).max(1e-9);
        if best.as_ref().is_none_or(|(top, _, _)| score > *top) {
            best = Some((score, rule, usual));
        }
    }
    best.map(|(_, rule, usual)| {
        json!({
            "measure": rule.name,
            "now": measure(rule.name, now).unwrap_or(0.0).round(),
            "usual": usual.round(),
            "fix": rule.fix.as_str(),
        })
    })
}

fn numbers(v: &Value) -> Numbers {
    Numbers {
        runs: v["runs"].as_u64().unwrap_or(0),
        failed: v["failed"].as_u64().unwrap_or(0),
        reply_seconds: v["replySeconds"].as_f64(),
        approvals_asked: v["approvalsAsked"].as_u64().unwrap_or(0),
        approvals_refused: v["approvalsRefused"].as_u64().unwrap_or(0),
        setbacks: v["setbacks"].as_u64().unwrap_or(0),
        redo_asks: v["redoAsks"].as_u64().unwrap_or(0),
        cost_nano_usd: v["costNanoUsd"].as_u64().unwrap_or(0),
        tasks_closed: v["tasksClosed"].as_u64().unwrap_or(0),
    }
}

/// Host entry point: `weeks` is newest first, this week then up to four prior weeks.
pub fn from_weeks(weeks: &[Value]) -> Value {
    let mut rows = weeks.iter().map(numbers);
    let Some(now) = rows.next() else { return json!({"flag": Value::Null}) };
    let prior: Vec<Numbers> = rows.take(USUAL_WEEKS).collect();
    match flag(&now, &prior) {
        Some(f) => json!({"flag": f, "week": week_of(crate::store::now_ms())}),
        None => json!({"flag": Value::Null}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn n(redo: u64, seconds: Option<f64>) -> Numbers {
        Numbers { runs: 10, redo_asks: redo, reply_seconds: seconds, ..Numbers::default() }
    }

    #[test]
    fn a_week_gets_no_opinion_until_two_prior_weeks_are_measurable() {
        assert_eq!(usual("redo", &[n(1, None)]), None);
        assert_eq!(usual("redo", &[n(2, None), n(4, None)]), Some(3.0));
    }

    #[test]
    fn only_a_standout_against_the_agents_own_usual_is_flagged() {
        let prior = [n(1, Some(60.0)), n(1, Some(60.0))];
        assert!(flag(&n(1, Some(60.0)), &prior).is_none(), "as usual");
        let f = flag(&n(6, Some(60.0)), &prior).expect("redo tripled");
        assert_eq!(f["measure"], "redo");
        assert_eq!(f["fix"], "instructions");
    }

    #[test]
    fn one_flag_only_the_most_standing_measure_wins() {
        let prior = [Numbers { runs: 10, redo_asks: 1, reply_seconds: Some(60.0), ..Numbers::default() }; 2];
        let now = Numbers { runs: 10, redo_asks: 6, reply_seconds: Some(600.0), ..Numbers::default() };
        let f = flag(&now, &prior).expect("a flag");
        assert_eq!(f["measure"], "slow", "600/60 scores above 6/1");
        assert_eq!(f["fix"], "settings");
    }

    #[test]
    fn a_measure_needs_enough_evidence_and_at_least_double_the_usual() {
        let prior = [n(1, None), n(1, None)];
        assert!(flag(&n(2, None), &prior).is_none(), "twice 1 but below the minimum of 3");
        let few = Numbers { runs: 1, failed: 2, ..Numbers::default() };
        assert!(flag(&few, &[Numbers { runs: 10, failed: 1, ..Numbers::default() }; 2]).is_none());
    }

    #[test]
    fn monday_is_the_start_of_the_week() {
        let monday = 1_700_000_000i64;
        let aligned = week_of(monday);
        assert_eq!(aligned.rem_euclid(WEEK_MS), week_of(aligned + 6 * DAY_MS).rem_euclid(WEEK_MS));
    }
}
