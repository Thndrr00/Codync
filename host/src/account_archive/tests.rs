use super::apply::merged;
use super::plan::{Here, Outcome, Plan, Status, Target, renamed_note};
use super::{Archive, FORMAT, Resolution, Section, VERSION};
use codync_mem::files as mf;
use serde_json::{Value, json};

fn file() -> Value {
    json!({
        "format": FORMAT, "version": VERSION, "exportedAt": 1,
        "bots": [
            {"ref": "bot-1", "bundle": {"format": "codync-bot-bundle", "version": 1, "bots": [{"name": "Reviewer"}]}},
            {"ref": "bot-2", "bundle": {"format": "codync-bot-bundle", "version": 1, "bots": [{"name": "Writer"}]}},
        ],
        "routines": [
            {"bot": "bot-1", "name": "Daily review", "instruction": "Review.", "triggers": [{"type": "webhook"}]},
            {"bot": "bot-2", "name": "Draft", "instruction": "Draft.", "triggers": [{"type": "webhook"}]},
        ],
        "memory": [
            {"bot": "bot-1", "name": "MEMORY.md", "content": "- likes tests\n"},
            {"bot": "bot-1", "name": "people.md", "content": "Ana\n"},
            {"bot": "bot-1", "name": "same.md", "content": "same\n"},
            {"bot": null, "name": "shared.md", "content": "shared\n"},
        ],
        "artifacts": [
            {"bot": "bot-1", "id": "a1", "title": "Deck", "collections": ["Launch"]},
            {"bot": "bot-1", "id": "gone", "title": "Elsewhere", "collections": []},
        ],
        "settings": {"tokenBudgets": [{"bot": "*", "limit": 1000}, {"bot": "bot-1", "limit": 500}]},
    })
}

/// A computer with a bot named like the file's first one, with a routine, notes, an artifact and a limit.
fn here() -> Here {
    let mut here = Here::default();
    here.bots.push(("r1".into(), "reviewer".into()));
    here.routines.insert("r1".into(), ["daily review".to_owned()].into());
    here.notes.insert((Some("r1".into()), "MEMORY.md".into()), mf::hash("- likes docs\n"));
    here.notes.insert((Some("r1".into()), "people.md".into()), mf::hash("Bo\n"));
    here.notes.insert((Some("r1".into()), "same.md".into()), mf::hash("same\n"));
    here.artifacts.insert(("r1".into(), "a1".into()));
    here.budgets.insert("*".into());
    here
}

fn status(plan: &Plan, section: Section, index: usize) -> (Status, Outcome) {
    let item = plan.items.iter().find(|i| i.section == section && i.index == index).expect("an item for it");
    (item.status, item.outcome.clone())
}

#[test]
fn a_file_that_is_not_an_account_file_or_too_new_is_refused() {
    assert!(Archive::parse(&json!({"format": "codync-bot-bundle", "version": 1})).is_err());
    let mut newer = file();
    newer["version"] = json!(VERSION + 1);
    assert!(Archive::parse(&newer).is_err());
    let mut twice = file();
    twice["bots"][1]["ref"] = "bot-1".into();
    assert!(Archive::parse(&twice).is_err());
    let mut huge = file();
    huge["memory"][0]["content"] = "x".repeat(super::MAX_NOTE_BYTES + 1).into();
    assert!(Archive::parse(&huge).is_err());
    assert_eq!(Archive::parse(&file()).unwrap().bots.len(), 2);
}

#[test]
fn skip_keeps_what_is_here_and_fills_in_the_rest() {
    let archive = Archive::parse(&file()).unwrap();
    let plan = Plan::new(&archive, &here(), &Section::ALL, Resolution::Skip);
    assert_eq!(plan.target("bot-1"), Target::Existing("r1".into()));
    assert_eq!(plan.target("bot-2"), Target::Create("Writer".into()));
    assert_eq!(status(&plan, Section::Bots, 0), (Status::Conflict, Outcome::Skip));
    assert_eq!(status(&plan, Section::Bots, 1), (Status::New, Outcome::Add));
    assert_eq!(status(&plan, Section::Routines, 0), (Status::Conflict, Outcome::Skip));
    assert_eq!(status(&plan, Section::Routines, 1), (Status::New, Outcome::Add));
    assert_eq!(status(&plan, Section::Memory, 0), (Status::Conflict, Outcome::Skip));
    assert_eq!(status(&plan, Section::Memory, 2), (Status::Same, Outcome::Skip));
    assert_eq!(status(&plan, Section::Memory, 3), (Status::New, Outcome::Add));
    assert_eq!(status(&plan, Section::Artifacts, 0), (Status::Same, Outcome::Add));
    assert_eq!(status(&plan, Section::Artifacts, 1), (Status::Unavailable, Outcome::Skip));
    assert_eq!(status(&plan, Section::Settings, 0), (Status::Conflict, Outcome::Skip));
    assert_eq!(status(&plan, Section::Settings, 1), (Status::New, Outcome::Add));
}

#[test]
fn keep_both_renames_bots_routines_and_notes_and_merges_memory() {
    let archive = Archive::parse(&file()).unwrap();
    let plan = Plan::new(&archive, &here(), &Section::ALL, Resolution::KeepBoth);
    assert_eq!(plan.target("bot-1"), Target::Create("Reviewer (imported)".into()));
    assert_eq!(status(&plan, Section::Bots, 0), (Status::Conflict, Outcome::AddAs("Reviewer (imported)".into())));
    // Its things go to the new bot, so nothing collides any more.
    assert_eq!(status(&plan, Section::Routines, 0), (Status::New, Outcome::Add));
    assert_eq!(status(&plan, Section::Memory, 0), (Status::New, Outcome::Add));
    assert_eq!(status(&plan, Section::Artifacts, 0), (Status::Unavailable, Outcome::Skip));
}

#[test]
fn keep_both_on_a_bot_that_stays_merges_and_renames() {
    let archive = Archive::parse(&file()).unwrap();
    // Bots aren't imported, so the file's Reviewer is the one here.
    let sections = [Section::Routines, Section::Memory];
    let plan = Plan::new(&archive, &here(), &sections, Resolution::KeepBoth);
    assert!(plan.items.iter().all(|item| item.section != Section::Bots));
    assert_eq!(
        status(&plan, Section::Routines, 0),
        (Status::Conflict, Outcome::AddAs("Daily review (imported)".into()))
    );
    assert_eq!(status(&plan, Section::Routines, 1).0, Status::Unavailable);
    assert_eq!(status(&plan, Section::Memory, 0), (Status::Conflict, Outcome::Merge));
    assert_eq!(status(&plan, Section::Memory, 1), (Status::Conflict, Outcome::AddAs("people-imported.md".into())));
}

#[test]
fn the_preview_counts_each_section() {
    let archive = Archive::parse(&file()).unwrap();
    let preview = Plan::new(&archive, &here(), &Section::ALL, Resolution::Skip).preview(&archive);
    let bots = &preview["sections"][0];
    assert_eq!(bots["section"], "bots");
    assert_eq!(bots["new"], 1);
    assert_eq!(bots["conflicts"], 1);
    assert_eq!(bots["imported"], 1);
    assert_eq!(preview["sections"].as_array().unwrap().len(), 5);
    assert!(preview["notice"].as_str().unwrap().contains("turned off"));
}

#[test]
fn two_bots_of_one_name_in_a_file_both_come_in() {
    let mut twins = file();
    twins["bots"][1]["bundle"]["bots"][0]["name"] = "Twin".into();
    twins["bots"][0]["bundle"]["bots"][0]["name"] = "Twin".into();
    let archive = Archive::parse(&twins).unwrap();
    let plan = Plan::new(&archive, &Here::default(), &[Section::Bots], Resolution::Skip);
    assert_eq!(plan.target("bot-1"), Target::Create("Twin".into()));
    assert_eq!(plan.target("bot-2"), Target::Create("Twin (imported)".into()));
}

#[test]
fn merging_memory_adds_only_the_missing_lines() {
    assert_eq!(merged("- a\n- b\n", "- b\n- c\n"), "- a\n- b\n- c\n");
    assert_eq!(merged("- a\n", "- a\n"), "- a\n");
    assert_eq!(merged("", "- a\n"), "- a\n");
}

#[test]
fn renamed_notes_stay_valid_names() {
    assert_eq!(renamed_note("people.md").as_deref(), Some("people-imported.md"));
    assert_eq!(renamed_note("health/allergies.md").as_deref(), Some("health/allergies-imported.md"));
    assert_eq!(renamed_note("not-a-note"), None);
}

#[tokio::test]
async fn importing_with_no_sections_named_applies_settings() {
    let dir = std::env::temp_dir().join(format!("codync-account-import-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let hub = crate::hub::Hub::new(
        crate::store::Store::open(&dir.join("test.db")).unwrap(),
        "test".into(),
        crate::remote::identity::Identity::load_or_create(&dir).unwrap(),
        "token".into(),
        0,
    );
    let archive = json!({
        "format": FORMAT, "version": VERSION,
        "settings": {"tokenBudgets": [{"bot": "*", "limit": 123}]},
    });
    let report = super::call(&hub, "importAccount", &json!({"archive": archive, "sections": []})).await.unwrap();
    let settings =
        report["sections"].as_array().unwrap().iter().find(|section| section["section"] == "settings").unwrap();
    assert_eq!(settings["imported"].as_u64(), Some(1));
    let status = hub.budget.status(crate::store::now_ms());
    assert!(
        status["budgets"]
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row["botId"] == "*" && row["limit"].as_u64() == Some(123))
    );
    drop(hub);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn naming_no_sections_means_all_of_them() {
    assert_eq!(super::sections(&json!({})).unwrap().len(), Section::ALL.len());
    assert_eq!(super::sections(&json!({"sections": []})).unwrap().len(), Section::ALL.len());
    let archive = Archive::parse(&file()).unwrap();
    let plan = Plan::new(&archive, &here(), &super::sections(&json!({"sections": []})).unwrap(), Resolution::Skip);
    assert!(plan.items.iter().any(|item| item.section == Section::Bots));
    assert_eq!(plan.preview(&archive)["sections"].as_array().unwrap().len(), Section::ALL.len());
}
