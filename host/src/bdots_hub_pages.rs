#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from Coucou's `NotchBuddy/Sources/App/FlowHub.swift` (the pages): the eighteen pages of
//! the hub, their three groups, the settings key each one opens, and the title and symbol each one shows.
//!
//! The pages are read in the order the sidebar lists them: first the dictation's (history, notes, numbers,
//! dictionary, snippets, styles, settings), then the notch's (general, pills, agents, chat, integrations, voice,
//! shortcuts), then mail's (overview, rules, banned, VIP). A settings section names the page it opens, and an
//! unknown section falls back to General. Only `botInsights` uses this.
//!
//! `bdots_hub_themes` colours each page; this lists them.

use serde_json::{Value, json};

/// Every page, in sidebar order.
pub const PAGES: [&str; 18] = [
    "dictation",
    "notes",
    "insights",
    "dictionary",
    "snippets",
    "styles",
    "settings",
    "general",
    "pills",
    "agents",
    "chat",
    "integrations",
    "voice",
    "shortcuts",
    "mailOverview",
    "mailRules",
    "mailBanned",
    "mailVIP",
];

/// The dictation's pages.
pub const FLOW_PAGES: [&str; 7] = ["dictation", "notes", "insights", "dictionary", "snippets", "styles", "settings"];

/// The notch's pages.
pub const NOTCH_PAGES: [&str; 7] = ["general", "pills", "agents", "chat", "integrations", "voice", "shortcuts"];

/// Mail's pages.
pub const MAIL_PAGES: [&str; 4] = ["mailOverview", "mailRules", "mailBanned", "mailVIP"];

/// What each page is called.
pub const TITLES: [(&str, &str); 18] = [
    ("dictation", "Dictation"),
    ("notes", "Notes"),
    ("insights", "Insights"),
    ("dictionary", "Dictionary"),
    ("snippets", "Snippets"),
    ("styles", "Styles"),
    ("settings", "Settings"),
    ("general", "General"),
    ("pills", "Active pills"),
    ("agents", "Agents"),
    ("chat", "Chat"),
    ("integrations", "Integrations"),
    ("voice", "Voice"),
    ("shortcuts", "Shortcuts"),
    ("mailOverview", "Overview"),
    ("mailRules", "Rules"),
    ("mailBanned", "Banned"),
    ("mailVIP", "VIP"),
];

/// The symbol each page shows.
pub const ICONS: [(&str, &str); 18] = [
    ("dictation", "mic"),
    ("notes", "record.circle"),
    ("insights", "chart.bar"),
    ("dictionary", "book.closed"),
    ("snippets", "bolt"),
    ("styles", "textformat"),
    ("settings", "slider.horizontal.3"),
    ("general", "gearshape"),
    ("pills", "square.grid.2x2"),
    ("agents", "terminal"),
    ("chat", "bubble.left.and.bubble.right"),
    ("integrations", "puzzlepiece.extension"),
    ("voice", "waveform"),
    ("shortcuts", "keyboard"),
    ("mailOverview", "tray"),
    ("mailRules", "line.3.horizontal.decrease"),
    ("mailBanned", "nosign"),
    ("mailVIP", "star"),
];

/// The settings section each notch page opens.
pub const SETTINGS: [(&str, &str); 7] = [
    ("general", "general"),
    ("pills", "activepills"),
    ("agents", "agents"),
    ("chat", "chat"),
    ("integrations", "integrations"),
    ("voice", "voice"),
    ("shortcuts", "shortcuts"),
];

/// Whether a name is one of the pages.
pub fn is_page(page: &str) -> bool {
    PAGES.contains(&page)
}

/// Which group a page belongs to: "flow", "notch" or "mail".
pub fn group(page: &str) -> &'static str {
    if FLOW_PAGES.contains(&page) {
        "flow"
    } else if NOTCH_PAGES.contains(&page) {
        "notch"
    } else if MAIL_PAGES.contains(&page) {
        "mail"
    } else {
        ""
    }
}

/// How a group is called: "Flow", "Notch", "Mail".
pub fn group_title(which: &str) -> &'static str {
    match which {
        "flow" => "Flow",
        "notch" => "Notch",
        "mail" => "Mail",
        _ => "",
    }
}

/// The pages of a group, in sidebar order.
pub fn group_pages(which: &str) -> Vec<&'static str> {
    match which {
        "flow" => FLOW_PAGES.to_vec(),
        "notch" => NOTCH_PAGES.to_vec(),
        "mail" => MAIL_PAGES.to_vec(),
        _ => Vec::new(),
    }
}

/// Whether a page belongs to a group.
pub fn is_in_group(page: &str, which: &str) -> bool {
    group(page) == which && !which.is_empty()
}

/// Whether a page is the dictation's.
pub fn is_flow_page(page: &str) -> bool {
    FLOW_PAGES.contains(&page)
}

/// Whether a page is the notch's.
pub fn is_notch_page(page: &str) -> bool {
    NOTCH_PAGES.contains(&page)
}

/// The settings section a page opens, when it is one of the notch's.
pub fn settings_key(page: &str) -> &'static str {
    SETTINGS.iter().find(|(known, _)| *known == page).map_or("", |(_, key)| *key)
}

/// The page a settings section opens; General when the section is not one we know.
pub fn page_for_settings(section: &str) -> &'static str {
    SETTINGS.iter().find(|(_, key)| *key == section).map_or("general", |(page, _)| *page)
}

/// What a page is called.
pub fn title(page: &str) -> &'static str {
    TITLES.iter().find(|(known, _)| *known == page).map_or("", |(_, title)| *title)
}

/// The symbol a page shows.
pub fn icon(page: &str) -> &'static str {
    ICONS.iter().find(|(known, _)| *known == page).map_or("", |(_, icon)| *icon)
}

/// Where a page sits in its group.
pub fn index_in_group(page: &str) -> Option<usize> {
    group_pages(group(page)).iter().position(|known| *known == page)
}

/// The next page of the same group, wrapping at the end.
pub fn next_page(page: &str) -> &'static str {
    let pages = group_pages(group(page));
    match pages.iter().position(|known| *known == page) {
        Some(index) => pages[(index + 1) % pages.len()],
        None => "",
    }
}

/// The previous page of the same group, wrapping at the start.
pub fn previous_page(page: &str) -> &'static str {
    let pages = group_pages(group(page));
    match pages.iter().position(|known| *known == page) {
        Some(index) => pages[(index + pages.len() - 1) % pages.len()],
        None => "",
    }
}

/// How a group's page list reads: "Flow · 7 pages".
pub fn pages_line(which: &str) -> String {
    let count = group_pages(which).len();
    if count == 0 {
        return "No pages".to_owned();
    }
    let word = if count == 1 { "page" } else { "pages" };
    format!("{} · {count} {word}", group_title(which))
}

/// Summary rows for the card.
pub fn summary(page: &str) -> Vec<(&'static str, String)> {
    vec![
        ("page", page.to_owned()),
        ("title", title(page).to_owned()),
        ("group", group(page).to_owned()),
        ("settings", settings_key(page).to_owned()),
        ("icon", icon(page).to_owned()),
    ]
}

/// The state the card reads.
pub fn view(page: &str) -> Value {
    json!({
        "page": page,
        "title": title(page),
        "group": group(page),
        "known": is_page(page),
        "settings": settings_key(page),
        "icon": icon(page),
        "index": index_in_group(page),
        "next": next_page(page),
        "previous": previous_page(page),
        "line": format!("{} · {}", group_title(group(page)), title(page)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants() {
        assert_eq!(PAGES.len(), 18);
        assert_eq!(FLOW_PAGES.len(), 7);
        assert_eq!(NOTCH_PAGES.len(), 7);
        assert_eq!(MAIL_PAGES.len(), 4);
        assert_eq!(TITLES.len(), 18);
        assert_eq!(ICONS.len(), 18);
        assert_eq!(SETTINGS.len(), 7);
        // the three groups hold every page exactly once
        assert_eq!(FLOW_PAGES.len() + NOTCH_PAGES.len() + MAIL_PAGES.len(), PAGES.len());
    }

    #[test]
    fn the_pages_and_their_groups() {
        assert!(is_page("insights"));
        assert!(is_page("mailVIP"));
        assert!(!is_page("nowhere"));
        assert_eq!(group("notes"), "flow");
        assert_eq!(group("voice"), "notch");
        assert_eq!(group("mailRules"), "mail");
        assert_eq!(group("nowhere"), "");
        assert_eq!(group_title("flow"), "Flow");
        assert_eq!(group_title("mail"), "Mail");
        assert_eq!(group_title("nowhere"), "");
        assert!(is_flow_page("dictation"));
        assert!(!is_flow_page("general"));
        assert!(is_notch_page("shortcuts"));
        assert!(!is_notch_page("mailVIP"));
        assert!(is_in_group("styles", "flow"));
        assert!(!is_in_group("styles", "notch"));
        // an empty group is no group
        assert!(!is_in_group("styles", ""));
    }

    #[test]
    fn the_group_pages() {
        assert_eq!(group_pages("flow")[0], "dictation");
        assert_eq!(group_pages("flow").len(), 7);
        assert_eq!(group_pages("mail"), ["mailOverview", "mailRules", "mailBanned", "mailVIP"]);
        assert!(group_pages("nowhere").is_empty());
        assert_eq!(pages_line("flow"), "Flow · 7 pages");
        assert_eq!(pages_line("mail"), "Mail · 4 pages");
        assert_eq!(pages_line("nowhere"), "No pages");
    }

    #[test]
    fn the_settings_sections() {
        assert_eq!(settings_key("pills"), "activepills");
        assert_eq!(settings_key("shortcuts"), "shortcuts");
        // the dictation's pages open no settings section
        assert_eq!(settings_key("insights"), "");
        assert_eq!(page_for_settings("activepills"), "pills");
        assert_eq!(page_for_settings("chat"), "chat");
        // an unknown section falls back to General
        assert_eq!(page_for_settings("nowhere"), "general");
        assert_eq!(page_for_settings(""), "general");
    }

    #[test]
    fn the_titles_and_the_icons() {
        assert_eq!(title("dictation"), "Dictation");
        assert_eq!(title("pills"), "Active pills");
        assert_eq!(title("mailOverview"), "Overview");
        assert_eq!(title("nowhere"), "");
        assert_eq!(icon("insights"), "chart.bar");
        assert_eq!(icon("mailVIP"), "star");
        assert_eq!(icon("nowhere"), "");
    }

    #[test]
    fn the_order_within_a_group() {
        assert_eq!(index_in_group("dictation"), Some(0));
        assert_eq!(index_in_group("settings"), Some(6));
        assert_eq!(index_in_group("nowhere"), None);
        // the next page wraps, and only inside its own group
        assert_eq!(next_page("dictation"), "notes");
        assert_eq!(next_page("settings"), "dictation");
        assert_eq!(previous_page("dictation"), "settings");
        assert_eq!(next_page("mailVIP"), "mailOverview");
        assert_eq!(previous_page("mailOverview"), "mailVIP");
        assert_eq!(next_page("voice"), "shortcuts");
        // the dictation's last page has nothing to do with the notch's first
        assert_eq!(previous_page("settings"), "styles");
        assert_eq!(next_page("nowhere"), "");
        assert_eq!(previous_page("nowhere"), "");
    }

    #[test]
    fn the_state() {
        let state = view("pills");
        assert_eq!(state["title"], "Active pills");
        assert_eq!(state["group"], "notch");
        assert_eq!(state["known"], true);
        assert_eq!(state["settings"], "activepills");
        assert_eq!(state["icon"], "square.grid.2x2");
        assert_eq!(state["index"], 1);
        assert_eq!(state["next"], "agents");
        assert_eq!(state["previous"], "general");
        assert_eq!(state["line"], "Notch · Active pills");
        // a page we do not know is still safe to show
        let unknown = view("nowhere");
        assert_eq!(unknown["known"], false);
        assert_eq!(unknown["title"], "");
        assert!(unknown["index"].is_null());
        assert_eq!(summary("pills").len(), 5);
        assert_eq!(summary("pills")[2].1, "notch");
    }
}
