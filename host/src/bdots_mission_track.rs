#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `features/missions/logic.ts` (Apache 2.0): a mission's plan as a strip of
//! cells (dropped items left out), "5 of 12", what still waits on you, the decisions taken (newest first), the sessions
//! on the computer now with their minutes, whole hours since it started, the plan's own rows, the recommended option and
//! where a mission works.
//!
//! A plan's items win over its counts when the server sends them; waiting for people counts as moving. Times are epoch
//! milliseconds, already read from the server's timestamps. Only `botInsights` uses this.
//!
//! `bdots_missions` draws the plan's counts; this reads the track and the waits.

use serde_json::{Value, json};

/// A plan item's cell.
pub const TRACK_CELLS: &[&str] = &["done", "run", "todo"];

/// The states of a mission still being worked on.
pub const OPEN_MISSION_STATES: &[&str] = &["proposed", "active", "paused", "awaiting_close"];

/// A mission's plan, as the server sends it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Plan {
    /// The items' statuses; empty when the server sent none.
    pub items: Vec<String>,
    pub total: i64,
    pub done: i64,
    pub doing: Option<i64>,
    pub waiting: i64,
    pub running_tasks: i64,
}

/// What waits on this person in a mission.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Pending {
    pub decisions: i64,
    pub reviews: i64,
    pub commands: i64,
    pub deliveries: Option<i64>,
    pub provisional: i64,
}

/// A decision taken on a mission.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Decision {
    pub id: String,
    pub status: String,
    pub chosen: bool,
    pub chosen_at: Option<i64>,
    pub created_at: i64,
    pub recommendation: Option<String>,
    pub options: Vec<String>,
}

/// A review waiting on this person.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Review {
    pub id: String,
    pub status: String,
}

/// A task on the computer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Task {
    pub id: String,
    pub mission_id: String,
    pub status: String,
    pub started_at: Option<i64>,
    pub created_at: i64,
}

/// The cards "waiting on you" shows on a mission.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WaitingCards {
    pub reviews: Vec<String>,
    pub decisions: Vec<String>,
}

/// A cell of the plan's strip.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrackCell {
    Done,
    Run,
    Todo,
}

impl TrackCell {
    pub fn as_str(self) -> &'static str {
        match self {
            TrackCell::Done => "done",
            TrackCell::Run => "run",
            TrackCell::Todo => "todo",
        }
    }
}

/// One cell per plan item (dropped ones left out); waiting for people counts as moving.
pub fn track_cell(status: &str) -> Option<TrackCell> {
    match status {
        "dropped" => None,
        "done" => Some(TrackCell::Done),
        "doing" | "waiting_you" => Some(TrackCell::Run),
        _ => Some(TrackCell::Todo),
    }
}

/// The strip of the plan's items, dropped ones left out.
pub fn track_cells(items: &[String]) -> Vec<TrackCell> {
    items.iter().filter_map(|status| track_cell(status)).collect()
}

/// The strip of a mission: its items when the server sent them, else the counts (done, moving, to do).
pub fn mission_track(plan: &Plan) -> Vec<TrackCell> {
    if plan.items.iter().any(|status| status != "dropped") {
        return track_cells(&plan.items);
    }
    let total = plan.total.max(0);
    let done = total.min(plan.done.max(0));
    let run = (total - done).min((plan.doing.unwrap_or(plan.running_tasks) + plan.waiting).max(0));
    let todo = (total - done - run).max(0);
    let mut out = vec![TrackCell::Done; done as usize];
    out.extend(vec![TrackCell::Run; run as usize]);
    out.extend(vec![TrackCell::Todo; todo as usize]);
    out
}

/// "5 of 12": dropped items don't count.
pub fn plan_progress(plan: &Plan) -> (i64, i64) {
    if plan.items.is_empty() {
        return (plan.done, plan.total);
    }
    let live: Vec<&String> = plan.items.iter().filter(|status| status.as_str() != "dropped").collect();
    (live.iter().filter(|status| status.as_str() == "done").count() as i64, live.len() as i64)
}

/// Still being worked on (controls and the pinned card).
pub fn is_open_mission(status: &str) -> bool {
    OPEN_MISSION_STATES.contains(&status)
}

/// How many things wait on this person in the mission (its decisions and reviews, when they may act).
pub fn waiting_count(pending: &Pending, can_act: bool) -> i64 {
    if !can_act {
        return 0;
    }
    pending.decisions + pending.reviews + pending.commands + pending.deliveries.unwrap_or(0) + pending.provisional
}

/// The cards "waiting on you" shows: pending reviews, then pending (or provisional) decisions.
pub fn waiting_cards(reviews: &[Review], decisions: &[Decision]) -> WaitingCards {
    WaitingCards {
        reviews: reviews.iter().filter(|review| review.status == "pending").map(|review| review.id.clone()).collect(),
        decisions: decisions
            .iter()
            .filter(|decision| decision.status == "pending" || decision.status == "provisional")
            .map(|decision| decision.id.clone())
            .collect(),
    }
}

/// Decisions already taken, newest first.
pub fn taken_decisions(decisions: &[Decision]) -> Vec<Decision> {
    let mut out: Vec<Decision> =
        decisions.iter().filter(|decision| decision.status == "taken" && decision.chosen).cloned().collect();
    out.sort_by(|left, right| {
        right.chosen_at.unwrap_or(right.created_at).cmp(&left.chosen_at.unwrap_or(left.created_at))
    });
    out
}

/// Sessions on the computer right now (this mission's running tasks), newest first.
pub fn live_sessions(tasks: &[Task], mission_id: &str) -> Vec<Task> {
    let mut out: Vec<Task> = tasks
        .iter()
        .filter(|task| task.mission_id == mission_id && (task.status == "running" || task.status == "queued"))
        .cloned()
        .collect();
    out.sort_by(|left, right| {
        right.started_at.unwrap_or(right.created_at).cmp(&left.started_at.unwrap_or(left.created_at))
    });
    out
}

/// Whole minutes a session has been running.
pub fn session_minutes(task: &Task, now: i64) -> i64 {
    ((now - task.started_at.unwrap_or(task.created_at)) / 60_000).max(0)
}

/// Whole hours of work since it started; none before it starts.
pub fn hours_since(started: Option<i64>, now: i64) -> Option<i64> {
    started.map(|started| ((now - started) / 3_600_000).max(0))
}

/// The plan's rows, in order, without dropped items.
pub fn plan_rows(items: &[String]) -> Vec<String> {
    items.iter().filter(|status| status.as_str() != "dropped").cloned().collect()
}

/// The recommended option of a decision, if it is one of them.
pub fn recommended_option(decision: &Decision) -> Option<String> {
    decision.recommendation.as_ref().filter(|recommendation| decision.options.contains(recommendation)).cloned()
}

/// Where a mission works, as a key: the Cloud's computer is never off, it isn't answering.
pub fn mission_computer_key(online: bool, cloud: bool) -> &'static str {
    if online {
        "mobile.mission.computerOn"
    } else if cloud {
        "mobile.mission.computerNotAnswering"
    } else {
        "mobile.mission.computerOff"
    }
}

/// The state the card reads.
pub fn view() -> Value {
    let items =
        vec!["done".to_owned(), "doing".to_owned(), "dropped".to_owned(), "todo".to_owned(), "waiting_you".to_owned()];
    let plan = Plan { items: items.clone(), total: 5, done: 1, doing: Some(1), waiting: 1, running_tasks: 2 };
    let counted = Plan { items: Vec::new(), total: 5, done: 1, doing: Some(1), waiting: 1, running_tasks: 2 };
    let decisions = vec![
        Decision {
            id: "d1".to_owned(),
            status: "taken".to_owned(),
            chosen: true,
            chosen_at: Some(200),
            created_at: 100,
            recommendation: Some("A".to_owned()),
            options: vec!["A".to_owned(), "B".to_owned()],
        },
        Decision {
            id: "d2".to_owned(),
            status: "taken".to_owned(),
            chosen: true,
            chosen_at: None,
            created_at: 300,
            recommendation: Some("C".to_owned()),
            options: vec!["A".to_owned()],
        },
        Decision {
            id: "d3".to_owned(),
            status: "pending".to_owned(),
            chosen: false,
            chosen_at: None,
            created_at: 50,
            recommendation: None,
            options: Vec::new(),
        },
        Decision {
            id: "d4".to_owned(),
            status: "provisional".to_owned(),
            chosen: false,
            chosen_at: None,
            created_at: 60,
            recommendation: None,
            options: Vec::new(),
        },
        Decision {
            id: "d5".to_owned(),
            status: "taken".to_owned(),
            chosen: false,
            chosen_at: Some(100),
            created_at: 100,
            recommendation: None,
            options: Vec::new(),
        },
    ];
    let reviews = vec![
        Review { id: "r1".to_owned(), status: "pending".to_owned() },
        Review { id: "r2".to_owned(), status: "done".to_owned() },
    ];
    let tasks = vec![
        Task {
            id: "t1".to_owned(),
            mission_id: "m1".to_owned(),
            status: "running".to_owned(),
            started_at: Some(1_000),
            created_at: 900,
        },
        Task {
            id: "t2".to_owned(),
            mission_id: "m1".to_owned(),
            status: "queued".to_owned(),
            started_at: None,
            created_at: 1_200,
        },
        Task {
            id: "t3".to_owned(),
            mission_id: "m1".to_owned(),
            status: "done".to_owned(),
            started_at: Some(1_300),
            created_at: 800,
        },
        Task {
            id: "t4".to_owned(),
            mission_id: "m2".to_owned(),
            status: "running".to_owned(),
            started_at: Some(1_400),
            created_at: 700,
        },
    ];
    let waiting = waiting_cards(&reviews, &decisions);
    let taken = taken_decisions(&decisions);
    let sessions = live_sessions(&tasks, "m1");
    let now = 1_000_000;
    json!({
        "headline": format!("{} cells · {} waiting", mission_track(&plan).len(), waiting_count(&Pending { decisions: 1, reviews: 1, commands: 0, deliveries: Some(0), provisional: 1 }, true)),
        "tone": "accent",
        "icon": "point.3.connected.trianglepath.dotted",
        "cells": TRACK_CELLS,
        "openStates": OPEN_MISSION_STATES,
        "track": {
            "items": mission_track(&plan).iter().map(|cell| cell.as_str()).collect::<Vec<_>>(),
            "counted": mission_track(&counted).iter().map(|cell| cell.as_str()).collect::<Vec<_>>(),
            "single": track_cell("doing").map(TrackCell::as_str),
            "dropped": track_cell("dropped").map(TrackCell::as_str),
        },
        "progress": {
            "items": plan_progress(&plan),
            "counted": plan_progress(&counted),
        },
        "mission": {
            "active": is_open_mission("active"),
            "done": is_open_mission("done"),
            "waiting": waiting_count(&Pending { decisions: 1, reviews: 2, commands: 3, deliveries: Some(4), provisional: 5 }, true),
            "noAct": waiting_count(&Pending { decisions: 1, reviews: 2, commands: 3, deliveries: Some(4), provisional: 5 }, false),
            "cards": { "reviews": waiting.reviews, "decisions": waiting.decisions },
            "taken": taken.iter().map(|decision| decision.id.clone()).collect::<Vec<_>>(),
            "recommended": recommended_option(&decisions[0]),
            "notRecommended": recommended_option(&decisions[1]),
            "rows": plan_rows(&items),
            "computer": {
                "on": mission_computer_key(true, false),
                "cloud": mission_computer_key(false, true),
                "off": mission_computer_key(false, false),
            },
        },
        "sessions": {
            "live": sessions.iter().map(|task| task.id.clone()).collect::<Vec<_>>(),
            "minutes": sessions.first().map(|task| session_minutes(task, now)),
            "hours": hours_since(Some(now - 14 * 3_600_000), now),
            "noHours": hours_since(None, now),
        },
        "line": format!("{} · {}", mission_track(&plan).len(), taken.len()),
        "summary": [
            { "key": "cells", "value": mission_track(&plan).len().to_string() },
            { "key": "waiting", "value": waiting.reviews.len().to_string() },
            { "key": "sessions", "value": sessions.len().to_string() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan(items: &[&str]) -> Plan {
        Plan { items: items.iter().map(|status| (*status).to_owned()).collect(), ..Plan::default() }
    }

    fn decision(id: &str, status: &str, chosen: bool, at: Option<i64>, created: i64) -> Decision {
        Decision {
            id: id.to_owned(),
            status: status.to_owned(),
            chosen,
            chosen_at: at,
            created_at: created,
            recommendation: None,
            options: Vec::new(),
        }
    }

    fn task(id: &str, mission: &str, status: &str, started: Option<i64>, created: i64) -> Task {
        Task {
            id: id.to_owned(),
            mission_id: mission.to_owned(),
            status: status.to_owned(),
            started_at: started,
            created_at: created,
        }
    }

    #[test]
    fn the_track() {
        assert_eq!(track_cell("done"), Some(TrackCell::Done));
        assert_eq!(track_cell("doing"), Some(TrackCell::Run));
        assert_eq!(track_cell("waiting_you"), Some(TrackCell::Run));
        assert_eq!(track_cell("todo"), Some(TrackCell::Todo));
        assert_eq!(track_cell("dropped"), None);
        // the items, dropped ones left out
        let items = plan(&["done", "dropped", "doing", "waiting_you", "todo"]);
        assert_eq!(
            mission_track(&items).iter().map(|cell| cell.as_str()).collect::<Vec<_>>(),
            ["done", "run", "run", "todo"]
        );
        // a plan with no items goes by its counts
        let counted = Plan { items: Vec::new(), total: 6, done: 2, doing: Some(1), waiting: 1, running_tasks: 2 };
        assert_eq!(
            mission_track(&counted).iter().map(|cell| cell.as_str()).collect::<Vec<_>>(),
            ["done", "done", "run", "run", "todo", "todo"]
        );
        // counts held to the total
        let over = Plan { items: Vec::new(), total: 3, done: 5, doing: Some(4), waiting: 4, running_tasks: 0 };
        assert_eq!(mission_track(&over).len(), 3);
        // progress: dropped items don't count
        assert_eq!(plan_progress(&items), (1, 4));
        assert_eq!(plan_progress(&counted), (2, 6));
        // open states
        for state in OPEN_MISSION_STATES {
            assert!(is_open_mission(state));
        }
        assert!(!is_open_mission("done"));
        assert!(!is_open_mission("canceled"));
        // the rows
        assert_eq!(plan_rows(&items.items), ["done", "doing", "waiting_you", "todo"]);
    }

    #[test]
    fn the_waits_and_the_decisions() {
        let pending = Pending { decisions: 1, reviews: 2, commands: 3, deliveries: Some(4), provisional: 5 };
        assert_eq!(waiting_count(&pending, true), 15);
        assert_eq!(waiting_count(&pending, false), 0);
        let no_deliveries = Pending { deliveries: None, ..pending.clone() };
        assert_eq!(waiting_count(&no_deliveries, true), 11);
        // the cards: pending reviews, pending or provisional decisions
        let reviews = vec![
            Review { id: "r1".to_owned(), status: "pending".to_owned() },
            Review { id: "r2".to_owned(), status: "done".to_owned() },
        ];
        let decisions = vec![
            decision("d1", "pending", false, None, 1),
            decision("d2", "provisional", false, None, 2),
            decision("d3", "taken", true, Some(3), 3),
        ];
        let cards = waiting_cards(&reviews, &decisions);
        assert_eq!(cards.reviews, ["r1"]);
        assert_eq!(cards.decisions, ["d1", "d2"]);
        // taken ones, newest first (its chosen time, else when it was made)
        let taken = taken_decisions(&decisions);
        assert_eq!(taken.iter().map(|decision| decision.id.as_str()).collect::<Vec<_>>(), ["d3"]);
        let many = vec![
            decision("a", "taken", true, Some(10), 1),
            decision("b", "taken", true, None, 50),
            decision("c", "taken", false, Some(99), 99),
        ];
        assert_eq!(taken_decisions(&many).iter().map(|decision| decision.id.as_str()).collect::<Vec<_>>(), ["b", "a"]);
        // the recommended option, when it is one of them
        let mut recommended = decision("d", "taken", true, None, 1);
        recommended.recommendation = Some("A".to_owned());
        recommended.options = vec!["A".to_owned(), "B".to_owned()];
        assert_eq!(recommended_option(&recommended).as_deref(), Some("A"));
        recommended.recommendation = Some("C".to_owned());
        assert_eq!(recommended_option(&recommended), None);
        assert_eq!(recommended_option(&decision("e", "taken", true, None, 1)), None);
    }

    #[test]
    fn the_sessions() {
        let tasks = vec![
            task("t1", "m1", "running", Some(1_000), 900),
            task("t2", "m1", "queued", None, 1_200),
            task("t3", "m1", "done", Some(1_300), 800),
            task("t4", "m2", "running", Some(1_400), 700),
            task("t5", "m1", "running", Some(1_500), 700),
        ];
        // this mission's running or queued, newest first
        assert_eq!(
            live_sessions(&tasks, "m1").iter().map(|task| task.id.as_str()).collect::<Vec<_>>(),
            ["t5", "t2", "t1"]
        );
        assert!(live_sessions(&tasks, "m3").is_empty());
        // whole minutes since it started, else since it was made
        let now = 1_000_000;
        assert_eq!(session_minutes(&tasks[0], now), 16);
        let queued = Task { id: "q".to_owned(), created_at: now - 120_000, ..Task::default() };
        assert_eq!(session_minutes(&queued, now), 2);
        assert_eq!(session_minutes(&Task { created_at: now + 1_000, ..Task::default() }, now), 0);
        // whole hours since it started; none before
        assert_eq!(hours_since(Some(now - 14 * 3_600_000), now), Some(14));
        assert_eq!(hours_since(Some(now + 1_000), now), Some(0));
        assert_eq!(hours_since(None, now), None);
        // where it works
        assert_eq!(mission_computer_key(true, false), "mobile.mission.computerOn");
        assert_eq!(mission_computer_key(false, true), "mobile.mission.computerNotAnswering");
        assert_eq!(mission_computer_key(false, false), "mobile.mission.computerOff");
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["track"]["items"], json!(["done", "run", "run", "todo"]));
        assert_eq!(state["track"]["counted"], json!(["done", "run", "run", "todo", "todo"]));
        assert_eq!(state["track"]["dropped"], null);
        assert_eq!(state["progress"]["items"], json!([1, 4]));
        assert_eq!(state["mission"]["waiting"], 15);
        assert_eq!(state["mission"]["noAct"], 0);
        assert_eq!(state["mission"]["cards"]["reviews"], json!(["r1"]));
        assert_eq!(state["mission"]["taken"], json!(["d2", "d1"]));
        assert_eq!(state["mission"]["recommended"], "A");
        assert_eq!(state["mission"]["notRecommended"], null);
        assert_eq!(state["mission"]["computer"]["cloud"], "mobile.mission.computerNotAnswering");
        assert_eq!(state["sessions"]["live"], json!(["t2", "t1"]));
        assert_eq!(state["sessions"]["hours"], 14);
        assert_eq!(state["summary"][0]["key"], "cells");
    }
}
