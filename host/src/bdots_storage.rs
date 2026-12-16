#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's
//! `apps/desktop/src/main/core/services/storage.ts` (Apache 2.0): how much room the app takes and
//! what a sweep clears out — the byte and file measures, which files and logs are past their age,
//! how long a folder without a record is left, and the sentence the card reads.
//!
//! `bdots_secret_cleanup` removes secrets, not storage, and `bdots_cloud_files` measures only the
//! cloud copies; neither has these rules. Only `botInsights` uses this.

use serde_json::{Value, json};

/// A day in milliseconds.
pub const DAY_MS: u64 = 24 * 60 * 60 * 1_000;

/// The first sweep runs this long after launch.
pub const FIRST_SWEEP_MS: u64 = 3 * 60 * 1_000;

/// How often the sweep runs.
pub const SWEEP_EVERY_MS: u64 = 12 * 60 * 60 * 1_000;

/// A folder no record names is left this long: a file being stored writes its folder before its record.
pub const ORPHAN_GRACE_MS: u64 = DAY_MS;

/// How many file records are kept (older folders can't be served anyway).
pub const KEPT_RECORDS: usize = 5_000;

/// The units the sizes are read in.
pub const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];

/// The line the card shows when nothing was ever cleaned.
pub const NEVER_CLEANED: &str = "Never cleaned";

/// A byte count as a person reads it: "0 B", "512 B", "1.4 MB", "12 GB".
pub fn human_bytes(bytes: u64) -> String {
    if bytes < 1_000 {
        return format!("{bytes} B");
    }
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1_000.0 && unit + 1 < UNITS.len() {
        value /= 1_000.0;
        unit += 1;
    }
    let rounded = (value * 10.0).round() / 10.0;
    if rounded >= 100.0 || rounded.fract() == 0.0 {
        format!("{} {}", rounded.round() as u64, UNITS[unit])
    } else {
        format!("{rounded:.1} {}", UNITS[unit])
    }
}

/// "1 file" / "2 files", without a plural table.
pub fn file_count(count: u64) -> String {
    if count == 1 { "1 file".to_owned() } else { format!("{count} files") }
}

/// Whether a name is the app's own daily log (`appubot-YYYY-MM-DD.log`).
pub fn is_log_file(name: &str) -> bool {
    let Some(rest) = name.strip_prefix("appubot-") else {
        return false;
    };
    let Some((date, suffix)) = rest.rsplit_once('.') else {
        return false;
    };
    if suffix != "log" || date.len() != 10 {
        return false;
    }
    let bytes = date.as_bytes();
    bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes.iter().enumerate().all(|(index, byte)| matches!(index, 4 | 7) || byte.is_ascii_digit())
}

/// The date a log file's name carries, when it is one.
pub fn log_date(name: &str) -> Option<&str> {
    if !is_log_file(name) {
        return None;
    }
    Some(&name["appubot-".len().."appubot-".len() + 10])
}

/// The cutoff before which something counts as old (`0` keeps everything).
pub fn cutoff_ms(days: u64, now: u64) -> Option<u64> {
    if days == 0 { None } else { Some(now.saturating_sub(days.saturating_mul(DAY_MS))) }
}

/// Whether a record made at `created_at` is past the keep.
pub fn is_old(created_at: u64, days: u64, now: u64) -> bool {
    cutoff_ms(days, now).is_some_and(|cutoff| created_at < cutoff)
}

/// Whether a folder with no record may go: it is its own record's, or old enough.
pub fn may_remove_orphan(is_recorded: bool, modified_at: u64, now: u64) -> bool {
    !is_recorded && now.saturating_sub(modified_at) >= ORPHAN_GRACE_MS
}

/// Whether a log file is past the keep.
pub fn log_is_old(modified_at: u64, days: u64, now: u64) -> bool {
    is_old(modified_at, days, now)
}

/// The ids of the records past their age, keeping the newest `KEPT_RECORDS` of the rest.
pub fn stale_ids(records: &[Value], days: u64, now: u64) -> Vec<String> {
    let mut out: Vec<String> = records
        .iter()
        .filter(|record| is_old(record["createdAt"].as_u64().unwrap_or(0), days, now))
        .filter_map(|record| record["id"].as_str().map(str::to_owned))
        .collect();
    out.sort();
    out.dedup();
    out
}

/// The records that stay, newest first, at most `KEPT_RECORDS`.
pub fn kept_records(records: &[Value], stale: &[String]) -> Vec<Value> {
    let mut kept: Vec<Value> = records
        .iter()
        .filter(|record| !record["id"].as_str().is_some_and(|id| stale.iter().any(|gone| gone == id)))
        .cloned()
        .collect();
    kept.sort_by(|a, b| b["createdAt"].as_u64().unwrap_or(0).cmp(&a["createdAt"].as_u64().unwrap_or(0)));
    kept.truncate(KEPT_RECORDS);
    kept
}

/// What a space holds: its bytes, how many files, and its share of the whole.
pub fn space_row(id: &str, path: &str, bytes: u64, count: u64, total: u64) -> Value {
    let share = if total == 0 { 0 } else { (bytes.saturating_mul(100) / total).min(100) };
    json!({
        "id": id,
        "path": crate::bdots_agent_input::clip(path, 240),
        "bytes": bytes,
        "size": human_bytes(bytes),
        "files": count,
        "share": share,
    })
}

/// How long until the next sweep.
pub fn next_sweep_ms(last: Option<u64>, now: u64) -> u64 {
    match last {
        None => FIRST_SWEEP_MS.saturating_sub(now).max(0).min(FIRST_SWEEP_MS),
        Some(last) => last.saturating_add(SWEEP_EVERY_MS).saturating_sub(now),
    }
}

/// The sentence a sweep reports: what it freed, or that nothing was old enough.
pub fn sweep_line(freed: u64, files: u64) -> String {
    if freed == 0 {
        return "Nothing to clean".to_owned();
    }
    format!("Freed {} from {}", human_bytes(freed), file_count(files))
}

/// When the last sweep ran, in words for the card.
pub fn cleaned_line(cleaned_at: Option<u64>, now: u64) -> String {
    let Some(cleaned_at) = cleaned_at else {
        return NEVER_CLEANED.to_owned();
    };
    let elapsed = now.saturating_sub(cleaned_at);
    if elapsed < 60_000 {
        return "Just cleaned".to_owned();
    }
    let minutes = elapsed / 60_000;
    if minutes < 60 {
        return format!("Cleaned {minutes} min ago");
    }
    let hours = minutes / 60;
    if hours < 48 { format!("Cleaned {hours} h ago") } else { format!("Cleaned {} days ago", hours / 24) }
}

/// Whether a setting change means the sweep runs now rather than at its hour (a shorter keep).
pub fn shortens_keep(
    files_days: u64,
    other_files_days: u64,
    logs_days: u64,
    other_logs_days: u64,
    copy_mb: u64,
    other_copy_mb: u64,
) -> bool {
    (files_days > 0 && files_days != other_files_days) || logs_days != other_logs_days || copy_mb < other_copy_mb
}

/// Whether a space is worth a row: it holds something, or it is one of the measured four.
pub fn shows_row(bytes: u64) -> bool {
    bytes > 0
}

/// Summary rows for the card.
pub fn summary(files: u64, freed: u64, cleaned_at: Option<u64>, now: u64) -> Vec<(&'static str, String)> {
    vec![
        ("files", file_count(files)),
        ("freed", human_bytes(freed)),
        ("cleaned", cleaned_line(cleaned_at, now)),
        ("every", format!("{} h", SWEEP_EVERY_MS / 3_600_000)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(id: &str, created_at: u64) -> Value {
        json!({ "id": id, "createdAt": created_at })
    }

    #[test]
    fn constants() {
        assert_eq!(DAY_MS, 86_400_000);
        assert_eq!(FIRST_SWEEP_MS, 180_000);
        assert_eq!(SWEEP_EVERY_MS, 43_200_000);
        assert_eq!(ORPHAN_GRACE_MS, DAY_MS);
        assert_eq!(KEPT_RECORDS, 5_000);
        assert_eq!(UNITS.len(), 5);
        assert_eq!(NEVER_CLEANED, "Never cleaned");
    }

    #[test]
    fn sizes() {
        assert_eq!(human_bytes(0), "0 B");
        assert_eq!(human_bytes(999), "999 B");
        assert_eq!(human_bytes(1_000), "1 KB");
        assert_eq!(human_bytes(1_400), "1.4 KB");
        assert_eq!(human_bytes(1_000_000), "1 MB");
        assert_eq!(human_bytes(12_000_000_000), "12 GB");
        assert_eq!(human_bytes(1_500_000_000_000), "1.5 TB");
        assert_eq!(human_bytes(u64::MAX), "18.4 TB");
        assert_eq!(file_count(0), "0 files");
        assert_eq!(file_count(1), "1 file");
        assert_eq!(file_count(2), "2 files");
    }

    #[test]
    fn log_names() {
        assert!(is_log_file("appubot-2026-12-07.log"));
        assert!(!is_log_file("appubot-2026-12-07.txt"));
        assert!(!is_log_file("other-2026-12-07.log"));
        assert!(!is_log_file("appubot-2026-12-7.log"));
        assert!(!is_log_file("appubot-20261207.log"));
        assert!(!is_log_file("appubot-20x6-12-07.log"));
        assert!(!is_log_file("appubot-.log"));
        assert!(!is_log_file(""));
        assert_eq!(log_date("appubot-2026-12-07.log"), Some("2026-12-07"));
        assert_eq!(log_date("appubot-2026-12-07.txt"), None);
    }

    #[test]
    fn ages() {
        let now = 100 * DAY_MS;
        assert_eq!(cutoff_ms(0, now), None);
        assert_eq!(cutoff_ms(7, now), Some(93 * DAY_MS));
        assert_eq!(cutoff_ms(7, DAY_MS), Some(0));
        assert!(!is_old(95 * DAY_MS, 7, now));
        assert!(is_old(92 * DAY_MS, 7, now));
        assert!(!is_old(0, 0, now));
        assert!(!log_is_old(95 * DAY_MS, 7, now));
        assert!(log_is_old(92 * DAY_MS, 7, now));
        assert!(may_remove_orphan(false, now - DAY_MS, now));
        assert!(!may_remove_orphan(false, now - 1_000, now));
        assert!(!may_remove_orphan(true, now - 10 * DAY_MS, now));
    }

    #[test]
    fn stale_and_kept() {
        let now = 100 * DAY_MS;
        let records = vec![
            record("a", 95 * DAY_MS),
            record("b", 90 * DAY_MS),
            record("c", 90 * DAY_MS),
            record("d", 99 * DAY_MS),
        ];
        let stale = stale_ids(&records, 7, now);
        assert_eq!(stale, ["b", "c"]);
        let kept = kept_records(&records, &stale);
        assert_eq!(kept.len(), 2);
        assert_eq!(kept[0]["id"], "d");
        assert_eq!(kept[1]["id"], "a");
        assert!(stale_ids(&records, 0, now).is_empty());
        assert_eq!(kept_records(&[], &[]).len(), 0);
    }

    #[test]
    fn rows_and_waits() {
        let row = space_row("files", "/data/files", 500, 3, 1_000);
        assert_eq!(row["size"], "500 B");
        assert_eq!(row["share"], 50);
        assert_eq!(row["files"], 3);
        let empty = space_row("logs", "/data/logs", 0, 0, 0);
        assert_eq!(empty["share"], 0);
        assert_eq!(empty["size"], "0 B");
        assert!(shows_row(1));
        assert!(!shows_row(0));
        assert_eq!(next_sweep_ms(None, 0), FIRST_SWEEP_MS);
        assert_eq!(next_sweep_ms(Some(0), 0), SWEEP_EVERY_MS);
        assert_eq!(next_sweep_ms(Some(1_000), 2_000), SWEEP_EVERY_MS - 1_000);
    }

    #[test]
    fn words() {
        assert_eq!(sweep_line(0, 0), "Nothing to clean");
        assert_eq!(sweep_line(1_500, 1), "Freed 1.5 KB from 1 file");
        assert_eq!(cleaned_line(None, 0), NEVER_CLEANED);
        assert_eq!(cleaned_line(Some(1_000), 30_000), "Just cleaned");
        assert_eq!(cleaned_line(Some(0), 5 * 60_000), "Cleaned 5 min ago");
        assert_eq!(cleaned_line(Some(0), 3 * 3_600_000), "Cleaned 3 h ago");
        assert_eq!(cleaned_line(Some(0), 5 * DAY_MS), "Cleaned 5 days ago");
        assert!(shortens_keep(3, 7, 7, 7, 10, 10));
        assert!(shortens_keep(7, 7, 3, 7, 10, 10));
        assert!(shortens_keep(7, 7, 7, 7, 5, 10));
        assert!(!shortens_keep(7, 7, 7, 7, 10, 10));
        assert!(!shortens_keep(0, 7, 7, 7, 10, 10));
        assert_eq!(summary(2, 0, None, 0).len(), 4);
    }
}
