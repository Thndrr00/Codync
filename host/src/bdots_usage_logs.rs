#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's `apps/desktop/src/main/core/services/usageLogs.ts`
//! (Apache 2.0, itself adapted from T3 Code, MIT): the price table, model ids as the table keys
//! them, a request's cost and cache savings, and the range's bucket starts. Only `botInsights` uses it.

use serde_json::{Value, json};

/// The day the prices were last checked.
pub const PRICES_AS_OF: &str = "2026-10-28";

/// xAI's cost unit: ticks per US dollar.
pub const GROK_TICKS_PER_USD: f64 = 10_000_000_000.0;

/// How far back a log is worth reading: the longest range plus a day.
pub const KEEP_DAYS: u64 = 31;

/// A day in milliseconds.
pub const DAY_MS: u64 = 86_400_000;

/// Claude Code's model for local placeholders.
pub const CLAUDE_SYNTHETIC: &str = "<synthetic>";

/// What Pi's usage with no model is called.
pub const PI_OTHER_MODEL: &str = "Tools and summaries";

/// The range the panel shows.
pub const RANGES: [&str; 3] = ["today", "7d", "30d"];

/// Whether a range is one the panel knows.
pub fn range_ok(range: &str) -> bool {
    RANGES.contains(&range)
}

/// Days back a range starts (today counts as 0).
pub fn range_days_back(range: &str) -> u64 {
    match range {
        "today" => 0,
        "7d" => 6,
        _ => 29,
    }
}

/// Days a range covers.
pub fn range_len(range: &str) -> u64 {
    range_days_back(range) + 1
}

/// Whether a range is bucketed by the hour.
pub fn is_hourly(range: &str) -> bool {
    range == "today"
}

/// Buckets a range has: 24 hours, or one per day.
pub fn bucket_count(range: &str) -> usize {
    if is_hourly(range) { 24 } else { range_len(range) as usize }
}

/// The bucket a moment falls in: the last start at or before it.
pub fn bucket_index(starts: &[u64], at: u64) -> Option<usize> {
    let mut found = None;
    for (index, start) in starts.iter().enumerate() {
        if *start > at {
            break;
        }
        found = Some(index);
    }
    found
}

/// A small integer count, or 0.
fn num(value: &Value) -> u64 {
    match value {
        Value::Number(number) => {
            number.as_f64().filter(|n| n.is_finite() && *n > 0.0).map(|n| n.floor() as u64).unwrap_or(0)
        }
        _ => 0,
    }
}

/// A request's tokens, as a log line reports them.
pub fn tokens_of(line: &Value) -> Value {
    let usage = &line["usage"];
    json!({
        "input": num(&usage["input_tokens"]),
        "output": num(&usage["output_tokens"]),
        "cacheRead": num(&usage["cache_read_input_tokens"]),
        "cacheWrite": num(&usage["cache_creation_input_tokens"]),
    })
}

/// The cache writes billed at the 1-hour price, never more than all of them.
pub fn cache_write_1h(usage: &Value) -> u64 {
    let write = num(&usage["cache_creation_input_tokens"]);
    write.min(num(&usage["cache_creation"]["ephemeral_1h_input_tokens"]))
}

/// Whether a record has any tokens worth counting.
pub fn has_tokens(input: u64, output: u64, cache_read: u64, cache_write: u64) -> bool {
    input + output + cache_read + cache_write > 0
}

/// A logged model id as the price table keys it: lower case, no provider prefix, no `[1m]` variant, no date suffix.
pub fn normalize_model(model: &str) -> String {
    let mut name = model.trim().to_lowercase();
    if let Some(slash) = name.rfind('/') {
        name = name[slash + 1..].to_owned();
    }
    if let Some(bracket) = name.find('[') {
        name.truncate(bracket);
    }
    // Bedrock's [region.]vendor.model[-v1[:0]]
    let vendors =
        ["anthropic", "openai", "xai", "google", "meta", "mistral", "moonshotai", "zai", "deepseek", "qwen", "amazon"];
    let regions = ["us", "eu", "au", "apac", "jp", "global"];
    let mut rest = name.as_str();
    if let Some((head, tail)) = rest.split_once('.') {
        if regions.contains(&head) {
            rest = tail;
        }
    }
    if let Some((head, tail)) = rest.split_once('.') {
        if vendors.contains(&head) {
            rest = tail;
        }
    }
    let mut out = rest.to_owned();
    for suffix in ["-v1", "-v2", "-v1:0", "-v2:0"] {
        if let Some(stripped) = out.strip_suffix(suffix) {
            out = stripped.to_owned();
            break;
        }
    }
    if out.len() >= 9 {
        let candidate = &out[out.len() - 9..];
        if candidate.starts_with('-') && candidate[1..].chars().all(|c| c.is_ascii_digit()) {
            out.truncate(out.len() - 9);
        }
    }
    out
}

/// USD per million tokens for a model.
pub fn price_of(model: &str) -> Option<(f64, f64, f64, f64)> {
    let model = normalize_model(model);
    let table: &[(&str, f64, f64, f64, f64)] = &[
        ("claude-fable-5-1", 10.0, 50.0, 0.25, 12.5),
        ("claude-fable-5", 10.0, 50.0, 1.0, 12.5),
        ("claude-mythos-5-1", 10.0, 50.0, 0.25, 12.5),
        ("claude-opus-5-5", 4.0, 20.0, 0.2, 5.0),
        ("claude-opus-5", 5.0, 25.0, 0.5, 6.25),
        ("claude-opus-4-8", 5.0, 25.0, 0.5, 6.25),
        ("claude-opus-4-5", 5.0, 25.0, 0.5, 6.25),
        ("claude-opus-4-1", 15.0, 75.0, 1.5, 18.75),
        ("claude-opus-4", 15.0, 75.0, 1.5, 18.75),
        ("claude-sonnet-5-5", 2.0, 10.0, 0.2, 2.5),
        ("claude-sonnet-4-6", 3.0, 15.0, 0.3, 3.75),
        ("claude-sonnet-4-5", 3.0, 15.0, 0.3, 3.75),
        ("claude-sonnet-4", 3.0, 15.0, 0.3, 3.75),
        ("claude-haiku-5-5", 0.1, 0.5, 0.01, 0.125),
        ("claude-haiku-4-5", 1.0, 5.0, 0.1, 1.25),
        ("gpt-6-astra", 10.0, 50.0, 1.0, 10.0),
        ("gpt-6.1-sol", 2.0, 10.0, 0.1, 2.0),
        ("gpt-6.1-terra", 1.0, 5.0, 0.05, 1.0),
        ("gpt-5.6-sol", 4.0, 20.0, 0.4, 4.0),
        ("gpt-5.5", 5.0, 30.0, 0.5, 5.0),
        ("gpt-5.4", 2.5, 15.0, 0.25, 2.5),
        ("gpt-5.4-mini", 0.75, 4.5, 0.075, 0.75),
        ("gpt-5.3-codex", 1.75, 14.0, 0.175, 1.75),
        ("gpt-5.1", 1.25, 10.0, 0.125, 1.25),
        ("gpt-5", 1.25, 10.0, 0.125, 1.25),
        ("gpt-5-mini", 0.25, 2.0, 0.025, 0.25),
        ("gpt-5-nano", 0.05, 0.4, 0.005, 0.05),
        ("gemini-3.1-pro-preview", 2.0, 12.0, 0.2, 2.0),
        ("gemini-3-flash-preview", 0.5, 3.0, 0.05, 0.5),
        ("gemini-2.5-pro", 1.25, 10.0, 0.125, 1.25),
        ("gemini-2.5-flash", 0.3, 2.5, 0.03, 0.3),
        ("grok-4.7", 2.0, 6.0, 0.5, 2.0),
        ("grok-4.6", 2.0, 6.0, 0.5, 2.0),
        ("grok-4.5", 2.0, 6.0, 0.3, 2.0),
        ("grok-4.3", 1.25, 2.5, 0.2, 1.25),
    ];
    table
        .iter()
        .find(|(name, _, _, _, _)| *name == model)
        .map(|(_, input, output, cache_read, cache_write)| (*input, *output, *cache_read, *cache_write))
}

/// A request's cost in USD: the agent's own figure, else the table's, else 0.
pub fn cost_of(
    model: &str,
    input: u64,
    output: u64,
    cache_read: u64,
    cache_write: u64,
    cache_write_1h: u64,
    own_cost: Option<f64>,
) -> f64 {
    if let Some(cost) = own_cost.filter(|cost| cost.is_finite() && *cost > 0.0) {
        return cost;
    }
    let Some((price_in, price_out, price_read, price_write)) = price_of(model) else {
        return 0.0;
    };
    let write_5m = cache_write.saturating_sub(cache_write_1h) as f64;
    let write_1h = cache_write_1h as f64;
    (input as f64 * price_in
        + output as f64 * price_out
        + cache_read as f64 * price_read
        + write_5m * price_write
        + write_1h * price_in * 2.0)
        / 1_000_000.0
}

/// What its cache reads saved against the full input price, USD.
pub fn cache_savings(model: &str, cache_read: u64) -> f64 {
    match price_of(model) {
        Some((price_in, _, price_read, _)) => (cache_read as f64 * (price_in - price_read).max(0.0)) / 1_000_000.0,
        None => 0.0,
    }
}

/// Whether a model has a price (or the record carries its own cost).
pub fn is_priced(model: &str, own_cost: Option<f64>) -> bool {
    own_cost.is_some_and(|cost| cost > 0.0) || price_of(model).is_some()
}

/// A model id as people read it: `Claude Opus 4-5` → `Claude Opus 4.5`, `gpt-5.2` → `GPT-5.2`.
pub fn model_name(model: &str) -> String {
    let name = normalize_model(model);
    let titled = |word: &str| {
        let mut chars = word.chars();
        match chars.next() {
            Some(first) => format!("{}{}", first.to_uppercase(), chars.as_str()),
            None => String::new(),
        }
    };
    if let Some(rest) = name.strip_prefix("claude-") {
        let parts: Vec<&str> = rest.split('-').collect();
        if parts.len() >= 2 {
            let family = titled(parts[0]);
            let version = parts[1..].join(".");
            return format!("Claude {family} {version}");
        }
    }
    if let Some(rest) = name.strip_prefix("gpt-") {
        let mut parts = rest.split('-');
        let version = parts.next().unwrap_or("");
        let rest: Vec<String> = parts.map(titled).filter(|word| !word.is_empty()).collect();
        if rest.is_empty() {
            return format!("GPT-{version}");
        }
        return format!("GPT-{version} {}", rest.join(" "));
    }
    for family in ["gemini", "grok"] {
        if let Some(rest) = name.strip_prefix(&format!("{family}-")) {
            let mut parts = rest.split('-');
            let version = parts.next().unwrap_or("");
            let rest: Vec<String> = parts.map(titled).filter(|word| !word.is_empty()).collect();
            let base = format!("{} {version}", titled(family));
            return if rest.is_empty() { base } else { format!("{base} {}", rest.join(" ")) };
        }
    }
    let bare = model.rsplit('/').next().unwrap_or(model);
    if bare == bare.to_lowercase() { name } else { bare.to_owned() }
}

/// Where a running folder sits against the bots' folder: inside it, and which bot's by name.
pub fn bot_place(cwd: Option<&str>, bots_root: Option<&str>, windows: bool) -> Value {
    let (Some(cwd), Some(root)) = (cwd, bots_root) else {
        return json!({"bot": false});
    };
    let norm = |path: &str| -> String {
        let mut out = if windows { path.replace('\\', "/").to_lowercase() } else { path.to_owned() };
        if out.len() > 1 && out.ends_with('/') {
            out.pop();
        }
        out
    };
    let root = norm(root);
    let dir = norm(cwd);
    if dir == root {
        return json!({"bot": true});
    }
    let prefix = format!("{root}/");
    let Some(rest) = dir.strip_prefix(&prefix) else {
        return json!({"bot": false});
    };
    match rest.split('/').next().filter(|name| !name.is_empty()) {
        Some(name) => json!({"bot": true, "dir": name}),
        None => json!({"bot": true}),
    }
}

/// Whether a cwd is inside the bots' folder.
pub fn in_bots_root(cwd: Option<&str>, bots_root: Option<&str>, windows: bool) -> bool {
    bot_place(cwd, bots_root, windows)["bot"].as_bool() == Some(true)
}

/// A Codex `last_token_usage` as counts, if it is coherent.
pub fn codex_counts(usage: &Value) -> Option<(u64, u64, u64, u64)> {
    let input = usage["input_tokens"].as_u64()?;
    let output = usage["output_tokens"].as_u64()?;
    let cached = usage["cached_input_tokens"].as_u64().unwrap_or(0);
    let write = usage["cache_write_input_tokens"].as_u64().unwrap_or(0);
    if cached + write > input {
        return None;
    }
    Some((input, output, cached, write))
}

/// A Grok cost's ticks as USD.
pub fn grok_usd(ticks: u64) -> f64 {
    ticks as f64 / GROK_TICKS_PER_USD
}

/// A Grok model's share of the turn's cost left, by tokens.
pub fn grok_share(left_ticks: u64, tokens: u64, unticked_tokens: u64) -> u64 {
    if unticked_tokens == 0 {
        return 0;
    }
    (left_ticks as u128 * tokens as u128 / unticked_tokens as u128) as u64
}

/// A summary row for a model in the panel.
pub fn model_row(model: &str, tokens: u64, cost_usd: f64) -> Value {
    json!({
        "model": normalize_model(model),
        "name": model_name(model),
        "tokens": tokens,
        "costUsd": (cost_usd * 100.0).round() / 100.0,
    })
}

/// Models ordered by cost, then tokens.
pub fn sort_by_cost(rows: &mut [Value]) {
    rows.sort_by(|a, b| {
        let cost_a = a["costUsd"].as_f64().unwrap_or(0.0);
        let cost_b = b["costUsd"].as_f64().unwrap_or(0.0);
        cost_b
            .partial_cmp(&cost_a)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| b["tokens"].as_u64().unwrap_or(0).cmp(&a["tokens"].as_u64().unwrap_or(0)))
    });
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(models: usize, tokens: u64, cost_usd: f64) -> Vec<(&'static str, String)> {
    vec![
        ("models", count_label(models)),
        ("tokens", crate::bdots_desk::compact_count(tokens)),
        ("cost", format!("${:.2}", cost_usd)),
        ("asof", PRICES_AS_OF.to_owned()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranges() {
        assert_eq!(PRICES_AS_OF, "2026-10-28");
        assert_eq!(KEEP_DAYS, 31);
        assert_eq!(RANGES.len(), 3);
        assert!(range_ok("7d"));
        assert!(!range_ok("1y"));
        assert_eq!(range_days_back("today"), 0);
        assert_eq!(range_days_back("7d"), 6);
        assert_eq!(range_days_back("30d"), 29);
        assert_eq!(range_len("30d"), 30);
        assert!(is_hourly("today"));
        assert!(!is_hourly("7d"));
        assert_eq!(bucket_count("today"), 24);
        assert_eq!(bucket_count("7d"), 7);
        assert_eq!(bucket_count("30d"), 30);
        let starts = [0, 100, 200];
        assert_eq!(bucket_index(&starts, 150), Some(1));
        assert_eq!(bucket_index(&starts, 0), Some(0));
        assert_eq!(bucket_index(&[100], 50), None);
    }

    #[test]
    fn counts() {
        let line = json!({"usage": {"input_tokens": 10.7, "output_tokens": 5, "cache_read_input_tokens": -3, "cache_creation_input_tokens": 4, "cache_creation": {"ephemeral_1h_input_tokens": 9}}});
        let tokens = tokens_of(&line);
        assert_eq!(tokens["input"], 10);
        assert_eq!(tokens["output"], 5);
        assert_eq!(tokens["cacheRead"], 0);
        assert_eq!(tokens["cacheWrite"], 4);
        assert_eq!(cache_write_1h(&line["usage"]), 4);
        assert!(has_tokens(1, 0, 0, 0));
        assert!(!has_tokens(0, 0, 0, 0));
        assert_eq!(
            codex_counts(
                &json!({"input_tokens": 100, "output_tokens": 5, "cached_input_tokens": 40, "cache_write_input_tokens": 10})
            ),
            Some((100, 5, 40, 10))
        );
        assert_eq!(codex_counts(&json!({"input_tokens": 10, "output_tokens": 5, "cached_input_tokens": 20})), None);
        assert_eq!(codex_counts(&json!({"output_tokens": 5})), None);
        assert_eq!(grok_usd(10_000_000_000), 1.0);
        assert_eq!(grok_share(100, 30, 100), 30);
        assert_eq!(grok_share(100, 30, 0), 0);
    }

    #[test]
    fn models_and_prices() {
        assert_eq!(normalize_model("Claude-Opus-4-5"), "claude-opus-4-5");
        assert_eq!(normalize_model("anthropic/claude-opus-4-5"), "claude-opus-4-5");
        assert_eq!(normalize_model("claude-opus-4-5[1m]"), "claude-opus-4-5");
        assert_eq!(normalize_model("us.anthropic.claude-sonnet-4-5-v1:0"), "claude-sonnet-4-5");
        assert_eq!(normalize_model("gpt-5.1-20260101"), "gpt-5.1");
        assert_eq!(price_of("claude-opus-4-5"), Some((5.0, 25.0, 0.5, 6.25)));
        assert!(price_of("unknown-model").is_none());
        assert_eq!(cost_of("unknown-model", 100, 100, 0, 0, 0, None), 0.0);
        let cost = cost_of("claude-opus-4-5", 1_000_000, 0, 0, 0, 0, None);
        assert!((cost - 5.0).abs() < 1e-9);
        assert!((cost_of("claude-opus-4-5", 0, 0, 0, 0, 0, Some(1.5)) - 1.5).abs() < 1e-9);
        let with_cache = cost_of("claude-opus-4-5", 0, 0, 1_000_000, 1_000_000, 500_000, None);
        let expected = 0.5 + 500_000.0 * 6.25 / 1e6 + 500_000.0 * 5.0 * 2.0 / 1e6;
        assert!((with_cache - expected).abs() < 1e-9);
        assert!((cache_savings("claude-opus-4-5", 1_000_000) - 4.5).abs() < 1e-9);
        assert_eq!(cache_savings("unknown", 1_000_000), 0.0);
        assert!(is_priced("gpt-5", None));
        assert!(is_priced("unknown", Some(2.0)));
        assert!(!is_priced("unknown", None));
    }

    #[test]
    fn names_and_places() {
        assert_eq!(model_name("claude-opus-4-5"), "Claude Opus 4.5");
        assert_eq!(model_name("gpt-5.2"), "GPT-5.2");
        assert_eq!(model_name("gpt-6.1-sol"), "GPT-6.1 Sol");
        assert_eq!(model_name("gemini-3.1-pro-preview"), "Gemini 3.1 Pro Preview");
        assert_eq!(model_name("grok-4.7"), "Grok 4.7");
        assert_eq!(model_name("unknown-model"), "unknown-model");
        assert_eq!(model_name("Tools and summaries"), "Tools and summaries");
        assert!(in_bots_root(Some("/bots/a"), Some("/bots"), false));
        assert!(!in_bots_root(Some("/other"), Some("/bots"), false));
        assert_eq!(bot_place(Some("/bots/mochi/x"), Some("/bots"), false)["dir"], "mochi");
        assert_eq!(bot_place(Some("/bots"), Some("/bots"), false)["bot"], true);
        assert!(bot_place(Some("C:\\Bots\\Mochi"), Some("c:\\bots"), true)["bot"].as_bool() == Some(true));
        assert_eq!(bot_place(Some("C:\\Bots\\Mochi\\x"), Some("c:\\bots"), true)["dir"], "mochi");
        assert_eq!(bot_place(None, Some("/bots"), false)["bot"], false);
    }

    #[test]
    fn rows() {
        let row = model_row("claude-opus-4-5", 1_500, 0.1234);
        assert_eq!(row["name"], "Claude Opus 4.5");
        assert_eq!(row["costUsd"], 0.12);
        let mut rows = vec![model_row("a", 10, 1.0), model_row("b", 20, 3.0), model_row("c", 30, 3.0)];
        sort_by_cost(&mut rows);
        assert_eq!(rows[0]["model"], "c");
        assert_eq!(rows[1]["model"], "b");
        assert_eq!(count_label(1_500), "1.5K");
        assert_eq!(summary(2, 1_500, 1.5).len(), 4);
    }
}
