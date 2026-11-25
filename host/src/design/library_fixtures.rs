//! Fixtures shared by the Library's tests: a temporary workspace, a bot with one design system and
//! an artifact saved and published as `publish_artifact` leaves it.

use crate::chat::artifacts;
use crate::hub::Hub;
use crate::remote::identity::Identity;
use crate::store::{BotConfig, Store};
use serde_json::json;
use sha2::{Digest as _, Sha256};
use std::path::{Path, PathBuf};
use std::sync::Arc;

pub(super) fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("codync-{name}-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

pub(super) fn hub(cwd: &Path, system: Option<&str>) -> Arc<Hub> {
    let store: Store = crate::store::tests::temp_store();
    let mut value = json!({"id": "bot", "name": "Designer", "cwd": cwd.display().to_string()});
    if let Some(system) = system {
        value["designSystem"] = system.into();
    }
    let cfg: BotConfig = serde_json::from_value(value).unwrap();
    store.save_bot(&cfg).unwrap();
    Hub::new(store, "design-library-test".into(), Identity::load_or_create(cwd).unwrap(), "token".into(), 19224)
}

/// An artifact whose current HTML is `html`, saved and published as a publish leaves it.
pub(super) fn published_artifact(hub: &Arc<Hub>, html: &str, at: i64) -> artifacts::Artifact {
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

pub(super) fn write_current(artifact: &mut artifacts::Artifact, html: &str) {
    let path = artifacts::html_path(&artifact.bot_id, &artifact.id).unwrap();
    std::fs::create_dir_all(artifacts::root(&artifact.bot_id)).unwrap();
    std::fs::write(path, html).unwrap();
    artifact.size = u64::try_from(html.len()).unwrap();
    artifact.sha256 = crate::chat::files::digest_hex(&Sha256::digest(html.as_bytes()));
}
