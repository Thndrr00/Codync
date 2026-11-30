#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from coucou's `windows/src/views/whatsnew.ts`: the release card's item grid,
//! "Your Coucou so far" stats and rebuild key. Release and locale helpers come from `bdots_whats_new`.
//! Only `botInsights` calls this.

use serde_json::{Value, json};

/// Most release items shown in the grid.
pub const MAX_ITEMS: usize = 4;

/// Button kinds used by the card.
pub const BUTTON_KINDS: [&str; 2] = ["primary", "secondary"];

/// Wash used by the card (indigo).
pub const WASH: &str = "rgba(129, 140, 248, 0.08)";

/// Icon size of a release item, in points.
pub const ITEM_ICON_SIZE: u64 = 16;

/// One of two words by count (plural).
pub fn plural<'a>(count: i64, one: &'a str, many: &'a str) -> &'a str {
    if count == 1 { one } else { many }
}

/// Whether a stat is a duration rather than a count.
pub fn is_duration_stat(kind: &str) -> bool {
    kind == "agentTime" || kind == "saved"
}

/// Whether a stat kind is known.
pub fn is_stat_kind(kind: &str) -> bool {
    crate::bdots_whats_new::STAT_KINDS.contains(&kind)
}

/// Label of a stat (statLabel).
pub fn stat_label(kind: &str, value: i64) -> String {
    match kind {
        "agentSessions" => plural(value, "agent session", "agent sessions").to_owned(),
        "agentTime" => "with your agents".to_owned(),
        "linesAdded" => "lines written".to_owned(),
        "approvals" => plural(value, "approval from the island", "approvals from the island").to_owned(),
        "words" => "words dictated".to_owned(),
        "saved" => "saved by dictating".to_owned(),
        "calls" => plural(value, "call transcribed", "calls transcribed").to_owned(),
        _ => String::new(),
    }
}

/// Value of a stat (statValue).
pub fn stat_value(kind: &str, value: i64) -> String {
    if is_duration_stat(kind) {
        crate::bdots_recap::format_duration(value)
    } else {
        crate::bdots_recap::format_count(value as u64)
    }
}

/// One line describing a stat.
pub fn stat_line(kind: &str, value: i64) -> String {
    format!("{} · {}", stat_label(kind, value), stat_value(kind, value))
}

/// A stat row of the card.
pub fn stat_row(kind: &str, value: i64) -> Value {
    json!({"kind": kind, "label": stat_label(kind, value), "value": stat_value(kind, value)})
}

/// A button of the card (btn).
pub fn button(label: &str, kind: &str) -> Value {
    json!({"label": label, "class": button_class(kind)})
}

/// CSS class of a button.
pub fn button_class(kind: &str) -> String {
    format!("btn {}", if BUTTON_KINDS.contains(&kind) { kind } else { "secondary" })
}

/// Title of a release item, in the current language.
pub fn item_title(item: &Value, lang: &str) -> String {
    crate::bdots_whats_new::localized(Some(&item["title"]), lang)
}

/// Detail of a release item, in the current language.
pub fn item_detail(item: &Value, lang: &str) -> String {
    crate::bdots_whats_new::localized(Some(&item["detail"]), lang)
}

/// One line describing a release item.
pub fn item_line(item: &Value, lang: &str) -> String {
    format!("{} · {}", item_title(item, lang), item_detail(item, lang))
}

/// Item grid, capped at MAX_ITEMS (release.items.slice(0, 4)).
pub fn visible_items(release: &Value, lang: &str) -> Vec<Value> {
    release["items"]
        .as_array()
        .map(|items| {
            items
                .iter()
                .take(MAX_ITEMS)
                .map(|item| {
                    json!({
                        "title": item_title(item, lang),
                        "detail": item_detail(item, lang),
                        "icon": crate::bdots_whats_new::icon_name(item["icon"].as_str().unwrap_or("")),
                        "size": ITEM_ICON_SIZE,
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Class of the outer card.
pub fn card_class() -> &'static str {
    "card wash"
}

/// Key of the card's current step, used to avoid rebuilding between clicks.
pub fn step_key(version: &str, stats_count: usize, lang: &str) -> String {
    format!("{version}:{stats_count}:{lang}")
}

/// Whether the card must be rebuilt.
pub fn should_rebuild(key: &str, previous: &str) -> bool {
    key != previous
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(version: &str, items: usize, stats: usize, lang: &str) -> Vec<(&'static str, String)> {
    vec![
        ("version", version.to_owned()),
        ("items", count_label(items)),
        ("stats", count_label(stats)),
        ("lang", lang.to_owned()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants_and_plural() {
        assert_eq!(MAX_ITEMS, 4);
        assert_eq!(BUTTON_KINDS, ["primary", "secondary"]);
        assert_eq!(ITEM_ICON_SIZE, 16);
        assert!(WASH.contains("0.08"));
        assert_eq!(plural(1, "call", "calls"), "call");
        assert_eq!(plural(2, "call", "calls"), "calls");
        assert_eq!(plural(0, "call", "calls"), "calls");
        assert_eq!(button_class("primary"), "btn primary");
        assert_eq!(button_class("other"), "btn secondary");
        assert_eq!(card_class(), "card wash");
    }

    #[test]
    fn stats() {
        assert!(is_duration_stat("agentTime"));
        assert!(is_duration_stat("saved"));
        assert!(!is_duration_stat("words"));
        assert!(is_stat_kind("approvals"));
        assert!(!is_stat_kind("other"));
        assert_eq!(stat_label("calls", 1), "call transcribed");
        assert_eq!(stat_label("calls", 3), "calls transcribed");
        assert_eq!(stat_label("other", 1), "");
        assert!(!stat_value("agentTime", 60).is_empty());
        assert_eq!(stat_value("words", 12), "12");
        assert!(stat_line("words", 12).contains("words dictated"));
        assert_eq!(stat_row("calls", 2)["kind"], "calls");
    }

    #[test]
    fn release_items() {
        let release = json!({"items":[
            {"title":{"en":"Fast","es":"Rápido"},"detail":{"en":"Quicker","es":"Más rápido"},"icon":"sparkles"},
            {"title":{"en":"New"},"detail":{"en":"Shiny"},"icon":"star"}
        ]});
        assert_eq!(item_title(&release["items"][0], "es"), "Rápido");
        assert_eq!(item_detail(&release["items"][0], "en"), "Quicker");
        assert!(item_line(&release["items"][1], "en").contains("New"));
        let items = visible_items(&release, "en");
        assert_eq!(items.len(), 2);
        assert_eq!(items[0]["size"], ITEM_ICON_SIZE);
        assert!(visible_items(&json!({}), "en").is_empty());
        let many: Vec<Value> = (0..6).map(|n| json!({"title":{"en":format!("t{n}")},"detail":{"en":"d"}})).collect();
        assert_eq!(visible_items(&json!({"items":many}), "en").len(), MAX_ITEMS);
    }

    #[test]
    fn presentation() {
        assert_eq!(button("Buy", "primary")["class"], "btn primary");
        let key = step_key("2.45.1", 3, "en");
        assert_eq!(key, "2.45.1:3:en");
        assert!(should_rebuild(&key, ""));
        assert!(!should_rebuild(&key, &key));
        assert_eq!(count_label(1500), "1.5K");
        assert_eq!(summary("2.45.1", 2, 3, "en").len(), 4);
    }
}
