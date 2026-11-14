use super::*;

fn bot(extra: Value) -> BotConfig {
    let mut value = json!({"id": "b1", "name": "Writer", "backend": "claude", "cwd": "/tmp"});
    for (key, item) in extra.as_object().into_iter().flatten() {
        value[key] = item.clone();
    }
    serde_json::from_value(value).expect("a bot")
}

#[test]
fn the_catalog_has_unique_ids_and_a_brief_fits_a_profile() {
    let mut ids = std::collections::HashSet::new();
    for system in SYSTEMS {
        assert!(ids.insert(system.id), "duplicate id {}", system.id);
        assert!(!system.name.trim().is_empty());
        assert!(!system.description.trim().is_empty());
        assert!(system.brief.starts_with("Design system: "), "{} has no opening line", system.id);
        assert!(system.brief.len() <= MAX_BRIEF, "{} brief is too long", system.id);
        assert_eq!(get(system.id).map(|s| s.id), Some(system.id));
    }
    assert!(ids.contains("neutral"), "the default system ships");
}

#[test]
fn a_bot_without_a_system_is_told_nothing() {
    assert_eq!(bot_brief(&bot(json!({}))), None);
    assert!(validate(&bot(json!({}))).is_ok());
}

#[test]
fn a_known_system_reaches_the_profile() {
    let cfg = bot(json!({"designSystem": "terminal"}));
    let brief = bot_brief(&cfg).expect("a brief");
    assert!(brief.contains("Terminal (terminal)"));
    assert!(brief.contains("ui-monospace"));
    assert!(validate(&cfg).is_ok());
}

#[test]
fn an_unknown_or_empty_system_is_refused() {
    let unknown = validate(&bot(json!({"designSystem": "figma"}))).unwrap_err().to_string();
    assert!(unknown.contains("unknown design system figma"), "{unknown}");
    let empty = validate(&bot(json!({"designSystem": "  "}))).unwrap_err().to_string();
    assert!(empty.contains("design system must be"), "{empty}");
    assert_eq!(bot_brief(&bot(json!({"designSystem": "figma"}))), None, "an unknown id adds nothing");
}

#[test]
fn an_opendesign_project_is_named_in_the_profile() {
    let cfg = bot(json!({"designProject": "acme"}));
    let brief = bot_brief(&cfg).expect("a brief");
    assert!(brief.contains("OpenDesign project: acme"), "{brief}");
    assert!(validate_project(&cfg).is_ok());
    assert_eq!(bot_brief(&bot(json!({"designProject": "  "}))), None, "empty means none");
}

#[test]
fn a_project_id_the_host_could_not_have_picked_is_refused() {
    let control = validate_project(&bot(json!({"designProject": "a\nb"}))).unwrap_err().to_string();
    assert!(control.contains("control characters"), "{control}");
    assert!(validate_project(&bot(json!({"designProject": "x".repeat(128)}))).is_err());
}

#[test]
fn the_api_lists_every_system_with_its_swatch() {
    let value = call("designSystems", &json!({})).unwrap();
    let systems = value["systems"].as_array().expect("systems");
    assert_eq!(systems.len(), SYSTEMS.len());
    let neutral = systems.iter().find(|s| s["id"] == "neutral").expect("neutral");
    assert_eq!(neutral["swatch"]["accent"], "#000000");
    assert!(neutral.get("brief").is_none(), "the brief stays on the host");
}
