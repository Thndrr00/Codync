#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `lib/message-length.ts` (Apache 2.0): how long a message may be, and how a long
//! one shows.
//!
//! The longest message the server takes (characters, trimmed as it counts them), and whether a text is past it; a field's
//! share of its limit (it starts showing how much it holds near the end) and its ratio; a text returning to a field that
//! may hold another, both kept; a message past the limit as its words say it (the count and the limit, with the locale's
//! separators) and the same for a field; a refusal of a message past the limit, with its sizes and the fix; how tall a long
//! message shows before it is clipped (about two screens, its first part faded) and when it shows whole again; the messages
//! shown whole this session however long; and the messages a conversation shows whole, never behind "See more": its newest
//! and every one after the reader's own latest.
//!
//! Reuses `bdots_localfmt::format_int`. Only `botInsights` uses this.

use serde_json::{Value, json};

use crate::bdots_localfmt::format_int;

/// The longest message the server takes, in characters.
pub const MAX_MESSAGE_LENGTH: i64 = 100_000;

/// A field shows how much it holds from this share of its limit.
pub const LIMIT_NEAR: f64 = 0.9;

/// A message taller than this (about two screens of text) shows clipped.
pub const LONG_OVER: i64 = 1200;

/// How tall a clipped message shows.
pub const LONG_SHOWS: i64 = 480;

/// A text past a limit, as its words say it: the count and the limit, already with the locale's separators.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TooLong {
    pub key: &'static str,
    pub length: String,
    pub max: String,
}

/// A refusal of a message past the limit: its sizes (when the server sent the count) and the fix.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Refusal {
    pub key: &'static str,
    pub length: Option<String>,
    pub max: Option<String>,
    pub fix: String,
}

/// The messages shown whole this session however long, by id.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Shown {
    pub ids: Vec<String>,
}

/// A message, as the ones a conversation shows whole read it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MayShow {
    pub id: String,
    pub mine: bool,
}

/// A text as the server counts it: its characters once trimmed.
pub fn counted(text: &str) -> i64 {
    text.trim().chars().count() as i64
}

/// Whether a text counted as the server counts it is past the limit.
pub fn too_long_to_send(text: &str, max: i64) -> bool {
    counted(text) > max
}

/// A field's share of its limit, 0..: how full it is.
pub fn limit_ratio(length: i64, max: i64) -> f64 {
    if max <= 0 { 0.0 } else { length as f64 / max as f64 }
}

/// Whether a field is near its limit: from the share it starts showing how much it holds.
pub fn near_limit(length: i64, max: i64) -> bool {
    limit_ratio(length, max) >= LIMIT_NEAR
}

/// A text returning to a field that may hold another: both stay, the returning one first.
pub fn join_drafts(returning: &str, typed: &str) -> String {
    if typed.trim().is_empty() { returning.to_owned() } else { format!("{returning}\n\n{typed}") }
}

/// A count with the locale's separators.
pub fn formatted(locale: &str, value: i64) -> String {
    format_int(locale, value as f64)
}

/// A message past the limit, as its words say it.
pub fn too_long_text(locale: &str, length: i64, max: i64) -> TooLong {
    TooLong { key: "channel.tooLong.text", length: formatted(locale, length), max: formatted(locale, max) }
}

/// Under a field past its limit: how much it has and its limit.
pub fn over_limit_text(locale: &str, length: i64, max: i64) -> TooLong {
    TooLong { key: "common.overLimit", length: formatted(locale, length), max: formatted(locale, max) }
}

/// A number among an error's parameters.
pub fn size_param(params: Option<&Value>, name: &str) -> Option<i64> {
    params?.get(name)?.as_i64()
}

/// The limit an error names, or the server's own.
pub fn max_of(max: Option<i64>) -> i64 {
    max.unwrap_or(MAX_MESSAGE_LENGTH)
}

/// A refusal of a message past the limit, with its sizes and then the fix; none for any other error.
pub fn too_long_refusal(code: Option<&str>, params: Option<&Value>, locale: &str, fix: &str) -> Option<Refusal> {
    if code != Some("message.too_long") {
        return None;
    }
    let Some(length) = size_param(params, "length") else {
        return Some(Refusal { key: "channel.tooLong.text", length: None, max: None, fix: fix.to_owned() });
    };
    let max = max_of(size_param(params, "max"));
    let text = too_long_text(locale, length, max);
    Some(Refusal { key: text.key, length: Some(text.length), max: Some(text.max), fix: fix.to_owned() })
}

/// The height a message of `height` shows at in a conversation: none when it shows whole.
pub fn clipped_height(height: i64) -> Option<i64> {
    (height > LONG_OVER).then_some(LONG_SHOWS)
}

/// Whether a message of `height` shows whole: one clipped opens again only under the shown height, so a measure that
/// moves a few lines never flips it.
pub fn shows_whole(height: i64) -> bool {
    height <= LONG_OVER
}

/// Remembers a message as shown whole this session.
pub fn show_whole(shown: &mut Shown, id: &str) {
    if !shown.ids.iter().any(|known| known == id) {
        shown.ids.push(id.to_owned());
    }
}

/// Whether a message was shown whole this session.
pub fn is_whole(shown: &Shown, id: &str) -> bool {
    shown.ids.iter().any(|known| known == id)
}

/// The messages shown whole this session, in the order they were opened.
pub fn whole_ids(shown: &Shown) -> Vec<String> {
    shown.ids.clone()
}

/// The messages a conversation shows whole however long, never behind "See more": its newest, and every one after the
/// reader's own latest. `messages` oldest first.
pub fn answer_ids(messages: &[MayShow]) -> Vec<String> {
    let mut ids: Vec<String> = Vec::new();
    for message in messages.iter().rev() {
        if message.mine {
            break;
        }
        ids.push(message.id.clone());
    }
    if ids.len() == messages.len() {
        ids.clear();
    }
    if let Some(newest) = messages.last() {
        if !ids.iter().any(|known| *known == newest.id) {
            ids.push(newest.id.clone());
        }
    }
    ids
}

/// Whether a message is one the conversation shows whole.
pub fn is_answer(ids: &[String], id: &str) -> bool {
    ids.iter().any(|known| known == id)
}

/// The state the card reads.
pub fn view() -> Value {
    let params = json!({ "length": 120_000 });
    let refusal = too_long_refusal(Some("message.too_long"), Some(&params), "es", "Encurta el texto.");
    let fixed = too_long_refusal(Some("message.too_long"), None, "es", "Encurta.");
    let other = too_long_refusal(Some("message.invalid"), Some(&params), "es", "x").is_none();
    let messages = vec![
        MayShow { id: "m1".to_owned(), mine: false },
        MayShow { id: "m2".to_owned(), mine: true },
        MayShow { id: "m3".to_owned(), mine: false },
        MayShow { id: "m4".to_owned(), mine: false },
    ];
    let answers = answer_ids(&messages);
    let all_mine = answer_ids(&[MayShow { id: "m1".to_owned(), mine: true }]);
    let all_theirs =
        answer_ids(&[MayShow { id: "m1".to_owned(), mine: false }, MayShow { id: "m2".to_owned(), mine: false }]);
    let mut shown = Shown::default();
    show_whole(&mut shown, "m2");
    show_whole(&mut shown, "m2");
    show_whole(&mut shown, "m4");
    let long = too_long_text("es", 120_000, MAX_MESSAGE_LENGTH);
    json!({
        "headline": format!("{} chars · {} shown", MAX_MESSAGE_LENGTH, LONG_SHOWS),
        "tone": "accent",
        "icon": "text.alignleft",
        "limits": { "max": MAX_MESSAGE_LENGTH, "near": LIMIT_NEAR, "over": LONG_OVER, "shows": LONG_SHOWS },
        "sizes": {
            "counted": counted("  hola  "),
            "tooLong": [too_long_to_send("hola", MAX_MESSAGE_LENGTH), too_long_to_send("  hola  ", 3)],
            "ratio": [limit_ratio(90, 100), limit_ratio(10, 0)],
            "near": [near_limit(90, 100), near_limit(89, 100)],
        },
        "joined": join_drafts("primero", "  segundo  "),
        "plain": join_drafts("primero", "   "),
        "formatted": formatted("es", 120_000),
        "texts": {
            "long": { "key": long.key, "length": long.length, "max": long.max },
            "over": over_limit_text("es", 20_512, 20_000).key,
        },
        "refusal": refusal.as_ref().map(|refusal| json!({
            "key": refusal.key,
            "length": refusal.length,
            "max": refusal.max,
            "fix": refusal.fix,
        })),
        "fixed": fixed.as_ref().map(|refusal| json!({ "length": refusal.length, "fix": refusal.fix })),
        "other": other,
        "long": {
            "clipped": clipped_height(LONG_OVER + 1),
            "whole": clipped_height(LONG_OVER).is_none(),
            "again": shows_whole(LONG_SHOWS),
        },
        "shown": whole_ids(&shown),
        "answers": {
            "afterMine": answers,
            "allMine": all_mine,
            "allTheirs": all_theirs,
            "empty": answer_ids(&[]).len(),
            "is": [is_answer(&answers, "m4"), is_answer(&answers, "m2")],
        },
        "line": format!("{} · {}", counted("  hola  "), answers.len()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn may_show(id: &str, mine: bool) -> MayShow {
        MayShow { id: id.to_owned(), mine }
    }

    #[test]
    fn the_limits() {
        // counted as the server counts it: trimmed
        assert_eq!(counted("  hola  "), 4);
        assert_eq!(counted(""), 0);
        assert!(!too_long_to_send("hola", 4));
        assert!(too_long_to_send("hola ", 3));
        assert!(!too_long_to_send("  hola  ", 4));
        // a field's share of its limit
        assert_eq!(limit_ratio(90, 100), 0.9);
        assert_eq!(limit_ratio(10, 0), 0.0);
        assert!(near_limit(90, 100));
        assert!(near_limit(95, 100));
        assert!(!near_limit(89, 100));
        // a text returning to a field that may hold another
        assert_eq!(join_drafts("primero", "  segundo  "), "primero\n\n  segundo  ");
        assert_eq!(join_drafts("primero", "   "), "primero");
        assert_eq!(join_drafts("", "x"), "\n\nx");
        assert_eq!(formatted("es", 120_000), "120.000");
        assert_eq!(formatted("en-US", 120_000), "120,000");
    }

    #[test]
    fn the_texts() {
        // a message past the limit, and a field past its own
        let long = too_long_text("es", 120_000, MAX_MESSAGE_LENGTH);
        assert_eq!(long.key, "channel.tooLong.text");
        assert_eq!(long.length, "120.000");
        assert_eq!(long.max, "100.000");
        let over = over_limit_text("es", 20_512, 20_000);
        assert_eq!(over.key, "common.overLimit");
        assert_eq!(over.length, "20.512");
        assert_eq!(over.max, "20.000");
        // a refusal, with its sizes and then the fix
        let params = json!({ "length": 120_000 });
        let refusal =
            too_long_refusal(Some("message.too_long"), Some(&params), "es", "Encurta el texto.").unwrap_or_default();
        assert_eq!(refusal.key, "channel.tooLong.text");
        assert_eq!(refusal.length.as_deref(), Some("120.000"));
        assert_eq!(refusal.max.as_deref(), Some("100.000"));
        assert_eq!(refusal.fix, "Encurta el texto.");
        let sizes = json!({ "length": 30_000, "max": 20_000 });
        let refusal = too_long_refusal(Some("message.too_long"), Some(&sizes), "es", "x").unwrap_or_default();
        assert_eq!(refusal.max.as_deref(), Some("20.000"));
        let fixed = too_long_refusal(Some("message.too_long"), None, "es", "Encurta.").unwrap_or_default();
        assert_eq!(fixed.length, None);
        assert_eq!(fixed.fix, "Encurta.");
        assert_eq!(too_long_refusal(Some("message.invalid"), Some(&params), "es", "x"), None);
        assert_eq!(too_long_refusal(None, None, "es", "x"), None);
        // a number among an error's parameters, and the server's own limit
        assert_eq!(size_param(Some(&params), "length"), Some(120_000));
        assert_eq!(size_param(Some(&params), "max"), None);
        assert_eq!(size_param(None, "length"), None);
        assert_eq!(size_param(Some(&json!({ "length": "x" })), "length"), None);
        assert_eq!(max_of(None), MAX_MESSAGE_LENGTH);
        assert_eq!(max_of(Some(5)), 5);
    }

    #[test]
    fn the_long_ones() {
        // a message taller than two screens shows its first part; one that moved a few lines doesn't flip
        assert_eq!(clipped_height(LONG_OVER + 1), Some(LONG_SHOWS));
        assert_eq!(clipped_height(LONG_OVER), None);
        assert_eq!(clipped_height(100), None);
        assert!(shows_whole(LONG_OVER));
        assert!(shows_whole(100));
        assert!(!shows_whole(LONG_OVER + 1));
        // the messages shown whole this session
        let mut shown = Shown::default();
        assert!(!is_whole(&shown, "m1"));
        show_whole(&mut shown, "m1");
        show_whole(&mut shown, "m1");
        show_whole(&mut shown, "m2");
        assert_eq!(whole_ids(&shown), ["m1", "m2"]);
        assert!(is_whole(&shown, "m2"));
        // the messages a conversation shows whole: its newest and every one after my latest
        let after =
            answer_ids(&[may_show("m1", false), may_show("m2", true), may_show("m3", false), may_show("m4", false)]);
        assert_eq!(after, ["m4", "m3"]);
        assert!(is_answer(&after, "m3"));
        assert!(!is_answer(&after, "m2"));
        assert_eq!(answer_ids(&[may_show("m1", true)]), ["m1"]);
        assert_eq!(answer_ids(&[may_show("m1", false), may_show("m2", false)]), ["m2"]);
        assert!(answer_ids(&[]).is_empty());
        assert_eq!(answer_ids(&[may_show("m1", false), may_show("m2", true), may_show("m3", false)]), ["m3"]);
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["limits"]["max"], 100_000);
        assert_eq!(state["limits"]["near"], 0.9);
        assert_eq!(state["limits"]["over"], 1200);
        assert_eq!(state["limits"]["shows"], 480);
        assert_eq!(state["sizes"]["counted"], 4);
        assert_eq!(state["sizes"]["tooLong"], json!([false, true]));
        assert_eq!(state["sizes"]["ratio"], json!([0.9, 0.0]));
        assert_eq!(state["sizes"]["near"], json!([true, false]));
        assert_eq!(state["joined"], "primero\n\n  segundo  ");
        assert_eq!(state["plain"], "primero");
        assert_eq!(state["formatted"], "120.000");
        assert_eq!(
            state["texts"]["long"],
            json!({ "key": "channel.tooLong.text", "length": "120.000", "max": "100.000" })
        );
        assert_eq!(state["texts"]["over"], "common.overLimit");
        assert_eq!(state["refusal"]["length"], "120.000");
        assert_eq!(state["refusal"]["fix"], "Encurta el texto.");
        assert_eq!(state["fixed"], json!({ "length": null, "fix": "Encurta." }));
        assert_eq!(state["other"], true);
        assert_eq!(state["long"], json!({ "clipped": 480, "whole": true, "again": true }));
        assert_eq!(state["shown"], json!(["m2", "m4"]));
        assert_eq!(state["answers"]["afterMine"], json!(["m4", "m3"]));
        assert_eq!(state["answers"]["allMine"], json!(["m1"]));
        assert_eq!(state["answers"]["allTheirs"], json!(["m2"]));
        assert_eq!(state["answers"]["empty"], 0);
        assert_eq!(state["answers"]["is"], json!([true, false]));
        assert_eq!(state["line"], "4 · 2");
    }
}
