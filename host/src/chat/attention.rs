//! The attention inbox: everything on this computer that waits on the user, from every visible bot, in one
//! list (approvals, question and takeover cards, bots stopped by an error, failed routine runs and artifacts in
//! review). Each item names the batch actions it takes, so every client offers the same ones.

use crate::hub::{BotStatus, Hub};
use crate::routines::Status;
use crate::store::{Entry, EntryKind};
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};

/// What an item is (wire values `approval`, `question`, `failure`, `routine`, `review`).
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "camelCase")]
pub enum Kind {
    Approval,
    Question,
    Failure,
    Routine,
    Review,
}

/// What can be done to many items at once (wire values `approve`, `reject`, `snooze`, `wake`, `retry`).
/// Opening an item is the client's own navigation.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Action {
    Approve,
    Reject,
    Snooze,
    Wake,
    Retry,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    /// Stable across refreshes: `approval:<entry>`, `question:<entry>`, `failure:<bot>`, `routine:<run>`,
    /// `review:<bot>:<artifact>`.
    pub key: String,
    pub kind: Kind,
    pub bot_id: String,
    pub bot_name: String,
    pub title: String,
    pub detail: String,
    /// When it started waiting (ms); 0 when unknown.
    pub since: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entry_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thread_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub artifact_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snoozed_until: Option<i64>,
    pub actions: Vec<Action>,
}

/// What the inbox shows (`attentionInbox`): all empty means everything awake.
#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Filter {
    pub kinds: Vec<Kind>,
    pub bot_ids: Vec<String>,
    /// Only items waiting at least this long.
    pub min_age_ms: i64,
    /// The snoozed items instead of the awake ones.
    pub snoozed: bool,
}

/// Every item waiting on the user at `now`, newest first, before any filter.
pub fn gather(hub: &Hub, now: i64) -> Result<Vec<Item>> {
    let bots: HashMap<String, String> = hub
        .store
        .bots()?
        .into_iter()
        .filter(|row| !row.deleted && !row.config.hidden)
        .map(|row| (row.config.id, row.config.name))
        .collect();
    let mut items: Vec<Item> =
        hub.store.attention_cards()?.into_iter().filter_map(|card| from_card(&bots, card)).collect();
    for (id, name) in &bots {
        let runtime = hub.runtime(id);
        if runtime.status == BotStatus::Error {
            let mut item = item(Kind::Failure, format!("failure:{id}"), id, name, "Stopped with an error");
            item.detail = runtime.activity;
            item.since = runtime.started_at.unwrap_or_default();
            items.push(item);
        }
        for run in hub.routines.runs_for(id) {
            // A run the host retries on its own needs no decision yet.
            if run.status != Status::Failed || !run.retryable || run.retry_at.is_some() {
                continue;
            }
            let mut item = item(Kind::Routine, format!("routine:{}", run.id), id, name, "Routine run failed");
            item.detail = run.detail.or(run.failure_code).unwrap_or_default();
            item.since = run.finished_at.unwrap_or(run.created_at);
            item.thread_id = run.thread_root;
            item.actions.push(Action::Retry);
            items.push(item);
        }
    }
    let reviews = crate::chat::artifacts::review_items(hub, None, None, Some("in_review"))?;
    for review in reviews["items"].as_array().into_iter().flatten() {
        let (Some(bot), Some(artifact)) = (review["botId"].as_str(), review["artifactId"].as_str()) else { continue };
        let Some(name) = bots.get(bot) else { continue };
        let mut item = item(Kind::Review, format!("review:{bot}:{artifact}"), bot, name, "Artifact waiting for review");
        item.detail = review["title"].as_str().unwrap_or_default().to_owned();
        item.since = review["at"].as_i64().unwrap_or_default();
        item.artifact_id = Some(artifact.to_owned());
        item.actions.splice(0..0, [Action::Approve, Action::Reject]);
        items.push(item);
    }
    items.retain(|item| item.since <= now);
    items.sort_by_key(|item| std::cmp::Reverse(item.since));
    Ok(items)
}

/// The inbox `filter` shows from `items`, with the snooze state `snoozed` (key → wake time) applied.
pub fn shown(items: Vec<Item>, snoozed: &BTreeMap<String, i64>, filter: &Filter, now: i64) -> Vec<Item> {
    items
        .into_iter()
        .filter_map(|mut item| {
            item.snoozed_until = snoozed.get(&item.key).copied();
            (item.snoozed_until.is_some() == filter.snoozed).then_some(item)
        })
        .filter(|item| filter.kinds.is_empty() || filter.kinds.contains(&item.kind))
        .filter(|item| filter.bot_ids.is_empty() || filter.bot_ids.contains(&item.bot_id))
        .filter(|item| filter.min_age_ms <= 0 || now - item.since >= filter.min_age_ms)
        .collect()
}

/// How many awake items there are of each kind: the roster's badge is their sum.
pub fn counts(items: &[Item], snoozed: &BTreeMap<String, i64>) -> BTreeMap<Kind, usize> {
    let mut counts = BTreeMap::new();
    for item in items.iter().filter(|item| !snoozed.contains_key(&item.key)) {
        *counts.entry(item.kind).or_insert(0) += 1;
    }
    counts
}

/// Checks a batch's size and that it names items at all.
pub fn checked_keys(keys: &[String]) -> Result<()> {
    ensure!(!keys.is_empty(), "select at least one item");
    ensure!(keys.len() <= 100, "select at most 100 items at once");
    Ok(())
}

fn item(kind: Kind, key: String, bot: &str, name: &str, title: &str) -> Item {
    Item {
        key,
        kind,
        bot_id: bot.to_owned(),
        bot_name: name.to_owned(),
        title: title.to_owned(),
        detail: String::new(),
        since: 0,
        entry_id: None,
        thread_id: None,
        artifact_id: None,
        snoozed_until: None,
        actions: vec![Action::Snooze],
    }
}

/// An approval, question or takeover card as an item, when its bot is visible.
fn from_card(bots: &HashMap<String, String>, card: Entry) -> Option<Item> {
    let name = bots.get(&card.bot_id)?;
    let approval = card.kind == EntryKind::Permission.as_str();
    let (kind, title) = if approval {
        (Kind::Approval, text(&card.data["title"]).unwrap_or("Approval"))
    } else if card.data.get("takeoverRequest").is_some() {
        (Kind::Question, "Takeover requested")
    } else {
        (Kind::Question, "Questions waiting")
    };
    let prefix = if approval { "approval" } else { "question" };
    let mut item = item(kind, format!("{prefix}:{}", card.id), &card.bot_id, name, title);
    item.detail =
        if approval { text(&card.data["detail"]).unwrap_or_default().to_owned() } else { question_detail(&card.data) };
    item.since = card.created_at;
    // Many cards at once take only one-time answers; "always allow" needs its rule shown first.
    if approval && has_option(&card.data, "allow_once") && has_option(&card.data, "reject_once") {
        item.actions.splice(0..0, [Action::Approve, Action::Reject]);
    }
    item.entry_id = Some(card.id);
    item.thread_id = card.thread_id;
    Some(item)
}

fn question_detail(data: &Value) -> String {
    if let Some(reason) = text(&data["takeoverRequest"]["reason"]) {
        return reason.to_owned();
    }
    data["questions"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|q| text(&q["prompt"]))
        .collect::<Vec<_>>()
        .join(" · ")
}

fn has_option(data: &Value, kind: &str) -> bool {
    data["options"].as_array().is_some_and(|options| options.iter().any(|option| option["kind"] == kind))
}

fn text(value: &Value) -> Option<&str> {
    value.as_str().map(str::trim).filter(|s| !s.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn card(kind: &str, data: Value) -> Entry {
        Entry {
            id: "e1".into(),
            seq: 1,
            bot_id: "b".into(),
            rev: 1,
            kind: kind.into(),
            turn: 1,
            data,
            created_at: 100,
            updated_at: 100,
            thread_id: None,
        }
    }

    fn bots() -> HashMap<String, String> {
        HashMap::from([("b".to_owned(), "Builder".to_owned())])
    }

    #[test]
    fn approvals_with_one_time_choices_take_batch_answers() {
        let options = json!([{"optionId": "y", "kind": "allow_once"}, {"optionId": "n", "kind": "reject_once"}]);
        let item = from_card(&bots(), card("permission", json!({"title": "Run tests", "options": options}))).unwrap();
        assert_eq!(item.key, "approval:e1");
        assert_eq!(item.actions, [Action::Approve, Action::Reject, Action::Snooze]);
        let always = json!({"title": "Edit", "options": [{"optionId": "a", "kind": "allow_always"}]});
        let item = from_card(&bots(), card("permission", always)).unwrap();
        assert_eq!(item.actions, [Action::Snooze], "no one-time choice: open it instead");
    }

    #[test]
    fn questions_and_takeovers_say_what_they_wait_for() {
        let asked = json!({"status": "waiting", "questions": [{"prompt": "Which db?"}, {"prompt": "Deploy?"}]});
        let item = from_card(&bots(), card("notice", asked)).unwrap();
        assert_eq!((item.kind, item.detail.as_str()), (Kind::Question, "Which db? · Deploy?"));
        let takeover = json!({"takeoverRequest": {"status": "waiting", "reason": "Solve the CAPTCHA"}});
        let item = from_card(&bots(), card("notice", takeover)).unwrap();
        assert_eq!((item.title.as_str(), item.detail.as_str()), ("Takeover requested", "Solve the CAPTCHA"));
        assert!(from_card(&HashMap::new(), card("notice", json!({}))).is_none(), "a hidden bot's card stays out");
    }

    #[test]
    fn filters_and_snoozes_narrow_the_inbox_and_the_badge() {
        let mut approval = item(Kind::Approval, "approval:a".into(), "b", "Builder", "Approval");
        approval.since = 1_000;
        let mut review = item(Kind::Review, "review:c:r".into(), "c", "Critic", "Review");
        review.since = 9_000;
        let items = vec![approval, review];
        let snoozed = BTreeMap::from([("review:c:r".to_owned(), 99_999)]);
        let now = 10_000;
        let awake = shown(items.clone(), &snoozed, &Filter::default(), now);
        assert_eq!(awake.iter().map(|i| i.key.as_str()).collect::<Vec<_>>(), ["approval:a"]);
        let asleep = shown(items.clone(), &snoozed, &Filter { snoozed: true, ..Filter::default() }, now);
        assert_eq!(asleep[0].snoozed_until, Some(99_999));
        let old = Filter { min_age_ms: 5_000, ..Filter::default() };
        assert_eq!(shown(items.clone(), &BTreeMap::new(), &old, now).len(), 1, "only the approval is 5 s old");
        let by_bot = Filter { bot_ids: vec!["c".into()], kinds: vec![Kind::Review], ..Filter::default() };
        assert_eq!(shown(items.clone(), &BTreeMap::new(), &by_bot, now)[0].key, "review:c:r");
        assert_eq!(counts(&items, &snoozed), BTreeMap::from([(Kind::Approval, 1)]));
        assert!(checked_keys(&[]).is_err());
    }
}
