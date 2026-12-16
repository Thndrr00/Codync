#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `apps/mobile/src/features/dock/logic.ts` (Apache 2.0): the places the
//! system's bottom toolbar reaches on the iPhone — the tab roots that carry it, what its menu opens (each in a sheet
//! over Chats), and where the app's links go from there.
//!
//! A conversation is its channel and its thread; a thread and its channel are two conversations. A link without a
//! group lands in the copy it is opened from; while a sheet is up a conversation opens under it, and another
//! conversation in front leaves it and is pushed from the screens under. A tab root leaves the sheet too. Only
//! `botInsights` uses this.
//!
//! `bdots_links` builds conversation links; this places them.

use std::collections::BTreeMap;

use serde_json::{Value, json};

/// The tab roots that carry the toolbar at their foot.
pub const DOCK_SECTIONS: &[&str] = &["chats", "drive", "agents", "activity"];

/// What the button's menu opens, in the order it lists them.
pub const MENU_SECTIONS: &[&str] = &["drive", "agents", "activity"];

/// What a section sheet shows.
pub const SHEET_SECTIONS: &[&str] = &["drive", "agents", "activity", "members", "connectors"];

/// The button's symbol: the places, not one of them.
pub const PLACES_SYMBOL: &str = "square.grid.2x2";

/// The screens under the sheets.
pub const BASE_GROUP: &str = "(main)";

/// The same screens inside a section sheet.
pub const SHEET_GROUP: &str = "(sheet)";

/// A section's first screen inside its sheet.
pub const SECTION_ROUTE: &str = "section/[name]";

/// A conversation's screen, by its name.
pub const CONVERSATION_ROUTE: &str = "chat/[channelId]";

/// The places already at the bottom of a stack.
pub const TAB_ROOTS: &[&str] = &["/", "/drive", "/agents", "/activity", "/search"];

/// Each menu section's tab root.
pub const DOCK_HREFS: &[(&str, &str)] = &[("drive", "/drive"), ("agents", "/agents"), ("activity", "/activity")];

/// Each menu row's label.
pub const DOCK_LABELS: &[(&str, &str)] =
    &[("drive", "mobile.drive.title"), ("agents", "mobile.tabs.agents"), ("activity", "mobile.tabs.activity")];

/// The bar's title over each section sheet.
pub const SECTION_TITLES: &[(&str, &str)] = &[
    ("drive", "mobile.drive.title"),
    ("agents", "mobile.agents.title"),
    ("activity", "mobile.activity.title"),
    ("members", "members.title"),
    ("connectors", "mobile.connectors.title"),
];

/// A conversation: its channel, and its thread (none for the channel itself).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Conversation {
    pub channel_id: String,
    pub thread_id: Option<String>,
}

/// A link: a path with its query, or a pathname with its params.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Href {
    Path(String),
    Object { pathname: String, params: BTreeMap<String, String> },
}

impl Href {
    /// A link from a path.
    pub fn path(path: &str) -> Href {
        Href::Path(path.to_owned())
    }
}

/// Where a link goes from the screen it is followed on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Place {
    /// Where the router puts it: in the copy it is followed from.
    AsIs,
    /// On the screens under the sheets.
    Base(String),
    /// The sheet closes, then the link is followed from the screens under it.
    Leave { path: String, push: bool },
    /// A section's sheet, in place of its hidden tab.
    Sheet(&'static str),
}

/// Whether a name is one of the menu's sections.
pub fn is_menu_section(name: &str) -> bool {
    MENU_SECTIONS.contains(&name)
}

/// Whether a name is one of the sheets' sections.
pub fn is_sheet_section(name: &str) -> bool {
    SHEET_SECTIONS.contains(&name)
}

/// Whether a sheet's page is a grouped list (Settings' pages), not a tab root's plain one.
pub fn is_grouped_section(name: Option<&str>) -> bool {
    matches!(name, Some("members" | "connectors"))
}

/// A section's sheet: the app's, or under a measuring build's preview.
pub fn section_sheet_href(name: &str, base: &str, query: &str) -> String {
    let path =
        if base.is_empty() { format!("/{SHEET_GROUP}/section/{name}") } else { format!("{base}/section/{name}") };
    if query.is_empty() { path } else { format!("{path}?{query}") }
}

/// A link's path, without its query or hash.
pub fn path_of_href(href: &Href) -> String {
    let raw = match href {
        Href::Path(path) => path,
        Href::Object { pathname, .. } => pathname,
    };
    raw.split(['?', '#']).next().unwrap_or("").to_owned()
}

/// The link with its path replaced, its query and params kept, in the same form.
pub fn with_path(href: &Href, path: &str) -> Href {
    match href {
        Href::Object { params, .. } => Href::Object { pathname: path.to_owned(), params: params.clone() },
        Href::Path(raw) => {
            let old = path_of_href(href);
            Href::Path(format!("{path}{}", &raw[old.len().min(raw.len())..]))
        }
    }
}

/// One of a link's params: in its query or among its params.
fn param_of(href: &Href, name: &str) -> Option<String> {
    match href {
        Href::Object { params, .. } => params.get(name).cloned(),
        Href::Path(raw) => {
            let query = raw.split('#').next().unwrap_or("").split_once('?').map_or("", |(_, query)| query);
            query.split('&').find_map(|pair| pair.strip_prefix(&format!("{name}="))).map(str::to_owned)
        }
    }
}

/// A conversation from a channel and a `thread` param: missing, empty or the channel's own id is the channel.
fn conversation(channel_id: &str, thread: Option<&str>) -> Conversation {
    Conversation {
        channel_id: channel_id.to_owned(),
        thread_id: thread.filter(|thread| !thread.is_empty() && *thread != channel_id).map(str::to_owned),
    }
}

/// The conversation a route of the app's screens shows; none for any other.
pub fn route_conversation(name: &str, params: Option<&BTreeMap<String, String>>) -> Option<Conversation> {
    if name != CONVERSATION_ROUTE {
        return None;
    }
    let params = params?;
    let channel_id = params.get("channelId").filter(|id| !id.is_empty())?;
    Some(conversation(channel_id, params.get("thread").map(String::as_str)))
}

/// The conversation a link opens; none for any other link.
pub fn href_conversation(href: &Href) -> Option<Conversation> {
    let path = path_of_href(href);
    let id = path.strip_prefix("/chat/")?;
    if id.contains('/') {
        return None;
    }
    let channel_id = if id == "[channelId]" { param_of(href, "channelId")? } else { id.to_owned() };
    if channel_id.is_empty() {
        return None;
    }
    Some(conversation(&channel_id, param_of(href, "thread").as_deref()))
}

/// A path named with the screens under the sheets' group.
fn in_base(path: &str) -> String {
    if path == "/" { format!("/{BASE_GROUP}") } else { format!("/{BASE_GROUP}{path}") }
}

/// Where the app's link goes on this phone, in place of where the router alone would put it.
pub fn place_of(href: &Href, docked: bool, sheet_up: bool, under: Option<&Conversation>) -> Place {
    let path = path_of_href(href);
    if path.starts_with("/(") {
        return Place::AsIs;
    }
    if docked {
        if let Some((section, _)) = DOCK_HREFS.iter().find(|(_, href)| *href == path) {
            return Place::Sheet(section);
        }
    }
    if !sheet_up {
        return Place::AsIs;
    }
    if path.starts_with("/chat/") {
        let to = href_conversation(href);
        let another = under.is_some_and(|front| to.as_ref() != Some(front));
        return if another { Place::Leave { path: in_base(&path), push: true } } else { Place::Base(in_base(&path)) };
    }
    if TAB_ROOTS.contains(&path.as_str()) {
        return Place::Leave { path: in_base(&path), push: false };
    }
    Place::AsIs
}

/// A link as text (its path and query), for the card.
fn href_text(href: &Href) -> String {
    match href {
        Href::Path(path) => path.clone(),
        Href::Object { pathname, params } => {
            if params.is_empty() {
                pathname.clone()
            } else {
                let query = params.iter().map(|(name, value)| format!("{name}={value}")).collect::<Vec<_>>().join("&");
                format!("{pathname}?{query}")
            }
        }
    }
}

/// A conversation for the card.
fn conversation_json(conversation: &Conversation) -> Value {
    json!({ "channelId": conversation.channel_id, "threadId": conversation.thread_id })
}

/// A place for the card.
fn place_json(place: &Place) -> Value {
    match place {
        Place::AsIs => json!({ "kind": "as-is" }),
        Place::Base(path) => json!({ "kind": "base", "path": path }),
        Place::Leave { path, push } => json!({ "kind": "leave", "path": path, "push": push }),
        Place::Sheet(section) => json!({ "kind": "sheet", "section": section }),
    }
}

/// The state the card reads.
pub fn view() -> Value {
    let href = Href::path("/chat/c1?thread=t1&m=m9");
    let object = Href::Object {
        pathname: "/chat/[channelId]".to_owned(),
        params: BTreeMap::from([("channelId".to_owned(), "c2".to_owned()), ("thread".to_owned(), "t2".to_owned())]),
    };
    let front = Conversation { channel_id: "c1".to_owned(), thread_id: Some("t1".to_owned()) };
    let place = place_of(&href, false, true, Some(&front));
    let another = place_of(&href, false, true, Some(&Conversation { channel_id: "c9".to_owned(), thread_id: None }));
    let docked = place_of(&Href::path("/drive"), true, false, None);
    let tab = place_of(&Href::path("/search"), false, true, None);
    let grouped = is_grouped_section(Some("members"));
    json!({
        "headline": format!("{} sections · {} sheets", DOCK_SECTIONS.len(), SHEET_SECTIONS.len()),
        "tone": "accent",
        "icon": PLACES_SYMBOL,
        "dock": DOCK_SECTIONS,
        "menu": MENU_SECTIONS,
        "sheets": SHEET_SECTIONS,
        "hrefs": DOCK_HREFS.iter().map(|(section, href)| json!({ "section": section, "href": href })).collect::<Vec<_>>(),
        "labels": DOCK_LABELS.iter().map(|(section, key)| json!({ "section": section, "key": key })).collect::<Vec<_>>(),
        "titles": SECTION_TITLES.iter().map(|(section, key)| json!({ "section": section, "key": key })).collect::<Vec<_>>(),
        "section": {
            "sheet": section_sheet_href("members", "", ""),
            "preview": section_sheet_href("members", "/preview", "file=a"),
            "route": SECTION_ROUTE,
            "groups": [BASE_GROUP, SHEET_GROUP],
        },
        "path": path_of_href(&href),
        "withPath": href_text(&with_path(&href, "/chat/c3")),
        "objectPath": path_of_href(&object),
        "conversation": href_conversation(&href).as_ref().map(conversation_json),
        "objectConversation": href_conversation(&object).as_ref().map(conversation_json),
        "route": route_conversation(CONVERSATION_ROUTE, Some(&BTreeMap::from([
            ("channelId".to_owned(), "c4".to_owned()),
            ("thread".to_owned(), "c4".to_owned()),
        ]))).as_ref().map(conversation_json),
        "places": {
            "here": place_json(&place),
            "another": place_json(&another),
            "docked": place_json(&docked),
            "tab": place_json(&tab),
            "grouped": grouped,
            "inside": { "kind": "as-is" },
        },
        "same": is_menu_section("drive") && is_sheet_section("members") && !is_menu_section("members"),
        "roots": TAB_ROOTS,
        "line": format!("{} sheets · {} places", SHEET_SECTIONS.len(), TAB_ROOTS.len()),
        "summary": [
            { "key": "dock", "value": DOCK_SECTIONS.len().to_string() },
            { "key": "sheets", "value": SHEET_SECTIONS.len().to_string() },
            { "key": "roots", "value": TAB_ROOTS.len().to_string() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn convo(channel: &str, thread: Option<&str>) -> Conversation {
        Conversation { channel_id: channel.to_owned(), thread_id: thread.map(str::to_owned) }
    }

    #[test]
    fn constants() {
        assert_eq!(DOCK_SECTIONS, ["chats", "drive", "agents", "activity"]);
        assert_eq!(MENU_SECTIONS, ["drive", "agents", "activity"]);
        assert_eq!(SHEET_SECTIONS.len(), 5);
        assert_eq!((BASE_GROUP, SHEET_GROUP), ("(main)", "(sheet)"));
        assert_eq!(TAB_ROOTS.len(), 5);
        assert_eq!(DOCK_HREFS.len(), 3);
        assert_eq!(SECTION_TITLES.len(), 5);
        assert!(is_menu_section("drive"));
        assert!(!is_menu_section("members"));
        assert!(is_sheet_section("connectors"));
        assert!(is_grouped_section(Some("members")));
        assert!(!is_grouped_section(Some("drive")));
        assert!(!is_grouped_section(None));
    }

    #[test]
    fn a_sections_sheet() {
        assert_eq!(section_sheet_href("members", "", ""), "/(sheet)/section/members");
        assert_eq!(section_sheet_href("members", "/preview", ""), "/preview/section/members");
        assert_eq!(section_sheet_href("drive", "", "file=a"), "/(sheet)/section/drive?file=a");
    }

    #[test]
    fn the_paths() {
        let href = Href::path("/chat/c1?thread=t1#m");
        assert_eq!(path_of_href(&href), "/chat/c1");
        // its query and hash follow
        assert_eq!(with_path(&href, "/chat/c3"), Href::path("/chat/c3?thread=t1#m"));
        // an object keeps its params
        let object =
            Href::Object { pathname: "/a".to_owned(), params: BTreeMap::from([("x".to_owned(), "1".to_owned())]) };
        assert_eq!(
            with_path(&object, "/b"),
            Href::Object { pathname: "/b".to_owned(), params: BTreeMap::from([("x".to_owned(), "1".to_owned())]) }
        );
        assert_eq!(path_of_href(&object), "/a");
    }

    #[test]
    fn the_conversations() {
        // a channel and its thread
        let href = Href::path("/chat/c1?thread=t1");
        assert_eq!(href_conversation(&href), Some(convo("c1", Some("t1"))));
        // a thread that is the channel says nothing
        assert_eq!(href_conversation(&Href::path("/chat/c1?thread=c1")), Some(convo("c1", None)));
        // the route's own path with its params
        let object = Href::Object {
            pathname: "/chat/[channelId]".to_owned(),
            params: BTreeMap::from([("channelId".to_owned(), "c2".to_owned())]),
        };
        assert_eq!(href_conversation(&object), Some(convo("c2", None)));
        // anything else is none
        assert_eq!(href_conversation(&Href::path("/drive")), None);
        assert_eq!(href_conversation(&Href::path("/chat/c1/x")), None);
        // a route's conversation
        let route = route_conversation(
            CONVERSATION_ROUTE,
            Some(&BTreeMap::from([("channelId".to_owned(), "c4".to_owned()), ("thread".to_owned(), "t4".to_owned())])),
        );
        assert_eq!(route, Some(convo("c4", Some("t4"))));
        assert_eq!(route_conversation("drive", None), None);
    }

    #[test]
    fn where_a_link_goes() {
        // a path naming its group goes where it says
        assert_eq!(place_of(&Href::path("/(main)/chat/c1"), true, true, None), Place::AsIs);
        // docked, a section's root opens its sheet
        assert_eq!(place_of(&Href::path("/drive"), true, false, None), Place::Sheet("drive"));
        // not docked: as it is
        assert_eq!(place_of(&Href::path("/drive"), false, false, None), Place::AsIs);
        // a conversation over the one in front: under the sheets
        let front = convo("c1", Some("t1"));
        assert_eq!(
            place_of(&Href::path("/chat/c1?thread=t1"), false, true, Some(&front)),
            Place::Base("/(main)/chat/c1".to_owned())
        );
        // another conversation: the sheet closes and it is pushed from under
        assert_eq!(
            place_of(&Href::path("/chat/c9"), false, true, Some(&front)),
            Place::Leave { path: "/(main)/chat/c9".to_owned(), push: true }
        );
        // a tab root leaves the sheet
        assert_eq!(
            place_of(&Href::path("/search"), false, true, None),
            Place::Leave { path: "/(main)/search".to_owned(), push: false }
        );
        // home too, with its group
        assert_eq!(
            place_of(&Href::path("/"), false, true, None),
            Place::Leave { path: "/(main)".to_owned(), push: false }
        );
        // something else stays inside the sheet
        assert_eq!(place_of(&Href::path("/settings/vault"), false, true, None), Place::AsIs);
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["path"], "/chat/c1");
        assert_eq!(state["withPath"], "/chat/c3?thread=t1&m=m9");
        assert_eq!(state["conversation"]["channelId"], "c1");
        assert_eq!(state["conversation"]["threadId"], "t1");
        assert_eq!(state["route"]["threadId"], null);
        assert_eq!(state["places"]["here"]["kind"], "base");
        assert_eq!(state["places"]["here"]["path"], "/(main)/chat/c1");
        assert_eq!(state["places"]["another"]["push"], true);
        assert_eq!(state["places"]["docked"]["section"], "drive");
        assert_eq!(state["same"], true);
        assert_eq!(state["summary"][0]["key"], "dock");
    }
}
