//! Artifact pin, delete and version history: the host half of B10 and B12. Each test drives the same functions the apps'
//! API calls, with a temporary store and files under the test data folder.

use super::*;

fn fixture() -> Arc<Hub> {
    let dir = std::env::temp_dir().join(format!("codync-artifact-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let store = crate::store::tests::temp_store();
    let cfg: BotConfig = serde_json::from_value(json!({"id": "bot", "name": "Bot"})).unwrap();
    store.save_bot(&cfg).unwrap();
    let identity = crate::remote::identity::Identity::load_or_create(&dir).unwrap();
    Hub::new(store, "test".into(), identity, "token".into(), 19223)
}

/// An artifact's metadata with `html` as its current file, as a publish leaves it.
fn stored(bot: &str, at: i64, html: &str) -> Artifact {
    let mut artifact = Artifact {
        id: uuid::Uuid::new_v4().to_string(),
        bot_id: bot.to_owned(),
        title: "Weekly report".into(),
        size: 0,
        sha256: String::new(),
        created_at: 1,
        updated_at: at,
        entry_id: None,
        turn: None,
        rev: 0,
        pinned: false,
        kind: ArtifactKind::Page,
        slides: vec![],
        slide_approval: vec![],
        path: None,
        approval: Approval::Approved,
        provenance: None,
        signature: None,
        watermark: None,
        expires_at: None,
        publication: Publication::Public,
    };
    replace(&mut artifact, html);
    artifact
}

/// Replaces an artifact's current HTML and its details, as publishing again does.
fn replace(artifact: &mut Artifact, html: &str) {
    let path = html_path(&artifact.bot_id, &artifact.id).unwrap();
    std::fs::create_dir_all(root(&artifact.bot_id)).unwrap();
    std::fs::write(path, html).unwrap();
    artifact.size = u64::try_from(html.len()).unwrap();
    artifact.sha256 = files::digest_hex(&Sha256::digest(html.as_bytes()));
}

fn published(hub: &Arc<Hub>, html: &str) -> Artifact {
    let mut artifact = stored("bot", 1_000, html);
    put(hub, &mut artifact).unwrap();
    artifact
}

fn version_file(bot: &str, id: &str, at: i64) -> PathBuf {
    root(bot).join(format!("{id}.{at}.html"))
}

#[test]
fn a_replaced_artifact_keeps_one_version_per_publish() {
    let store = crate::store::tests::temp_store();
    let mut artifact = stored("bot", 1_000, "<h1>Q1</h1>");
    crate::chat::artifact_versions::remember(&store, "bot", &artifact).unwrap();
    artifact.title = "Weekly report (Q2)".into();
    artifact.updated_at = 2_000;
    replace(&mut artifact, "<h1>Q2</h1>");
    let saved = crate::chat::artifact_versions::list(&store, "bot", &artifact.id);
    assert_eq!(saved.len(), 1, "the replaced version is what's kept");
    assert_eq!(saved[0]["at"], 1_000);
    assert_eq!(saved[0]["title"], "Weekly report");
    assert!(version_file("bot", &artifact.id, 1_000).is_file());
}

#[test]
fn version_history_keeps_the_newest_ten_and_removes_the_rest() {
    let store = crate::store::tests::temp_store();
    let mut artifact = stored("bot", 1_000, "v1000");
    for at in 1_000..1_012 {
        artifact.updated_at = at;
        replace(&mut artifact, &format!("v{at}"));
        crate::chat::artifact_versions::remember(&store, "bot", &artifact).unwrap();
    }
    let saved = crate::chat::artifact_versions::list(&store, "bot", &artifact.id);
    assert_eq!(saved.len(), 10);
    assert_eq!(saved[0]["at"], 1_011, "newest first");
    assert_eq!(saved[9]["at"], 1_002);
    assert!(!version_file("bot", &artifact.id, 1_000).exists(), "the oldest file goes");
    assert!(!version_file("bot", &artifact.id, 1_001).exists());
    assert!(version_file("bot", &artifact.id, 1_002).is_file());
}

#[test]
fn restoring_a_version_brings_back_its_html_and_saves_the_replaced_state() {
    let hub = fixture();
    let mut artifact = stored("bot", 1_000, "<h1>Q1</h1>");
    put(&hub, &mut artifact).unwrap();
    crate::chat::artifact_versions::remember(&hub.store, "bot", &artifact).unwrap();
    artifact.updated_at = 2_000;
    replace(&mut artifact, "<h1>Q2</h1>");
    save(&hub.store, &artifact).unwrap();

    let restored = crate::chat::artifact_versions::restore(&hub, "bot", &artifact.id, 1_000).unwrap();
    let current = std::fs::read(html_path("bot", &artifact.id).unwrap()).unwrap();
    assert_eq!(String::from_utf8(current).unwrap(), "<h1>Q1</h1>");
    assert_eq!(restored.size, "<h1>Q1</h1>".len() as u64);
    assert_eq!(restored.sha256, files::digest_hex(&Sha256::digest(b"<h1>Q1</h1>")));
    assert!(restored.updated_at > 2_000);
    let saved = crate::chat::artifact_versions::list(&hub.store, "bot", &artifact.id);
    assert_eq!(saved.len(), 2, "the replaced Q2 is saved too, so a restore is reversible");
    assert_eq!(saved[0]["at"], 2_000);
}

#[test]
fn a_version_keeps_the_turn_that_published_it_and_a_restore_takes_the_current_one() {
    let hub = fixture();
    let mut artifact = stored("bot", 1_000, "<h1>Q1</h1>");
    artifact.turn = Some(4);
    put(&hub, &mut artifact).unwrap();
    crate::chat::artifact_versions::remember(&hub.store, "bot", &artifact).unwrap();
    let saved = crate::chat::artifact_versions::list(&hub.store, "bot", &artifact.id);
    assert_eq!(saved[0]["turn"], 4, "the saved version names the turn that published it");
    artifact.updated_at = 2_000;
    replace(&mut artifact, "<h1>Q2</h1>");
    save(&hub.store, &artifact).unwrap();
    // The person restores it from a later turn: the restore belongs to that turn, and the state
    // it replaced keeps its own.
    hub.add_entry(&crate::store::Lane::main("bot"), crate::store::EntryKind::Notice, 9, &json!({"text": "restored"}))
        .unwrap();
    let restored = crate::chat::artifact_versions::restore(&hub, "bot", &artifact.id, 1_000).unwrap();
    assert_eq!(restored.turn, Some(9));
    let saved = crate::chat::artifact_versions::list(&hub.store, "bot", &artifact.id);
    assert_eq!(saved[0]["at"], 2_000);
    assert_eq!(saved[0]["turn"], 4, "the replaced version keeps the turn that published it");
}

#[tokio::test]
async fn exporting_an_artifact_counts_against_the_day_and_refuses_past_the_quota() {
    let hub = fixture();
    let artifact = published(&hub, "<h1>Report</h1>");
    crate::design_quotas::call(&hub.store, "setDesignQuotas", &json!({"exportsPerDay": 1})).unwrap();
    let body = json!({"botId": "bot", "artifactId": artifact.id.clone()});
    let answer = api(&hub, "exportArtifact", &body).await.unwrap();
    let data = base64::engine::general_purpose::STANDARD.decode(answer["data"].as_str().unwrap()).unwrap();
    assert_eq!(String::from_utf8(data).unwrap(), "<h1>Report</h1>");
    assert_eq!(answer["artifact"]["id"], artifact.id.as_str());
    let refused = api(&hub, "exportArtifact", &body).await.unwrap_err().to_string();
    assert!(refused.contains("design quota for artifact exports"), "{refused}");
}

#[tokio::test]
async fn exporting_a_file_refuses_an_unknown_format_before_it_spends_an_export() {
    let hub = fixture();
    let artifact = published(&hub, "<h1>Report</h1>");
    crate::design_quotas::call(&hub.store, "setDesignQuotas", &json!({"exportsPerDay": 1})).unwrap();
    for format in [json!("jpg"), json!(null)] {
        let body = json!({"botId": "bot", "artifactId": artifact.id.clone(), "format": format});
        let refused = api(&hub, "exportArtifactFile", &body).await.unwrap_err().to_string();
        assert!(refused.contains("`format` must be \"pdf\" or \"png\""), "{refused}");
    }
    // The refused calls spent nothing: the day's one export still saves the HTML.
    let answer = api(&hub, "exportArtifact", &json!({"botId": "bot", "artifactId": artifact.id})).await.unwrap();
    assert_eq!(answer["size"].as_u64(), Some(u64::try_from("<h1>Report</h1>".len()).unwrap()));
}

#[tokio::test]
async fn pinning_an_artifact_persists_in_its_metadata() {
    let hub = fixture();
    let artifact = published(&hub, "<h1>Report</h1>");
    let pin = json!({"botId": "bot", "artifactId": artifact.id.clone(), "pinned": true});
    let answer = api(&hub, "pinArtifact", &pin).await.unwrap();
    assert_eq!(answer["artifact"]["pinned"], true);
    assert!(get(&hub.store, "bot", &artifact.id).unwrap().pinned);
    let unpin = json!({"botId": "bot", "artifactId": artifact.id.clone(), "pinned": false});
    api(&hub, "pinArtifact", &unpin).await.unwrap();
    assert!(!get(&hub.store, "bot", &artifact.id).unwrap().pinned);
    let undecided = json!({"botId": "bot", "artifactId": artifact.id});
    assert!(api(&hub, "pinArtifact", &undecided).await.is_err(), "a pin needs a decision");
}

#[tokio::test]
async fn deleting_an_artifact_removes_its_details_html_and_versions() {
    let hub = fixture();
    let artifact = published(&hub, "<h1>Report</h1>");
    crate::chat::artifact_versions::remember(&hub.store, "bot", &artifact).unwrap();
    let body = json!({"botId": "bot", "artifactId": artifact.id.clone()});
    let versions = api(&hub, "artifactVersions", &body).await.unwrap();
    assert_eq!(versions["versions"][0]["at"], 1_000);

    let answer = api(&hub, "deleteArtifact", &body).await.unwrap();
    assert_eq!(answer["deleted"], true);
    assert!(get(&hub.store, "bot", &artifact.id).is_none());
    assert!(!html_path("bot", &artifact.id).unwrap().exists());
    assert!(!version_file("bot", &artifact.id, 1_000).exists());
    assert!(crate::chat::artifact_versions::list(&hub.store, "bot", &artifact.id).is_empty());
    assert!(api(&hub, "deleteArtifact", &body).await.is_err(), "deleting again finds nothing");
}
