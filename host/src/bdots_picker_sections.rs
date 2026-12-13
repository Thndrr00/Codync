#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `features/shared/picker-sections.ts`, `features/dashboards/option-pick.ts`,
//! `features/connectors/nav.ts` and `features/connectors/pick-level.ts` (Apache 2.0): the app's picker (one choice or
//! several) — options in runs under their section's header, the words a search reads, when the field appears, filtering,
//! toggling several — and a service's level with its mark, and Connectors' links.
//!
//! A section's options stand together; an option without one opens a run of its own. The search field appears on its own
//! from nine options. Only `botInsights` uses this.
//!
//! `bdots_search_extra` matches words; `bdots_app_links` encodes a link's part.

use serde_json::{Value, json};

/// From this many options the list gets its search field.
pub const PICK_SEARCH_FROM: usize = 9;

/// Faces stay alive in a short list; a long one draws them still.
pub const PICK_LIVE_UP_TO: usize = 12;

/// Connectors' screens stand under this route.
pub const CONNECTORS: &str = "/connectors";

/// An agent's level on a service or a mailbox.
pub const LEVELS: &[&str] = &["none", "read", "write"];

/// Each level's mark in the picker: nothing, reading, writing.
pub const LEVEL_ICONS: &[(&str, &str)] = &[("none", "eyeoff"), ("read", "eye"), ("write", "pen")];

/// An option of the app's picker.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PickOption {
    pub key: String,
    pub label: String,
    /// A quieter line under it.
    pub sub: Option<String>,
    /// The header of the group it opens and the ones after it share.
    pub section: Option<String>,
    /// More words the search finds it by, never shown.
    pub keywords: Option<String>,
    /// Its level in a tree (a folder picker).
    pub depth: Option<i64>,
    /// Listed but not pickable.
    pub disabled: bool,
    /// A short fact on the right, faint.
    pub value: Option<String>,
}

/// A run of options under one header.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PickSection {
    pub key: String,
    pub title: Option<String>,
    pub options: Vec<PickOption>,
}

/// Options in runs under their section's header; one run with no header when none says one.
pub fn sections_of(options: &[PickOption]) -> Vec<PickSection> {
    let mut out: Vec<PickSection> = Vec::new();
    for option in options {
        match out.last_mut() {
            Some(last) if option.section.is_none() || option.section == last.title => last.options.push(option.clone()),
            _ => out.push(PickSection {
                key: option.section.clone().unwrap_or_else(|| option.key.clone()),
                title: option.section.clone(),
                options: vec![option.clone()],
            }),
        }
    }
    out
}

/// What a search reads in an option: its words, its line, its group and its keywords.
pub fn pick_text(option: &PickOption) -> String {
    [Some(option.label.as_str()), option.sub.as_deref(), option.section.as_deref(), option.keywords.as_deref()]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Whether a pick with this many options gets its search field on its own.
pub fn needs_search(count: usize) -> bool {
    count >= PICK_SEARCH_FROM
}

/// The options a query leaves, by their words.
pub fn filter_options(options: &[PickOption], query: &str) -> Vec<PickOption> {
    options
        .iter()
        .filter(|option| crate::bdots_search_extra::matches_words(&pick_text(option), query))
        .cloned()
        .collect()
}

/// The options as the list shows them: all, or the query's when the field is on.
pub fn visible_options(options: &[PickOption], search: bool, query: &str) -> Vec<PickOption> {
    if search || needs_search(options.len()) { filter_options(options, query) } else { options.to_vec() }
}

/// One of several checked or unchecked.
pub fn toggle_pick(values: &[String], key: &str) -> Vec<String> {
    if values.iter().any(|value| value == key) {
        values.iter().filter(|value| value.as_str() != key).cloned().collect()
    } else {
        let mut out = values.to_vec();
        out.push(key.to_owned());
        out
    }
}

/// Whether one of several is checked.
pub fn is_picked(values: &[String], key: &str) -> bool {
    values.iter().any(|value| value == key)
}

/// A level from its name.
pub fn level_of(key: &str) -> Option<&'static str> {
    LEVELS.iter().find(|level| **level == key).copied()
}

/// A level's mark in the picker.
pub fn level_icon(level: &str) -> &'static str {
    LEVEL_ICONS.iter().find(|(name, _)| *name == level).map_or("", |(_, icon)| *icon)
}

/// A screen of Connectors (`""`, `"/category"`, `"/<id>"`) with its params.
pub fn connectors_href(path: &str, params: &[(String, Option<String>)]) -> String {
    let query = params
        .iter()
        .filter_map(|(key, value)| {
            value.as_ref().map(|value| format!("{key}={}", crate::bdots_app_links::encode_component(value)))
        })
        .collect::<Vec<_>>()
        .join("&");
    format!("{CONNECTORS}{path}{}", if query.is_empty() { String::new() } else { format!("?{query}") })
}

/// Where an option stands in the list.
pub fn pick_index(options: &[PickOption], key: &str) -> Option<usize> {
    options.iter().position(|option| option.key == key)
}

/// The options' keys, in the list's order.
pub fn pick_keys(options: &[PickOption]) -> Vec<String> {
    options.iter().map(|option| option.key.clone()).collect()
}

/// An option for the card.
fn option_json(option: &PickOption) -> Value {
    json!({
        "key": option.key,
        "label": option.label,
        "sub": option.sub,
        "section": option.section,
        "depth": option.depth,
        "disabled": option.disabled,
        "value": option.value,
    })
}

/// The state the card reads.
pub fn view() -> Value {
    let options = vec![
        PickOption {
            key: "a".to_owned(),
            label: "Ada".to_owned(),
            sub: Some("Lead".to_owned()),
            section: Some("Suas".to_owned()),
            keywords: Some("atlas".to_owned()),
            depth: None,
            disabled: false,
            value: None,
        },
        PickOption {
            key: "b".to_owned(),
            label: "Bo".to_owned(),
            sub: None,
            section: Some("Suas".to_owned()),
            keywords: None,
            depth: None,
            disabled: true,
            value: Some("88%".to_owned()),
        },
        PickOption {
            key: "c".to_owned(),
            label: "Cy".to_owned(),
            sub: Some("Ventas".to_owned()),
            section: Some("Do equipo".to_owned()),
            keywords: None,
            depth: Some(1),
            disabled: false,
            value: None,
        },
        PickOption {
            key: "d".to_owned(),
            label: "Di".to_owned(),
            sub: None,
            section: None,
            keywords: None,
            depth: None,
            disabled: false,
            value: None,
        },
    ];
    let sections = sections_of(&options);
    let filtered = filter_options(&options, "ada");
    let by_keyword = filter_options(&options, "atlas");
    let visible = visible_options(&options, false, "");
    let visible_query = visible_options(&options, false, "bo");
    let toggled = toggle_pick(&["a".to_owned()], "b");
    let untoggled = toggle_pick(&toggled, "a");
    let params = vec![("category".to_owned(), Some("files & mail".to_owned())), ("blank".to_owned(), None)];
    json!({
        "headline": format!("{} options · {} sections", options.len(), sections.len()),
        "tone": "accent",
        "icon": "list.bullet.rectangle",
        "searchFrom": PICK_SEARCH_FROM,
        "liveUpTo": PICK_LIVE_UP_TO,
        "connectors": CONNECTORS,
        "levels": LEVELS,
        "levelIcons": LEVEL_ICONS.iter().map(|(level, icon)| json!({ "level": level, "icon": icon })).collect::<Vec<_>>(),
        "options": options.iter().map(option_json).collect::<Vec<_>>(),
        "sections": sections.iter().map(|section| json!({
            "key": section.key,
            "title": section.title,
            "keys": pick_keys(&section.options),
        })).collect::<Vec<_>>(),
        "text": {
            "a": pick_text(&options[0]),
            "b": pick_text(&options[1]),
        },
        "filter": {
            "ada": filtered.iter().map(|option| option.key.clone()).collect::<Vec<_>>(),
            "keyword": by_keyword.iter().map(|option| option.key.clone()).collect::<Vec<_>>(),
            "none": filter_options(&options, "zzz").len(),
            "visible": visible.len(),
            "visibleQuery": visible_query.iter().map(|option| option.key.clone()).collect::<Vec<_>>(),
        },
        "toggle": {
            "on": toggled,
            "off": untoggled,
            "picked": is_picked(&toggled, "b"),
            "unpicked": is_picked(&toggled, "c"),
        },
        "levelsInfo": {
            "read": level_of("read"),
            "unknown": level_of("nope"),
            "noneIcon": level_icon("none"),
            "readIcon": level_icon("read"),
            "writeIcon": level_icon("write"),
        },
        "hrefs": {
            "root": connectors_href("", &[]),
            "category": connectors_href("/category", &params),
        },
        "picks": {
            "index": pick_index(&options, "c"),
            "missing": pick_index(&options, "nope"),
            "keys": pick_keys(&options),
        },
        "line": format!("{} · {}", sections.len(), filtered.len()),
        "summary": [
            { "key": "options", "value": options.len().to_string() },
            { "key": "sections", "value": sections.len().to_string() },
            { "key": "levels", "value": LEVELS.len().to_string() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn option(key: &str, label: &str, section: Option<&str>) -> PickOption {
        PickOption {
            key: key.to_owned(),
            label: label.to_owned(),
            section: section.map(str::to_owned),
            ..PickOption::default()
        }
    }

    #[test]
    fn the_sections() {
        let options = vec![
            option("a", "Ada", Some("Suas")),
            option("b", "Bo", Some("Suas")),
            option("c", "Cy", Some("Do equipo")),
            option("d", "Di", None),
        ];
        let sections = sections_of(&options);
        assert_eq!(sections.len(), 3);
        assert_eq!(sections[0].key, "Suas");
        assert_eq!(sections[0].title.as_deref(), Some("Suas"));
        assert_eq!(pick_keys(&sections[0].options), ["a", "b"]);
        assert_eq!(sections[1].key, "Do equipo");
        assert_eq!(pick_keys(&sections[1].options), ["c"]);
        // one without a section runs alone, named by its key
        assert_eq!(sections[2].key, "d");
        assert_eq!(sections[2].title, None);
        assert_eq!(pick_keys(&sections[2].options), ["d"]);
        assert!(sections_of(&[]).is_empty());
        // an option without a section continues the run before it; a later header does too
        let repeated = vec![option("a", "A", Some("X")), option("b", "B", None), option("c", "C", Some("X"))];
        let sections = sections_of(&repeated);
        assert_eq!(sections.len(), 1);
        assert_eq!(pick_keys(&sections[0].options), ["a", "b", "c"]);
    }

    #[test]
    fn the_search() {
        assert_eq!(PICK_SEARCH_FROM, 9);
        assert!(!needs_search(8));
        assert!(needs_search(9));
        let mut rich = option("a", "Ada", Some("Suas"));
        rich.sub = Some("Lead".to_owned());
        rich.keywords = Some("atlas".to_owned());
        assert_eq!(pick_text(&rich), "Ada Lead Suas atlas");
        let options = vec![rich, option("b", "Bo", None)];
        // by label, line, group or keyword, case folded
        assert_eq!(pick_tags(filter_options(&options, "ada")), ["a"]);
        assert_eq!(pick_tags(filter_options(&options, "atlas")), ["a"]);
        assert_eq!(pick_tags(filter_options(&options, "suas")), ["a"]);
        assert!(filter_options(&options, "zzz").is_empty());
        // the field shows itself from nine options, or is asked for
        assert_eq!(visible_options(&options, false, "ada").len(), 2);
        assert_eq!(pick_tags(visible_options(&options, true, "ada")), ["a"]);
        let many: Vec<PickOption> =
            (0..9).map(|index| option(&format!("k{index}"), &format!("Op {index}"), None)).collect();
        assert_eq!(pick_tags(visible_options(&many, false, "Op 3")), ["k3"]);
        // several at once: checked, unchecked
        let values = toggle_pick(&[], "a");
        assert_eq!(values, ["a"]);
        let values = toggle_pick(&values, "b");
        assert!(is_picked(&values, "a") && is_picked(&values, "b"));
        assert_eq!(toggle_pick(&values, "a"), ["b"]);
        assert!(!is_picked(&values, "c"));
    }

    fn pick_tags(options: Vec<PickOption>) -> Vec<String> {
        options.into_iter().map(|option| option.key).collect()
    }

    #[test]
    fn the_levels_and_the_links() {
        assert_eq!(LEVELS, ["none", "read", "write"]);
        assert_eq!(level_of("read"), Some("read"));
        assert_eq!(level_of("nope"), None);
        assert_eq!(level_icon("none"), "eyeoff");
        assert_eq!(level_icon("read"), "eye");
        assert_eq!(level_icon("write"), "pen");
        assert_eq!(level_icon("nope"), "");
        // Connectors' links, the params encoded and the absent ones left out
        assert_eq!(connectors_href("", &[]), "/connectors");
        assert_eq!(
            connectors_href(
                "/category",
                &[("category".to_owned(), Some("files & mail".to_owned())), ("blank".to_owned(), None)]
            ),
            "/connectors/category?category=files%20%26%20mail"
        );
        assert_eq!(connectors_href("/x", &[]), "/connectors/x");
        // where an option stands
        let options = vec![option("a", "A", None), option("b", "B", None)];
        assert_eq!(pick_index(&options, "b"), Some(1));
        assert_eq!(pick_index(&options, "nope"), None);
        assert_eq!(pick_keys(&options), ["a", "b"]);
        assert_eq!(PICK_LIVE_UP_TO, 12);
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["sections"].as_array().unwrap().len(), 3);
        assert_eq!(state["sections"][0]["keys"], json!(["a", "b"]));
        assert_eq!(state["text"]["a"], "Ada Lead Suas atlas");
        assert_eq!(state["filter"]["ada"], json!(["a"]));
        assert_eq!(state["filter"]["keyword"], json!(["a"]));
        assert_eq!(state["filter"]["none"], 0);
        assert_eq!(state["filter"]["visible"], 4);
        assert_eq!(state["filter"]["visibleQuery"], json!(["b"]));
        assert_eq!(state["toggle"]["on"], json!(["a", "b"]));
        assert_eq!(state["toggle"]["picked"], true);
        assert_eq!(state["levelsInfo"]["readIcon"], "eye");
        assert_eq!(state["hrefs"]["category"], "/connectors/category?category=files%20%26%20mail");
        assert_eq!(state["picks"]["index"], 2);
        assert_eq!(state["summary"][0]["key"], "options");
    }
}
