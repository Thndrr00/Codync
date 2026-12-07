use super::*;
use crate::store::{BotConfig, EntryKind, Lane};

fn fixture() -> Arc<Hub> {
    let dir = std::env::temp_dir().join(format!("codync-private-artifact-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let store = Store::open(Path::new(":memory:")).unwrap();
    let cfg: BotConfig = serde_json::from_value(json!({"id":"bot", "name":"Bot"})).unwrap();
    store.save_bot(&cfg).unwrap();
    let identity = crate::remote::identity::Identity::load_or_create(&dir).unwrap();
    Hub::new(store, "test".into(), identity, "token".into(), 19223)
}

fn pending() -> Artifact {
    Artifact {
        id: uuid::Uuid::new_v4().to_string(),
        bot_id: "bot".into(),
        title: "Private report".into(),
        size: 12,
        sha256: "hash".into(),
        created_at: 1,
        updated_at: 1,
        entry_id: None,
        turn: None,
        rev: 0,
        pinned: false,
        kind: ArtifactKind::Page,
        slides: vec![],
        slide_approval: vec![],
        path: None,
        approval: Approval::Draft,
        provenance: None,
        signature: None,
        watermark: None,
        expires_at: None,
        publication: Publication::Pending,
    }
}

/// A public artifact with its HTML on disk and a card in the chat: what the user already has.
fn published(hub: &Arc<Hub>) -> (Artifact, String) {
    let mut artifact = pending();
    artifact.title = "Quarterly report".into();
    let html = b"Q1: 12 users";
    std::fs::create_dir_all(root("bot")).unwrap();
    std::fs::write(html_path("bot", &artifact.id).unwrap(), html).unwrap();
    artifact.size = u64::try_from(html.len()).unwrap();
    artifact.publication = Publication::Public;
    put(hub, &mut artifact).unwrap();
    let entry = hub.add_entry(&Lane::main("bot"), EntryKind::Agent, 1, &artifact.card_entry()).unwrap();
    artifact.entry_id = Some(entry.id.clone());
    put(hub, &mut artifact).unwrap();
    (artifact, entry.id)
}

/// The replacement a scheduled turn would publish: its HTML and metadata wait beside the published artifact.
fn stage_replacement(hub: &Arc<Hub>, artifact: &Artifact) {
    let html = b"Q2: 40 users";
    std::fs::write(staged_path("bot", &artifact.id).unwrap(), html).unwrap();
    let update = StagedUpdate {
        title: "Quarterly report (Q2)".into(),
        size: u64::try_from(html.len()).unwrap(),
        sha256: "next".into(),
        updated_at: artifact.updated_at + 1,
        kind: ArtifactKind::Page,
        slides: vec![],
        provenance: None,
    };
    save_staged(&hub.store, "bot", &artifact.id, &update).unwrap();
}

async fn read_html(hub: &Arc<Hub>, id: &str) -> String {
    let read = json!({"botId":"bot", "artifactId":id, "offset":0});
    let value = api(hub, "readArtifact", &read).await.unwrap();
    let data = base64::engine::general_purpose::STANDARD.decode(value["data"].as_str().unwrap()).unwrap();
    String::from_utf8(data).unwrap()
}

#[tokio::test]
async fn scheduled_artifact_details_wait_for_promotion_in_live_events_catch_up_library_and_reads() {
    let hub = fixture();
    let mut events = hub.events.subscribe();
    let mut artifact = pending();
    put(&hub, &mut artifact).unwrap();
    assert!(events.try_recv().is_err(), "Pending metadata must not broadcast before a card exists");
    assert_eq!(since(&hub.store, 0).len(), 0);
    assert_eq!(crate::chat::library::list(&hub, "bot").unwrap()["items"].as_array().unwrap().len(), 0);
    let read = json!({"botId":"bot", "artifactId":artifact.id, "offset":0});
    assert!(format!("{:#}", api(&hub, "readArtifact", &read).await.unwrap_err()).contains("not yet published"));

    prepare_card(&hub, "bot", &artifact.card_entry(), true).unwrap();
    let mut card = artifact.card_entry();
    card["internal"] = true.into();
    let entry = hub.add_entry(&Lane::main("bot"), EntryKind::Agent, 1, &card).unwrap();
    artifact = get(&hub.store, "bot", &artifact.id).unwrap();
    artifact.entry_id = Some(entry.id.clone());
    put(&hub, &mut artifact).unwrap();
    while let Ok(event) = events.try_recv() {
        assert_ne!(event["type"], "artifact", "Internal artifact metadata leaked");
    }
    assert_eq!(since(&hub.store, 0).len(), 0);
    assert!(api(&hub, "readArtifact", &read).await.is_err());

    promote_card(&hub, "bot", &artifact.id, &entry.id).unwrap();
    let published = events.try_recv().unwrap();
    assert_eq!(published["type"], "artifact");
    assert_eq!(published["artifact"]["title"], "Private report");
    assert!(published["rev"].as_i64().unwrap() > entry.rev);
    assert!(published["artifact"].get("publication").is_none(), "Public wire metadata stays compatible");
    assert_eq!(since(&hub.store, 0).len(), 1);
    hub.edit_entry(&entry.id, |entry| {
        entry.data["internal"] = false.into();
        Ok(true)
    })
    .unwrap();
    assert_eq!(crate::chat::library::list(&hub, "bot").unwrap()["items"].as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn a_scheduled_replacement_waits_aside_and_lands_only_when_the_turn_promotes_it() {
    let hub = fixture();
    let (artifact, entry) = published(&hub);
    let mut events = hub.events.subscribe();
    stage_replacement(&hub, &artifact);
    prepare_card(&hub, "bot", &artifact.card_entry(), true).unwrap();
    assert!(events.try_recv().is_err(), "a staged replacement must not broadcast");
    assert_eq!(get(&hub.store, "bot", &artifact.id).unwrap().title, "Quarterly report");
    assert_eq!(read_html(&hub, &artifact.id).await, "Q1: 12 users");
    assert_eq!(crate::chat::library::list(&hub, "bot").unwrap()["items"].as_array().unwrap().len(), 1);

    promote_card(&hub, "bot", &artifact.id, &entry).unwrap();
    assert_eq!(events.try_recv().unwrap()["artifact"]["title"], "Quarterly report (Q2)");
    assert_eq!(read_html(&hub, &artifact.id).await, "Q2: 40 users");
    assert!(staged(&hub.store, "bot", &artifact.id).is_none());
    assert!(!staged_path("bot", &artifact.id).unwrap().exists());
}

#[tokio::test]
async fn a_silent_scheduled_turn_leaves_the_published_artifact_and_its_content_untouched() {
    let hub = fixture();
    let (artifact, _entry) = published(&hub);
    let mut events = hub.events.subscribe();
    stage_replacement(&hub, &artifact);
    prepare_card(&hub, "bot", &artifact.card_entry(), true).unwrap();
    // The turn ends with NO_UPDATE: nothing promotes, so nothing the user had may change.
    let visible = get(&hub.store, "bot", &artifact.id).unwrap();
    assert!(visible.is_public());
    assert_eq!(visible.title, "Quarterly report");
    assert_eq!(visible.size, 12);
    assert_eq!(read_html(&hub, &artifact.id).await, "Q1: 12 users");
    assert!(events.try_recv().is_err());
    assert!(crate::chat::library::list(&hub, "bot").is_ok());
}

#[tokio::test]
async fn artifacts_wait_in_review_as_drafts_until_the_user_approves_and_a_new_version_needs_it_again() {
    let hub = fixture();
    let (artifact, entry) = published(&hub);
    assert_eq!(artifact.approval, Approval::Draft, "a new artifact starts as a draft");
    let review = review_items(&hub, None, None, None).unwrap();
    let items = review["items"].as_array().unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["artifactId"], artifact.id.as_str());
    assert_eq!(items[0]["approval"], "draft");
    assert_eq!(items[0]["botId"], "bot");
    assert_eq!(items[0]["author"], "Bot");
    assert!(items[0]["age"].as_i64().is_some());
    assert_eq!(review_items(&hub, Some("other"), None, None).unwrap_err().to_string(), "unknown bot");

    let approved =
        api(&hub, "setArtifactApproval", &json!({"botId":"bot", "artifactId":artifact.id, "approval":"approved"}))
            .await
            .unwrap();
    assert_eq!(approved["artifact"]["approval"], "approved");
    assert_eq!(
        review_items(&hub, None, None, None).unwrap()["items"].as_array().unwrap().len(),
        0,
        "approved is off the list"
    );
    assert_eq!(hub.store.entry(&entry).unwrap().data["artifact"]["approval"], "approved", "its card says so");
    assert!(
        api(&hub, "setArtifactApproval", &json!({"botId":"bot", "artifactId":artifact.id, "approval":"done"}))
            .await
            .is_err()
    );

    // Publishing a new version sends an approved artifact back to draft: what the user approved changed.
    stage_replacement(&hub, &artifact);
    promote_card(&hub, "bot", &artifact.id, &entry).unwrap();
    let current = get(&hub.store, "bot", &artifact.id).unwrap();
    assert_eq!(current.title, "Quarterly report (Q2)");
    assert_eq!(current.approval, Approval::Draft);
    assert_eq!(review_items(&hub, None, None, None).unwrap()["items"].as_array().unwrap().len(), 1);
}

#[test]
fn ordinary_artifact_metadata_is_announced_before_the_card_and_legacy_metadata_defaults_public() {
    let hub = fixture();
    let mut events = hub.events.subscribe();
    let mut artifact = pending();
    put(&hub, &mut artifact).unwrap();
    prepare_card(&hub, "bot", &artifact.card_entry(), false).unwrap();
    let event = events.try_recv().unwrap();
    assert_eq!(event["type"], "artifact");
    assert!(hub.store.history("bot", i64::MAX, 100).unwrap().is_empty(), "Its card has not been posted yet");
    let decoded: Artifact = serde_json::from_value(event["artifact"].clone()).unwrap();
    assert!(decoded.is_public());
    assert!(since(&hub.store, 0)[0]["rev"].as_i64().unwrap() > 0);
}

#[tokio::test]
async fn every_unapproved_state_blocks_exports_and_links_before_work_starts() {
    let hub = fixture();
    let (artifact, _) = published(&hub);
    for approval in ["draft", "in_review", "changes_requested"] {
        api(&hub, "setArtifactApproval", &json!({"botId":"bot", "artifactId":artifact.id, "approval":approval}))
            .await
            .unwrap();
        for method in ["exportArtifact", "exportArtifactFile", "publishArtifactLink"] {
            let error =
                api(&hub, method, &json!({"botId":"bot", "artifactId":artifact.id, "format":"pdf"})).await.unwrap_err();
            assert!(error.to_string().contains("Approve this artifact revision"), "{method}: {error}");
        }
    }
    let current = set_approval(&hub, "bot", &artifact.id, Approval::Approved, "You").unwrap();
    assert!(current.ensure_approved().is_ok());
    let mut revised = set_approval(&hub, "bot", &artifact.id, Approval::ChangesRequested, "You").unwrap();
    revised.republished();
    assert_eq!(revised.approval, Approval::InReview, "a revision after requested changes is back in review");
    assert!(revised.ensure_approved().is_err());
}

#[tokio::test]
async fn an_approval_note_reaches_the_bot_and_the_activity_ring() {
    let hub = fixture();
    let (artifact, _) = published(&hub);
    let mut events = hub.events.subscribe();
    let before = hub.store.history("bot", i64::MAX, 100).unwrap().len();
    api(
        &hub,
        "setArtifactApproval",
        &json!({"botId":"bot", "artifactId":artifact.id, "approval":"approved", "note":"Looks right"}),
    )
    .await
    .unwrap();

    // The event carries the note, and a notice in the bot's own chat names it.
    let event = events.try_recv().unwrap();
    assert_eq!(event["note"], "Looks right");
    let history = hub.store.history("bot", i64::MAX, 100).unwrap();
    assert!(history.len() > before, "the bot got a line about the verdict");
    let notice = history.iter().find(|e| e.kind == "notice").expect("a notice");
    assert!(notice.data["text"].as_str().unwrap().contains("Looks right"));

    // The project's activity ring keeps it under `note`.
    let activity = crate::design::activity::call(&hub.store, "designActivity", &json!({})).unwrap();
    let approval = activity["activity"]
        .as_array()
        .unwrap()
        .iter()
        .find(|entry| entry["kind"] == "approval" && entry["artifactId"] == artifact.id)
        .expect("an approval was recorded");
    assert_eq!(approval["note"], "Looks right");

    // A note over the state it already has still reaches the bot, and a too-long one is refused.
    api(
        &hub,
        "setArtifactApproval",
        &json!({"botId":"bot", "artifactId":artifact.id, "approval":"approved", "note":"second look"}),
    )
    .await
    .unwrap();
    let history = hub.store.history("bot", i64::MAX, 100).unwrap();
    assert!(history.iter().any(|e| e.kind == "notice" && e.data["text"].as_str().unwrap().contains("second look")));
    let too_long = "x".repeat(2001);
    assert!(
        api(
            &hub,
            "setArtifactApproval",
            &json!({"botId":"bot", "artifactId":artifact.id, "approval":"approved", "note": too_long}),
        )
        .await
        .is_err()
    );
}

#[tokio::test]
async fn the_review_room_compares_the_revision_with_the_version_it_replaced() {
    let hub = fixture();
    let (artifact, _) = published(&hub);
    crate::chat::artifact_versions::remember(&hub.store, "bot", &artifact).unwrap();
    std::fs::write(html_path("bot", &artifact.id).unwrap(), b"<p>Q2: 40 users</p>").unwrap();
    let request = json!({"botId":"bot", "artifactId":artifact.id});
    let room = crate::chat::review_room::call(&hub, "artifactReviewRoom", &request).await.unwrap();
    assert_eq!(room["compare"]["at"], artifact.updated_at);
    assert_eq!(room["compare"]["added"], json!(["Q2: 40 users"]));
    assert_eq!(room["compare"]["removed"], json!(["Q1: 12 users"]));
    assert_eq!(room["openComments"], 0);
    let error = crate::chat::review_room::call(&hub, "requestArtifactRevision", &request).await.unwrap_err();
    assert!(error.to_string().contains("say what to change"), "{error}");
    assert_eq!(get(&hub.store, "bot", &artifact.id).unwrap().approval, Approval::Draft, "nothing changed");
}
