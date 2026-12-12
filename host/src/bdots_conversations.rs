#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `apps/mobile/src/features/chats/logic.ts` (Apache 2.0): one list of
//! conversations — channels, direct messages, threads and missions — newest activity first, plus what waits on the
//! person, the sections it is grouped into and why the list didn't load.
//!
//! A row's badge is its mentions of me in a channel (even while muted), else its unread; a quiet #general is left out
//! of a personal workspace; favorites lead while their strip is hidden; the right hand keeps its own field; closed
//! threads and finished missions go after the live ones. A mission's state follows its status and what waits on me.
//! Only `botInsights` uses this.
//!
//! `bdots_markdown` owns `plain_line`; `bdots_groups` previews room messages, which this doesn't render.

use serde_json::{Value, json};

/// Rows Recentes shows on the home before "See all".
pub const RECENT_MAX: usize = 20;

/// Conversas' collapsible sections, in order.
pub const HOME_SECTIONS: &[&str] = &["continue", "widgets", "pinned", "recent", "otherChannels"];

/// Threads' collapsible sections, in order.
pub const THREAD_SECTIONS: &[&str] = &["missions", "threads"];

/// A mission a thread carries.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Mission {
    pub id: String,
    pub agent_id: String,
    pub status: String,
    pub plan_done: u64,
    pub plan_total: u64,
    pub waiting_you: u64,
}

/// One conversation in the list.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Row {
    /// `channel`, `dm`, `thread` or `mission`.
    pub kind: String,
    pub key: String,
    pub channel_id: String,
    pub name: String,
    /// Who a DM is with: `agent` or `person`.
    pub with_type: String,
    pub with_id: String,
    /// A thread's channel kind: `dm` or `channel`.
    pub channel_kind: String,
    pub channel_name: String,
    pub dm_with_name: Option<String>,
    pub mission: Option<Mission>,
    pub closed: bool,
    pub working: bool,
    pub needs_you: bool,
    pub unread: u64,
    pub mentions: u64,
    pub muted: bool,
    /// The latest activity, ISO: compared as plain text, which orders them as a collation would.
    pub at: Option<String>,
}

/// Where a mission stands, for its second line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MissionState {
    Working,
    Waiting,
    Paused,
    Done,
    Canceled,
    Active,
    Proposed,
}

impl MissionState {
    /// The state's key for the card.
    pub fn as_str(self) -> &'static str {
        match self {
            MissionState::Working => "working",
            MissionState::Waiting => "waiting",
            MissionState::Paused => "paused",
            MissionState::Done => "done",
            MissionState::Canceled => "canceled",
            MissionState::Active => "active",
            MissionState::Proposed => "proposed",
        }
    }
}

/// Why the list didn't load.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trouble {
    pub kind: &'static str,
    pub problem: Option<String>,
}

/// The relay line an agent received but people never read.
fn without_relay_line(text: &str) -> &str {
    let trimmed = text.trim_start();
    if !trimmed.starts_with("[@") {
        return text;
    }
    let Some(close) = trimmed.find(']') else { return text };
    let inside = &trimmed[..close];
    if inside.contains(" mentioned you in ") && inside.contains("so it reaches you here") {
        return trimmed[close + 1..].trim_start();
    }
    text
}

/// A text as a row's line: plain, one space between words, no relay line.
fn preview_of(text: &str) -> String {
    crate::bdots_markdown::plain_line(without_relay_line(text), 200)
}

/// Every message with replies is a thread on the server; the list shows the ones that are conversations of their own.
pub fn is_listed_thread(state: &str, mission: bool, title: &str, context: bool, people: usize) -> bool {
    if state == "archived" {
        return false;
    }
    if mission || !title.trim().is_empty() || context {
        return true;
    }
    people >= 2
}

/// A thread's title: its own, else the start of what it replies to.
pub fn thread_title(title: &str, root_text: &str) -> String {
    let trimmed = title.trim();
    if trimmed.is_empty() { preview_of(root_text) } else { trimmed.to_owned() }
}

/// Two of the server's times, the later first, as a comparator.
pub fn latest_first(a: &str, b: &str) -> i8 {
    if a < b {
        1
    } else if a > b {
        -1
    } else {
        0
    }
}

/// Who a channel's or DM's badge counts: mentions of me in a channel (red), else its unread.
pub fn row_badge(row: &Row) -> (u64, bool) {
    let mentions = if row.kind == "channel" { row.mentions } else { 0 };
    if mentions > 0 { (mentions, true) } else { (row.unread, false) }
}

/// The "N unread" count: conversations with something unread.
pub fn unread_conversations(rows: &[Row]) -> usize {
    rows.iter().filter(|row| row.unread > 0).count()
}

/// The badge of Conversas: joined channels and DMs with something unread.
pub fn unread_conversation_count(channels: &[(bool, bool, u64)], dms: &[u64]) -> usize {
    let channels = channels.iter().filter(|entry| entry.0 && !entry.1 && entry.2 > 0).count();
    let dms = dms.iter().filter(|unread| **unread > 0).count();
    channels + dms
}

/// Which list a row belongs to: agent DMs, channels, DMs with people, threads and missions.
pub fn kind_of(row: &Row) -> &'static str {
    match row.kind.as_str() {
        "channel" => "channels",
        "dm" if row.with_type == "agent" => "agents",
        "dm" => "people",
        _ => "threads",
    }
}

/// Conversas' Recentes: every DM and channel, threads and missions left out.
pub fn recent_rows(rows: &[Row]) -> Vec<Row> {
    rows.iter().filter(|row| kind_of(row) != "threads").cloned().collect()
}

/// A conversation's key among favorites; null for a thread.
pub fn favorite_key_of(row: &Row) -> Option<String> {
    match row.kind.as_str() {
        "channel" => Some(format!("channel:{}", row.channel_id)),
        "dm" => {
            let kind = if kind_of(row) == "agents" { "agent" } else { "person" };
            Some(format!("{kind}:{}", row.with_id))
        }
        _ => None,
    }
}

/// Recentes while the strip of favorites is hidden: the favorites lead, in their activity order.
pub fn favorites_first(rows: &[Row], favorites: &[String]) -> Vec<Row> {
    let is_favorite = |row: &Row| favorite_key_of(row).is_some_and(|key| favorites.contains(&key));
    let mut out: Vec<Row> = rows.iter().filter(|row| is_favorite(row)).cloned().collect();
    out.extend(rows.iter().filter(|row| !is_favorite(row)).cloned());
    out
}

/// #general with nothing new in it: no unread message and no mention of me.
pub fn is_quiet_general(row: &Row) -> bool {
    row.kind == "channel" && row.name == "general" && row.unread == 0 && row.mentions == 0
}

/// The rows without a quiet #general when a personal workspace hides it.
pub fn without_quiet_general(rows: &[Row], hide: bool) -> Vec<Row> {
    if hide { rows.iter().filter(|row| !is_quiet_general(row)).cloned().collect() } else { rows.to_vec() }
}

/// A DM with an agent this phone never talked to, as a row to start.
fn starter_row(agent_id: &str) -> Row {
    Row {
        kind: "dm".to_owned(),
        key: format!("a:{agent_id}"),
        with_type: "agent".to_owned(),
        with_id: agent_id.to_owned(),
        ..Row::default()
    }
}

/// The right hand's own row, out of the list's rows: its DM, or one to start.
pub fn right_hand_pin(rows: &[Row], agent_id: Option<&str>) -> (Option<Row>, Vec<Row>) {
    let Some(agent_id) = agent_id else { return (None, rows.to_vec()) };
    let is_it = |row: &Row| row.kind == "dm" && row.with_type == "agent" && row.with_id == agent_id;
    let pin = rows.iter().find(|row| is_it(row)).cloned().unwrap_or_else(|| starter_row(agent_id));
    (Some(pin), rows.iter().filter(|row| !is_it(row)).cloned().collect())
}

/// The count on You ▸ Work's Threads row: thread and mission rows with something unread.
pub fn unread_thread_count(rows: &[Row]) -> usize {
    rows.iter().filter(|row| kind_of(row) == "threads" && row.unread > 0).count()
}

/// The sections the person collapsed, out of `keys`, in their order.
pub fn parse_collapsed(raw: Option<&str>, keys: &[&str]) -> Vec<String> {
    let parsed = raw.and_then(|text| serde_json::from_str::<Value>(text).ok());
    let Some(items) = parsed.as_ref().and_then(Value::as_array) else { return Vec::new() };
    keys.iter()
        .filter(|key| items.iter().any(|item| item.as_str() == Some(**key)))
        .map(|key| (*key).to_owned())
        .collect()
}

/// Collapses or opens a section, in the sections' order.
pub fn toggle_collapsed(list: &[String], key: &str, keys: &[&str]) -> Vec<String> {
    let on = list.iter().any(|item| item == key);
    if keys.is_empty() {
        return if on {
            list.iter().filter(|item| item.as_str() != key).cloned().collect()
        } else {
            let mut out = list.to_vec();
            out.push(key.to_owned());
            out
        };
    }
    keys.iter()
        .filter(|known| if **known == key { !on } else { list.iter().any(|item| item.as_str() == **known) })
        .map(|known| (*known).to_owned())
        .collect()
}

/// Missions, then threads, each by latest activity; empty ones left out.
pub fn thread_sections(rows: &[Row]) -> Vec<(&'static str, Vec<Row>)> {
    let over = |row: &Row| {
        let finished =
            row.mission.as_ref().is_some_and(|mission| mission.status == "done" || mission.status == "canceled");
        if row.kind == "thread" { row.closed } else { finished }
    };
    [("missions", "mission"), ("threads", "thread")]
        .into_iter()
        .filter_map(|(section, kind)| {
            let all: Vec<Row> = rows.iter().filter(|row| row.kind == kind).cloned().collect();
            if all.is_empty() {
                return None;
            }
            let mut settled: Vec<Row> = all.iter().filter(|row| !over(row)).cloned().collect();
            settled.extend(all.iter().filter(|row| over(row)).cloned());
            Some((section, settled))
        })
        .collect()
}

/// Where a mission stands, for its second line.
pub fn mission_state(mission: Option<&Mission>, working: bool, needs_you: bool) -> Option<MissionState> {
    let mission = mission?;
    if mission.status == "canceled" {
        return Some(MissionState::Canceled);
    }
    if mission.status == "done" {
        return Some(MissionState::Done);
    }
    if mission.status == "active" && working {
        return Some(MissionState::Working);
    }
    if mission.waiting_you > 0 || needs_you {
        return Some(MissionState::Waiting);
    }
    match mission.status.as_str() {
        "paused" => Some(MissionState::Paused),
        "awaiting_close" => Some(MissionState::Done),
        "proposed" => Some(MissionState::Proposed),
        _ => Some(MissionState::Active),
    }
}

/// Where a thread or mission lives: `(is_with, name)`, or none when unknown.
fn row_place(row: &Row) -> Option<(bool, String)> {
    if row.channel_kind == "dm" {
        let name = row.dm_with_name.as_deref().unwrap_or("").trim();
        return if name.is_empty() { None } else { Some((true, name.to_owned())) };
    }
    let name = row.channel_name.trim();
    if name.is_empty() { None } else { Some((false, name.to_owned())) }
}

/// A Threads row's lines: what it is and where, the state or the last reply, and its badge.
pub fn thread_row_lines(row: &Row) -> Value {
    let place = row_place(row);
    let location = place.map(|(is_with, name)| if is_with { name } else { format!("#{name}") });
    let state = mission_state(row.mission.as_ref(), row.working, row.needs_you);
    let progress =
        row.mission.as_ref().map(|mission| json!({ "done": mission.plan_done, "total": mission.plan_total }));
    let badge = row.mission.as_ref().map_or(row.unread, |mission| mission.waiting_you);
    json!({
        "kind": if row.kind == "mission" { "mission" } else { "thread" },
        "where": location,
        "state": state.map(MissionState::as_str),
        "progress": progress,
        "badge": badge,
    })
}

/// Agents' questions still open in the inbox, as `(kind, done)`.
pub fn open_question_count(items: &[(String, bool)]) -> usize {
    items.iter().filter(|entry| entry.0 == "agent_question" && !entry.1).count()
}

/// The count next to "Waiting on you": requests, mission items and open questions.
pub fn waiting_total(approvals: u64, missions: &[(u64, u64)], questions: u64) -> u64 {
    approvals + missions.iter().map(|(reviews, decisions)| reviews + decisions).sum::<u64>() + questions
}

/// Why Conversas didn't load: offline, the server answered, it is down, or what its check says.
pub fn server_trouble(offline: bool, check_ok: Option<bool>, problem: &str, tailnet: bool) -> Trouble {
    if offline {
        return Trouble { kind: "offline", problem: None };
    }
    if check_ok == Some(true) {
        return Trouble { kind: "answered", problem: None };
    }
    let problem = if problem.is_empty() { "unreachable" } else { problem };
    if problem == "unreachable" && !tailnet {
        return Trouble { kind: "down", problem: None };
    }
    Trouble { kind: "problem", problem: Some(problem.to_owned()) }
}

/// A closed section's one count: the unread across its conversations (a muted channel's mentions).
pub fn closed_unread(rows: &[Row]) -> u64 {
    rows.iter()
        .map(|row| {
            if row.unread > 0 {
                row.unread
            } else if row.kind == "channel" {
                row.mentions
            } else {
                0
            }
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mission(status: &str, waiting_you: u64) -> Mission {
        Mission {
            id: "m1".to_owned(),
            agent_id: "ada".to_owned(),
            status: status.to_owned(),
            plan_done: 1,
            plan_total: 3,
            waiting_you,
        }
    }

    fn channel(name: &str, unread: u64, mentions: u64) -> Row {
        Row {
            kind: "channel".to_owned(),
            key: format!("c:{name}"),
            channel_id: name.to_owned(),
            name: name.to_owned(),
            channel_kind: "channel".to_owned(),
            channel_name: name.to_owned(),
            unread,
            mentions,
            at: Some(format!("2026-12-11T0{unread}:00:00Z")),
            ..Row::default()
        }
    }

    fn dm(with_type: &str, id: &str, name: &str, unread: u64) -> Row {
        Row {
            kind: "dm".to_owned(),
            key: format!("d:{id}"),
            channel_id: format!("dm-{id}"),
            name: name.to_owned(),
            with_type: with_type.to_owned(),
            with_id: id.to_owned(),
            channel_kind: "dm".to_owned(),
            dm_with_name: Some(name.to_owned()),
            unread,
            at: Some(format!("2026-12-11T0{unread}:30:00Z")),
            ..Row::default()
        }
    }

    fn thread(title: &str, closed: bool, unread: u64) -> Row {
        Row {
            kind: "thread".to_owned(),
            key: format!("t:{title}"),
            channel_id: "c1".to_owned(),
            name: title.to_owned(),
            channel_kind: "channel".to_owned(),
            channel_name: "vendas".to_owned(),
            closed,
            unread,
            at: Some("2026-12-11T08:00:00Z".to_owned()),
            ..Row::default()
        }
    }

    #[test]
    fn constants() {
        assert_eq!(RECENT_MAX, 20);
        assert_eq!(HOME_SECTIONS.len(), 5);
        assert_eq!(THREAD_SECTIONS, ["missions", "threads"]);
    }

    #[test]
    fn what_counts_as_a_listed_thread() {
        assert!(!is_listed_thread("archived", true, "", false, 9));
        assert!(is_listed_thread("open", true, "", false, 0));
        assert!(is_listed_thread("open", false, "Plan", false, 0));
        assert!(is_listed_thread("open", false, "", true, 0));
        assert!(is_listed_thread("open", false, "", false, 2));
        assert!(!is_listed_thread("open", false, "  ", false, 1));
    }

    #[test]
    fn a_thread_title() {
        assert_eq!(thread_title(" Plan ", "anything"), "Plan");
        assert_eq!(thread_title("", "**Fix** the *bug*"), "Fix the bug");
        // the relay line the agent received never shows
        let root = "[@ada mentioned you in #general, where you aren't a member, so it reaches you here] Ready.";
        assert_eq!(thread_title("", root), "Ready.");
        // a bracket that isn't the relay line stays
        assert!(thread_title("", "[note] Keep this").contains("Keep this"));
    }

    #[test]
    fn the_later_one_first() {
        assert_eq!(latest_first("2026-12-11T09:00:00Z", "2026-12-11T08:00:00Z"), -1);
        assert_eq!(latest_first("a", "b"), 1);
        assert_eq!(latest_first("b", "b"), 0);
    }

    #[test]
    fn a_rows_badge() {
        assert_eq!(row_badge(&channel("vendas", 4, 0)), (4, false));
        // a channel's mentions lead, and are red
        assert_eq!(row_badge(&channel("vendas", 4, 2)), (2, true));
        // a DM has no mentions to count
        let mut direct = dm("agent", "ada", "Ada", 3);
        direct.mentions = 5;
        assert_eq!(row_badge(&direct), (3, false));
    }

    #[test]
    fn the_unread_counts() {
        let rows = vec![channel("a", 2, 0), channel("b", 0, 3), dm("person", "p1", "Bo", 1)];
        assert_eq!(unread_conversations(&rows), 2);
        // joined, unmuted channels with something new, and DMs with something unread
        let channels = [(true, false, 2), (true, true, 5), (false, false, 5), (true, false, 0)];
        assert_eq!(unread_conversation_count(&channels, &[1, 0, 3]), 3);
        let threads = vec![thread("one", false, 1), thread("two", false, 0), channel("c", 0, 0)];
        assert_eq!(unread_thread_count(&threads), 1);
    }

    #[test]
    fn the_kinds_and_the_recent_rows() {
        let rows = vec![
            channel("vendas", 1, 0),
            dm("agent", "ada", "Ada", 0),
            dm("person", "p1", "Bo", 0),
            thread("Plan", false, 0),
        ];
        let kinds: Vec<&str> = rows.iter().map(|row| kind_of(row)).collect();
        assert_eq!(kinds, ["channels", "agents", "people", "threads"]);
        let recent = recent_rows(&rows);
        assert_eq!(recent.len(), 3);
        // a conversation's key among favorites
        assert_eq!(favorite_key_of(&rows[0]).as_deref(), Some("channel:vendas"));
        assert_eq!(favorite_key_of(&rows[1]).as_deref(), Some("agent:ada"));
        assert_eq!(favorite_key_of(&rows[2]).as_deref(), Some("person:p1"));
        assert_eq!(favorite_key_of(&rows[3]), None);
    }

    #[test]
    fn favorites_lead() {
        let rows = vec![channel("general", 0, 0), dm("agent", "ada", "Ada", 0), channel("vendas", 0, 0)];
        let favorites = vec!["channel:vendas".to_owned(), "agent:ada".to_owned()];
        let ordered = favorites_first(&rows, &favorites);
        assert_eq!(ordered[0].name, "Ada");
        assert_eq!(ordered[1].name, "vendas");
        assert_eq!(ordered[2].name, "general");
        // an unknown favorite holds no place
        assert_eq!(favorites_first(&rows, &["channel:none".to_owned()]).len(), 3);
    }

    #[test]
    fn the_quiet_general() {
        let quiet = channel("general", 0, 0);
        assert!(is_quiet_general(&quiet));
        assert!(!is_quiet_general(&channel("general", 1, 0)));
        assert!(!is_quiet_general(&channel("general", 0, 2)));
        assert!(!is_quiet_general(&channel("vendas", 0, 0)));
        let rows = vec![quiet, channel("vendas", 0, 0)];
        assert_eq!(without_quiet_general(&rows, true).len(), 1);
        assert_eq!(without_quiet_general(&rows, false).len(), 2);
    }

    #[test]
    fn the_right_hand_keeps_its_own_field() {
        let rows = vec![dm("agent", "ada", "Ada", 0), channel("vendas", 0, 0)];
        let (pin, rest) = right_hand_pin(&rows, Some("ada"));
        assert_eq!(pin.unwrap().with_id, "ada");
        assert_eq!(rest.len(), 1);
        // never talked to: a row to start, with no channel
        let (pin, rest) = right_hand_pin(&rows, Some("bea"));
        let pin = pin.unwrap();
        assert_eq!((pin.with_id.as_str(), pin.channel_id.as_str()), ("bea", ""));
        assert_eq!(rest.len(), 2);
        // no right hand for this person
        let (pin, rest) = right_hand_pin(&rows, None);
        assert!(pin.is_none());
        assert_eq!(rest.len(), 2);
    }

    #[test]
    fn the_collapsed_sections() {
        let raw = r#"["recent","bogus","continue","recent"]"#;
        assert_eq!(parse_collapsed(Some(raw), HOME_SECTIONS), ["continue", "recent"]);
        assert!(parse_collapsed(None, HOME_SECTIONS).is_empty());
        assert!(parse_collapsed(Some("{}"), HOME_SECTIONS).is_empty());
        let list = vec!["continue".to_owned()];
        // opening a section keeps the order and the others
        assert_eq!(toggle_collapsed(&list, "continue", HOME_SECTIONS), Vec::<String>::new());
        assert_eq!(toggle_collapsed(&list, "recent", HOME_SECTIONS), ["continue", "recent"]);
        assert_eq!(toggle_collapsed(&list, "bogus", HOME_SECTIONS), ["continue"]);
        // with no known keys, the others stay as they were
        let list = vec!["continue".to_owned(), "x".to_owned()];
        assert_eq!(toggle_collapsed(&list, "x", &[]), ["continue"]);
        assert_eq!(toggle_collapsed(&list, "y", &[]), ["continue", "x", "y"]);
    }

    #[test]
    fn the_thread_sections() {
        let mut finished = thread("Done", false, 0);
        finished.kind = "mission".to_owned();
        finished.mission = Some(mission("done", 0));
        let mut running = thread("Working", false, 0);
        running.kind = "mission".to_owned();
        running.mission = Some(mission("active", 0));
        running.working = true;
        let rows = vec![finished, thread("Open", false, 0), thread("Closed", true, 0), running];
        let sections = thread_sections(&rows);
        assert_eq!(sections.len(), 2);
        assert_eq!(sections[0].0, "missions");
        // live first, the finished one after
        assert_eq!(sections[0].1[0].name, "Working");
        assert_eq!(sections[0].1[1].name, "Done");
        assert_eq!(sections[1].0, "threads");
        assert_eq!(sections[1].1[0].name, "Open");
        assert_eq!(sections[1].1[1].name, "Closed");
        // no threads, no section
        assert_eq!(thread_sections(&[channel("a", 0, 0)]).len(), 0);
    }

    #[test]
    fn where_a_mission_stands() {
        assert_eq!(mission_state(None, true, true), None);
        assert_eq!(mission_state(Some(&mission("active", 0)), true, false), Some(MissionState::Working));
        assert_eq!(mission_state(Some(&mission("active", 2)), false, false), Some(MissionState::Waiting));
        assert_eq!(mission_state(Some(&mission("active", 0)), false, true), Some(MissionState::Waiting));
        assert_eq!(mission_state(Some(&mission("paused", 0)), false, false), Some(MissionState::Paused));
        assert_eq!(mission_state(Some(&mission("done", 2)), false, false), Some(MissionState::Done));
        assert_eq!(mission_state(Some(&mission("canceled", 2)), false, false), Some(MissionState::Canceled));
        assert_eq!(mission_state(Some(&mission("awaiting_close", 0)), false, false), Some(MissionState::Done));
        assert_eq!(mission_state(Some(&mission("proposed", 0)), false, false), Some(MissionState::Proposed));
        assert_eq!(mission_state(Some(&mission("active", 0)), false, false), Some(MissionState::Active));
        assert_eq!(MissionState::Working.as_str(), "working");
    }

    #[test]
    fn a_thread_rows_lines() {
        let mut row = thread("Plan", false, 2);
        row.mission = Some(mission("active", 1));
        row.kind = "mission".to_owned();
        row.working = true;
        let lines = thread_row_lines(&row);
        assert_eq!(lines["kind"], "mission");
        assert_eq!(lines["where"], "#vendas");
        assert_eq!(lines["state"], "working");
        assert_eq!(lines["progress"]["done"], 1);
        assert_eq!(lines["progress"]["total"], 3);
        assert_eq!(lines["badge"], 1);
        // a DM's place is who it is with
        let mut direct = thread("Plan", false, 2);
        direct.channel_kind = "dm".to_owned();
        direct.dm_with_name = Some("Theo".to_owned());
        let lines = thread_row_lines(&direct);
        assert_eq!(lines["where"], "Theo");
        assert_eq!(lines["kind"], "thread");
        assert_eq!(lines["badge"], 2);
        // nowhere to say: null
        let mut lost = thread("Plan", false, 0);
        lost.channel_name = "  ".to_owned();
        lost.channel_kind = "channel".to_owned();
        assert_eq!(thread_row_lines(&lost)["where"], Value::Null);
    }

    #[test]
    fn what_waits_on_me() {
        let items =
            [("agent_question".to_owned(), false), ("agent_question".to_owned(), true), ("approval".to_owned(), false)];
        assert_eq!(open_question_count(&items), 1);
        assert_eq!(waiting_total(2, &[(1, 2), (0, 1)], 3), 2 + 3 + 3);
        assert_eq!(waiting_total(0, &[], 0), 0);
    }

    #[test]
    fn why_the_list_did_not_load() {
        assert_eq!(server_trouble(true, None, "", false), Trouble { kind: "offline", problem: None });
        assert_eq!(
            server_trouble(false, Some(true), "unreachable", false),
            Trouble { kind: "answered", problem: None }
        );
        // off a tailnet, a server that worked before and doesn't answer is down
        assert_eq!(server_trouble(false, Some(false), "unreachable", false), Trouble { kind: "down", problem: None });
        // else what its check says
        assert_eq!(
            server_trouble(false, Some(false), "unauthorized", true),
            Trouble { kind: "problem", problem: Some("unauthorized".to_owned()) }
        );
        assert_eq!(
            server_trouble(false, None, "unreachable", true),
            Trouble { kind: "problem", problem: Some("unreachable".to_owned()) }
        );
    }

    #[test]
    fn a_closed_sections_count() {
        let rows = vec![channel("a", 3, 0), channel("muted", 0, 4), dm("person", "p1", "Bo", 0)];
        assert_eq!(closed_unread(&rows), 7);
        assert_eq!(closed_unread(&[]), 0);
    }
}
