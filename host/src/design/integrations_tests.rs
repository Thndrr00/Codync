use super::*;
use crate::store::Store;
use serde_json::json;

/// A store whose credential vault is already unlocked, so keys round-trip without a keyring.
fn store() -> Store {
    Store::open(std::path::Path::new(":memory:")).expect("in-memory store")
}

#[test]
fn the_masked_status_says_which_sources_have_a_key() {
    let store = store();
    assert_eq!(
        keys::status(&store).unwrap(),
        json!({"github": false, "linear": false, "notion": false, "figma": false})
    );

    keys::set(&store, &json!({"name": "linear", "key": "lin_api_1234567890"})).unwrap();
    let status = keys::status(&store).unwrap();
    assert_eq!(status["linear"], true);
    assert_eq!(status["notion"], false);
    assert!(!status.to_string().contains("lin_api_1234567890"), "a key never leaves the vault");
    assert!(store.kv_read("linear.key").unwrap().unwrap().starts_with("vault:v1:"));

    // GitHub's token is its own connection, not a fourth integration slot.
    crate::market::vault::write(
        &store,
        "github.connection",
        r#"{"token":"ghp_1234567890abcdefghijklmnopqrstuvw","login":"octocat"}"#,
    )
    .unwrap();
    assert_eq!(keys::status(&store).unwrap()["github"], true);
    assert!(store.kv_read("github.key").unwrap().is_none());

    // An empty key clears the one that was saved.
    keys::set(&store, &json!({"name": "linear", "key": ""})).unwrap();
    assert_eq!(keys::status(&store).unwrap()["linear"], false);
}

#[test]
fn a_missing_key_says_where_to_add_it_in_one_sentence() {
    let store = store();
    for (name, label) in [("linear", "Linear"), ("notion", "Notion"), ("figma", "Figma")] {
        let message = keys::required(&store, name).unwrap_err().to_string();
        assert!(message.starts_with(&format!("Add a {label} API key")), "{message}");
        assert!(message.contains("Settings → Integrations"), "{message}");
        assert!(message.ends_with('.'), "{message}");
        assert_eq!(message.matches('.').count(), 1, "one sentence: {message}");
    }
}

#[test]
fn a_github_token_is_not_saved_as_an_integration_key() {
    let store = store();
    let message = keys::set(&store, &json!({"name": "github", "key": "ghp_123"})).unwrap_err().to_string();
    assert!(message.contains("setGitHubToken"), "{message}");
    let message = keys::set(&store, &json!({"name": "slack", "key": "x"})).unwrap_err().to_string();
    assert!(message.contains("linear, notion, figma"), "{message}");
    assert!(keys::status(&store).unwrap()["github"] == false);
}

#[test]
fn a_brief_carries_its_fields_link_and_prompt() {
    let body = "The settings page needs a clearer empty state.\n\n\
                ## Acceptance criteria\n- Works at 320 px\n- Says what to do next\n\n## Notes\nignored";
    let brief = Brief::new("Clarify settings".into(), body.into(), "https://github.com/codync/host/issues/7".into());
    let answer = brief.answer("github");
    assert_eq!(answer["source"], "github");
    assert_eq!(answer["title"], "Clarify settings");
    assert_eq!(answer["acceptance"], json!(["Works at 320 px", "Says what to do next"]));
    assert_eq!(answer["truncated"], false);
    let prompt = answer["prompt"].as_str().unwrap();
    assert!(prompt.starts_with("Design brief for github: Clarify settings\n"));
    assert!(prompt.contains("https://github.com/codync/host/issues/7"));
    assert!(prompt.contains("- Works at 320 px"));
    assert!(prompt.contains("## Notes"), "the body stays whole");
}

#[test]
fn acceptance_reads_the_lines_under_its_heading_only() {
    let body = "Intro\n\n### Definition of Done\n1. Loads under a second\n2. Has a fallback\n\nNext section\n- not a criterion";
    let items = acceptance(body);
    assert_eq!(items.len(), 2, "{items:?}");
    assert_eq!(items[0], "Loads under a second");
    assert_eq!(items[1], "Has a fallback");
    assert!(acceptance("no heading here\n- nope").is_empty());
}

#[test]
fn a_body_past_the_cap_is_cut_and_flagged() {
    let answer =
        Brief::new("Huge".into(), "é".repeat(MAX_BODY), "https://linear.app/x/issue/ENG-1".into()).answer("linear");
    assert_eq!(answer["truncated"], true);
    let shown = answer["body"].as_str().unwrap();
    assert!(shown.len() <= MAX_BODY);
    assert!(shown.chars().all(|character| character == 'é'));
}

#[test]
fn a_refusal_body_names_its_message_once() {
    assert_eq!(said_message(br#"{"message":"Bad credentials."}"#), " Bad credentials");
    assert_eq!(said_message(br#"{"errors":[{"message":"Not found"}]}"#), " Not found");
    assert_eq!(said_message(b"not json"), "");
}
