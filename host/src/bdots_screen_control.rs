#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's
//! `apps/desktop/src/main/core/services/screenControl.ts` (Apache 2.0): the live view's Watching /
//! Take control — everyone watching sees the screen, nobody's input reaches it until someone takes
//! control, and one person at a time has it until they give it back, close the view, or go quiet.
//!
//! `bdots_live_frames` decides how good a frame is sent; this decides whose input reaches the
//! screen. Only `botInsights` uses this.

use serde_json::{Value, json};

/// How long control may go without input before it goes back.
pub const CONTROL_IDLE_MS: u64 = 60_000;

/// A renewal is only told to the views when it moved the deadline this much (input comes often).
pub const TELL_AFTER_MS: u64 = 1_000;

/// The ways a person reaches the screen.
pub const CONTROL_VIA: [&str; 2] = ["gateway", "vnc"];

/// Who has control now, as a view reads it: `None` renders as nobody.
const NOBODY: &str = "";

/// The result of asking for control.
pub fn take_key(held: Option<&str>, key: &str, name: &str) -> Result<String, String> {
    match held {
        Some(other) if other != key => {
            Err(format!("{name} has control right now; they give it back, close their view, or it times out."))
        }
        _ => Ok(key.to_owned()),
    }
}

/// Whether a holder is the one who has it.
pub fn holds(held: Option<&str>, key: &str) -> bool {
    held.is_some_and(|other| other == key)
}

/// The new deadline after a touch: the idle time starts again from now.
pub fn renewed_deadline(now: u64) -> u64 {
    now.saturating_add(CONTROL_IDLE_MS)
}

/// Whether a renewal moved the deadline enough to tell the views.
pub fn tells_views(previous: u64, next: u64) -> bool {
    next.saturating_sub(previous) > TELL_AFTER_MS
}

/// How long a hold has left, never below zero.
pub fn left_ms(expires_at: u64, now: u64) -> u64 {
    expires_at.saturating_sub(now)
}

/// Whether a hold has run out (nobody's input came in time).
pub fn expired(expires_at: u64, now: u64) -> bool {
    expires_at <= now
}

/// The control a view shows: who has it, since when and how long is left.
pub fn control(id: &str, name: &str, via: &str, since: u64, expires_at: u64, now: u64) -> Value {
    json!({
        "id": id,
        "name": if name.trim().is_empty() { "Somebody" } else { name },
        "via": if CONTROL_VIA.contains(&via) { via } else { "gateway" },
        "since": since,
        "expiresAt": expires_at,
        "left": left_ms(expires_at, now),
    })
}

/// What a view shows when nobody has control.
pub fn nobody() -> Value {
    json!({ "name": NOBODY, "left": 0 })
}

/// How a hold's channel is written (`conn:3`, `vnc:7`).
pub fn holder_key(via: &str, number: u64) -> String {
    let prefix = if via == "vnc" { "vnc" } else { "conn" };
    format!("{prefix}:{number}")
}

/// The channel a key names, when it is one of ours.
pub fn parse_holder_key(key: &str) -> Option<(String, u64)> {
    let (prefix, number) = key.split_once(':')?;
    if !matches!(prefix, "conn" | "vnc") {
        return None;
    }
    let number: u64 = number.parse().ok()?;
    Some((prefix.to_owned(), number))
}

/// The id a hold is made with: its prefix and a number.
pub fn hold_id(number: u64) -> String {
    format!("ctl_{number}")
}

/// Whether a hold may be taken: nobody has it, or the one who does is asking again.
pub fn may_take(held: Option<&str>, key: &str) -> bool {
    held.is_none_or(|other| other == key)
}

/// Whether a release takes effect: only the holder may give it back.
pub fn may_release(held: Option<&str>, key: &str) -> bool {
    holds(held, key)
}

/// How a view says who is watching and whether it may take control.
pub fn view_state(held: Option<&str>, key: &str, now: u64, expires_at: Option<u64>) -> Value {
    let mine = holds(held, key);
    let free = held.is_none() || (expires_at.is_some_and(|expires| expired(expires, now)));
    json!({
        "mine": mine,
        "free": free,
        "canTake": mine || free,
        "watching": !mine,
    })
}

/// The line a view reads: who has it, or that it is free.
pub fn control_line(held: Option<&str>, name: Option<&str>) -> String {
    match held {
        None => "Nobody has control".to_owned(),
        Some(_) => {
            let name = name.unwrap_or("").trim();
            if name.is_empty() { "Somebody has control".to_owned() } else { format!("{name} has control") }
        }
    }
}

/// The icon a view shows for the state.
pub fn control_icon(held: bool, mine: bool) -> &'static str {
    match (held, mine) {
        (false, _) => "eye",
        (true, true) => "cursorarrow.rays",
        (true, false) => "lock",
    }
}

/// The tone a view paints the state with.
pub fn control_tone(held: bool, mine: bool) -> &'static str {
    match (held, mine) {
        (false, _) => "secondary",
        (true, true) => "accent",
        (true, false) => "attention",
    }
}

/// Whether a bot's computer step must wait for the person to be done.
pub fn blocks_bots(held: bool) -> bool {
    held
}

/// Summary rows for the card.
pub fn summary(held: bool, via: &str, left: u64) -> Vec<(&'static str, String)> {
    let now = 0;
    vec![
        ("control", if held { "taken" } else { "free" }.to_owned()),
        ("via", if via.is_empty() { "-".to_owned() } else { via.to_owned() }),
        ("left", crate::bdots_pair_grants::time_left(left, now)),
        ("idle", crate::bdots_pair_grants::time_left(CONTROL_IDLE_MS, now)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants() {
        assert_eq!(CONTROL_IDLE_MS, 60_000);
        assert_eq!(TELL_AFTER_MS, 1_000);
        assert_eq!(CONTROL_VIA.len(), 2);
    }

    #[test]
    fn taking() {
        assert!(may_take(None, "conn:1"));
        assert!(may_take(Some("conn:1"), "conn:1"));
        assert!(!may_take(Some("conn:2"), "conn:1"));
        assert_eq!(take_key(None, "conn:1", "Ana"), Ok("conn:1".to_owned()));
        assert_eq!(take_key(Some("conn:1"), "conn:1", "Ana"), Ok("conn:1".to_owned()));
        let refused = take_key(Some("vnc:2"), "conn:1", "Ana").unwrap_err();
        assert!(refused.contains("Ana has control"));
        assert!(refused.contains("times out"));
    }

    #[test]
    fn holding() {
        assert!(holds(Some("conn:1"), "conn:1"));
        assert!(!holds(Some("conn:1"), "conn:2"));
        assert!(!holds(None, "conn:1"));
        assert!(may_release(Some("conn:1"), "conn:1"));
        assert!(!may_release(Some("conn:1"), "conn:2"));
        assert!(!may_release(None, "conn:1"));
    }

    #[test]
    fn deadlines() {
        assert_eq!(renewed_deadline(1_000), 61_000);
        assert!(tells_views(60_000, 61_500));
        assert!(!tells_views(60_000, 60_500));
        assert!(!tells_views(60_000, 60_000));
        assert_eq!(left_ms(61_000, 1_000), 60_000);
        assert_eq!(left_ms(1_000, 2_000), 0);
        assert!(expired(1_000, 1_000));
        assert!(expired(1_000, 2_000));
        assert!(!expired(2_000, 1_000));
    }

    #[test]
    fn keys_and_ids() {
        assert_eq!(holder_key("gateway", 3), "conn:3");
        assert_eq!(holder_key("vnc", 7), "vnc:7");
        assert_eq!(holder_key("anything", 1), "conn:1");
        assert_eq!(parse_holder_key("conn:3"), Some(("conn".to_owned(), 3)));
        assert_eq!(parse_holder_key("vnc:0"), Some(("vnc".to_owned(), 0)));
        assert!(parse_holder_key("other:1").is_none());
        assert!(parse_holder_key("conn:x").is_none());
        assert!(parse_holder_key("conn").is_none());
        assert_eq!(hold_id(4), "ctl_4");
    }

    #[test]
    fn what_a_view_shows() {
        let taken = control("ctl_1", "Ana", "vnc", 1_000, 61_000, 2_000);
        assert_eq!(taken["name"], "Ana");
        assert_eq!(taken["via"], "vnc");
        assert_eq!(taken["left"], 59_000);
        let unnamed = control("ctl_1", "  ", "weird", 1_000, 2_000, 2_000);
        assert_eq!(unnamed["name"], "Somebody");
        assert_eq!(unnamed["via"], "gateway");
        assert_eq!(unnamed["left"], 0);
        assert_eq!(nobody()["name"], "");
    }

    #[test]
    fn state_and_words() {
        let free = view_state(None, "conn:1", 1_000, None);
        assert_eq!(free["free"], true);
        assert_eq!(free["canTake"], true);
        assert_eq!(free["watching"], true);
        let mine = view_state(Some("conn:1"), "conn:1", 1_000, Some(61_000));
        assert_eq!(mine["mine"], true);
        assert_eq!(mine["watching"], false);
        let other = view_state(Some("conn:2"), "conn:1", 1_000, Some(61_000));
        assert_eq!(other["canTake"], false);
        // a hold that ran out is free again
        let stale = view_state(Some("conn:2"), "conn:1", 62_000, Some(61_000));
        assert_eq!(stale["free"], true);
        assert_eq!(stale["canTake"], true);

        assert_eq!(control_line(None, None), "Nobody has control");
        assert_eq!(control_line(Some("conn:1"), Some("Ana")), "Ana has control");
        assert_eq!(control_line(Some("conn:1"), None), "Somebody has control");
        assert_eq!(control_icon(false, false), "eye");
        assert_eq!(control_icon(true, true), "cursorarrow.rays");
        assert_eq!(control_icon(true, false), "lock");
        assert_eq!(control_tone(true, false), "attention");
        assert_eq!(control_tone(true, true), "accent");
        assert!(blocks_bots(true));
        assert!(!blocks_bots(false));
        assert_eq!(summary(true, "vnc", 59_000).len(), 4);
        assert_eq!(summary(false, "", 0)[0].1, "free");
        assert_eq!(summary(true, "vnc", 59_000)[2].1, "59 s");
    }
}
