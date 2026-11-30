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
        files::remove_bot(&self.cfg.id);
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
    let cfg: BotConfig = serde_json::from_value(json!({"id": uuid::Uuid::new_v4().to_string(), "name": "Memory", "backend": "fixture", "command": "x", "cwd": dir, "sharedMemory": false})).unwrap();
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
    assert!(files::read(Some(&f.cfg.id), "home.md").unwrap().is_none());
    assert!(change(&f, "forget", args, true).is_err());
    let versions = f.hub.store.memory_read(|c| mf::versions(c, Some(&f.cfg.id), "home.md", 20)).unwrap();
    change(
        &f,
        "restore",
        json!({"file": "home.md", "shared": "false", "base": "", "version": versions[1].id.to_string()}),
        true,
    )
    .unwrap();
    assert!(files::read(Some(&f.cfg.id), "home.md").unwrap().unwrap().contains("Porto"));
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
    let target = files::read(Some(&f.cfg.id), "work.md").unwrap().unwrap();
    assert!(target.contains("Works remotely.") && target.contains("Lives in Porto."));
    assert!(files::read(Some(&f.cfg.id), "home.md").unwrap().is_none());
    for name in ["home.md", "work.md"] {
        assert_eq!(f.hub.store.memory_read(|c| mf::versions(c, Some(&f.cfg.id), name, 20)).unwrap().len(), 2);
    }
}
