#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `features/live-files/routes.ts` and `slides/routes.ts` (Apache 2.0): where
//! live files open on the phone and their marks — each kind's screen, the icon and SF Symbol, the conversation's mark,
//! the tools' symbols — and a presentation's own pushed screens (a slide large, presenting, a text box's words, the
//! layouts).
//!
//! A live file's own screen opens as it is now, with the message it was opened from when there is one. Presenting from
//! a slide carries its id; following someone carries their client id. Only `botInsights` uses this.

use std::collections::BTreeMap;

use serde_json::{Value, json};

/// The screen each kind of live file opens on.
pub const LIVE_SCREENS: &[(&str, &str)] = &[
    ("spreadsheet", "/spreadsheet/[id]"),
    ("slides", "/slides/[id]"),
    ("canvas", "/canvas/[id]"),
    ("document", "/document/[id]"),
];

/// The kinds "New" makes, in its order.
pub const LIVE_KINDS_MADE: &[&str] = &["document", "spreadsheet", "slides", "canvas"];

/// Each kind's line icon.
pub const LIVE_ICONS: &[(&str, &str)] =
    &[("spreadsheet", "spreadsheet"), ("slides", "slides"), ("canvas", "canvas"), ("document", "doc")];

/// Each kind's SF Symbol.
pub const LIVE_SF: &[(&str, &str)] = &[
    ("spreadsheet", "tablecells"),
    ("slides", "rectangle.on.rectangle"),
    ("canvas", "square.on.circle"),
    ("document", "doc.text"),
];

/// The presentation's pushed screens.
pub const SLIDE_SCREENS: &[(&str, &str)] = &[
    ("slide", "/slides/[id]"),
    ("show", "/slides-show/[id]"),
    ("text", "/slide-text/[id]"),
    ("layout", "/slide-layout/[id]"),
];

/// The editors' tools, as SF Symbols.
pub const LIVE_TOOL_SF: &[(&str, &str)] = &[
    ("frame", "rectangle.dashed"),
    ("note", "note.text"),
    ("shape", "square.on.circle"),
    ("textTool", "textformat"),
    ("follow", "location.north.line"),
    ("present", "play.rectangle"),
    ("redo", "arrow.uturn.forward"),
    ("paste", "doc.on.clipboard"),
];

/// A kind of live file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LiveKind {
    Spreadsheet,
    Slides,
    Canvas,
    Document,
}

impl LiveKind {
    pub fn as_str(self) -> &'static str {
        match self {
            LiveKind::Spreadsheet => "spreadsheet",
            LiveKind::Slides => "slides",
            LiveKind::Canvas => "canvas",
            LiveKind::Document => "document",
        }
    }

    pub fn of(kind: &str) -> Option<LiveKind> {
        match kind {
            "spreadsheet" => Some(LiveKind::Spreadsheet),
            "slides" => Some(LiveKind::Slides),
            "canvas" => Some(LiveKind::Canvas),
            "document" => Some(LiveKind::Document),
            _ => None,
        }
    }
}

/// A screen to open: its path and its params.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Route {
    pub pathname: String,
    pub params: BTreeMap<String, String>,
}

/// A route from its path and params.
fn route(pathname: &str, params: &[(&str, &str)]) -> Route {
    Route {
        pathname: pathname.to_owned(),
        params: params.iter().map(|(name, value)| ((*name).to_owned(), (*value).to_owned())).collect(),
    }
}

/// A kind of live file, from its name.
pub fn live_kind_of(kind: &str) -> Option<LiveKind> {
    LiveKind::of(kind)
}

/// Whether a file opens on a live file's own screen.
pub fn opens_live(kind: &str) -> bool {
    LiveKind::of(kind).is_some()
}

/// The screen a kind opens on.
pub fn live_screen(kind: LiveKind) -> &'static str {
    LIVE_SCREENS.iter().find(|(name, _)| *name == kind.as_str()).map_or("", |(_, screen)| *screen)
}

/// A kind's line icon.
pub fn live_icon(kind: LiveKind) -> &'static str {
    LIVE_ICONS.iter().find(|(name, _)| *name == kind.as_str()).map_or("", |(_, icon)| *icon)
}

/// A kind's SF Symbol.
pub fn live_sf(kind: LiveKind) -> &'static str {
    LIVE_SF.iter().find(|(name, _)| *name == kind.as_str()).map_or("", |(_, symbol)| *symbol)
}

/// A file's conversation's mark: its live kind's, or a picture's, a video's or a PDF's.
pub fn talk_icon(kind: &str) -> &'static str {
    match kind {
        "image" => "image",
        "video" => "play",
        "pdf" => "file",
        _ => LiveKind::of(kind).map_or("doc", live_icon),
    }
}

/// A live file's own screen, with the message it was opened from when there is one.
pub fn live_route(kind: LiveKind, id: &str, message: Option<&str>) -> Route {
    match message.filter(|message| !message.is_empty()) {
        Some(message) => route(live_screen(kind), &[("id", id), ("m", message)]),
        None => route(live_screen(kind), &[("id", id)]),
    }
}

/// Who is in a live file, and following one of them.
pub fn here_route(id: &str) -> Route {
    route("/here/[id]", &[("id", id)])
}

/// A slide of the file, large.
pub fn slide_route(id: &str, slide: &str) -> Route {
    route("/slides/[id]", &[("id", id), ("slide", slide)])
}

/// Presenting: from a slide, or following the person presenting (their client id).
pub fn slide_show_route(id: &str, at: Option<&str>, follow: Option<i64>) -> Route {
    let mut params = vec![("id", id)];
    if let Some(at) = at.filter(|at| !at.is_empty()) {
        params.push(("at", at));
    }
    if let Some(follow) = follow {
        let client = follow.to_string();
        params.push(("follow", &client));
    }
    route("/slides-show/[id]", &params)
}

/// The words of a slide's text box (`slide` + `el`).
pub fn slide_text_route(id: &str, slide: &str, el: &str) -> Route {
    route("/slide-text/[id]", &[("id", id), ("slide", slide), ("el", el)])
}

/// The words of a canvas's note, text or shape (`shape`).
pub fn slide_shape_route(id: &str, shape: &str) -> Route {
    route("/slide-text/[id]", &[("id", id), ("shape", shape)])
}

/// The layouts for a new slide at a place (`at`).
pub fn slide_layout_at(id: &str, at: usize) -> Route {
    let place = at.to_string();
    route("/slide-layout/[id]", &[("id", id), ("at", &place)])
}

/// The layouts for a slide's new look (`slide`).
pub fn slide_layout_slide(id: &str, slide: &str) -> Route {
    route("/slide-layout/[id]", &[("id", id), ("slide", slide)])
}

/// An editor tool's SF Symbol.
pub fn live_tool_sf(tool: &str) -> Option<&'static str> {
    LIVE_TOOL_SF.iter().find(|(name, _)| *name == tool).map(|(_, symbol)| *symbol)
}

/// A route for the card.
fn route_json(route: &Route) -> Value {
    json!({ "pathname": route.pathname, "params": route.params })
}

/// The state the card reads.
pub fn view() -> Value {
    let plan = live_route(LiveKind::Spreadsheet, "f1", None);
    let anchored = live_route(LiveKind::Document, "f2", Some("m1"));
    json!({
        "headline": format!("{} screens · {} tools", LIVE_SCREENS.len(), LIVE_TOOL_SF.len()),
        "tone": "accent",
        "icon": "rectangle.on.rectangle",
        "screens": LIVE_SCREENS.iter().map(|(kind, screen)| json!({ "kind": kind, "screen": screen })).collect::<Vec<_>>(),
        "made": LIVE_KINDS_MADE,
        "icons": LIVE_ICONS.iter().map(|(kind, icon)| json!({ "kind": kind, "icon": icon })).collect::<Vec<_>>(),
        "symbols": LIVE_SF.iter().map(|(kind, symbol)| json!({ "kind": kind, "symbol": symbol })).collect::<Vec<_>>(),
        "slideScreens": SLIDE_SCREENS.iter().map(|(key, screen)| json!({ "key": key, "screen": screen })).collect::<Vec<_>>(),
        "tools": LIVE_TOOL_SF.iter().map(|(tool, symbol)| json!({ "tool": tool, "symbol": symbol })).collect::<Vec<_>>(),
        "kind": {
            "slides": live_kind_of("slides").map(|kind| kind.as_str()),
            "unknown": live_kind_of("nope").map(|kind| kind.as_str()),
            "opens": opens_live("canvas"),
            "closed": opens_live("nope"),
        },
        "routes": {
            "live": route_json(&plan),
            "anchored": route_json(&anchored),
            "here": route_json(&here_route("f1")),
            "slide": route_json(&slide_route("f1", "s2")),
            "showAt": route_json(&slide_show_route("f1", Some("s2"), None)),
            "showFollow": route_json(&slide_show_route("f1", None, Some(7))),
            "text": route_json(&slide_text_route("f1", "s2", "e3")),
            "shape": route_json(&slide_shape_route("f1", "n4")),
            "layoutAt": route_json(&slide_layout_at("f1", 2)),
            "layoutSlide": route_json(&slide_layout_slide("f1", "s2")),
        },
        "marks": {
            "talkImage": talk_icon("image"),
            "talkVideo": talk_icon("video"),
            "talkPdf": talk_icon("pdf"),
            "talkSlides": talk_icon("slides"),
            "tool": live_tool_sf("frame"),
            "unknownTool": live_tool_sf("nope"),
            "screen": live_screen(LiveKind::Canvas),
            "icon": live_icon(LiveKind::Document),
            "symbol": live_sf(LiveKind::Slides),
        },
        "line": format!("{} · {}", live_screen(LiveKind::Document), talk_icon("pdf")),
        "summary": [
            { "key": "screens", "value": LIVE_SCREENS.len().to_string() },
            { "key": "made", "value": LIVE_KINDS_MADE.len().to_string() },
            { "key": "tools", "value": LIVE_TOOL_SF.len().to_string() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn params(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs.iter().map(|(name, value)| ((*name).to_owned(), (*value).to_owned())).collect()
    }

    #[test]
    fn the_kinds_and_the_marks() {
        assert_eq!(LIVE_SCREENS.len(), 4);
        assert_eq!(LIVE_KINDS_MADE.len(), 4);
        assert_eq!(LIVE_TOOL_SF.len(), 8);
        assert_eq!(live_kind_of("slides"), Some(LiveKind::Slides));
        assert_eq!(live_kind_of("nope"), None);
        assert!(opens_live("canvas"));
        assert!(!opens_live("nope"));
        assert_eq!(live_screen(LiveKind::Spreadsheet), "/spreadsheet/[id]");
        assert_eq!(live_screen(LiveKind::Document), "/document/[id]");
        assert_eq!(live_icon(LiveKind::Document), "doc");
        assert_eq!(live_sf(LiveKind::Slides), "rectangle.on.rectangle");
        // a conversation's mark: the extras, else the live kind's
        assert_eq!(talk_icon("image"), "image");
        assert_eq!(talk_icon("video"), "play");
        assert_eq!(talk_icon("pdf"), "file");
        assert_eq!(talk_icon("slides"), "slides");
        assert_eq!(talk_icon("nope"), "doc");
        assert_eq!(live_tool_sf("frame"), Some("rectangle.dashed"));
        assert_eq!(live_tool_sf("present"), Some("play.rectangle"));
        assert_eq!(live_tool_sf("nope"), None);
    }

    #[test]
    fn the_live_routes() {
        let plan = live_route(LiveKind::Spreadsheet, "f1", None);
        assert_eq!(plan.pathname, "/spreadsheet/[id]");
        assert_eq!(plan.params, params(&[("id", "f1")]));
        // a message opened at
        let anchored = live_route(LiveKind::Document, "f2", Some("m1"));
        assert_eq!(anchored.params, params(&[("id", "f2"), ("m", "m1")]));
        let empty = live_route(LiveKind::Document, "f2", Some(""));
        assert_eq!(empty.params, params(&[("id", "f2")]));
        assert_eq!(here_route("f1").pathname, "/here/[id]");
        assert_eq!(here_route("f1").params, params(&[("id", "f1")]));
    }

    #[test]
    fn the_slide_routes() {
        let slide = slide_route("f1", "s2");
        assert_eq!(slide.pathname, "/slides/[id]");
        assert_eq!(slide.params, params(&[("id", "f1"), ("slide", "s2")]));
        // presenting from a slide, or following someone
        let from_slide = slide_show_route("f1", Some("s2"), None);
        assert_eq!(from_slide.pathname, "/slides-show/[id]");
        assert_eq!(from_slide.params, params(&[("id", "f1"), ("at", "s2")]));
        let following = slide_show_route("f1", None, Some(7));
        assert_eq!(following.params, params(&[("id", "f1"), ("follow", "7")]));
        let both = slide_show_route("f1", Some("s2"), Some(0));
        assert_eq!(both.params, params(&[("id", "f1"), ("at", "s2"), ("follow", "0")]));
        // a text box's words, or a canvas shape's
        assert_eq!(slide_text_route("f1", "s2", "e3").params, params(&[("id", "f1"), ("slide", "s2"), ("el", "e3")]));
        assert_eq!(slide_shape_route("f1", "n4").params, params(&[("id", "f1"), ("shape", "n4")]));
        // the layouts, at a place or for a slide's new look
        assert_eq!(slide_layout_at("f1", 2).params, params(&[("id", "f1"), ("at", "2")]));
        assert_eq!(slide_layout_slide("f1", "s2").params, params(&[("id", "f1"), ("slide", "s2")]));
        assert_eq!(slide_layout_slide("f1", "s2").pathname, "/slide-layout/[id]");
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["screens"].as_array().unwrap().len(), 4);
        assert_eq!(state["routes"]["live"]["pathname"], "/spreadsheet/[id]");
        assert_eq!(state["routes"]["live"]["params"]["id"], "f1");
        assert_eq!(state["routes"]["anchored"]["params"]["m"], "m1");
        assert_eq!(state["routes"]["here"]["pathname"], "/here/[id]");
        assert_eq!(state["routes"]["showFollow"]["params"]["follow"], "7");
        assert_eq!(state["routes"]["text"]["params"]["el"], "e3");
        assert_eq!(state["routes"]["layoutAt"]["params"]["at"], "2");
        assert_eq!(state["kind"]["slides"], "slides");
        assert_eq!(state["kind"]["unknown"], null);
        assert_eq!(state["kind"]["opens"], true);
        assert_eq!(state["marks"]["talkPdf"], "file");
        assert_eq!(state["marks"]["tool"], "rectangle.dashed");
        assert_eq!(state["marks"]["unknownTool"], null);
        assert_eq!(state["summary"][0]["key"], "screens");
    }
}
