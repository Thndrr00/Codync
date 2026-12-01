//! What one turn's agent reported it used: tokens and, when the adapter knows it, the cost.
//!
//! The numbers come from the agent's own `session/prompt` answer (`usage`), never estimated by the
//! host. A turn keeps what it was told on its final reply (`EntryData.usage`), so the trace, the
//! turn map and the phone apps show the same line. Nothing is scaled or converted: `costUsd` is the
//! agent's figure when it sends one.

use serde_json::{Map, Value, json};

/// The token counts the protocol names, in the order a reading lists them.
const TOKENS: [&str; 4] = ["inputTokens", "outputTokens", "cachedWriteTokens", "cachedReadTokens"];
/// Where adapters put a cost. Only a reported number is kept; a missing one stays missing.
const COSTS: [&str; 4] = ["costUsd", "totalCostUsd", "cost", "total_cost_usd"];

/// One turn's reported use, or `None` when the agent reported no numbers at all.
///
/// The answer keeps every count the agent sent (so a client can show cache reads separately) and
/// sums them in `totalTokens` unless the agent reported its own total. A zero-only report is not a
/// report: the field stays off the entry instead of claiming the turn was free.
pub fn reported(usage: &Value) -> Option<Value> {
    if !usage.is_object() {
        return None;
    }
    let mut fields = Map::new();
    let mut any = false;
    let mut sum = 0_u64;
    for key in TOKENS {
        let count = usage[key].as_u64().unwrap_or(0);
        any |= count > 0;
        sum = sum.saturating_add(count);
        fields.insert(key.into(), count.into());
    }
    let total = usage["totalTokens"].as_u64().filter(|total| *total > 0).unwrap_or(sum);
    if total > 0 {
        any = true;
    }
    if let Some(cost) = COSTS.iter().find_map(|key| number(&usage[*key])) {
        fields.insert("costUsd".into(), json!(cost));
        any = true;
    }
    if !any {
        return None;
    }
    fields.insert("totalTokens".into(), total.into());
    Some(Value::Object(fields))
}

/// A positive money amount, as a number or a numeric string. Zero and negative values are not a
/// report (an adapter that always sends `0` while its plan is included says nothing useful).
fn number(value: &Value) -> Option<f64> {
    let amount = value.as_f64().or_else(|| value.as_str().and_then(|text| text.trim().parse().ok()))?;
    (amount.is_finite() && amount > 0.0).then_some(amount)
}

/// The line a client shows under a turn: "12,340 tokens · $0.03". `None` when the turn reported
/// nothing; a token count always shows, a cost only when the agent sent one.
pub fn line(usage: &Value) -> Option<String> {
    let tokens = usage["totalTokens"].as_u64().filter(|tokens| *tokens > 0);
    let cost = usage["costUsd"].as_f64();
    if tokens.is_none() && cost.is_none() {
        return None;
    }
    let mut parts = Vec::new();
    if let Some(tokens) = tokens {
        parts.push(format!("{tokens} tokens"));
    }
    if let Some(cost) = cost {
        parts.push(format!("${cost:.2}"));
    }
    Some(parts.join(" · "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_reported_numbers_are_kept_and_the_total_adds_them_up() {
        let reported = reported(&json!({"inputTokens": 1_200, "outputTokens": 340, "cachedReadTokens": 90_000}))
            .expect("a report");
        assert_eq!(reported["inputTokens"], 1_200);
        assert_eq!(reported["outputTokens"], 340);
        assert_eq!(reported["cachedReadTokens"], 90_000);
        assert_eq!(reported["totalTokens"], 91_540);
        assert!(reported.get("costUsd").is_none(), "no cost was reported");
    }

    #[test]
    fn a_reported_total_and_cost_win_over_the_sum() {
        let reported = reported(&json!({"inputTokens": 10, "outputTokens": 5, "totalTokens": 40, "costUsd": 0.031}))
            .expect("a report");
        assert_eq!(reported["totalTokens"], 40);
        assert_eq!(reported["costUsd"], 0.031);
        assert_eq!(line(&reported).as_deref(), Some("40 tokens · $0.03"));
        let total_only = reported(&json!({"totalTokens": 12})).expect("a total is a report");
        assert_eq!(line(&total_only).as_deref(), Some("12 tokens"));
    }

    #[test]
    fn an_empty_or_zero_report_is_not_a_report() {
        assert!(reported(&json!({})).is_none());
        assert!(reported(&json!({"inputTokens": 0, "outputTokens": 0})).is_none());
        assert!(reported(&json!({"costUsd": 0})).is_none(), "a zero cost says nothing");
        assert!(reported(&json!("usage")).is_none());
        assert!(reported(&json!({"costUsd": "not money"})).is_none());
    }

    #[test]
    fn a_cost_string_from_an_adapter_is_read() {
        let reported = reported(&json!({"outputTokens": 2, "totalCostUsd": "0.42"})).expect("a report");
        assert_eq!(reported["costUsd"], 0.42);
        assert_eq!(line(&reported).as_deref(), Some("2 tokens · $0.42"));
    }
}
