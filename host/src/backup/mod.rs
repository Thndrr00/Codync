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
/// A scheduled run that failed is tried again this long after it, doubling per failure up to the cap:
/// a cloud that is down for a while is retried without hammering it every few minutes.
const RETRY_AFTER_MS: i64 = 5 * 60 * 1000;
const RETRY_MAX_MS: i64 = 60 * 60 * 1000;
/// How much of a failure's text the schedule keeps: the reason, not a whole log.
const MAX_ERROR_CHARS: usize = 400;
/// Opening a backup never makes a key: a computer whose vault lost its key asks for the recovery code.
const NO_KEY: &str = "This computer doesn't have your backup key. Enter the recovery code first.";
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
    /// Why the last run failed, kept for `backupStatus.lastError` until a run works.
    pub last_error: Option<String>,
    pub last_error_at: Option<i64>,
    /// When the loop tries a failed scheduled run again; `None` once a run works.
    pub retry_at: Option<i64>,
    /// Runs failed since the last one that worked: what the retry delay counts.
    pub failed_attempts: u32,
}

impl Default for Schedule {
    fn default() -> Self {
        Self {
            enabled: false,
            cadence: Cadence::Daily,
            hour: 3,
            weekday: 1,
            last_run_at: None,
            last_error: None,
            last_error_at: None,
            retry_at: None,
            failed_attempts: 0,
        }
    }
}

/// The wait after the `attempt`-th failure in a row: five minutes, then ten, twenty and so on, up to an hour.
fn retry_delay(attempt: u32) -> i64 {
    let doublings = u32::from(attempt.clamp(1, 5) - 1);
    RETRY_AFTER_MS.saturating_mul(1i64 << doublings).min(RETRY_MAX_MS)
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
        // A failed scheduled run waits for its retry and then is due again; the daily or weekly
        // interval itself is measured from the last run that worked, so a cloud that comes back is
        // not a day late. A failed manual run leaves no retry and changes nothing here.
        if let Some(retry) = self.retry_at {
            return retry <= now;
        }
        match self.last_run_at {
            Some(last) => self.next_run_at(last).is_some_and(|next| next <= now),
            None => self.passed_today(now),
        }
    }

    /// The next run a client should show: a pending retry, now while one is due, else the next occurrence.
    fn upcoming(&self, now: i64) -> Option<i64> {
        if !self.enabled {
            return None;
        }
        if let Some(retry) = self.retry_at {
            // A retry whose time has passed is due now; the loop picks it up within five minutes.
            return Some(retry.max(now));
        }
        if self.due(now) {
            return Some(now);
        }
        self.next_run_at(self.last_run_at.unwrap_or(now))
    }

    /// Records a failed run: why, when, and, for the schedule's own run, when it tries again. A
    /// person's manual run just gets the error back and leaves the schedule's retry and backoff alone.
    fn failed(&mut self, error: &anyhow::Error, now: i64, scheduled: bool) {
        self.last_error = Some(describe(error));
        self.last_error_at = Some(now);
        if scheduled {
            self.failed_attempts = self.failed_attempts.saturating_add(1);
            self.retry_at = self.enabled.then(|| now.saturating_add(retry_delay(self.failed_attempts)));
        }
    }

    /// Records a run that worked: its time clears the error and the retry it was waiting for.
    fn worked(&mut self, at: i64) {
        self.last_run_at = Some(at);
        self.last_error = None;
        self.last_error_at = None;
        self.retry_at = None;
        self.failed_attempts = 0;
    }
}

/// A failure's reason for a person: the context chain, cut to one line's worth.
fn describe(error: &anyhow::Error) -> String {
    let text = format!("{error:#}");
    let one_line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if one_line.chars().count() <= MAX_ERROR_CHARS {
        one_line
    } else {
        one_line.chars().take(MAX_ERROR_CHARS - 1).chain(std::iter::once('…')).collect()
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
                if !read_schedule(&hub).due(crate::store::now_ms()) {
                    continue;
                }
                // The failure is recorded (and its retry scheduled) where it happens; nothing else to do here.
                let _ = backup_now(&hub, Attempt::Schedule).await;
            }
        }
    });
}

/// Who asked for a backup: a failed scheduled run is tried again on its own; a person's `runBackup`
/// waits for them and never retries.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Attempt {
    Schedule,
    Person,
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

fn save_schedule(hub: &Hub, schedule: &Schedule) -> Result<()> {
    hub.store.kv_set(SCHEDULE, &serde_json::to_string(schedule)?)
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
        "lastError": schedule.last_error,
        "lastErrorAt": schedule.last_error_at,
        "retryAt": schedule.retry_at,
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
            // Turning the schedule back on appears to fix nothing: the last failure stays until a run works.
            let mut next = Schedule { enabled, cadence, hour, weekday, ..schedule };
            if !enabled {
                next.retry_at = None;
            }
            save_schedule(hub, &next)?;
            Ok(status(hub, &next))
        }
        "runBackup" => backup_now(hub, Attempt::Person).await,
        "backupList" => {
            let records = list_records(hub).await?;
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
            // Prove the code opens this computer's newest backup before replacing the saved key. A
            // computer with no backups listed yet (a new install restoring an old one) checks against
            // the cloud's list instead; with nothing anywhere, the code is taken as typed.
            let newest = newest_backup(hub).await;
            if let Some(latest) = newest {
                let sealed = cloud::backup_get(hub, &latest.id).await?;
                crypto::open(&key, &sealed).context("That recovery code doesn't open your latest backup")?;
            }
            vault::write(&hub.store, KEY, &wire::b64(&key))?;
            Ok(json!({"keyFingerprint": fingerprint(&key), "checked": newest.is_some()}))
        }
        other => bail!("unknown backup method {other}"),
    }
}

/// Builds, seals and uploads one backup; also moves the schedule's last run (and clears a failure).
async fn backup_now(hub: &Arc<Hub>, attempt: Attempt) -> Result<Value> {
    let _one = RUNNING.lock().await;
    let started = crate::store::now_ms();
    // A missing account or cloud is a setting, not a flake: it is recorded but not retried in five
    // minutes, so the log isn't filled while the schedule waits for the person to fix it.
    let retryable = cloud_ready(hub);
    match upload(hub).await {
        Ok((record, next)) => Ok(json!({"record": record, "status": status(hub, &next)})),
        Err(error) => {
            // A failure is kept on the schedule so every app can show why the backup stopped and when
            // it is tried again; a person's own run also gets the error back as it happened.
            let mut schedule = read_schedule(hub);
            schedule.failed(&error, started, attempt == Attempt::Schedule && retryable);
            if let Err(saving) = save_schedule(hub, &schedule) {
                tracing::warn!(error = format!("{saving:#}"), "couldn't record the failed backup");
            } else if attempt == Attempt::Schedule {
                match schedule.retry_at {
                    Some(retry_at) => {
                        tracing::warn!(
                            error = format!("{error:#}"),
                            retry_at,
                            "scheduled cloud backup failed; it tries again later"
                        )
                    }
                    None => tracing::warn!(
                        error = format!("{error:#}"),
                        "scheduled cloud backup failed; it waits for the backup setting to be fixed"
                    ),
                }
            }
            Err(error)
        }
    }
}

/// One upload, with the history and schedule it leaves behind.
async fn upload(hub: &Arc<Hub>) -> Result<(Record, Schedule)> {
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
    let mut next = read_schedule(hub);
    next.worked(record.created_at);
    if let Err(error) = save_schedule(hub, &next) {
        tracing::warn!(error = format!("{error:#}"), "couldn't record the backup's last run");
    }
    Ok((record, next))
}

/// The cloud's list of this computer's backups, newest first.
async fn list_records(hub: &Arc<Hub>) -> Result<Vec<Record>> {
    let answer = cloud::backup_list(hub).await?;
    Ok(answer["backups"].as_array().into_iter().flatten().filter_map(Record::from_cloud).collect())
}

/// This computer's newest backup: the one it knows locally, else the newest the cloud lists. A cloud
/// that is unreachable or not set up answers `None`, so a check that cannot run never blocks a code.
/// A cloud list it reads also refreshes the local history, so the next restore sees the backups a
/// fresh install has never downloaded.
async fn newest_backup(hub: &Arc<Hub>) -> Option<Record> {
    if let Some(local) = read_history(hub).into_iter().max_by_key(|record| record.created_at) {
        return Some(local);
    }
    match list_records(hub).await {
        Ok(records) => {
            if let Err(error) = save_history(hub, &records) {
                tracing::warn!(error = format!("{error:#}"), "couldn't save the cloud's backup list");
            }
            records.into_iter().max_by_key(|record| record.created_at)
        }
        Err(error) => {
            tracing::info!(error = format!("{error:#}"), "no cloud list to check a backup code against");
            None
        }
    }
}

/// Downloads and opens the backup a request names; `archive` is the portable account it holds.
///
/// A restore never makes a key: on a computer whose vault no longer has it, the ciphertext could not
/// open anyway, so the answer asks for the recovery code instead of saving a new, useless key.
async fn open_backup(hub: &Arc<Hub>, b: &Value) -> Result<Value> {
    let id = b["id"].as_str().context("Choose a backup to restore")?;
    vault::unlock(hub.clone()).await?;
    let stored = vault::read(&hub.store, KEY)?.context(NO_KEY)?;
    let key = wire::unb64_n::<32>(stored.trim()).context("the saved backup key is unreadable")?;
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
        let schedule = Schedule {
            enabled: true,
            cadence: Cadence::Weekly,
            hour: 4,
            weekday: 3,
            last_run_at: None,
            ..Schedule::default()
        };
        let monday = Local.with_ymd_and_hms(2026, 11, 30, 12, 0, 0).unwrap();
        let next = schedule.next_run_at(monday.timestamp_millis()).unwrap();
        let next = Local.timestamp_millis_opt(next).single().unwrap();
        assert_eq!(next.weekday(), Weekday::Wed);
        assert_eq!((next.hour(), next.minute()), (4, 0));
        assert!(!schedule.due(monday.timestamp_millis()), "a later run isn't due");
    }

    #[test]
    fn a_daily_schedule_moves_to_tomorrow_after_its_hour() {
        let schedule = Schedule {
            enabled: true,
            cadence: Cadence::Daily,
            hour: 3,
            weekday: 1,
            last_run_at: None,
            ..Schedule::default()
        };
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
        let schedule = Schedule {
            enabled: true,
            cadence: Cadence::Daily,
            hour: 3,
            weekday: 1,
            last_run_at: None,
            ..Schedule::default()
        };
        let before = Local.with_ymd_and_hms(2026, 11, 30, 2, 59, 0).unwrap();
        let after = Local.with_ymd_and_hms(2026, 11, 30, 3, 0, 0).unwrap();
        assert!(!schedule.due(before.timestamp_millis()));
        assert!(schedule.due(after.timestamp_millis()));
    }

    #[test]
    fn a_never_run_schedule_at_a_passed_hour_does_not_wait_for_tomorrow() {
        // Enabled at 23:00 for an 03:00 backup: today's occurrence passed long ago, so it runs now instead
        // of waiting a whole day. The next run after that moves to tomorrow.
        let schedule = Schedule {
            enabled: true,
            cadence: Cadence::Daily,
            hour: 3,
            weekday: 1,
            last_run_at: None,
            ..Schedule::default()
        };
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
        let schedule = Schedule {
            enabled: true,
            cadence: Cadence::Weekly,
            hour: 4,
            weekday: 3,
            last_run_at: None,
            ..Schedule::default()
        };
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
        let schedule = Schedule {
            enabled: true,
            cadence: Cadence::Daily,
            hour: 3,
            weekday: 1,
            last_run_at: Some(ran),
            ..Schedule::default()
        };
        let now = Local.with_ymd_and_hms(2026, 11, 30, 9, 0, 0).unwrap().timestamp_millis();
        assert!(schedule.due(now));
    }

    #[test]
    fn a_failed_scheduled_run_records_why_and_comes_back_later() {
        let ran = Local.with_ymd_and_hms(2026, 11, 30, 3, 0, 0).unwrap().timestamp_millis();
        let mut schedule = Schedule {
            enabled: true,
            cadence: Cadence::Daily,
            hour: 3,
            weekday: 1,
            last_run_at: Some(ran),
            ..Schedule::default()
        };
        let failed_at = ran + 60_000;
        let error = anyhow::anyhow!("the Codync cloud is unreachable");
        schedule.failed(&error, failed_at, true);
        assert_eq!(schedule.last_error.as_deref(), Some("the Codync cloud is unreachable"));
        assert_eq!(schedule.last_error_at, Some(failed_at));
        assert_eq!(schedule.retry_at, Some(failed_at + RETRY_AFTER_MS), "five minutes, not the next night");
        assert!(!schedule.due(failed_at), "not before its retry");
        assert!(schedule.due(failed_at + RETRY_AFTER_MS));
        assert_eq!(schedule.upcoming(failed_at), Some(failed_at + RETRY_AFTER_MS));

        // The second failure waits twice as long, and a success clears everything.
        schedule.failed(&error, failed_at + RETRY_AFTER_MS, true);
        assert_eq!(schedule.retry_at, Some(failed_at + RETRY_AFTER_MS + 2 * RETRY_AFTER_MS));
        schedule.worked(failed_at + 2 * RETRY_AFTER_MS);
        assert_eq!((schedule.last_error.as_deref(), schedule.retry_at, schedule.failed_attempts), (None, None, 0));
        assert_eq!(schedule.last_run_at, Some(failed_at + 2 * RETRY_AFTER_MS));
    }

    #[test]
    fn a_manual_failure_is_shown_but_waits_for_no_retry() {
        let mut schedule = Schedule { enabled: true, ..Schedule::default() };
        schedule.failed(&anyhow::anyhow!("This account is too large for a cloud backup"), 1_000, false);
        assert_eq!(schedule.last_error_at, Some(1_000));
        assert!(schedule.last_error.is_some(), "the person's run explains itself in the status");
        assert_eq!(schedule.retry_at, None, "only the schedule retries itself");
        assert_eq!(schedule.failed_attempts, 0, "a manual run doesn't change the schedule's backoff");
    }

    #[test]
    fn a_manual_failure_leaves_a_scheduled_retry_and_its_backoff_alone() {
        let mut schedule = Schedule { enabled: true, ..Schedule::default() };
        schedule.failed(&anyhow::anyhow!("offline"), 1_000, true);
        let retry = schedule.retry_at;
        assert_eq!(schedule.failed_attempts, 1);
        schedule.failed(&anyhow::anyhow!("still offline"), 2_000, false);
        assert_eq!(schedule.retry_at, retry, "the schedule's own retry stays");
        assert_eq!(schedule.failed_attempts, 1, "the next scheduled retry is not pushed further out");
        assert_eq!(schedule.last_error_at, Some(2_000), "the newest failure is what everyone reads");
    }

    #[test]
    fn a_retry_whose_hour_has_come_shows_as_now() {
        let mut schedule = Schedule { enabled: true, ..Schedule::default() };
        schedule.failed(&anyhow::anyhow!("offline"), 1_000, true);
        let retry = schedule.retry_at.unwrap();
        assert_eq!(schedule.upcoming(retry + 60_000), Some(retry + 60_000), "a due retry is now, not the past");
        assert_eq!(schedule.upcoming(retry), Some(retry));
    }

    #[test]
    fn a_retry_delay_doubles_up_to_an_hour() {
        assert_eq!(
            [1, 2, 3, 4, 5, 9].map(retry_delay),
            [300_000, 600_000, 1_200_000, 2_400_000, RETRY_MAX_MS, RETRY_MAX_MS]
        );
    }

    #[test]
    fn a_failure_reason_is_one_line_and_bounded() {
        let long = anyhow::anyhow!("{}\nsecond line", "x".repeat(MAX_ERROR_CHARS * 2));
        let text = describe(&long);
        assert!(!text.contains('\n'), "the reason stays one line: {text}");
        assert_eq!(text.chars().count(), MAX_ERROR_CHARS);
        assert!(text.ends_with('…'));
        assert_eq!(describe(&anyhow::anyhow!("short reason")), "short reason");
    }
    #[test]
    fn turning_the_schedule_off_drops_a_pending_retry() {
        let mut schedule = Schedule { enabled: true, ..Schedule::default() };
        schedule.failed(&anyhow::anyhow!("offline"), 1_000, true);
        assert!(schedule.retry_at.is_some(), "a failed scheduled run waits for its retry");
        let off = Schedule { enabled: false, retry_at: None, ..schedule };
        assert_eq!(off.upcoming(1_000), None, "a disabled schedule shows no next run");
        assert_eq!(off.last_error.as_deref(), Some("offline"), "the last failure is still shown");
    }

    #[test]
    fn import_body_carries_the_choices_the_preview_used() {
        let body = import_body(&json!({"format": "codync-account"}), &json!({"resolution": "keepBoth", "cwd": "/tmp"}));
        assert_eq!(body["resolution"], "keepBoth");
        assert_eq!(body["cwd"], "/tmp");
        assert_eq!(body["archive"]["format"], "codync-account");
    }
}
