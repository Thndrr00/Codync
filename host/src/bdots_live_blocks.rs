#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `lib/blocks.ts` and `lib/backoff.ts` (Apache 2.0): live blocks in the apps
//! (the page a block runs as and what the apps accept from it, read as data since a page is not to be trusted) and the
//! reconnect waits every long-lived socket shares.
//!
//! A frame's event counts only when it says `agentes: 1`: a height is whole, never past 20 000; a draw comes only after
//! the person touched the page and names a value the server takes; a draft's words and hint are trimmed, collapsed and
//! cut; a label is required. A value's name is `[A-Za-z_][\w-]{0,63}`. A poll's options with who marked each, how many
//! answered, whether it is open, and the viewer's marks after a tap. What a page holds that the shared state doesn't, and
//! the state a page is told (never the values under the person's finger). Reconnect steps of 1 s doubling to 60 s with
//! full jitter, the wait a server's hint asks for (spread over another as long), and that hint in a close reason.
//!
//! A proposed text must stay put before its button counts. Times are epoch milliseconds. Only `botInsights` uses this.

use serde_json::{Map, Value, json};

/// The page is as wide as what shows it: the phone's web view needs it, or the block lays out 980 points wide.
pub const BLOCK_VIEWPORT: &str = r#"<meta name="viewport" content="width=device-width,initial-scale=1">"#;

/// How long a proposed text must stay put before its button counts.
pub const DRAFT_SETTLE_MS: i64 = 400;

/// The first reconnect step: 1 s, 2 s, 4 s…
pub const RECONNECT_BASE_MS: i64 = 1_000;

/// The longest reconnect step.
pub const RECONNECT_CAP_MS: i64 = 60_000;

/// How long a connection must stay up before its next drop starts the waits over.
pub const RECONNECT_HEALTHY_MS: i64 = 30_000;

/// The most height a block may ask for.
const MAX_HEIGHT: f64 = 20_000.0;

/// What a page may draw from.
const DRAW_OPTIONS: usize = 100;

/// The most characters of a draw's option.
const DRAW_OPTION_CHARS: usize = 200;

/// Bounds on what a page may put on our screen.
const LABEL_CHARS: usize = 40;
const TEXT_CHARS: usize = 2_000;
const HINT_CHARS: usize = 200;

/// What a frame said, or nothing for anything that isn't one of ours.
#[derive(Clone, Debug, PartialEq)]
pub enum BlockEvent {
    Ready,
    Height(i64),
    State { state: Map<String, Value>, used: bool },
    Draw { name: String, options: Vec<String> },
    Draft { text: String, label: String, ready: bool, hint: String },
    Error { message: String },
}

/// A mark on a poll.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PollVote {
    pub user_id: String,
    pub option: i64,
}

/// A poll, as the conversation holds it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Poll {
    pub votes: Vec<PollVote>,
    pub people: i64,
    pub closed_at: Option<i64>,
    pub closes_at: i64,
}

/// One of a poll's options with who marked it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PollTally {
    pub option: i64,
    pub label: String,
    pub voters: Vec<String>,
    pub share: f64,
}

/// A value's name, as the server takes it.
pub fn valid_state_key(name: &str) -> bool {
    let length = name.chars().count();
    if length == 0 || length > 64 {
        return false;
    }
    let mut chars = name.chars();
    let first = chars.next().unwrap_or(' ');
    if !(first.is_ascii_alphabetic() || first == '_') {
        return false;
    }
    chars.all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '-')
}

/// Words on a line, cut: what a page may put on our screen.
fn text_within(value: Option<&Value>, max: usize) -> String {
    let Some(text) = value.and_then(Value::as_str) else { return String::new() };
    text.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(max).collect()
}

fn option_text(value: &Value) -> String {
    match value {
        Value::String(text) => text.chars().take(DRAW_OPTION_CHARS).collect(),
        Value::Number(number) => number.to_string(),
        Value::Bool(flag) => flag.to_string(),
        _ => String::new(),
    }
}

/// What a frame said, or nothing for anything that isn't one of ours.
pub fn block_event(raw: &str) -> Option<BlockEvent> {
    let value: Value = serde_json::from_str(raw).ok()?;
    let event = value.as_object()?;
    if event.get("agentes").and_then(Value::as_i64) != Some(1) {
        return None;
    }
    match event.get("type")?.as_str()? {
        "ready" => Some(BlockEvent::Ready),
        "height" => {
            let height = event.get("height").and_then(Value::as_f64).filter(|height| *height >= 0.0)?;
            Some(BlockEvent::Height(height.ceil().min(MAX_HEIGHT) as i64))
        }
        "state" => {
            let state = event.get("state")?.as_object()?;
            Some(BlockEvent::State {
                state: state.clone(),
                used: event.get("used").and_then(Value::as_bool) == Some(true),
            })
        }
        "draw" => {
            // A page drawing as it opens would draw again for everyone who opens it.
            if event.get("used").and_then(Value::as_bool) != Some(true) {
                return None;
            }
            let name = event.get("name")?.as_str()?;
            if !valid_state_key(name) {
                return None;
            }
            let options: Vec<String> = event
                .get("options")
                .and_then(Value::as_array)
                .map(|options| options.iter().map(option_text).collect())
                .unwrap_or_default();
            if options.len() < 2 || options.len() > DRAW_OPTIONS {
                return None;
            }
            Some(BlockEvent::Draw { name: name.to_owned(), options })
        }
        "draft" => {
            let label = text_within(event.get("label"), LABEL_CHARS);
            if label.is_empty() {
                return None;
            }
            let text = text_within(event.get("text"), TEXT_CHARS);
            Some(BlockEvent::Draft {
                ready: event.get("ready").and_then(Value::as_bool) == Some(true) && !text.is_empty(),
                hint: text_within(event.get("hint"), HINT_CHARS),
                text,
                label,
            })
        }
        "error" => Some(BlockEvent::Error { message: text_within(event.get("message"), HINT_CHARS) }),
        _ => None,
    }
}

/// The boot state as a script reads it, never closing its own script tag.
pub fn boot_json(value: &Value) -> String {
    serde_json::to_string(value).unwrap_or_default().replace('<', "\\u003c")
}

/// A poll's options with who marked each.
pub fn poll_tally(options: &[String], poll: &Poll) -> Vec<PollTally> {
    options
        .iter()
        .enumerate()
        .map(|(option, label)| {
            let voters: Vec<String> = poll
                .votes
                .iter()
                .filter(|vote| vote.option == option as i64)
                .map(|vote| vote.user_id.clone())
                .collect();
            let share = if poll.people > 0 { voters.len() as f64 / poll.people as f64 } else { 0.0 };
            PollTally { option: option as i64, label: label.clone(), voters, share }
        })
        .collect()
}

/// How many people answered.
pub fn poll_answered(poll: &Poll) -> i64 {
    let mut users: Vec<&str> = poll.votes.iter().map(|vote| vote.user_id.as_str()).collect();
    users.sort_unstable();
    users.dedup();
    users.len() as i64
}

/// Whether it still takes answers.
pub fn poll_is_open(poll: &Poll, now: i64) -> bool {
    poll.closed_at.is_none() && poll.closes_at > now
}

/// The viewer's marks after tapping an option.
pub fn poll_toggle(poll: &Poll, user_id: &str, option: i64, multiple: bool) -> Vec<i64> {
    let mine: Vec<i64> = poll.votes.iter().filter(|vote| vote.user_id == user_id).map(|vote| vote.option).collect();
    if mine.contains(&option) {
        return mine.into_iter().filter(|chosen| *chosen != option).collect();
    }
    if multiple {
        let mut out = mine;
        out.push(option);
        out
    } else {
        vec![option]
    }
}

/// The values a page holds that the shared state doesn't: what to send so everyone sees them.
pub fn state_changes(local: &Map<String, Value>, shared: &Map<String, Value>) -> Option<Value> {
    let mut out = Map::new();
    for (key, value) in local {
        if !valid_state_key(key) || value.is_null() {
            continue;
        }
        if shared.get(key) != Some(value) {
            out.insert(key.clone(), value.clone());
        }
    }
    if out.is_empty() { None } else { Some(Value::Object(out)) }
}

/// What a running page is told when the shared state moves: never the values under the person's finger.
pub fn state_for_page(state: &Map<String, Value>, pending: &[String]) -> Value {
    let mut out = Map::new();
    for (key, value) in state {
        if !pending.contains(key) {
            out.insert(key.clone(), value.clone());
        }
    }
    Value::Object(out)
}

/// The step for an attempt (0-based): 1 s, 2 s, 4 s… up to the cap.
pub fn reconnect_step(attempt: i64, base: i64, cap: i64) -> i64 {
    let doublings = attempt.clamp(0, 30) as u32;
    base.saturating_mul(1_i64 << doublings).min(cap)
}

/// A random wait in [0, step): full jitter, so clients a restart dropped together don't come back in a wave.
pub fn reconnect_delay(attempt: i64, random: f64, step: i64) -> i64 {
    (random.clamp(0.0, 1.0) * step as f64).floor() as i64
}

/// The wait after a server asked for at least that long: never sooner, spread over another as long (or the step).
pub fn wait_after_retry_hint(retry_after_ms: i64, step: i64, random: f64) -> i64 {
    retry_after_ms + (random.clamp(0.0, 1.0) * step.max(retry_after_ms) as f64).floor() as i64
}

/// A close reason that asks the client to wait that long before it dials again.
pub fn retry_after_reason(seconds: f64, why: &str) -> String {
    format!("{why}; retry-after={}", seconds.round() as i64)
}

/// The wait a close reason asks for, in ms, at most the longest reconnect step.
pub fn retry_after_from_reason(reason: &str) -> Option<i64> {
    let at = reason.find("retry-after=")? + "retry-after=".len();
    let digits: String = reason[at..].chars().take_while(|ch| ch.is_ascii_digit()).take(5).collect();
    if digits.is_empty() {
        return None;
    }
    let seconds: i64 = digits.parse().ok()?;
    Some((seconds * 1_000).min(RECONNECT_CAP_MS))
}

fn event_json(event: &BlockEvent) -> Value {
    let mut out = json!({
        "type": "",
        "height": Value::Null,
        "used": Value::Null,
        "state": Value::Null,
        "name": Value::Null,
        "options": Value::Null,
        "text": Value::Null,
        "label": Value::Null,
        "ready": Value::Null,
        "hint": Value::Null,
        "message": Value::Null,
    });
    let object = match out.as_object_mut() {
        Some(object) => object,
        None => return out,
    };
    match event {
        BlockEvent::Ready => object.insert("type".to_owned(), json!("ready")),
        BlockEvent::Height(height) => {
            object.insert("type".to_owned(), json!("height"));
            object.insert("height".to_owned(), json!(height));
            None
        }
        BlockEvent::State { state, used } => {
            object.insert("type".to_owned(), json!("state"));
            object.insert("used".to_owned(), json!(used));
            object.insert("state".to_owned(), Value::Object(state.clone()));
            None
        }
        BlockEvent::Draw { name, options } => {
            object.insert("type".to_owned(), json!("draw"));
            object.insert("name".to_owned(), json!(name));
            object.insert("options".to_owned(), json!(options));
            None
        }
        BlockEvent::Draft { text, label, ready, hint } => {
            object.insert("type".to_owned(), json!("draft"));
            object.insert("text".to_owned(), json!(text));
            object.insert("label".to_owned(), json!(label));
            object.insert("ready".to_owned(), json!(ready));
            object.insert("hint".to_owned(), json!(hint));
            None
        }
        BlockEvent::Error { message } => {
            object.insert("type".to_owned(), json!("error"));
            object.insert("message".to_owned(), json!(message));
            None
        }
    };
    out
}

/// The state the card reads.
pub fn view() -> Value {
    let poll = Poll {
        votes: vec![
            PollVote { user_id: "u1".to_owned(), option: 0 },
            PollVote { user_id: "u2".to_owned(), option: 0 },
            PollVote { user_id: "u3".to_owned(), option: 1 },
        ],
        people: 4,
        closed_at: None,
        closes_at: 1_000,
    };
    let options = vec!["Ship it".to_owned(), "Wait".to_owned()];
    let tallies = poll_tally(&options, &poll);
    let mut local = Map::new();
    local.insert("draft".to_owned(), json!("hi"));
    local.insert("sent".to_owned(), json!(true));
    local.insert("bad key!".to_owned(), json!(1));
    local.insert("empty".to_owned(), Value::Null);
    let mut shared = Map::new();
    shared.insert("draft".to_owned(), json!("hi"));
    let mut state = Map::new();
    state.insert("draft".to_owned(), json!("hi"));
    state.insert("sent".to_owned(), json!(false));
    let boot = json!({ "theme": "dark", "labels": { "send": "<Send>" } });
    let ready = block_event(r#"{"agentes":1,"type":"ready"}"#);
    let height = block_event(r#"{"agentes":1,"type":"height","height":123.2}"#);
    let draft =
        block_event(r#"{"agentes":1,"type":"draft","label":"Send","text":"  hi   there ","ready":true,"hint":"once"}"#);
    let draw = block_event(r#"{"agentes":1,"type":"draw","name":"pick","options":["a","b"],"used":true}"#);
    let changes = state_changes(&local, &shared);
    let changes_keys: Vec<String> =
        changes.as_ref().and_then(Value::as_object).map(|object| object.keys().cloned().collect()).unwrap_or_default();
    let page = state_for_page(&state, &["sent".to_owned()]);
    let page_keys: Vec<String> = page.as_object().map(|object| object.keys().cloned().collect()).unwrap_or_default();
    json!({
        "headline": format!("{} options · {} answered", tallies.len(), poll_answered(&poll)),
        "tone": "accent",
        "icon": "rectangle.3.group",
        "viewport": BLOCK_VIEWPORT,
        "settle": DRAFT_SETTLE_MS,
        "events": {
            "ready": ready.as_ref().map(event_json),
            "height": height.as_ref().map(event_json),
            "draft": draft.as_ref().map(event_json),
            "draw": draw.as_ref().map(event_json),
            "foreign": block_event(r#"{"agentes":2,"type":"ready"}"#).as_ref().map(event_json),
            "notJson": block_event("nope").is_none(),
            "drawUnused": block_event(r#"{"agentes":1,"type":"draw","name":"pick","options":["a","b"]}"#).is_none(),
        },
        "poll": {
            "options": options,
            "tallies": tallies.iter().map(|tally| json!({
                "option": tally.option,
                "label": tally.label,
                "voters": tally.voters,
                "share": tally.share,
            })).collect::<Vec<_>>(),
            "answered": poll_answered(&poll),
            "open": poll_is_open(&poll, 500),
            "closed": poll_is_open(&poll, 2_000),
            "toggled": poll_toggle(&poll, "u1", 1, false),
            "multiple": poll_toggle(&poll, "u1", 1, true),
            "removed": poll_toggle(&poll, "u1", 0, true),
        },
        "state": {
            "changes": changes,
            "same": state_changes(&shared, &shared),
            "page": page,
            "changesKeys": changes_keys,
            "pageKeys": page_keys,
        },
        "backoff": {
            "step0": reconnect_step(0, RECONNECT_BASE_MS, RECONNECT_CAP_MS),
            "step4": reconnect_step(4, RECONNECT_BASE_MS, RECONNECT_CAP_MS),
            "capped": reconnect_step(30, RECONNECT_BASE_MS, RECONNECT_CAP_MS),
            "delay": reconnect_delay(3, 0.5, 8_000),
            "hinted": wait_after_retry_hint(1_000, 5_000, 0.5),
            "reason": retry_after_reason(12.4, "busy"),
            "parsed": retry_after_from_reason("busy; retry-after=12"),
            "none": retry_after_from_reason("busy"),
            "healthy": RECONNECT_HEALTHY_MS,
        },
        "boot": { "script": boot_json(&boot), "escaped": !boot_json(&boot).contains('<') },
        "line": format!("{} · {}", poll_answered(&poll), reconnect_step(4, RECONNECT_BASE_MS, RECONNECT_CAP_MS)),
        "summary": [
            { "key": "options", "value": tallies.len().to_string() },
            { "key": "answered", "value": poll_answered(&poll).to_string() },
            { "key": "step", "value": reconnect_step(4, RECONNECT_BASE_MS, RECONNECT_CAP_MS).to_string() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn poll() -> Poll {
        Poll {
            votes: vec![
                PollVote { user_id: "u1".to_owned(), option: 0 },
                PollVote { user_id: "u2".to_owned(), option: 0 },
                PollVote { user_id: "u3".to_owned(), option: 1 },
            ],
            people: 4,
            closed_at: None,
            closes_at: 1_000,
        }
    }

    #[test]
    fn the_events() {
        assert_eq!(block_event(r#"{"agentes":1,"type":"ready"}"#), Some(BlockEvent::Ready));
        assert_eq!(block_event(r#"{"agentes":1,"type":"height","height":123.2}"#), Some(BlockEvent::Height(124)));
        assert_eq!(block_event(r#"{"agentes":1,"type":"height","height":-1}"#), None);
        assert_eq!(block_event(r#"{"agentes":1,"type":"height","height":99999}"#), Some(BlockEvent::Height(20_000)));
        // a value's state
        let state = block_event(r#"{"agentes":1,"type":"state","state":{"a":1},"used":true}"#);
        match state {
            Some(BlockEvent::State { state, used }) => {
                assert_eq!(state.get("a"), Some(&json!(1)));
                assert!(used);
            }
            other => panic!("unexpected: {other:?}"),
        }
        // a draw only after the person touched the page, with a name the server takes
        assert!(block_event(r#"{"agentes":1,"type":"draw","name":"pick","options":["a","b"],"used":true}"#).is_some());
        assert_eq!(block_event(r#"{"agentes":1,"type":"draw","name":"pick","options":["a","b"]}"#), None);
        assert_eq!(block_event(r#"{"agentes":1,"type":"draw","name":"1x","options":["a","b"],"used":true}"#), None);
        assert_eq!(block_event(r#"{"agentes":1,"type":"draw","name":"pick","options":["a"],"used":true}"#), None);
        // a draft: trimmed and collapsed, its label required, ready only with words
        let draft = block_event(
            r#"{"agentes":1,"type":"draft","label":"  Send  ","text":"  hi   there ","ready":true,"hint":" once "}"#,
        );
        assert_eq!(
            draft,
            Some(BlockEvent::Draft {
                text: "hi there".to_owned(),
                label: "Send".to_owned(),
                ready: true,
                hint: "once".to_owned(),
            })
        );
        let empty = block_event(r#"{"agentes":1,"type":"draft","label":"Send","text":"  ","ready":true}"#);
        assert_eq!(
            empty,
            Some(BlockEvent::Draft {
                text: String::new(),
                label: "Send".to_owned(),
                ready: false,
                hint: String::new(),
            })
        );
        assert_eq!(block_event(r#"{"agentes":1,"type":"draft","text":"x"}"#), None);
        assert_eq!(
            block_event(r#"{"agentes":1,"type":"error","message":"  boom  "}"#),
            Some(BlockEvent::Error { message: "boom".to_owned() })
        );
        // anything that isn't ours
        assert_eq!(block_event(r#"{"agentes":2,"type":"ready"}"#), None);
        assert_eq!(block_event(r#"{"agentes":1,"type":"nope"}"#), None);
        assert_eq!(block_event("nope"), None);
        assert_eq!(block_event("[1]"), None);
        // a value's name
        assert!(valid_state_key("pick"));
        assert!(valid_state_key("_a-1"));
        assert!(!valid_state_key("1a"));
        assert!(!valid_state_key("a b"));
        assert!(!valid_state_key(&"a".repeat(65)));
        // the boot script never closes its tag
        let boot = boot_json(&json!({ "label": "</script>" }));
        assert!(!boot.contains('<'));
        assert!(boot.contains("\\u003c"));
    }

    #[test]
    fn the_poll() {
        let options = vec!["Ship it".to_owned(), "Wait".to_owned()];
        let tallies = poll_tally(&options, &poll());
        assert_eq!(tallies.len(), 2);
        assert_eq!(tallies[0].label, "Ship it");
        assert_eq!(tallies[0].voters, ["u1", "u2"]);
        assert_eq!(tallies[0].share, 0.5);
        assert_eq!(tallies[1].voters, ["u3"]);
        assert_eq!(tallies[1].share, 0.25);
        let lonely = Poll { people: 0, ..poll() };
        assert_eq!(poll_tally(&options, &lonely)[0].share, 0.0);
        // how many answered, and whether it is open
        assert_eq!(poll_answered(&poll()), 3);
        assert!(poll_is_open(&poll(), 500));
        assert!(!poll_is_open(&poll(), 2_000));
        let closed = Poll { closed_at: Some(400), ..poll() };
        assert!(!poll_is_open(&closed, 500));
        // the viewer's marks after a tap
        assert_eq!(poll_toggle(&poll(), "u1", 1, false), [1]);
        assert_eq!(poll_toggle(&poll(), "u1", 1, true), [0, 1]);
        assert_eq!(poll_toggle(&poll(), "u1", 0, true), []);
        assert_eq!(poll_toggle(&poll(), "u2", 1, false), [1]);
        assert_eq!(poll_toggle(&poll(), "u9", 0, false), [0]);
    }

    #[test]
    fn the_state() {
        let mut local = Map::new();
        local.insert("draft".to_owned(), json!("hi"));
        local.insert("sent".to_owned(), json!(true));
        local.insert("bad key!".to_owned(), json!(1));
        local.insert("empty".to_owned(), Value::Null);
        let mut shared = Map::new();
        shared.insert("draft".to_owned(), json!("hi"));
        let changes = state_changes(&local, &shared).unwrap_or_default();
        assert_eq!(changes, json!({ "sent": true }));
        assert_eq!(state_changes(&shared, &shared), None);
        // the state a page is told, never what the person is changing
        let mut state = Map::new();
        state.insert("draft".to_owned(), json!("hi"));
        state.insert("sent".to_owned(), json!(false));
        assert_eq!(state_for_page(&state, &["sent".to_owned()]), json!({ "draft": "hi" }));
        assert_eq!(state_for_page(&state, &[]), json!({ "draft": "hi", "sent": false }));
    }

    #[test]
    fn the_backoff() {
        // 1 s, 2 s, 4 s… up to the cap
        assert_eq!(reconnect_step(0, RECONNECT_BASE_MS, RECONNECT_CAP_MS), 1_000);
        assert_eq!(reconnect_step(4, RECONNECT_BASE_MS, RECONNECT_CAP_MS), 16_000);
        assert_eq!(reconnect_step(30, RECONNECT_BASE_MS, RECONNECT_CAP_MS), 60_000);
        assert_eq!(reconnect_step(-3, RECONNECT_BASE_MS, RECONNECT_CAP_MS), 1_000);
        assert_eq!(reconnect_step(9, RECONNECT_BASE_MS, RECONNECT_CAP_MS), 60_000);
        // full jitter
        assert_eq!(reconnect_delay(3, 0.5, 8_000), 4_000);
        assert_eq!(reconnect_delay(3, 0.0, 8_000), 0);
        assert_eq!(reconnect_delay(3, 1.0, 8_000), 8_000);
        // a server's hint: never sooner, spread over another as long
        assert_eq!(wait_after_retry_hint(1_000, 5_000, 0.5), 3_500);
        assert_eq!(wait_after_retry_hint(10_000, 2_000, 0.5), 15_000);
        assert_eq!(wait_after_retry_hint(1_000, 5_000, 0.0), 1_000);
        // the hint in a close reason
        assert_eq!(retry_after_reason(12.4, "busy"), "busy; retry-after=12");
        assert_eq!(retry_after_reason(0.0, "wait"), "wait; retry-after=0");
        assert_eq!(retry_after_from_reason("busy; retry-after=12"), Some(12_000));
        assert_eq!(retry_after_from_reason("busy; retry-after=999"), Some(60_000));
        assert_eq!(retry_after_from_reason("busy"), None);
        assert_eq!(retry_after_from_reason("busy; retry-after="), None);
        assert_eq!(retry_after_from_reason("busy; retry-after=abc"), None);
    }

    #[test]
    fn the_state_card() {
        let state = view();
        assert_eq!(state["events"]["ready"]["type"], "ready");
        assert_eq!(state["events"]["height"]["height"], 124);
        assert_eq!(state["events"]["draft"]["text"], "hi there");
        assert_eq!(state["events"]["draw"]["name"], "pick");
        assert_eq!(state["events"]["foreign"], null);
        assert_eq!(state["events"]["notJson"], true);
        assert_eq!(state["events"]["drawUnused"], true);
        assert_eq!(state["poll"]["tallies"][0]["voters"], json!(["u1", "u2"]));
        assert_eq!(state["poll"]["answered"], 3);
        assert_eq!(state["poll"]["open"], true);
        assert_eq!(state["poll"]["closed"], false);
        assert_eq!(state["poll"]["toggled"], json!([1]));
        assert_eq!(state["poll"]["multiple"], json!([0, 1]));
        assert_eq!(state["poll"]["removed"], json!([]));
        assert_eq!(state["state"]["changes"], json!({ "sent": true }));
        assert_eq!(state["state"]["same"], null);
        assert_eq!(state["state"]["page"], json!({ "draft": "hi" }));
        assert_eq!(state["backoff"]["step4"], 16_000);
        assert_eq!(state["backoff"]["capped"], 60_000);
        assert_eq!(state["backoff"]["delay"], 4_000);
        assert_eq!(state["backoff"]["hinted"], 3_500);
        assert_eq!(state["backoff"]["reason"], "busy; retry-after=12");
        assert_eq!(state["backoff"]["parsed"], 12_000);
        assert_eq!(state["backoff"]["none"], null);
        assert_eq!(state["boot"]["escaped"], true);
        assert_eq!(state["summary"][1]["key"], "answered");
    }
}
