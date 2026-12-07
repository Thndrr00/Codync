//! Design activity: a bounded ring of what happened to a project and the artifacts its bots published
//! (`designActivity`). It records a share, a publish, an approval, a comment and a version restore with who
//! did it and when, so a client can show a project's recent history. Nothing here syncs or reaches the
//! cloud: the ring lives in this host's kv store, newest 200 entries, oldest dropped first.

use crate::store::{Store, now_ms};
use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub const METHODS: &[&str] = &["designActivity"];

/// The most entries the ring keeps; a new one pushes the oldest out.
pub const MAX: usize = 200;
/// How many entries a read returns when it names no limit.
const DEFAULT_LIMIT: usize = 50;
const KEY: &str = "design.activity";

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Share,
    Publish,
    Approval,
    Comment,
    Restore,
}

/// One thing that happened, what it touched, who did it and when.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Activity {
    pub kind: Kind,
    /// The bot whose work it was, or "You" for something the person did.
    pub actor: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bot_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub artifact_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_id: Option<String>,
    /// What the person said with an approval or a change request (`setArtifactApproval`'s `note`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// When it happened (epoch ms).
    pub at: i64,
}

impl Activity {
    fn new(kind: Kind, actor: &str) -> Self {
        Self {
            kind,
            actor: actor.to_owned(),
            bot_id: None,
            artifact_id: None,
            title: None,
            project_id: None,
            note: None,
            at: now_ms(),
        }
    }

    /// The project a bot's visual work follows, when it names one.
    fn project_of(store: &Store, bot: &str) -> Option<String> {
        let row = store.bot(bot).ok().flatten()?;
        row.config.design_project.map(|id| id.trim().to_owned()).filter(|id| !id.is_empty())
    }
}

/// Appends an entry, dropping the oldest once the ring is full. An unreadable ring is an error:
/// appending to an empty one would write over every entry it holds.
pub fn record(store: &Store, entry: Activity) -> Result<()> {
    let mut entries = ring(store)?;
    entries.push(entry);
    if entries.len() > MAX {
        let excess = entries.len() - MAX;
        entries.drain(0..excess);
    }
    store.kv_set(KEY, &serde_json::to_string(&entries)?)
}

/// Records something a bot did to one of its artifacts.
pub fn record_artifact(store: &Store, kind: Kind, actor: &str, bot: &str, id: &str, title: &str) -> Result<()> {
    record_artifact_with_note(store, kind, actor, bot, id, title, None)
}

/// Records something a bot did to one of its artifacts, with the note the person left with an approval or a change
/// request. A note with a comment is the comment's text; anything else passes `None`.
#[allow(clippy::too_many_arguments)]
pub fn record_artifact_with_note(
    store: &Store,
    kind: Kind,
    actor: &str,
    bot: &str,
    id: &str,
    title: &str,
    note: Option<&str>,
) -> Result<()> {
    let mut entry = Activity::new(kind, actor);
    entry.bot_id = Some(bot.to_owned());
    entry.artifact_id = Some(id.to_owned());
    entry.title = Some(title.to_owned());
    entry.project_id = Activity::project_of(store, bot);
    entry.note = note.map(str::trim).filter(|note| !note.is_empty()).map(str::to_owned);
    record(store, entry)
}

/// Records a project being shared or changed.
pub fn record_share(store: &Store, actor: &str, project: &crate::design::projects::Project) -> Result<()> {
    let mut entry = Activity::new(Kind::Share, actor);
    entry.project_id = Some(project.id.clone());
    entry.title = Some(project.name.clone());
    record(store, entry)
}

/// The ring, oldest first. An unreadable record is an error, never an empty ring.
fn ring(store: &Store) -> Result<Vec<Activity>> {
    match store.kv_read(KEY)? {
        Some(saved) if !saved.trim().is_empty() => Ok(serde_json::from_str(&saved)?),
        _ => Ok(Vec::new()),
    }
}

/// `designActivity {projectId?, limit?}`: the newest entries first, narrowed to one project when named.
pub fn call(store: &Store, method: &str, b: &Value) -> Result<Value> {
    if method != "designActivity" {
        bail!("unknown design activity method {method}");
    }
    let project = b["projectId"].as_str().map(str::trim).filter(|id| !id.is_empty());
    let limit = b["limit"].as_u64().map_or(DEFAULT_LIMIT, |limit| usize::try_from(limit).unwrap_or(MAX).clamp(1, MAX));
    let activity: Vec<Activity> = ring(store)?
        .into_iter()
        .rev()
        .filter(|entry| project.is_none_or(|id| entry.project_id.as_deref() == Some(id)))
        .take(limit)
        .collect();
    Ok(json!({"activity": activity}))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(n: usize) -> Activity {
        let mut entry = Activity::new(Kind::Publish, "Mika");
        entry.artifact_id = Some(format!("a{n}"));
        entry
    }

    #[test]
    fn the_ring_keeps_the_newest_two_hundred() {
        let store = crate::store::tests::temp_store();
        for n in 0..MAX + 5 {
            record(&store, entry(n)).expect("recorded");
        }
        let kept = ring(&store).expect("ring");
        assert_eq!(kept.len(), MAX);
        assert_eq!(
            kept.first().map(|entry| entry.artifact_id.clone()),
            Some(Some("a5".to_string())),
            "the first five went"
        );
        assert_eq!(kept.last().map(|entry| entry.artifact_id.clone()), Some(Some(format!("a{}", MAX + 4))));
        let listed = call(&store, "designActivity", &json!({"limit": 3})).expect("listed");
        assert_eq!(listed["activity"].as_array().map(Vec::len), Some(3));
        assert_eq!(listed["activity"][0]["artifactId"], format!("a{}", MAX + 4));
    }

    #[test]
    fn an_unreadable_ring_is_not_replaced_by_one_new_entry() {
        let store = crate::store::tests::temp_store();
        store.kv_set(KEY, "[not activity").expect("write");
        assert!(record(&store, entry(1)).is_err(), "a write must not replace a ring it can't read");
        assert_eq!(store.kv_get(KEY).as_deref(), Some("[not activity"), "the old value is untouched");
        assert!(call(&store, "designActivity", &json!({})).is_err(), "a read says so instead of showing nothing");
    }

    #[test]
    fn a_read_can_narrow_to_one_project_and_never_goes_past_the_ring() {
        let store = crate::store::tests::temp_store();
        let mut shared = Activity::new(Kind::Share, "You");
        shared.project_id = Some("acme".into());
        record(&store, shared).expect("recorded");
        let mut published = Activity::new(Kind::Publish, "Mika");
        published.project_id = Some("beta".into());
        record(&store, published).expect("recorded");
        let acme = call(&store, "designActivity", &json!({"projectId": "acme"})).expect("listed");
        assert_eq!(acme["activity"].as_array().map(Vec::len), Some(1));
        assert_eq!(acme["activity"][0]["kind"], "share");
        let all = call(&store, "designActivity", &json!({"limit": MAX + 50})).expect("listed");
        assert_eq!(all["activity"].as_array().map(Vec::len), Some(2));
        assert_eq!(all["activity"][0]["kind"], "publish", "newest first");
    }
}
