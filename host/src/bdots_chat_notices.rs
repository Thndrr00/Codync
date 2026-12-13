#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `lib/notices.ts` (Apache 2.0): the events an agent's conversation got. Its
//! kinds, and the ones only the agent reads (people never see them); the card a message's `meta.notice` makes, or none
//! for a fast reply given while its task kept working; a fast reply and whether it waited; the routine a report came
//! from and the other agent's handle; the handles a mention couldn't wake; who joined or left a channel; the line a
//! GitHub event reads as, by what happened and to which kind of item; the notices already settled (a return, or a skipped
//! wake whose agents were told), the routine reports an agent's message already answered, and the report itself; the
//! line of a run a person stopped (who, how it was, and why) and whom it names: the agent that stopped it at a person's
//! word, the viewer, another person, or nobody.
//!
//! The notice's own words and a notice message's body are written for the agent, in English: never shown to people.
//! Only `botInsights` uses this.

use std::collections::BTreeMap;

use serde_json::{Value, json};

/// What reached the agent's conversation, mirroring the engine's own list.
pub const CHAT_NOTICE_KINDS: &[&str] = &[
    "routine_handoff",
    "consult_reply",
    "agent_note",
    "wait_result",
    "talker_reply",
    "proposal_result",
    "poll_result",
    "follow_up",
    "wake_skipped",
    "work_check_in",
    "run_stopped",
    "github_event",
    "github_check",
    "work_follow_up",
    "channel_work",
    "hand_off",
    "joined",
    "left",
    "member_joined",
    "first_delivery",
];

/// Notices only for the agent they are for: people never see them.
pub const CHAT_AGENT_ONLY_NOTICES: &[&str] = &[
    "channel_work",
    "agent_note",
    "wait_result",
    "proposal_result",
    "poll_result",
    "work_check_in",
    "work_follow_up",
    "member_joined",
    "first_delivery",
];

/// An event an agent's conversation got.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MessageNotice {
    pub kind: String,
    pub text: String,
    pub from: Option<String>,
    pub refs: BTreeMap<String, String>,
}

/// A person or an agent a line names.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Member {
    pub kind: String,
    pub id: String,
}

/// Who joined or left a channel, and who added them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct JoinLine {
    pub kind: String,
    pub members: Vec<Member>,
    pub by_user_id: Option<String>,
}

/// A person stopped one of the agent's tasks.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StoppedNotice {
    pub run_id: String,
    pub by_user_id: String,
    pub by_name: String,
    pub by_agent_id: Option<String>,
    pub by_agent_name: String,
    pub label: String,
    pub was: String,
    pub reason: Option<String>,
}

/// Whom a stop's line names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stopper {
    Agent(String),
    You,
    Person(String),
}

/// A message, as the notices read it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Message {
    pub id: String,
    pub author_kind: String,
    pub body: String,
    pub meta: Value,
}

fn notice_object(meta: &Value) -> Option<&serde_json::Map<String, Value>> {
    meta.get("notice")?.as_object()
}

fn notice_kind_of(meta: &Value) -> Option<&str> {
    notice_object(meta)?.get("kind")?.as_str()
}

/// A short reply the agent gave while its task kept working: shown as its normal message.
pub fn is_talker_reply(meta: &Value) -> bool {
    if meta.get("talker").is_some_and(|talker| talker.is_object()) {
        return true;
    }
    notice_kind_of(meta) == Some("talker_reply")
}

/// A fast reply given while its task waited, not while it worked.
pub fn talker_waited(meta: &Value) -> bool {
    meta.get("talker").and_then(|talker| talker.get("waiting")).and_then(Value::as_bool) == Some(true)
}

/// A message that is a notice only its agent reads.
pub fn is_agent_only_chat_notice(meta: &Value) -> bool {
    notice_kind_of(meta).is_some_and(|kind| CHAT_AGENT_ONLY_NOTICES.contains(&kind))
}

/// The notice card of a message, or none (none, or a fast reply that shows as a normal message).
pub fn notice_of(meta: &Value) -> Option<MessageNotice> {
    let notice = notice_object(meta)?;
    let kind = notice.get("kind")?.as_str()?;
    let text = notice.get("text")?.as_str()?;
    if kind == "talker_reply" || is_talker_reply(meta) {
        return None;
    }
    let mut refs = BTreeMap::new();
    if let Some(object) = notice.get("refs").and_then(Value::as_object) {
        for (key, value) in object {
            if let Some(text) = value.as_str() {
                refs.insert(key.clone(), text.to_owned());
            }
        }
    }
    let from = notice.get("from").and_then(Value::as_str).filter(|from| !from.is_empty()).map(str::to_owned);
    Some(MessageNotice { kind: kind.to_owned(), text: text.to_owned(), from, refs })
}

/// The routine a report came from: the notice's refs, or its name in “quotes” in `from`.
pub fn notice_routine_name(notice: &MessageNotice) -> Option<String> {
    if let Some(name) = notice.refs.get("routineName").filter(|name| !name.is_empty()) {
        return Some(name.clone());
    }
    let from = notice.from.as_deref()?;
    let open = from.find('“')?;
    let close = from[open + '“'.len_utf8()..].find('”')?;
    Some(from[open + '“'.len_utf8()..open + '“'.len_utf8() + close].to_owned()).filter(|name| !name.is_empty())
}

/// "@infra" in `from` (or its ref): the other agent's handle, without the @.
pub fn notice_agent_handle(notice: &MessageNotice) -> Option<String> {
    if let Some(handle) = notice.refs.get("agentHandle") {
        let handle = handle.trim_start_matches('@');
        if !handle.is_empty() {
            return Some(handle.to_owned());
        }
    }
    let from = notice.from.as_deref()?;
    let handle = from.strip_prefix('@')?;
    if !handle.is_empty() && handle.chars().all(|ch| ch.is_alphanumeric() || ch == '_' || ch == '.' || ch == '-') {
        Some(handle.to_owned())
    } else {
        None
    }
}

/// The handles an agent's mention couldn't wake.
pub fn skipped_handles(notice: &MessageNotice) -> Vec<String> {
    notice
        .refs
        .get("agentHandles")
        .map(|handles| handles.split(',').filter(|handle| !handle.is_empty()).map(str::to_owned).collect())
        .unwrap_or_default()
}

/// Who joined or left a channel, and who added them.
pub fn join_line_of(meta: &Value) -> Option<JoinLine> {
    let notice = notice_of(meta)?;
    if notice.kind != "joined" && notice.kind != "left" {
        return None;
    }
    let members = notice
        .refs
        .get("members")
        .map(|members| {
            members
                .split(',')
                .filter_map(|reference| {
                    let (kind, id) = reference.split_once(':')?;
                    if (kind == "person" || kind == "agent") && !id.is_empty() {
                        Some(Member { kind: kind.to_owned(), id: id.to_owned() })
                    } else {
                        None
                    }
                })
                .collect()
        })
        .unwrap_or_default();
    let by_user_id = notice.refs.get("by").filter(|id| !id.is_empty()).cloned();
    Some(JoinLine { kind: notice.kind, members, by_user_id })
}

/// An automatic line in the conversation: nothing groups with it.
pub fn is_event_line(meta: &Value) -> bool {
    notice_of(meta).is_some()
}

/// A return's line: the agent coming back to a conversation.
pub fn is_return_line(meta: &Value) -> bool {
    notice_kind_of(meta) == Some("follow_up")
}

/// A GitHub event's line, by what happened and to which kind of item.
pub fn github_line_key(refs: &BTreeMap<String, String>) -> &'static str {
    let issue = refs.get("item").map(String::as_str) == Some("issue");
    let discussion = refs.get("item").map(String::as_str) == Some("discussion");
    match refs.get("event").map(String::as_str) {
        Some("comment") => {
            if issue {
                "chat.notice.github.commentIssue"
            } else if discussion {
                "chat.notice.github.commentDiscussion"
            } else {
                "chat.notice.github.comment"
            }
        }
        Some("opened") => "chat.notice.github.opened",
        Some("review") => match refs.get("state").map(String::as_str) {
            Some("approved") => "chat.notice.github.approved",
            Some("changes_requested") => "chat.notice.github.changes",
            _ => "chat.notice.github.reviewed",
        },
        Some("review_requested") => "chat.notice.github.reviewRequested",
        Some("merged") => "chat.notice.github.merged",
        Some("closed") => {
            if issue {
                "chat.notice.github.closedIssue"
            } else {
                "chat.notice.github.closed"
            }
        }
        _ => "chat.notice.other",
    }
}

/// The handles a message's reach says were told.
fn reach_handles(meta: &Value) -> Vec<String> {
    meta.get("reach")
        .and_then(Value::as_array)
        .map(|entries| {
            entries
                .iter()
                .filter_map(|entry| entry.get("handle").and_then(Value::as_str))
                .map(|handle| handle.to_lowercase())
                .collect()
        })
        .unwrap_or_default()
}

/// `meta.routine.noticeId` of an agent's message that answers a routine's report.
fn routine_notice_id(message: &Message) -> Option<String> {
    if message.author_kind != "agent" {
        return None;
    }
    let routine = message.meta.get("routine")?.as_object()?;
    routine.get("id")?.as_str()?;
    routine.get("name")?.as_str()?;
    routine.get("noticeId").and_then(Value::as_str).filter(|id| !id.is_empty()).map(str::to_owned)
}

/// The notices already settled: a return, or a skipped wake whose agents were told.
pub fn settled_notices(messages: &[Message]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for message in messages {
        let Some(notice) = notice_of(&message.meta) else { continue };
        let settled = if notice.kind == "follow_up" {
            true
        } else if notice.kind == "wake_skipped" {
            let named = notice.refs.get("messageId").and_then(|id| messages.iter().find(|message| &message.id == id));
            let told = named.map(|named| reach_handles(&named.meta)).unwrap_or_default();
            let handles = skipped_handles(&notice);
            !handles.is_empty() && handles.iter().all(|handle| told.contains(&handle.to_lowercase()))
        } else {
            false
        };
        if settled && !out.contains(&message.id) {
            out.push(message.id.clone());
        }
    }
    out
}

/// The routine reports the agent already told people about.
pub fn answered_notices(messages: &[Message]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for message in messages {
        if let Some(notice_id) = routine_notice_id(message) {
            if !out.contains(&notice_id) {
                out.push(notice_id);
            }
        }
    }
    out
}

/// A routine report answered by an agent's message: left out of the timeline.
pub fn is_answered_notice(message: &Message, answered: &[String]) -> bool {
    answered.contains(&message.id) && notice_of(&message.meta).is_some_and(|notice| notice.kind == "routine_handoff")
}

/// The report a routine's message answers (its notice's text), when that notice is loaded here.
pub fn routine_report_text(messages: &[Message], notice_id: Option<&str>) -> Option<String> {
    let notice_id = notice_id?;
    let found = messages.iter().find(|message| message.id == notice_id)?;
    let notice = notice_of(&found.meta)?;
    let body = found.body.trim();
    if !body.is_empty() {
        return Some(body.to_owned());
    }
    let text = notice.text.trim();
    if text.is_empty() { None } else { Some(text.to_owned()) }
}

/// The line of a run a person stopped: who, how it was, and the reason when one was said.
pub fn stopped_notice_of(meta: &Value) -> Option<StoppedNotice> {
    let notice = notice_object(meta)?;
    if notice.get("kind").and_then(Value::as_str) != Some("run_stopped") {
        return None;
    }
    let refs = notice.get("refs")?.as_object()?;
    let text = |key: &str| refs.get(key).and_then(Value::as_str).unwrap_or("").to_owned();
    let run_id = text("runId");
    if run_id.is_empty() {
        return None;
    }
    let was = match text("was").as_str() {
        "working" => "working",
        "queued" => "queued",
        _ => "waiting",
    };
    Some(StoppedNotice {
        run_id,
        by_user_id: text("byUserId"),
        by_name: text("byName"),
        by_agent_id: Some(text("byAgentId")).filter(|id| !id.is_empty()),
        by_agent_name: text("byAgentName"),
        label: text("label"),
        was: was.to_owned(),
        reason: Some(text("reason")).filter(|reason| !reason.is_empty()),
    })
}

/// Whom a stop's line names: the agent that stopped it at a person's word is never "you".
pub fn stopper_of(by_user_id: Option<&str>, by_agent_id: Option<&str>, me_id: Option<&str>) -> Option<Stopper> {
    if let Some(agent_id) = by_agent_id.filter(|id| !id.is_empty()) {
        return Some(Stopper::Agent(agent_id.to_owned()));
    }
    let user_id = by_user_id.filter(|id| !id.is_empty())?;
    Some(if Some(user_id) == me_id { Stopper::You } else { Stopper::Person(user_id.to_owned()) })
}

/// The name a stop's line gives its stopper; none for "you", for nobody, or when the name isn't known.
pub fn stopper_name(
    stopper: Option<&Stopper>,
    agents: &[(String, String)],
    people: &[(String, String)],
) -> Option<String> {
    let (id, list) = match stopper? {
        Stopper::Agent(id) => (id, agents),
        Stopper::Person(id) => (id, people),
        Stopper::You => return None,
    };
    list.iter().find(|(key, _)| key == id).map(|(_, name)| name.clone()).filter(|name| !name.is_empty())
}

fn notice_json(notice: &MessageNotice) -> Value {
    json!({ "kind": notice.kind, "text": notice.text, "from": notice.from, "refs": notice.refs })
}

fn join_json(line: &JoinLine) -> Value {
    json!({
        "kind": line.kind,
        "members": line.members.iter().map(|member| json!({ "kind": member.kind, "id": member.id })).collect::<Vec<_>>(),
        "byUserId": line.by_user_id,
    })
}

fn stopped_json(notice: &StoppedNotice) -> Value {
    json!({
        "runId": notice.run_id,
        "byUserId": notice.by_user_id,
        "byName": notice.by_name,
        "byAgentId": notice.by_agent_id,
        "byAgentName": notice.by_agent_name,
        "label": notice.label,
        "was": notice.was,
        "reason": notice.reason,
    })
}

/// The state the card reads.
pub fn view() -> Value {
    let handoff = json!({
        "notice": {
            "kind": "routine_handoff",
            "text": "The Morning routine finished",
            "from": "“Morning”",
            "refs": { "routineName": "Morning", "agentHandle": "@infra" }
        }
    });
    let noisy = json!({ "notice": { "kind": "agent_note", "text": "note" } });
    let talker = json!({ "talker": { "runId": "r1", "waiting": true } });
    let joined = json!({
        "notice": {
            "kind": "joined",
            "text": "Ana joined",
            "refs": { "members": "person:u2,agent:a1,bad:u3,person:", "by": "u1" }
        }
    });
    let return_line = json!({ "notice": { "kind": "follow_up", "text": "back at nine" } });
    let skipped = json!({
        "notice": {
            "kind": "wake_skipped",
            "text": "could not wake",
            "refs": { "messageId": "m3", "agentHandles": "infra,ops" }
        }
    });
    let reached = json!({ "reach": [{ "agentId": "a1", "handle": "infra" }, { "agentId": "a2", "handle": "OPS" }] });
    let lonely = json!({
        "notice": {
            "kind": "wake_skipped",
            "text": "could not wake",
            "refs": { "messageId": "m3", "agentHandles": "infra,ada" }
        }
    });
    let messages = vec![
        Message { id: "m1".to_owned(), meta: return_line, ..Message::default() },
        Message { id: "m2".to_owned(), meta: skipped, ..Message::default() },
        Message { id: "m3".to_owned(), meta: reached, ..Message::default() },
        Message { id: "m4".to_owned(), meta: lonely, ..Message::default() },
        Message {
            id: "m5".to_owned(),
            author_kind: "agent".to_owned(),
            meta: json!({ "routine": { "id": "rot", "name": "Morning", "noticeId": "n1" } }),
            ..Message::default()
        },
        Message {
            id: "m6".to_owned(),
            author_kind: "person".to_owned(),
            meta: json!({ "routine": { "id": "rot", "name": "Morning", "noticeId": "n2" } }),
            ..Message::default()
        },
        Message {
            id: "n1".to_owned(),
            body: String::new(),
            meta: json!({ "notice": { "kind": "routine_handoff", "text": "  Report  " } }),
            ..Message::default()
        },
    ];
    let settled = settled_notices(&messages);
    let answered = answered_notices(&messages);
    let stopped_meta = json!({
        "notice": {
            "kind": "run_stopped",
            "text": "stopped",
            "refs": {
                "runId": "r1",
                "byUserId": "u2",
                "byName": "Ana",
                "was": "working",
                "label": "Ada",
                "reason": "the numbers were wrong"
            }
        }
    });
    let stopped = stopped_notice_of(&stopped_meta);
    let agents = vec![("a1".to_owned(), "Infra".to_owned())];
    let people = vec![("u2".to_owned(), "Ana".to_owned())];
    let mut comment = BTreeMap::new();
    comment.insert("event".to_owned(), "comment".to_owned());
    comment.insert("item".to_owned(), "issue".to_owned());
    let mut merged = BTreeMap::new();
    merged.insert("event".to_owned(), "merged".to_owned());
    let mut review = BTreeMap::new();
    review.insert("event".to_owned(), "review".to_owned());
    review.insert("state".to_owned(), "changes_requested".to_owned());
    let notice = notice_of(&handoff);
    json!({
        "headline": format!("{} notices · {} settled", CHAT_NOTICE_KINDS.len(), settled.len()),
        "tone": "accent",
        "icon": "bell.badge",
        "kinds": CHAT_NOTICE_KINDS,
        "agentOnly": CHAT_AGENT_ONLY_NOTICES,
        "notice": notice.as_ref().map(notice_json),
        "talker": notice_of(&talker).map(|notice| notice_json(&notice)),
        "quiet": is_agent_only_chat_notice(&noisy),
        "event": is_event_line(&handoff),
        "returnLine": is_return_line(&return_line),
        "talkerReply": is_talker_reply(&talker),
        "waited": talker_waited(&talker),
        "routine": notice.as_ref().and_then(notice_routine_name),
        "handle": notice.as_ref().and_then(notice_agent_handle),
        "skipped": notice_of(&skipped).map(|notice| skipped_handles(&notice)),
        "join": join_line_of(&joined).as_ref().map(join_json),
        "github": {
            "comment": github_line_key(&comment),
            "merged": github_line_key(&merged),
            "review": github_line_key(&review),
            "other": github_line_key(&BTreeMap::new()),
        },
        "settled": settled,
        "answered": answered,
        "answeredNotice": is_answered_notice(&messages[6], &answered),
        "report": routine_report_text(&messages, Some("n1")),
        "stopped": stopped.as_ref().map(stopped_json),
        "stopper": {
            "agent": stopper_of(Some("u2"), Some("a1"), Some("u2")).map(stopper_json),
            "you": stopper_of(Some("u1"), None, Some("u1")).map(stopper_json),
            "person": stopper_of(Some("u2"), None, Some("u1")).map(stopper_json),
            "none": stopper_of(None, None, Some("u1")).map(stopper_json),
        },
        "names": {
            "agent": stopper_name(stopper_of(None, Some("a1"), None).as_ref(), &agents, &people),
            "person": stopper_name(stopper_of(Some("u2"), None, None).as_ref(), &agents, &people),
            "you": stopper_name(stopper_of(Some("u1"), None, Some("u1")).as_ref(), &agents, &people),
        },
        "line": format!("{} · {}", CHAT_NOTICE_KINDS.len(), settled.len()),
        "summary": [
            { "key": "kinds", "value": CHAT_NOTICE_KINDS.len().to_string() },
            { "key": "settled", "value": settled.len().to_string() },
            { "key": "answered", "value": answered.len().to_string() },
        ],
    })
}

fn stopper_json(stopper: Stopper) -> Value {
    match stopper {
        Stopper::Agent(agent_id) => json!({ "kind": "agent", "agentId": agent_id }),
        Stopper::You => json!({ "kind": "you" }),
        Stopper::Person(user_id) => json!({ "kind": "person", "userId": user_id }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn message(id: &str, meta: Value) -> Message {
        Message { id: id.to_owned(), meta, ..Message::default() }
    }

    #[test]
    fn the_notices() {
        // the card a message's notice makes
        let meta = json!({
            "notice": {
                "kind": "routine_handoff",
                "text": " finished",
                "from": "“Morning”",
                "refs": { "routineName": "Morning", "agentHandle": "@infra", "other": 1 }
            }
        });
        let notice = notice_of(&meta).unwrap_or_default();
        assert_eq!(notice.kind, "routine_handoff");
        assert_eq!(notice.text, " finished");
        assert_eq!(notice.from.as_deref(), Some("“Morning”"));
        assert_eq!(notice.refs.get("routineName").map(String::as_str), Some("Morning"));
        assert_eq!(notice.refs.len(), 2);
        assert_eq!(notice_routine_name(&notice).as_deref(), Some("Morning"));
        assert_eq!(notice_agent_handle(&notice).as_deref(), Some("infra"));
        // a fast reply shows as a normal message
        let talker =
            json!({ "talker": { "runId": "r1", "waiting": true }, "notice": { "kind": "agent_note", "text": "x" } });
        assert_eq!(notice_of(&talker), None);
        assert!(is_talker_reply(&talker));
        assert!(talker_waited(&talker));
        assert!(!talker_waited(&json!({ "talker": { "runId": "r1" } })));
        assert!(is_talker_reply(&json!({ "notice": { "kind": "talker_reply", "text": "x" } })));
        // only the agent reads some
        let noisy = json!({ "notice": { "kind": "agent_note", "text": "x" } });
        assert!(is_agent_only_chat_notice(&noisy));
        assert!(!is_agent_only_chat_notice(&meta));
        assert_eq!(is_agent_only_chat_notice(&json!({})), false);
        // event and return lines
        assert!(is_event_line(&meta));
        assert!(!is_event_line(&json!({})));
        assert!(is_return_line(&json!({ "notice": { "kind": "follow_up", "text": "x" } })));
        assert!(!is_return_line(&meta));
        // who joined, and who added them
        let joined = json!({
            "notice": {
                "kind": "joined",
                "text": "x",
                "refs": { "members": "person:u2,agent:a1,bad:u3,person:", "by": "u1" }
            }
        });
        let line = join_line_of(&joined).unwrap_or_default();
        assert_eq!(line.kind, "joined");
        assert_eq!(line.members.len(), 2);
        assert_eq!(line.members[1].kind, "agent");
        assert_eq!(line.members[1].id, "a1");
        assert_eq!(line.by_user_id.as_deref(), Some("u1"));
        let left = json!({ "notice": { "kind": "left", "text": "x", "refs": { "members": "person:u2" } } });
        assert_eq!(join_line_of(&left).map(|line| (line.kind, line.by_user_id)), Some(("left".to_owned(), None)));
        assert_eq!(join_line_of(&meta), None);
        // skipped handles, and the handles told
        let skipped =
            json!({ "notice": { "kind": "wake_skipped", "text": "x", "refs": { "agentHandles": "infra,ops," } } });
        let notice = notice_of(&skipped).unwrap_or_default();
        assert_eq!(skipped_handles(&notice), ["infra", "ops"]);
        assert_eq!(skipped_handles(&MessageNotice::default()), Vec::<String>::new());
        // a GitHub event's line
        let mut comment = BTreeMap::new();
        comment.insert("event".to_owned(), "comment".to_owned());
        comment.insert("item".to_owned(), "issue".to_owned());
        assert_eq!(github_line_key(&comment), "chat.notice.github.commentIssue");
        let mut discussion = comment.clone();
        discussion.insert("item".to_owned(), "discussion".to_owned());
        assert_eq!(github_line_key(&discussion), "chat.notice.github.commentDiscussion");
        let mut merged = BTreeMap::new();
        merged.insert("event".to_owned(), "merged".to_owned());
        assert_eq!(github_line_key(&merged), "chat.notice.github.merged");
        let mut review = BTreeMap::new();
        review.insert("event".to_owned(), "review".to_owned());
        review.insert("state".to_owned(), "changes_requested".to_owned());
        assert_eq!(github_line_key(&review), "chat.notice.github.changes");
        assert_eq!(github_line_key(&BTreeMap::new()), "chat.notice.other");
    }

    #[test]
    fn the_settled_and_the_reports() {
        let return_line = message("m1", json!({ "notice": { "kind": "follow_up", "text": "x" } }));
        let skipped = message(
            "m2",
            json!({ "notice": { "kind": "wake_skipped", "text": "x", "refs": { "messageId": "m3", "agentHandles": "infra,ops" } } }),
        );
        let reached = message(
            "m3",
            json!({ "reach": [{ "agentId": "a1", "handle": "infra" }, { "agentId": "a2", "handle": "OPS" }] }),
        );
        let lonely = message(
            "m4",
            json!({ "notice": { "kind": "wake_skipped", "text": "x", "refs": { "messageId": "m3", "agentHandles": "infra,ada" } } }),
        );
        let messages = vec![return_line, skipped, reached, lonely];
        // the ones settled: a return, and a skipped wake whose agents were told (never the first look)
        assert_eq!(settled_notices(&messages), ["m1", "m2"]);
        // a routine's report the agent already answered
        let answered = vec![
            Message {
                id: "m5".to_owned(),
                author_kind: "agent".to_owned(),
                meta: json!({ "routine": { "id": "rot", "name": "Morning", "noticeId": "n1" } }),
                ..Message::default()
            },
            Message {
                id: "m6".to_owned(),
                author_kind: "person".to_owned(),
                meta: json!({ "routine": { "id": "rot", "name": "Morning", "noticeId": "n2" } }),
                ..Message::default()
            },
            Message { id: "m7".to_owned(), author_kind: "agent".to_owned(), meta: json!({}), ..Message::default() },
        ];
        assert_eq!(answered_notices(&answered), ["n1"]);
        let report = message("n1", json!({ "notice": { "kind": "routine_handoff", "text": "  Report  " } }));
        assert!(is_answered_notice(&report, &["n1".to_owned()]));
        assert!(!is_answered_notice(&report, &[]));
        assert_eq!(routine_report_text(&[report.clone()], Some("n1")), Some("Report".to_owned()));
        assert_eq!(routine_report_text(&[report.clone()], Some("nope")), None);
        assert_eq!(routine_report_text(&[report], None), None);
        let said = Message {
            body: "  Said  ".to_owned(),
            ..message("n2", json!({ "notice": { "kind": "routine_handoff", "text": "x" } }))
        };
        assert_eq!(routine_report_text(&[said], Some("n2")), Some("Said".to_owned()));
    }

    #[test]
    fn the_stops() {
        let meta = json!({
            "notice": {
                "kind": "run_stopped",
                "text": "stopped",
                "refs": {
                    "runId": "r1",
                    "byUserId": "u2",
                    "byName": "Ana",
                    "was": "working",
                    "label": "Ada",
                    "reason": "the numbers were wrong"
                }
            }
        });
        let stopped = stopped_notice_of(&meta).unwrap_or_default();
        assert_eq!(stopped.run_id, "r1");
        assert_eq!(stopped.by_name, "Ana");
        assert_eq!(stopped.by_agent_id, None);
        assert_eq!(stopped.was, "working");
        assert_eq!(stopped.reason.as_deref(), Some("the numbers were wrong"));
        // an unknown "was" reads as waiting
        let odd = json!({ "notice": { "kind": "run_stopped", "refs": { "runId": "r1", "was": "nope" } } });
        assert_eq!(stopped_notice_of(&odd).map(|stopped| stopped.was), Some("waiting".to_owned()));
        let no_run = json!({ "notice": { "kind": "run_stopped", "refs": { "byUserId": "u1" } } });
        assert_eq!(stopped_notice_of(&no_run), None);
        assert_eq!(stopped_notice_of(&json!({ "notice": { "kind": "joined", "refs": {} } })), None);
        // whom the line names: the agent at a person's word is never "you"
        assert_eq!(stopper_of(Some("u2"), Some("a1"), Some("u2")), Some(Stopper::Agent("a1".to_owned())));
        assert_eq!(stopper_of(Some("u1"), None, Some("u1")), Some(Stopper::You));
        assert_eq!(stopper_of(Some("u2"), None, Some("u1")), Some(Stopper::Person("u2".to_owned())));
        assert_eq!(stopper_of(None, None, Some("u1")), None);
        assert_eq!(stopper_of(Some(""), None, None), None);
        let agents = vec![("a1".to_owned(), "Infra".to_owned())];
        let people = vec![("u2".to_owned(), "Ana".to_owned())];
        assert_eq!(
            stopper_name(stopper_of(None, Some("a1"), None).as_ref(), &agents, &people).as_deref(),
            Some("Infra")
        );
        assert_eq!(stopper_name(stopper_of(Some("u2"), None, None).as_ref(), &agents, &people).as_deref(), Some("Ana"));
        assert_eq!(stopper_name(stopper_of(Some("u1"), None, Some("u1")).as_ref(), &agents, &people), None);
        assert_eq!(stopper_name(stopper_of(Some("u9"), None, None).as_ref(), &agents, &people), None);
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["kinds"].as_array().unwrap().len(), 20);
        assert_eq!(state["agentOnly"].as_array().unwrap().len(), 9);
        assert_eq!(state["notice"]["kind"], "routine_handoff");
        assert_eq!(state["talker"], null);
        assert_eq!(state["quiet"], true);
        assert_eq!(state["event"], true);
        assert_eq!(state["returnLine"], true);
        assert_eq!(state["talkerReply"], true);
        assert_eq!(state["waited"], true);
        assert_eq!(state["routine"], "Morning");
        assert_eq!(state["handle"], "infra");
        assert_eq!(state["skipped"], json!(["infra", "ops"]));
        assert_eq!(state["join"]["members"].as_array().unwrap().len(), 2);
        assert_eq!(state["github"]["comment"], "chat.notice.github.commentIssue");
        assert_eq!(state["settled"], json!(["m1", "m2"]));
        assert_eq!(state["answered"], json!(["n1"]));
        assert_eq!(state["answeredNotice"], true);
        assert_eq!(state["report"], "Report");
        assert_eq!(state["stopped"]["runId"], "r1");
        assert_eq!(state["stopper"]["agent"]["kind"], "agent");
        assert_eq!(state["stopper"]["you"]["kind"], "you");
        assert_eq!(state["stopper"]["none"], null);
        assert_eq!(state["names"]["person"], "Ana");
        assert_eq!(state["names"]["you"], null);
        assert_eq!(state["summary"][0]["key"], "kinds");
    }
}
