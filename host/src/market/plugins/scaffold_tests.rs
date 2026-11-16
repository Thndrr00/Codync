//! Scaffolding writes a plugin the same parser accepts, and every problem a folder can have shows up
//! in `pluginValidate`'s issues instead of an install failing later.

use super::*;

struct Folder(PathBuf);

impl Folder {
    fn new() -> Self {
        let dir = std::env::temp_dir().join(format!("codync-scaffold-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).expect("temp folder");
        Self(dir)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn a_scaffolded_plugin_validates_as_written() {
    let folder = Folder::new();
    let dir = folder.path().join("plugins").join("od-logo");
    let written = scaffold(&dir, "od-logo", "Logo system").expect("scaffold");
    assert_eq!(written["ok"], true);
    for file in ["open-design.json", "README.md", "skill/SKILL.md"] {
        assert!(dir.join(file).is_file(), "{file} was written");
    }
    let readback = validate(&dir).expect("validate");
    assert_eq!(readback["ok"], true, "{:?}", readback["issues"]);
    assert_eq!(readback["issues"].as_array().expect("issues").len(), 0);
    assert_eq!(readback["manifest"]["name"], "od-logo");
    assert_eq!(readback["manifest"]["kind"], "skill");
    assert_eq!(readback["manifest"]["version"], "0.1.0");
}

#[test]
fn a_broken_plugin_answers_every_issue_instead_of_one() {
    let folder = Folder::new();
    let dir = folder.path().join("plugin");
    scaffold(&dir, "od-logo", "Logo system").expect("scaffold");
    std::fs::remove_file(dir.join("skill").join("SKILL.md")).expect("remove the skill");
    let report = validate(&dir).expect("a folder");
    assert_eq!(report["ok"], false);
    let issues = report["issues"].as_array().expect("issues");
    assert!(issues.iter().any(|issue| issue["path"] == "compat.agentSkills[0].path"), "{issues:?}");

    let mut value: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(dir.join(manifest::FILE)).expect("manifest")).expect("json");
    value["version"] = "latest".into();
    value["name"] = "../escape".into();
    std::fs::write(dir.join(manifest::FILE), value.to_string()).expect("write");
    let report = validate(&dir).expect("a folder");
    let issues = report["issues"].as_array().expect("issues");
    assert!(issues.len() >= 2, "both the version and the name are reported: {issues:?}");
    assert!(issues.iter().any(|issue| issue["path"] == "version"), "{issues:?}");
    assert!(issues.iter().any(|issue| issue["path"] == "name"), "{issues:?}");
}

#[test]
fn the_folder_is_never_overwritten() {
    let folder = Folder::new();
    let dir = folder.path().join("taken");
    std::fs::write(&dir, "not a folder").expect("a file");
    assert!(scaffold(&dir, "od-logo", "Logo").is_err(), "a file is in the way");
    std::fs::remove_file(&dir).expect("remove");
    std::fs::create_dir_all(&dir).expect("folder");
    std::fs::write(dir.join("mine.md"), "mine").expect("file");
    let error = scaffold(&dir, "od-logo", "Logo").expect_err("a folder with work in it");
    assert!(format!("{error:#}").contains("already"), "{error:#}");
    for (id, title) in [("../../x", "Logo"), ("od-logo", " ")] {
        assert!(scaffold(&folder.path().join("new"), id, title).is_err(), "{id} / {title}");
    }
}

#[test]
fn a_path_resolves_only_under_a_bot_workspace_or_the_plugins_folder() {
    let folder = Folder::new();
    let workspace = folder.path().join("workspace");
    let plugins = folder.path().join("plugins");
    std::fs::create_dir_all(workspace.join("plugins/od-logo")).expect("workspace plugin");
    std::fs::create_dir_all(plugins.join("od-logo")).expect("plugins folder");
    let outside = folder.path().join("outside");
    std::fs::create_dir_all(&outside).expect("outside");
    let bases = [workspace.clone(), plugins.clone()];

    let found = resolve(&bases, "plugins/od-logo").expect("in the workspace");
    assert_eq!(found, workspace.join("plugins/od-logo").canonicalize().expect("canonical"));
    assert_eq!(
        resolve(&bases, "od-logo").expect("in the plugins folder"),
        plugins.join("od-logo").canonicalize().expect("canonical")
    );
    for bad in ["../outside", "/etc", "C:/Windows", "plugins/../../outside", ""] {
        assert!(resolve(&bases, bad).is_err(), "accepted {bad}");
    }
    assert!(resolve(&bases, "nowhere").is_err(), "a path that exists in neither place");
}
