#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from coucou's `windows/src/views/integrations.ts`: data gating, status labels
//! and card rows. Pill definitions come from `bdots_pills`. Only `botInsights` calls this.

use serde_json::{Value, json};

/// Integration ids shown in the overview (the ones with cards).
pub const INTEGRATION_IDS: [&str; 10] = [
    "integration_resend",
    "integration_vercel",
    "integration_github",
    "integration_gitlab",
    "integration_gitea",
    "integration_stripe",
    "integration_notion",
    "integration_calcom",
    "integration_n8n",
    "integration_whatsapp",
];

/// Where a card's "open" action goes (OPEN_URLS).
pub const OPEN_URLS: [(&str, &str); 6] = [
    ("integration_resend", "https://resend.com/emails"),
    ("integration_vercel", "https://vercel.com/dashboard"),
    ("integration_github", "https://github.com"),
    ("integration_stripe", "https://dashboard.stripe.com/payments"),
    ("integration_notion", "https://notion.so"),
    ("integration_calcom", "https://app.cal.com/bookings"),
];

/// Data key each integration card needs.
pub const DATA_KEYS: [(&str, &str); 8] = [
    ("integration_resend", "emails"),
    ("integration_vercel", "deployments"),
    ("integration_github", "pulse"),
    ("integration_gitlab", "projects"),
    ("integration_gitea", "totalRepos"),
    ("integration_stripe", "loaded"),
    ("integration_notion", "pages"),
    ("integration_calcom", "loaded"),
];

/// Status colours used by the card.
pub const STATUS_COLORS: [&str; 3] = ["#22C55E", "#F4505E", "#6B7079"];

/// Integrations connected through hooks rather than a key.
pub const HOOK_CONNECT_IDS: [&str; 2] = ["integration_n8n", "integration_whatsapp"];

/// Whether an integration has data to show (hasIntegrationData).
pub fn has_integration_data(id: &str, info: &Value) -> bool {
    let error = info["error"].as_str().unwrap_or("");
    if !error.is_empty() {
        return false;
    }
    let data = &info["data"];
    match id {
        "integration_vercel" => array_len(data, "deployments") > 0,
        "integration_resend" => array_len(data, "emails") > 0,
        "integration_github" => data["totalRepos"].is_number() || data["pulse"].is_object(),
        "integration_gitlab" => data["projects"].is_array(),
        "integration_gitea" => data["totalRepos"].is_number(),
        "integration_stripe" | "integration_calcom" => info["loaded"].as_bool() == Some(true),
        "integration_notion" => array_len(data, "pages") > 0,
        _ => false,
    }
}

/// Number of entries in a data array (arr).
pub fn array_len(data: &Value, key: &str) -> usize {
    data[key].as_array().map_or(0, Vec::len)
}

/// Data key required by an integration.
pub fn data_key(id: &str) -> &'static str {
    DATA_KEYS.iter().find(|(candidate, _)| *candidate == id).map_or("", |(_, key)| key)
}

/// Error text from an integration's info, if any.
pub fn status_error(info: &Value) -> &str {
    info["error"].as_str().unwrap_or("")
}

/// Whether an integration is configured.
pub fn is_configured(info: &Value) -> bool {
    info["configured"].as_bool().unwrap_or(false)
}

/// Connection kind declared by the pill catalog.
pub fn connect_kind(id: &str) -> &'static str {
    if HOOK_CONNECT_IDS.contains(&id) {
        "hooks"
    } else if is_ai_integration(id) {
        "key"
    } else if has_open_url(id) {
        "server"
    } else {
        ""
    }
}

/// Category declared by the pill catalog.
pub fn category(id: &str) -> &'static str {
    crate::bdots_pills::pill_definition(id)["category"].as_str().unwrap_or("")
}

/// Whether an integration connects through hooks.
pub fn uses_hooks(id: &str) -> bool {
    connect_kind(id) == "hooks"
}

/// Whether an integration is an AI provider.
pub fn is_ai_integration(id: &str) -> bool {
    category(id) == "ai"
}

/// Status label and colour of an idle card (idleStatus).
pub fn idle_status(id: &str, info: &Value, chat_model: &str) -> Value {
    if crate::bdots_pills::is_coming_soon(id) {
        return json!({"label":"Coming soon","color":STATUS_COLORS[2],"ok":false});
    }
    let error = status_error(info);
    if !error.is_empty() {
        return json!({"label":error,"color":STATUS_COLORS[1],"ok":false});
    }
    let configured = is_configured(info);
    let (label, ok) = match connect_kind(id) {
        "hooks" => {
            if configured {
                ("Hooks installed", true)
            } else {
                ("Hooks not installed", false)
            }
        }
        "none" => ("Ready — no setup needed", true),
        "server" => {
            if configured {
                ("Connected", true)
            } else {
                ("Not connected", false)
            }
        }
        _ if is_ai_integration(id) => {
            if configured {
                if id == "ai_anthropic" {
                    return json!({"label":format!("Key configured — {chat_model}"),"color":STATUS_COLORS[0],"ok":true});
                }
                ("Key configured", true)
            } else {
                ("Key not configured", false)
            }
        }
        _ => {
            if configured {
                ("Connected — loading…", true)
            } else {
                ("Key not configured", false)
            }
        }
    };
    json!({"label":label,"color":STATUS_COLORS[usize::from(!ok)],"ok":ok})
}

/// One line describing a card's status.
pub fn status_line(id: &str, info: &Value, chat_model: &str) -> String {
    let status = idle_status(id, info, chat_model);
    format!("{id} · {}", status["label"].as_str().unwrap_or(""))
}

/// Where an integration's "open" action goes.
pub fn open_url(id: &str) -> &'static str {
    OPEN_URLS.iter().find(|(candidate, _)| *candidate == id).map_or("", |(_, url)| url)
}

/// Whether an integration has an "open" action.
pub fn has_open_url(id: &str) -> bool {
    !open_url(id).is_empty()
}

/// Kind of card a task should show (idle, detail or normal).
pub fn card_kind(task: &Value, detail_open: bool) -> &'static str {
    let id = task["id"].as_str().unwrap_or("");
    if !has_integration_data(id, &task["info"]) {
        return "idle";
    }
    if id == "integration_n8n" && n8n_has_activity(task) && detail_open { "detail" } else { "card" }
}

/// Whether an n8n task has a finished or failed activity.
pub fn n8n_has_activity(task: &Value) -> bool {
    let steps = task["steps"].as_array().map_or(0, Vec::len);
    let state = task["state"].as_str().unwrap_or("");
    steps > 0 && (state == "finished" || state == "error")
}

/// Dot element for a card header (dot).
pub fn card_dot(color: &str, size: u64) -> Value {
    json!({"color": color, "size": size})
}

/// Row element shared by list cards (listRow).
pub fn list_row(accent: &str, first: bool) -> Value {
    json!({"class": if first { "int-row first" } else { "int-row" }, "accent": format!("{accent}14")})
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(id: &str, info: &Value, chat_model: &str) -> Vec<(&'static str, String)> {
    let status = idle_status(id, info, chat_model);
    vec![
        ("integrations", count_label(INTEGRATION_IDS.len())),
        ("key", data_key(id).to_owned()),
        ("status", status["label"].as_str().unwrap_or("").to_owned()),
        ("open", if has_open_url(id) { "yes" } else { "no" }.to_owned()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn data_gating() {
        assert_eq!(INTEGRATION_IDS.len(), 10);
        assert_eq!(OPEN_URLS.len(), 6);
        assert_eq!(DATA_KEYS.len(), 8);
        assert_eq!(STATUS_COLORS.len(), 3);
        assert_eq!(data_key("integration_resend"), "emails");
        assert_eq!(data_key("other"), "");
        assert_eq!(array_len(&json!({"emails":[1,2]}), "emails"), 2);
        assert_eq!(array_len(&json!({}), "emails"), 0);
        let loaded = json!({"configured":true,"data":{"emails":[{}]}});
        assert!(has_integration_data("integration_resend", &loaded));
        assert!(!has_integration_data("integration_vercel", &loaded));
        assert!(!has_integration_data("integration_resend", &json!({"error":"boom","data":{"emails":[{}]}})));
        assert!(is_configured(&loaded));
        assert_eq!(status_error(&json!({"error":"bad"})), "bad");
    }

    #[test]
    fn statuses() {
        let ready = json!({"configured":true});
        let missing = json!({});
        assert_eq!(idle_status("integration_notion", &ready, "")["color"], STATUS_COLORS[0]);
        assert_eq!(idle_status("integration_notion", &missing, "")["label"], "Not connected");
        assert_eq!(idle_status("ai_anthropic", &ready, "Opus")["label"], "Key configured — Opus");
        assert_eq!(idle_status("ai_anthropic", &missing, "")["color"], STATUS_COLORS[1]);
        assert_eq!(idle_status("integration_vercel", &json!({"error":"bad"}), "")["color"], STATUS_COLORS[1]);
        assert!(status_line("integration_notion", &ready, "").contains("integration_notion"));
    }

    #[test]
    fn cards_and_presentation() {
        assert_eq!(connect_kind("integration_notion"), "server");
        assert!(is_ai_integration("ai_anthropic"));
        assert!(uses_hooks("integration_n8n"));
        assert_eq!(open_url("integration_github"), "https://github.com");
        assert!(has_open_url("integration_github"));
        assert!(!has_open_url("other"));
        let task = json!({"id":"integration_n8n","info":{"configured":true},"state":"finished","steps":[{}]});
        assert!(n8n_has_activity(&task));
        assert_eq!(card_kind(&task, true), "idle");
        assert_eq!(card_kind(&json!({"id":"other","info":{}}), true), "idle");
        assert_eq!(card_dot("#F5F6F8", 7)["size"], 7);
        assert_eq!(list_row("#F5F6F8", true)["class"], "int-row first");
        assert_eq!(count_label(1500), "1.5K");
        assert_eq!(summary("integration_notion", &json!({"configured":true}), "").len(), 4);
    }
}
