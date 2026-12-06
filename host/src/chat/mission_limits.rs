//! One authoritative table of mission limits (agentes.chat ADR 0029). The host validates;
//! clients display the same caps instead of keeping their own copies.

use serde_json::json;

pub const TITLE: usize = 120;
pub const GOAL: usize = 2_000;
pub const PLAN_ITEMS: usize = 60;
pub const ITEM_TITLE: usize = 200;
pub const ITEM_NOTE: usize = 500;
pub const SEND_TEXT: usize = 8_000;
pub const INBOX: usize = 50;
pub const REPO_DIR: usize = 300;
pub const VIEW_ITEMS: usize = 40;
pub const OUTPUT_LINES: usize = 200;
pub const FINDINGS: usize = 12;
pub const FINDING_TEXT: usize = 600;
pub const PROPOSED_PLAN: usize = 20;

pub fn limit(kind: &str) -> Option<usize> {
    match kind {
        "title" => Some(TITLE),
        "goal" => Some(GOAL),
        "planItems" => Some(PLAN_ITEMS),
        "itemTitle" => Some(ITEM_TITLE),
        "itemNote" => Some(ITEM_NOTE),
        "sendText" => Some(SEND_TEXT),
        "inbox" => Some(INBOX),
        "repoDir" => Some(REPO_DIR),
        "viewItems" => Some(VIEW_ITEMS),
        "outputLines" => Some(OUTPUT_LINES),
        "findings" => Some(FINDINGS),
        "findingText" => Some(FINDING_TEXT),
        "proposedPlan" => Some(PROPOSED_PLAN),
        _ => None,
    }
}

pub fn within(kind: &str, chars: usize) -> bool {
    limit(kind).is_none_or(|cap| chars <= cap)
}

pub fn table() -> serde_json::Value {
    json!({
        "title": TITLE, "goal": GOAL, "planItems": PLAN_ITEMS, "itemTitle": ITEM_TITLE,
        "itemNote": ITEM_NOTE, "sendText": SEND_TEXT, "inbox": INBOX, "repoDir": REPO_DIR,
        "viewItems": VIEW_ITEMS, "outputLines": OUTPUT_LINES, "findings": FINDINGS,
        "findingText": FINDING_TEXT, "proposedPlan": PROPOSED_PLAN,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_title_is_bounded_and_an_unknown_kind_is_not_rejected() {
        assert!(within("title", 120));
        assert!(!within("title", 121));
        assert!(within("unknown", 10_000));
    }

    #[test]
    fn every_cap_is_exposed_to_clients() {
        assert_eq!(table()["sendText"], 8_000);
        assert_eq!(table()["findings"], 12);
    }
}
