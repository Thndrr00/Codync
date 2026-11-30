//! A chat's collections: named groups of its artifacts the user puts together in the Library. They live in the
//! store's kv as one list per bot, so every client sees the same groups and their order.

use crate::chat::artifacts;
use crate::hub::Hub;
use crate::store::{Store, now_ms};
use anyhow::{Result, bail, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// Methods this module answers (see `api::dispatch`).
pub const METHODS: &[&str] = &["collections", "setCollection"];

const KEY_PREFIX: &str = "artifact.collections.";
/// The most artifacts one collection holds.
const MAX_ARTIFACTS: usize = 500;
/// The longest name a collection may have.
const MAX_NAME: usize = 60;

/// One collection as the apps read it.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Collection {
    pub name: String,
    #[serde(default)]
    pub artifact_ids: Vec<String>,
    /// When it was last changed (epoch ms): newest first, so a new collection is easy to find.
    #[serde(default)]
    pub at: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rules: Option<String>,
}

fn key(bot: &str) -> String {
    format!("{KEY_PREFIX}{bot}")
}

/// The bot's collections, newest change first; an unreadable value is an empty list.
pub fn list(store: &Store, bot: &str) -> Vec<Collection> {
    store.kv_get(&key(bot)).and_then(|json| serde_json::from_str::<Vec<Collection>>(&json).ok()).unwrap_or_default()
}

/// Resolve smart membership from the same visibility rules as the Library.
fn resolved(hub: &Hub, bot: &str) -> Result<Vec<Collection>> {
    let saved = list(&hub.store, bot);
    let library = super::library::list(hub, bot)?;
    let artifacts: Vec<artifacts::Artifact> = library["items"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|item| serde_json::from_value(item["artifact"].clone()).ok())
        .collect();
    let mut out = saved.clone();
    for collection in &mut out {
        if let Some(text) = &collection.rules {
            let rules = super::smart_collections::parse(text)?;
            collection.artifact_ids = artifacts
                .iter()
                .filter(|a| super::smart_collections::matches(&rules, a, &saved))
                .map(|a| a.id.clone())
                .collect();
        }
    }
    Ok(out)
}

/// `collections {botId}` → `{collections: [{name, artifactIds, at}]}`; `setCollection {botId, name, artifactIds}` →
/// the list after the change. An empty `artifactIds` removes the collection. Names are trimmed; a name that is
/// empty, too long or holds a control character is refused, as is an artifact that isn't this bot's.
pub fn call(hub: &Hub, method: &str, b: &Value) -> Result<Value> {
    let bot = b["botId"].as_str().ok_or_else(|| anyhow::anyhow!("`botId` is required"))?;
    ensure!(hub.store.bot(bot)?.is_some_and(|row| !row.deleted), "unknown bot");
    match method {
        "collections" => Ok(json!({"collections": resolved(hub, bot)?})),
        "setCollection" => {
            let group = hub.store.bot(bot)?.is_some_and(|row| row.config.is_group());
            let name = b["name"].as_str().ok_or_else(|| anyhow::anyhow!("`name` is required"))?.trim().to_owned();
            // All clients can save the filter they type as `Name | state:in_review kind:page`.
            let (name, inline) =
                name.split_once(" | ").map_or((name.as_str(), None), |(name, rules)| (name.trim(), Some(rules.trim())));
            let rules = b["rules"].as_str().or(inline).map(str::to_owned);
            if let Some(text) = &rules {
                super::smart_collections::parse(text)?;
            }
            let name = name.to_owned();
            ensure!(!name.is_empty(), "a collection needs a name");
            ensure!(name.chars().count() <= MAX_NAME, "a collection's name is at most {MAX_NAME} characters");
            ensure!(!name.chars().any(char::is_control), "a collection's name can't hold control characters");
            let ids: Vec<String> = serde_json::from_value(b["artifactIds"].clone())
                .map_err(|_| anyhow::anyhow!("`artifactIds` must be a list of artifact ids"))?;
            ensure!(ids.len() <= MAX_ARTIFACTS, "a collection holds at most {MAX_ARTIFACTS} artifacts");
            let mut seen = std::collections::HashSet::new();
            for id in &ids {
                ensure!(seen.insert(id.clone()), "a collection names each artifact once");
                // A group's Library lists its members' artifacts: their owner keeps them, but the group may collect them.
                if !group {
                    let artifact =
                        artifacts::get(&hub.store, bot, id).ok_or_else(|| anyhow::anyhow!("unknown artifact"))?;
                    ensure!(artifact.is_public(), "artifact is not yet published");
                }
            }
            let mut saved = list(&hub.store, bot);
            if rules.is_none() && !ids.is_empty() {
                ensure!(
                    !saved.iter().any(|c| c.name == name && c.rules.is_some()),
                    "A smart collection manages its own membership; delete it or save new rules."
                );
            }
            saved.retain(|collection| collection.name != name);
            if rules.is_some() || !ids.is_empty() {
                saved.insert(
                    0,
                    Collection { name, artifact_ids: if rules.is_some() { vec![] } else { ids }, at: now_ms(), rules },
                );
            }
            hub.store.kv_set(&key(bot), &serde_json::to_string(&saved)?)?;
            Ok(json!({"collections": resolved(hub, bot)?}))
        }
        other => bail!("unknown collection method {other}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> (std::sync::Arc<Hub>, String) {
        let dir = std::env::temp_dir().join(format!("codync-collections-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let store = Store::open(std::path::Path::new(":memory:")).unwrap();
        let hub = Hub::new(
            store,
            "collections-test".into(),
            crate::remote::identity::Identity::load_or_create(&dir).unwrap(),
            "test".into(),
            0,
        );
        let cfg: crate::store::BotConfig = serde_json::from_value(json!({"id": "bot", "name": "Bot"})).unwrap();
        hub.store.save_bot(&cfg).unwrap();
        (hub, dir.to_string_lossy().into_owned())
    }

    #[test]
    fn a_collection_needs_a_name_and_an_unknown_bot_is_refused() {
        let (hub, dir) = fixture();
        assert!(call(&hub, "setCollection", &json!({"botId": "bot", "name": " ", "artifactIds": []})).is_err());
        assert!(call(&hub, "collections", &json!({"botId": "gone"})).is_err());
        assert_eq!(call(&hub, "collections", &json!({"botId": "bot"})).unwrap(), json!({"collections": []}));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn smart_membership_tracks_approval_and_manual_labels_without_resaving() {
        let (hub, dir) = fixture();
        let id = uuid::Uuid::new_v4().to_string();
        let key = format!("artifact.bot.{id}");
        let mut artifact = json!({"id":id,"botId":"bot","title":"Page","size":1,"sha256":"x","createdAt":1,"updatedAt":1,"approval":"draft"});
        hub.store.kv_set(&key, &artifact.to_string()).unwrap();
        call(&hub, "setCollection", &json!({"botId":"bot","name":"Brand", "artifactIds":[id]})).unwrap();
        let created = call(
            &hub,
            "setCollection",
            &json!({"botId":"bot","name":"Ready | tag:Brand state:approved kind:page", "artifactIds":[]}),
        )
        .unwrap();
        assert_eq!(created["collections"][0]["artifactIds"], json!([]));
        artifact["approval"] = json!("approved");
        hub.store.kv_set(&key, &artifact.to_string()).unwrap();
        let refreshed = call(&hub, "collections", &json!({"botId":"bot"})).unwrap();
        assert_eq!(refreshed["collections"][0]["artifactIds"], json!([id]));
        assert!(call(&hub, "setCollection", &json!({"botId":"bot","name":"Ready", "artifactIds":[id]})).is_err());
        call(&hub, "setCollection", &json!({"botId":"bot","name":"Brand", "artifactIds":[]})).unwrap();
        assert_eq!(
            call(&hub, "collections", &json!({"botId":"bot"})).unwrap()["collections"][0]["artifactIds"],
            json!([])
        );
        call(&hub, "setCollection", &json!({"botId":"bot","name":"Ready", "artifactIds":[]})).unwrap();
        assert!(list(&hub.store, "bot").is_empty());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn an_unreadable_list_reads_as_empty() {
        let (hub, dir) = fixture();
        hub.store.kv_set(&key("bot"), "not json").unwrap();
        assert!(list(&hub.store, "bot").is_empty());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
