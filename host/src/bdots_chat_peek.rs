#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `features/chat/peek.ts`, `chats/team-peek.ts` and `ui/toolbar-glass.ts`
//! (Apache 2.0): the agent peeking from under a conversation's end and the team peeking from under Chats — how far the
//! list is pulled past its end, what the face does with it, when the phone taps, who peeks and where each face stands —
//! with the iPhone toolbar's search field the team stands on.
//!
//! The face rises straight from the pull (no spring) and arrives as the pull reaches its mark; a wobble at the line never
//! taps twice. The team's outermost face arrives exactly at that mark, each step out starting later. Only `botInsights`
//! uses this.

use std::collections::BTreeSet;

use serde_json::{Value, json};

/// The face's box in points.
pub const PEEK_SIZE: f64 = 44.0;

/// Pulled this far past the end, the face is all the way up and the phone taps once.
pub const PEEK_AT: f64 = 56.0;

/// Back under this, the tap is ready for the same pull again.
pub const PEEK_REARM: f64 = 40.0;

/// How much of the face's box shows over the dock's edge all the way up.
pub const PEEK_RISE: f64 = 32.0;

/// At most this many faces: the right hand in the middle, two on each side.
pub const TEAM_PEEK_MAX: usize = 5;

/// Each step out from the middle starts rising this many points of pull later.
pub const TEAM_PEEK_STEP: f64 = 8.0;

/// Between two faces of the row.
pub const TEAM_PEEK_GAP: f64 = 8.0;

/// How far the row's outermost faces may reach over the round ends of the search field.
pub const TEAM_PEEK_OVER_END: f64 = 4.0;

/// The glass items' height.
const TOOLBAR_ITEMS: f64 = 48.0;

/// The glass's foot over the screen's bottom edge.
const TOOLBAR_FOOT: f64 = 28.0;

/// The items' margin in from each side.
const TOOLBAR_MARGIN: f64 = 28.0;

/// The room between the places button and the search field.
const TOOLBAR_SPACING: f64 = 12.0;

/// The glass's top edge, in points over the screen's bottom edge.
pub const TOOLBAR_TOP: f64 = TOOLBAR_FOOT + TOOLBAR_ITEMS;

/// A face's place in its box: `y` down, and its opacity.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pose {
    pub y: f64,
    pub opacity: f64,
}

/// Where the search field stands across a screen.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ToolbarField {
    pub left: f64,
    pub right: f64,
    pub flat_left: f64,
    pub flat_right: f64,
}

/// A conversation row the team peeks from.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PeekRow {
    pub kind: String,
    /// The agent of a DM.
    pub agent_id: Option<String>,
}

/// A face of the team's row.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TeamFace {
    pub id: String,
    pub rank: i64,
}

/// A message's author.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Author {
    pub kind: String,
    pub id: Option<String>,
}

/// How far a scroll view is pulled past its end, from one scroll event's own numbers.
pub fn past_end(offset_y: f64, content_height: f64, viewport_height: f64, inset_top: f64, inset_bottom: f64) -> f64 {
    let end = (-inset_top).max(content_height + inset_bottom - viewport_height);
    (offset_y - end).max(0.0)
}

/// The keyboard isn't moving under the finger: shut or all the way open.
pub fn keyboard_at_rest(progress: f64) -> bool {
    progress <= 0.01 || progress >= 0.99
}

/// What the face follows: the pull while the finger is on the list, less of it once it lets go; none while the keyboard moves.
pub fn next_pull(shown: f64, past: f64, dragging: bool, keyboard_still: bool) -> f64 {
    if !keyboard_still {
        return 0.0;
    }
    if dragging { past } else { shown.min(past) }
}

/// Armed once the pull reaches the mark; disarmed back under the rearm point.
pub fn armed_after(armed: bool, pull: f64) -> bool {
    if armed { pull >= PEEK_REARM } else { pull >= PEEK_AT }
}

/// Where the face stands in its box for a pull; reduced motion never moves it, it only fades in where it would arrive.
pub fn peek_pose(pull: f64, reduced: bool) -> Pose {
    let t = (pull / PEEK_AT).clamp(0.0, 1.0);
    if reduced {
        Pose { y: PEEK_SIZE - PEEK_RISE, opacity: t }
    } else {
        Pose { y: PEEK_SIZE - PEEK_RISE * t, opacity: (t * 2.0).min(1.0) }
    }
}

/// Who peeks: a DM's agent, elsewhere the agent who spoke last; nobody where only people talk.
pub fn peek_agent_of(dm_agent_id: Option<&str>, messages: &[Author]) -> Option<String> {
    if let Some(id) = dm_agent_id.filter(|id| !id.is_empty()) {
        return Some(id.to_owned());
    }
    messages
        .iter()
        .rev()
        .filter(|message| message.kind == "agent")
        .filter_map(|message| message.id.as_deref())
        .find(|id| !id.is_empty())
        .map(str::to_owned)
}

/// Where the search field stands across a screen `width` points wide.
pub fn toolbar_field(width: f64) -> ToolbarField {
    let left = TOOLBAR_MARGIN + TOOLBAR_ITEMS + TOOLBAR_SPACING;
    let right = width - TOOLBAR_MARGIN;
    let end = TOOLBAR_ITEMS / 2.0;
    ToolbarField { left, right, flat_left: left + end, flat_right: right - end }
}

/// A face's width in its box: its body centered, the widest it is (no accessory).
fn face_drawn() -> f64 {
    PEEK_SIZE * 0.86
}

/// How wide a row of `faces` is drawn, from the first face's left edge to the last one's right edge.
pub fn team_row_width(faces: usize) -> f64 {
    if faces == 0 {
        return 0.0;
    }
    faces as f64 * PEEK_SIZE + (faces as f64 - 1.0) * TEAM_PEEK_GAP - (PEEK_SIZE - face_drawn())
}

/// Who peeks: the right hand first, then the agents of the most recent DMs, each once; never a hidden agent.
pub fn team_peekers(
    right_hand_id: Option<&str>,
    rows: &[PeekRow],
    hidden: &BTreeSet<String>,
    max: usize,
) -> Vec<String> {
    let mut ids = Vec::new();
    let mut add = |id: &str| {
        if ids.len() < max && !hidden.contains(id) && !ids.iter().any(|seen| seen == id) {
            ids.push(id.to_owned());
        }
    };
    if let Some(right_hand) = right_hand_id.filter(|id| !id.is_empty()) {
        add(right_hand);
    }
    for row in rows.iter().filter(|row| row.kind == "dm") {
        if let Some(agent) = row.agent_id.as_deref() {
            add(agent);
        }
    }
    ids
}

/// The row left to right: the first face in the middle, the next ones out from it, each with its rank.
pub fn team_row(ids: &[String]) -> Vec<TeamFace> {
    let count = ids.len();
    let mut row: Vec<TeamFace> = vec![TeamFace::default(); count];
    if count == 0 {
        return row;
    }
    let middle = (count as f64 - 1.0) / 2.0;
    let mut slots: Vec<usize> = (0..count).collect();
    slots.sort_by(|left, right| {
        let distance = |slot: usize| (slot as f64 - middle).abs();
        distance(*left)
            .partial_cmp(&distance(*right))
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| left.cmp(right))
    });
    for (face, slot) in slots.into_iter().enumerate() {
        row[slot] = TeamFace { id: ids[face].clone(), rank: (slot as f64 - middle).abs().floor() as i64 };
    }
    row
}

/// Where the row's box's bottom edge stands, in points over the screen's bottom edge.
pub fn team_peek_floor(safe_bottom: f64, foot: f64, toolbar: bool) -> f64 {
    if toolbar { TOOLBAR_TOP } else { safe_bottom + foot }
}

/// Where the row stands across a screen `width` wide: its box's edges and how many faces it holds.
pub fn team_peek_span(width: f64, toolbar: bool) -> (f64, f64, usize) {
    if !toolbar {
        return (0.0, 0.0, TEAM_PEEK_MAX);
    }
    let field = toolbar_field(width);
    let room = field.flat_right - field.flat_left + 2.0 * TEAM_PEEK_OVER_END;
    let mut faces = TEAM_PEEK_MAX;
    while faces > 1 && team_row_width(faces) > room {
        faces -= 1;
    }
    (field.left, width - field.right, faces)
}

/// Where a face of the row stands for a pull: the middle one starts first, each step out later.
pub fn team_face_pose(pull: f64, rank: i64, last_rank: i64, reduced: bool) -> Pose {
    let span = PEEK_AT - last_rank as f64 * TEAM_PEEK_STEP;
    let t = ((pull - rank as f64 * TEAM_PEEK_STEP) / span).clamp(0.0, 1.0);
    if reduced {
        return Pose { y: PEEK_SIZE - PEEK_RISE, opacity: t };
    }
    Pose { y: PEEK_SIZE - PEEK_RISE * t, opacity: (t * 2.0).min(1.0) }
}

/// A pose for the card.
fn pose_json(pose: Pose) -> Value {
    json!({ "y": pose.y, "opacity": pose.opacity })
}

/// The state the card reads.
pub fn view() -> Value {
    let field = toolbar_field(390.0);
    let hidden = BTreeSet::from(["h1".to_owned()]);
    let rows = vec![
        PeekRow { kind: "dm".to_owned(), agent_id: Some("a1".to_owned()) },
        PeekRow { kind: "dm".to_owned(), agent_id: Some("h1".to_owned()) },
        PeekRow { kind: "dm".to_owned(), agent_id: Some("a1".to_owned()) },
        PeekRow { kind: "channel".to_owned(), agent_id: None },
        PeekRow { kind: "dm".to_owned(), agent_id: Some("a2".to_owned()) },
    ];
    let peekers = team_peekers(Some("rh"), &rows, &hidden, TEAM_PEEK_MAX);
    let row = team_row(&peekers);
    let wide = team_peek_span(390.0, true);
    let narrow = team_peek_span(320.0, true);
    let authors = vec![
        Author { kind: "person".to_owned(), id: Some("u1".to_owned()) },
        Author { kind: "agent".to_owned(), id: Some("a1".to_owned()) },
        Author { kind: "person".to_owned(), id: Some("u2".to_owned()) },
    ];
    json!({
        "headline": format!("{} faces · {:.0} top", TEAM_PEEK_MAX, TOOLBAR_TOP),
        "tone": "accent",
        "icon": "eye",
        "consts": {
            "size": PEEK_SIZE,
            "at": PEEK_AT,
            "rearm": PEEK_REARM,
            "rise": PEEK_RISE,
            "step": TEAM_PEEK_STEP,
            "gap": TEAM_PEEK_GAP,
            "overEnd": TEAM_PEEK_OVER_END,
            "max": TEAM_PEEK_MAX,
            "toolbarTop": TOOLBAR_TOP,
        },
        "field": { "left": field.left, "right": field.right, "flatLeft": field.flat_left, "flatRight": field.flat_right },
        "pull": {
            "past": past_end(500.0, 600.0, 400.0, 0.0, 20.0),
            "above": past_end(100.0, 600.0, 400.0, 0.0, 20.0),
            "rest": keyboard_at_rest(0.0),
            "moving": keyboard_at_rest(0.5),
            "dragging": next_pull(10.0, 30.0, true, true),
            "released": next_pull(30.0, 10.0, false, true),
            "movingKeyboard": next_pull(30.0, 30.0, true, false),
        },
        "arms": {
            "at": armed_after(false, PEEK_AT),
            "before": armed_after(false, PEEK_AT - 1.0),
            "held": armed_after(true, PEEK_REARM),
            "loose": armed_after(true, PEEK_REARM - 1.0),
        },
        "poses": {
            "up": pose_json(peek_pose(PEEK_AT, false)),
            "half": pose_json(peek_pose(PEEK_AT / 2.0, false)),
            "down": pose_json(peek_pose(0.0, false)),
            "reduced": pose_json(peek_pose(PEEK_AT, true)),
        },
        "who": {
            "dm": peek_agent_of(Some("a9"), &authors),
            "last": peek_agent_of(None, &authors),
            "peopleOnly": peek_agent_of(None, &authors[..1]),
        },
        "team": {
            "peekers": peekers,
            "row": row.iter().map(|face| json!({ "id": face.id, "rank": face.rank })).collect::<Vec<_>>(),
            "width5": team_row_width(5),
            "width1": team_row_width(1),
            "width0": team_row_width(0),
            "floor": team_peek_floor(34.0, 44.0, false),
            "floorToolbar": team_peek_floor(34.0, 44.0, true),
            "wide": { "left": wide.0, "right": wide.1, "faces": wide.2 },
            "narrow": { "left": narrow.0, "right": narrow.1, "faces": narrow.2 },
            "middle": pose_json(team_face_pose(PEEK_AT, 0, 2, false)),
            "outer": pose_json(team_face_pose(PEEK_AT, 2, 2, false)),
            "reduced": pose_json(team_face_pose(PEEK_AT, 2, 2, true)),
        },
        "line": format!("{} · {}", peekers.len(), TEAM_PEEK_MAX),
        "summary": [
            { "key": "faces", "value": TEAM_PEEK_MAX.to_string() },
            { "key": "peekers", "value": peekers.len().to_string() },
            { "key": "toolbar", "value": TOOLBAR_TOP.to_string() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pull() {
        // 600 + 20 - 400 = 220 end; 500 is 280 past it
        assert_eq!(past_end(500.0, 600.0, 400.0, 0.0, 20.0), 280.0);
        assert_eq!(past_end(100.0, 600.0, 400.0, 0.0, 20.0), 0.0);
        // a conversation shorter than the screen ends at its top (inset top room)
        assert_eq!(past_end(10.0, 100.0, 400.0, 30.0, 0.0), 40.0);
        assert!(keyboard_at_rest(0.0));
        assert!(keyboard_at_rest(1.0));
        assert!(keyboard_at_rest(0.01));
        assert!(!keyboard_at_rest(0.5));
        // the pull while dragging, less once released, none while the keyboard moves
        assert_eq!(next_pull(10.0, 30.0, true, true), 30.0);
        assert_eq!(next_pull(30.0, 10.0, false, true), 10.0);
        assert_eq!(next_pull(30.0, 30.0, true, false), 0.0);
        // armed at the mark, held until the rearm point
        assert!(armed_after(false, PEEK_AT));
        assert!(!armed_after(false, PEEK_AT - 1.0));
        assert!(armed_after(true, PEEK_REARM));
        assert!(!armed_after(true, PEEK_REARM - 1.0));
        // the face rises straight with the pull and fades in by half of it
        let up = peek_pose(PEEK_AT, false);
        assert_eq!(up.y, PEEK_SIZE - PEEK_RISE);
        assert_eq!(up.opacity, 1.0);
        let half = peek_pose(PEEK_AT / 2.0, false);
        assert_eq!(half.y, PEEK_SIZE - PEEK_RISE / 2.0);
        assert_eq!(half.opacity, 1.0);
        let low = peek_pose(PEEK_AT / 4.0, false);
        assert_eq!(low.opacity, 0.5);
        assert_eq!(peek_pose(0.0, false).y, PEEK_SIZE);
        // reduced motion: in place, fading
        let reduced = peek_pose(PEEK_AT, true);
        assert_eq!(reduced.y, PEEK_SIZE - PEEK_RISE);
        assert_eq!(reduced.opacity, 1.0);
        // who peeks: a DM's agent, else the last agent, nothing for people alone
        let authors = vec![
            Author { kind: "person".to_owned(), id: Some("u1".to_owned()) },
            Author { kind: "agent".to_owned(), id: Some("a1".to_owned()) },
            Author { kind: "agent".to_owned(), id: None },
        ];
        assert_eq!(peek_agent_of(Some("a9"), &authors).as_deref(), Some("a9"));
        assert_eq!(peek_agent_of(None, &authors).as_deref(), Some("a1"));
        assert_eq!(peek_agent_of(None, &authors[..1]), None);
    }

    #[test]
    fn the_toolbar() {
        let field = toolbar_field(390.0);
        assert_eq!(field.left, 88.0);
        assert_eq!(field.right, 362.0);
        assert_eq!(field.flat_left, 112.0);
        assert_eq!(field.flat_right, 338.0);
        assert_eq!(TOOLBAR_TOP, 76.0);
    }

    #[test]
    fn the_team() {
        // the row's width: bodies only, the gap between them
        assert!((team_row_width(5) - (5.0 * PEEK_SIZE + 4.0 * TEAM_PEEK_GAP - PEEK_SIZE * 0.14)).abs() < 1e-9);
        assert!((team_row_width(1) - PEEK_SIZE * 0.86).abs() < 1e-9);
        assert_eq!(team_row_width(0), 0.0);
        // who peeks: the right hand first, each once, never a hidden one
        let hidden = BTreeSet::from(["h1".to_owned()]);
        let rows = vec![
            PeekRow { kind: "dm".to_owned(), agent_id: Some("a1".to_owned()) },
            PeekRow { kind: "dm".to_owned(), agent_id: Some("h1".to_owned()) },
            PeekRow { kind: "dm".to_owned(), agent_id: Some("a1".to_owned()) },
            PeekRow { kind: "channel".to_owned(), agent_id: Some("a2".to_owned()) },
            PeekRow { kind: "dm".to_owned(), agent_id: Some("a3".to_owned()) },
        ];
        let peekers = team_peekers(Some("rh"), &rows, &hidden, 5);
        assert_eq!(peekers, ["rh", "a1", "a3"]);
        assert_eq!(team_peekers(None, &rows, &hidden, 2), ["a1", "a3"]);
        // the row: the first face in the middle, the next ones out from it
        let ids: Vec<String> = ["a", "b", "c", "d", "e"].iter().map(|id| (*id).to_owned()).collect();
        let row = team_row(&ids);
        assert_eq!(row[2].id, "a");
        assert_eq!(row[2].rank, 0);
        assert_eq!((row[1].id.as_str(), row[1].rank), ("b", 1));
        assert_eq!((row[3].id.as_str(), row[3].rank), ("c", 1));
        assert_eq!((row[0].id.as_str(), row[0].rank), ("d", 2));
        assert_eq!((row[4].id.as_str(), row[4].rank), ("e", 2));
        // an even row starts left of the middle
        let even = team_row(&ids[..4]);
        assert_eq!((even[1].id.as_str(), even[1].rank), ("a", 0));
        assert_eq!((even[2].id.as_str(), even[2].rank), ("b", 0));
        assert_eq!((even[0].id.as_str(), even[0].rank), ("c", 1));
        assert_eq!((even[3].id.as_str(), even[3].rank), ("d", 1));
        assert!(team_row(&[]).is_empty());
        // where it stands: on the tab bar's safe area and foot, or on the toolbar's glass
        assert_eq!(team_peek_floor(34.0, 44.0, false), 78.0);
        assert_eq!(team_peek_floor(34.0, 44.0, true), TOOLBAR_TOP);
        let wide = team_peek_span(390.0, true);
        assert_eq!(wide.0, 88.0);
        assert_eq!(wide.1, 28.0);
        assert_eq!(wide.2, 4);
        assert_eq!(team_peek_span(390.0, false), (0.0, 0.0, TEAM_PEEK_MAX));
        // a narrow field shows fewer
        let narrow = team_peek_span(320.0, true);
        assert!(narrow.2 <= TEAM_PEEK_MAX);
        // the faces rise, each step out later; the outermost arrives at the mark
        let middle = team_face_pose(PEEK_AT, 0, 2, false);
        assert_eq!(middle.y, PEEK_SIZE - PEEK_RISE);
        let outer = team_face_pose(PEEK_AT, 2, 2, false);
        assert_eq!(outer.y, PEEK_SIZE - PEEK_RISE);
        let early = team_face_pose(20.0, 2, 2, false);
        assert!(early.y > middle.y);
        let reduced = team_face_pose(PEEK_AT, 2, 2, true);
        assert_eq!(reduced.y, PEEK_SIZE - PEEK_RISE);
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["consts"]["toolbarTop"], 76.0);
        assert_eq!(state["field"]["left"], 88.0);
        assert_eq!(state["pull"]["past"], 280.0);
        assert_eq!(state["arms"]["at"], true);
        assert_eq!(state["poses"]["up"]["opacity"], 1.0);
        assert_eq!(state["poses"]["half"]["y"], PEEK_SIZE - PEEK_RISE / 2.0);
        assert_eq!(state["who"]["dm"], "a9");
        assert_eq!(state["who"]["peopleOnly"], null);
        assert_eq!(state["team"]["peekers"], json!(["rh", "a1", "a2"]));
        assert_eq!(state["team"]["row"][1]["id"], "rh");
        assert_eq!(state["team"]["floorToolbar"], 76.0);
        assert_eq!(state["team"]["wide"]["faces"], 4);
        assert_eq!(state["summary"][0]["key"], "faces");
    }
}
