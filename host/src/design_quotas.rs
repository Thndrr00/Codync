//! The design quotas this computer sets: how large an artifact may be, and how many images and
//! artifact exports a day may make. The settings live in kv as `design.quotas`; the counters are
//! kv values keyed by the local day (`design.usage.….<day>…`), so a new day starts them at zero.
//!
//! Enforcement is where the work happens: `chat::artifacts` checks the size before it writes an
//! artifact, `chat::image` counts a generation before it asks the provider, and the artifact export
//! counts before it reads one out. Every refusal is one sentence that names the quota.

use crate::LockExt;
use crate::store::Store;
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::sync::Mutex;

/// Methods this module answers (see `api::dispatch`).
pub const METHODS: &[&str] = &["designQuotas", "setDesignQuotas", "noteExport", "setProjectQuota", "projectQuota"];

const KV: &str = "design.quotas";
const PROJECT_PREFIX: &str = "design.quotas.project.";
pub const DEFAULT_ARTIFACT_MB: u64 = 5;
pub const DEFAULT_IMAGES_PER_DAY: u64 = 50;
pub const DEFAULT_EXPORTS_PER_DAY: u64 = 50;
/// A hand-edited store can't ask for an artifact nobody could open, or a cap with no limit.
pub const MAX_ARTIFACT_MB: u64 = 100;
const MAX_PER_DAY: u64 = 1000;

/// Both counters read and write through this: two turns of one bot can ask at once.
static COUNTERS: Mutex<()> = Mutex::new(());

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct Quotas {
    /// Largest artifact a publish may write, in MiB.
    pub artifact_mb: u64,
    /// Image generations one bot may ask for in a day.
    pub images_per_day: u64,
    /// Artifact exports this computer may make in a day.
    pub exports_per_day: u64,
}

impl Default for Quotas {
    fn default() -> Self {
        Self {
            artifact_mb: DEFAULT_ARTIFACT_MB,
            images_per_day: DEFAULT_IMAGES_PER_DAY,
            exports_per_day: DEFAULT_EXPORTS_PER_DAY,
        }
    }
}

impl Quotas {
    fn sane(self) -> Self {
        Self {
            artifact_mb: self.artifact_mb.clamp(1, MAX_ARTIFACT_MB),
            images_per_day: self.images_per_day.min(MAX_PER_DAY),
            exports_per_day: self.exports_per_day.min(MAX_PER_DAY),
        }
    }
}

/// One design project's own daily caps. A field left out means the project has no cap of its own
/// there, and the computer's quota still applies.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct ProjectQuota {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exports_per_day: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub images_per_day: Option<u64>,
}

fn project_key(project: &str) -> String {
    format!("{PROJECT_PREFIX}{project}")
}

/// One project's caps, when it has any.
pub fn project_quota(store: &Store, project: &str) -> Option<ProjectQuota> {
    store.kv_get(&project_key(project)).and_then(|saved| serde_json::from_str(&saved).ok())
}

/// The project a bot publishes and exports for, when it names one.
pub fn project_of(store: &Store, bot: &str) -> Option<String> {
    store
        .bot(bot)
        .ok()
        .flatten()
        .and_then(|row| row.config.design_project)
        .map(|project| project.trim().to_owned())
        .filter(|project| !project.is_empty())
}

/// A project id an app may set a quota on: the same shape `designProjectRole` accepts.
fn checked_project(project: &str) -> Result<String> {
    let project = project.trim();
    ensure!(!project.is_empty(), "`projectId` is required");
    ensure!(project.chars().count() <= 128, "a project id is at most 128 characters");
    ensure!(!project.chars().any(char::is_control), "a project id can't hold control characters");
    Ok(project.to_owned())
}

/// A project's daily cap, refused when it is above what a hand-edited store could ask for.
fn project_number(b: &Value, key: &str) -> Result<Option<u64>> {
    let Some(value) = number(b, key)? else { return Ok(None) };
    ensure!(value <= MAX_PER_DAY, "{key} must be 0 to {MAX_PER_DAY}");
    Ok(Some(value))
}

/// `designQuotas` → the settings; `setDesignQuotas {artifactMb?, imagesPerDay?, exportsPerDay?}` →
/// the settings after the change. A field left out keeps its value.
pub fn call(store: &Store, method: &str, b: &Value) -> Result<Value> {
    match method {
        "designQuotas" => Ok(json!(quotas(store))),
        "setDesignQuotas" => {
            let mut next = quotas(store);
            if let Some(mb) = number(b, "artifactMb")? {
                ensure!((1..=MAX_ARTIFACT_MB).contains(&mb), "artifactMb must be 1 to {MAX_ARTIFACT_MB}");
                next.artifact_mb = mb;
            }
            if let Some(images) = number(b, "imagesPerDay")? {
                ensure!(images <= MAX_PER_DAY, "imagesPerDay must be 0 to {MAX_PER_DAY}");
                next.images_per_day = images;
            }
            if let Some(exports) = number(b, "exportsPerDay")? {
                ensure!(exports <= MAX_PER_DAY, "exportsPerDay must be 0 to {MAX_PER_DAY}");
                next.exports_per_day = exports;
            }
            store.kv_set(KV, &serde_json::to_string(&next)?)?;
            Ok(json!(next))
        }
        // An export a client renders itself (the desktop app prints PDFs and PNGs locally): counted
        // where the quota lives, so every client spends the same day's allowance.
        "noteExport" => {
            reserve_export(store, None)?;
            Ok(
                json!({"exportsToday": used(store, &format!("design.usage.exports.{}", today())), "exportsPerDay": quotas(store).exports_per_day}),
            )
        }
        // A project's own caps are checked before the computer's: a busy project can be held back
        // without spending everyone else's day.
        "projectQuota" => {
            let project = checked_project(b["projectId"].as_str().context("`projectId` is required")?)?;
            Ok(json!({"projectId": project, "quota": project_quota(store, &project)}))
        }
        "setProjectQuota" => {
            let project = checked_project(b["projectId"].as_str().context("`projectId` is required")?)?;
            let mut quota = project_quota(store, &project).unwrap_or_default();
            if b.get("exportsPerDay").is_some() {
                quota.exports_per_day = project_number(b, "exportsPerDay")?;
            }
            if b.get("imagesPerDay").is_some() {
                quota.images_per_day = project_number(b, "imagesPerDay")?;
            }
            ensure!(
                quota.exports_per_day.is_some() || quota.images_per_day.is_some(),
                "name exportsPerDay, imagesPerDay, or both"
            );
            store.kv_set(&project_key(&project), &serde_json::to_string(&quota)?)?;
            Ok(json!({"projectId": project, "quota": quota, "quotas": quotas(store)}))
        }
        other => bail!("unknown design quota method {other}"),
    }
}

/// One optional whole number; absent or `null` means "leave it as it is".
fn number(b: &Value, key: &str) -> Result<Option<u64>> {
    match b.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(value) => value.as_u64().map(Some).with_context(|| format!("`{key}` must be a whole number")),
    }
}

/// The saved quotas, with a corrupt value falling back to its default.
pub fn quotas(store: &Store) -> Quotas {
    store.kv_get(KV).and_then(|text| serde_json::from_str::<Quotas>(&text).ok()).unwrap_or_default().sane()
}

/// Largest artifact a publish or a restore may write, in bytes.
pub fn artifact_bytes(store: &Store) -> u64 {
    quotas(store).artifact_mb * 1024 * 1024
}

/// Counts one image generation for `bot` first, so a request the provider refuses still uses one.
/// The bot's design project, when it names one and has a cap, is checked before the computer's.
pub fn reserve_image(store: &Store, bot: &str) -> Result<()> {
    let _counters = COUNTERS.locked();
    let day = today();
    let project = project_of(store, bot);
    if let Some(project) = project.as_deref()
        && let Some(limit) = project_quota(store, project).and_then(|quota| quota.images_per_day)
    {
        let used = project_images_used(store, project, &day);
        ensure!(
            used < limit,
            "The design project {project} has reached its quota for images (up to {limit} a day); it resets tomorrow."
        );
    }
    let limit = quotas(store).images_per_day;
    let key = format!("design.usage.images.{day}.{bot}");
    let used = used(store, &key);
    ensure!(
        used < limit,
        "This bot has reached the design quota for images (up to {limit} a day); it resets tomorrow."
    );
    let next = used + 1;
    store.kv_set(&key, &next.to_string())?;
    Ok(())
}

/// Today's image generations across every bot that names `project`.
fn project_images_used(store: &Store, project: &str, day: &str) -> u64 {
    store
        .bots()
        .unwrap_or_default()
        .into_iter()
        .filter(|row| !row.deleted && row.config.design_project.as_deref().map(str::trim) == Some(project))
        .map(|row| used(store, &format!("design.usage.images.{day}.{}", row.config.id)))
        .sum()
}

/// Counts one artifact export. `project` is the project the artifact belongs to, when it names one:
/// its own cap is checked before the computer's, and its counter is kept beside the global one.
pub fn reserve_export(store: &Store, project: Option<&str>) -> Result<()> {
    let _counters = COUNTERS.locked();
    let day = today();
    let project = project.map(str::trim).filter(|project| !project.is_empty());
    if let Some(project) = project
        && let Some(limit) = project_quota(store, project).and_then(|quota| quota.exports_per_day)
    {
        let used = used(store, &project_exports_key("exports", &day, project));
        ensure!(
            used < limit,
            "The design project {project} has reached its quota for artifact exports (up to {limit} a day); it resets tomorrow."
        );
    }
    let limit = quotas(store).exports_per_day;
    let key = format!("design.usage.exports.{day}");
    let used = used(store, &key);
    ensure!(
        used < limit,
        "This computer has reached the design quota for artifact exports (up to {limit} a day); it resets tomorrow."
    );
    record(store, &key)?;
    if let Some(project) = project {
        record(store, &project_exports_key("exports", &day, project))?;
    }
    Ok(())
}

/// A project counter's key: `design.usage.project.<what>.<day>.<project>`.
fn project_exports_key(what: &str, day: &str, project: &str) -> String {
    format!("design.usage.project.{what}.{day}.{project}")
}

/// What today's counters hold, for `usage` (the settings beside them).
pub fn usage(store: &Store) -> Value {
    let quotas = quotas(store);
    let day = today();
    let images: u64 = store
        .kv_prefix(&format!("design.usage.images.{day}."))
        .iter()
        .filter_map(|key| store.kv_get(key))
        .filter_map(|value| value.parse::<u64>().ok())
        .sum();
    json!({
        "artifactMb": quotas.artifact_mb,
        "imagesPerDay": quotas.images_per_day,
        "exportsPerDay": quotas.exports_per_day,
        "imagesToday": images,
        "exportsToday": used(store, &format!("design.usage.exports.{day}")),
    })
}

/// Every image generation and artifact export this computer has counted, for `designInsights`: the
/// per-day keys summed across days. `bot` narrows the images, whose keys end with the bot's id;
/// exports name no bot, so they stay the computer's total. Returns `(images, exports)`.
pub fn totals(store: &Store, bot: Option<&str>) -> (u64, u64) {
    let suffix = bot.map(|bot| format!(".{bot}"));
    let images = sum(store, "design.usage.images.", suffix.as_deref());
    let exports = sum(store, "design.usage.exports.", None);
    (images, exports)
}

/// Sums the counter keys under `prefix`, narrowed to keys ending with `suffix` when one is given.
fn sum(store: &Store, prefix: &str, suffix: Option<&str>) -> u64 {
    store
        .kv_prefix(prefix)
        .into_iter()
        .filter(|key| suffix.is_none_or(|suffix| key.ends_with(suffix)))
        .filter_map(|key| store.kv_get(&key))
        .filter_map(|value| value.trim().parse::<u64>().ok())
        .sum()
}

fn today() -> String {
    chrono::Local::now().format("%Y-%m-%d").to_string()
}

fn used(store: &Store, key: &str) -> u64 {
    store.kv_get(key).and_then(|value| value.trim().parse().ok()).unwrap_or(0)
}

fn record(store: &Store, key: &str) -> Result<()> {
    store.kv_set(key, &(used(store, key) + 1).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_defaults_are_five_fifty_and_fifty() {
        let store = crate::store::tests::temp_store();
        let quotas = call(&store, "designQuotas", &json!({})).unwrap();
        assert_eq!(quotas, json!({"artifactMb": 5, "imagesPerDay": 50, "exportsPerDay": 50}));
        assert_eq!(artifact_bytes(&store), 5 * 1024 * 1024);
    }

    #[test]
    fn a_change_keeps_the_fields_it_does_not_name() {
        let store = crate::store::tests::temp_store();
        let saved = call(&store, "setDesignQuotas", &json!({"imagesPerDay": 2})).unwrap();
        assert_eq!(saved, json!({"artifactMb": 5, "imagesPerDay": 2, "exportsPerDay": 50}));
        let saved = call(&store, "setDesignQuotas", &json!({"artifactMb": 10, "exportsPerDay": 0})).unwrap();
        assert_eq!(saved, json!({"artifactMb": 10, "imagesPerDay": 2, "exportsPerDay": 0}));
        assert_eq!(artifact_bytes(&store), 10 * 1024 * 1024);
        assert!(call(&store, "setDesignQuotas", &json!({"artifactMb": 0})).is_err());
        assert!(call(&store, "setDesignQuotas", &json!({"imagesPerDay": 2000})).is_err());
        assert!(call(&store, "setDesignQuotas", &json!({"exportsPerDay": "many"})).is_err());
    }

    #[test]
    fn image_generations_are_counted_per_bot_and_refused_past_the_quota() {
        let store = crate::store::tests::temp_store();
        call(&store, "setDesignQuotas", &json!({"imagesPerDay": 1})).unwrap();
        reserve_image(&store, "bot-a").unwrap();
        let refused = reserve_image(&store, "bot-a").unwrap_err().to_string();
        assert_eq!(refused, "This bot has reached the design quota for images (up to 1 a day); it resets tomorrow.");
        reserve_image(&store, "bot-b").expect("another bot has its own count");
        assert_eq!(usage(&store)["imagesToday"].as_u64(), Some(2));
        // A new day starts at zero: yesterday's count is another key.
        store.kv_set("design.usage.images.2000-01-01.bot-a", "9").unwrap();
        reserve_image(&store, "bot-c").unwrap();
        assert_eq!(usage(&store)["imagesToday"].as_u64(), Some(3));
    }

    #[test]
    fn exports_are_counted_for_the_day_and_refused_past_the_quota() {
        let store = crate::store::tests::temp_store();
        call(&store, "setDesignQuotas", &json!({"exportsPerDay": 2})).unwrap();
        reserve_export(&store, None).unwrap();
        reserve_export(&store, None).unwrap();
        let refused = reserve_export(&store, None).unwrap_err().to_string();
        assert_eq!(
            refused,
            "This computer has reached the design quota for artifact exports (up to 2 a day); it resets tomorrow."
        );
        assert_eq!(usage(&store)["exportsToday"].as_u64(), Some(2));
        assert_eq!(usage(&store)["exportsPerDay"].as_u64(), Some(2));
    }

    #[test]
    fn a_projects_cap_is_checked_before_the_computers() {
        let store = crate::store::tests::temp_store();
        let cfg: crate::store::BotConfig =
            serde_json::from_value(json!({"id": "b1", "name": "Mika", "cwd": "/tmp", "designProject": "acme"}))
                .unwrap();
        store.save_bot(&cfg).unwrap();
        call(&store, "setDesignQuotas", &json!({"exportsPerDay": 50, "imagesPerDay": 50})).unwrap();
        call(&store, "setProjectQuota", &json!({"projectId": "acme", "exportsPerDay": 1, "imagesPerDay": 1})).unwrap();

        reserve_image(&store, "b1").unwrap();
        let images = reserve_image(&store, "b1").unwrap_err().to_string();
        assert_eq!(
            images,
            "The design project acme has reached its quota for images (up to 1 a day); it resets tomorrow."
        );

        reserve_export(&store, Some("acme")).unwrap();
        let exports = reserve_export(&store, Some("acme")).unwrap_err().to_string();
        assert_eq!(
            exports,
            "The design project acme has reached its quota for artifact exports (up to 1 a day); it resets tomorrow."
        );
        // Another project, and work with no project, still use the computer's allowance.
        reserve_export(&store, Some("other")).unwrap();
        reserve_export(&store, None).unwrap();
        assert_eq!(usage(&store)["exportsToday"].as_u64(), Some(3));
    }

    #[test]
    fn the_computers_cap_still_applies_when_the_projects_is_higher() {
        let store = crate::store::tests::temp_store();
        let cfg: crate::store::BotConfig =
            serde_json::from_value(json!({"id": "b1", "name": "Mika", "cwd": "/tmp", "designProject": "acme"}))
                .unwrap();
        store.save_bot(&cfg).unwrap();
        call(&store, "setDesignQuotas", &json!({"exportsPerDay": 1, "imagesPerDay": 1})).unwrap();
        call(&store, "setProjectQuota", &json!({"projectId": "acme", "exportsPerDay": 9, "imagesPerDay": 9})).unwrap();
        reserve_export(&store, Some("acme")).unwrap();
        assert!(reserve_export(&store, Some("acme")).unwrap_err().to_string().contains("This computer"));
        reserve_image(&store, "b1").unwrap();
        assert!(reserve_image(&store, "b1").unwrap_err().to_string().contains("This bot"));
    }

    #[test]
    fn a_zero_quota_refuses_every_request_and_a_corrupt_store_can_not_unlock_it() {
        let store = crate::store::tests::temp_store();
        call(&store, "setDesignQuotas", &json!({"imagesPerDay": 0, "exportsPerDay": 0})).unwrap();
        assert!(reserve_image(&store, "bot").is_err());
        assert!(reserve_export(&store, None).is_err());
        store.kv_set(KV, r#"{"artifactMb": 0, "imagesPerDay": 999999}"#).unwrap();
        let quotas = quotas(&store);
        assert_eq!((quotas.artifact_mb, quotas.images_per_day, quotas.exports_per_day), (1, MAX_PER_DAY, 50));
    }
}
