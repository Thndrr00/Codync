#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `apps/mobile/src/features/settings/logic.ts` and
//! `packages/client/src/lib/personal-view.ts` (Apache 2.0): the workspace's settings on the phone — which sections
//! each person opens, their groups, the short list of a personal workspace, the value under each area, and what to
//! say when the workspace's context misses an idea or its name is left.
//!
//! A permission list decides what opens (the server checks every request anyway). A personal workspace lists About
//! you, AI and usage, Connectors, the Vault and Computers in its short list, People only once someone else is a
//! member, and holds Billing on the AI page. Only `botInsights` uses this.
//!
//! `bdots_settings_file` and `bdots_settings_search` cover a settings file and its search; this is the list itself.

use serde_json::{Value, json};

/// The phone's settings groups, in order.
pub const SETTINGS_GROUPS: &[&str] = &["org", "people", "ai", "connectors", "advanced"];

/// Each group's name, as the words the web's list shows.
pub const GROUP_LABELS: &[(&str, &str)] = &[
    ("org", "mobile.settings.group.org"),
    ("people", "mobile.settings.group.people"),
    ("ai", "settings.section.usage"),
    ("connectors", "access.kind.connectors"),
    ("advanced", "settings.advanced"),
];

/// A settings section's row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Section {
    pub id: &'static str,
    pub group: &'static str,
    pub icon: &'static str,
    pub href: &'static str,
    /// The permission that opens it; none: everyone.
    pub permission: Option<&'static str>,
}

/// The web's settings in the phone's groups, each thing once.
pub const SETTINGS_SECTIONS: &[Section] = &[
    Section { id: "general", group: "org", icon: "home", href: "/settings/general", permission: Some("configure") },
    Section { id: "media", group: "org", icon: "sticker", href: "/settings/media", permission: Some("configure") },
    Section { id: "members", group: "people", icon: "members", href: "/me/members", permission: Some("read") },
    Section {
        id: "invites",
        group: "people",
        icon: "mail",
        href: "/settings/invites",
        permission: Some("invite_people"),
    },
    Section { id: "roles", group: "people", icon: "lock", href: "/settings/roles", permission: Some("manage_roles") },
    Section { id: "usage", group: "ai", icon: "chart", href: "/usage", permission: None },
    Section { id: "connectors", group: "connectors", icon: "join", href: "/connectors", permission: None },
    Section { id: "skills", group: "connectors", icon: "sparkle", href: "/settings/skills", permission: Some("read") },
    Section { id: "vault", group: "connectors", icon: "key", href: "/settings/vault", permission: Some("read") },
    Section {
        id: "access",
        group: "connectors",
        icon: "shield",
        href: "/settings/access",
        permission: Some("manage_agents"),
    },
    Section { id: "apps", group: "connectors", icon: "share", href: "/settings/apps", permission: None },
    Section {
        id: "integrations",
        group: "connectors",
        icon: "bolt",
        href: "/settings/integrations",
        permission: Some("manage_connectors"),
    },
    Section { id: "computers", group: "advanced", icon: "laptop", href: "/settings/devices", permission: Some("read") },
    Section {
        id: "storage",
        group: "advanced",
        icon: "archive",
        href: "/settings/storage",
        permission: Some("configure"),
    },
    Section {
        id: "import",
        group: "advanced",
        icon: "out",
        href: "/settings/import",
        permission: Some("create_agents"),
    },
    Section { id: "audit", group: "advanced", icon: "list", href: "/settings/audit", permission: Some("view_audit") },
];

/// A group whose name already says the rest gets a shorter one for its rows.
pub const SECTION_SHORT: &[(&str, &str)] = &[
    ("computers", "mobile.devices.title"),
    ("members", "mobile.settings.section.members"),
    ("invites", "settings.section.invites"),
    ("roles", "mobile.settings.section.roles"),
    ("access", "mobile.settings.section.access"),
    ("connectors", "mobile.settings.section.connectors"),
];

/// A personal workspace's short list.
pub const PERSONAL_SHORT: &[&str] = &["account", "general", "usage", "connectors", "vault", "devices", "computers"];

/// The short list once other people are members: People joins it.
pub const PERSONAL_SHARED: &[&str] =
    &["account", "general", "members", "usage", "connectors", "vault", "devices", "computers"];

/// The sections a personal workspace shows on another one's page.
pub const PERSONAL_PARTS: &[(&str, &str)] = &[("billing", "usage")];

/// Whether a membership may a permission.
pub fn can(permissions: &[String], permission: &str) -> bool {
    permissions.iter().any(|held| held == permission)
}

/// Whether a section opens for these permissions.
pub fn section_allowed(id: &str, permissions: &[String]) -> bool {
    SETTINGS_SECTIONS
        .iter()
        .find(|section| section.id == id)
        .is_some_and(|section| section.permission.is_none_or(|permission| can(permissions, permission)))
}

/// The sections this membership opens, in order.
pub fn visible_sections(permissions: &[String]) -> Vec<&'static str> {
    SETTINGS_SECTIONS
        .iter()
        .filter(|section| section.permission.is_none_or(|permission| can(permissions, permission)))
        .map(|section| section.id)
        .collect()
}

/// The sections the membership opens, by group, empty groups left out.
pub fn grouped_sections(permissions: &[String]) -> Vec<(&'static str, Vec<&'static str>)> {
    SETTINGS_GROUPS
        .iter()
        .filter_map(|group| {
            let ids: Vec<&'static str> = SETTINGS_SECTIONS
                .iter()
                .filter(|section| {
                    section.group == *group && section.permission.is_none_or(|permission| can(permissions, permission))
                })
                .map(|section| section.id)
                .collect();
            if ids.is_empty() { None } else { Some((*group, ids)) }
        })
        .collect()
}

/// How many sections this membership opens.
pub fn visible_count(permissions: &[String]) -> usize {
    visible_sections(permissions).len()
}

/// A row's shorter name when its group already says the rest.
pub fn section_short(id: &str) -> Option<&'static str> {
    SECTION_SHORT.iter().find(|(section, _)| *section == id).map(|(_, key)| *key)
}

/// A group's name, as the words the web's list shows.
pub fn group_label(group: &str) -> &'static str {
    GROUP_LABELS.iter().find(|(name, _)| *name == group).map_or("settings.advanced", |(_, key)| *key)
}

/// The group a section belongs to.
pub fn section_group(id: &str) -> Option<&'static str> {
    SETTINGS_SECTIONS.iter().find(|section| section.id == id).map(|section| section.group)
}

/// A section's icon.
pub fn section_icon(id: &str) -> Option<&'static str> {
    SETTINGS_SECTIONS.iter().find(|section| section.id == id).map(|section| section.icon)
}

/// The phone's screen for a section.
pub fn section_href(id: &str) -> Option<&'static str> {
    SETTINGS_SECTIONS.iter().find(|section| section.id == id).map(|section| section.href)
}

/// A personal workspace's short list: with other people here, the one People is on.
pub fn personal_short(others: Option<usize>) -> Vec<&'static str> {
    if others.is_some_and(|others| others > 0) { PERSONAL_SHARED.to_vec() } else { PERSONAL_SHORT.to_vec() }
}

/// The section whose page also shows `id` in a personal workspace, when the person may open it.
pub fn personal_host(id: &str, open: &[&str]) -> Option<&'static str> {
    PERSONAL_PARTS.iter().find(|(part, _)| *part == id).map(|(_, host)| *host).filter(|host| open.contains(host))
}

/// A personal workspace's settings: the short list, then Advanced with every other one.
pub fn personal_sections(open: &[&str], others: Option<usize>) -> (Vec<&'static str>, Vec<&'static str>) {
    let short = personal_short(others);
    let main: Vec<&'static str> = short.iter().filter(|id| open.contains(id)).copied().collect();
    let advanced: Vec<&'static str> =
        open.iter().filter(|id| !short.contains(id) && personal_host(id, open).is_none()).copied().collect();
    (main, advanced)
}

/// What a personal workspace's AI page holds at its foot: the sections it hosts.
pub fn personal_ai_parts(open: &[&str]) -> Vec<&'static str> {
    open.iter().filter(|id| personal_host(id, open).is_some()).copied().collect()
}

/// One value per row on the workspace's page, short: a count or a state.
pub fn area_values(
    overview: Option<(u64, u64, f64)>,
    uses_api: bool,
    waiting: Option<u64>,
    connectors: Option<usize>,
    skills: Option<usize>,
    computers: Option<(u64, u64)>,
) -> Vec<(&'static str, String)> {
    let mut out = Vec::new();
    if let Some((people, agents, budget)) = overview {
        out.push(("members", people.to_string()));
        out.push(("access", agents.to_string()));
        if uses_api {
            out.push(("usage", format!("{:.0}%", budget)));
        }
    }
    if let Some(waiting) = waiting.filter(|waiting| *waiting > 0) {
        out.push(("invites", waiting.to_string()));
    }
    if let Some(count) = connectors.filter(|count| *count > 0) {
        out.push(("connectors", count.to_string()));
    }
    if let Some(count) = skills.filter(|count| *count > 0) {
        out.push(("skills", count.to_string()));
    }
    if let Some((count, online)) = computers.filter(|(count, _)| *count > 0) {
        out.push(("computers", format!("{online} / {count}")));
    }
    out
}

/// The ideas the organization's context still misses, by their label.
pub fn missing_ideas(context: &str, labels: &[&str]) -> Vec<String> {
    let context = context.to_lowercase();
    labels.iter().filter(|label| !context.contains(&label.to_lowercase())).map(|label| (*label).to_owned()).collect()
}

/// The context with an idea started on a paragraph of its own.
pub fn with_idea(context: &str, label: &str) -> String {
    let trimmed = context.trim_end();
    if context.trim().is_empty() { format!("{label}: ") } else { format!("{trimmed}\n\n{label}: ") }
}

/// What leaving the name field does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NameLeave {
    Save(String),
    Reset(String),
}

/// Leaving the name field: save the trimmed name when it changed, put the saved one back when emptied, else nothing.
pub fn name_on_leave(draft: &str, saved: Option<&str>) -> Option<NameLeave> {
    let next = draft.trim();
    if next.is_empty() {
        return Some(NameLeave::Reset(saved.unwrap_or("").to_owned()));
    }
    if Some(next) != saved { Some(NameLeave::Save(next.to_owned())) } else { None }
}

/// A settings section's name key: its own in a personal workspace for the ones it renames.
pub fn section_name_key(id: &str, personal: bool) -> String {
    if personal && matches!(id, "general" | "members") {
        format!("settings.section.{id}Personal")
    } else {
        format!("settings.section.{id}")
    }
}

/// A settings section's line key, with the personal variant where there is one.
pub fn section_text_key(id: &str, personal: bool) -> String {
    if personal && matches!(id, "general" | "members" | "usage" | "connectors" | "roles") {
        format!("settings.sectionText.{id}Personal")
    } else {
        format!("settings.sectionText.{id}")
    }
}

/// The state the card reads.
pub fn view() -> Value {
    let read = vec!["read".to_owned()];
    let open = visible_sections(&read);
    let (main, advanced) = personal_sections(&["general", "usage", "billing", "roles"], Some(0));
    let values = area_values(Some((5, 2, 40.0)), true, Some(3), Some(2), Some(4), Some((3, 2)));
    let leave = name_on_leave("  New name ", Some("Old"));
    json!({
        "headline": format!("{} sections · {} groups", open.len(), grouped_sections(&read).len()),
        "tone": if open.len() > 3 { "accent" } else { "secondary" },
        "icon": "gearshape",
        "sections": open,
        "groups": grouped_sections(&read).iter().map(|(group, ids)| json!({
            "group": group, "label": group_label(group), "sections": ids,
        })).collect::<Vec<_>>(),
        "count": visible_count(&read),
        "access": {
            "general": section_allowed("general", &read),
            "members": section_allowed("members", &read),
        },
        "row": { "group": section_group("vault"), "icon": section_icon("vault"), "href": section_href("vault"), "short": section_short("computers") },
        "personal": {
            "short": personal_short(Some(0)),
            "shared": personal_short(Some(1)),
            "host": personal_host("billing", &["usage"]),
            "main": main,
            "advanced": advanced,
            "ai": personal_ai_parts(&["usage", "billing"]),
        },
        "values": values.iter().map(|(key, value)| json!({ "key": key, "value": value })).collect::<Vec<_>>(),
        "missing": missing_ideas("We build for families", &["Who for", "families"]),
        "idea": with_idea("We build for families", "Who for"),
        "leave": match &leave {
            Some(NameLeave::Save(name)) => json!({ "kind": "save", "value": name }),
            Some(NameLeave::Reset(name)) => json!({ "kind": "reset", "value": name }),
            None => json!({ "kind": null }),
        },
        "name": section_name_key("general", true),
        "text": section_text_key("general", true),
        "groupsCount": SETTINGS_GROUPS.len(),
        "sectionsCount": SETTINGS_SECTIONS.len(),
        "line": format!("{} sections · {} rows", open.len(), values.len()),
        "summary": [
            { "key": "sections", "value": open.len().to_string() },
            { "key": "groups", "value": grouped_sections(&read).len().to_string() },
            { "key": "values", "value": values.len().to_string() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn perms(list: &[&str]) -> Vec<String> {
        list.iter().map(|item| (*item).to_owned()).collect()
    }

    #[test]
    fn constants() {
        assert_eq!(SETTINGS_GROUPS.len(), 5);
        assert_eq!(GROUP_LABELS.len(), 5);
        assert_eq!(SETTINGS_SECTIONS.len(), 16);
        assert_eq!(SECTION_SHORT.len(), 6);
        assert_eq!(PERSONAL_SHORT.len(), 7);
        assert_eq!(PERSONAL_SHARED.len(), 8);
        assert_eq!(PERSONAL_PARTS, [("billing", "usage")]);
    }

    #[test]
    fn what_opens() {
        assert!(can(&perms(&["read"]), "read"));
        assert!(!can(&perms(&["read"]), "configure"));
        // a member reads: the people, the AI, the connectors, skills, the Vault, apps and the computers
        let open = visible_sections(&perms(&["read"]));
        assert_eq!(open, ["members", "usage", "connectors", "skills", "vault", "apps", "computers"]);
        assert_eq!(visible_count(&perms(&["read"])), 7);
        // a manager configures
        let manager = visible_sections(&perms(&["configure", "read", "manage_roles"]));
        assert!(manager.contains(&"general"));
        assert!(manager.contains(&"roles"));
        assert!(!manager.contains(&"audit"));
        // by group, empty ones left out
        let groups = grouped_sections(&perms(&["read"]));
        assert_eq!(groups[0].0, "people");
        assert_eq!(groups[0].1, ["members"]);
        assert_eq!(groups.len(), 4);
        // a section's own permission
        assert!(section_allowed("vault", &perms(&["read"])));
        assert!(!section_allowed("general", &perms(&["read"])));
        assert!(section_allowed("usage", &[]));
    }

    #[test]
    fn a_rows_name() {
        assert_eq!(section_group("vault"), Some("connectors"));
        assert_eq!(section_icon("vault"), Some("key"));
        assert_eq!(section_href("vault"), Some("/settings/vault"));
        assert_eq!(section_group("nope"), None);
        assert_eq!(section_short("computers"), Some("mobile.devices.title"));
        assert_eq!(section_short("general"), None);
        assert_eq!(group_label("people"), "mobile.settings.group.people");
        assert_eq!(group_label("nope"), "settings.advanced");
    }

    #[test]
    fn a_personal_workspace() {
        // alone: People stays under Advanced
        assert!(!personal_short(None).contains(&"members"));
        assert!(personal_short(Some(1)).contains(&"members"));
        // the short list, then Advanced with every other one
        let (main, advanced) = personal_sections(&["general", "usage", "billing", "roles"], Some(0));
        assert_eq!(main, ["general", "usage"]);
        // billing is held by the AI page, not listed again
        assert_eq!(advanced, ["roles"]);
        // with company, People joins the short list
        let (main, _) = personal_sections(&["general", "members"], Some(2));
        assert_eq!(main, ["general", "members"]);
        // the section another page holds
        assert_eq!(personal_host("billing", &["usage"]), Some("usage"));
        assert_eq!(personal_host("billing", &["general"]), None);
        assert_eq!(personal_host("roles", &["usage"]), None);
        assert_eq!(personal_ai_parts(&["usage", "billing"]), ["billing"]);
    }

    #[test]
    fn the_areas_values() {
        // counts and a percentage
        let values = area_values(Some((5, 2, 40.0)), true, None, None, None, None);
        assert_eq!(values, [("members", "5".to_owned()), ("access", "2".to_owned()), ("usage", "40%".to_owned())]);
        // no API: no usage, never 0%
        let values = area_values(Some((5, 2, 40.0)), false, None, None, None, None);
        assert!(!values.iter().any(|(key, _)| *key == "usage"));
        // what there is to count
        let values = area_values(None, false, Some(3), Some(2), Some(4), Some((3, 2)));
        assert_eq!(
            values,
            [
                ("invites", "3".to_owned()),
                ("connectors", "2".to_owned()),
                ("skills", "4".to_owned()),
                ("computers", "2 / 3".to_owned()),
            ]
        );
        // nothing to count
        assert!(area_values(None, false, Some(0), Some(0), Some(0), Some((0, 0))).is_empty());
    }

    #[test]
    fn the_contexts_ideas() {
        assert_eq!(missing_ideas("We build for families", &["Who for", "families"]), ["Who for"]);
        assert_eq!(missing_ideas("", &["A", "B"]), ["A", "B"]);
        assert_eq!(with_idea("", "Who for"), "Who for: ");
        assert_eq!(with_idea("  ", "Who for"), "Who for: ");
        assert_eq!(with_idea("We build", "Who for"), "We build\n\nWho for: ");
        // trailing whitespace goes
        assert_eq!(with_idea("We build  \n", "Who for"), "We build\n\nWho for: ");
    }

    #[test]
    fn leaving_the_name() {
        assert_eq!(name_on_leave(" Old ", Some("Old")), None);
        assert_eq!(name_on_leave(" New ", Some("Old")), Some(NameLeave::Save("New".to_owned())));
        // emptied: the saved one comes back
        assert_eq!(name_on_leave("  ", Some("Old")), Some(NameLeave::Reset("Old".to_owned())));
        assert_eq!(name_on_leave("", None), Some(NameLeave::Reset(String::new())));
        // a first name saves
        assert_eq!(name_on_leave("Work", None), Some(NameLeave::Save("Work".to_owned())));
    }

    #[test]
    fn the_words_of_a_key() {
        assert_eq!(section_name_key("general", true), "settings.section.generalPersonal");
        assert_eq!(section_name_key("general", false), "settings.section.general");
        assert_eq!(section_name_key("roles", true), "settings.section.roles");
        assert_eq!(section_text_key("roles", true), "settings.sectionText.rolesPersonal");
        assert_eq!(section_text_key("computers", true), "settings.sectionText.computers");
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["count"], 7);
        assert_eq!(state["groups"][0]["group"], "people");
        assert_eq!(state["access"]["general"], false);
        assert_eq!(state["access"]["members"], true);
        assert_eq!(state["row"]["icon"], "key");
        assert_eq!(state["row"]["short"], "mobile.devices.title");
        assert_eq!(state["personal"]["host"], "usage");
        assert_eq!(state["personal"]["main"], json!(["general", "usage"]));
        assert_eq!(state["values"].as_array().unwrap().len(), 5);
        assert_eq!(state["missing"], json!(["Who for"]));
        assert_eq!(state["name"], "settings.section.generalPersonal");
        assert_eq!(state["summary"][0]["key"], "sections");
    }
}
