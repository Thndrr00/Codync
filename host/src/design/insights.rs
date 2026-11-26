//! Design insights: what this computer's visual work adds up to (`designInsights`). It aggregates
//! what the host already keeps — the artifacts each bot published and the design quota counters —
//! so a client can show a small dashboard without a table of its own. Nothing here writes, syncs or
//! reaches the cloud, and an older host without the method simply answers an unknown method.

use crate::chat::artifacts::{self, Approval, ArtifactKind};
use crate::store::Store;
use anyhow::{Result, bail, ensure};
use serde_json::{Value, json};
use std::collections::HashMap;

pub const METHODS: &[&str] = &["designInsights"];

/// `designInsights {botId?}` → the totals for this computer, or for one bot when `botId` names it.
/// Artifact counts, review state and the systems and templates it follows come from the artifacts'
/// saved metadata; `exports` and `images` sum the quota counters (exports are the computer's, so a
/// `botId` narrows the images but not the exports). `averageHoursToFirstArtifact` is the mean wait from
/// a bot's creation to its first artifact, over the bots that published one; null before any did.
pub fn call(store: &Store, method: &str, b: &Value) -> Result<Value> {
    if method != "designInsights" {
        bail!("unknown design insight method {method}");
    }
    let requested = b["botId"].as_str().map(str::trim).filter(|id| !id.is_empty());
    // Each owner with when its bot was created, for the wait to its first artifact.
    let owners: Vec<(String, i64)> = match requested {
        Some(bot) => {
            let row = store.bot(bot)?;
            ensure!(row.as_ref().is_some_and(|row| !row.deleted), "unknown bot");
            vec![(bot.to_owned(), row.map_or(0, |row| row.config.created_at))]
        }
        None => store
            .bots()?
            .into_iter()
            .filter(|row| !row.deleted)
            .map(|row| (row.config.id, row.config.created_at))
            .collect(),
    };

    let mut artifacts = 0u64;
    let mut decks = 0u64;
    let mut reviews_waiting = 0u64;
    let mut last_published: Option<i64> = None;
    let mut first_artifact: HashMap<String, i64> = HashMap::new();
    let mut systems: HashMap<String, u64> = HashMap::new();
    let mut templates: HashMap<String, u64> = HashMap::new();
    for (owner, _) in &owners {
        for artifact in
            artifacts::list(store, owner).into_iter().filter(super::super::chat::artifacts::Artifact::is_public)
        {
            artifacts += 1;
            let first = first_artifact.entry(owner.clone()).or_insert(artifact.created_at);
            *first = (*first).min(artifact.created_at);
            if artifact.kind == ArtifactKind::Deck {
                decks += 1;
            }
            if artifact.approval != Approval::Approved {
                reviews_waiting += 1;
            }
            let at = match &artifact.provenance {
                Some(provenance) => {
                    if let Some(name) = provenance.design_system.as_deref().map(str::trim).filter(|n| !n.is_empty()) {
                        *systems.entry(system_id(store, name)).or_default() += 1;
                    }
                    if let Some(name) = provenance.template.as_deref().map(str::trim).filter(|n| !n.is_empty()) {
                        *templates.entry(template_id(name)).or_default() += 1;
                    }
                    provenance.at
                }
                None => artifact.updated_at,
            };
            last_published = Some(last_published.map_or(at, |last| last.max(at)));
        }
    }

    // Image keys end with their bot's id; exports name no bot, so they stay the computer's.
    let (images, exports) = crate::design_quotas::totals(store, requested);
    Ok(json!({
        "artifacts": artifacts,
        "decks": decks,
        "exports": exports,
        "images": images,
        "reviewsWaiting": reviews_waiting,
        "mostUsedSystems": most_used(systems),
        "mostUsedTemplates": most_used(templates),
        "lastPublishedAt": last_published,
        "averageHoursToFirstArtifact": average_wait(&owners, &first_artifact),
    }))
}

/// The mean hours from a bot's creation to its first artifact, over the bots created after the epoch
/// whose first artifact came after them (a bot renamed or imported keeps its creation time; a clock that
/// went backwards is left out rather than counted as a negative wait). `None` before any artifact exists.
#[allow(clippy::cast_precision_loss, reason = "hours are read by a person, not summed at exact precision")]
fn average_wait(owners: &[(String, i64)], first: &HashMap<String, i64>) -> Option<f64> {
    let mut waits: Vec<f64> = Vec::new();
    for (owner, created) in owners {
        let Some(at) = first.get(owner) else { continue };
        if *created <= 0 || *at < *created {
            continue;
        }
        waits.push((*at - *created) as f64 / 3_600_000.0);
    }
    if waits.is_empty() {
        return None;
    }
    let mean = waits.iter().sum::<f64>() / waits.len() as f64;
    Some((mean * 10.0).round() / 10.0)
}

/// A system's id from the name an artifact recorded at publish, falling back to the name itself.
fn system_id(store: &Store, name: &str) -> String {
    if let Some(system) = crate::design::SYSTEMS.iter().find(|system| system.name == name) {
        return system.id.to_owned();
    }
    if let Some(imported) = crate::design::custom::list(store).into_iter().find(|system| system.name == name) {
        return imported.id;
    }
    name.to_owned()
}

/// A template's id from its name, falling back to the name itself.
fn template_id(name: &str) -> String {
    crate::design::TEMPLATES
        .iter()
        .find(|template| template.name == name)
        .map_or_else(|| name.to_owned(), |template| template.id.to_owned())
}

/// `[{id, count}]`, most used first and the id breaking a tie.
fn most_used(counts: HashMap<String, u64>) -> Vec<Value> {
    let mut listed: Vec<(String, u64)> = counts.into_iter().collect();
    listed.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    listed.into_iter().map(|(id, count)| json!({"id": id, "count": count})).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::BotConfig;

    /// An artifact's saved details, as the chat module reads them back.
    fn save_artifact(store: &Store, bot: &str, id: &str, kind: &str, approval: &str, at: i64, system: &str) {
        let saved = json!({
            "id": id,
            "botId": bot,
            "title": "Report",
            "size": 10,
            "sha256": "0",
            "createdAt": at,
            "updatedAt": at,
            "kind": kind,
            "approval": approval,
            "provenance": {"designSystem": system, "template": "Landing page", "at": at},
        });
        store.kv_set(&format!("artifact.{bot}.{id}"), &saved.to_string()).expect("artifact");
    }

    fn bot(store: &Store, id: &str) {
        bot_since(store, id, 0);
    }

    fn bot_since(store: &Store, id: &str, created_at: i64) {
        let cfg: BotConfig =
            serde_json::from_value(json!({"id": id, "name": "Writer", "cwd": "/tmp", "createdAt": created_at}))
                .expect("a bot");
        store.save_bot(&cfg).expect("saved bot");
    }

    #[test]
    fn the_insights_add_up_the_artifacts_and_the_quota_counters() {
        let store = crate::store::tests::temp_store();
        bot(&store, "b1");
        bot(&store, "b2");
        save_artifact(
            &store,
            "b1",
            "11111111-1111-4111-8111-111111111111",
            "deck",
            "in_review",
            1_000,
            "Neutral Modern",
        );
        save_artifact(&store, "b2", "22222222-2222-4222-8222-222222222222", "page", "approved", 2_000, "Terminal");
        store.kv_set("design.usage.images.2026-01-01.b1", "2").unwrap();
        store.kv_set("design.usage.images.2026-01-01.b2", "3").unwrap();
        store.kv_set("design.usage.exports.2026-01-01", "7").unwrap();

        let all = call(&store, "designInsights", &json!({})).expect("insights");
        assert_eq!(all["artifacts"], 2);
        assert_eq!(all["decks"], 1);
        assert_eq!(all["images"], 5);
        assert_eq!(all["exports"], 7);
        assert_eq!(all["reviewsWaiting"], 1);
        assert_eq!(all["lastPublishedAt"], 2_000);
        assert_eq!(all["mostUsedTemplates"], json!([{"id": "landing", "count": 2}]));
        let systems = all["mostUsedSystems"].as_array().expect("systems");
        assert_eq!(systems.len(), 2);
        assert_eq!(systems[0], json!({"id": "neutral", "count": 1}));
        assert_eq!(systems[1], json!({"id": "terminal", "count": 1}));

        let one = call(&store, "designInsights", &json!({"botId": "b1"})).expect("insights");
        assert_eq!(one["artifacts"], 1);
        assert_eq!(one["decks"], 1);
        assert_eq!(one["images"], 2);
        assert_eq!(one["exports"], 7, "exports are the computer's, not one bot's");
        assert_eq!(one["reviewsWaiting"], 1);
        assert_eq!(one["lastPublishedAt"], 1_000);
        assert!(call(&store, "designInsights", &json!({"botId": "ghost"})).is_err());
    }

    #[test]
    fn a_computer_with_no_artifacts_reports_empty_totals_and_no_publish_time() {
        let store = crate::store::tests::temp_store();
        let answer = call(&store, "designInsights", &json!({})).expect("insights");
        assert_eq!(answer["artifacts"], 0);
        assert_eq!(answer["decks"], 0);
        assert_eq!(answer["reviewsWaiting"], 0);
        assert_eq!(answer["mostUsedSystems"], json!([]));
        assert_eq!(answer["mostUsedTemplates"], json!([]));
        assert!(answer["lastPublishedAt"].is_null());
        assert!(answer["averageHoursToFirstArtifact"].is_null());
    }

    #[test]
    fn the_wait_to_a_bot_first_artifact_is_averaged_across_bots() {
        let store = crate::store::tests::temp_store();
        const HOUR: i64 = 3_600_000;
        bot_since(&store, "b1", 1_000_000);
        bot_since(&store, "b2", 2_000_000);
        bot_since(&store, "b3", 3_000_000);
        save_artifact(
            &store,
            "b1",
            "11111111-1111-4111-8111-111111111111",
            "page",
            "approved",
            1_000_000 + 2 * HOUR,
            "Neutral Modern",
        );
        save_artifact(
            &store,
            "b1",
            "22222222-2222-4222-8222-222222222222",
            "page",
            "approved",
            1_000_000 + 6 * HOUR,
            "Neutral Modern",
        );
        save_artifact(
            &store,
            "b2",
            "33333333-3333-4333-8333-333333333333",
            "page",
            "approved",
            2_000_000 + 4 * HOUR,
            "Neutral Modern",
        );

        let all = call(&store, "designInsights", &json!({})).expect("insights");
        assert_eq!(all["averageHoursToFirstArtifact"], 3.0, "2 h for b1 and 4 h for b2; b3 never published");
        let one = call(&store, "designInsights", &json!({"botId": "b1"})).expect("insights");
        assert_eq!(one["averageHoursToFirstArtifact"], 2.0, "the first artifact counts, not the latest");
    }

    #[test]
    fn a_bot_created_after_its_artifacts_or_when_unknown_is_left_out() {
        let store = crate::store::tests::temp_store();
        bot_since(&store, "b1", 5_000);
        save_artifact(
            &store,
            "b1",
            "44444444-4444-4444-8444-444444444444",
            "page",
            "approved",
            1_000,
            "Neutral Modern",
        );
        let answer = call(&store, "designInsights", &json!({})).expect("insights");
        assert!(answer["averageHoursToFirstArtifact"].is_null(), "a creation time after the artifact can't be a wait");
    }
}
