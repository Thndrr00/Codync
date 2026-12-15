#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `lib/threads.ts` (Apache 2.0): a thread made from a range, and what a
//! channel shows of its threads (ADR 0029).
//!
//! A thread's start (the range it was made from, when `meta.threadStart` says so); what a range can hold (top-level
//! messages already saved); the range "create a thread from here" suggests (forward, without a pause longer than fifteen
//! minutes, up to fifty); the span of a range ("10:02–10:31", across days with each date); a thread's name (its title,
//! else its root in plain words); the selection of "adjust the excerpt" (start, end, what is left out) and its info
//! (indexes, rows, how many, from and to); a tap on a row (before the range moves the start, after it moves the end,
//! inside it toggles the row); a dragged edge (never crossing the other); an arrow key on an edge; the runs left-out rows
//! collapse into; the selection a thread's context starts from; what the channel hides because of threads; a thread
//! closed by itself; the chip it shows; how many messages it holds; where it opens; the message its conversation opens
//! at; and whether work is still on in it.
//!
//! Reuses `bdots_timeline::created_ms`, `bdots_timeline::date_of` and `bdots_markdown::plain_line`. Only `botInsights`
//! uses this.

use serde_json::{Value, json};

use crate::bdots_markdown::plain_line;
use crate::bdots_timeline::{created_ms, date_of};

/// A pause longer than this ends the suggested range: the subject probably changed.
pub const SUGGEST_GAP_MS: i64 = 15 * 60_000;

/// The most messages a suggestion takes; the person can extend it in "Adjust".
pub const SUGGEST_MAX: i64 = 50;

/// The range a thread was made from, as its root's `meta.threadStart` says it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ThreadStart {
    pub title: String,
    pub context_channel_id: String,
    pub first_message_id: String,
    pub last_message_id: String,
    pub count: i64,
    pub moved: bool,
    pub moved_count: i64,
}

/// A message, as a range reads it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Message {
    pub id: String,
    /// ISO 8601 in UTC.
    pub created_at: String,
    /// The root it replies in, when it is a thread reply.
    pub thread_id: Option<String>,
    /// Still to be sent.
    pub local: bool,
    /// The range it was made from, when it is a range's root.
    pub thread_start: Option<ThreadStart>,
}

/// Start (`a`), end (`b`) and what is left out in between.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RangeSelection {
    pub a: String,
    pub b: String,
    pub excluded: Vec<String>,
}

/// What a range holds: its edges, its rows, and those left out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectionInfo {
    /// Indexes of the start and the end in the list; -1 when gone.
    pub ia: i64,
    pub ib: i64,
    pub range: Vec<String>,
    pub included: Vec<String>,
    pub left: Vec<String>,
    pub count: i64,
    pub from: Option<String>,
    pub to: Option<String>,
}

/// The lines left-out rows collapse into: each run's first row, and the rows hidden under it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ExcludedRuns {
    pub heads: Vec<(String, Vec<String>)>,
    pub hidden: Vec<String>,
}

/// A thread, as the channel shows it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Thread {
    pub id: String,
    pub channel_id: String,
    /// `open`, `closed` or `archived`.
    pub state: String,
    /// Who closed it; none when it closed by itself.
    pub closed_by: Option<String>,
    pub working: bool,
    pub needs_you: bool,
    /// A run waiting on an approval, an answer, its computer or a place in line.
    pub wait: Option<String>,
    pub reply_count: i64,
    /// The range it was made from, when it was.
    pub context: Option<Context>,
    /// `channel`, `dm`, `mission` or another.
    pub channel_kind: String,
    pub mission: bool,
}

/// The range a thread's context came from.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Context {
    pub first_message_id: String,
    pub last_message_id: String,
    pub excluded_message_ids: Vec<String>,
    /// Its messages were moved into the thread: they are replies already.
    pub moved: bool,
    pub channel_id: String,
    pub count: i64,
}

/// An edge of the selection.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Edge {
    #[default]
    A,
    B,
}

impl Edge {
    /// The word the edge is named by.
    pub fn as_str(self) -> &'static str {
        match self {
            Edge::A => "a",
            Edge::B => "b",
        }
    }
}

fn index_of(list: &[Message], id: &str) -> i64 {
    list.iter().position(|message| message.id == id).map_or(-1, |index| index as i64)
}

fn contains(ids: &[String], id: &str) -> bool {
    ids.iter().any(|known| known == id)
}

/// The range a thread was made from, when `meta.threadStart` is one.
pub fn thread_start_of(meta: Option<&Value>) -> Option<ThreadStart> {
    let start = meta?.get("threadStart")?;
    if !start.is_object() {
        return None;
    }
    let first_message_id = start.get("firstMessageId")?.as_str()?.to_owned();
    let last_message_id = start.get("lastMessageId")?.as_str()?.to_owned();
    Some(ThreadStart {
        title: start.get("title").and_then(Value::as_str).unwrap_or("").to_owned(),
        context_channel_id: start.get("contextChannelId").and_then(Value::as_str).unwrap_or("").to_owned(),
        first_message_id,
        last_message_id,
        count: start.get("count").and_then(Value::as_i64).unwrap_or(0),
        moved: start.get("moved").and_then(Value::as_bool) == Some(true),
        moved_count: start.get("movedCount").and_then(Value::as_i64).unwrap_or(0),
    })
}

/// What a range can hold: top-level messages already saved (no thread replies, no unsent ones, no range roots).
pub fn range_candidates(list: &[Message]) -> Vec<String> {
    list.iter()
        .filter(|message| message.thread_id.is_none() && !message.local && message.thread_start.is_none())
        .map(|message| message.id.clone())
        .collect()
}

/// "Create a thread from here": the clicked message starts the range and it runs forward over what follows without a
/// pause longer than `gap_ms`, up to `max` messages. Returns the first id, the last and the ids.
pub fn suggest_range(list: &[Message], from_id: &str, gap_ms: i64, max: i64) -> Option<(String, String, Vec<String>)> {
    let candidates: Vec<&Message> = list
        .iter()
        .filter(|message| message.thread_id.is_none() && !message.local && message.thread_start.is_none())
        .collect();
    let start = candidates.iter().position(|message| message.id == from_id)?;
    let first = candidates.get(start)?;
    let mut ids = vec![first.id.clone()];
    let mut last = first;
    for message in candidates.iter().skip(start + 1) {
        let gap = created_ms(&message.created_at).unwrap_or(0) - created_ms(&last.created_at).unwrap_or(0);
        if ids.len() as i64 >= max || gap > gap_ms {
            break;
        }
        ids.push(message.id.clone());
        last = message;
    }
    Some((first.id.clone(), last.id.clone(), ids))
}

/// "10:02–10:31"; across days, "2026-01-14 10:02 – 2026-01-15 09:00"; one message, "10:02".
pub fn time_span(from_iso: &str, to_iso: &str) -> String {
    let clock = |iso: &str| iso.get(11..16).unwrap_or("").to_owned();
    if date_of(from_iso) == date_of(to_iso) {
        let (from, to) = (clock(from_iso), clock(to_iso));
        if from == to { from } else { format!("{from}–{to}") }
    } else {
        format!("{} {} – {} {}", date_of(from_iso), clock(from_iso), date_of(to_iso), clock(to_iso))
    }
}

/// A thread's name: its title, else its first message in plain words.
pub fn thread_title(title: Option<&str>, root_text: &str) -> String {
    let title = title.unwrap_or("").trim();
    if title.is_empty() { plain_line(root_text, 80) } else { title.to_owned() }
}

/// What a range holds: its edges' indexes, its rows, those left out, how many, and from and to.
pub fn selection_info(list: &[Message], sel: &RangeSelection) -> SelectionInfo {
    let ia = index_of(list, &sel.a);
    let ib = index_of(list, &sel.b);
    let range: Vec<String> = if ia >= 0 && ib >= ia {
        list.get(ia as usize..=ib as usize).unwrap_or_default().iter().map(|message| message.id.clone()).collect()
    } else {
        Vec::new()
    };
    let included: Vec<String> = range.iter().filter(|id| !contains(&sel.excluded, id)).cloned().collect();
    let left: Vec<String> = range.iter().filter(|id| contains(&sel.excluded, id)).cloned().collect();
    let at = |id: Option<&String>| {
        id.and_then(|id| list.iter().find(|message| message.id == *id)).map(|message| message.created_at.clone())
    };
    SelectionInfo {
        ia,
        ib,
        count: included.len() as i64,
        from: at(included.first()),
        to: at(included.last()),
        range,
        included,
        left,
    }
}

/// Exclusions only inside the range: moving an edge drops the ones that fell out.
fn clamp_excluded(list: &[Message], a: &str, b: &str, excluded: &[String]) -> Vec<String> {
    let ia = index_of(list, a);
    let ib = index_of(list, b);
    excluded
        .iter()
        .filter(|id| {
            let index = index_of(list, id);
            index >= ia && index <= ib
        })
        .cloned()
        .collect()
}

/// A tap on a row: before the range it moves the start there, after it the end, inside it toggles the row in or out.
pub fn pick_row(list: &[Message], sel: &RangeSelection, id: &str) -> RangeSelection {
    let index = index_of(list, id);
    if index < 0 {
        return sel.clone();
    }
    let ia = index_of(list, &sel.a);
    let ib = index_of(list, &sel.b);
    if index < ia {
        return RangeSelection { a: id.to_owned(), ..sel.clone() };
    }
    if index > ib {
        return RangeSelection { b: id.to_owned(), ..sel.clone() };
    }
    let mut excluded = sel.excluded.clone();
    if let Some(position) = excluded.iter().position(|known| known == id) {
        excluded.remove(position);
    } else {
        excluded.push(id.to_owned());
    }
    RangeSelection { excluded, ..sel.clone() }
}

/// Drags an edge to a row; it never crosses the other edge.
pub fn move_edge(list: &[Message], sel: &RangeSelection, edge: Edge, id: &str) -> RangeSelection {
    let index = index_of(list, id);
    if index < 0 {
        return sel.clone();
    }
    let mut target = id.to_owned();
    if edge == Edge::A && index > index_of(list, &sel.b) {
        target = sel.b.clone();
    }
    if edge == Edge::B && index < index_of(list, &sel.a) {
        target = sel.a.clone();
    }
    if sel_edge(sel, edge) == target {
        return sel.clone();
    }
    let next = match edge {
        Edge::A => RangeSelection { a: target, ..sel.clone() },
        Edge::B => RangeSelection { b: target, ..sel.clone() },
    };
    RangeSelection { excluded: clamp_excluded(list, &next.a, &next.b, &sel.excluded), ..next }
}

/// The id an edge holds.
fn sel_edge(sel: &RangeSelection, edge: Edge) -> String {
    match edge {
        Edge::A => sel.a.clone(),
        Edge::B => sel.b.clone(),
    }
}

/// Arrow keys on an edge: one row up (-1) or down (+1).
pub fn step_edge(list: &[Message], sel: &RangeSelection, edge: Edge, delta: i64) -> RangeSelection {
    if list.is_empty() {
        return sel.clone();
    }
    let index = index_of(list, &sel_edge(sel, edge)) + delta;
    let index = index.clamp(0, list.len() as i64 - 1);
    match list.get(index as usize) {
        Some(row) => move_edge(list, sel, edge, &row.id),
        None => sel.clone(),
    }
}

/// Left-out rows collapse to one line; consecutive ones share it. Returns each run's first row (with the whole run) and
/// the rows hidden under it. Rows in `open` were expanded by the person and stay as they are.
pub fn excluded_runs(list: &[Message], sel: &RangeSelection, open: &[String]) -> ExcludedRuns {
    let info = selection_info(list, sel);
    let mut heads: Vec<(String, Vec<String>)> = Vec::new();
    let mut hidden: Vec<String> = Vec::new();
    let mut run: Vec<String> = Vec::new();
    let flush = |run: &mut Vec<String>, heads: &mut Vec<(String, Vec<String>)>, hidden: &mut Vec<String>| {
        if let Some((head, rest)) = run.split_first() {
            heads.push((head.clone(), run.clone()));
            for id in rest {
                hidden.push(id.clone());
            }
        }
        run.clear();
    };
    for id in &info.range {
        if contains(&sel.excluded, id) && !contains(open, id) {
            run.push(id.clone());
        } else {
            flush(&mut run, &mut heads, &mut hidden);
        }
    }
    flush(&mut run, &mut heads, &mut hidden);
    ExcludedRuns { heads, hidden }
}

/// The selection a thread's context starts from: what is in the list between its first and last message.
pub fn selection_of(list: &[Message], context: Option<&Context>) -> Option<RangeSelection> {
    let context = context?;
    if index_of(list, &context.first_message_id) < 0 || index_of(list, &context.last_message_id) < 0 {
        return None;
    }
    Some(RangeSelection {
        a: context.first_message_id.clone(),
        b: context.last_message_id.clone(),
        excluded: clamp_excluded(
            list,
            &context.first_message_id,
            &context.last_message_id,
            &context.excluded_message_ids,
        ),
    })
}

/// What the channel hides because of threads: the replies of closed and archived threads, archived roots, and the
/// replies of threads made from a range (those live in the thread view).
pub fn hidden_by_threads(threads: &[Thread], list: &[Message]) -> Vec<String> {
    let collapsed: Vec<&str> =
        threads.iter().filter(|thread| thread.state != "open").map(|thread| thread.id.as_str()).collect();
    let archived: Vec<&str> =
        threads.iter().filter(|thread| thread.state == "archived").map(|thread| thread.id.as_str()).collect();
    let from_range: Vec<&str> =
        list.iter().filter(|message| message.thread_start.is_some()).map(|message| message.id.as_str()).collect();
    list.iter()
        .filter(|message| {
            archived.contains(&message.id.as_str())
                || message
                    .thread_id
                    .as_deref()
                    .is_some_and(|thread| collapsed.contains(&thread) || from_range.contains(&thread))
        })
        .map(|message| message.id.clone())
        .collect()
}

/// Closed by itself: the run that answered there ended with nothing waiting, not a person.
pub fn closed_by_itself(thread: &Thread) -> bool {
    thread.state == "closed" && thread.closed_by.is_none()
}

/// The chip a thread shows: what it waits on or how it is.
pub fn status_chip(thread: &Thread) -> &'static str {
    if thread.state == "archived" {
        return "archived";
    }
    if thread.state == "closed" {
        return "closed";
    }
    if thread.needs_you {
        return "needsYou";
    }
    if thread.working {
        return "working";
    }
    "open"
}

/// The messages a thread holds, for its lines and rows: its root and replies, or its range and the replies.
pub fn thread_message_count(thread: &Thread) -> i64 {
    match &thread.context {
        None => thread.reply_count + 1,
        Some(context) if context.moved => thread.reply_count,
        Some(context) => context.count + thread.reply_count,
    }
}

/// Where a thread opens: a channel's or a DM's in its conversation; a mission's, a task's and a file's on their own.
pub fn opens_in_conversation(thread: &Thread) -> bool {
    (thread.channel_kind == "channel" || thread.channel_kind == "dm") && !thread.mission
}

/// The message a thread's conversation opens at: its root, or its range's first while the range is still there; none for
/// an archived one.
pub fn thread_anchor(thread: &Thread) -> Option<String> {
    if thread.state == "archived" {
        return None;
    }
    match &thread.context {
        Some(context) if !context.moved && context.channel_id == thread.channel_id => {
            Some(context.first_message_id.clone())
        }
        _ => Some(thread.id.clone()),
    }
}

/// Work still on in a thread: a run at it, or one waiting on an approval, an answer, its computer or a place in line.
pub fn has_thread_work(thread: &Thread) -> bool {
    thread.working || thread.wait.is_some()
}

/// A selection as the card hands it to the clients.
fn selection_json(sel: &RangeSelection) -> Value {
    json!({ "a": sel.a, "b": sel.b, "excluded": sel.excluded })
}

/// The state the card reads.
pub fn view() -> Value {
    let message = |id: &str, at: &str| Message {
        id: id.to_owned(),
        created_at: format!("2026-01-14T{at}Z"),
        ..Message::default()
    };
    let mut reply = message("m4", "09:41:00");
    reply.thread_id = Some("t1".to_owned());
    let mut unsent = message("m5", "09:42:00");
    unsent.local = true;
    let start = ThreadStart {
        title: "Presupuesto".to_owned(),
        context_channel_id: "c1".to_owned(),
        first_message_id: "m1".to_owned(),
        last_message_id: "m3".to_owned(),
        count: 3,
        moved: false,
        moved_count: 0,
    };
    let mut range_root = message("m6", "09:43:00");
    range_root.thread_start = Some(start.clone());
    let mut in_range = message("m7", "09:50:00");
    in_range.thread_id = Some("m6".to_owned());
    let mut in_closed = message("m8", "09:51:00");
    in_closed.thread_id = Some("t2".to_owned());
    let archived_root = message("t3", "09:52:00");
    let list = vec![
        message("m1", "09:00:00"),
        message("m2", "09:05:00"),
        message("m3", "09:40:00"),
        reply,
        unsent,
        range_root,
        in_range,
        in_closed,
        archived_root,
    ];
    let sel = RangeSelection { a: "m1".to_owned(), b: "m3".to_owned(), excluded: vec!["m2".to_owned()] };
    let threads = vec![
        Thread {
            id: "t1".to_owned(),
            channel_id: "c1".to_owned(),
            state: "open".to_owned(),
            working: true,
            reply_count: 2,
            channel_kind: "channel".to_owned(),
            ..Thread::default()
        },
        Thread {
            id: "t2".to_owned(),
            channel_id: "c1".to_owned(),
            state: "closed".to_owned(),
            reply_count: 0,
            context: Some(Context {
                first_message_id: "m1".to_owned(),
                last_message_id: "m3".to_owned(),
                channel_id: "c1".to_owned(),
                count: 3,
                ..Context::default()
            }),
            channel_kind: "channel".to_owned(),
            ..Thread::default()
        },
        Thread {
            id: "t3".to_owned(),
            channel_id: "c1".to_owned(),
            state: "archived".to_owned(),
            channel_kind: "channel".to_owned(),
            ..Thread::default()
        },
        Thread {
            id: "t4".to_owned(),
            channel_id: "c2".to_owned(),
            state: "open".to_owned(),
            working: true,
            needs_you: true,
            reply_count: 0,
            channel_kind: "mission".to_owned(),
            mission: true,
            ..Thread::default()
        },
    ];
    let suggested = suggest_range(&list, "m1", SUGGEST_GAP_MS, SUGGEST_MAX);
    let info = selection_info(&list, &sel);
    let picked = pick_row(&list, &sel, "m4");
    let moved = move_edge(&list, &sel, Edge::B, "m2");
    let stepped =
        step_edge(&list, &RangeSelection { a: "m1".to_owned(), b: "m2".to_owned(), excluded: vec![] }, Edge::B, 1);
    let runs = excluded_runs(
        &list,
        &RangeSelection {
            a: "m1".to_owned(),
            b: "m4".to_owned(),
            excluded: vec!["m2".to_owned(), "m3".to_owned(), "m4".to_owned()],
        },
        &[],
    );
    let hidden = hidden_by_threads(&threads, &list);
    let chips: Vec<&str> = threads.iter().map(status_chip).collect();
    let counts: Vec<i64> = threads.iter().map(thread_message_count).collect();
    let anchors: Vec<Option<String>> = threads.iter().map(thread_anchor).collect();
    let works = threads.iter().filter(|thread| has_thread_work(thread)).count();
    json!({
        "headline": format!("{} threads · {} hidden", threads.len(), hidden.len()),
        "tone": "accent",
        "icon": "text.bubble",
        "limits": { "gapMs": SUGGEST_GAP_MS, "max": SUGGEST_MAX },
        "suggested": suggested.as_ref().map(|(first, last, ids)| json!({
            "first": first,
            "last": last,
            "ids": ids,
        })),
        "title": thread_title(Some("  "), "**Hola**, esto es una prueba larga"),
        "span": time_span("2026-01-14T10:02:00Z", "2026-01-14T10:31:00Z"),
        "spanDays": time_span("2026-01-14T10:02:00Z", "2026-01-15T09:00:00Z"),
        "selection": {
            "ia": info.ia,
            "ib": info.ib,
            "count": info.count,
            "from": info.from,
            "to": info.to,
            "range": info.range,
            "included": info.included,
            "left": info.left,
        },
        "picked": selection_json(&picked),
        "moved": selection_json(&moved),
        "stepped": selection_json(&stepped),
        "runs": {
            "heads": runs.heads.iter().map(|(head, rows)| json!({ "head": head, "rows": rows })).collect::<Vec<_>>(),
            "hidden": runs.hidden,
        },
        "hidden": hidden,
        "threads": {
            "chips": chips,
            "counts": counts,
            "anchors": anchors,
            "conversations": threads.iter().map(opens_in_conversation).collect::<Vec<_>>(),
            "work": works,
            "byItself": threads.iter().map(closed_by_itself).collect::<Vec<_>>(),
        },
        "context": selection_of(&list, threads[1].context.as_ref()).map(|sel| selection_json(&sel)),
        "start": {
            "title": start.title,
            "first": start.first_message_id,
            "last": start.last_message_id,
            "count": start.count,
        },
        "line": format!("{} · {}", suggested.as_ref().map_or(0, |(_, _, ids)| ids.len()), hidden.len()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn message(id: &str, at: &str) -> Message {
        Message { id: id.to_owned(), created_at: at.to_owned(), ..Message::default() }
    }

    fn sel(a: &str, b: &str, excluded: &[&str]) -> RangeSelection {
        RangeSelection {
            a: a.to_owned(),
            b: b.to_owned(),
            excluded: excluded.iter().map(|id| (*id).to_owned()).collect(),
        }
    }

    fn thread(id: &str, state: &str) -> Thread {
        Thread { id: id.to_owned(), state: state.to_owned(), channel_id: "c1".to_owned(), ..Thread::default() }
    }

    #[test]
    fn the_start_and_the_suggestion() {
        // a range's start, as its root says it
        let meta = json!({ "threadStart": {
            "title": "Presupuesto",
            "contextChannelId": "c1",
            "firstMessageId": "m1",
            "lastMessageId": "m3",
            "count": 3,
            "moved": true,
            "movedCount": 2,
        }});
        let start = thread_start_of(Some(&meta)).unwrap_or_default();
        assert_eq!(start.title, "Presupuesto");
        assert_eq!(start.first_message_id, "m1");
        assert_eq!(start.last_message_id, "m3");
        assert_eq!(start.count, 3);
        assert!(start.moved);
        assert_eq!(start.moved_count, 2);
        assert_eq!(thread_start_of(None), None);
        assert_eq!(thread_start_of(Some(&json!({}))), None);
        assert_eq!(thread_start_of(Some(&json!({ "threadStart": "nope" }))), None);
        assert_eq!(thread_start_of(Some(&json!({ "threadStart": { "firstMessageId": "m1" } }))), None);
        // what a range can hold
        let mut reply = message("m4", "2026-01-14T09:41:00Z");
        reply.thread_id = Some("t1".to_owned());
        let mut unsent = message("m5", "2026-01-14T09:42:00Z");
        unsent.local = true;
        let mut root = message("m6", "2026-01-14T09:43:00Z");
        root.thread_start = Some(ThreadStart::default());
        let list = vec![
            message("m1", "2026-01-14T09:00:00Z"),
            message("m2", "2026-01-14T09:05:00Z"),
            message("m3", "2026-01-14T09:40:00Z"),
            reply,
            unsent,
            root,
        ];
        assert_eq!(range_candidates(&list), ["m1", "m2", "m3"]);
        // the suggestion runs forward without a pause longer than the gap, up to the most
        let (first, last, ids) = suggest_range(&list, "m1", SUGGEST_GAP_MS, SUGGEST_MAX).unwrap_or_default();
        assert_eq!(first, "m1");
        assert_eq!(last, "m2");
        assert_eq!(ids, ["m1", "m2"]);
        let (_, _, ids) = suggest_range(&list, "m1", 40 * 60_000, 2).unwrap_or_default();
        assert_eq!(ids, ["m1", "m2"]);
        let (first, last, ids) = suggest_range(&list, "m2", SUGGEST_GAP_MS, SUGGEST_MAX).unwrap_or_default();
        assert_eq!((first.as_str(), last.as_str(), ids.len()), ("m2", "m2", 1));
        assert_eq!(suggest_range(&list, "nope", SUGGEST_GAP_MS, SUGGEST_MAX), None);
        // a thread's name, and the span of a range
        assert_eq!(thread_title(Some(" Presupuesto "), "hola"), "Presupuesto");
        assert_eq!(thread_title(None, "**Hola**, esto es una prueba"), "Hola, esto es una prueba");
        assert_eq!(time_span("2026-01-14T10:02:00Z", "2026-01-14T10:31:00Z"), "10:02–10:31");
        assert_eq!(time_span("2026-01-14T10:02:00Z", "2026-01-14T10:02:00Z"), "10:02");
        assert_eq!(time_span("2026-01-14T10:02:00Z", "2026-01-15T09:00:00Z"), "2026-01-14 10:02 – 2026-01-15 09:00");
    }

    #[test]
    fn the_selection() {
        let list = vec![
            message("m1", "2026-01-14T09:00:00Z"),
            message("m2", "2026-01-14T09:05:00Z"),
            message("m3", "2026-01-14T09:10:00Z"),
            message("m4", "2026-01-14T09:15:00Z"),
        ];
        let info = selection_info(&list, &sel("m1", "m3", &["m2"]));
        assert_eq!((info.ia, info.ib), (0, 2));
        assert_eq!(info.range, ["m1", "m2", "m3"]);
        assert_eq!(info.included, ["m1", "m3"]);
        assert_eq!(info.left, ["m2"]);
        assert_eq!(info.count, 2);
        assert_eq!(info.from.as_deref(), Some("2026-01-14T09:00:00Z"));
        assert_eq!(info.to.as_deref(), Some("2026-01-14T09:10:00Z"));
        let empty = selection_info(&list, &sel("m3", "m1", &[]));
        assert_eq!(empty.range, Vec::<String>::new());
        assert_eq!(empty.count, 0);
        assert_eq!(empty.from, None);
        let gone = selection_info(&list, &sel("m9", "m1", &[]));
        assert_eq!(gone.ia, -1);
        assert_eq!(gone.range, Vec::<String>::new());
        // a tap: before moves the start, after the end, inside toggles
        let picked = pick_row(&list, &sel("m2", "m3", &[]), "m1");
        assert_eq!((picked.a.as_str(), picked.b.as_str()), ("m1", "m3"));
        let picked = pick_row(&list, &sel("m1", "m2", &[]), "m4");
        assert_eq!((picked.a.as_str(), picked.b.as_str()), ("m1", "m4"));
        let picked = pick_row(&list, &sel("m1", "m3", &[]), "m2");
        assert_eq!(picked.excluded, ["m2"]);
        let picked = pick_row(&list, &sel("m1", "m3", &["m2"]), "m2");
        assert!(picked.excluded.is_empty());
        assert_eq!(pick_row(&list, &sel("m1", "m3", &[]), "m9"), sel("m1", "m3", &[]));
        // a dragged edge never crosses the other, and drops what fell out
        let moved = move_edge(&list, &sel("m2", "m4", &["m1", "m3"]), Edge::A, "m3");
        assert_eq!((moved.a.as_str(), moved.b.as_str()), ("m3", "m4"));
        assert_eq!(moved.excluded, ["m3"]);
        let moved = move_edge(&list, &sel("m2", "m3", &[]), Edge::B, "m1");
        assert_eq!((moved.a.as_str(), moved.b.as_str()), ("m2", "m2"));
        let moved = move_edge(&list, &sel("m1", "m3", &[]), Edge::B, "m9");
        assert_eq!(moved, sel("m1", "m3", &[]));
        // an arrow key on an edge
        let stepped = step_edge(&list, &sel("m1", "m2", &[]), Edge::B, 1);
        assert_eq!(stepped.b, "m3");
        let stepped = step_edge(&list, &sel("m1", "m4", &[]), Edge::B, 1);
        assert_eq!(stepped.b, "m4");
        let stepped = step_edge(&list, &sel("m2", "m3", &[]), Edge::A, -1);
        assert_eq!(stepped.a, "m1");
        assert_eq!(step_edge(&[], &sel("m1", "m2", &[]), Edge::A, 1), sel("m1", "m2", &[]));
    }

    #[test]
    fn the_runs_and_the_context() {
        let list = vec![
            message("m1", "2026-01-14T09:00:00Z"),
            message("m2", "2026-01-14T09:05:00Z"),
            message("m3", "2026-01-14T09:10:00Z"),
            message("m4", "2026-01-14T09:15:00Z"),
        ];
        // consecutive left-out rows share one line; an expanded one stays
        let runs = excluded_runs(&list, &sel("m1", "m4", &["m2", "m3"]), &[]);
        assert_eq!(runs.heads, [("m2".to_owned(), vec!["m2".to_owned(), "m3".to_owned()])]);
        assert_eq!(runs.hidden, ["m3"]);
        let runs = excluded_runs(&list, &sel("m1", "m4", &["m2", "m3"]), &["m3".to_owned()]);
        assert_eq!(runs.heads, [("m2".to_owned(), vec!["m2".to_owned()])]);
        assert!(runs.hidden.is_empty());
        let runs = excluded_runs(&list, &sel("m1", "m4", &["m1", "m3"]), &[]);
        assert_eq!(runs.heads.len(), 2);
        assert_eq!(runs.hidden, Vec::<String>::new());
        let runs = excluded_runs(&list, &sel("m1", "m4", &[]), &[]);
        assert!(runs.heads.is_empty());
        // the selection a thread's context starts from
        let context = Context {
            first_message_id: "m1".to_owned(),
            last_message_id: "m3".to_owned(),
            excluded_message_ids: vec!["m2".to_owned(), "m9".to_owned()],
            ..Context::default()
        };
        let from_context = selection_of(&list, Some(&context)).unwrap_or_default();
        assert_eq!((from_context.a.as_str(), from_context.b.as_str()), ("m1", "m3"));
        assert_eq!(from_context.excluded, ["m2"]);
        assert_eq!(selection_of(&list, None), None);
        let missing = Context { first_message_id: "m9".to_owned(), ..context.clone() };
        assert_eq!(selection_of(&list, Some(&missing)), None);
    }

    #[test]
    fn the_hidden_and_the_lingering() {
        // what the channel hides because of threads
        let mut range_root = message("m6", "2026-01-14T09:43:00Z");
        range_root.thread_start = Some(ThreadStart::default());
        let mut in_range = message("m7", "2026-01-14T09:50:00Z");
        in_range.thread_id = Some("m6".to_owned());
        let mut in_closed = message("m8", "2026-01-14T09:51:00Z");
        in_closed.thread_id = Some("t2".to_owned());
        let mut in_open = message("m9", "2026-01-14T09:52:00Z");
        in_open.thread_id = Some("t1".to_owned());
        let archived_root = message("t3", "2026-01-14T09:53:00Z");
        let list = vec![range_root, in_range, in_closed, in_open, archived_root];
        let threads = vec![thread("t1", "open"), thread("t2", "closed"), thread("t3", "archived")];
        assert_eq!(hidden_by_threads(&threads, &list), ["m7", "m8", "t3"]);
        // closed by itself, and the chip it shows
        let mut closed = thread("t2", "closed");
        assert!(closed_by_itself(&closed));
        closed.closed_by = Some("u1".to_owned());
        assert!(!closed_by_itself(&closed));
        assert_eq!(status_chip(&closed), "closed");
        let mut needs = thread("t1", "open");
        needs.working = true;
        assert_eq!(status_chip(&needs), "working");
        needs.needs_you = true;
        assert_eq!(status_chip(&needs), "needsYou");
        assert_eq!(status_chip(&thread("t3", "archived")), "archived");
        assert_eq!(status_chip(&thread("t1", "open")), "open");
        // how many messages it holds, where it opens, and the message its conversation opens at
        let mut plain = thread("t1", "open");
        plain.reply_count = 2;
        assert_eq!(thread_message_count(&plain), 3);
        let mut moved = plain.clone();
        moved.context = Some(Context { moved: true, count: 4, ..Context::default() });
        assert_eq!(thread_message_count(&moved), 2);
        let mut ranged = plain.clone();
        ranged.context = Some(Context { count: 4, ..Context::default() });
        assert_eq!(thread_message_count(&ranged), 6);
        assert!(opens_in_conversation(&thread("t1", "open")));
        let mut mission = thread("t4", "open");
        mission.channel_kind = "mission".to_owned();
        mission.mission = true;
        assert!(!opens_in_conversation(&mission));
        let mut dm = thread("t5", "open");
        dm.channel_kind = "dm".to_owned();
        assert!(opens_in_conversation(&dm));
        assert_eq!(thread_anchor(&plain).as_deref(), Some("t1"));
        assert_eq!(thread_anchor(&thread("t3", "archived")), None);
        let mut anchored = thread("t2", "open");
        anchored.channel_id = "c1".to_owned();
        anchored.context =
            Some(Context { first_message_id: "m1".to_owned(), channel_id: "c1".to_owned(), ..Context::default() });
        assert_eq!(thread_anchor(&anchored).as_deref(), Some("m1"));
        anchored.context = Some(Context {
            first_message_id: "m1".to_owned(),
            moved: true,
            channel_id: "c1".to_owned(),
            ..Context::default()
        });
        assert_eq!(thread_anchor(&anchored).as_deref(), Some("t2"));
        // work still on in it
        assert!(!has_thread_work(&plain));
        assert!(has_thread_work(&needs));
        let mut waiting = thread("t1", "open");
        waiting.wait = Some("approval".to_owned());
        assert!(has_thread_work(&waiting));
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["limits"]["gapMs"], 900_000);
        assert_eq!(state["limits"]["max"], 50);
        assert_eq!(state["suggested"]["first"], "m1");
        assert_eq!(state["suggested"]["last"], "m2");
        assert_eq!(state["suggested"]["ids"], json!(["m1", "m2"]));
        assert_eq!(state["title"], "Hola, esto es una prueba larga");
        assert_eq!(state["span"], "10:02–10:31");
        assert_eq!(state["spanDays"], "2026-01-14 10:02 – 2026-01-15 09:00");
        assert_eq!(state["selection"]["count"], 2);
        assert_eq!(state["selection"]["included"], json!(["m1", "m3"]));
        assert_eq!(state["picked"]["b"], "m4");
        assert_eq!(state["picked"]["excluded"], json!(["m2"]));
        assert_eq!(state["moved"]["b"], "m2");
        assert_eq!(state["moved"]["excluded"], json!(["m2"]));
        assert_eq!(state["stepped"]["b"], "m3");
        assert_eq!(state["runs"]["heads"][0]["head"], "m2");
        assert_eq!(state["runs"]["heads"][0]["rows"], json!(["m2", "m3", "m4"]));
        assert_eq!(state["runs"]["hidden"], json!(["m3", "m4"]));
        assert_eq!(state["hidden"], json!(["m7", "m8", "t3"]));
        assert_eq!(state["threads"]["chips"], json!(["working", "closed", "archived", "needsYou"]));
        assert_eq!(state["threads"]["counts"], json!([3, 3, 1, 1]));
        assert_eq!(state["threads"]["anchors"], json!(["t1", "m1", null, "t4"]));
        assert_eq!(state["threads"]["conversations"], json!([true, true, true, false]));
        assert_eq!(state["threads"]["work"], 2);
        assert_eq!(state["threads"]["byItself"], json!([false, true, false, false]));
        assert_eq!(state["context"]["a"], "m1");
        assert_eq!(state["start"]["count"], 3);
        assert_eq!(state["line"], "2 · 3");
    }
}
