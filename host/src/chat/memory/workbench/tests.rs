use super::*;
use crate::chat::memory::files;
use crate::remote::identity::Identity;
use crate::store::Store;
use codync_mem::files as mf;

struct Fixture {
    hub: Arc<Hub>,
    cfg: BotConfig,
    dir: std::path::PathBuf,
}
impl Drop for Fixture {
    fn drop(&mut self) {
        files::remove_bot(self.cfg.id.as_str());
        crate::chat::memory::knowledge::remove_bot(self.cfg.id.as_str());
        // Only this test's UUID directory, with no user data.
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn fixture() -> Fixture {
    let dir = std::env::temp_dir().join(format!("codync-workbench-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let hub = Hub::new(
        Store::open(&dir.join("test.db")).unwrap(),
        "test".into(),
        Identity::load_or_create(&dir).unwrap(),
        "t".into(),
        0,
    );
    let cfg: BotConfig = serde_json::from_value(json!({"id": uuid::Uuid::new_v4().to_string(), "name": "Memory", "backend": "fixture", "command": "x", "cwd": dir.display().to_string(), "sharedMemory": false})).unwrap();
    hub.store.save_bot(&cfg).unwrap();
    Fixture { hub, cfg, dir }
}

fn change(f: &Fixture, action: &str, args: Value, confirmed: bool) -> Result<Value> {
    dispatch(
        &f.hub,
        "memoryWorkbenchAction",
        &json!({"botId": f.cfg.id, "action": action, "args": args, "confirmed": confirmed}),
    )
}

fn note(f: &Fixture, name: &str, body: &str) -> String {
    let content = format!("---\ndescription: A lasting preference\n---\n{body}");
    change(f, "save", json!({"file": name, "shared": "false", "base": "", "content": content}), false).unwrap();
    mf::hash(&content)
}

#[test]
fn graph_follows_only_valid_local_links() {
    assert_eq!(
        graph::linked_names(
            "health/allergies.md",
            "[home](../home.md) [x](../../escape.md) [web](https://x/note.md) [self](./allergies.md#food)"
        ),
        ["home.md", "health/allergies.md"]
    );
}

#[test]
fn edits_refuse_stale_hashes_and_forgetting_requires_confirmation() {
    let f = fixture();
    let hash = note(&f, "home.md", "Lives in Porto.");
    let args = json!({"file": "home.md", "shared": "false", "base": hash});
    assert!(change(&f, "forget", args.clone(), false).is_err());
    change(&f, "forget", args.clone(), true).unwrap();
    assert!(files::read(Some(f.cfg.id.as_str()), "home.md").unwrap().is_none());
    assert!(change(&f, "forget", args, true).is_err());
    let versions = f.hub.store.memory_read(|c| mf::versions(c, Some(f.cfg.id.as_str()), "home.md", 20)).unwrap();
    change(
        &f,
        "restore",
        json!({"file": "home.md", "shared": "false", "base": "", "version": versions[1].id.to_string()}),
        true,
    )
    .unwrap();
    assert!(files::read(Some(f.cfg.id.as_str()), "home.md").unwrap().unwrap().contains("Porto"));
}

#[test]
fn merging_keeps_both_histories_and_refuses_changed_destinations() {
    let f = fixture();
    let from = note(&f, "home.md", "Lives in Porto.");
    let to = note(&f, "work.md", "Works remotely.");
    let args = json!({"file": "home.md", "shared": "false", "base": from, "target": format!("work.md|{to}")});
    assert!(change(&f, "merge", args.clone(), false).is_err());
    let mut stale = args.clone();
    stale["target"] = "work.md|stale".into();
    assert!(change(&f, "merge", stale, true).is_err());
    change(&f, "merge", args, true).unwrap();
    let target = files::read(Some(f.cfg.id.as_str()), "work.md").unwrap().unwrap();
    assert!(target.contains("Works remotely.") && target.contains("Lives in Porto."));
    assert!(files::read(Some(f.cfg.id.as_str()), "home.md").unwrap().is_none());
    for name in ["home.md", "work.md"] {
        assert_eq!(f.hub.store.memory_read(|c| mf::versions(c, Some(f.cfg.id.as_str()), name, 20)).unwrap().len(), 2);
    }
}

fn section<'a>(view: &'a Value, id: &str) -> &'a Value {
    view["sections"].as_array().and_then(|s| s.iter().find(|s| s["id"] == id)).expect("section")
}

fn node<'a>(view: &'a Value, section_id: &str, id: &str) -> &'a Value {
    section(view, section_id)["items"].as_array().and_then(|i| i.iter().find(|i| i["id"] == id)).expect("item")
}

#[test]
fn provenance_shows_replaced_lines_and_keeps_the_reason_of_a_correction() {
    let f = fixture();
    let hash = note(&f, "home.md", "Lives in Porto.");
    let corrected = "---\ndescription: A lasting preference\n---\nLives in Lisbon.";
    let args =
        json!({"file": "home.md", "shared": "false", "base": hash, "content": corrected, "reason": "moved in May"});
    let view = change(&f, "beliefCorrect", args, false).unwrap();
    let text = node(&view, "provenance", "bot:home.md")["text"].as_str().unwrap().to_owned();
    assert!(text.contains("replaced \"Lives in Porto.\""), "{text}");
    assert!(text.contains("moved in May"), "{text}");
    assert!(text.contains("by you, in Codync"), "{text}");
    assert!(text.contains("Your decisions:"), "{text}");
    let stale = json!({"file": "home.md", "shared": "false", "base": hash});
    assert!(change(&f, "beliefConfirm", stale, false).is_err());
}

#[test]
fn forgetting_a_belief_needs_confirmation_and_confirming_stamps_it() {
    let f = fixture();
    let hash = note(&f, "home.md", "Lives in Porto.");
    let args = json!({"file": "home.md", "shared": "false", "base": hash});
    let view = change(&f, "beliefConfirm", args, false).unwrap();
    assert!(node(&view, "provenance", "bot:home.md")["detail"].as_str().unwrap().contains("high confidence"));
    let content = files::read(Some(f.cfg.id.as_str()), "home.md").unwrap().unwrap();
    let args = json!({"file": "home.md", "shared": "false", "base": mf::hash(&content)});
    assert!(change(&f, "beliefForget", args.clone(), false).is_err());
    let view = change(&f, "beliefForget", args, true).unwrap();
    assert!(files::read(Some(f.cfg.id.as_str()), "home.md").unwrap().is_none());
    let forgotten = node(&view, "provenance", "bot:home.md");
    assert!(forgotten["detail"].as_str().unwrap().contains("forgotten"), "{forgotten}");
    assert!(forgotten["text"].as_str().unwrap().contains("Your decisions:"), "{forgotten}");
    assert!(forgotten["actions"].as_array().unwrap().is_empty(), "a forgotten belief is brought back from the graph");
}

#[test]
fn contradictions_list_only_lines_a_later_version_dropped() {
    let version = |id: i64, content: Option<&str>| mf::Version {
        id,
        bot: None,
        name: "home.md".into(),
        content: content.map(str::to_owned),
        author: mf::Author::Bot,
        author_bot: None,
        cause: mf::Cause::Edit,
        at: 0,
        rev: id,
    };
    let newest_first = [version(3, Some("- Lisbon\n- Cat")), version(2, None), version(1, Some("- Porto\n- Cat"))];
    assert!(provenance::contradictions(&newest_first).is_empty(), "a deletion between them isn't a correction");
    let list = provenance::contradictions(&[version(2, Some("- Lisbon\n- Cat")), version(1, Some("- Porto\n- Cat"))]);
    assert_eq!(list.len(), 1);
    assert!(list[0].contains("\"Porto\""), "{list:?}");
}

#[test]
fn instructions_keep_the_memory_separator_when_memory_is_empty() {
    use crate::chat::instruction_blocks as blocks;
    let f = fixture();
    let text = blocks::render(&f.hub.store, &f.cfg);
    let opening = crate::chat::memory::opening(&f.hub.store, &f.cfg);
    assert!(text.ends_with(&format!("\n\n{opening}")), "the prompt stays byte-identical for an empty MEMORY.md");
}

#[test]
fn context_leaves_out_optional_blocks_and_pins_notes_in_full() {
    use crate::chat::instruction_blocks as blocks;
    let f = fixture();
    note(&f, "home.md", "Lives in Porto.");
    let before = blocks::render(&f.hub.store, &f.cfg);
    assert!(before.ends_with(&crate::chat::memory::opening(&f.hub.store, &f.cfg)), "no choices: the opening ends it");
    assert!(before.contains("Notes: one topic each"));
    let rev = f.hub.store.memory_rev();
    change(&f, "contextSource", json!({"source": "notesIndex", "omit": "true"}), false).unwrap();
    assert!(f.hub.store.memory_rev() > rev, "the apps reload the changed choices");
    assert!(!blocks::render(&f.hub.store, &f.cfg).contains("Notes: one topic each"));
    assert!(change(&f, "contextSource", json!({"source": "memory", "omit": "true"}), false).is_err());
    let view = change(&f, "contextPin", json!({"note": "false|home.md", "pin": "true"}), false).unwrap();
    assert!(blocks::render(&f.hub.store, &f.cfg).contains("Pinned note"));
    let summary = node(&view, "context", "summary")["text"].as_str().unwrap().to_owned();
    assert!(summary.contains("(left out)") && summary.contains("Pinned note: home.md"), "{summary}");
    assert!(change(&f, "contextPin", json!({"note": "false|gone.md", "pin": "true"}), false).is_err());
    change(&f, "contextPin", json!({"file": "home.md", "shared": "false", "pin": "false"}), false).unwrap();
    change(&f, "contextSource", json!({"source": "notesIndex", "omit": "false"}), false).unwrap();
    assert_eq!(blocks::render(&f.hub.store, &f.cfg), before);
}

#[test]
fn bar_fills_by_share() {
    assert_eq!(context_view::bar(0, 10), "░".repeat(20));
    assert_eq!(context_view::bar(10, 10), "█".repeat(20));
    assert_eq!(context_view::bar(1, 0), "░".repeat(20));
}

#[test]
fn benchmark_scores_the_fixed_conversation_and_keeps_history() {
    assert_eq!(bench::terms("Who is on call for Lumen?"), vec!["call".to_owned(), "lumen".to_owned()]);
    let lines = bench::run(bench::Strategy::Lines, 0).unwrap();
    let both = bench::run(bench::Strategy::Combined, 0).unwrap();
    assert!(both.recall >= lines.recall);
    assert!((0.0..=1.0).contains(&both.precision) && both.recall > 0.0);
    let f = fixture();
    let view = change(&f, "benchRun", json!({"strategy": "all"}), false).unwrap();
    let compare = node(&view, "bench", "compare")["text"].as_str().unwrap().to_owned();
    for label in ["Line search", "Note descriptions", "Both"] {
        assert!(compare.contains(label), "{compare}");
    }
    assert!(change(&f, "benchRun", json!({"strategy": "guess"}), false).is_err());
    let own = f.hub.store.memory_read(|c| mf::layer(c, Some(f.cfg.id.as_str()))).unwrap();
    assert!(own.is_empty(), "the bot's own memory is untouched");
}

#[test]
fn knowledge_packs_index_text_cite_lines_and_refresh_on_change() {
    use crate::chat::memory::knowledge::{self, Refresh};
    assert_eq!(Refresh::parse("onChange"), Some(Refresh::OnChange));
    assert_eq!(Refresh::parse("daily"), Some(Refresh::Daily));
    assert_eq!(Refresh::parse("guess"), None);
    let f = fixture();
    let docs = f.dir.join("handbook");
    std::fs::create_dir_all(docs.join("node_modules")).unwrap();
    std::fs::write(docs.join("vacation.md"), "# Vacation\nTwenty five days a year.\n").unwrap();
    std::fs::write(docs.join("logo.png"), [0u8, 1, 2]).unwrap();
    let path = docs.display().to_string();
    assert!(change(&f, "packAdd", json!({"name": "HR", "path": "handbook", "refresh": "manual"}), false).is_err());
    let view = change(&f, "packAdd", json!({"name": "HR", "path": path, "refresh": "onChange"}), false).unwrap();
    let packs = knowledge::packs(&f.hub.store, f.cfg.id.as_str()).unwrap();
    assert_eq!((packs.len(), packs[0].files), (1, 1));
    let item = node(&view, "packs", &format!("pack:{}", packs[0].id));
    assert!(item["text"].as_str().unwrap().contains("logo.png: .png isn't text"));
    let hits = knowledge::search(&f.hub.store, &f.cfg, "twenty days", None).unwrap();
    assert_eq!(hits[0]["citation"], "[HR/vacation.md:2]");
    // A different size changes the signature even within one modification-time tick.
    std::fs::write(docs.join("vacation.md"), "# Vacation\nThirty days a year, plus one.\n").unwrap();
    let hits = knowledge::search(&f.hub.store, &f.cfg, "thirty", None).unwrap();
    assert_eq!(hits.len(), 1, "refreshed before the search");
    let read = knowledge::read(&f.hub.store, &f.cfg, "HR", "vacation.md", 1, 5).unwrap();
    assert_eq!(read["lines"][0]["citation"], "[HR/vacation.md:1]");
    assert!(crate::chat::instruction_blocks::render(&f.hub.store, &f.cfg).contains("Knowledge packs: read-only"));
    let id = packs[0].id.clone();
    assert!(change(&f, "packRemove", json!({"pack": id}), false).is_err());
    change(&f, "packRemove", json!({"pack": id}), true).unwrap();
    assert!(
        std::fs::read_to_string(docs.join("vacation.md")).unwrap().contains("Thirty days a year, plus one."),
        "sources stay untouched"
    );
    assert!(knowledge::packs(&f.hub.store, f.cfg.id.as_str()).unwrap().is_empty());
    knowledge::remove_bot(f.cfg.id.as_str());
}
