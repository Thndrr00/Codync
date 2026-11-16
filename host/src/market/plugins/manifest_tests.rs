//! Manifest parsing and validation: ids, versions, paths and the files a plugin declares.

use super::*;

/// A folder of its own, removed when the test ends.
struct Folder(std::path::PathBuf);

impl Folder {
    fn new(files: &[(&str, &str)]) -> Self {
        let dir = std::env::temp_dir().join(format!("codync-plugin-{}", uuid::Uuid::new_v4()));
        for &(path, body) in files {
            let target = dir.join(path);
            std::fs::create_dir_all(target.parent().expect("a parent")).expect("temp folder");
            std::fs::write(target, body).expect("write");
        }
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

fn skill_manifest() -> String {
    serde_json::json!({
        "specVersion": "1.0",
        "name": "od-logo",
        "version": "1.2.0",
        "title": "Logo system",
        "description": "Draws a logo from a brief.",
        "od": {"kind": "skill", "mode": "prototype", "inputs": [{"id": "brief", "label": "Brief", "required": true}]},
        "compat": {"agentSkills": [{"path": "skill"}]},
    })
    .to_string()
}

#[test]
fn a_manifest_is_read_with_the_defaults_filled_in() {
    let manifest = parse(&skill_manifest()).expect("a valid manifest");
    assert_eq!(manifest.od.kind, Kind::Skill);
    assert_eq!(manifest.od.mode.as_deref(), Some("prototype"));
    assert_eq!(manifest.od.inputs[0].id, "brief");
    assert!(semantic_issues(&manifest).is_empty(), "{:?}", semantic_issues(&manifest));
    let public = public(&manifest);
    assert_eq!(public["title"], "Logo system");
    assert_eq!(public["kind"], "skill");
    assert_eq!(public["capabilities"][0], "prompt:inject", "prompt:inject is the default");
}

#[test]
fn a_bad_version_id_kind_or_spec_is_refused() {
    let mut value: Value = serde_json::from_str(&skill_manifest()).expect("json");
    for (field, bad, wanted) in [
        ("version", "1.0", "semantic version"),
        ("version", "one", "semantic version"),
        ("name", "../etc/passwd", "lowercase id"),
        ("name", "", "lowercase id"),
        ("name", "Logo System", "lowercase id"),
        ("specVersion", "one", "1.0"),
    ] {
        let mut broken = value.clone();
        broken[field] = bad.into();
        let manifest = parse(&broken.to_string()).expect("parses");
        let issues = semantic_issues(&manifest);
        assert!(issues.iter().any(|i| i.message.contains(wanted)), "{field}={bad}: {issues:?}");
    }
    value["od"]["kind"] = "widget".into();
    let error = parse(&value.to_string()).expect_err("an unknown kind");
    assert!(format!("{error:#}").contains("od.kind"), "{error:#}");
    value["od"]["kind"] = "skill".into();
    value["od"]["capabilities"] = serde_json::json!(["prompt:inject", "files:write"]);
    let manifest = parse(&value.to_string()).expect("parses");
    assert!(semantic_issues(&manifest).iter().any(|i| i.message.contains("files:write")), "unknown capability");
    value.as_object_mut().expect("object").remove("od");
    let error = parse(&value.to_string()).expect_err("no od block");
    assert!(format!("{error:#}").contains("od.kind is required"), "{error:#}");
}

#[test]
fn a_path_never_leaves_the_plugin_folder() {
    for bad in [
        "../etc/passwd",
        "skills/../../escape",
        "/etc/passwd",
        "C:/Windows/x",
        r"..\..\x",
        "skills//x",
        "skills/./x",
        ".git/config",
        "~/x",
    ] {
        assert!(check_path(bad).is_err(), "accepted {bad}");
    }
    for good in ["SKILL.md", "skill", "skills/brand/SKILL.md", "team.json"] {
        check_path(good).unwrap_or_else(|e| panic!("refused {good}: {e:#}"));
    }
    let mut value: Value = serde_json::from_str(&skill_manifest()).expect("json");
    value["compat"]["agentSkills"][0]["path"] = "../outside".into();
    let manifest = parse(&value.to_string()).expect("parses");
    let issues = semantic_issues(&manifest);
    assert!(issues.iter().any(|i| i.path.as_deref() == Some("compat.agentSkills[0].path")), "{issues:?}");
}

#[test]
fn every_declared_file_has_to_exist_inside_the_folder() {
    let folder = Folder::new(&[("skill/SKILL.md", "---\nname: Logo\ndescription: Draws logos.\n---\n\n# Logo\n")]);
    let mut value: Value = serde_json::from_str(&skill_manifest()).expect("json");
    value["od"]["instructions"] = "instructions.md".into();
    std::fs::write(folder.path().join(FILE), value.to_string()).expect("manifest");

    let inspection = inspect(folder.path());
    assert!(!inspection.ok());
    assert!(
        inspection.issues.iter().any(|i| i.path.as_deref() == Some("od.instructions") && i.message.contains("missing")),
        "{:?}",
        inspection.issues
    );
    let error = load(folder.path()).expect_err("a missing file");
    assert!(format!("{error:#}").contains("od.instructions"), "{error:#}");

    std::fs::write(folder.path().join("instructions.md"), "Make a logo.").expect("instructions");
    std::fs::write(folder.path().join(FILE), skill_manifest()).expect("manifest");
    let inspection = inspect(folder.path());
    assert!(inspection.ok(), "{:?}", inspection.issues);
    assert_eq!(load(folder.path()).expect("loads").name, "od-logo");
}

#[test]
fn each_kind_needs_its_payload() {
    let scenario = json_manifest("scenario");
    let manifest = parse(&scenario).expect("parses");
    assert!(semantic_issues(&manifest).iter().any(|i| i.path.as_deref() == Some("od.instructions")));

    let skill = json_manifest("skill");
    let manifest = parse(&skill).expect("parses");
    assert!(semantic_issues(&manifest).iter().any(|i| i.path.as_deref() == Some("compat.agentSkills")));

    let bundle = json_manifest("bundle");
    let manifest = parse(&bundle).expect("parses");
    assert!(semantic_issues(&manifest).iter().any(|i| i.path.as_deref() == Some("od.team")));

    let atom = json_manifest("atom");
    let manifest = parse(&atom).expect("parses");
    assert!(semantic_issues(&manifest).is_empty(), "an atom is prompt text only: {:?}", semantic_issues(&manifest));
}

#[test]
fn an_unknown_design_system_is_refused() {
    let mut value: Value = serde_json::from_str(&skill_manifest()).expect("json");
    value["od"]["designSystem"] = "acme".into();
    let manifest = parse(&value.to_string()).expect("parses");
    assert!(semantic_issues(&manifest).iter().any(|i| i.path.as_deref() == Some("od.designSystem")));
    value["od"]["designSystem"] = "neutral".into();
    let manifest = parse(&value.to_string()).expect("parses");
    assert!(semantic_issues(&manifest).is_empty());
}

/// The same manifest as each kind, with the payload each one needs left out.
fn json_manifest(kind: &str) -> String {
    serde_json::json!({
        "specVersion": "1.0",
        "name": "od-logo",
        "version": "1.0.0",
        "od": {"kind": kind},
    })
    .to_string()
}
