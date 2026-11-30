//! Public artifact links ("Anyone with the link"): a published artifact is uploaded once to the Codync
//! cloud as an immutable HTML snapshot, and the cloud serves it from an HTTPS URL with an HMAC token.
//!
//! The host keeps only what it needs to show and revoke the link: its id, bot, artifact, capability URL
//! (which contains the token), when it expires and whether it was revoked. The cloud keeps the bytes in
//! R2 and the link's expiry/revocation in D1. Revoking, or deleting the artifact, removes both.
//!
//! The link is a snapshot: publishing a new version does not change an existing public link. Create a
//! new one for the new version.

use crate::chat::artifacts;
use crate::hub::Hub;
use crate::store::{Store, now_ms};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::sync::Arc;

/// How long a link works when the caller names no `days`.
const DEFAULT_DAYS: u32 = 7;
/// The longest link worth making: a year.
const MAX_DAYS: u32 = 365;
/// One artifact keeps this many live public links at once.
const MAX_ACTIVE_LINKS: usize = 10;
/// The cloud's public snapshot cap, whatever this computer's design quota allows.
const MAX_PUBLIC_BYTES: u64 = 5 * 1024 * 1024;
/// Local records live apart from `artifact.` so artifact scans never read them.
const KEY_PREFIX: &str = "share.artifact.";
/// Link ids a deleted bot left for the next cloud state pull to revoke.
const REVOKE_QUEUE: &str = "share.artifact.revokes";
/// How many queued revocations one pull takes on, so a long queue never holds the relay.
const REVOCATIONS_PER_PULL: usize = 5;

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ArtifactLink {
    pub(crate) id: String,
    pub(crate) bot_id: String,
    pub(crate) artifact_id: String,
    /// The public capability URL. It carries the token, so it is only returned while the link is active.
    pub(crate) url: String,
    /// The link's HMAC token, kept with its URL in this computer's kv; it is never a field on the wire.
    pub(crate) token: String,
    /// The SHA-256 of the HTML snapshot the cloud serves.
    pub(crate) sha256: String,
    pub(crate) created_at: i64,
    pub(crate) expires_at: i64,
    #[serde(default)]
    pub(crate) revoked_at: Option<i64>,
}

fn key(bot: &str, artifact: &str, id: &str) -> String {
    format!("{KEY_PREFIX}{bot}.{artifact}.{id}")
}

/// The link `id` of one artifact, when this computer saved it.
fn find(store: &Store, bot: &str, artifact: &str, id: &str) -> Option<ArtifactLink> {
    store
        .kv_get(&key(bot, artifact, id))
        .and_then(|saved| serde_json::from_str(&saved).ok())
        .filter(|link: &ArtifactLink| link.bot_id == bot && link.artifact_id == artifact)
}

/// Every link saved for one artifact, newest first.
fn saved(store: &Store, bot: &str, artifact: &str) -> Vec<ArtifactLink> {
    let prefix = format!("{KEY_PREFIX}{bot}.{artifact}.");
    let mut links: Vec<ArtifactLink> = store
        .kv_prefix(&prefix)
        .into_iter()
        .filter_map(|k| serde_json::from_str(&store.kv_get(&k)?).ok())
        .filter(|link: &ArtifactLink| link.bot_id == bot && link.artifact_id == artifact)
        .collect();
    links.sort_by_key(|link| std::cmp::Reverse(link.created_at));
    links
}

fn put(store: &Store, link: &ArtifactLink) -> Result<()> {
    store.kv_set(&key(&link.bot_id, &link.artifact_id, &link.id), &serde_json::to_string(link)?)
}

/// `active`, `expired` or `revoked`: what the apps show for one link.
fn state(link: &ArtifactLink, now: i64) -> &'static str {
    if link.revoked_at.is_some() {
        "revoked"
    } else if now >= link.expires_at {
        "expired"
    } else {
        "active"
    }
}

/// A link as the apps read it: no token field, and the capability URL only while it works.
fn view(link: &ArtifactLink, now: i64) -> Value {
    let state = state(link, now);
    let mut value = json!({
        "id": link.id,
        "createdAt": link.created_at,
        "expiresAt": link.expires_at,
        "state": state,
    });
    if state == "active" {
        value["url"] = link.url.clone().into();
    }
    value
}

/// `days` for `publishArtifactLink`: seven when left out, otherwise 1–365 whole days.
fn days(b: &Value) -> Result<u32> {
    let Some(value) = b.get("days").filter(|value| !value.is_null()) else { return Ok(DEFAULT_DAYS) };
    let days = value.as_u64().context("`days` must be a whole number")?;
    let days = u32::try_from(days).context("`days` is too large")?;
    ensure!((1..=MAX_DAYS).contains(&days), "days must be between 1 and {MAX_DAYS}");
    Ok(days)
}

/// `artifactLinks {botId, artifactId}` → `{links}`: this artifact's links, newest first. Each is
/// `{id, createdAt, expiresAt, state}` and, while active, its `url`. No token field or signing key
/// appears on the wire: the active URL is the capability.
pub fn list(store: &Store, bot: &str, artifact: &str) -> Value {
    let now = now_ms();
    let links: Vec<Value> = saved(store, bot, artifact).iter().map(|link| view(link, now)).collect();
    json!({"links": links})
}

/// `publishArtifactLink {botId, artifactId, days?}` → `{url, id, expiresAt}`: uploads the version
/// shown now to the Codync cloud, which serves it publicly until it expires or is revoked.
pub async fn publish(hub: &Arc<Hub>, bot: &str, artifact: &artifacts::Artifact, b: &Value) -> Result<Value> {
    ensure!(artifact.is_public(), "artifact is not yet published");
    artifact.ensure_approved()?;
    ensure!(!artifact.is_expired(), "{}", artifacts::EXPIRED_SENTENCE);
    crate::design_roles::check_artifact(&hub.store, bot, artifact, crate::design_roles::Action::Share)?;
    let days = days(b)?;
    let live = saved(&hub.store, bot, &artifact.id).iter().filter(|link| state(link, now_ms()) == "active").count();
    ensure!(
        live < MAX_ACTIVE_LINKS,
        "This artifact already has {MAX_ACTIVE_LINKS} public links; revoke one before creating another."
    );
    ensure!(artifact.size <= MAX_PUBLIC_BYTES, "A public link can share at most 5 MiB; this artifact is larger.");
    let path = artifacts::html_path(bot, &artifact.id)?;
    let html = tokio::task::spawn_blocking(move || std::fs::read(&path))
        .await
        .context("reading the artifact")?
        .context("reading the artifact")?;
    ensure!(u64::try_from(html.len())? == artifact.size, "the artifact is missing or damaged");
    let id = uuid::Uuid::new_v4().to_string();
    let answer =
        crate::remote::cloud::publish_artifact_link(hub, &id, &artifact.id, days, &artifact.sha256, html).await?;
    let url =
        answer["url"].as_str().filter(|url| !url.is_empty()).context("the cloud returned no link URL")?.to_owned();
    ensure!(url.starts_with("https://") || url.starts_with("http://"), "the cloud returned an invalid link URL");
    let token = answer["token"]
        .as_str()
        .filter(|token| !token.is_empty())
        .context("the cloud returned no link token")?
        .to_owned();
    ensure!(answer["id"].as_str() == Some(id.as_str()), "the cloud named a different link");
    let expires_at = answer["expiresAt"].as_i64().context("the cloud returned no expiry")?;
    let link = ArtifactLink {
        id: id.clone(),
        bot_id: bot.to_owned(),
        artifact_id: artifact.id.clone(),
        url: url.clone(),
        token,
        sha256: artifact.sha256.clone(),
        created_at: now_ms(),
        expires_at,
        revoked_at: None,
    };
    if let Err(error) = put(&hub.store, &link) {
        // The uploaded snapshot has no local record to revoke it through later: take it down now.
        let _ = crate::remote::cloud::revoke_artifact_link(hub, &id).await;
        return Err(error);
    }
    Ok(json!({"url": url, "id": id, "expiresAt": expires_at}))
}

/// `revokeArtifactLink {botId, artifactId, linkId}` → `{revoked: true, id}`: removes the cloud's
/// object and marks the saved link revoked, so the URL stops working at once.
pub async fn revoke(hub: &Arc<Hub>, bot: &str, artifact: &str, b: &Value) -> Result<Value> {
    let id = b["linkId"].as_str().map(str::trim).filter(|id| !id.is_empty()).context("`linkId` is required")?;
    let mut link = find(&hub.store, bot, artifact, id).context("unknown link")?;
    if link.revoked_at.is_none() {
        crate::remote::cloud::revoke_artifact_link(hub, &link.id).await.with_context(
            || "the cloud couldn't revoke this link, so it is still public; try again when this computer is connected",
        )?;
        link.revoked_at = Some(now_ms());
        put(&hub.store, &link)?;
    }
    Ok(json!({"revoked": true, "id": link.id}))
}

/// Revokes and forgets every public link an artifact has, before the artifact itself goes. A link the
/// cloud can't revoke keeps the artifact: deleting it would leave an unreachable public copy behind.
pub async fn revoke_all(hub: &Arc<Hub>, bot: &str, artifact: &str) -> Result<()> {
    let links = saved(&hub.store, bot, artifact);
    for mut link in links.iter().cloned() {
        if link.revoked_at.is_none() {
            crate::remote::cloud::revoke_artifact_link(hub, &link.id).await.with_context(|| {
                format!(
                    "the cloud couldn't revoke public link {}; the artifact was kept so it can be revoked later",
                    link.id
                )
            })?;
            link.revoked_at = Some(now_ms());
            put(&hub.store, &link)?;
        }
    }
    for link in &links {
        hub.store.kv_delete(&key(bot, artifact, &link.id))?;
    }
    Ok(())
}

/// Revokes every link a bot has, in one pass, before its records go. A failure stops the pass and
/// leaves the rest for `queue_for_bot` and the next cloud pull.
pub async fn revoke_bot(hub: &Hub, bot: &str) -> Result<()> {
    for key in hub.store.kv_prefix(&format!("{KEY_PREFIX}{bot}.")) {
        let Some(mut link) = hub.store.kv_get(&key).and_then(|saved| serde_json::from_str::<ArtifactLink>(&saved).ok())
        else {
            continue;
        };
        if link.bot_id == bot && link.revoked_at.is_none() {
            crate::remote::cloud::revoke_artifact_link(hub, &link.id).await?;
            link.revoked_at = Some(now_ms());
            put(&hub.store, &link)?;
        }
    }
    Ok(())
}

fn queued(store: &Store) -> Vec<String> {
    store.kv_get(REVOKE_QUEUE).and_then(|saved| serde_json::from_str(&saved).ok()).unwrap_or_default()
}

fn save_queue(store: &Store, ids: &[String]) -> Result<()> {
    if ids.is_empty() {
        store.kv_delete(REVOKE_QUEUE)
    } else {
        store.kv_set(REVOKE_QUEUE, &serde_json::to_string(ids)?)
    }
}

/// Queues every live link a bot still has before the bot's records go. The host is deleting the
/// bot's artifacts too, so a link that can't be revoked now is revoked on the next cloud pull
/// (`flush_revokes`) instead of staying public until its own expiry.
pub fn queue_for_bot(store: &Store, bot: &str) -> Result<()> {
    let mut ids = queued(store);
    for key in store.kv_prefix(&format!("{KEY_PREFIX}{bot}.")) {
        let Some(link) = store.kv_get(&key).and_then(|saved| serde_json::from_str::<ArtifactLink>(&saved).ok()) else {
            continue;
        };
        if link.bot_id == bot && link.revoked_at.is_none() && !ids.contains(&link.id) {
            ids.push(link.id);
        }
    }
    save_queue(store, &ids)
}

/// Revokes the links a deleted bot queued, a bounded batch per cloud state pull. A failure stays
/// queued for the next pull; the link's cloud record is the only thing that can still open it.
pub async fn flush_revokes(hub: &Hub) {
    let mut ids = queued(&hub.store);
    if ids.is_empty() {
        return;
    }
    let take = ids.len().min(REVOCATIONS_PER_PULL);
    let rest = ids.split_off(take);
    let mut remaining = Vec::new();
    for id in ids {
        if let Err(error) = crate::remote::cloud::revoke_artifact_link(hub, &id).await {
            tracing::warn!(
                link = id.as_str(),
                error = format!("{error:#}"),
                "couldn't revoke a deleted bot's public link"
            );
            remaining.push(id);
        }
    }
    remaining.extend(rest);
    if let Err(error) = save_queue(&hub.store, &remaining) {
        tracing::warn!(error = format!("{error:#}"), "couldn't save the public link revoke queue");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::Store;

    fn link(id: &str, created_at: i64, expires_at: i64) -> ArtifactLink {
        ArtifactLink {
            id: id.into(),
            bot_id: "b1".into(),
            artifact_id: "a1".into(),
            url: format!("https://api.example.test/v1/share/{id}?t=secret-token-{id}"),
            token: format!("secret-token-{id}"),
            sha256: "0".repeat(64),
            created_at,
            expires_at,
            revoked_at: None,
        }
    }

    #[test]
    fn a_list_names_active_expired_and_revoked_links_without_tokens() {
        let store = Store::open(std::path::Path::new(":memory:")).expect("store");
        let now = now_ms();
        put(&store, &link("live", 1, now + 60_000)).expect("live");
        put(&store, &link("old", 2, now - 1)).expect("old");
        let mut revoked = link("gone", 3, now + 60_000);
        revoked.revoked_at = Some(now);
        put(&store, &revoked).expect("revoked");

        let answer = list(&store, "b1", "a1");
        let links = answer["links"].as_array().expect("links");
        assert_eq!(links.len(), 3);
        let by_id = |id: &str| links.iter().find(|link| link["id"].as_str() == Some(id)).expect("a link");
        assert_eq!(by_id("live")["state"].as_str(), Some("active"));
        assert_eq!(by_id("live")["url"].as_str(), Some("https://api.example.test/v1/share/live?t=secret-token-live"));
        assert_eq!(by_id("old")["state"].as_str(), Some("expired"));
        assert!(by_id("old").get("url").is_none(), "an expired link doesn't hand out its token");
        assert_eq!(by_id("gone")["state"].as_str(), Some("revoked"));
        assert!(by_id("gone").get("url").is_none(), "a revoked link doesn't hand out its token");
        assert!(links.iter().all(|link| link.get("token").is_none()), "the list has no token field: {answer}");
    }

    #[test]
    fn links_are_kept_per_artifact_and_newest_first() {
        let store = Store::open(std::path::Path::new(":memory:")).expect("store");
        let now = now_ms();
        put(&store, &link("first", 1, now + 60_000)).expect("first");
        put(&store, &link("second", 2, now + 60_000)).expect("second");
        let mut other = link("other", 3, now + 60_000);
        other.artifact_id = "a2".into();
        put(&store, &other).expect("other");

        let links = list(&store, "b1", "a1")["links"].as_array().cloned().expect("links");
        assert_eq!(links.iter().map(|link| link["id"].as_str().unwrap()).collect::<Vec<_>>(), vec!["second", "first"]);
        assert_eq!(list(&store, "b1", "a2")["links"].as_array().expect("links").len(), 1);
        assert_eq!(list(&store, "b1", "missing")["links"].as_array().expect("links").len(), 0);
    }

    #[test]
    fn deleting_a_bot_queues_only_its_live_links() {
        let store = Store::open(std::path::Path::new(":memory:")).expect("store");
        let now = now_ms();
        put(&store, &link("live", 1, now + 60_000)).expect("live");
        let mut revoked = link("gone", 2, now + 60_000);
        revoked.revoked_at = Some(now);
        put(&store, &revoked).expect("revoked");
        queue_for_bot(&store, "b1").expect("queue");
        assert_eq!(queued(&store), vec!["live".to_string()]);
    }

    #[test]
    fn days_defaults_to_a_week_and_stays_within_a_year() {
        assert_eq!(days(&json!({})).expect("default"), DEFAULT_DAYS);
        assert_eq!(days(&json!({"days": null})).expect("null"), DEFAULT_DAYS);
        assert_eq!(days(&json!({"days": 30})).expect("30 days"), 30);
        assert!(days(&json!({"days": 0})).is_err());
        assert!(days(&json!({"days": MAX_DAYS + 1})).is_err());
        assert!(days(&json!({"days": 1.5})).is_err());
    }
}
