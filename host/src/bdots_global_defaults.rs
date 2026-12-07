#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's
//! `apps/desktop/src/main/core/services/globalDefaults.ts` (Apache 2.0): what a bot takes from the
//! settings and what is its own. A bot's fields always hold the values in effect; these say which of
//! them the settings own (`follows`), what the settings' values are for one bot, and which a change by
//! hand turns into the bot's own.
//!
//! `bdots_settings_search` finds a setting and `bdots_model_prefs` picks an effort; neither decides
//! who owns a value. Only `botInsights` uses this.

use serde_json::{Value, json};

/// The keys a bot may follow the settings on.
pub const FOLLOWS: [&str; 2] = ["model", "mode"];

/// The fields the model key covers: setting any of them by hand is a pick of the bot's own.
pub const MODEL_FIELDS: [&str; 5] = ["providerId", "modelId", "effort", "fast", "modelOptions"];

/// The fields the mode key covers.
pub const MODE_FIELDS: [&str; 1] = ["modeId"];

/// Whether a key is one a bot follows on (a key from a newer version is not).
pub fn is_follow(key: &str) -> bool {
    FOLLOWS.contains(&key)
}

/// The fields a key covers.
pub fn fields_of(key: &str) -> &'static [&'static str] {
    if key == "model" {
        &MODEL_FIELDS
    } else if key == "mode" {
        &MODE_FIELDS
    } else {
        &[]
    }
}

/// The value a field carries in a bot or in the settings, as text (a missing one reads empty).
pub fn field_text(row: &Value, field: &str) -> String {
    match row[field].as_str() {
        Some(text) => text.to_owned(),
        None => row[field].as_bool().map_or_else(
            || if row[field].is_null() { String::new() } else { row[field].to_string() },
            |flag| flag.to_string(),
        ),
    }
}

/// Whether a bot's model is the settings' own: the same agent, model, effort and fast mode, and no
/// model options of its own.
pub fn same_model(bot: &Value, settings: &Value) -> bool {
    field_text(bot, "providerId") == field_text(settings, "defaultProviderId")
        && field_text(bot, "modelId") == field_text(settings, "defaultModelId")
        && field_text(bot, "effort") == field_text(settings, "defaultEffort")
        && field_text(bot, "fast") == field_text(settings, "defaultFast")
        && bot["modelOptions"].as_array().is_none_or(|options| options.is_empty())
}

/// Whether a bot's permissions are the settings' level.
pub fn same_mode(bot: &Value, settings: &Value) -> bool {
    field_text(bot, "modeId") == field_text(settings, "defaultModeId")
}

/// What a bot saved without `follows` takes from the settings: each value that is the settings' already.
/// The values stay as they are, so the bot works exactly as before.
pub fn follows_of(bot: &Value, settings: &Value) -> Vec<&'static str> {
    let mut out: Vec<&'static str> = Vec::new();
    if same_model(bot, settings) {
        out.push("model");
    }
    if same_mode(bot, settings) {
        out.push("mode");
    }
    out
}

/// The settings' values of `keys` for one bot: its model, and its permissions on the agent it ends up on.
pub fn global_patch(keys: &[&str], settings: &Value, provider: &str) -> Value {
    let model = keys.contains(&"model");
    let agent = if model { field_text(settings, "defaultProviderId") } else { provider.to_owned() };
    let mut out = serde_json::Map::new();
    if model {
        for (field, from) in [
            ("providerId", "defaultProviderId"),
            ("modelId", "defaultModelId"),
            ("effort", "defaultEffort"),
            ("fast", "defaultFast"),
        ] {
            out.insert(field.to_owned(), settings[from].clone());
        }
        out.insert("modelOptions".to_owned(), json!([]));
    }
    if keys.contains(&"mode") {
        // the mode the agent offers, when the settings' one isn't offered there
        let wanted = field_text(settings, "defaultModeId");
        let offered = offered_mode(&agent, &wanted);
        out.insert("modeId".to_owned(), Value::String(offered));
    }
    Value::Object(out)
}

/// The modes an agent offers; one it doesn't is not offered at all.
pub const MODES: [&str; 3] = ["ask", "allow", "plan"];

/// The mode a bot runs at when the one it wants isn't offered.
pub const FALLBACK_MODE: &str = "ask";

/// The mode an agent offers, from the settings' choice: the same one when it is offered, else the fallback.
pub fn offered_mode(agent: &str, wanted: &str) -> String {
    let _ = agent;
    if MODES.contains(&wanted) { wanted.to_owned() } else { FALLBACK_MODE.to_owned() }
}

/// What the bot follows after a change by hand: a key asked again is followed again; a followed one whose
/// fields the patch sets to something other than the settings' becomes the bot's own. Unknown keys (from a
/// newer version) are kept as they came.
pub fn own_after(previous: &[String], asked: &[String], patch: &Value, next: &Value, settings: &Value) -> Vec<String> {
    let asked: Vec<String> = if asked.is_empty() { previous.to_vec() } else { asked.to_vec() };
    asked
        .into_iter()
        .filter(|key| {
            if !is_follow(key) || !previous.iter().any(|seen| seen == key) {
                return true;
            }
            if !fields_of(key).iter().any(|field| !patch[*field].is_null()) {
                return true;
            }
            if key == "model" { same_model(next, settings) } else { same_mode(next, settings) }
        })
        .collect()
}

/// The keys `follows` takes back from the bot's own: their values become the settings'.
pub fn reset_keys(previous: &[String], follows: &[String]) -> Vec<&'static str> {
    FOLLOWS
        .iter()
        .copied()
        .filter(|key| follows.iter().any(|seen| seen == key) && !previous.iter().any(|seen| seen == key))
        .collect()
}

/// The line a row shows: whether the bot follows the settings on its model and its mode.
pub fn follows_line(follows: &[String]) -> String {
    if follows.is_empty() {
        return "Its own model and mode".to_owned();
    }
    let mut parts: Vec<&str> = Vec::new();
    for key in FOLLOWS {
        if follows.iter().any(|seen| seen == key) {
            parts.push(key);
        }
    }
    format!("Follows the settings: {}", parts.join(" and "))
}

/// How a follow key reads for a person.
pub fn follow_label(key: &str) -> &'static str {
    match key {
        "model" => "Model",
        "mode" => "Permissions",
        _ => "Other",
    }
}

/// The keys a bot follows after a settings change: the ones it already followed, still followed.
pub fn kept_follows(previous: &[String], changed: &[&str]) -> Vec<String> {
    previous.iter().filter(|key| !changed.iter().any(|field| fields_of(key).contains(field))).cloned().collect()
}

/// The fields of a patch that would turn a followed key into the bot's own (the ones the patch sets).
pub fn own_fields(previous: &[String], patch: &Value) -> Vec<String> {
    previous
        .iter()
        .flat_map(|key| fields_of(key).iter())
        .filter(|field| !patch[**field].is_null())
        .map(|field| (*field).to_owned())
        .collect()
}

/// How many of a bot's fields the settings own.
pub fn followed_fields(follows: &[String]) -> usize {
    follows.iter().map(|key| fields_of(key).len()).sum()
}

/// The bot a settings change would leave: each followed field takes the settings' value.
pub fn applied(bot: &Value, settings: &Value, follows: &[String]) -> Value {
    let mut out = bot.clone();
    let patch = global_patch(
        &follows.iter().map(String::as_str).collect::<Vec<_>>(),
        settings,
        bot["providerId"].as_str().unwrap_or(""),
    );
    if let Some(entries) = patch.as_object() {
        for (field, value) in entries {
            out[field] = value.clone();
        }
    }
    out
}

/// Summary rows for the card.
pub fn summary(follows: usize, fields: usize, settings: usize) -> Vec<(&'static str, String)> {
    vec![
        ("follows", crate::bdots_desk::compact_count(follows as u64)),
        ("fields", crate::bdots_desk::compact_count(fields as u64)),
        ("keys", crate::bdots_desk::compact_count(FOLLOWS.len() as u64)),
        ("settings", crate::bdots_desk::compact_count(settings as u64)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings() -> Value {
        json!({
            "defaultProviderId": "claude-code",
            "defaultModelId": "opus",
            "defaultEffort": "high",
            "defaultFast": false,
            "defaultModeId": "ask",
        })
    }

    fn bot() -> Value {
        json!({
            "providerId": "claude-code",
            "modelId": "opus",
            "effort": "high",
            "fast": false,
            "modelOptions": [],
            "modeId": "ask",
        })
    }

    #[test]
    fn constants() {
        assert_eq!(FOLLOWS, ["model", "mode"]);
        assert_eq!(MODEL_FIELDS.len(), 5);
        assert_eq!(MODE_FIELDS.len(), 1);
        assert!(is_follow("model"));
        assert!(is_follow("mode"));
        assert!(!is_follow("other"));
        assert_eq!(fields_of("model"), MODEL_FIELDS);
        assert_eq!(fields_of("mode"), MODE_FIELDS);
        assert!(fields_of("other").is_empty());
    }

    #[test]
    fn same_values() {
        assert!(same_model(&bot(), &settings()));
        assert!(same_mode(&bot(), &settings()));
        let mut other = bot();
        other["modelId"] = json!("sonnet");
        assert!(!same_model(&other, &settings()));
        let mut with_options = bot();
        with_options["modelOptions"] = json!(["vision"]);
        assert!(!same_model(&with_options, &settings()));
        let mut fast = bot();
        fast["fast"] = json!(true);
        assert!(!same_model(&fast, &settings()));
        let mut mode = bot();
        mode["modeId"] = json!("allow");
        assert!(!same_mode(&mode, &settings()));
        // a missing value reads empty on both sides
        assert!(same_model(&json!({}), &json!({})));
    }

    #[test]
    fn what_a_bot_follows() {
        assert_eq!(follows_of(&bot(), &settings()), ["model", "mode"]);
        let mut own = bot();
        own["modelId"] = json!("sonnet");
        assert_eq!(follows_of(&own, &settings()), ["mode"]);
        let mut neither = bot();
        neither["modelId"] = json!("sonnet");
        neither["modeId"] = json!("allow");
        assert!(follows_of(&neither, &settings()).is_empty());
    }

    #[test]
    fn the_settings_patch() {
        let patch = global_patch(&["model"], &settings(), "codex");
        assert_eq!(patch["providerId"], "claude-code");
        assert_eq!(patch["modelId"], "opus");
        assert_eq!(patch["effort"], "high");
        assert_eq!(patch["modelOptions"].as_array().unwrap().len(), 0);
        // the mode is checked on the agent the bot ends up on: the model's one when the model is patched
        let modes = global_patch(&["mode"], &settings(), "codex");
        assert_eq!(modes["modeId"], "ask");
        assert!(modes.get("providerId").is_none());
        let both = global_patch(&["model", "mode"], &settings(), "codex");
        assert_eq!(both["modeId"], "ask");
        let none = global_patch(&[], &settings(), "codex");
        assert!(none.as_object().unwrap().is_empty());
        assert_eq!(offered_mode("codex", "allow"), "allow");
    }

    #[test]
    fn a_change_by_hand() {
        let previous = vec!["model".to_owned(), "mode".to_owned()];
        let settings = settings();
        // nothing asked: what was followed stays followed
        let unchanged = own_after(&previous, &[], &json!({}), &bot(), &settings);
        assert_eq!(unchanged, previous);
        // asking again takes a key back
        let asked = vec!["model".to_owned()];
        assert_eq!(own_after(&previous, &asked, &json!({}), &bot(), &settings), ["model"]);
        // setting a model field to the settings' value keeps it followed
        let same = own_after(&previous, &[], &json!({"modelId": "opus"}), &bot(), &settings);
        assert_eq!(same, previous);
        // setting it to another value makes it the bot's own
        let mut own = bot();
        own["modelId"] = json!("sonnet");
        let own = own_after(&previous, &[], &json!({"modelId": "sonnet"}), &own, &settings);
        assert_eq!(own, ["mode"]);
        // an unknown key from a newer version is kept as it came
        let kept = own_after(&["future".to_owned()], &[], &json!({}), &bot(), &settings);
        assert_eq!(kept, ["future"]);
        // a key never followed but asked now is followed
        let fresh = own_after(&[], &["model".to_owned()], &json!({}), &bot(), &settings);
        assert_eq!(fresh, ["model"]);
    }

    #[test]
    fn resetting() {
        let previous = vec!["model".to_owned()];
        assert_eq!(reset_keys(&previous, &["mode".to_owned()]), ["mode"]);
        assert_eq!(reset_keys(&previous, &["model".to_owned()]), Vec::<&str>::new());
        assert_eq!(reset_keys(&[], &["model".to_owned(), "other".to_owned()]), ["model"]);
        assert!(reset_keys(&[], &[]).is_empty());
    }

    #[test]
    fn words() {
        assert_eq!(follows_line(&[]), "Its own model and mode");
        assert_eq!(follows_line(&["model".to_owned()]), "Follows the settings: model");
        assert_eq!(follows_line(&["mode".to_owned(), "model".to_owned()]), "Follows the settings: model and mode");
        assert_eq!(follow_label("model"), "Model");
        assert_eq!(follow_label("mode"), "Permissions");
        assert_eq!(follow_label("x"), "Other");
        assert_eq!(summary(1, 5, 6).len(), 4);
    }

    #[test]
    fn keeping_and_applying() {
        let follows = vec!["model".to_owned(), "mode".to_owned()];
        // a settings change on a model field drops the model follow
        assert_eq!(kept_follows(&follows, &["modelId"]), ["mode"]);
        assert_eq!(kept_follows(&follows, &["modeId"]), ["model"]);
        assert!(kept_follows(&follows, &["other"]).len() == 2);
        assert_eq!(own_fields(&follows, &json!({"modelId": "x", "modeId": null})), ["modelId"]);
        assert_eq!(followed_fields(&follows), 6);
        assert_eq!(followed_fields(&["mode".to_owned()]), 1);
        // applying the settings' values leaves a bot that follows them
        let follows = vec!["model".to_owned()];
        let applied = applied(&bot(), &settings(), &follows);
        assert!(same_model(&applied, &settings()));
        assert_eq!(applied["modeId"], "ask");
        // nothing follows: the bot stays as it was
        let mut own = bot();
        own["modelId"] = json!("sonnet");
        let kept = applied(&own, &settings(), &[]);
        assert_eq!(kept["modelId"], "sonnet");
        assert_eq!(own_fields(&[], &json!({"modelId": "x"})).len(), 0);
    }

    #[test]
    fn modes() {
        assert_eq!(offered_mode("codex", "allow"), "allow");
        assert_eq!(offered_mode("codex", "weird"), FALLBACK_MODE);
        assert_eq!(MODES.len(), 3);
        assert!(MODES.contains(&FALLBACK_MODE));
    }

    #[test]
    fn offered_modes_are_kept() {
        // a mode the settings name that is offered is kept as it is
        assert_eq!(global_patch(&["mode"], &settings(), "codex")["modeId"], "ask");
        let odd = json!({"defaultModeId": "weird"});
        assert_eq!(global_patch(&["mode"], &odd, "codex")["modeId"], FALLBACK_MODE);
    }
}
