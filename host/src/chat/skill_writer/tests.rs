use super::*;
use crate::remote::identity::Identity;
use crate::store::Store;
use serde_json::json;

/// A started hub, so a saved skill can be turned on for a bot, in a folder of its own.
fn hub(dir: &std::path::Path, bots: &[Value]) -> Arc<Hub> {
    let store = Store::open(std::path::Path::new(":memory:")).expect("memory store");
    for bot in bots {
        let mut bot = bot.clone();
        bot["cwd"] = json!(dir.to_string_lossy());
        let cfg: BotConfig = serde_json::from_value(bot).expect("bot config");
        store.save_bot(&cfg).expect("save bot");
    }
    let hub =
        Hub::new(store, "skill-writer-test".into(), Identity::load_or_create(dir).expect("identity"), "test".into(), 0);
    hub.start().expect("start");
    hub
}

fn draft() -> Draft {
    Draft {
        name: "Release checklist".into(),
        description: "When shipping a release.".into(),
        instructions: "1. Run the tests.\n2. Tag.\n3. Push.".into(),
        bots: Vec::new(),
    }
}

#[tokio::test]
async fn a_draft_is_a_skill_only_after_the_card_says_save() {
    let dir = std::env::temp_dir().join(format!("codync-skill-writer-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    let hub = hub(&dir, &[json!({"id": "a", "name": "A", "backend": "claude", "skills": [market::SKILL_CREATOR]})]);
    let author = author(&hub, "a").expect("author");
    let draft = draft();
    let card = card(&author, &draft, &["a".into()], &["A".into()]);
    assert_eq!(card["status"], "pending");
    assert!(market::list_skills(&hub.store)["items"].as_array().unwrap().is_empty(), "showing the card saves nothing");

    assert_eq!(settle(&hub, "a", &draft, Some("discard")).await.unwrap(), json!({"saved": false}));
    assert!(market::list_skills(&hub.store)["items"].as_array().unwrap().is_empty(), "a discard saves nothing");

    let saved = settle(&hub, "a", &draft, Some("save")).await.unwrap();
    assert_eq!(saved["saved"], true);
    let id = saved["skill"]["id"].as_str().unwrap();
    assert_eq!(market::list_skills(&hub.store)["items"].as_array().unwrap().len(), 1);
    assert!(hub.store.bot("a").unwrap().unwrap().config.skills.iter().any(|skill| skill == id));

    market::remove_skill(&hub.store, id).expect("clean up");
    std::fs::remove_dir_all(&dir).expect("clean up");
}

#[tokio::test]
async fn the_card_names_the_skill_and_the_bot_that_drafted_it() {
    let dir = std::env::temp_dir().join(format!("codync-skill-card-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    let hub =
        hub(&dir, &[json!({"id": "a", "name": "Reviewer", "backend": "claude", "skills": [market::SKILL_CREATOR]})]);
    let author = author(&hub, "a").expect("author");
    let card = card(&author, &draft(), &["a".into()], &["Reviewer".into()]);
    assert_eq!(card["author"], "a");
    assert!(card["title"].as_str().unwrap().contains("Release checklist"), "{}", card["title"]);
    assert_eq!(card["options"][0]["name"], "Save");
    assert_eq!(card["options"][1]["name"], "Discard");
    assert!(card["detail"].as_str().unwrap().contains("For: Reviewer"));
    std::fs::remove_dir_all(&dir).expect("clean up");
}

#[tokio::test]
async fn a_skill_cannot_go_on_another_persons_bot() {
    let dir = std::env::temp_dir().join(format!("codync-skill-owner-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    let hub = hub(
        &dir,
        &[
            json!({"id": "a", "name": "A", "backend": "claude", "skills": [market::SKILL_CREATOR]}),
            json!({"id": "b", "name": "B", "backend": "claude", "person": "ana"}),
        ],
    );
    let author = author(&hub, "a").expect("author");
    let error = targets(&hub.store, &author, &["b".into()]).unwrap_err().to_string();
    assert!(error.contains("belongs to someone else"), "{error}");
    std::fs::remove_dir_all(&dir).expect("clean up");
}

#[tokio::test]
async fn a_bot_without_the_skill_creator_cannot_draft() {
    let dir = std::env::temp_dir().join(format!("codync-skill-gate-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    let hub = hub(&dir, &[json!({"id": "a", "name": "A", "backend": "claude"})]);
    let args = json!({"name": "N", "description": "D", "instructions": "I"});
    let error = call(&hub, "a", TOOL, &args).await.unwrap_err().to_string();
    assert!(error.contains("skill-creator"), "{error}");
    std::fs::remove_dir_all(&dir).expect("clean up");
}
