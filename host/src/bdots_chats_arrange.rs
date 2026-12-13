#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `features/chats/home-layout.ts` and `chats/split.ts` (Apache 2.0): Conversas
//! as the person arranged it — which parts show and in what order, and whether the right hand's field stands under the
//! title — and the conversation a split shows beside its list, as the window changes size class.
//!
//! A part a remembered layout doesn't name (one added since) takes its default place; a name it no longer knows is
//! dropped. Closing a wide window pushes the chosen conversation as a page; opening one puts a pushed conversation back
//! in the split. Only `botInsights` uses this.
//!
//! `bdots_app_links` tells a safe id in a conversation's link.

use serde_json::{Value, json};

/// The parts that change places, in their order by default.
pub const HOME_PARTS: &[HomePart] = &[HomePart::Continue, HomePart::Widgets, HomePart::Pinned, HomePart::Recent];

/// A part that may be hidden but always stands last.
pub const LAST_PART: &str = "otherChannels";

/// A part of Conversas that changes places.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HomePart {
    Continue,
    Widgets,
    Pinned,
    Recent,
}

impl HomePart {
    pub fn as_str(self) -> &'static str {
        match self {
            HomePart::Continue => "continue",
            HomePart::Widgets => "widgets",
            HomePart::Pinned => "pinned",
            HomePart::Recent => "recent",
        }
    }

    pub fn of(name: &str) -> Option<HomePart> {
        match name {
            "continue" => Some(HomePart::Continue),
            "widgets" => Some(HomePart::Widgets),
            "pinned" => Some(HomePart::Pinned),
            "recent" => Some(HomePart::Recent),
            _ => None,
        }
    }
}

/// A part that may be hidden (Recentes never is).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HidablePart {
    Continue,
    Widgets,
    Pinned,
    OtherChannels,
}

impl HidablePart {
    pub fn as_str(self) -> &'static str {
        match self {
            HidablePart::Continue => "continue",
            HidablePart::Widgets => "widgets",
            HidablePart::Pinned => "pinned",
            HidablePart::OtherChannels => LAST_PART,
        }
    }

    pub fn of(name: &str) -> Option<HidablePart> {
        match name {
            "continue" => Some(HidablePart::Continue),
            "widgets" => Some(HidablePart::Widgets),
            "pinned" => Some(HidablePart::Pinned),
            "otherChannels" => Some(HidablePart::OtherChannels),
            _ => None,
        }
    }
}

/// Conversas as the person arranged it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HomeLayout {
    /// Every part once, in the person's order.
    pub order: Vec<HomePart>,
    /// The parts turned off; Recentes is never one of them.
    pub hidden: Vec<HidablePart>,
    /// The right hand's field under the large title.
    pub field: bool,
}

impl Default for HomeLayout {
    fn default() -> HomeLayout {
        HomeLayout { order: HOME_PARTS.to_vec(), hidden: Vec::new(), field: true }
    }
}

/// A conversation the split shows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChatTarget {
    pub channel_id: String,
    pub thread_id: Option<String>,
}

/// What the window changing size class does with the conversation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Handoff {
    Push(ChatTarget),
    Split(ChatTarget),
}

impl Handoff {
    pub fn as_str(&self) -> &'static str {
        match self {
            Handoff::Push(_) => "push",
            Handoff::Split(_) => "split",
        }
    }

    pub fn chat(&self) -> &ChatTarget {
        match self {
            Handoff::Push(chat) | Handoff::Split(chat) => chat,
        }
    }
}

/// The layout as remembered; anything unreadable is the default.
pub fn parse_layout(raw: Option<&str>) -> HomeLayout {
    let Some(raw) = raw else {
        return HomeLayout::default();
    };
    let Ok(Value::Object(saved)) = serde_json::from_str::<Value>(raw) else {
        return HomeLayout::default();
    };
    let mut order: Vec<HomePart> = saved
        .get("order")
        .and_then(Value::as_array)
        .map(|list| {
            list.iter().filter_map(Value::as_str).filter_map(HomePart::of).fold(Vec::new(), |mut out, part| {
                if !out.contains(&part) {
                    out.push(part);
                }
                out
            })
        })
        .unwrap_or_default();
    for (index, part) in HOME_PARTS.iter().enumerate() {
        if !order.contains(part) {
            order.insert(index.min(order.len()), *part);
        }
    }
    let hidden: Vec<HidablePart> = saved
        .get("hidden")
        .and_then(Value::as_array)
        .map(|list| {
            list.iter().filter_map(Value::as_str).filter_map(HidablePart::of).fold(Vec::new(), |mut out, part| {
                if !out.contains(&part) {
                    out.push(part);
                }
                out
            })
        })
        .unwrap_or_default();
    let field = saved.get("field") != Some(&Value::Bool(false));
    HomeLayout { order, hidden, field }
}

/// What to keep: none when it is the default (nothing to remember).
pub fn serialize_layout(layout: &HomeLayout) -> Option<String> {
    if is_default_layout(layout) {
        return None;
    }
    Some(
        json!({
            "order": layout.order.iter().map(|part| part.as_str()).collect::<Vec<_>>(),
            "hidden": layout.hidden.iter().map(|part| part.as_str()).collect::<Vec<_>>(),
            "field": layout.field,
        })
        .to_string(),
    )
}

/// Whether it is the default layout.
pub fn is_default_layout(layout: &HomeLayout) -> bool {
    layout.field
        && layout.hidden.is_empty()
        && layout.order.len() == HOME_PARTS.len()
        && layout.order.iter().zip(HOME_PARTS).all(|(part, default)| part == default)
}

/// Whether a part shows on Conversas.
pub fn shows(layout: &HomeLayout, part: &str) -> bool {
    !layout.hidden.iter().any(|hidden| hidden.as_str() == part)
}

/// The layout with a part shown or hidden (Recentes always shows).
pub fn set_shown(layout: &HomeLayout, part: HidablePart, on: bool) -> HomeLayout {
    let mut hidden: Vec<HidablePart> = layout.hidden.iter().copied().filter(|hidden| *hidden != part).collect();
    if !on {
        hidden.push(part);
    }
    HomeLayout { order: layout.order.clone(), hidden, field: layout.field }
}

/// The layout with the part at `from` moved to `to` (indexes in `order`).
pub fn move_part(layout: &HomeLayout, from: usize, to: usize) -> HomeLayout {
    let mut order = layout.order.clone();
    if from >= order.len() {
        return layout.clone();
    }
    let moved = order.remove(from);
    if to > order.len() {
        return layout.clone();
    }
    order.insert(to, moved);
    HomeLayout { order, hidden: layout.hidden.clone(), field: layout.field }
}

/// The same conversation: the same channel and thread.
pub fn same_chat(left: Option<&ChatTarget>, right: Option<&ChatTarget>) -> bool {
    match (left, right) {
        (None, None) => true,
        (Some(left), Some(right)) => left.channel_id == right.channel_id && left.thread_id == right.thread_id,
        _ => false,
    }
}

/// A conversation's name in a split's store.
pub fn chat_key(chat: &ChatTarget) -> String {
    format!("{}:{}", chat.channel_id, chat.thread_id.as_deref().unwrap_or(""))
}

/// The conversation a row of Conversas opens; none for an agent with none yet.
pub fn chat_of_row(kind: &str, channel_id: &str, thread_id: Option<&str>) -> Option<ChatTarget> {
    if channel_id.is_empty() {
        return None;
    }
    let threaded = kind == "thread" || kind == "mission";
    Some(ChatTarget {
        channel_id: channel_id.to_owned(),
        thread_id: thread_id.filter(|thread| threaded && !thread.is_empty()).map(str::to_owned),
    })
}

/// The first conversation of a list (the most recent first), from (kind, channel, thread).
pub fn first_chat_of(rows: &[(String, String, Option<String>)]) -> Option<ChatTarget> {
    rows.iter().find_map(|(kind, channel, thread)| chat_of_row(kind, channel, thread.as_deref()))
}

/// The conversation pushed over the tabs when it is what shows.
pub fn pushed_chat_of(segments: &[String], channel_id: Option<&str>, thread: Option<&str>) -> Option<ChatTarget> {
    let count = segments.len();
    if count < 3
        || segments[count - 1] != "[channelId]"
        || segments[count - 2] != "chat"
        || segments[count - 3] != "(main)"
    {
        return None;
    }
    let channel = channel_id.filter(|id| crate::bdots_app_links::is_safe_id(id))?;
    Some(ChatTarget {
        channel_id: channel.to_owned(),
        thread_id: thread
            .filter(|thread| crate::bdots_app_links::is_safe_id(thread) && *thread != channel)
            .map(str::to_owned),
    })
}

/// A conversation's address as the split opens it; none for any other place, or an agent's request for help.
pub fn chat_of_href(href: &str) -> Option<ChatTarget> {
    let (path, query) = href.split_once('?').unwrap_or((href, ""));
    let channel = path.strip_prefix("/chat/").filter(|id| !id.is_empty() && !id.contains('/'))?;
    if !crate::bdots_app_links::is_safe_id(channel) {
        return None;
    }
    let mut thread = None;
    for pair in query.split('&').filter(|pair| !pair.is_empty()) {
        let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
        if name == "handoff" {
            return None;
        }
        if name == "thread" {
            thread = Some(value);
        }
    }
    Some(ChatTarget {
        channel_id: channel.to_owned(),
        thread_id: thread
            .filter(|thread| crate::bdots_app_links::is_safe_id(thread) && *thread != channel)
            .map(str::to_owned),
    })
}

/// What the window changing size class does with the conversation.
pub fn handoff_of(
    before: bool,
    wide: bool,
    split_shown: bool,
    chosen: Option<&ChatTarget>,
    pushed: Option<&ChatTarget>,
) -> Option<Handoff> {
    if before && !wide {
        return chosen.filter(|_| split_shown).cloned().map(Handoff::Push);
    }
    if !before && wide {
        return pushed.cloned().map(Handoff::Split);
    }
    None
}

/// A layout for the card.
fn layout_json(layout: &HomeLayout) -> Value {
    json!({
        "order": layout.order.iter().map(|part| part.as_str()).collect::<Vec<_>>(),
        "hidden": layout.hidden.iter().map(|part| part.as_str()).collect::<Vec<_>>(),
        "field": layout.field,
    })
}

/// A conversation for the card.
fn chat_json(chat: &ChatTarget) -> Value {
    json!({ "channelId": chat.channel_id, "threadId": chat.thread_id })
}

/// The state the card reads.
pub fn view() -> Value {
    let layout = parse_layout(Some(r#"{"order":["pinned","continue","widgets"],"hidden":["widgets"],"field":false}"#));
    let bad = parse_layout(Some("nope"));
    let moved = move_part(&layout, 0, 2);
    let shown_again = set_shown(&layout, HidablePart::Widgets, true);
    let only_hidden = set_shown(&layout, HidablePart::Continue, false);
    let rows = vec![
        ("dm".to_owned(), "c1".to_owned(), None),
        ("thread".to_owned(), "c2".to_owned(), Some("t2".to_owned())),
        ("mission".to_owned(), "c3".to_owned(), Some("c3".to_owned())),
    ];
    let first = first_chat_of(&rows);
    let segments = vec!["(tabs)".to_owned(), "(main)".to_owned(), "chat".to_owned(), "[channelId]".to_owned()];
    let pushed = pushed_chat_of(&segments, Some("c2"), Some("t2"));
    let same_thread = chat_of_href("/chat/c2?thread=t2");
    let handoff = handoff_of(true, false, true, same_thread.as_ref(), None);
    let back = handoff_of(false, true, true, None, pushed.as_ref());
    json!({
        "headline": format!("{} parts · {}", HOME_PARTS.len(), shown_again.order.len()),
        "tone": "accent",
        "icon": "rectangle.3.group",
        "parts": HOME_PARTS.iter().map(|part| part.as_str()).collect::<Vec<_>>(),
        "last": LAST_PART,
        "default": layout_json(&HomeLayout::default()),
        "parsed": {
            "layout": layout_json(&layout),
            "bad": layout_json(&bad),
            "moved": layout_json(&moved),
            "shownAgain": layout_json(&shown_again),
            "onlyHidden": layout_json(&only_hidden),
            "serialized": serialize_layout(&layout),
            "defaultSerialized": serialize_layout(&HomeLayout::default()),
            "isDefault": is_default_layout(&HomeLayout::default()),
        },
        "shows": {
            "recent": shows(&layout, "recent"),
            "widgets": shows(&layout, "widgets"),
            "other": shows(&layout, LAST_PART),
        },
        "chats": {
            "first": first.as_ref().map(chat_json),
            "pushed": pushed.as_ref().map(chat_json),
            "same": same_chat(first.as_ref(), Some(&ChatTarget { channel_id: "c1".to_owned(), thread_id: None })),
            "key": first.as_ref().map(chat_key),
            "href": same_thread.as_ref().map(chat_json),
            "handoff": same_thread.as_ref().map(chat_json),
            "handoffOff": chat_of_href("/chat/c2?handoff=1").map(chat_json),
            "pushedOff": pushed_chat_of(&segments, Some("c2"), Some("a b")).map(chat_json),
        },
        "handoffs": {
            "toPush": handoff.as_ref().map(|step| json!({ "kind": step.as_str(), "chat": chat_json(step.chat()) })),
            "toSplit": back.as_ref().map(|step| json!({ "kind": step.as_str(), "chat": chat_json(step.chat()) })),
            "none": handoff_of(true, false, false, same_thread.as_ref(), None).map(|step| step.as_str()),
        },
        "line": format!("{} · {}", layout.order.len(), layout.hidden.len()),
        "summary": [
            { "key": "parts", "value": HOME_PARTS.len().to_string() },
            { "key": "hidden", "value": layout.hidden.len().to_string() },
            { "key": "chats", "value": rows.len().to_string() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chat(channel: &str, thread: Option<&str>) -> ChatTarget {
        ChatTarget { channel_id: channel.to_owned(), thread_id: thread.map(str::to_owned) }
    }

    fn names<T: Copy + AsName>(parts: &[T]) -> Vec<&'static str> {
        parts.iter().map(|part| part.name()).collect()
    }

    trait AsName {
        fn name(self) -> &'static str;
    }

    impl AsName for HomePart {
        fn name(self) -> &'static str {
            self.as_str()
        }
    }

    impl AsName for HidablePart {
        fn name(self) -> &'static str {
            self.as_str()
        }
    }

    #[test]
    fn the_layout() {
        // the default
        let default = HomeLayout::default();
        assert_eq!(names(&default.order), ["continue", "widgets", "pinned", "recent"]);
        assert!(default.hidden.is_empty() && default.field);
        assert!(is_default_layout(&default));
        assert_eq!(serialize_layout(&default), None);
        // a remembered one: unknown names dropped, missing parts at their default place, each once
        let layout = parse_layout(Some(
            r#"{"order":["pinned","nope","pinned","continue"],"hidden":["widgets","nope"],"field":false}"#,
        ));
        assert_eq!(names(&layout.order), ["pinned", "widgets", "continue", "recent"]);
        assert_eq!(names(&layout.hidden), ["widgets"]);
        assert!(!layout.field);
        assert!(!is_default_layout(&layout));
        assert!(serialize_layout(&layout).is_some());
        // unreadable is the default
        assert_eq!(parse_layout(Some("nope")), default);
        assert_eq!(parse_layout(Some("[]")), default);
        assert_eq!(parse_layout(None), default);
        // a layout with no field key keeps the field
        assert!(parse_layout(Some("{}")).field);
        // shown and hidden
        assert!(shows(&layout, "recent"));
        assert!(!shows(&layout, "widgets"));
        let shown = set_shown(&layout, HidablePart::Widgets, true);
        assert!(shows(&shown, "widgets"));
        let hidden = set_shown(&shown, HidablePart::Pinned, false);
        assert!(!shows(&hidden, "pinned"));
        // moved: from its place to the other
        let moved = move_part(&layout, 0, 2);
        assert_eq!(names(&moved.order), ["widgets", "continue", "pinned", "recent"]);
        assert_eq!(move_part(&layout, 9, 0), layout);
        assert_eq!(move_part(&layout, 0, 9), layout);
        // to the end
        let end = move_part(&layout, 0, 3);
        assert_eq!(names(&end.order), ["widgets", "continue", "recent", "pinned"]);
    }

    #[test]
    fn the_chats() {
        assert!(same_chat(None, None));
        assert!(!same_chat(Some(&chat("c1", None)), None));
        assert!(same_chat(Some(&chat("c1", Some("t1"))), Some(&chat("c1", Some("t1")))));
        assert!(!same_chat(Some(&chat("c1", None)), Some(&chat("c1", Some("t1")))));
        assert_eq!(chat_key(&chat("c1", None)), "c1:");
        assert_eq!(chat_key(&chat("c1", Some("t1"))), "c1:t1");
        // a row's conversation: threads and missions carry theirs; an agent without one is none
        assert_eq!(chat_of_row("dm", "c1", Some("t1")), Some(chat("c1", None)));
        assert_eq!(chat_of_row("thread", "c2", Some("t2")), Some(chat("c2", Some("t2"))));
        assert_eq!(chat_of_row("mission", "c3", Some("c3")), Some(chat("c3", Some("c3"))));
        assert_eq!(chat_of_row("channel", "", None), None);
        // the first conversation of a list
        let rows = vec![
            ("dm".to_owned(), String::new(), None),
            ("dm".to_owned(), "c1".to_owned(), None),
            ("thread".to_owned(), "c2".to_owned(), Some("t2".to_owned())),
        ];
        assert_eq!(first_chat_of(&rows), Some(chat("c1", None)));
        assert_eq!(first_chat_of(&[]), None);
        // the one pushed over the tabs
        let segments = vec!["(tabs)".to_owned(), "(main)".to_owned(), "chat".to_owned(), "[channelId]".to_owned()];
        assert_eq!(pushed_chat_of(&segments, Some("c2"), Some("t2")), Some(chat("c2", Some("t2"))));
        assert_eq!(pushed_chat_of(&segments, Some("c2"), Some("c2")), Some(chat("c2", None)));
        assert_eq!(pushed_chat_of(&segments, Some("a b"), None), None);
        assert_eq!(pushed_chat_of(&segments[..2], Some("c2"), None), None);
        assert_eq!(pushed_chat_of(&["(tabs)".to_owned()], Some("c2"), None), None);
        // a conversation's address
        assert_eq!(chat_of_href("/chat/c2?thread=t2"), Some(chat("c2", Some("t2"))));
        assert_eq!(chat_of_href("/chat/c2"), Some(chat("c2", None)));
        assert_eq!(chat_of_href("/chat/c2?handoff=1"), None);
        assert_eq!(chat_of_href("/drive/c2"), None);
        assert_eq!(chat_of_href("/chat/a b"), None);
    }

    #[test]
    fn the_handoffs() {
        let chosen = chat("c1", None);
        let pushed = chat("c2", Some("t2"));
        // wide to compact: the chosen one is pushed, when the split shows
        assert_eq!(handoff_of(true, false, true, Some(&chosen), None), Some(Handoff::Push(chosen.clone())));
        assert_eq!(handoff_of(true, false, false, Some(&chosen), None), None);
        assert_eq!(handoff_of(true, false, true, None, None), None);
        // compact to wide: the pushed one opens in the split
        assert_eq!(handoff_of(false, true, true, None, Some(&pushed)), Some(Handoff::Split(pushed.clone())));
        assert_eq!(handoff_of(false, true, true, None, None), None);
        // no change of size class
        assert_eq!(handoff_of(true, true, true, Some(&chosen), Some(&pushed)), None);
        assert_eq!(handoff_of(false, false, true, Some(&chosen), Some(&pushed)), None);
        assert_eq!(Handoff::Push(chosen).as_str(), "push");
        assert_eq!(Handoff::Split(pushed).as_str(), "split");
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["parts"].as_array().unwrap().len(), 4);
        assert_eq!(state["parsed"]["layout"]["order"][0], "pinned");
        assert_eq!(state["parsed"]["layout"]["hidden"][0], "widgets");
        assert_eq!(state["parsed"]["layout"]["field"], false);
        assert_eq!(state["parsed"]["bad"]["order"][0], "continue");
        assert_eq!(state["parsed"]["moved"]["order"][2], "pinned");
        assert_eq!(state["shows"]["widgets"], false);
        assert_eq!(state["shows"]["recent"], true);
        assert_eq!(state["chats"]["first"]["channelId"], "c1");
        assert_eq!(state["chats"]["same"], true);
        assert_eq!(state["chats"]["key"], "c1:");
        assert_eq!(state["chats"]["handoffOff"], null);
        assert_eq!(state["handoffs"]["toPush"]["kind"], "push");
        assert_eq!(state["handoffs"]["toSplit"]["kind"], "split");
        assert_eq!(state["handoffs"]["none"], null);
        assert_eq!(state["summary"][0]["key"], "parts");
    }
}
