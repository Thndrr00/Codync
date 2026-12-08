#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from Coucou's `NotchBuddy/Sources/App/SessionBoard.swift`: what each session
//! behind a pill shows when a client runs several at once — which one the pill shows (the most urgent,
//! held a few seconds so it does not flip), which one pops out into a pill of its own while it waits for
//! you, when it folds back, and how the places beside the focused pill are filled.
//!
//! `bdots_pill_sessions` holds one session per pill and when it is gone; this holds several behind the
//! same pill. Only `botInsights` uses this.

use serde_json::{Value, json};

/// Steps kept per session.
pub const MAX_STEPS: usize = 20;

/// A finished turn shows this long ahead of a sibling still working.
pub const FINISH_MOMENT_MS: u64 = 5_200;

/// A failed turn shows this long ahead of a sibling still working.
pub const ERROR_MOMENT_MS: u64 = 30_000;

/// A pill keeps showing a session this long before an equally urgent one may take over.
pub const MIN_HOLD_MS: u64 = 6_000;

/// A popped-out session stays out this long at least, so a quick answer does not flash it.
pub const MIN_POP_OUT_MS: u64 = 3_000;

/// A sibling silent this long does not make a waiting session pop out: nobody would keep its pill.
pub const SIBLING_QUIET_MS: u64 = 30 * 60_000;

/// The places beside the focused pill.
pub const PLACES: usize = 4;

/// The states that mean a session is waiting for you.
pub const WAITING_STATES: [&str; 2] = ["approval", "question"];

/// The states that mean a session is not doing anything.
pub const QUIET_STATES: [&str; 3] = ["idle", "sleeping", "dizzy"];

/// One session behind a pill.
#[derive(Clone, Debug, PartialEq)]
pub struct BoardSession {
    pub title: String,
    /// "idle", "working", "thinking", "searching", "approval", "question", "error", "finished"…
    pub state: String,
    pub steps: Vec<String>,
    /// The last message, once the turn ended.
    pub final_line: Option<String>,
    /// When it last did anything (ms).
    pub last_active: u64,
    /// When its last turn finished or failed (ms).
    pub ended_at: Option<u64>,
}

impl BoardSession {
    /// A session that just appeared.
    pub fn new(title: &str, state: &str, now: u64) -> Self {
        BoardSession {
            title: title.to_owned(),
            state: state.to_owned(),
            steps: Vec::new(),
            final_line: None,
            last_active: now,
            ended_at: None,
        }
    }
}

/// Whether a state waits for you.
pub fn is_waiting_state(state: &str) -> bool {
    WAITING_STATES.contains(&state)
}

/// Whether a state means nothing is happening.
pub fn is_quiet_state(state: &str) -> bool {
    QUIET_STATES.contains(&state)
}

/// Lower is more urgent: waiting for you, a turn that just failed, one that just finished, work in
/// progress, an older finish, idle.
pub fn rank(session: &BoardSession, waiting: bool, now: u64) -> u8 {
    if waiting {
        return 0;
    }
    let since = session.ended_at.map(|ended| now.saturating_sub(ended));
    match session.state.as_str() {
        "error" => {
            if since.is_some_and(|since| since < ERROR_MOMENT_MS) {
                1
            } else {
                4
            }
        }
        "finished" => {
            if since.is_some_and(|since| since < FINISH_MOMENT_MS) {
                2
            } else {
                4
            }
        }
        state if is_quiet_state(state) => 5,
        _ => 3,
    }
}

/// How a rank reads.
pub fn rank_label(rank: u8) -> &'static str {
    match rank {
        0 => "waiting",
        1 => "failed",
        2 => "finished",
        3 => "working",
        4 => "done",
        _ => "idle",
    }
}

/// The steps after one more, keeping only the last `MAX_STEPS`.
pub fn appended(steps: &[String], step: &str) -> Vec<String> {
    let mut next: Vec<String> = steps.to_vec();
    next.push(step.to_owned());
    let start = next.len().saturating_sub(MAX_STEPS);
    next[start..].to_vec()
}

/// The pill a popped-out session takes: "<pill>#2", "<pill>#3"…
pub fn popped_pill_id(pill: &str, number: u32) -> String {
    format!("{pill}#{number}")
}

/// The first free number from 2 up (1 is the pill itself).
pub fn free_number(taken: &[u32]) -> u32 {
    let mut candidate = 2;
    while taken.contains(&candidate) {
        candidate += 1;
    }
    candidate
}

/// The session a pill shows among those not popped out: the most urgent, then the one active last.
/// `ids` and `sessions` are the same length and line up by position.
pub fn best_of<'a>(ids: &[&'a str], sessions: &[BoardSession], waiting: &[&str], now: u64) -> Option<&'a str> {
    let first = ids.len().min(sessions.len());
    if first == 0 {
        return None;
    }
    let rank_at = |index: usize| -> u8 { rank(&sessions[index], waiting.contains(&ids[index]), now) };
    let mut best_index = 0usize;
    for index in 1..first {
        let (candidate, current) = (rank_at(index), rank_at(best_index));
        if candidate < current
            || (candidate == current && sessions[index].last_active > sessions[best_index].last_active)
        {
            best_index = index;
        }
    }
    Some(ids[best_index])
}

/// Whether the session on show keeps the pill: it is still there, the rival is no more urgent, and it
/// has not been shown long enough for a swap.
pub fn keeps_pill(current_rank: u8, rival_rank: u8, shown_ms: u64, still_there: bool) -> bool {
    still_there && current_rank <= rival_rank && shown_ms < MIN_HOLD_MS
}

/// Whether a session that starts waiting leaves the shared pill for one of its own.
pub fn should_pop_out(already_out: bool, newer_is_waiting: bool, sibling_active: bool) -> bool {
    !already_out && newer_is_waiting && sibling_active
}

/// Whether any other session behind the pill moved recently enough to keep the pill for itself.
pub fn sibling_active(last_actives: &[u64], self_last: u64, now: u64) -> bool {
    last_actives.iter().any(|last| *last != self_last && now.saturating_sub(*last) < SIBLING_QUIET_MS)
}

/// Whether a popped-out session may fold back: it no longer waits, it has been out long enough, or
/// nothing is left inside the pill.
pub fn should_fold(out_since: u64, waiting: bool, inside_empty: bool, now: u64) -> bool {
    inside_empty || (!waiting && now.saturating_sub(out_since) >= MIN_POP_OUT_MS)
}

/// When to look again at a popped-out session that must stay out a little longer.
pub fn fold_recheck(out_since: u64, waiting: bool) -> Option<u64> {
    if waiting {
        return None;
    }
    Some(out_since.saturating_add(MIN_POP_OUT_MS))
}

/// Whether the open card lists the sessions (more than one) instead of showing just the one.
pub fn lists_sessions(count: usize) -> bool {
    count > 1
}

/// A place beside the focused pill.
#[derive(Clone, Debug, PartialEq)]
pub enum Slot {
    Pill(String),
    Waiting(Vec<String>),
}

impl Slot {
    /// The place's id, for the card.
    pub fn id(&self) -> String {
        match self {
            Slot::Pill(id) => id.clone(),
            Slot::Waiting(_) => "waiting-stack".to_owned(),
        }
    }
}

/// One cell around the focused pill.
#[derive(Clone, Debug, PartialEq)]
pub struct Cell {
    pub id: String,
    pub state: String,
    pub popped_out: bool,
}

/// Fills the places beside the focused pill. Pills keep their order; a waiting one that would not show
/// takes a free place, else the place of the last idle pill, else of the last finished one. Waiting
/// pills left over become one "+N" place, and the ones waiting longest stay in sight.
pub fn slots(cells: &[Cell], places: usize) -> Vec<Slot> {
    let waits = |cell: &Cell| cell.popped_out || is_waiting_state(&cell.state);
    let in_place: Vec<&Cell> = cells.iter().filter(|cell| !cell.popped_out).collect();
    let mut visible: Vec<&Cell> = in_place.iter().copied().take(places).collect();
    let mut queue: Vec<&Cell> = cells.iter().filter(|cell| cell.popped_out).collect();
    queue.extend(in_place.iter().skip(places).copied().filter(|cell| waits(cell)));
    let mut placed: Vec<String> = Vec::new();
    let mut left: Vec<String> = Vec::new();
    for cell in queue {
        if visible.len() < places {
            visible.push(cell);
            placed.push(cell.id.clone());
        } else if let Some(index) = visible
            .iter()
            .rposition(|shown| !waits(shown) && matches!(shown.state.as_str(), "idle" | "sleeping"))
            .or_else(|| visible.iter().rposition(|shown| !waits(shown) && shown.state == "finished"))
        {
            visible[index] = cell;
            placed.push(cell.id.clone());
        } else {
            left.push(cell.id.clone());
        }
    }
    if left.is_empty() || visible.is_empty() {
        return visible.into_iter().map(|cell| Slot::Pill(cell.id.clone())).collect();
    }
    let newest = placed.last().and_then(|id| visible.iter().position(|cell| &cell.id == id));
    let covered = visible.remove(newest.unwrap_or(visible.len() - 1));
    let mut covered_ids = if waits(covered) { vec![covered.id.clone()] } else { Vec::new() };
    covered_ids.extend(left);
    visible
        .into_iter()
        .map(|cell| Slot::Pill(cell.id.clone()))
        .chain(std::iter::once(Slot::Waiting(covered_ids)))
        .collect()
}

/// The line a card shows: which session the pill holds and what it is doing.
pub fn board_line(session: Option<&BoardSession>, now: u64) -> String {
    match session {
        None => "No session behind this pill".to_owned(),
        Some(session) => format!(
            "{} · {} ({})",
            session.title,
            rank_label(rank(session, is_waiting_state(&session.state), now)),
            session.steps.len()
        ),
    }
}

/// Summary rows for the card.
pub fn summary(sessions: usize, waiting: usize, popped: usize) -> Vec<(&'static str, String)> {
    vec![
        ("sessions", crate::bdots_desk::compact_count(sessions as u64)),
        ("waiting", crate::bdots_desk::compact_count(waiting as u64)),
        ("popped", popped.to_string()),
        ("steps", MAX_STEPS.to_string()),
    ]
}

/// The state the card reads.
pub fn state(sessions: &[BoardSession], waiting: &[&str], now: u64) -> Value {
    let ids: Vec<&str> = sessions.iter().map(|session| session.title.as_str()).collect();
    let chosen = best_of(&ids, sessions, waiting, now);
    let chosen_rank = chosen.and_then(|id| {
        sessions
            .iter()
            .enumerate()
            .find(|(index, _)| ids[*index] == id)
            .map(|(index, session)| rank(session, waiting.contains(&ids[index]), now))
    });
    json!({
        "count": sessions.len(),
        "waiting": sessions.iter().filter(|session| is_waiting_state(&session.state)).count(),
        "shown": chosen,
        "rank": chosen_rank,
        "rankLabel": chosen_rank.map(rank_label),
        "lists": lists_sessions(sessions.len()),
        "line": board_line(sessions.first(), now),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn board() -> Vec<BoardSession> {
        vec![
            BoardSession::new("api", "working", 10),
            BoardSession::new("web", "finished", 20),
            BoardSession::new("docs", "approval", 30),
        ]
    }

    #[test]
    fn constants() {
        assert_eq!(MAX_STEPS, 20);
        assert_eq!((FINISH_MOMENT_MS, ERROR_MOMENT_MS), (5_200, 30_000));
        assert_eq!((MIN_HOLD_MS, MIN_POP_OUT_MS), (6_000, 3_000));
        assert_eq!(PLACES, 4);
        assert_eq!(WAITING_STATES, ["approval", "question"]);
        assert!(is_waiting_state("question"));
        assert!(!is_waiting_state("working"));
        assert!(is_quiet_state("dizzy"));
        assert!(!is_quiet_state("finished"));
    }

    #[test]
    fn urgency() {
        let mut session = BoardSession::new("x", "working", 0);
        assert_eq!(rank(&session, false, 0), 3);
        // waiting beats everything
        assert_eq!(rank(&session, true, 0), 0);
        // a fresh finish and a fresh failure jump ahead of work
        session.state = "finished".to_owned();
        session.ended_at = Some(0);
        assert_eq!(rank(&session, false, 1_000), 2);
        // an old finish falls behind work
        assert_eq!(rank(&session, false, 10_000), 4);
        session.state = "error".to_owned();
        assert_eq!(rank(&session, false, 1_000), 1);
        assert_eq!(rank(&session, false, 40_000), 4);
        // quiet states, and a failure with no end time, count as old
        session.state = "idle".to_owned();
        assert_eq!(rank(&session, false, 0), 5);
        session.state = "error".to_owned();
        session.ended_at = None;
        assert_eq!(rank(&session, false, 0), 4);
        assert_eq!(rank_label(0), "waiting");
        assert_eq!(rank_label(2), "finished");
        assert_eq!(rank_label(9), "idle");
    }

    #[test]
    fn steps_keep_the_last_twenty() {
        let mut steps: Vec<String> = Vec::new();
        for index in 0..25 {
            steps = appended(&steps, &format!("step {index}"));
        }
        assert_eq!(steps.len(), MAX_STEPS);
        assert_eq!(steps[0], "step 5");
        assert_eq!(steps[MAX_STEPS - 1], "step 24");
        assert_eq!(appended(&[], "first"), ["first"]);
    }

    #[test]
    fn popped_pills_and_numbers() {
        assert_eq!(popped_pill_id("agent_claude", 2), "agent_claude#2");
        assert_eq!(free_number(&[]), 2);
        assert_eq!(free_number(&[2, 3]), 4);
        assert_eq!(free_number(&[3]), 2);
        assert_eq!(free_number(&[2, 4]), 3);
    }

    #[test]
    fn the_most_urgent_then_the_newest() {
        let sessions = board();
        let ids = ["api", "web", "docs"];
        // docs waits for approval, so it wins over a fresh finish and work
        assert_eq!(best_of(&ids, &sessions, &["docs"], 100).as_deref(), Some("docs"));
        // without the waiting one, the fresh finish wins
        assert_eq!(best_of(&ids, &sessions, &[], 100).as_deref(), Some("web"));
        // once that finish goes stale, the working session wins
        assert_eq!(best_of(&ids, &sessions, &[], 60_000).as_deref(), Some("api"));
        // two of the same rank: the one active last
        let tied = vec![BoardSession::new("a", "working", 10), BoardSession::new("b", "working", 40)];
        assert_eq!(best_of(&["a", "b"], &tied, &[], 50).as_deref(), Some("b"));
        // nothing to show
        assert!(best_of(&[], &[], &[], 0).is_none());
    }

    #[test]
    fn holding_the_pill() {
        // the rival is less urgent: the shown one stays
        assert!(keeps_pill(2, 3, 10_000, true));
        // the rival is more urgent: the swap happens at once
        assert!(!keeps_pill(3, 0, 1_000, true));
        // the same rank, but the hold has run out: the swap happens
        assert!(!keeps_pill(3, 3, MIN_HOLD_MS, true));
        // a session that left does not hold anything
        assert!(!keeps_pill(3, 3, 0, false));
    }

    #[test]
    fn popping_out_and_folding_back() {
        // a waiting session with an active sibling leaves, once
        assert!(should_pop_out(false, true, true));
        assert!(!should_pop_out(true, true, true));
        assert!(!should_pop_out(false, false, true));
        // alone behind the pill: it stays
        assert!(!should_pop_out(false, true, false));
        // a sibling silent for hours does not count
        assert!(sibling_active(&[10, 50], 10, 60));
        assert!(!sibling_active(&[10], 10, 60));
        assert!(!sibling_active(&[10, 20], 10, 60 + SIBLING_QUIET_MS));
        // it folds once it no longer waits and has been out long enough
        assert!(should_fold(0, false, false, MIN_POP_OUT_MS));
        assert!(!should_fold(0, false, false, 1_000));
        assert!(!should_fold(0, true, false, 60_000));
        // nothing left inside: it folds at once
        assert!(should_fold(0, true, true, 0));
        assert_eq!(fold_recheck(1_000, false), Some(1_000 + MIN_POP_OUT_MS));
        assert_eq!(fold_recheck(1_000, true), None);
        assert!(lists_sessions(2));
        assert!(!lists_sessions(1));
        assert!(!lists_sessions(0));
    }

    #[test]
    fn the_places_beside_the_pill() {
        let cell = |id: &str, state: &str, popped: bool| Cell {
            id: id.to_owned(),
            state: state.to_owned(),
            popped_out: popped,
        };
        // four places, four cells: everyone keeps theirs
        let four = vec![
            cell("a", "working", false),
            cell("b", "idle", false),
            cell("c", "idle", false),
            cell("d", "working", false),
        ];
        let slots = slots(&four, 4);
        assert_eq!(slots.len(), 4);
        assert_eq!(slots[0], Slot::Pill("a".to_owned()));
        // a fifth waiting cell takes the last idle place
        let mut five = four.clone();
        five.push(cell("e", "approval", false));
        let slots = slots(&five, 4);
        assert_eq!(slots.len(), 4);
        assert!(slots.contains(&Slot::Pill("e".to_owned())));
        // two waiting cells with no idle place left become one "+N" place
        let mut six = four.clone();
        six.push(cell("e", "approval", false));
        six.push(cell("f", "question", false));
        let slots = slots(&six, 4);
        assert_eq!(slots.len(), 4);
        let stack = slots.iter().find(|slot| matches!(slot, Slot::Waiting(_))).unwrap();
        assert_eq!(stack.id(), "waiting-stack");
    }

    #[test]
    fn words_and_state() {
        let sessions = board();
        assert_eq!(board_line(Some(&sessions[0]), 100), "api · working (0)");
        assert_eq!(board_line(Some(&sessions[2]), 100), "docs · waiting (0)");
        assert_eq!(board_line(None, 100), "No session behind this pill");
        let state = state(&sessions, &["docs"], 100);
        assert_eq!(state["count"], 3);
        assert_eq!(state["waiting"], 1);
        assert_eq!(state["shown"], "docs");
        assert_eq!(state["rankLabel"], "waiting");
        assert_eq!(state["lists"], true);
        assert_eq!(summary(3, 1, 1).len(), 4);
        assert_eq!(summary(3, 1, 1)[2].1, "1");
    }
}
