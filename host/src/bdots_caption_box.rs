#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from Coucou's `NotchBuddy/Sources/App/Voice/VoiceCaptionManager.swift`: the
//! caption capsule that hangs under the island while a person talks — how wide its text is, how tall it
//! grows, when it shows a chevron because there is more to read, and how far it unfolds.
//!
//! All measurements are in points, as the capsule lays them out; the panel never moves, the capsule
//! slides inside it. Only `botInsights` uses this.

use serde_json::{Value, json};

/// The panel's width: the capsule is this wide whatever it holds.
pub const PANEL_WIDTH: f64 = 400.0;

/// Room above the capsule for the tallest island.
pub const ISLAND_ROOM: f64 = 440.0;

/// Room the capsule itself may take.
pub const CAPSULE_ROOM: f64 = 300.0;

/// The panel's height: the island's room plus the capsule's.
pub const PANEL_HEIGHT: f64 = ISLAND_ROOM + CAPSULE_ROOM;

/// Room the capsule keeps inside its edges.
pub const H_PAD: f64 = 14.0;
pub const V_PAD: f64 = 9.0;

/// Room kept for the chevron on the right.
pub const CHEVRON_ROOM: f64 = 14.0;

/// The most the answer body shows when it is unfolded.
pub const MAX_BODY: f64 = 250.0;

/// The gap between the notch and the capsule.
pub const NOTCH_GAP: f64 = 6.0;

/// An answer line's height at the capsule's font.
pub const LINE_HEIGHT: f64 = 15.0;

/// How long the capsule stays after the conversation ends (milliseconds).
pub const AUTO_HIDE_MS: u64 = 2_000;

/// The width the text may use.
pub fn text_width(panel_width: f64) -> f64 {
    (panel_width - 2.0 * H_PAD - CHEVRON_ROOM).max(0.0)
}

/// The height of a body of `lines` lines.
pub fn lines_height(lines: usize) -> f64 {
    lines as f64 * LINE_HEIGHT
}

/// How many lines an answer needs at this width, at roughly this many characters a line.
pub fn wrapped_lines(answer: &str, chars_per_line: usize) -> usize {
    if answer.trim().is_empty() {
        return 0;
    }
    let per_line = chars_per_line.max(1);
    answer
        .split('\n')
        .map(|line| {
            let count = line.chars().count();
            if count == 0 { 1 } else { count.div_ceil(per_line) }
        })
        .sum()
}

/// The body's height: nothing without an answer, two lines folded, more when unfolded, never past
/// `MAX_BODY`.
pub fn body_height(full: f64, two_line: f64, expanded: bool) -> f64 {
    if full <= 0.0 {
        return 0.0;
    }
    if expanded { full.min(MAX_BODY) } else { full.min(two_line) }
}

/// Whether the chevron shows: the answer is taller than two lines.
pub fn has_more(two_line: f64, full: f64) -> bool {
    two_line > 0.0 && full > two_line + 1.0
}

/// Whether the capsule is really unfolded (only when it asked to be and there is more to read).
pub fn is_expanded(wants_expanded: bool, more: bool) -> bool {
    wants_expanded && more
}

/// Whether the answer needs a scroll view when unfolded.
pub fn scrolls(full: f64, expanded: bool) -> bool {
    expanded && full > MAX_BODY
}

/// What the top line says: while listening, the live words (or a placeholder); afterwards, what was said.
pub fn heard_line(listening: bool, live: String, user_line: &str, placeholder: &str) -> String {
    if !listening {
        return user_line.to_owned();
    }
    if live.is_empty() { placeholder.to_owned() } else { live }
}

/// The bottom line: nothing while the mic is open, the answer afterwards.
pub fn answer_line(listening: bool, response: &str) -> String {
    if listening { String::new() } else { response.to_owned() }
}

/// Whether the capsule shows at all.
pub fn is_visible(listening: bool, heard: &str, answer: &str) -> bool {
    listening || !heard.is_empty() || !answer.is_empty()
}

/// How far down the capsule hangs from the top of the screen: under the island and the notch.
pub fn top_offset(notch_height: f64, island_open: bool, island_height: f64) -> f64 {
    let island = if island_open { island_height } else { notch_height };
    island + NOTCH_GAP
}

/// When the capsule must hide on its own, from the moment the conversation ended.
pub fn hide_at(ended_at: u64) -> u64 {
    ended_at.saturating_add(AUTO_HIDE_MS)
}

/// Whether it is time to hide.
pub fn should_hide(ended_at: Option<u64>, now: u64) -> bool {
    ended_at.is_some_and(|ended| now >= hide_at(ended))
}

/// The chevron's rotation: down when folded, up when unfolded.
pub fn chevron_degrees(expanded: bool) -> u32 {
    if expanded { 180 } else { 0 }
}

/// The capsule's total height for the lines it holds.
pub fn capsule_height(heard_lines: usize, body: f64) -> f64 {
    let gap = if heard_lines > 0 && body > 0.0 { 3.0 } else { 0.0 };
    heard_lines as f64 * LINE_HEIGHT + body + gap + 2.0 * V_PAD
}

/// How a size reads: "400 × 740 pt".
pub fn size_label(width: f64, height: f64) -> String {
    format!("{width:.0} × {height:.0} pt")
}

/// The line a card shows: what the capsule is showing and how tall it grew.
pub fn caption_line(visible: bool, expanded: bool, body: f64) -> String {
    if !visible {
        return "Hidden".to_owned();
    }
    let state = if expanded { "unfolded" } else { "folded" };
    format!("{state} · {body:.0} pt of answer")
}

/// Summary rows for the card.
pub fn summary(visible: bool, more: bool, expanded: bool) -> Vec<(&'static str, String)> {
    vec![
        ("shows", if visible { "yes" } else { "no" }.to_owned()),
        ("chevron", if more { "yes" } else { "no" }.to_owned()),
        ("state", if expanded { "unfolded" } else { "folded" }.to_owned()),
        ("max", format!("{MAX_BODY:.0} pt")),
    ]
}

/// The state the card reads.
pub fn state(heard: &str, answer: &str, width: f64, expanded_wanted: bool) -> Value {
    let chars = (text_width(width) / 6.0).floor().max(1.0) as usize;
    let full = lines_height(wrapped_lines(answer, chars));
    let two = body_height(full, lines_height(2), false);
    let more = has_more(two, full);
    let expanded = is_expanded(expanded_wanted, more);
    let body = body_height(full, lines_height(2), expanded);
    json!({
        "width": PANEL_WIDTH,
        "textWidth": text_width(width),
        "full": full,
        "twoLine": two,
        "body": body,
        "more": more,
        "expanded": expanded,
        "scrolls": scrolls(full, expanded),
        "height": capsule_height(if heard.is_empty() { 0 } else { 1 }, body),
        "chevron": chevron_degrees(expanded),
        "line": caption_line(is_visible(false, heard, answer), expanded, body),
        "size": size_label(PANEL_WIDTH, PANEL_HEIGHT),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants() {
        assert_eq!(PANEL_WIDTH, 400.0);
        assert_eq!((ISLAND_ROOM, CAPSULE_ROOM), (440.0, 300.0));
        assert_eq!(PANEL_HEIGHT, 740.0);
        assert_eq!((H_PAD, V_PAD, CHEVRON_ROOM), (14.0, 9.0, 14.0));
        assert_eq!(MAX_BODY, 250.0);
        assert_eq!((AUTO_HIDE_MS, LINE_HEIGHT), (2_000, 15.0));
    }

    #[test]
    fn the_text_column() {
        // the panel less both paddings and the chevron's room
        assert_eq!(text_width(400.0), 400.0 - 28.0 - 14.0);
        // never negative
        assert_eq!(text_width(10.0), 0.0);
    }

    #[test]
    fn wrapping_an_answer() {
        assert_eq!(wrapped_lines("", 40), 0);
        assert_eq!(wrapped_lines("   ", 40), 0);
        assert_eq!(wrapped_lines("short", 40), 1);
        // exactly one line's worth
        assert_eq!(wrapped_lines(&"a".repeat(40), 40), 1);
        // one character over wraps
        assert_eq!(wrapped_lines(&"a".repeat(41), 40), 2);
        assert_eq!(wrapped_lines(&"a".repeat(120), 40), 3);
        // a blank line still takes a line
        assert_eq!(wrapped_lines("a\n\nb", 40), 3);
        // a width of zero never divides by zero
        assert_eq!(wrapped_lines("abc", 0), 3);
    }

    #[test]
    fn folding_and_unfolding_the_body() {
        // nothing to answer: no body
        assert_eq!(body_height(0.0, 30.0, false), 0.0);
        // folded, it stops at two lines
        assert_eq!(body_height(90.0, 30.0, false), 30.0);
        // a two-line answer shows whole
        assert_eq!(body_height(30.0, 30.0, false), 30.0);
        // unfolded, it grows but never past the cap
        assert_eq!(body_height(90.0, 30.0, true), 90.0);
        assert_eq!(body_height(400.0, 30.0, true), MAX_BODY);
    }

    #[test]
    fn the_chevron_and_the_scroll() {
        // taller than two lines: there is more
        assert!(has_more(30.0, 45.0));
        assert!(!has_more(30.0, 30.0));
        assert!(!has_more(30.0, 31.0));
        // nothing measured yet: no chevron at all
        assert!(!has_more(0.0, 90.0));
        // asking to unfold does nothing when there is no more
        assert!(!is_expanded(true, false));
        assert!(is_expanded(true, true));
        assert!(!is_expanded(false, true));
        // it scrolls only when unfolded and past the cap
        assert!(scrolls(400.0, true));
        assert!(!scrolls(400.0, false));
        assert!(!scrolls(100.0, true));
    }

    #[test]
    fn the_two_lines() {
        // listening with nothing heard yet: a placeholder
        assert_eq!(heard_line(true, String::new(), "old", "Listening…"), "Listening…");
        // listening with live words: those words
        assert_eq!(heard_line(true, "add vercel".to_owned(), "old", "Listening…"), "add vercel");
        // after listening: what was said
        assert_eq!(heard_line(false, "live".to_owned(), "add vercel", "Listening…"), "add vercel");
        // the answer is blank while the mic is open
        assert_eq!(answer_line(true, "Done"), "");
        assert_eq!(answer_line(false, "Done"), "Done");
    }

    #[test]
    fn when_it_shows() {
        assert!(is_visible(true, "", ""));
        assert!(is_visible(false, "said", ""));
        assert!(is_visible(false, "", "answered"));
        assert!(!is_visible(false, "", ""));
    }

    #[test]
    fn it_hangs_under_the_notch() {
        // closed: just under the notch
        assert_eq!(top_offset(36.0, false, 240.0), 42.0);
        // open: under the island
        assert_eq!(top_offset(36.0, true, 240.0), 246.0);
    }

    #[test]
    fn it_hides_itself() {
        assert_eq!(hide_at(1_000), 3_000);
        assert!(!should_hide(Some(1_000), 2_999));
        assert!(should_hide(Some(1_000), 3_000));
        // a conversation that has not ended never hides on its own
        assert!(!should_hide(None, 999_999));
        assert_eq!(chevron_degrees(false), 0);
        assert_eq!(chevron_degrees(true), 180);
    }

    #[test]
    fn the_height_and_the_words() {
        // no lines at all: just the padding
        assert_eq!(capsule_height(0, 0.0), 18.0);
        // one heard line and a body, with the 3 pt between them
        assert_eq!(capsule_height(1, 30.0), LINE_HEIGHT + 30.0 + 3.0 + 18.0);
        assert_eq!(size_label(400.0, 740.0), "400 × 740 pt");
        assert_eq!(caption_line(false, false, 0.0), "Hidden");
        assert_eq!(caption_line(true, false, 30.4), "folded · 30 pt of answer");
        assert_eq!(caption_line(true, true, 250.0), "unfolded · 250 pt of answer");
    }

    #[test]
    fn the_state_the_card_reads() {
        let long = "word ".repeat(80);
        let state = state("add vercel", &long, PANEL_WIDTH, true);
        assert_eq!(state["width"], PANEL_WIDTH);
        assert!(state["full"].as_f64().unwrap() > state["twoLine"].as_f64().unwrap());
        assert_eq!(state["more"], true);
        assert_eq!(state["expanded"], true);
        assert_eq!(state["chevron"], 180);
        assert_eq!(state["size"], "400 × 740 pt");
        // a short answer never unfolds
        let short = state("hi", "Done", PANEL_WIDTH, true);
        assert_eq!(short["more"], false);
        assert_eq!(short["expanded"], false);
        assert_eq!(short["chevron"], 0);
        assert_eq!(summary(true, false, false).len(), 4);
        assert_eq!(summary(true, true, true)[2].1, "unfolded");
    }
}
