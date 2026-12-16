#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `apps/mobile/src/features/chat/logic.ts` (Apache 2.0): a conversation's
//! pure rules — a row's insets, the words' sizes, when a message groups under the one before, reaction pills, pins,
//! the slash commands, a thread's title from its first message, and a table's columns.
//!
//! A row with no face starts its body at its own padding; where rows show no face, a quiet line starts there too. The
//! same author again within five minutes drops the row's name and avatar. `+1` / `-1` are stored by name and drawn as
//! thumbs. A pin opens here when it lives in this timeline, else where it does. Only `botInsights` uses this.
//!
//! `bdots_markdown` reads Markdown; `bdots_message_receipts` reads a message's receipt; this is the row around it.

use serde_json::{Value, json};

/// A message row's side inset.
pub const MSG_INSET: f64 = 14.0;

/// A message row's avatar column.
pub const MSG_AVATAR: f64 = 34.0;

/// The gap from an avatar to the words.
pub const MSG_GAP: f64 = 12.0;

/// Where a message's words start.
pub const MSG_TEXT: f64 = MSG_INSET + MSG_AVATAR + MSG_GAP;

/// The same author again within this groups under the message before.
pub const GROUP_WINDOW_MS: i64 = 5 * 60_000;

/// The widest a table's column gets at the default text size.
pub const TABLE_COL_MAX: f64 = 280.0;

/// The narrowest a column gets.
pub const TABLE_COL_MIN: f64 = 32.0;

/// A row's look.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RowLook {
    /// `left`, `comfortable`, `bubbles` or `compact`.
    pub style: &'static str,
    /// False in a DM whose sides say who spoke.
    pub faces: bool,
}

/// A reaction on a message.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Reaction {
    pub reaction: String,
    pub user_ids: Vec<String>,
    pub agent_ids: Vec<String>,
}

/// Where tapping a pin goes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PinTarget {
    Here(String),
    Open(Option<String>, String),
}

/// The slash commands (English identifiers in every language).
const SLASH_COMMANDS: &[&str] = &["mission", "summary", "remind", "plan", "pause", "resume", "stop"];

/// How far a row's body stands in from the conversation's edges, at each end.
pub fn row_body_inset(look: RowLook) -> (f64, f64) {
    let (left, right) = match look.style {
        "bubbles" => (48.0, 60.0),
        "compact" => (MSG_INSET + 18.0 + 6.0, 12.0),
        _ => (MSG_TEXT, 16.0),
    };
    if look.faces { (left, right) } else { (if look.style == "bubbles" { 16.0 } else { MSG_INSET }, right) }
}

/// Where a quiet row starts: on the words, or where the rows show no face, at their bodies' start.
pub fn quiet_inset(look: RowLook) -> f64 {
    if look.faces { MSG_TEXT } else { row_body_inset(look).0 }
}

/// The name over a message, one point under the words.
pub fn chat_name_of(text: (f64, f64)) -> (f64, f64) {
    (text.0 - 1.0, text.1 - 2.0)
}

/// The time beside the name: two points under the words, never under 11.
pub fn chat_time_of(text: (f64, f64)) -> (f64, f64) {
    ((text.0 - 2.0).max(11.0), text.1 - 2.0)
}

/// Code's size: two points under the words, one under the line.
pub fn chat_code_of(text: (f64, f64)) -> (f64, f64) {
    (text.0 - 2.0, text.1 - 1.0)
}

/// A table's cell: its own size moved by as many points as the step moves the words.
pub fn chat_cell_of(cell: Option<(f64, f64)>, text: (f64, f64)) -> (f64, f64) {
    let by = text.0 - 17.0;
    let (font, line) = cell.unwrap_or(text);
    (font + by, line + (by * 1.4).round())
}

/// Same author again within five minutes, nothing special in between: the row drops its name and avatar.
pub fn groups_with(prev: Option<(&str, &str, i64)>, next: (&str, &str, i64)) -> bool {
    let Some((prev_type, prev_id, prev_at)) = prev else { return false };
    let (kind, id, at) = next;
    prev_type == kind && prev_id == id && at - prev_at >= 0 && at - prev_at < GROUP_WINDOW_MS
}

/// A message's key in a list: its client copy's while it is on its way.
pub fn message_key(id: &str, client_id: Option<&str>) -> String {
    client_id.map_or_else(|| id.to_owned(), |client| format!("c:{client}"))
}

/// Whether a value reads as true.
fn truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(flag) => *flag,
        Value::Number(number) => number.as_f64().is_some_and(|number| number != 0.0),
        Value::String(text) => !text.is_empty(),
        Value::Array(items) => !items.is_empty(),
        Value::Object(object) => !object.is_empty(),
    }
}

/// A message that stands on its own (cards, consultations): nothing groups under it and it never groups.
pub fn stands_alone(meta: &Value) -> bool {
    const KEYS: &[&str] = &[
        "approvalId",
        "missionPlan",
        "missionReview",
        "missionDecision",
        "missionSetup",
        "missionStart",
        "missionLink",
        "threadStart",
        "issueWork",
        "issueTaken",
        "question",
        "secretRequest",
        "consultations",
        "eventLine",
    ];
    KEYS.iter().any(|key| meta.get(*key).is_some_and(truthy))
}

/// What a reaction is drawn as: `+1` and `-1` are stored by name.
pub fn reaction_emoji(reaction: &str) -> String {
    match reaction {
        "+1" => "👍".to_owned(),
        "-1" => "👎".to_owned(),
        other => other.to_owned(),
    }
}

/// What to send for an emoji: 👍 and 👎 go by name.
pub fn reaction_name(emoji: &str) -> String {
    match emoji {
        "👍" => "+1".to_owned(),
        "👎" => "-1".to_owned(),
        other => other.to_owned(),
    }
}

/// The pills under a message: `(reaction, emoji, people, agents, mine)`.
pub fn reaction_pills(reactions: &[Reaction], me: Option<&str>) -> Vec<(String, String, usize, usize, bool)> {
    reactions
        .iter()
        .map(|reaction| {
            (
                reaction.reaction.clone(),
                reaction_emoji(&reaction.reaction),
                reaction.user_ids.len(),
                reaction.agent_ids.len(),
                me.is_some_and(|me| reaction.user_ids.iter().any(|user| user == me)),
            )
        })
        .filter(|(_, _, people, agents, _)| *people > 0 || *agents > 0)
        .collect()
}

/// "Pinned": one entry per message, the latest pin first.
pub fn order_pins(pins: &[(String, Option<String>, i64, i64)]) -> Vec<(String, Option<String>, i64, i64)> {
    let mut latest: Vec<(String, Option<String>, i64, i64)> = Vec::new();
    for pin in pins {
        match latest.iter_mut().find(|had| had.0 == pin.0) {
            Some(had) if had.2 < pin.2 => *had = pin.clone(),
            Some(_) => {}
            None => latest.push(pin.clone()),
        }
    }
    latest.sort_by(|left, right| right.2.cmp(&left.2).then_with(|| right.3.cmp(&left.3)));
    latest
}

/// Where tapping a pin goes: here when it lives in this timeline, else where it does.
pub fn pin_target(message_id: &str, pin_thread: Option<&str>, thread_id: Option<&str>) -> PinTarget {
    let here = match thread_id {
        Some(thread) => pin_thread == Some(thread) || message_id == thread,
        None => pin_thread.is_none(),
    };
    if here {
        PinTarget::Here(message_id.to_owned())
    } else {
        PinTarget::Open(pin_thread.map(str::to_owned), message_id.to_owned())
    }
}

/// A slash command at the start of a message, and its argument.
pub fn parse_slash(text: &str) -> Option<(String, String)> {
    let trimmed = text.trim();
    let rest = trimmed.strip_prefix('/')?;
    let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
    let command = &rest[..end];
    if command.is_empty() || !command.chars().all(|ch| ch.is_ascii_lowercase()) {
        return None;
    }
    if !SLASH_COMMANDS.contains(&command) {
        return None;
    }
    Some((command.to_owned(), rest[end..].trim().to_owned()))
}

/// The title of a new thread from the message it starts at: its first words.
pub fn thread_title_from(body: &str, words: usize) -> String {
    let text = crate::bdots_markdown::plain_line(body, usize::MAX);
    let cut = text.split_whitespace().take(words.max(1)).collect::<Vec<_>>().join(" ");
    cut.trim_end_matches(['.', ',', ':', ';', '!', '?']).to_owned()
}

/// A table's column widths from its cells' characters, its measured columns and the text size.
pub fn table_column_widths(
    header_chars: &[usize],
    rows_chars: &[Vec<usize>],
    drawn: &[f64],
    font_scale: f64,
) -> Vec<f64> {
    let scale = font_scale.clamp(1.0, 2.0);
    let max = TABLE_COL_MAX * scale;
    header_chars
        .iter()
        .enumerate()
        .map(|(col, header)| {
            let widest = rows_chars.iter().filter_map(|row| row.get(col).copied()).fold(*header, usize::max);
            let guess = widest as f64 * 8.6 * scale + 24.0;
            let natural = drawn.get(col).copied().filter(|drawn| *drawn > 0.0).unwrap_or(guess);
            max.min(TABLE_COL_MIN.max(natural.ceil() + 1.0))
        })
        .collect()
}

/// What a horizontally paged table hides at its sides.
pub fn table_hidden(x: f64, frame: f64, total: f64) -> (bool, bool) {
    (x > 1.0, frame > 0.0 && x + frame < total - 1.0)
}

/// What seeing the end of a conversation marks read: its thread, or the channel.
pub fn read_mark(channel_id: &str, thread_id: Option<&str>) -> (String, String) {
    match thread_id {
        Some(thread) => ("thread".to_owned(), thread.to_owned()),
        None => ("channel".to_owned(), channel_id.to_owned()),
    }
}

/// The state the card reads.
pub fn view() -> Value {
    let look = RowLook { style: "compact", faces: true };
    let fake = RowLook { style: "bubbles", faces: false };
    let text = (17.0, 24.0);
    let pills = reaction_pills(
        &[
            Reaction { reaction: "+1".to_owned(), user_ids: vec!["me".to_owned()], agent_ids: vec![] },
            Reaction { reaction: "🎉".to_owned(), user_ids: vec![], agent_ids: vec!["atlas".to_owned()] },
            Reaction { reaction: "👀".to_owned(), user_ids: vec![], agent_ids: vec![] },
        ],
        Some("me"),
    );
    let pins = vec![
        ("m1".to_owned(), None, 10, 100),
        ("m2".to_owned(), Some("t1".to_owned()), 30, 90),
        ("m1".to_owned(), Some("t1".to_owned()), 20, 110),
    ];
    let ordered = order_pins(&pins);
    let target = pin_target("m2", Some("t1"), Some("t1"));
    let slash = parse_slash("/remind 10m check the oven");
    let widths = table_column_widths(&[3, 5], &[vec![10, 2], vec![4, 8]], &[0.0, 0.0], 1.0);
    json!({
        "headline": format!("{} · {:.0}", look.style, text.0),
        "tone": if look.faces { "accent" } else { "secondary" },
        "icon": "bubble.left",
        "insets": {
            "left": row_body_inset(RowLook { style: "left", faces: true }).0,
            "bubbles": row_body_inset(fake),
            "quiet": quiet_inset(look),
            "bare": row_body_inset(fake).0,
        },
        "text": { "name": chat_name_of(text), "time": chat_time_of(text), "code": chat_code_of(text), "cell": chat_cell_of(Some((15.0, 21.0)), text) },
        "grouped": groups_with(Some(("agent", "atlas", 0)), ("agent", "atlas", 60_000)),
        "apart": groups_with(Some(("agent", "atlas", 0)), ("agent", "atlas", 600_000)),
        "key": message_key("m1", Some("c1")),
        "alone": stands_alone(&json!({ "missionPlan": { "id": "x" } })),
        "plain": stands_alone(&json!({})),
        "pills": pills.iter().map(|(reaction, emoji, people, agents, mine)| json!({
            "reaction": reaction, "emoji": emoji, "people": people, "agents": agents, "mine": mine,
        })).collect::<Vec<_>>(),
        "emoji": reaction_emoji("-1"),
        "name": reaction_name("👍"),
        "pins": ordered.iter().map(|(id, thread, pinned, created)| json!({
            "id": id, "thread": thread, "pinned": pinned, "created": created,
        })).collect::<Vec<_>>(),
        "target": match &target {
            PinTarget::Here(id) => json!({ "kind": "here", "id": id }),
            PinTarget::Open(thread, id) => json!({ "kind": "open", "thread": thread, "id": id }),
        },
        "slash": slash.as_ref().map(|(command, arg)| json!({ "command": command, "arg": arg })),
        "title": thread_title_from("**Fix** the bug, then ship.", 3),
        "widths": widths,
        "hidden": table_hidden(10.0, 300.0, 400.0),
        "mark": read_mark("c1", Some("t1")),
        "window": GROUP_WINDOW_MS,
        "line": format!("{} pills · {} pins", pills.len(), ordered.len()),
        "summary": [
            { "key": "pills", "value": pills.len().to_string() },
            { "key": "pins", "value": ordered.len().to_string() },
            { "key": "columns", "value": widths.len().to_string() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants() {
        assert_eq!((MSG_INSET, MSG_AVATAR, MSG_GAP), (14.0, 34.0, 12.0));
        assert_eq!(MSG_TEXT, 60.0);
        assert_eq!(GROUP_WINDOW_MS, 300_000);
        assert_eq!((TABLE_COL_MAX, TABLE_COL_MIN), (280.0, 32.0));
    }

    #[test]
    fn the_rows_insets() {
        let faces = RowLook { style: "left", faces: true };
        assert_eq!(row_body_inset(faces), (60.0, 16.0));
        // no face: at the rows' own padding
        let bare = RowLook { style: "left", faces: false };
        assert_eq!(row_body_inset(bare), (14.0, 16.0));
        // bubbles keep their own edge
        let bubbles = RowLook { style: "bubbles", faces: false };
        assert_eq!(row_body_inset(bubbles), (16.0, 60.0));
        let compact = RowLook { style: "compact", faces: true };
        assert_eq!(row_body_inset(compact), (38.0, 12.0));
        assert_eq!(quiet_inset(faces), 60.0);
        assert_eq!(quiet_inset(bare), 14.0);
    }

    #[test]
    fn the_words_sizes() {
        let text = (17.0, 24.0);
        assert_eq!(chat_name_of(text), (16.0, 22.0));
        assert_eq!(chat_time_of(text), (15.0, 22.0));
        // never under 11
        assert_eq!(chat_time_of((12.0, 18.0)).0, 11.0);
        assert_eq!(chat_code_of(text), (15.0, 23.0));
        // a step larger grows a cell with the words
        assert_eq!(chat_cell_of(Some((15.0, 21.0)), (19.0, 27.0)), (17.0, 24.0));
        // nothing of its own: the words' size, moved
        assert_eq!(chat_cell_of(None, text), (17.0, 24.0));
    }

    #[test]
    fn the_grouping() {
        assert!(groups_with(Some(("agent", "atlas", 1_000)), ("agent", "atlas", 60_000)));
        assert!(!groups_with(Some(("agent", "atlas", 1_000)), ("agent", "atlas", 301_000)));
        assert!(!groups_with(Some(("agent", "atlas", 2_000)), ("agent", "atlas", 1_000)));
        assert!(!groups_with(Some(("agent", "atlas", 0)), ("person", "atlas", 1_000)));
        assert!(!groups_with(None, ("agent", "atlas", 0)));
        assert_eq!(message_key("m1", Some("c1")), "c:c1");
        assert_eq!(message_key("m1", None), "m1");
    }

    #[test]
    fn what_stands_alone() {
        assert!(stands_alone(&json!({ "missionPlan": { "id": "x" } })));
        assert!(stands_alone(&json!({ "approvalId": "a1" })));
        assert!(stands_alone(&json!({ "consultations": [1] })));
        // nothing, or something that reads false
        assert!(!stands_alone(&json!({})));
        assert!(!stands_alone(&json!({ "missionPlan": null })));
        assert!(!stands_alone(&json!({ "threadStart": false })));
        assert!(!stands_alone(&json!({ "question": "" })));
    }

    #[test]
    fn the_reactions() {
        let pills = reaction_pills(
            &[
                Reaction { reaction: "+1".to_owned(), user_ids: vec!["me".to_owned()], agent_ids: vec![] },
                Reaction { reaction: "🎉".to_owned(), user_ids: vec![], agent_ids: vec!["a".to_owned()] },
                Reaction { reaction: "👀".to_owned(), user_ids: vec![], agent_ids: vec![] },
            ],
            Some("me"),
        );
        assert_eq!(pills.len(), 2);
        assert_eq!(pills[0], ("+1".to_owned(), "👍".to_owned(), 1, 0, true));
        assert_eq!(pills[1], ("🎉".to_owned(), "🎉".to_owned(), 0, 1, false));
        // no one on it: no pill
        assert_eq!(reaction_emoji("-1"), "👎");
        assert_eq!(reaction_name("👍"), "+1");
        assert_eq!(reaction_name("🎉"), "🎉");
        assert_eq!(reaction_pills(&[], None).len(), 0);
    }

    #[test]
    fn the_pins() {
        let pins = vec![
            ("m1".to_owned(), None, 10, 100),
            ("m2".to_owned(), Some("t1".to_owned()), 30, 90),
            ("m1".to_owned(), Some("t1".to_owned()), 20, 110),
        ];
        let ordered = order_pins(&pins);
        // one per message, latest pin first
        assert_eq!(ordered.len(), 2);
        assert_eq!(ordered[0].0, "m2");
        assert_eq!(ordered[1].0, "m1");
        assert_eq!(ordered[1].2, 20);
        // the same time: the newer message first
        let ties = order_pins(&[("a".to_owned(), None, 5, 100), ("b".to_owned(), None, 5, 200)]);
        assert_eq!(ties[0].0, "b");
        // where a tap goes
        assert_eq!(pin_target("m1", None, None), PinTarget::Here("m1".to_owned()));
        assert_eq!(pin_target("m2", Some("t1"), Some("t1")), PinTarget::Here("m2".to_owned()));
        assert_eq!(pin_target("m2", Some("t1"), None), PinTarget::Open(Some("t1".to_owned()), "m2".to_owned()));
        // a thread whose id is the message
        assert_eq!(pin_target("t1", None, Some("t1")), PinTarget::Here("t1".to_owned()));
    }

    #[test]
    fn a_slash_command() {
        assert_eq!(
            parse_slash("/remind 10m check the oven").unwrap(),
            ("remind".to_owned(), "10m check the oven".to_owned())
        );
        assert_eq!(parse_slash("  /stop ").unwrap(), ("stop".to_owned(), String::new()));
        assert_eq!(parse_slash("/nope x"), None);
        assert_eq!(parse_slash("hello /stop"), None);
        assert_eq!(parse_slash("/Remind x"), None);
        assert_eq!(parse_slash("/"), None);
    }

    #[test]
    fn a_threads_title() {
        assert_eq!(thread_title_from("**Fix** the bug, then ship.", 3), "Fix the bug");
        assert_eq!(thread_title_from("hello", 6), "hello");
        // the marks go, and the last punctuation
        assert_eq!(thread_title_from("Plan: ship it!", 6), "Plan: ship it");
        assert_eq!(thread_title_from("", 6), "");
    }

    #[test]
    fn a_tables_columns() {
        let widths = table_column_widths(&[3, 5], &[vec![10, 2], vec![4, 8]], &[0.0, 0.0], 1.0);
        // the widest cell of each column, its estimate, plus the padding
        assert_eq!(widths.len(), 2);
        assert!(widths[0] > widths[1] || widths[0] >= 32.0);
        assert!(widths.iter().all(|width| *width >= 32.0 && *width <= 280.0));
        // a measured column wins over the guess
        let widths = table_column_widths(&[3], &[], &[123.4], 1.0);
        assert_eq!(widths[0], 125.0);
        // a narrow one never collapses
        assert_eq!(table_column_widths(&[0], &[], &[0.0], 1.0)[0], 32.0);
        // a larger text size grows the most: the cap doubles with it
        let big = table_column_widths(&[40], &[], &[0.0], 2.0);
        assert_eq!(big[0], 560.0);
        assert_eq!(table_hidden(10.0, 300.0, 400.0), (true, true));
        assert_eq!(table_hidden(0.0, 400.0, 400.0), (false, false));
        assert_eq!(table_hidden(0.0, 0.0, 400.0), (false, false));
    }

    #[test]
    fn the_read_mark() {
        assert_eq!(read_mark("c1", Some("t1")), ("thread".to_owned(), "t1".to_owned()));
        assert_eq!(read_mark("c1", None), ("channel".to_owned(), "c1".to_owned()));
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["insets"]["left"], 60.0);
        assert_eq!(state["insets"]["bubbles"][0], 16.0);
        assert_eq!(state["text"]["name"][0], 16.0);
        assert_eq!(state["grouped"], true);
        assert_eq!(state["apart"], false);
        assert_eq!(state["key"], "c:c1");
        assert_eq!(state["alone"], true);
        assert_eq!(state["plain"], false);
        assert_eq!(state["pills"].as_array().unwrap().len(), 2);
        assert_eq!(state["pins"][0]["id"], "m2");
        assert_eq!(state["target"]["kind"], "here");
        assert_eq!(state["slash"]["command"], "remind");
        assert_eq!(state["title"], "Fix the bug");
        assert_eq!(state["mark"][0], "thread");
        assert_eq!(state["summary"][0]["key"], "pills");
    }
}
