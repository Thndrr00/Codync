//! The icon catalog (`iconCatalog`): the names bots use when they place an icon, grouped by what
//! the icon is for. Each entry is a name any icon library understands, not SVG bytes: the bot pairs
//! it with the system or library the artifact already loads. Static data only.

use anyhow::{Result, bail};
use serde::Serialize;
use serde_json::{Value, json};

pub const METHODS: &[&str] = &["iconCatalog"];

/// The order a client shows the groups in.
pub const CATEGORIES: &[&str] = &["navigation", "actions", "media", "status", "files"];

/// One icon: the name a bot writes, the group it belongs to and what it stands for.
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Icon {
    pub name: &'static str,
    pub category: &'static str,
    pub description: &'static str,
}

/// The icons this host ships.
pub const ICONS: &[Icon] = &[
    Icon { name: "home", category: "navigation", description: "The start or overview screen." },
    Icon { name: "search", category: "navigation", description: "Find something by typing." },
    Icon { name: "arrow-left", category: "navigation", description: "Go back or move left." },
    Icon { name: "arrow-right", category: "navigation", description: "Go forward or continue." },
    Icon { name: "arrow-up", category: "navigation", description: "Move up or send upward." },
    Icon { name: "arrow-down", category: "navigation", description: "Move down or receive." },
    Icon { name: "chevron-left", category: "navigation", description: "Previous page or step." },
    Icon { name: "chevron-right", category: "navigation", description: "Next page or step." },
    Icon { name: "chevron-up", category: "navigation", description: "Collapse or show less." },
    Icon { name: "chevron-down", category: "navigation", description: "Expand or show more." },
    Icon { name: "menu", category: "navigation", description: "Open the navigation drawer." },
    Icon { name: "external-link", category: "navigation", description: "Open a link outside this page." },
    Icon { name: "plus", category: "actions", description: "Add or create something." },
    Icon { name: "minus", category: "actions", description: "Remove or decrease something." },
    Icon { name: "edit", category: "actions", description: "Change what is here." },
    Icon { name: "trash", category: "actions", description: "Delete something." },
    Icon { name: "copy", category: "actions", description: "Duplicate or copy to the clipboard." },
    Icon { name: "download", category: "actions", description: "Save a file to this device." },
    Icon { name: "upload", category: "actions", description: "Send a file from this device." },
    Icon { name: "share", category: "actions", description: "Share with someone else." },
    Icon { name: "filter", category: "actions", description: "Narrow what is listed." },
    Icon { name: "sort", category: "actions", description: "Reorder what is listed." },
    Icon { name: "refresh", category: "actions", description: "Load the latest state." },
    Icon { name: "settings", category: "actions", description: "Change how something works." },
    Icon { name: "check", category: "actions", description: "Confirm or mark as done." },
    Icon { name: "close", category: "actions", description: "Dismiss or cancel." },
    Icon { name: "play", category: "media", description: "Start playing." },
    Icon { name: "pause", category: "media", description: "Pause what is playing." },
    Icon { name: "stop", category: "media", description: "Stop playback or recording." },
    Icon { name: "skip-back", category: "media", description: "Go to the previous track." },
    Icon { name: "skip-forward", category: "media", description: "Go to the next track." },
    Icon { name: "volume", category: "media", description: "Sound is on." },
    Icon { name: "volume-off", category: "media", description: "Sound is muted." },
    Icon { name: "mic", category: "media", description: "Record or speak." },
    Icon { name: "mic-off", category: "media", description: "The microphone is off." },
    Icon { name: "image", category: "media", description: "A picture, photo or gallery." },
    Icon { name: "info", category: "status", description: "A neutral explanation." },
    Icon { name: "warning", category: "status", description: "Something needs attention but still works." },
    Icon { name: "error", category: "status", description: "Something failed." },
    Icon { name: "success", category: "status", description: "Everything worked." },
    Icon { name: "help", category: "status", description: "A question or explanation." },
    Icon { name: "lock", category: "status", description: "Private or locked." },
    Icon { name: "unlock", category: "status", description: "Open or unlocked." },
    Icon { name: "eye", category: "status", description: "Visible, or reveal a secret." },
    Icon { name: "eye-off", category: "status", description: "Hidden, or conceal a secret." },
    Icon { name: "bell", category: "status", description: "Notifications are on." },
    Icon { name: "bell-off", category: "status", description: "Notifications are muted." },
    Icon { name: "activity", category: "status", description: "Recent change or live activity." },
    Icon { name: "file", category: "files", description: "One file of any kind." },
    Icon { name: "folder", category: "files", description: "A closed folder." },
    Icon { name: "folder-open", category: "files", description: "An open folder." },
    Icon { name: "document", category: "files", description: "A text document or report." },
    Icon { name: "archive", category: "files", description: "A compressed archive or backup." },
    Icon { name: "code", category: "files", description: "Source code or a snippet." },
    Icon { name: "database", category: "files", description: "Stored data or a dataset." },
    Icon { name: "cloud", category: "files", description: "A file kept in the cloud." },
    Icon { name: "link", category: "files", description: "A reference to somewhere else." },
    Icon { name: "paperclip", category: "files", description: "Attach a file to a message." },
    Icon { name: "clipboard", category: "files", description: "Copied content, or a checklist." },
    Icon { name: "save", category: "files", description: "Keep the current state." },
];

/// `iconCatalog {query?}` → `{categories, groups: [{category, icons}], count}`. `query` matches a
/// name or a description, case-insensitively; groups left empty by a search are dropped.
pub fn call(method: &str, b: &Value) -> Result<Value> {
    if method != "iconCatalog" {
        bail!("unknown icon method {method}");
    }
    let query = b["query"].as_str().map(str::trim).filter(|query| !query.is_empty()).map(str::to_lowercase);
    let mut groups = Vec::with_capacity(CATEGORIES.len());
    let mut count = 0u64;
    for category in CATEGORIES {
        let icons: Vec<&Icon> = ICONS
            .iter()
            .filter(|icon| {
                icon.category == *category
                    && query.as_ref().is_none_or(|query| {
                        icon.name.to_lowercase().contains(query) || icon.description.to_lowercase().contains(query)
                    })
            })
            .collect();
        if icons.is_empty() {
            continue;
        }
        count += u64::try_from(icons.len()).unwrap_or_default();
        groups.push(json!({"category": category, "icons": icons}));
    }
    Ok(json!({"categories": CATEGORIES, "groups": groups, "count": count}))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn the_catalog_has_sixty_unique_icons_across_the_five_groups() {
        assert_eq!(ICONS.len(), 60);
        let mut names = HashSet::new();
        for icon in ICONS {
            assert!(names.insert(icon.name), "duplicate icon {}", icon.name);
            assert!(CATEGORIES.contains(&icon.category), "{} has an unknown group", icon.name);
            assert!(!icon.description.trim().is_empty());
        }
        for category in CATEGORIES {
            assert!(ICONS.iter().any(|icon| icon.category == *category), "{category} is empty");
        }
    }

    #[test]
    fn the_api_groups_every_icon_and_searches_names_or_descriptions() {
        let all = call("iconCatalog", &json!({})).expect("catalog");
        assert_eq!(all["count"], 60);
        assert_eq!(all["groups"].as_array().map(Vec::len), Some(CATEGORIES.len()));

        let arrows = call("iconCatalog", &json!({"query": "arrow"})).expect("catalog");
        assert_eq!(arrows["count"], 5, "the four arrows and filter's \"Narrow\" description");
        assert_eq!(arrows["groups"][0]["category"], "navigation");

        let home = call("iconCatalog", &json!({"query": "HOME"})).expect("catalog");
        assert_eq!(home["count"], 1);
        assert_eq!(home["groups"][0]["icons"][0]["name"], "home");

        let delete = call("iconCatalog", &json!({"query": "delete"})).expect("catalog");
        assert_eq!(delete["groups"][0]["icons"][0]["name"], "trash", "a description matches");

        let none = call("iconCatalog", &json!({"query": "zzz-nothing"})).expect("catalog");
        assert_eq!(none["count"], 0);
        assert_eq!(none["groups"], json!([]));
        assert!(call("iconCatalogExtra", &json!({})).is_err());
    }
}
