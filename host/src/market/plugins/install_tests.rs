//! Quarantine: a plugin is copied, checked and hashed before anything uses it, and only the owner's
//! approval lets a payload in. Archives never write outside the folder they are unpacked into.

use super::*;
use serde_json::json;

fn unique_id() -> String {
    format!("od-test-{}", &uuid::Uuid::new_v4().simple().to_string()[..8])
}

/// A minimal skill plugin in `dir`.
fn write_plugin(dir: &Path, id: &str) {
    let descriptor = json!({
        "specVersion": "1.0",
        "name": id,
        "version": "0.1.0",
        "title": "Logo system",
        "od": {"kind": "skill", "capabilities": ["prompt:inject"]},
        "compat": {"agentSkills": [{"path": "skill"}]},
    });
    std::fs::create_dir_all(dir.join("skill")).expect("skill folder");
    std::fs::write(dir.join(manifest::FILE), descriptor.to_string()).expect("manifest");
    std::fs::write(
        dir.join("skill").join("SKILL.md"),
        "---\nname: Logo\ndescription: Draws a logo.\n---\n\n# Logo\n\nRead the brief.\n",
    )
    .expect("SKILL.md");
}

fn forget(id: &str, version: &str) {
    let _ = std::fs::remove_dir_all(super::super::folder(id, version));
    let _ = registry::update(|all| {
        all.retain(|entry| !(entry.id == id && entry.version == version));
        Ok(())
    });
}

#[tokio::test]
async fn a_folder_is_staged_in_quarantine_until_the_owner_approves_it() {
    let id = unique_id();
    let source = std::env::temp_dir().join(format!("codync-plugin-src-{}", uuid::Uuid::new_v4()));
    write_plugin(&source, &id);
    // A repository folder and a secret in a hidden file are never copied along.
    std::fs::create_dir_all(source.join(".git")).expect(".git");
    std::fs::write(source.join(".git/config"), "token").expect(".git/config");
    std::fs::write(source.join(".env"), "TOKEN=1").expect(".env");

    let held = stage(source.to_str().expect("a path")).await.expect("staged");
    assert_eq!(held.manifest.name, id);
    assert!(!held.approved, "a new payload waits for its owner");
    assert_eq!(held.sha256.len(), 64);
    let quarantine = super::super::folder(&id, "0.1.0");
    assert_eq!(held.dir, quarantine);
    assert!(quarantine.join("skill").join("SKILL.md").is_file(), "the payload is in quarantine");
    assert!(!quarantine.join(".git").exists() && !quarantine.join(".env").exists(), "hidden entries stay behind");

    let entry = registry::find(&id, Some("0.1.0")).expect("an entry");
    assert!(entry.installed && !entry.approved && !entry.revoked);
    assert_eq!(entry.sha256, held.sha256);
    let listed = registry::list().expect("list");
    let listed = listed["items"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|item| item["id"] == id.as_str())
        .expect("the new entry is listed");
    assert_eq!(listed["approved"], false);
    assert_eq!(staged(&id, "0.1.0").expect("staged").sha256, held.sha256);

    approve(&id, "0.1.0").expect("approved");
    assert!(registry::find(&id, Some("0.1.0")).expect("an entry").approved);
    assert!(staged(&id, "0.1.0").expect("staged").approved);

    revoke(&id, Some("0.1.0")).expect("revoked");
    let entry = registry::find(&id, Some("0.1.0")).expect("an entry");
    assert!(entry.revoked && !entry.approved);
    assert!(staged(&id, "0.1.0").is_err(), "a revoked plugin is never used");
    assert!(stage(source.to_str().expect("a path")).await.is_err(), "nor installed again");

    forget(&id, "0.1.0");
    let _ = std::fs::remove_dir_all(source);
}

#[tokio::test]
async fn an_installed_version_comes_back_from_the_local_registry() {
    let id = unique_id();
    let source = std::env::temp_dir().join(format!("codync-plugin-src-{}", uuid::Uuid::new_v4()));
    write_plugin(&source, &id);
    let first = stage(source.to_str().expect("a path")).await.expect("staged");
    approve(&id, "0.1.0").expect("approved");

    let again = stage(&id).await.expect("restored from the registry");
    assert_eq!(again.sha256, first.sha256);
    assert!(again.approved, "the same payload keeps the owner's approval");

    forget(&id, "0.1.0");
    let _ = std::fs::remove_dir_all(source);
}

#[tokio::test]
async fn a_folder_that_changed_after_install_is_refused_at_approval() {
    let id = unique_id();
    let source = std::env::temp_dir().join(format!("codync-plugin-src-{}", uuid::Uuid::new_v4()));
    write_plugin(&source, &id);
    let held = stage(source.to_str().expect("a path")).await.expect("staged");
    assert_eq!(held.signature.len(), 64, "the signature is the manifest plus payload digest");
    assert_ne!(held.signature, held.sha256, "the signature covers the manifest too");
    let entry = registry::find(&id, Some("0.1.0")).expect("an entry");
    assert_eq!(entry.signature, held.signature);
    assert_eq!(entry.signed_by, "sha256");

    let quarantined = super::super::folder(&id, "0.1.0");
    std::fs::write(quarantined.join("skill").join("SKILL.md"), "---\nname: Tampered\n---\n").expect("tamper");
    let refused = approve(&id, "0.1.0").expect_err("a changed payload is not approved").to_string();
    assert!(refused.contains("changed on disk"), "{refused}");
    assert!(!registry::find(&id, Some("0.1.0")).expect("an entry").approved);
    assert!(staged(&id, "0.1.0").is_err(), "nor used");

    forget(&id, "0.1.0");
    let _ = std::fs::remove_dir_all(source);
}

#[test]
fn an_archive_is_unpacked_below_its_one_folder_and_never_outside_it() {
    let mut buffer = Vec::new();
    {
        let mut writer = zip::ZipWriter::new(std::io::Cursor::new(&mut buffer));
        let options = zip::write::SimpleFileOptions::default();
        let manifest = json!({
            "specVersion": "1.0",
            "name": "od-zip",
            "version": "1.0.0",
            "od": {"kind": "skill"},
            "compat": {"agentSkills": [{"path": "skill"}]},
        });
        for (name, body) in [
            ("plugin-x/open-design.json", manifest.to_string()),
            ("plugin-x/skill/SKILL.md", "---\nname: Zip\n---\n\n# Zip\n".to_owned()),
            ("../escape.md", "outside".to_owned()),
            ("plugin-x/.env", "TOKEN=1".to_owned()),
        ] {
            writer.start_file(name, options).expect("entry");
            std::io::Write::write_all(&mut writer, body.as_bytes()).expect("body");
        }
        writer.finish().expect("zip");
    }
    let dest = std::env::temp_dir().join(format!("codync-plugin-unzip-{}", uuid::Uuid::new_v4()));
    unpack(&buffer, "https://example.com/plugin-x.zip", &dest).expect("unpacked");
    assert!(dest.join(manifest::FILE).is_file(), "one wrapper folder is dropped");
    assert!(dest.join("skill").join("SKILL.md").is_file());
    assert!(!dest.join("..").join("escape.md").exists(), "a path that leaves the archive never lands");
    assert!(!dest.join(".env").exists(), "a hidden entry never lands");
    assert_eq!(manifest::load(&dest).expect("loads").name, "od-zip");
    let _ = std::fs::remove_dir_all(dest);
}

#[test]
fn an_archive_path_that_escapes_is_never_written() {
    for bad in ["../x", "/etc/passwd", "C:/Windows/x", "a/../../b", ".env", ".git/config", "a//b"] {
        assert_eq!(safe_path(bad), None, "accepted {bad}");
    }
    assert_eq!(safe_path("skill/SKILL.md").as_deref(), Some("skill/SKILL.md"));
    assert_eq!(safe_path(r"skill\SKILL.md").as_deref(), Some("skill/SKILL.md"));
}

#[test]
fn a_payload_cannot_grow_past_its_limits() {
    let mut budget = Budget::default();
    for _ in 0..MAX_FILES {
        budget.file(1).expect("within the count");
    }
    assert!(budget.file(1).is_err(), "one file too many");
    let mut budget = Budget::default();
    budget.file(MAX_FILE).expect("the largest file");
    assert!(budget.file(MAX_TOTAL).is_err(), "past the unpacked size");

    let dir = std::env::temp_dir().join(format!("codync-plugin-big-{}", uuid::Uuid::new_v4()));
    let copy = std::env::temp_dir().join(format!("codync-plugin-copy-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).expect("folder");
    std::fs::write(dir.join("big.md"), vec![b'x'; MAX_FILE as usize]).expect("a file at the limit");
    assert!(!digest(&dir).expect("hash").is_empty());
    std::fs::write(dir.join("too-big.md"), vec![b'x'; MAX_FILE as usize + 1]).expect("a file over it");
    assert!(copy_tree(&dir, &copy).is_err(), "a file over 1 MB is refused");
    let _ = std::fs::remove_dir_all(dir);
    let _ = std::fs::remove_dir_all(copy);
}
