//! Retention, drift and a Library backup that restores whole: the host half of N57, N44 and N58.
//! Each test writes the files under the host's test data folder, as a publish would.

use super::*;
use super::{backup, drift};
use crate::chat::artifact_versions;
use crate::chat::artifacts;
use crate::remote::identity::Identity;
use crate::store::{BotConfig, Store};
use sha2::{Digest as _, Sha256};
use std::path::PathBuf;

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("codync-{name}-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn hub(cwd: &std::path::Path, system: Option<&str>) -> Arc<Hub> {
    let store: Store = crate::store::tests::temp_store();
    let mut value = json!({"id": "bot", "name": "Designer", "cwd": cwd.display().to_string()});
    if let Some(system) = system {
        value["designSystem"] = system.into();
    }
    let cfg: BotConfig = serde_json::from_value(value).unwrap();
    store.save_bot(&cfg).unwrap();
    Hub::new(store, "design-library-test".into(), Identity::load_or_create(cwd).unwrap(), "token".into(), 19224)
}

/// An artifact whose current HTML is `html`, saved and public as a publish leaves it.
fn published(hub: &Arc<Hub>, html: &str, at: i64) -> artifacts::Artifact {
    let mut artifact: artifacts::Artifact = serde_json::from_value(json!({
        "id": uuid::Uuid::new_v4().to_string(),
        "botId": "bot",
        "title": "Weekly report",
        "size": html.len(),
        "sha256": crate::chat::files::digest_hex(&Sha256::digest(html.as_bytes())),
        "createdAt": 1,
        "updatedAt": at,
    }))
    .unwrap();
    write_current(&mut artifact, html);
    artifacts::put(hub, &mut artifact).unwrap();
    artifact
}

fn write_current(artifact: &mut artifacts::Artifact, html: &str) {
    let path = artifacts::html_path(&artifact.bot_id, &artifact.id).unwrap();
    std::fs::create_dir_all(artifacts::root(&artifact.bot_id)).unwrap();
    std::fs::write(path, html).unwrap();
    artifact.size = u64::try_from(html.len()).unwrap();
    artifact.sha256 = crate::chat::files::digest_hex(&Sha256::digest(html.as_bytes()));
}

#[tokio::test]
async fn retention_removes_the_versions_older_than_its_days() {
    let dir = temp_dir("retention");
    let hub = hub(&dir, Some("neutral"));
    let now = crate::store::now_ms();
    let day = 24 * 60 * 60 * 1000;
    let mut artifact = published(&hub, "old", now - 40 * day);
    artifact.updated_at = now - 40 * day;
    write_current(&mut artifact, "old");
    artifact_versions::remember(&hub.store, "bot", &artifact).unwrap();
    artifact.updated_at = now - day;
    write_current(&mut artifact, "new");
    artifact_versions::remember(&hub.store, "bot", &artifact).unwrap();
    assert_eq!(artifact_versions::list(&hub.store, "bot", &artifact.id).len(), 2);
    let old_file = artifact_versions::version_path("bot", &artifact.id, now - 40 * day).unwrap();
    assert!(old_file.is_file());

    artifact_versions::set_retention(&hub.store, 30).unwrap();
    let removed = artifact_versions::prune(&hub.store, "bot", 30, now).unwrap();
    assert_eq!(removed, 1, "only the version past the retention goes");
    let kept = artifact_versions::list(&hub.store, "bot", &artifact.id);
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0]["at"], now - day);
    assert!(!old_file.exists(), "the old version's file goes with its entry");

    // Zero keeps everything the ten-version cap allows.
    assert_eq!(artifact_versions::prune(&hub.store, "bot", 0, now).unwrap(), 0);
    assert_eq!(artifact_versions::retention_days(&hub.store), 30);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[tokio::test]
async fn drift_names_the_unused_tokens_and_the_off_palette_colors() {
    let dir = temp_dir("drift");
    let hub = hub(&dir, Some("neutral"));
    published(
        &hub,
        r#"<html><head><style>body { background: #ffffff; color: #f4f4f4 } h1 { color: #ff4d00 }</style></head></html>"#,
        1_000,
    );
    let report = drift::call(&hub, &json!({"botId": "bot"})).await.unwrap();
    let missing: Vec<&str> = report["missing"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
    assert!(missing.contains(&"--color-accent"), "the accent is never used: {missing:?}");
    assert!(missing.contains(&"--color-text"), "the text color is never used: {missing:?}");
    let extra: Vec<&str> = report["extra"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
    assert_eq!(extra, ["#ff4d00"]);
    assert_eq!(report["ok"], false);
    assert_eq!(report["systemId"], "neutral");

    let dir = temp_dir("drift-ok");
    let hub = hub(&dir, Some("neutral"));
    published(
        &hub,
        r#"<html><head><style>body { background: #ffffff; color: #141414 }
           p { color: #6b6b6b; border-color: #e6e6e6 }
           section { background: #f4f4f4 }
           a { color: #000000 }</style></head></html>"#,
        1_000,
    );
    let report = drift::call(&hub, &json!({"botId": "bot"})).await.unwrap();
    assert_eq!(report["missing"].as_array().unwrap().len(), 0, "{report}");
    assert_eq!(report["extra"].as_array().unwrap().len(), 0, "{report}");
    assert_eq!(report["ok"], true);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[tokio::test]
async fn a_library_backup_restores_every_artifact_and_version() {
    let dir = temp_dir("backup");
    let hub = hub(&dir, Some("neutral"));
    let now = crate::store::now_ms();
    let mut artifact = published(&hub, "<h1>Q1</h1>", now - 2_000);
    artifact.updated_at = now - 2_000;
    write_current(&mut artifact, "<h1>Q1</h1>");
    artifact_versions::remember(&hub.store, "bot", &artifact).unwrap();
    artifact.updated_at = now - 1_000;
    write_current(&mut artifact, "<h1>Q2</h1>");
    artifacts::put(&hub, &mut artifact).unwrap();
    artifact_versions::remember(&hub.store, "bot", &artifact).unwrap();
    let id = artifact.id.clone();

    let backup = backup::backup(&hub, &json!({"botId": "bot"})).await.unwrap();
    let path = PathBuf::from(backup["path"].as_str().unwrap());
    assert!(path.is_file());
    assert_eq!(backup["artifacts"], 1);
    assert!(path.starts_with(&dir), "the backup lands in the bot's workspace");

    let body = json!({"botId": "bot", "artifactId": id});
    artifacts::api(&hub, "deleteArtifact", &body).await.unwrap();
    assert!(artifacts::get(&hub.store, "bot", &id).is_none());
    assert!(artifact_versions::list(&hub.store, "bot", &id).is_empty());

    let restored = backup::restore(&hub, &json!({"botId": "bot", "path": path.display().to_string()})).await.unwrap();
    assert_eq!(restored["restored"], 1);
    assert_eq!(restored["versions"], 2);
    let current = std::fs::read_to_string(artifacts::html_path("bot", &id).unwrap()).unwrap();
    assert_eq!(current, "<h1>Q2</h1>");
    let versions = artifact_versions::list(&hub.store, "bot", &id);
    assert_eq!(versions.len(), 2, "the history comes back too");
    assert!(artifact_versions::version_path("bot", &id, now - 2_000).unwrap().is_file());
    assert!(artifacts::get(&hub.store, "bot", &id).is_some_and(|artifact| artifact.is_public()));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[tokio::test]
async fn a_damaged_backup_restores_nothing() {
    let dir = temp_dir("backup-bad");
    let hub = hub(&dir, None);
    let artifact = published(&hub, "<h1>Q1</h1>", 1_000);
    let backup = backup::backup(&hub, &json!({"botId": "bot"})).await.unwrap();
    let path = PathBuf::from(backup["path"].as_str().unwrap());
    // The manifest promises a file whose bytes no longer match its SHA-256.
    let mut files = std::collections::BTreeMap::new();
    {
        let mut zip = zip::ZipArchive::new(std::fs::File::open(&path).unwrap()).unwrap();
        for index in 0..zip.len() {
            let mut entry = zip.by_index(index).unwrap();
            let name = entry.name().unwrap().to_owned();
            let mut bytes = Vec::new();
            std::io::Read::read_to_end(&mut entry, &mut bytes).unwrap();
            files.insert(name, bytes);
        }
    }
    let id = artifact.id.as_str();
    let manifest = String::from_utf8(files.remove("library.json").unwrap()).unwrap();
    let mut value: serde_json::Value = serde_json::from_str(&manifest).unwrap();
    value["artifacts"][0]["artifact"]["sha256"] = "0".repeat(64).into();
    files.insert("library.json".into(), value.to_string().into_bytes());
    let mut writer = zip::ZipWriter::new(std::fs::File::create(&path).unwrap());
    for (name, bytes) in files {
        writer.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
        std::io::Write::write_all(&mut writer, &bytes).unwrap();
    }
    writer.finish().unwrap();
    let body = json!({"botId": "bot", "artifactId": id});
    artifacts::api(&hub, "deleteArtifact", &body).await.unwrap();

    let refused = backup::restore(&hub, &json!({"botId": "bot", "path": path.display().to_string()})).await;
    assert!(refused.is_err(), "a damaged backup is refused");
    assert!(artifacts::get(&hub.store, "bot", id).is_none(), "nothing was restored");
    std::fs::remove_dir_all(&dir).unwrap();
}
