//! Encrypted cloud backups (proposal 37): the host builds the same portable account file as proposal 38,
//! seals it with a key that stays in this computer's vault, and uploads only ciphertext. A schedule, a
//! restore wizard and a recovery code use the same key and the same preview/import path as an account file.
//!
//! The content includes bots, their settings, routines, memory and artifact metadata. Chat history,
//! folders, connectors, secrets and artifact contents stay on this computer. The cloud sees the time,
//! size and digest of each backup, nothing it can read.

mod crypto;

use crate::hub::Hub;
use crate::market::vault;
use crate::remote::cloud;
use crate::remote::crypto as wire;
use anyhow::{Context, Result, bail};
use chrono::{Datelike, Duration as ChronoDuration, Local, TimeZone, Weekday};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::sync::Arc;

/// Methods this module answers (see `api::host` and `api::devices`).
pub const METHODS: &[&str] = &[
    "backupStatus",
    "setBackupSchedule",
    "runBackup",
    "backupList",
    "previewBackup",
    "restoreBackup",
    "deleteBackup",
    "revealBackupKey",
    "recoverBackupKey",
];

const SCHEDULE: &str = "backup.schedule";
const HISTORY: &str = "backup.history";
const KEY: &str = "backup.key";
/// How many uploads are kept; older ones are deleted from the cloud after a successful run.
const KEEP: usize = 14;
const MAX_BACKUP_BYTES: usize = 64 * 1024 * 1024;
const NOTICE: &str = "Backups leave this computer encrypted. This computer keeps the key; the cloud can't read them.";
const RESTORE_NOTICE: &str = "Restoring writes into this computer. Nothing changes until you review the preview.";
/// One upload at a time, so a manual run and the schedule can't race the history.
static RUNNING: std::sync::LazyLock<tokio::sync::Mutex<()>> = std::sync::LazyLock::new(|| tokio::sync::Mutex::new(()));

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Cadence {
    #[default]
    Daily,
    Weekly,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase", default)]
pub struct Schedule {
    pub enabled: bool,
    pub cadence: Cadence,
    /// Local hour, 0–23.
    pub hour: u8,
    /// ISO weekday: 1 is Monday, 7 is Sunday.
    pub weekday: u8,
    pub last_run_at: Option<i64>,
}

impl Default for Schedule {
    fn default() -> Self {
        Self { enabled: false, cadence: Cadence::Daily, hour: 3, weekday: 1, last_run_at: None }
    }
}

impl Schedule {
    /// The next local `hour` on a day this cadence allows, strictly after `after_ms`.
    fn next_run_at(&self, after_ms: i64) -> Option<i64> {
        if !self.enabled {
            return None;
        }
        let after = Local.timestamp_millis_opt(after_ms).single()?;
        for days in 0..8 {
            let date = (after + ChronoDuration::days(days)).date_naive();
            if self.cadence == Cadence::Weekly && date.weekday() != iso_weekday(self.weekday) {
                continue;
            }
            let Some(naive) = date.and_hms_opt(u32::from(self.hour.min(23)), 0, 0) else { continue };
            let Some(candidate) = Local.from_local_datetime(&naive).earliest() else { continue };
            if candidate.timestamp_millis() > after_ms {
                return Some(candidate.timestamp_millis());
            }
        }
        None
    }

    /// Whether today's occurrence (or this weekday's occurrence) has already passed.
    ///
    /// A schedule that never ran (an upgraded host, or one enabled just before its hour) is due once its
    /// scheduled time on the current day has passed, not a day or a week later. It does not fire before that
    /// time, and a weekly schedule waits for its configured weekday.
    fn passed_today(&self, now: i64) -> bool {
        let Some(now) = Local.timestamp_millis_opt(now).single() else { return false };
        let date = now.date_naive();
        if self.cadence == Cadence::Weekly && date.weekday() != iso_weekday(self.weekday) {
            return false;
        }
        let Some(naive) = date.and_hms_opt(u32::from(self.hour.min(23)), 0, 0) else { return false };
        let Some(at) = Local.from_local_datetime(&naive).earliest() else { return false };
        at.timestamp_millis() <= now.timestamp_millis()
    }

    fn due(&self, now: i64) -> bool {
        if !self.enabled {
            return false;
        }
        match self.last_run_at {
            Some(last) => self.next_run_at(last).is_some_and(|next| next <= now),
            None => self.passed_today(now),
        }
    }

    /// The next run a client should show: now while one is due, else the next scheduled occurrence.
    fn upcoming(&self, now: i64) -> Option<i64> {
        if self.due(now) {
            return Some(now);
        }
        self.next_run_at(self.last_run_at.unwrap_or(now))
    }
}

fn iso_weekday(day: u8) -> Weekday {
    match day {
        1 => Weekday::Mon,
        2 => Weekday::Tue,
        3 => Weekday::Wed,
        4 => Weekday::Thu,
        5 => Weekday::Fri,
        6 => Weekday::Sat,
        _ => Weekday::Sun,
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Record {
    pub id: String,
    pub sha256: String,
    pub size: u64,
    pub created_at: i64,
}

impl Record {
    fn from_cloud(value: &Value) -> Option<Self> {
        let size = value["size"].as_u64()?;
        let created_at = value["createdAt"].as_i64()?;
        Some(Self {
            id: value["id"].as_str()?.to_owned(),
            sha256: value["sha256"].as_str()?.to_owned(),
            size,
            created_at,
        })
    }
}

pub fn start(hub: &Arc<Hub>) {
    tokio::spawn({
        let hub = hub.clone();
        async move {
            loop {
                tokio::time::sleep(std::time::Duration::from_secs(300)).await;
                let schedule = read_schedule(&hub);
                if schedule.due(crate::store::now_ms())
                    && let Err(error) = backup_now(&hub).await
                {
                    tracing::warn!(error = format!("{error:#}"), "scheduled cloud backup failed");
                }
            }
        }
    });
}

fn read_schedule(hub: &Hub) -> Schedule {
    let Some(text) = hub.store.kv_get(SCHEDULE) else { return Schedule::default() };
    match serde_json::from_str(&text) {
        Ok(schedule) => schedule,
        Err(error) => {
            tracing::warn!(error = format!("{error:#}"), "the saved backup schedule is unreadable; using defaults");
            Schedule::default()
        }
    }
}

fn read_history(hub: &Hub) -> Vec<Record> {
    let Some(text) = hub.store.kv_get(HISTORY) else { return Vec::new() };
    match serde_json::from_str(&text) {
        Ok(records) => records,
        Err(error) => {
            tracing::warn!(error = format!("{error:#}"), "the saved backup history is unreadable; starting it again");
            Vec::new()
        }
    }
}

fn save_history(hub: &Hub, records: &[Record]) -> Result<()> {
    hub.store.kv_set(HISTORY, &serde_json::to_string(records)?)
}

/// A change of account forgets the old account's uploads: the cloud list is per computer, and the new
/// account must not show records it can't download.
pub(crate) fn forget_history(hub: &Hub) -> Result<()> {
    hub.store.kv_delete(HISTORY)
}

/// A backup key from the vault, made and kept there the first time it is needed.
fn backup_key(hub: &Hub) -> Result<[u8; 32]> {
    if let Some(text) = vault::read(&hub.store, KEY)? {
        return wire::unb64_n::<32>(text.trim()).context("the saved backup key is unreadable");
    }
    let key = wire::random::<32>();
    vault::write(&hub.store, KEY, &wire::b64(&key))?;
    Ok(key)
}

/// Names a backup key: the first 16 hex characters of its SHA-256, the same shape everywhere it is
/// reported (`backupStatus.keyFingerprint`, `revealBackupKey.fingerprint`, `recoverBackupKey.keyFingerprint`).
fn fingerprint(key: &[u8; 32]) -> String {
    hex(&wire::sha256(&[&key[..]])).chars().take(16).collect()
}

fn key_fingerprint(hub: &Hub) -> Option<String> {
    let text = match vault::read(&hub.store, KEY) {
        Ok(Some(text)) => text,
        Ok(None) => return None,
        Err(error) => {
            tracing::warn!(error = format!("{error:#}"), "couldn't read the backup key fingerprint");
            return None;
        }
    };
    let key = match wire::unb64_n::<32>(text.trim()) {
        Ok(key) => key,
        Err(error) => {
            tracing::warn!(error = format!("{error:#}"), "the saved backup key is malformed");
            return None;
        }
    };
    Some(fingerprint(&key))
}

fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push(DIGITS[usize::from(byte >> 4)] as char);
        out.push(DIGITS[usize::from(byte & 15)] as char);
    }
    out
}

fn cloud_ready(hub: &Hub) -> bool {
    cloud::codync_url(hub).is_ok() && crate::remote::owner::owner(&hub.store).is_some()
}

fn status(hub: &Hub, schedule: &Schedule) -> Value {
    let now = crate::store::now_ms();
    json!({
        "enabled": schedule.enabled,
        "cadence": schedule.cadence,
        "hour": schedule.hour,
        "weekday": schedule.weekday,
        "lastRunAt": schedule.last_run_at,
        "nextRunAt": schedule.upcoming(now),
        "keyFingerprint": key_fingerprint(hub),
        "cloudReady": cloud_ready(hub),
        "backups": read_history(hub),
        "notice": NOTICE,
        "restoreNotice": RESTORE_NOTICE,
    })
}

pub async fn call(hub: &Arc<Hub>, method: &str, b: &Value) -> Result<Value> {
    let schedule = read_schedule(hub);
    match method {
        "backupStatus" => {
            // The status is local: a cloud that is unreachable must not hide the schedule or the key.
            let _ = vault::unlock(hub.clone()).await;
            Ok(status(hub, &schedule))
        }
        "setBackupSchedule" => {
            let enabled = b["enabled"].as_bool().unwrap_or(schedule.enabled);
            let cadence = match b["cadence"].as_str() {
                None => schedule.cadence,
                Some("daily") => Cadence::Daily,
                Some("weekly") => Cadence::Weekly,
                Some(_) => bail!("Choose daily or weekly"),
            };
            let hour = u8::try_from(b["hour"].as_u64().unwrap_or(u64::from(schedule.hour)))
                .ok()
                .filter(|hour| *hour <= 23)
                .context("Choose an hour from 0 to 23")?;
            let weekday = u8::try_from(b["weekday"].as_u64().unwrap_or(u64::from(schedule.weekday)))
                .ok()
                .filter(|day| (1..=7).contains(day))
                .context("Choose a weekday from 1 (Monday) to 7 (Sunday)")?;
            let next = Schedule { enabled, cadence, hour, weekday, ..schedule };
            hub.store.kv_set(SCHEDULE, &serde_json::to_string(&next)?)?;
            Ok(status(hub, &next))
        }
        "runBackup" => backup_now(hub).await,
        "backupList" => {
            let answer = cloud::backup_list(hub).await?;
            let records: Vec<Record> =
                answer["backups"].as_array().into_iter().flatten().filter_map(Record::from_cloud).collect();
            save_history(hub, &records)?;
            Ok(status(hub, &schedule))
        }
        "previewBackup" => {
            let archive = open_backup(hub, b).await?;
            crate::account_archive::call(hub, "previewAccountImport", &import_body(&archive, b)).await
        }
        "restoreBackup" => {
            let archive = open_backup(hub, b).await?;
            crate::account_archive::call(hub, "importAccount", &import_body(&archive, b)).await
        }
        "deleteBackup" => {
            let id = b["id"].as_str().context("Choose a backup")?;
            cloud::backup_delete(hub, id).await?;
            let records: Vec<Record> =
                read_history(hub).into_iter().filter(|record| record.id.as_str() != id).collect();
            save_history(hub, &records)?;
            Ok(status(hub, &schedule))
        }
        "revealBackupKey" => {
            vault::unlock(hub.clone()).await?;
            let key = backup_key(hub)?;
            Ok(json!({
                "key": wire::b64(&key),
                "fingerprint": fingerprint(&key),
                "notice": "Keep this code somewhere safe and private. It is the only way to open these backups if this computer's vault is lost.",
            }))
        }
        "recoverBackupKey" => {
            vault::unlock(hub.clone()).await?;
            let code = b["key"].as_str().context("Paste the recovery code")?;
            let key = wire::unb64_n::<32>(code.trim()).context("That isn't a Codync backup recovery code")?;
            // When a backup is here, prove the code opens it before replacing the saved key.
            let latest = read_history(hub).into_iter().max_by_key(|record| record.created_at);
            if let Some(latest) = latest {
                let sealed = cloud::backup_get(hub, &latest.id).await?;
                crypto::open(&key, &sealed).context("That recovery code doesn't open your latest backup")?;
            }
            vault::write(&hub.store, KEY, &wire::b64(&key))?;
            Ok(json!({"keyFingerprint": fingerprint(&key)}))
        }
        other => bail!("unknown backup method {other}"),
    }
}

/// Builds, seals and uploads one backup; also updates the schedule's last run.
async fn backup_now(hub: &Arc<Hub>) -> Result<Value> {
    let _one = RUNNING.lock().await;
    if !cloud_ready(hub) {
        bail!("Cloud backup needs this computer in a Codync account with the cloud on");
    }
    vault::unlock(hub.clone()).await?;
    let key = backup_key(hub)?;
    let archive = {
        let hub = hub.clone();
        tokio::task::spawn_blocking(move || crate::account_archive::archive(&hub)).await??
    };
    let plaintext = serde_json::to_vec(&archive)?;
    if plaintext.len() > MAX_BACKUP_BYTES {
        bail!("This account is larger than 64 MB; a cloud backup can't hold it");
    }
    let sealed = crypto::seal(&key, &plaintext)?;
    if sealed.len() > MAX_BACKUP_BYTES {
        bail!("This account is too large for a cloud backup");
    }
    let digest = hex(&wire::sha256(&[&sealed[..]]));
    let id = format!("bkp-{}", uuid::Uuid::new_v4());
    let created = cloud::backup_put(hub, &id, &digest, sealed.clone()).await?;
    let record = Record {
        id: id.clone(),
        sha256: digest,
        size: u64::try_from(sealed.len()).unwrap_or(u64::MAX),
        created_at: created["createdAt"].as_i64().unwrap_or_else(crate::store::now_ms),
    };
    let mut history = read_history(hub);
    history.insert(0, record.clone());
    history.sort_by_key(|record| std::cmp::Reverse(record.created_at));
    let mut kept = Vec::new();
    let mut removed = Vec::new();
    for (index, record) in history.into_iter().enumerate() {
        if index < KEEP {
            kept.push(record);
        } else {
            removed.push(record);
        }
    }
    save_history(hub, &kept)?;
    for record in removed {
        if let Err(error) = cloud::backup_delete(hub, &record.id).await {
            tracing::warn!(error = format!("{error:#}"), backup = record.id, "couldn't remove an old backup");
        }
    }
    // A schedule change may have landed while this upload ran; keep it and only move its last run.
    let next = Schedule { last_run_at: Some(record.created_at), ..read_schedule(hub) };
    hub.store.kv_set(SCHEDULE, &serde_json::to_string(&next)?)?;
    Ok(json!({"record": record, "status": status(hub, &next)}))
}

/// Downloads and opens the backup a request names; `archive` is the portable account it holds.
async fn open_backup(hub: &Arc<Hub>, b: &Value) -> Result<Value> {
    let id = b["id"].as_str().context("Choose a backup to restore")?;
    vault::unlock(hub.clone()).await?;
    let key = backup_key(hub)?;
    let sealed = cloud::backup_get(hub, id).await?;
    let plain = crypto::open(&key, &sealed)?;
    serde_json::from_slice(&plain).context("The backup doesn't hold a readable account file")
}

fn import_body(archive: &Value, b: &Value) -> Value {
    let mut body = json!({"archive": archive});
    for key in ["sections", "resolution", "cwd"] {
        if let Some(value) = b.get(key) {
            body[key] = value.clone();
        }
    }
    body
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Timelike;

    #[test]
    fn every_reported_fingerprint_is_the_same_sixteen_characters() {
        let key = [7u8; 32];
        let print = fingerprint(&key);
        assert_eq!(print.len(), 16, "the status, reveal and recover fields all carry 16 hex characters");
        assert!(print.chars().all(|c| c.is_ascii_hexdigit()), "{print}");
        let full = hex(&wire::sha256(&[&key[..]]));
        assert_eq!(full.len(), 64);
        assert!(full.starts_with(&print), "the fingerprint is the start of the digest");
        assert_eq!(print, fingerprint(&key), "the same key always reports the same fingerprint");
    }

    #[test]
    fn a_weekly_schedule_runs_on_its_weekday_at_its_hour() {
        let schedule = Schedule { enabled: true, cadence: Cadence::Weekly, hour: 4, weekday: 3, last_run_at: None };
        let monday = Local.with_ymd_and_hms(2026, 11, 30, 12, 0, 0).unwrap();
        let next = schedule.next_run_at(monday.timestamp_millis()).unwrap();
        let next = Local.timestamp_millis_opt(next).single().unwrap();
        assert_eq!(next.weekday(), Weekday::Wed);
        assert_eq!((next.hour(), next.minute()), (4, 0));
        assert!(!schedule.due(monday.timestamp_millis()), "a later run isn't due");
    }

    #[test]
    fn a_daily_schedule_moves_to_tomorrow_after_its_hour() {
        let schedule = Schedule { enabled: true, cadence: Cadence::Daily, hour: 3, weekday: 1, last_run_at: None };
        let today = Local.with_ymd_and_hms(2026, 11, 30, 5, 0, 0).unwrap();
        let next = schedule.next_run_at(today.timestamp_millis()).unwrap();
        assert!(next > today.timestamp_millis());
        assert_eq!(Local.timestamp_millis_opt(next).single().unwrap().day(), 1);
    }

    #[test]
    fn only_enabled_schedules_have_a_next_run() {
        assert_eq!(Schedule::default().next_run_at(crate::store::now_ms()), None);
    }

    #[test]
    fn a_schedule_that_never_ran_is_due_once_its_hour_has_passed() {
        let schedule = Schedule { enabled: true, cadence: Cadence::Daily, hour: 3, weekday: 1, last_run_at: None };
        let before = Local.with_ymd_and_hms(2026, 11, 30, 2, 59, 0).unwrap();
        let after = Local.with_ymd_and_hms(2026, 11, 30, 3, 0, 0).unwrap();
        assert!(!schedule.due(before.timestamp_millis()));
        assert!(schedule.due(after.timestamp_millis()));
    }

    #[test]
    fn a_never_run_schedule_at_a_passed_hour_does_not_wait_for_tomorrow() {
        // Enabled at 23:00 for an 03:00 backup: today's occurrence passed long ago, so it runs now instead
        // of waiting a whole day. The next run after that moves to tomorrow.
        let schedule = Schedule { enabled: true, cadence: Cadence::Daily, hour: 3, weekday: 1, last_run_at: None };
        let late = Local.with_ymd_and_hms(2026, 11, 30, 23, 0, 0).unwrap().timestamp_millis();
        assert!(schedule.due(late));
        assert_eq!(schedule.upcoming(late), Some(late));
        let ran = Schedule { last_run_at: Some(late), ..schedule };
        let next = ran.upcoming(late).unwrap();
        let next = Local.timestamp_millis_opt(next).single().unwrap();
        assert_eq!((next.day(), next.hour()), (1, 3));
    }

    #[test]
    fn a_never_run_weekly_schedule_waits_for_its_weekday() {
        let schedule = Schedule { enabled: true, cadence: Cadence::Weekly, hour: 4, weekday: 3, last_run_at: None };
        let monday = Local.with_ymd_and_hms(2026, 11, 30, 12, 0, 0).unwrap();
        let wednesday_before = Local.with_ymd_and_hms(2026, 12, 2, 3, 59, 0).unwrap();
        let wednesday_after = Local.with_ymd_and_hms(2026, 12, 2, 4, 0, 0).unwrap();
        let thursday = Local.with_ymd_and_hms(2026, 12, 3, 4, 0, 0).unwrap();
        assert!(!schedule.due(monday.timestamp_millis()));
        assert!(!schedule.due(wednesday_before.timestamp_millis()));
        assert!(schedule.due(wednesday_after.timestamp_millis()));
        assert!(!schedule.due(thursday.timestamp_millis()));
    }

    #[test]
    fn a_missed_run_is_due_at_the_next_loop() {
        let ran = Local.with_ymd_and_hms(2026, 11, 28, 3, 0, 0).unwrap().timestamp_millis();
        let schedule = Schedule { enabled: true, cadence: Cadence::Daily, hour: 3, weekday: 1, last_run_at: Some(ran) };
        let now = Local.with_ymd_and_hms(2026, 11, 30, 9, 0, 0).unwrap().timestamp_millis();
        assert!(schedule.due(now));
    }

    #[test]
    fn import_body_carries_the_choices_the_preview_used() {
        let body = import_body(&json!({"format": "codync-account"}), &json!({"resolution": "keepBoth", "cwd": "/tmp"}));
        assert_eq!(body["resolution"], "keepBoth");
        assert_eq!(body["cwd"], "/tmp");
        assert_eq!(body["archive"]["format"], "codync-account");
    }
}
