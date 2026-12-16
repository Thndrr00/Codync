#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `packages/client/src/lib/chat-look.ts` (Apache 2.0): how a person's
//! conversations look — the style and tone of a channel or a DM, the size of the words, where it opens, and
//! which side is whose.
//!
//! Only what the person chose is stored; a key they never touched follows the defaults, so those may change for
//! everyone else. A channel opens as one log on the web and in bubbles on the phone, and in bubbles in a
//! personal workspace; a DM is bubbles. `comfortable` and `bubbles` keep my rows on the right, so a DM that
//! does says who spoke by the side and shows no face. Only `botInsights` uses this.
//!
//! `bdots_message_receipts` shows what happened to a message; this is how the message is drawn.

use serde_json::{Value, json};

/// The conversation styles.
pub const STYLES: [&str; 4] = ["comfortable", "left", "bubbles", "compact"];

/// The tones of my bubbles.
pub const TONES: [&str; 2] = ["light", "strong"];

/// Where a conversation opens the first time.
pub const OPEN_AT: [&str; 2] = ["latest", "read"];

/// The sizes of the words.
pub const TEXT_SIZES: [&str; 5] = ["xs", "sm", "md", "lg", "xl"];

/// The sidebar's list styles.
pub const LIST_STYLES: [&str; 2] = ["detailed", "compact"];

/// Where the sidebar lists agents.
pub const AGENT_LISTS: [&str; 2] = ["dms", "sections"];

/// Where a conversation is drawn.
pub const SURFACES: [&str; 2] = ["web", "phone"];

/// The default of each preference.
pub const DEFAULTS: [(&str, &str); 7] = [
    ("channel", "left"),
    ("dm", "bubbles"),
    ("tone", "light"),
    ("text", "md"),
    ("open", "read"),
    ("list", "detailed"),
    ("agents", "dms"),
];

/// A conversation's vertical rhythm: within a group, between groups, under a card, and a row's plate.
pub const RHYTHM: [(&str, f64, f64, f64, f64); 4] = [
    ("left", 8.0, 20.0, 8.0, 4.0),
    ("comfortable", 8.0, 20.0, 8.0, 4.0),
    ("bubbles", 8.0, 16.0, 8.0, 1.0),
    ("compact", 4.0, 8.0, 8.0, 1.0),
];

/// The words' size and line, by size.
pub const CHAT_TEXT: [(&str, f64, f64); 5] =
    [("xs", 13.0, 18.0), ("sm", 15.0, 21.0), ("md", 17.0, 24.0), ("lg", 19.0, 27.0), ("xl", 21.0, 29.0)];

/// The channel style each surface opens with, by default.
pub const SURFACE_CHANNEL: [(&str, &str); 2] = [("web", "left"), ("phone", "bubbles")];

/// A personal workspace's channels open in bubbles, as a DM does.
pub const PERSONAL_CHANNEL: &str = "bubbles";

/// What the person chose; a key left out follows the defaults.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Prefs {
    pub channel_style: Option<String>,
    pub dm_style: Option<String>,
    pub channel_tone: Option<String>,
    pub dm_tone: Option<String>,
    pub open_at: Option<String>,
    pub text_size: Option<String>,
    pub list_style: Option<String>,
    pub agent_list: Option<String>,
}

/// Whether a name is one of the styles.
pub fn is_style(style: &str) -> bool {
    STYLES.contains(&style)
}

/// Whether a name is one of the tones.
pub fn is_tone(tone: &str) -> bool {
    TONES.contains(&tone)
}

/// Whether a name is one of the word sizes.
pub fn is_text_size(size: &str) -> bool {
    TEXT_SIZES.contains(&size)
}

/// A preference's default.
pub fn default_of(key: &str) -> &'static str {
    DEFAULTS.iter().find(|(known, _)| *known == key).map_or("", |(_, value)| *value)
}

/// A channel's look for whoever has not chosen, by the workspace's mode and where it is drawn.
pub fn default_channel_style(personal: bool, surface: &str) -> &'static str {
    if personal {
        return PERSONAL_CHANNEL;
    }
    SURFACE_CHANNEL.iter().find(|(known, _)| *known == surface).map_or(default_of("channel"), |(_, style)| *style)
}

/// The style and tone of a conversation.
pub fn chat_look(prefs: &Prefs, dm: bool, personal: bool, surface: &str) -> (String, String) {
    let style = |stored: &Option<String>, fallback: &str| {
        stored.as_deref().filter(|style| is_style(style)).unwrap_or(fallback).to_owned()
    };
    let tone = |stored: &Option<String>| {
        stored.as_deref().filter(|tone| is_tone(tone)).unwrap_or(default_of("tone")).to_owned()
    };
    if dm {
        (style(&prefs.dm_style, default_of("dm")), tone(&prefs.dm_tone))
    } else {
        (style(&prefs.channel_style, default_channel_style(personal, surface)), tone(&prefs.channel_tone))
    }
}

/// The word size a person reads at.
pub fn text_size_of(prefs: &Prefs) -> &str {
    prefs.text_size.as_deref().filter(|size| is_text_size(size)).unwrap_or(default_of("text"))
}

/// The sidebar's list style.
pub fn list_style_of(prefs: &Prefs) -> &str {
    prefs.list_style.as_deref().filter(|style| LIST_STYLES.contains(style)).unwrap_or(default_of("list"))
}

/// Where the sidebar lists agents.
pub fn agent_list_of(prefs: &Prefs) -> &str {
    prefs.agent_list.as_deref().filter(|list| AGENT_LISTS.contains(list)).unwrap_or(default_of("agents"))
}

/// Where a conversation opens the first time.
pub fn open_at_of(prefs: &Prefs) -> &str {
    prefs.open_at.as_deref().filter(|at| OPEN_AT.contains(at)).unwrap_or(default_of("open"))
}

/// Whether my own rows stand apart on the right.
pub fn mine_on_right(style: &str) -> bool {
    style == "comfortable" || style == "bubbles"
}

/// Whether the other side's rows show their face.
pub fn faces_shown(style: &str, dm: bool) -> bool {
    !(dm && mine_on_right(style))
}

/// Whether a conversation opens at the first unread.
pub fn opens_at_last_read(prefs: &Prefs, unread: usize) -> bool {
    open_at_of(prefs) == "read" && unread > 0
}

/// A style's rhythm.
pub fn rhythm(style: &str) -> (f64, f64, f64, f64) {
    RHYTHM
        .iter()
        .find(|(known, _, _, _, _)| *known == style)
        .map_or((8.0, 20.0, 8.0, 4.0), |(_, part, turn, card, block)| (*part, *turn, *card, *block))
}

/// A size's words and its line.
pub fn text_metrics(size: &str) -> (f64, f64) {
    CHAT_TEXT.iter().find(|(known, _, _)| *known == size).map_or((17.0, 24.0), |(_, words, line)| (*words, *line))
}

/// Summary rows for the card.
pub fn summary(prefs: &Prefs, dm: bool) -> Vec<(&'static str, String)> {
    let (style, tone) = chat_look(prefs, dm, false, "web");
    vec![
        ("style", style),
        ("tone", tone),
        ("text", text_size_of(prefs).to_owned()),
        ("open", open_at_of(prefs).to_owned()),
    ]
}

/// The state the card reads.
pub fn view(prefs: &Prefs, dm: bool) -> Value {
    let (style, tone) = chat_look(prefs, dm, false, "web");
    let (words, line) = text_metrics(text_size_of(prefs));
    json!({
        "style": style,
        "tone": tone,
        "dm": dm,
        "right": mine_on_right(&style),
        "faces": faces_shown(&style, dm),
        "text": text_size_of(prefs),
        "words": words,
        "lineHeight": line,
        "line": format!("{style} · {tone} · {} / {}", words, line),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants() {
        assert_eq!(STYLES.len(), 4);
        assert_eq!(TONES.len(), 2);
        assert_eq!(OPEN_AT.len(), 2);
        assert_eq!(TEXT_SIZES.len(), 5);
        assert_eq!(LIST_STYLES.len(), 2);
        assert_eq!(AGENT_LISTS.len(), 2);
        assert_eq!(SURFACES.len(), 2);
        assert_eq!(DEFAULTS.len(), 7);
        assert_eq!(RHYTHM.len(), 4);
        assert_eq!(CHAT_TEXT.len(), 5);
        assert_eq!(SURFACE_CHANNEL.len(), 2);
        assert_eq!(PERSONAL_CHANNEL, "bubbles");
    }

    #[test]
    fn the_names_and_the_defaults() {
        assert!(is_style("bubbles"));
        assert!(!is_style("fancy"));
        assert!(is_tone("strong"));
        assert!(!is_tone("solid"));
        assert!(is_text_size("xl"));
        assert!(!is_text_size("huge"));
        assert_eq!(default_of("channel"), "left");
        assert_eq!(default_of("dm"), "bubbles");
        assert_eq!(default_of("tone"), "light");
        assert_eq!(default_of("nowhere"), "");
    }

    #[test]
    fn what_a_channel_opens_as() {
        assert_eq!(default_channel_style(false, "web"), "left");
        assert_eq!(default_channel_style(false, "phone"), "bubbles");
        // a personal workspace opens in bubbles everywhere
        assert_eq!(default_channel_style(true, "web"), "bubbles");
        assert_eq!(default_channel_style(true, "phone"), "bubbles");
        // an unknown surface keeps the web's
        assert_eq!(default_channel_style(false, "watch"), "left");
    }

    #[test]
    fn the_look_of_a_conversation() {
        let none = Prefs::default();
        // a DM, and a channel on the web
        assert_eq!(chat_look(&none, true, false, "web"), ("bubbles".to_owned(), "light".to_owned()));
        assert_eq!(chat_look(&none, false, false, "web"), ("left".to_owned(), "light".to_owned()));
        // the person's own choices win
        let chosen =
            Prefs { dm_style: Some("compact".to_owned()), dm_tone: Some("strong".to_owned()), ..Prefs::default() };
        assert_eq!(chat_look(&chosen, true, false, "web"), ("compact".to_owned(), "strong".to_owned()));
        // a stored value we do not know falls back
        let odd = Prefs {
            channel_style: Some("fancy".to_owned()),
            channel_tone: Some("solid".to_owned()),
            ..Prefs::default()
        };
        assert_eq!(chat_look(&odd, false, false, "web"), ("left".to_owned(), "light".to_owned()));
    }

    #[test]
    fn the_preferences() {
        let none = Prefs::default();
        assert_eq!(text_size_of(&none), "md");
        assert_eq!(list_style_of(&none), "detailed");
        assert_eq!(agent_list_of(&none), "dms");
        assert_eq!(open_at_of(&none), "read");
        let chosen = Prefs {
            text_size: Some("xl".to_owned()),
            list_style: Some("compact".to_owned()),
            agent_list: Some("sections".to_owned()),
            open_at: Some("latest".to_owned()),
            ..Prefs::default()
        };
        assert_eq!(text_size_of(&chosen), "xl");
        assert_eq!(list_style_of(&chosen), "compact");
        assert_eq!(agent_list_of(&chosen), "sections");
        assert_eq!(open_at_of(&chosen), "latest");
        // unknown values fall back
        let odd = Prefs { text_size: Some("huge".to_owned()), ..Prefs::default() };
        assert_eq!(text_size_of(&odd), "md");
    }

    #[test]
    fn the_sides_and_the_faces() {
        assert!(mine_on_right("comfortable"));
        assert!(mine_on_right("bubbles"));
        assert!(!mine_on_right("left"));
        assert!(!mine_on_right("compact"));
        // a DM whose look keeps mine on the right says who spoke by the side
        assert!(!faces_shown("bubbles", true));
        assert!(faces_shown("left", true));
        assert!(faces_shown("bubbles", false));
        assert!(faces_shown("compact", false));
    }

    #[test]
    fn where_it_opens() {
        let none = Prefs::default();
        assert!(opens_at_last_read(&none, 3));
        assert!(!opens_at_last_read(&none, 0));
        let latest = Prefs { open_at: Some("latest".to_owned()), ..Prefs::default() };
        assert!(!opens_at_last_read(&latest, 3));
    }

    #[test]
    fn the_rhythm_and_the_words() {
        assert_eq!(rhythm("left"), (8.0, 20.0, 8.0, 4.0));
        assert_eq!(rhythm("bubbles"), (8.0, 16.0, 8.0, 1.0));
        assert_eq!(rhythm("compact"), (4.0, 8.0, 8.0, 1.0));
        // an unknown style reads like a log
        assert_eq!(rhythm("fancy"), (8.0, 20.0, 8.0, 4.0));
        assert_eq!(text_metrics("md"), (17.0, 24.0));
        assert_eq!(text_metrics("xs"), (13.0, 18.0));
        assert_eq!(text_metrics("xl"), (21.0, 29.0));
        assert_eq!(text_metrics("huge"), (17.0, 24.0));
    }

    #[test]
    fn the_state() {
        let state = view(&Prefs::default(), false);
        assert_eq!(state["style"], "left");
        assert_eq!(state["tone"], "light");
        assert_eq!(state["right"], false);
        assert_eq!(state["faces"], true);
        assert_eq!(state["words"], 17.0);
        assert_eq!(state["line"], "left · light · 17 / 24");
        let dm = view(&Prefs::default(), true);
        assert_eq!(dm["style"], "bubbles");
        assert_eq!(dm["right"], true);
        assert_eq!(dm["faces"], false);
        assert_eq!(summary(&Prefs::default(), true).len(), 4);
        assert_eq!(summary(&Prefs::default(), true)[0].1, "bubbles");
    }
}
