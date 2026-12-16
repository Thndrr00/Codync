#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `lib/app-icons.ts` and `lib/app-pages.ts` (Apache 2.0): the app itself, as a
//! person sees it. The icons they pick (the shipped ones, and the ones made on a phone: a sky, one of the agents' colors
//! and a face or an accessory, facing or leaning in from the corner), their ids as the build names the files, and the
//! icons an id stands for. And the screens a card's "Open" opens: each page's address on the web and on the phone (or none
//! where the phone has no such screen), who may use it, and its title; an address with its agent or channel filled in,
//! or none when it needs one the card doesn't have.
//!
//! A leaning icon wears a face only: nothing it could wear fits. Only `botInsights` uses this.
//!
//! `bdots_agent_edit` names the agents' colors, eyes and accessories, reused here for a made icon's parts.

use serde_json::{Value, json};

/// The app icons a person can pick on their device, in the pickers' order.
pub const APP_ICONS: &[&str] = &["night", "moon", "sky", "peekNight", "peekSky"];

/// The icon the web and desktop apps ship with.
pub const DEFAULT_APP_ICON: &str = "night";

/// The icon the phone app ships with: the agent leaning in from the corner on the night sky.
pub const PHONE_APP_ICON: &str = "peekNight";

/// The skies a made icon starts from.
pub const MADE_ICON_SKIES: &[&str] = &["night", "sky"];

/// The expressions that hold as a still picture.
pub const MADE_ICON_EXPRESSIONS: &[&str] = &["wink", "heart", "star", "surprised", "angry"];

/// Facing, as the shipped icon, or leaning in from the corner.
pub const MADE_ICON_POSES: &[&str] = &["front", "peek"];

/// The made icon a new pick starts from: the phone's shipped icon's sky, color, face and pose.
pub const DEFAULT_MADE_ICON: MadeIcon = MadeIcon { sky: "night", color: "sky", look: "round", pose: "peek" };

/// A screen a card's "Open" opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Page {
    pub id: &'static str,
    /// Under `/org/{orgId}` on the web, its ids filled in.
    pub web: &'static str,
    /// The phone's route, or none where the phone has no such screen.
    pub phone: Option<&'static str>,
    /// Who may use it, when not everyone.
    pub may: Option<&'static str>,
    /// The card's title, the screen's own name.
    pub label: &'static str,
}

/// The screens the right hand's "Open" card opens, mirrored from the engine's own list.
pub const APP_PAGES: &[Page] = &[
    Page {
        id: "billing",
        web: "/settings/billing",
        phone: None,
        may: Some("manage_billing"),
        label: "settings.section.billing",
    },
    Page {
        id: "delete_workspace",
        web: "/settings/general?delete=1",
        phone: None,
        may: Some("manage_owners"),
        label: "deleteOrg.card.title",
    },
    Page {
        id: "delete_account",
        web: "/settings/account?account=delete",
        phone: Some("/account-delete"),
        may: None,
        label: "deleteAccount.menu",
    },
    Page {
        id: "account",
        web: "/settings/account",
        phone: Some("/me/account"),
        may: None,
        label: "settings.section.account",
    },
    Page {
        id: "ai_accounts",
        web: "/settings/usage",
        phone: Some("/ai-accounts"),
        may: None,
        label: "settings.section.usage",
    },
    Page {
        id: "workspace",
        web: "/settings/general",
        phone: Some("/settings/general"),
        may: Some("configure"),
        label: "settings.section.general",
    },
    Page {
        id: "members",
        web: "/settings/members",
        phone: Some("/me/members"),
        may: None,
        label: "settings.section.members",
    },
    Page {
        id: "roles",
        web: "/settings/roles",
        phone: Some("/settings/roles"),
        may: Some("manage_roles"),
        label: "settings.section.roles",
    },
    Page {
        id: "audit",
        web: "/settings/audit",
        phone: Some("/settings/audit"),
        may: Some("view_audit"),
        label: "settings.section.audit",
    },
    Page { id: "usage", web: "/settings/usage", phone: Some("/usage"), may: None, label: "settings.section.usage" },
    Page {
        id: "computers",
        web: "/settings/computers",
        phone: Some("/settings/computers"),
        may: None,
        label: "settings.section.computers",
    },
    Page {
        id: "task_manager",
        web: "/task-manager",
        phone: Some("/task-manager"),
        may: None,
        label: "taskManager.title",
    },
    Page {
        id: "connectors",
        web: "/settings/connectors",
        phone: Some("/connectors"),
        may: None,
        label: "settings.section.connectors",
    },
    Page {
        id: "skills",
        web: "/settings/skills",
        phone: Some("/settings/skills"),
        may: Some("manage_agents"),
        label: "settings.section.skills",
    },
    Page {
        id: "storage",
        web: "/settings/storage",
        phone: Some("/settings/storage"),
        may: Some("configure"),
        label: "settings.section.storage",
    },
    Page {
        id: "notifications",
        web: "/settings/notifications",
        phone: Some("/me/notifications"),
        may: None,
        label: "settings.section.notifications",
    },
    Page {
        id: "right_hand",
        web: "/settings/right_hand",
        phone: Some("/settings/right-hand"),
        may: None,
        label: "settings.section.right_hand",
    },
    Page {
        id: "import",
        web: "/settings/import",
        phone: Some("/settings/import"),
        may: Some("create_agents"),
        label: "settings.section.import",
    },
    Page { id: "approvals", web: "/approvals", phone: Some("/activity"), may: None, label: "shell.approvals" },
    Page { id: "proposals", web: "/proposals", phone: Some("/proposals"), may: None, label: "shell.proposals" },
    Page { id: "routines", web: "/routines", phone: Some("/routines"), may: None, label: "shell.routines" },
    Page { id: "drive", web: "/drive", phone: Some("/drive"), may: None, label: "shell.drive" },
    Page { id: "wiki", web: "/wiki", phone: Some("/wiki"), may: None, label: "shell.wiki" },
    Page { id: "issues", web: "/issues", phone: Some("/issues"), may: None, label: "shell.issues" },
    Page { id: "calendar", web: "/calendar", phone: None, may: None, label: "shell.calendar" },
    Page {
        id: "vault",
        web: "/settings/vault",
        phone: Some("/settings/vault"),
        may: None,
        label: "settings.section.vault",
    },
    Page {
        id: "ai_apps",
        web: "/settings/apps",
        phone: Some("/settings/apps"),
        may: None,
        label: "settings.section.apps",
    },
    Page {
        id: "approval_settings",
        web: "/settings/approvals",
        phone: Some("/me/approvals"),
        may: None,
        label: "settings.section.approvals",
    },
    Page {
        id: "media",
        web: "/settings/media",
        phone: Some("/settings/media"),
        may: Some("configure"),
        label: "settings.section.media",
    },
    Page { id: "voice", web: "/settings/voice", phone: None, may: Some("configure"), label: "settings.section.voice" },
    Page { id: "agent", web: "/agents/{agentId}", phone: Some("/agent/{agentId}"), may: None, label: "" },
    Page { id: "channel", web: "/c/{channelId}", phone: Some("/chat/{channelId}"), may: None, label: "" },
];

/// A made icon: a sky, one of the agents' colors, a face or an accessory, and a pose.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MadeIcon {
    pub sky: &'static str,
    pub color: &'static str,
    pub look: &'static str,
    pub pose: &'static str,
}

/// Whether an id is one of the shipped icons.
pub fn is_app_icon(id: &str) -> bool {
    APP_ICONS.contains(&id)
}

/// The icon's name in the pickers.
pub fn app_icon_name_key(id: &str) -> String {
    format!("appIcon.names.{id}")
}

/// The faces a made icon may wear: the agents' eyes, then the expressions that hold as a still picture.
pub fn made_icon_faces() -> Vec<&'static str> {
    let mut faces: Vec<&'static str> = crate::bdots_agent_edit::AGENT_EYES.to_vec();
    faces.extend(MADE_ICON_EXPRESSIONS.iter().copied());
    faces
}

/// The accessories a made icon may wear, without "none".
pub fn made_icon_accessories() -> Vec<&'static str> {
    crate::bdots_agent_edit::AGENT_ACCESSORIES.iter().copied().filter(|accessory| *accessory != "none").collect()
}

/// What a made icon may look like: a face or an accessory.
pub fn made_icon_looks() -> Vec<&'static str> {
    let mut looks = made_icon_faces();
    looks.extend(made_icon_accessories());
    looks
}

/// Whether a look is a face.
pub fn is_made_icon_face(look: &str) -> bool {
    made_icon_faces().contains(&look)
}

/// Whether a look is one of the expressions.
pub fn is_made_icon_expression(look: &str) -> bool {
    MADE_ICON_EXPRESSIONS.contains(&look)
}

/// Its id, as the build names its files: `made-night-rose-heart`, and `made-night-rose-heart-peek` leaning.
pub fn made_icon_id(icon: &MadeIcon) -> String {
    let peek = if icon.pose == "peek" { "-peek" } else { "" };
    format!("made-{}-{}-{}{peek}", icon.sky, icon.color, icon.look)
}

/// The made icon an id stands for; none for anything else.
pub fn made_icon_of(id: &str) -> Option<MadeIcon> {
    let parts: Vec<&str> = id.split('-').collect();
    if parts.len() < 4 || parts.len() > 5 {
        return None;
    }
    let (made, sky, color, look) = (parts[0], parts[1], parts[2], parts[3]);
    let pose = match parts.get(4) {
        None => "front",
        Some(extra) if *extra == "peek" => "peek",
        Some(_) => return None,
    };
    if made != "made"
        || !MADE_ICON_SKIES.contains(&sky)
        || !crate::bdots_agent_edit::AGENT_COLORS.contains(&color)
        || !made_icon_looks().contains(&look)
    {
        return None;
    }
    if pose == "peek" && !is_made_icon_face(look) {
        return None;
    }
    Some(MadeIcon { sky, color, look, pose })
}

/// Every made icon, in the lists' order: the facing ones, then the leaning ones.
pub fn made_icons() -> Vec<MadeIcon> {
    let faces = made_icon_faces();
    let looks = made_icon_looks();
    let mut out = Vec::new();
    for &pose in MADE_ICON_POSES {
        for &sky in MADE_ICON_SKIES {
            for &color in crate::bdots_agent_edit::AGENT_COLORS {
                let choices = if pose == "peek" { &faces } else { &looks };
                for &look in choices {
                    out.push(MadeIcon { sky, color, look, pose });
                }
            }
        }
    }
    out
}

/// Whether an id is a screen a card may open.
pub fn is_app_page(id: &str) -> bool {
    APP_PAGES.iter().any(|page| page.id == id)
}

/// The page an id names.
pub fn app_page(id: &str) -> Option<&'static Page> {
    APP_PAGES.iter().find(|page| page.id == id)
}

/// A page's address with its agent or channel filled in; none when it needs one the card doesn't have.
pub fn app_page_path(path: Option<&str>, agent_id: Option<&str>, channel_id: Option<&str>) -> Option<String> {
    let path = path?;
    if path.contains("{agentId}") && agent_id.is_none() {
        return None;
    }
    if path.contains("{channelId}") && channel_id.is_none() {
        return None;
    }
    Some(path.replace("{agentId}", agent_id.unwrap_or("")).replace("{channelId}", channel_id.unwrap_or("")))
}

fn icon_json(icon: &MadeIcon) -> Value {
    json!({ "sky": icon.sky, "color": icon.color, "look": icon.look, "pose": icon.pose })
}

fn page_json(page: &Page) -> Value {
    json!({ "id": page.id, "web": page.web, "phone": page.phone, "may": page.may, "label": page.label })
}

/// The state the card reads.
pub fn view() -> Value {
    let faces = made_icon_faces();
    let accessories = made_icon_accessories();
    let looks = made_icon_looks();
    let icons = made_icons();
    let made = MadeIcon { sky: "night", color: "rose", look: "heart", pose: "peek" };
    let id = made_icon_id(&made);
    let parsed = made_icon_of(&id);
    json!({
        "headline": format!("{} icons · {} pages", icons.len(), APP_PAGES.len()),
        "tone": "accent",
        "icon": "app.badge",
        "icons": APP_ICONS,
        "defaultIcon": DEFAULT_APP_ICON,
        "phoneIcon": PHONE_APP_ICON,
        "made": {
            "skies": MADE_ICON_SKIES,
            "expressions": MADE_ICON_EXPRESSIONS,
            "poses": MADE_ICON_POSES,
            "faces": faces,
            "accessories": accessories,
            "looks": looks,
            "default": icon_json(&DEFAULT_MADE_ICON),
            "count": icons.len(),
            "first": icons.first().map(icon_json),
            "last": icons.last().map(icon_json),
        },
        "madeId": id,
        "parsed": parsed.as_ref().map(icon_json),
        "leaningAccessory": made_icon_of("made-night-rose-hat-peek").map(|icon| icon_json(&icon)),
        "facingAccessory": made_icon_of("made-night-rose-star").is_some(),
        "bad": {
            "prefix": made_icon_of("other-night-rose-star").map(|icon| icon_json(&icon)),
            "sky": made_icon_of("made-noon-rose-star").map(|icon| icon_json(&icon)),
            "look": made_icon_of("made-night-rose-nope").map(|icon| icon_json(&icon)),
            "extra": made_icon_of("made-night-rose-star-peek-more").map(|icon| icon_json(&icon)),
        },
        "names": { "night": app_icon_name_key("night"), "phone": app_icon_name_key(PHONE_APP_ICON) },
        "pages": APP_PAGES.iter().map(page_json).collect::<Vec<_>>(),
        "page": app_page("billing").map(page_json),
        "missing": app_page("nope").map(page_json),
        "app": { "yes": is_app_page("billing"), "no": is_app_page("nope") },
        "paths": {
            "agent": app_page_path(Some("/agents/{agentId}"), Some("a1"), None),
            "channel": app_page_path(Some("/chat/{channelId}"), None, Some("c1")),
            "missingAgent": app_page_path(Some("/agents/{agentId}"), None, None),
            "plain": app_page_path(Some("/drive"), None, None),
            "none": app_page_path(None, Some("a1"), Some("c1")),
        },
        "line": format!("{} · {}", icons.len(), APP_PAGES.len()),
        "summary": [
            { "key": "icons", "value": APP_ICONS.len().to_string() },
            { "key": "made", "value": icons.len().to_string() },
            { "key": "pages", "value": APP_PAGES.len().to_string() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_icons() {
        assert_eq!(APP_ICONS.len(), 5);
        assert_eq!(DEFAULT_APP_ICON, "night");
        assert_eq!(PHONE_APP_ICON, "peekNight");
        assert!(is_app_icon("moon"));
        assert!(!is_app_icon("dark"));
        assert_eq!(app_icon_name_key("moon"), "appIcon.names.moon");
        // a made icon's parts
        let faces = made_icon_faces();
        assert_eq!(faces.len(), 10);
        assert_eq!(faces[0], "round");
        assert_eq!(faces[9], "angry");
        let accessories = made_icon_accessories();
        assert_eq!(accessories.len(), 11);
        assert!(!accessories.contains(&"none"));
        assert_eq!(made_icon_looks().len(), 21);
        assert!(is_made_icon_face("round"));
        assert!(is_made_icon_face("wink"));
        assert!(!is_made_icon_face("hat"));
        assert!(is_made_icon_expression("heart"));
        assert!(!is_made_icon_expression("round"));
        // its id and back
        let made = MadeIcon { sky: "night", color: "rose", look: "heart", pose: "peek" };
        assert_eq!(made_icon_id(&made), "made-night-rose-heart-peek");
        assert_eq!(made_icon_of("made-night-rose-heart-peek"), Some(made));
        let facing = MadeIcon { pose: "front", ..made };
        assert_eq!(made_icon_id(&facing), "made-night-rose-heart");
        assert_eq!(made_icon_of("made-night-rose-heart"), Some(facing));
        assert_eq!(made_icon_of(&made_icon_id(&DEFAULT_MADE_ICON)), Some(DEFAULT_MADE_ICON));
        // a leaning icon wears a face only
        assert_eq!(made_icon_of("made-night-rose-star-peek"), Some(MadeIcon { look: "star", ..made }));
        assert_eq!(made_icon_of("made-night-rose-hat-peek"), None);
        assert_eq!(made_icon_of("made-night-rose-hat").map(|icon| icon.look), Some("hat"));
        // anything else
        assert_eq!(made_icon_of("other-night-rose-star"), None);
        assert_eq!(made_icon_of("made-noon-rose-star"), None);
        assert_eq!(made_icon_of("made-night-nope-star"), None);
        assert_eq!(made_icon_of("made-night-rose-uuid-here"), None);
        assert_eq!(made_icon_of("made-night-rose-star-peek-more"), None);
        assert_eq!(made_icon_of(""), None);
        // every made icon: the facing ones, then the leaning ones
        let all = made_icons();
        assert_eq!(all.len(), 2 * 8 * 21 + 2 * 8 * 10);
        assert_eq!(all.len(), 496);
        assert_eq!(all.first(), Some(&MadeIcon { sky: "night", color: "sky", look: "round", pose: "front" }));
        assert_eq!(all.last(), Some(&MadeIcon { sky: "sky", color: "graphite", look: "angry", pose: "peek" }));
        assert!(all.iter().any(|icon| icon.sky == "sky" && icon.pose == "front" && icon.look == "scarf"));
    }

    #[test]
    fn the_pages() {
        assert_eq!(APP_PAGES.len(), 32);
        assert!(is_app_page("billing"));
        assert!(!is_app_page("nope"));
        let billing = app_page("billing").unwrap_or(&APP_PAGES[0]);
        assert_eq!(billing.web, "/settings/billing");
        assert_eq!(billing.phone, None);
        assert_eq!(billing.may, Some("manage_billing"));
        assert_eq!(app_page("account").and_then(|page| page.phone), Some("/me/account"));
        assert_eq!(app_page("drive").map(|page| page.label), Some("shell.drive"));
        // a page's address with its ids
        assert_eq!(app_page_path(Some("/agents/{agentId}"), Some("a1"), None).as_deref(), Some("/agents/a1"));
        assert_eq!(app_page_path(Some("/chat/{channelId}"), None, Some("c1")).as_deref(), Some("/chat/c1"));
        assert_eq!(app_page_path(Some("/agents/{agentId}"), None, None), None);
        assert_eq!(app_page_path(Some("/chat/{channelId}"), Some("a1"), None), None);
        assert_eq!(app_page_path(Some("/drive"), None, None).as_deref(), Some("/drive"));
        assert_eq!(app_page_path(None, Some("a1"), Some("c1")), None);
        assert_eq!(
            app_page_path(Some("/a/{agentId}/c/{channelId}"), Some("a1"), Some("c1")).as_deref(),
            Some("/a/a1/c/c1")
        );
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["icons"].as_array().unwrap().len(), 5);
        assert_eq!(state["defaultIcon"], "night");
        assert_eq!(state["phoneIcon"], "peekNight");
        assert_eq!(state["made"]["count"], 496);
        assert_eq!(state["made"]["faces"].as_array().unwrap().len(), 10);
        assert_eq!(state["made"]["accessories"].as_array().unwrap().len(), 11);
        assert_eq!(state["made"]["default"]["look"], "round");
        assert_eq!(state["madeId"], "made-night-rose-heart-peek");
        assert_eq!(state["parsed"]["color"], "rose");
        assert_eq!(state["leaningAccessory"], null);
        assert_eq!(state["facingAccessory"], true);
        assert_eq!(state["bad"]["prefix"], null);
        assert_eq!(state["names"]["phone"], "appIcon.names.peekNight");
        assert_eq!(state["pages"].as_array().unwrap().len(), 32);
        assert_eq!(state["page"]["id"], "billing");
        assert_eq!(state["missing"], null);
        assert_eq!(state["app"]["yes"], true);
        assert_eq!(state["paths"]["agent"], "/agents/a1");
        assert_eq!(state["paths"]["missingAgent"], null);
        assert_eq!(state["summary"][2]["key"], "pages");
    }
}
