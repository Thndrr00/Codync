#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `lib/timeline.ts` (Apache 2.0): a channel's timeline, in time order.
//!
//! When the server posted a message (its id is a UUIDv7 from the clock) and how long before its post a `createdAt` may
//! sit; the message posted last, and whether one landed after someone last looked; a list with a message added or
//! replaced, and read again from the server keeping my copies still on their way; the channel's timeline (top-level
//! messages plus the loaded thread replies, without duplicates); a row's key; whether the same author writing again
//! within five minutes groups under the previous row; the day a stamp belongs to and its divider key; whether a message
//! already quotes another; the messages not shown (a routine's call, an answered report, an agent-only notice, a
//! settled line); which ones always show their own header; a reply shown away from its root (its root quoted); what a
//! quoted root shows when it has no words; and the rows of the channel (day dividers, grouped messages, approval cards
//! where they were asked, live runs at the end).
//!
//! Reuses `bdots_calendar::days_from_civil` for the stamp's day count. Only `botInsights` uses this.

use std::cmp::Ordering;

use serde_json::{Value, json};

use crate::bdots_calendar::days_from_civil;

/// How far before its post a message's `createdAt` can be: what landed in such a place still reads as new.
pub const PLACE_KEPT_MS: i64 = 10 * 60_000;

/// Same author writing again within this many milliseconds: the row collapses under the previous one.
pub const GROUP_WINDOW_MS: i64 = 5 * 60_000;

/// A message, as its place in the timeline reads it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Message {
    pub id: String,
    /// The id the app gave it while on its way.
    pub client_id: Option<String>,
    /// ISO 8601 in UTC.
    pub created_at: String,
    /// `pending`, `failed`, or nothing once the server has it.
    pub local: Option<String>,
    pub author: Author,
    /// The root it replies in, when it is a thread reply.
    pub thread_id: Option<String>,
    /// The message it quotes, when it quotes one.
    pub reply_to: Option<String>,
    /// A routine's call written as its creator: not shown.
    pub routine_call: bool,
    /// An event line (a notice): always shows its own header.
    pub event_line: bool,
    /// A routine's answer: always shows its own header.
    pub routine_reply: bool,
    /// A return's line, or a mention its message already explains: not shown.
    pub settled: bool,
    /// Already answered by the agent's message: not shown.
    pub answered: bool,
    /// A notice only its agent reads: not shown.
    pub agent_only: bool,
    /// A fast reply while the agent works: shows its header.
    pub talker_reply: bool,
    /// What it carries: `voice`, `image`, `gif`, `file`, or nothing.
    pub media: Option<String>,
    pub body: String,
}

/// Who wrote a message: a person or an agent.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Author {
    /// `person` or `agent`.
    pub kind: String,
    pub id: String,
}

/// An approval card, shown where it was asked.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Approval {
    pub id: String,
    pub created_at: String,
}

/// An agent run still going, shown at the end.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LiveRun {
    pub run_id: String,
}

/// What a reply shown away from its root quotes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Context {
    pub message_id: String,
    /// `voice`, `image`, `gif`, `file`, or nothing.
    pub media: Option<String>,
}

/// A row of the channel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Row {
    Day { key: String, iso: String },
    Message { key: String, message: String, grouped: bool, context: Option<Context> },
    Approval { key: String, approval: String },
    Run { key: String, run: String },
}

/// A message's place in time: what orders a row, and whether it is still on its way.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Timed {
    pub id: String,
    pub created_at: String,
    pub pending: bool,
}

impl Message {
    /// Its place in time.
    fn timed(&self) -> Timed {
        Timed {
            id: self.id.clone(),
            created_at: self.created_at.clone(),
            pending: self.local.as_deref() == Some("pending"),
        }
    }
}

/// Whether it is still on its way: those go after everything the server has.
fn sending(timed: &Timed) -> i64 {
    i64::from(timed.pending)
}

/// A message on its way goes after everything the server has, whatever the two clocks say; the rest by time, then id.
pub fn by_time(a: &Timed, b: &Timed) -> Ordering {
    sending(a)
        .cmp(&sending(b))
        .then_with(|| if a.created_at == b.created_at { a.id.cmp(&b.id) } else { a.created_at.cmp(&b.created_at) })
}

/// The milliseconds of an ISO 8601 stamp in UTC (`YYYY-MM-DDTHH:MM:SS`, fractional seconds and `Z` optional).
pub fn created_ms(iso: &str) -> Option<i64> {
    if iso.len() < 19 {
        return None;
    }
    let year: i64 = iso.get(0..4)?.parse().ok()?;
    let month: i64 = iso.get(5..7)?.parse().ok()?;
    let day: i64 = iso.get(8..10)?.parse().ok()?;
    let hour: i64 = iso.get(11..13)?.parse().ok()?;
    let minute: i64 = iso.get(14..16)?.parse().ok()?;
    let second: i64 = iso.get(17..19)?.parse().ok()?;
    let days = days_from_civil(year, month, day);
    Some(days * 86_400_000 + (hour * 3_600 + minute * 60 + second) * 1_000 + fraction_ms(iso))
}

/// The milliseconds a stamp names past its second; 0 without a fraction.
fn fraction_ms(iso: &str) -> i64 {
    if iso.as_bytes().get(19) != Some(&b'.') {
        return 0;
    }
    let mut digits: String = iso.get(20..).unwrap_or("").chars().take(3).filter(char::is_ascii_digit).collect();
    while digits.len() < 3 {
        digits.push('0');
    }
    digits.parse().unwrap_or(0)
}

/// When the server posted a message (ms): its id is a UUIDv7 from the clock at its insert; none for an id made here.
pub fn posted_at_of(id: &str) -> Option<u64> {
    let hex = format!("{}{}", id.get(0..8)?, id.get(9..13)?);
    if hex.len() != 12 || !hex.chars().all(|digit| digit.is_ascii_hexdigit()) {
        return None;
    }
    u64::from_str_radix(&hex, 16).ok()
}

/// The id of the message the server posted last, wherever its place; messages still on their way are left out.
pub fn last_posted_id(list: &[Message]) -> Option<String> {
    list.iter().filter(|message| !message.id.starts_with("local-")).map(|message| message.id.clone()).max()
}

/// Whether a message landed after `at` (ms): written after it, or posted since in a place before it.
pub fn landed_after(message: &Message, at: i64) -> bool {
    let placed = created_ms(&message.created_at).unwrap_or(0);
    placed > at || (placed > at - PLACE_KEPT_MS && posted_at_of(&message.id).is_some_and(|posted| posted as i64 > at))
}

/// A list with a message added or replaced, kept ordered and without duplicates.
pub fn upsert_message(list: &[Message], message: &Message) -> Vec<Message> {
    let mut out: Vec<Message> = list.iter().filter(|known| known.id != message.id).cloned().collect();
    out.push(message.clone());
    out.sort_by(|a, b| by_time(&a.timed(), &b.timed()));
    out
}

/// A list read again from the server, keeping my messages of the list before still on their way or waiting to go out
/// (`waits`, by `clientId`) while the server doesn't have them; one the server refused goes with the read. `start` is
/// the list when the read began, so a message that came live meanwhile stays too.
pub fn with_local_copies(
    read: &[Message],
    before: Option<&[Message]>,
    waits: &dyn Fn(&str) -> bool,
    start: Option<&[Message]>,
) -> Vec<Message> {
    let written: Vec<&str> = read.iter().filter_map(|message| message.client_id.as_deref()).collect();
    let read_ids: Vec<&str> = read.iter().map(|message| message.id.as_str()).collect();
    let had: Vec<&str> = start.unwrap_or(&[]).iter().map(|message| message.id.as_str()).collect();
    let kept: Vec<Message> = before
        .unwrap_or(&[])
        .iter()
        .filter(|message| match message.local.as_deref() {
            Some(local) => {
                (local == "pending" || message.client_id.as_deref().is_some_and(waits))
                    && !message.client_id.as_deref().is_some_and(|id| written.contains(&id))
            }
            None => !had.contains(&message.id.as_str()) && !read_ids.contains(&message.id.as_str()),
        })
        .cloned()
        .collect();
    if kept.is_empty() {
        return read.to_vec();
    }
    let mut out = read.to_vec();
    out.extend(kept);
    out.sort_by(|a, b| by_time(&a.timed(), &b.timed()));
    out
}

/// The channel's timeline: top-level messages plus the loaded thread replies, without duplicates, in time order.
pub fn merge_timeline(top_level: &[Message], threads: &[Vec<Message>]) -> Vec<Message> {
    let mut seen: Vec<Message> = Vec::new();
    for message in top_level.iter().chain(threads.iter().flatten()) {
        seen.retain(|known| known.id != message.id);
        seen.push(message.clone());
    }
    seen.sort_by(|a, b| by_time(&a.timed(), &b.timed()));
    seen
}

/// A row's key: an optimistic message keeps it when the server copy (same `clientId`, new id) replaces it.
pub fn message_key(message: &Message) -> String {
    match &message.client_id {
        Some(client_id) => format!("c:{client_id}"),
        None => message.id.clone(),
    }
}

/// Same author writing again within five minutes: the row collapses under the previous one.
pub fn groups_with(prev: Option<&Message>, author: &Author, created_at: &str) -> bool {
    let Some(prev) = prev else { return false };
    if prev.author.kind != author.kind || prev.author.id != author.id {
        return false;
    }
    let (Some(gap), Some(there)) = (created_ms(created_at), created_ms(&prev.created_at)) else {
        return false;
    };
    gap - there < GROUP_WINDOW_MS
}

/// The date a stamp belongs to (`YYYY-MM-DD`), as its day divider reads it.
pub fn date_of(iso: &str) -> String {
    if iso.len() >= 10 { iso.get(0..10).unwrap_or(iso).to_owned() } else { iso.to_owned() }
}

/// The key of a stamp's day divider.
pub fn day_key(iso: &str) -> String {
    format!("day-{}", date_of(iso))
}

/// The message already quotes that one itself (its author's "Reply").
pub fn reply_quotes(message: &Message, id: &str) -> bool {
    message.reply_to.as_deref() == Some(id)
}

/// Not shown, nor the day it alone would open: a routine's call, an answered report, an agent-only notice, a settled
/// line.
pub fn unshown(message: &Message) -> bool {
    message.routine_call || message.answered || message.agent_only || message.settled
}

/// Whether it always shows its own header, and nothing groups under it: a routine's answer, an event line.
pub fn shows_header(message: &Message) -> bool {
    message.routine_reply || message.event_line
}

/// A reply shown away from the message it answers: another message came in between, and it doesn't quote its root.
pub fn away(message: &Message, root: Option<&Message>, last_shown: Option<&Message>) -> bool {
    let (Some(root), Some(last)) = (root, last_shown) else { return false };
    last.id != root.id && last.thread_id.as_deref() != Some(root.id.as_str()) && !reply_quotes(message, &root.id)
}

/// What a quoted root shows when its line has no words: its voice note, or the picture, GIF or file it carries.
pub fn quote_media(root: &Message) -> Option<&str> {
    if root.media.as_deref() == Some("voice") && root.body.trim().is_empty() {
        return Some("voice");
    }
    root.media.as_deref()
}

/// Whether a message's row folds under the previous one: no quote above it, no header of its own, and the same author
/// writing again within five minutes.
pub fn grouped_row(message: &Message, prev: Option<&Message>, away: bool) -> bool {
    !away
        && message.reply_to.is_none()
        && !shows_header(message)
        && !prev.is_some_and(shows_header)
        && !message.talker_reply
        && groups_with(prev, &message.author, &message.created_at)
}

enum Slot {
    Message(usize),
    Approval(usize),
}

struct Entry {
    timed: Timed,
    slot: Slot,
}

/// The rows of the channel: day dividers, messages (grouped when the same author writes again within five minutes),
/// approval cards at the time they were asked, and live agent runs at the end.
pub fn build_timeline(messages: &[Message], approvals: &[Approval], runs: &[LiveRun]) -> Vec<Row> {
    let mut entries: Vec<Entry> = messages
        .iter()
        .enumerate()
        .map(|(index, message)| Entry { timed: message.timed(), slot: Slot::Message(index) })
        .collect();
    entries.extend(approvals.iter().enumerate().map(|(index, approval)| Entry {
        timed: Timed { id: approval.id.clone(), created_at: approval.created_at.clone(), pending: false },
        slot: Slot::Approval(index),
    }));
    entries.sort_by(|a, b| by_time(&a.timed, &b.timed));

    let mut out: Vec<Row> = Vec::new();
    let mut last_day: Option<String> = None;
    let mut prev: Option<&Message> = None;
    let mut last_shown: Option<&Message> = None;
    for entry in &entries {
        if let Slot::Message(index) = &entry.slot {
            if messages.get(*index).is_some_and(unshown) {
                continue;
            }
        }
        let day = day_key(&entry.timed.created_at);
        if last_day.as_deref() != Some(day.as_str()) {
            out.push(Row::Day { key: day.clone(), iso: entry.timed.created_at.clone() });
            last_day = Some(day);
            prev = None;
        }
        match &entry.slot {
            Slot::Message(index) => {
                let Some(message) = messages.get(*index) else { continue };
                let root = message.thread_id.as_deref().and_then(|id| messages.iter().find(|known| known.id == id));
                let quoted = away(message, root, last_shown);
                let context = if quoted {
                    root.map(|root| Context {
                        message_id: root.id.clone(),
                        media: quote_media(root).map(str::to_owned),
                    })
                } else {
                    None
                };
                let grouped = grouped_row(message, prev, quoted);
                out.push(Row::Message { key: message_key(message), message: message.id.clone(), grouped, context });
                prev = Some(message);
                last_shown = Some(message);
            }
            Slot::Approval(index) => {
                if let Some(approval) = approvals.get(*index) {
                    out.push(Row::Approval { key: approval.id.clone(), approval: approval.id.clone() });
                }
                prev = None;
            }
        }
    }
    for run in runs {
        out.push(Row::Run { key: format!("run-{}", run.run_id), run: run.run_id.clone() });
    }
    out
}

/// A row as the card hands it to the clients.
fn row_json(row: &Row) -> Value {
    match row {
        Row::Day { key, iso } => json!({ "kind": "day", "key": key, "iso": iso }),
        Row::Message { key, message, grouped, context } => json!({
            "kind": "message",
            "key": key,
            "message": message,
            "grouped": grouped,
            "context": context
                .as_ref()
                .map(|context| json!({ "messageId": context.message_id, "media": context.media })),
        }),
        Row::Approval { key, approval } => json!({ "kind": "approval", "key": key, "approval": approval }),
        Row::Run { key, run } => json!({ "kind": "run", "key": key, "run": run }),
    }
}

/// The state the card reads.
pub fn view() -> Value {
    let person = Author { kind: "person".to_owned(), id: "u1".to_owned() };
    let other = Author { kind: "person".to_owned(), id: "u2".to_owned() };
    let today = "2026-01-01";
    let message = |id: &str, at: &str, author: &Author, body: &str| Message {
        id: id.to_owned(),
        created_at: format!("{today}T{at}Z"),
        author: author.clone(),
        body: body.to_owned(),
        ..Message::default()
    };
    let mut reply = message("m4", "10:10:00", &other, "respuesta");
    reply.thread_id = Some("m1".to_owned());
    let mut pending = message("m5", "09:30:00", &person, "en camino");
    pending.created_at = "2026-01-02T09:30:00Z".to_owned();
    pending.client_id = Some("c5".to_owned());
    pending.local = Some("pending".to_owned());
    let mut routine_call = message("m6", "10:12:00", &person, "llamada");
    routine_call.routine_call = true;
    let mut yesterday = message("m7", "09:00:00", &other, "ayer");
    yesterday.created_at = "2026-01-02T09:00:00Z".to_owned();
    let messages = vec![
        message("m1", "09:58:00", &person, "hola"),
        message("m2", "10:00:00", &person, "otra"),
        message("m3", "10:06:00", &other, "hola"),
        reply,
        pending.clone(),
        routine_call,
        yesterday,
    ];
    let approvals = vec![Approval { id: "ap1".to_owned(), created_at: format!("{today}T10:01:00Z") }];
    let runs = vec![LiveRun { run_id: "r1".to_owned() }];
    let rows = build_timeline(&messages, &approvals, &runs);
    let days = rows.iter().filter(|row| matches!(row, Row::Day { .. })).count();
    let grouped_rows = rows.iter().filter(|row| matches!(row, Row::Message { grouped: true, .. })).count();
    let quoted = rows.iter().filter(|row| matches!(row, Row::Message { context: Some(_), .. })).count();
    json!({
        "headline": format!("{} rows · {} days", rows.len(), days),
        "tone": "accent",
        "icon": "bubble.left.and.bubble.right",
        "limits": {
            "placeKeptMs": PLACE_KEPT_MS,
            "groupWindowMs": GROUP_WINDOW_MS,
        },
        "counts": {
            "messages": messages.len(),
            "approvals": approvals.len(),
            "runs": runs.len(),
            "rows": rows.len(),
            "days": days,
        },
        "keys": {
            "grouped": grouped_rows,
            "quoted": quoted,
            "unshown": messages.iter().filter(|message| unshown(message)).count(),
            "pending": messages.iter().filter(|message| message.local.as_deref() == Some("pending")).count(),
        },
        "order": merge_timeline(&messages[..4], &[messages[3..5].to_vec()])
            .iter()
            .map(|message| message.id.clone())
            .collect::<Vec<_>>(),
        "posted": {
            "last": last_posted_id(&messages),
            "at": posted_at_of("0192f0c8-0000-7000-8000-000000000001"),
            "landed": landed_after(
                &message("m8", "10:20:00", &person, "nuevo"),
                created_ms("2026-01-01T10:15:00Z").unwrap_or(0),
            ),
        },
        "keysOf": {
            "plain": message_key(&messages[0]),
            "optimistic": message_key(&pending),
        },
        "groupedWith": {
            "same": groups_with(Some(&messages[0]), &person, "2026-01-01T10:01:00Z"),
            "later": groups_with(Some(&messages[0]), &person, "2026-01-01T10:30:00Z"),
            "other": groups_with(Some(&messages[0]), &other, "2026-01-01T09:59:00Z"),
        },
        "rows": rows.iter().map(row_json).collect::<Vec<_>>(),
        "line": format!("{} · {}", rows.len(), messages.len()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bdots_localfmt::ms_to_iso;

    fn author(id: &str) -> Author {
        Author { kind: "person".to_owned(), id: id.to_owned() }
    }

    fn message(id: &str, at: &str) -> Message {
        Message {
            id: id.to_owned(),
            created_at: at.to_owned(),
            author: author("u1"),
            body: "hola".to_owned(),
            ..Message::default()
        }
    }

    fn timed(id: &str, at: &str, pending: bool) -> Timed {
        Timed { id: id.to_owned(), created_at: at.to_owned(), pending }
    }

    #[test]
    fn the_time_and_the_place() {
        // the stamp's milliseconds, its fraction, and the id's own clock
        let base = days_from_civil(2026, 1, 1) * 86_400_000;
        assert_eq!(created_ms("2026-01-01T00:00:00Z"), Some(base));
        assert_eq!(created_ms("2026-01-01T00:00:01.250Z"), Some(base + 1_250));
        assert_eq!(created_ms("2026-01-02T03:04:05.5Z"), Some(base + 86_400_000 + 11_045_500));
        assert_eq!(created_ms("nope"), None);
        assert_eq!(ms_to_iso(base + 1_000), "2026-01-01T00:00:01Z");
        assert_eq!(posted_at_of("0192f0c8-0000-7000-8000-000000000000"), Some(0x0192_f0c8_0000));
        assert_eq!(posted_at_of("local-1"), None);
        // the message posted last, and whether one landed after a look
        let list = vec![
            message("0192f0c8-0000-7000-8000-000000000001", "2026-01-01T00:00:00Z"),
            message("0192f0c8-0000-7000-8000-000000000002", "2026-01-01T00:00:01Z"),
            message("local-9", "2026-01-01T00:00:02Z"),
        ];
        assert_eq!(last_posted_id(&list).as_deref(), Some("0192f0c8-0000-7000-8000-000000000002"));
        assert_eq!(last_posted_id(&[]), None);
        let at = base + 60_000;
        assert!(landed_after(&message("m", "2026-01-01T00:02:00Z"), at));
        assert!(!landed_after(&message("m", "2025-12-31T23:00:00Z"), base));
        // posted since, in a place before the look: still new
        let placed = message("0192f0c8-0000-7000-8000-000000000000", "2026-01-01T00:05:00Z");
        assert!(landed_after(&placed, 1_700_000_000_000));
        assert!(!landed_after(&placed, 1_800_000_000_000));
    }

    #[test]
    fn the_order_and_the_reads() {
        // a message on its way goes last, whatever the clocks say
        assert_eq!(
            by_time(&timed("m", "2026-01-01T10:00:00Z", false), &timed("p", "2026-01-01T09:00:00Z", true)),
            Ordering::Less
        );
        assert_eq!(
            by_time(&timed("a", "2026-01-01T10:00:00Z", false), &timed("b", "2026-01-01T10:00:00Z", false)),
            Ordering::Less
        );
        assert_eq!(
            by_time(&timed("b", "2026-01-01T10:00:00Z", false), &timed("a", "2026-01-01T10:00:00Z", false)),
            Ordering::Greater
        );
        // a list with a message added or replaced
        let list = vec![message("m1", "2026-01-01T10:00:00Z")];
        let added = upsert_message(&list, &message("m2", "2026-01-01T09:00:00Z"));
        assert_eq!(added.iter().map(|message| message.id.as_str()).collect::<Vec<_>>(), ["m2", "m1"]);
        let replaced = upsert_message(&list, &message("m1", "2026-01-01T08:00:00Z"));
        assert_eq!(replaced.len(), 1);
        assert_eq!(replaced[0].created_at, "2026-01-01T08:00:00Z");
        // a read keeping my copies still on their way, and one the server refused going with it
        let read = vec![message("s1", "2026-01-01T10:00:00Z")];
        let mut on_its_way = message("local-1", "2026-01-01T10:05:00Z");
        on_its_way.client_id = Some("c1".to_owned());
        on_its_way.local = Some("pending".to_owned());
        let mut refused = message("local-2", "2026-01-01T10:06:00Z");
        refused.client_id = Some("c2".to_owned());
        refused.local = Some("failed".to_owned());
        let mut waiting = message("local-3", "2026-01-01T10:07:00Z");
        waiting.client_id = Some("c3".to_owned());
        waiting.local = Some("failed".to_owned());
        let mut live = message("l1", "2026-01-01T10:08:00Z");
        live.client_id = Some("c4".to_owned());
        let before = vec![on_its_way, refused, waiting, live];
        let kept = with_local_copies(&read, Some(&before), &|id: &str| id == "c3", Some(&[]));
        assert_eq!(
            kept.iter().map(|message| message.id.as_str()).collect::<Vec<_>>(),
            ["s1", "local-1", "local-3", "l1"]
        );
        let kept = with_local_copies(&read, Some(&before), &|id: &str| id == "c3", Some(&read));
        assert_eq!(kept.iter().map(|message| message.id.as_str()).collect::<Vec<_>>(), ["s1", "local-1", "local-3"]);
        assert_eq!(with_local_copies(&read, None, &|_: &str| false, None), read);
        // the channel's timeline: top-level plus threads, without duplicates
        let top = vec![message("m1", "2026-01-01T10:00:00Z"), message("m2", "2026-01-01T10:02:00Z")];
        let threads = vec![vec![message("m3", "2026-01-01T10:01:00Z"), message("m2", "2026-01-01T10:02:00Z")]];
        let merged = merge_timeline(&top, &threads);
        assert_eq!(merged.iter().map(|message| message.id.as_str()).collect::<Vec<_>>(), ["m1", "m3", "m2"]);
    }

    #[test]
    fn the_keys_and_the_grouping() {
        // a row's key: an optimistic message keeps it once the server copy has its clientId
        let mut optimistic = message("local-1", "2026-01-01T10:00:00Z");
        assert_eq!(message_key(&optimistic), "local-1");
        optimistic.client_id = Some("c1".to_owned());
        assert_eq!(message_key(&optimistic), "c:c1");
        // the day a stamp belongs to
        assert_eq!(date_of("2026-01-01T10:00:00Z"), "2026-01-01");
        assert_eq!(day_key("2026-01-01T10:00:00Z"), "day-2026-01-01");
        assert_eq!(date_of("nope"), "nope");
        // same author within five minutes
        let first = message("m1", "2026-01-01T10:00:00Z");
        assert!(groups_with(Some(&first), &author("u1"), "2026-01-01T10:04:59Z"));
        assert!(!groups_with(Some(&first), &author("u1"), "2026-01-01T10:05:00Z"));
        assert!(!groups_with(Some(&first), &author("u2"), "2026-01-01T10:01:00Z"));
        assert!(!groups_with(None, &author("u1"), "2026-01-01T10:01:00Z"));
        let mut agent = author("u1");
        agent.kind = "agent".to_owned();
        assert!(!groups_with(Some(&first), &agent, "2026-01-01T10:01:00Z"));
        // a row folds under the previous one unless it quotes, has a header, or answers a header
        let mut grouped = message("m2", "2026-01-01T10:02:00Z");
        assert!(grouped_row(&grouped, Some(&first), false));
        assert!(!grouped_row(&grouped, Some(&first), true));
        grouped.reply_to = Some("m0".to_owned());
        assert!(!grouped_row(&grouped, Some(&first), false));
        grouped.reply_to = None;
        grouped.talker_reply = true;
        assert!(!grouped_row(&grouped, Some(&first), false));
        grouped.talker_reply = false;
        assert!(!grouped_row(&grouped, None, false));
        let mut header = first.clone();
        header.event_line = true;
        assert!(!grouped_row(&grouped, Some(&header), false));
    }

    #[test]
    fn the_shown_and_the_quoted() {
        // what isn't shown at all, and what always shows its header
        let mut hidden = message("m1", "2026-01-01T10:00:00Z");
        assert!(!unshown(&hidden));
        for flag in 0..4 {
            let mut copy = hidden.clone();
            match flag {
                0 => copy.routine_call = true,
                1 => copy.answered = true,
                2 => copy.agent_only = true,
                _ => copy.settled = true,
            }
            assert!(unshown(&copy));
        }
        hidden.routine_reply = true;
        assert!(shows_header(&hidden));
        assert!(!shows_header(&message("m2", "2026-01-01T10:00:00Z")));
        // a reply shown away from its root, and what its quote names
        let root = message("m1", "2026-01-01T10:00:00Z");
        let mut reply = message("m2", "2026-01-01T10:10:00Z");
        reply.thread_id = Some("m1".to_owned());
        let middle = message("m3", "2026-01-01T10:05:00Z");
        assert!(away(&reply, Some(&root), Some(&middle)));
        assert!(!away(&reply, None, Some(&middle)));
        assert!(!away(&reply, Some(&root), Some(&root)));
        let mut in_thread = middle.clone();
        in_thread.thread_id = Some("m1".to_owned());
        assert!(!away(&reply, Some(&root), Some(&in_thread)));
        reply.reply_to = Some("m1".to_owned());
        assert!(reply_quotes(&reply, "m1"));
        assert!(!away(&reply, Some(&root), Some(&middle)));
        let mut picture = root.clone();
        picture.media = Some("image".to_owned());
        picture.body = String::new();
        assert_eq!(quote_media(&picture), Some("image"));
        let mut voice = picture.clone();
        voice.media = Some("voice".to_owned());
        assert_eq!(quote_media(&voice), Some("voice"));
        let mut words = voice.clone();
        words.body = "hola".to_owned();
        assert_eq!(quote_media(&words), Some("voice"));
        assert_eq!(quote_media(&root), None);
    }

    #[test]
    fn the_rows() {
        let person = author("u1");
        let other = author("u2");
        let at = |time: &str| format!("2026-01-01T{time}Z");
        let mut reply = Message {
            id: "m4".to_owned(),
            created_at: at("10:10:00"),
            author: other.clone(),
            thread_id: Some("m1".to_owned()),
            ..Message::default()
        };
        reply.body = "respuesta".to_owned();
        let mut pending = Message {
            id: "m5".to_owned(),
            client_id: Some("c5".to_owned()),
            created_at: "2026-01-02T09:30:00Z".to_owned(),
            local: Some("pending".to_owned()),
            author: person.clone(),
            ..Message::default()
        };
        pending.body = "en camino".to_owned();
        let mut skipped =
            Message { id: "m6".to_owned(), created_at: at("10:12:00"), author: person.clone(), ..Message::default() };
        skipped.routine_call = true;
        let messages = vec![
            Message { id: "m1".to_owned(), created_at: at("09:58:00"), author: person.clone(), ..Message::default() },
            Message { id: "m2".to_owned(), created_at: at("10:00:00"), author: person.clone(), ..Message::default() },
            Message { id: "m3".to_owned(), created_at: at("10:06:00"), author: other.clone(), ..Message::default() },
            reply,
            pending,
            skipped,
            Message {
                id: "m7".to_owned(),
                created_at: "2026-01-02T09:00:00Z".to_owned(),
                author: other,
                ..Message::default()
            },
        ];
        let approvals = vec![Approval { id: "ap1".to_owned(), created_at: at("10:01:00") }];
        let runs = vec![LiveRun { run_id: "r1".to_owned() }];
        let rows = build_timeline(&messages, &approvals, &runs);
        assert_eq!(rows.len(), 10);
        assert_eq!(rows[0], Row::Day { key: "day-2026-01-01".to_owned(), iso: at("09:58:00") });
        assert!(matches!(&rows[1], Row::Message { key, grouped: false, .. } if key == "m1"));
        assert!(matches!(&rows[2], Row::Message { key, grouped: true, .. } if key == "m2"));
        assert!(matches!(&rows[3], Row::Approval { key, .. } if key == "ap1"));
        assert!(matches!(&rows[4], Row::Message { key, grouped: false, .. } if key == "m3"));
        match &rows[5] {
            Row::Message { key, grouped: false, context: Some(context), .. } => {
                assert_eq!(key, "m4");
                assert_eq!(context.message_id, "m1");
                assert_eq!(context.media, None);
            }
            other => panic!("expected the quoted reply, got {other:?}"),
        }
        assert_eq!(rows[6], Row::Day { key: "day-2026-01-02".to_owned(), iso: "2026-01-02T09:00:00Z".to_owned() });
        assert!(matches!(&rows[7], Row::Message { key, grouped: false, .. } if key == "m7"));
        assert!(matches!(&rows[8], Row::Message { key, grouped: false, .. } if key == "c:c5"));
        assert_eq!(rows[9], Row::Run { key: "run-r1".to_owned(), run: "r1".to_owned() });
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["limits"]["placeKeptMs"], 600_000);
        assert_eq!(state["limits"]["groupWindowMs"], 300_000);
        assert_eq!(state["counts"]["messages"], 7);
        assert_eq!(state["counts"]["days"], 2);
        assert_eq!(state["counts"]["rows"], 10);
        assert_eq!(state["keys"]["grouped"], 1);
        assert_eq!(state["keys"]["quoted"], 1);
        assert_eq!(state["keys"]["unshown"], 1);
        assert_eq!(state["keys"]["pending"], 1);
        assert_eq!(state["keysOf"]["plain"], "m1");
        assert_eq!(state["keysOf"]["optimistic"], "c:c5");
        assert_eq!(state["groupedWith"], json!({ "same": true, "later": false, "other": false }));
        assert_eq!(state["posted"]["at"].as_u64(), Some(0x0192_f0c8_0000));
        assert_eq!(state["posted"]["landed"], true);
        assert_eq!(state["rows"][0]["kind"], "day");
        assert_eq!(state["rows"][2]["grouped"], true);
        assert_eq!(state["rows"][5]["context"]["messageId"], "m1");
        assert_eq!(state["rows"][9]["kind"], "run");
        assert_eq!(state["line"], "10 · 7");
    }
}
