//! Encrypted cloud backups from the terminal: schedule, run, list, preview/restore and the recovery code.
use crossterm::event::{KeyCode, KeyEvent};
use serde_json::{Value, json};

use super::super::app::{After, App, Editor, Overlay};
use super::Reply;

pub struct Backup {
    pub status: Option<Value>,
    pub preview: Option<Value>,
    pub report: Option<Value>,
    pub error: Option<String>,
    pub scroll: usize,
    pub selected: usize,
    /// The restore waits for `y`.
    pub confirm: bool,
    /// The delete waits for `y`.
    pub delete_confirm: bool,
    /// Keep both sides of a restore conflict instead of what is here.
    pub keep_both: bool,
    /// The recovery code field has the keys.
    pub typing: bool,
    pub recovery: Editor,
    pub revealed: Option<Value>,
    pub busy: bool,
}

impl Backup {
    pub fn rows(&self) -> Vec<(String, String)> {
        let mut rows = Vec::new();
        if let Some(status) = &self.status {
            let cadence = status["cadence"].as_str().unwrap_or("daily");
            let weekday = status["weekday"].as_u64().unwrap_or(1);
            let hour = status["hour"].as_u64().unwrap_or(3);
            rows.push((
                "Schedule".into(),
                format!(
                    "{} · {} at {:02}:00{}",
                    if status["enabled"] == true { "on" } else { "off" },
                    cadence,
                    hour,
                    if cadence == "weekly" { format!(" on weekday {weekday}") } else { String::new() }
                ),
            ));
            rows.push((
                "Cloud".into(),
                if status["cloudReady"] == true { "ready".into() } else { "sign in and add this computer".into() },
            ));
            rows.push((
                "Key fingerprint".into(),
                status["keyFingerprint"].as_str().unwrap_or("not created yet").into(),
            ));
            if let Some(reason) = status["lastError"].as_str().filter(|reason| !reason.is_empty()) {
                let at = status["lastErrorAt"].as_i64().map(|at| format!("{} · ", when(Some(at))));
                rows.push(("Last backup failed".into(), format!("{}{reason}", at.unwrap_or_default())));
                rows.push((
                    "Trying again".into(),
                    status["retryAt"]
                        .as_i64()
                        .map(|at| when(Some(at)))
                        .unwrap_or_else(|| "not retried: fix the backup setting first, or back up now".into()),
                ));
            }
            for (index, record) in status["backups"].as_array().into_iter().flatten().enumerate() {
                rows.push((
                    format!("{} {}", if index == self.selected { ">" } else { " " }, text(record, "id")),
                    format!("{} · {} bytes", when(record["createdAt"].as_i64()), record["size"].as_u64().unwrap_or(0)),
                ));
            }
            if status["backups"].as_array().is_none_or(Vec::is_empty) {
                rows.push(("No backups in the cloud yet.".into(), String::new()));
            }
            rows.push((
                "Keys".into(),
                "e on/off · c daily/weekly · h hour · w weekday · F5 back up now · F6 list".into(),
            ));
            rows.push(("Restore".into(), "tab backup · b keep both · F7 preview · F8 restore · y confirms".into()));
            rows.push(("Recovery".into(), "F9 show code · F10 type a code · Enter use it".into()));
            rows.push(("Delete".into(), "F4 delete the chosen backup · y confirms".into()));
            if self.needs_key() {
                rows.push((
                    "Restore needs the key".into(),
                    "this computer has none: press F10 and enter the recovery code first".into(),
                ));
            }
        } else if self.error.is_none() {
            rows.push(("Reading the backup status…".into(), String::new()));
        }
        if let Some(preview) = &self.preview {
            rows.push(("Preview".into(), String::new()));
            for section in preview["sections"].as_array().into_iter().flatten() {
                rows.push((
                    text(section, "section"),
                    format!(
                        "{} new · {} conflicts · {} already here",
                        section["new"].as_u64().unwrap_or(0),
                        section["conflicts"].as_u64().unwrap_or(0),
                        section["same"].as_u64().unwrap_or(0)
                    ),
                ));
                for item in section["items"].as_array().into_iter().flatten() {
                    rows.push((text(item, "title"), format!("{} — {}", text(item, "status"), text(item, "detail"))));
                }
            }
        }
        if let Some(report) = &self.report {
            rows.push(("Restored".into(), String::new()));
            for section in report["sections"].as_array().into_iter().flatten() {
                rows.push((
                    text(section, "section"),
                    format!(
                        "{} imported · {} skipped",
                        section["imported"].as_u64().unwrap_or(0),
                        section["skipped"].as_u64().unwrap_or(0)
                    ),
                ));
            }
            for failure in report["failed"].as_array().into_iter().flatten() {
                rows.push((text(failure, "title"), text(failure, "error")));
            }
        }
        if let Some(revealed) = &self.revealed {
            rows.push(("Recovery code".into(), text(revealed, "key")));
            rows.push(("Keep it private".into(), text(revealed, "notice")));
        }
        if self.typing {
            rows.push(("Recovery code".into(), self.recovery.text.clone()));
        }
        if self.confirm {
            rows.push(("Restore this backup?".into(), "y confirms; any other key cancels".into()));
        }
        if self.delete_confirm {
            rows.push(("Delete this backup?".into(), "y deletes it from the cloud; any other key cancels".into()));
        }
        rows
    }

    fn body(&self) -> Option<Value> {
        let status = self.status.as_ref()?;
        let id = status["backups"].as_array()?.get(self.selected)?["id"].as_str()?.to_owned();
        Some(json!({
            "id": id,
            "sections": ["bots", "routines", "memory", "artifacts", "settings"],
            "resolution": if self.keep_both { "keepBoth" } else { "skip" },
        }))
    }

    /// The chosen backup, when there is one to delete.
    fn chosen(&self) -> Option<Value> {
        self.status.as_ref()?.get("backups")?.as_array()?.get(self.selected)?.get("id").cloned()
    }

    /// This computer has no backup key yet, so a preview or restore would ask for the code first.
    fn needs_key(&self) -> bool {
        self.status.as_ref().is_some_and(|status| status["keyFingerprint"].is_null())
    }
}

fn text(value: &Value, key: &str) -> String {
    value[key].as_str().unwrap_or_default().to_owned()
}

fn when(at: Option<i64>) -> String {
    at.map(crate::tui::view::when).unwrap_or_default()
}

fn schedule_body(status: &Value, change: &str, value: &Value) -> Value {
    let mut body = json!({
        "enabled": status["enabled"].as_bool().unwrap_or(false),
        "cadence": status["cadence"].as_str().unwrap_or("daily"),
        "hour": status["hour"].as_u64().unwrap_or(3),
        "weekday": status["weekday"].as_u64().unwrap_or(1),
    });
    body[change] = value.clone();
    body
}

impl App {
    pub fn open_backup(&mut self) {
        self.sheet("backupStatus", json!({}), Reply::Backup);
        self.overlays.push(Overlay::Backup(Backup {
            status: None,
            preview: None,
            report: None,
            error: None,
            scroll: 0,
            selected: 0,
            confirm: false,
            delete_confirm: false,
            keep_both: false,
            typing: false,
            recovery: Editor::default(),
            revealed: None,
            busy: false,
        }));
    }

    pub(in crate::tui) fn backup_key(&mut self, mut s: Backup, k: KeyEvent) -> Option<Overlay> {
        if s.typing {
            match k.code {
                KeyCode::Esc => s.typing = false,
                KeyCode::Enter => {
                    let code = s.recovery.text.trim().to_owned();
                    if !code.is_empty() {
                        self.call("recoverBackupKey", json!({"key": code}), After::Sheet(Reply::BackupKeyUsed));
                        s.busy = true;
                        s.typing = false;
                    }
                }
                _ => {
                    s.recovery.key(k);
                }
            }
            return Some(Overlay::Backup(s));
        }
        match k.code {
            KeyCode::Esc if s.confirm => s.confirm = false,
            KeyCode::Esc if s.delete_confirm => s.delete_confirm = false,
            KeyCode::Esc => return None,
            KeyCode::Char('e') => {
                if let Some(status) = &s.status {
                    let enabled = status["enabled"] != true;
                    self.call(
                        "setBackupSchedule",
                        schedule_body(status, "enabled", &json!(enabled)),
                        After::Sheet(Reply::Backup),
                    );
                    s.busy = true;
                }
            }
            KeyCode::Char('c') => {
                if let Some(status) = &s.status {
                    let cadence = if status["cadence"] == "weekly" { "daily" } else { "weekly" };
                    self.call(
                        "setBackupSchedule",
                        schedule_body(status, "cadence", &json!(cadence)),
                        After::Sheet(Reply::Backup),
                    );
                    s.busy = true;
                }
            }
            KeyCode::Char('h') => {
                if let Some(status) = &s.status {
                    let hour = (status["hour"].as_u64().unwrap_or(2) + 1) % 24;
                    self.call(
                        "setBackupSchedule",
                        schedule_body(status, "hour", &json!(hour)),
                        After::Sheet(Reply::Backup),
                    );
                    s.busy = true;
                }
            }
            KeyCode::Char('w') => {
                if let Some(status) = &s.status {
                    let weekday = status["weekday"].as_u64().unwrap_or(1) % 7 + 1;
                    self.call(
                        "setBackupSchedule",
                        schedule_body(status, "weekday", &json!(weekday)),
                        After::Sheet(Reply::Backup),
                    );
                    s.busy = true;
                }
            }
            KeyCode::F(5) => {
                self.call("runBackup", json!({}), After::Sheet(Reply::BackupRan));
                s.busy = true;
            }
            KeyCode::F(6) => {
                self.call("backupList", json!({}), After::Sheet(Reply::Backup));
                s.busy = true;
            }
            KeyCode::F(4) if s.chosen().is_some() => s.delete_confirm = true,
            KeyCode::Char('b') => {
                s.keep_both = !s.keep_both;
                s.preview = None;
                s.confirm = false;
                s.delete_confirm = false;
            }
            KeyCode::F(7) => {
                // Without a key the preview would ask for the code: say so here instead of a broken call.
                if s.needs_key() {
                    s.error = Some("Enter the recovery code first (F10)".into());
                } else if let Some(mut body) = s.body() {
                    if let Some(home) = dirs::home_dir() {
                        body["cwd"] = home.to_string_lossy().into_owned().into();
                    }
                    self.call("previewBackup", body, After::Sheet(Reply::BackupPreview));
                    s.busy = true;
                    s.confirm = false;
                    s.delete_confirm = false;
                }
            }
            KeyCode::F(8) if s.preview.is_some() => {
                s.confirm = true;
                s.delete_confirm = false;
            }
            KeyCode::Char('y') if s.confirm => {
                s.confirm = false;
                if let Some(mut body) = s.body() {
                    if let Some(home) = dirs::home_dir() {
                        body["cwd"] = home.to_string_lossy().into_owned().into();
                    }
                    self.call("restoreBackup", body, After::Sheet(Reply::BackupRestored));
                    s.busy = true;
                }
            }
            KeyCode::Char('y') if s.delete_confirm => {
                s.delete_confirm = false;
                if let Some(id) = s.chosen() {
                    self.call("deleteBackup", json!({ "id": id }), After::Sheet(Reply::BackupDeleted));
                    s.busy = true;
                }
            }
            KeyCode::Char('y') => {
                s.confirm = false;
                s.delete_confirm = false;
            }
            KeyCode::F(9) => {
                self.call("revealBackupKey", json!({}), After::Sheet(Reply::BackupKeyRevealed));
                s.busy = true;
            }
            KeyCode::F(10) => {
                s.typing = true;
                s.recovery.clear();
            }
            KeyCode::Tab => {
                let count = s.status.as_ref().and_then(|v| v["backups"].as_array()).map_or(0, Vec::len);
                s.selected = if count == 0 { 0 } else { (s.selected + 1) % count };
                // The chosen backup changed: an open confirmation was for the other one.
                s.confirm = false;
                s.delete_confirm = false;
            }
            KeyCode::Down | KeyCode::Char('j') => s.scroll = (s.scroll + 1).min(s.rows().len().saturating_sub(1)),
            KeyCode::Up | KeyCode::Char('k') => s.scroll = s.scroll.saturating_sub(1),
            KeyCode::PageDown => s.scroll = (s.scroll + 10).min(s.rows().len().saturating_sub(1)),
            KeyCode::PageUp => s.scroll = s.scroll.saturating_sub(10),
            _ => {}
        }
        Some(Overlay::Backup(s))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn screen(status: Value) -> Backup {
        Backup {
            status: Some(status),
            preview: None,
            report: None,
            error: None,
            scroll: 0,
            selected: 0,
            confirm: false,
            delete_confirm: false,
            keep_both: false,
            typing: false,
            recovery: Editor::default(),
            revealed: None,
            busy: false,
        }
    }

    #[test]
    fn the_schedule_body_changes_one_field_and_keeps_the_rest() {
        let status = json!({"enabled": false, "cadence": "weekly", "hour": 4, "weekday": 2});
        let body = schedule_body(&status, "enabled", &json!(true));
        assert_eq!(body["enabled"], true);
        assert_eq!(body["cadence"], "weekly");
        assert_eq!(body["hour"], 4);
    }

    #[test]
    fn a_failed_schedule_shows_why_and_when_it_retries() {
        let rows = screen(json!({
            "enabled": true, "cadence": "daily", "hour": 3, "weekday": 1, "cloudReady": true,
            "keyFingerprint": "abcd", "backups": [],
            "lastError": "the Codync cloud is unreachable", "lastErrorAt": 1_700_000_000_000i64,
            "retryAt": 1_700_000_300_000i64
        }))
        .rows();
        let failed = rows.iter().find(|(label, _)| label == "Last backup failed").expect("the failure is listed");
        assert!(failed.1.contains("the Codync cloud is unreachable"), "{}", failed.1);
        let retry = rows.iter().find(|(label, _)| label == "Trying again").expect("the retry is listed");
        assert!(!retry.1.is_empty(), "a retry shows when it is due");
    }

    #[test]
    fn a_manual_failure_says_nothing_retries_it() {
        let rows = screen(json!({
            "enabled": false, "cadence": "daily", "hour": 3, "weekday": 1, "cloudReady": true,
            "keyFingerprint": "abcd", "backups": [], "lastError": "This account is too large for a cloud backup",
            "lastErrorAt": 1_700_000_000_000i64
        }))
        .rows();
        let retry = rows.iter().find(|(label, _)| label == "Trying again").expect("the row says so");
        assert!(retry.1.contains("not retried"), "{}", retry.1);
    }

    #[test]
    fn deleting_asks_first_and_names_the_chosen_backup() {
        let mut s = screen(json!({
            "enabled": true, "cloudReady": true, "keyFingerprint": "abcd",
            "backups": [{"id": "bkp-1", "size": 1, "createdAt": 1}, {"id": "bkp-2", "size": 2, "createdAt": 2}]
        }));
        s.selected = 1;
        assert_eq!(s.chosen().and_then(|id| id.as_str().map(str::to_owned)), Some("bkp-2".to_owned()));
        // Before `y` the confirm row is absent; after it the screen asks.
        assert!(!s.rows().iter().any(|(label, _)| label == "Delete this backup?"));
        s.delete_confirm = true;
        assert!(s.rows().iter().any(|(label, _)| label == "Delete this backup?"), "a second tap deletes");
    }

    #[test]
    fn with_no_backups_there_is_nothing_to_delete() {
        let s = screen(json!({"enabled": true, "cloudReady": true, "keyFingerprint": "abcd", "backups": []}));
        assert!(s.chosen().is_none(), "an empty list offers no delete");
    }

    #[test]
    fn a_computer_without_a_key_says_to_enter_the_code_first() {
        let rows = screen(json!({"enabled": true, "cloudReady": true, "keyFingerprint": null, "backups": []})).rows();
        let hint = rows.iter().find(|(label, _)| label == "Restore needs the key").expect("the hint is shown");
        assert!(hint.1.contains("F10"), "{}", hint.1);
        let with_key = screen(json!({"enabled": true, "cloudReady": true, "keyFingerprint": "abcd", "backups": []}));
        assert!(!with_key.rows().iter().any(|(label, _)| label == "Restore needs the key"));
    }
}
