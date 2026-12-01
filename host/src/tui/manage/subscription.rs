//! Codync Cloud's plan, hosted computer, limits and links. Read-only in the terminal: provisioning
//! and billing need a browser.
use super::super::app::{App, Overlay};
use super::Reply;
use crossterm::event::{KeyCode, KeyEvent};
use serde_json::{Value, json};

pub struct Subscription {
    pub data: Option<Value>,
    pub error: Option<String>,
    pub scroll: usize,
}

impl Subscription {
    pub fn rows(&self) -> Vec<(String, String)> {
        let Some(data) = &self.data else { return vec![] };
        let mut rows = vec![
            ("State".into(), text(data, "notice")),
            ("Next".into(), text(data, "nextStep")),
            ("Plan".into(), format!("{} · {}", text(data, "plan"), text(data, "status"))),
            ("Provider".into(), text(&data["provider"], "notice")),
        ];
        if data["plan"] == "managed" && data["provider"]["available"] != true {
            rows.push(("Provider setup".into(), text(data, "warning")));
        }
        if let Some(computer) = data["hostedComputer"].as_object() {
            rows.push(("Cloud computer".into(), text(&Value::Object(computer.clone()), "name")));
            rows.push(("Its state".into(), text(&Value::Object(computer.clone()), "state")));
            for key in ["address", "region"] {
                let value = text(&Value::Object(computer.clone()), key);
                if !value.is_empty() {
                    rows.push((title(key), value));
                }
            }
        }
        if data["plan"] == "managed" {
            limits(data, &mut rows);
        }
        if let Some(at) = data["periodEnd"].as_i64() {
            rows.push(("Period ends".into(), when(at)));
        }
        if let Some(at) = data["graceEndsAt"].as_i64() {
            rows.push(("Grace ends".into(), when(at)));
        }
        if let Some(at) = data["keepStoppedUntil"].as_i64() {
            rows.push(("Disk kept until".into(), when(at)));
        }
        if let Some(url) = data["plansUrl"].as_str() {
            rows.push(("Plans".into(), url.into()));
        }
        if let Some(url) = data["manageUrl"].as_str() {
            rows.push(("Manage billing".into(), url.into()));
        }
        if data["migration"]["state"] == "ready" {
            let migration = &data["migration"];
            rows.push((
                "Setup bundle".into(),
                format!(
                    "{} bots · {} routines · {} notes · {} artifacts",
                    number(migration, "bots"),
                    number(migration, "routines"),
                    number(migration, "memoryNotes"),
                    number(migration, "artifacts")
                ),
            ));
        }
        if data["plan"] == "local" && data["migration"]["state"] == "none" {
            rows.push(("Moving this computer".into(), "Prepare a setup bundle from the desktop app.".into()));
        }
        for event in data["activity"].as_array().into_iter().flatten() {
            rows.push((text(event, "action"), event["at"].as_i64().map(when).unwrap_or_default()));
        }
        if let Some(warning) = data["warning"].as_str() {
            rows.push(("Review".into(), warning.into()));
        }
        rows
    }
}

fn limits(data: &Value, rows: &mut Vec<(String, String)>) {
    let limits = &data["limits"];
    let usage = &data["usage"];
    let hosted = limits["hostedComputers"].as_u64().unwrap_or(0);
    if hosted > 0 {
        let used = usage["hostedComputers"].as_u64().unwrap_or(if data["hostedComputer"].is_object() { 1 } else { 0 });
        rows.push(("Hosted computers".into(), format!("{used} of {hosted}")));
    }
    let cpu_limit = limits["cpuHoursPerMonth"].as_f64().unwrap_or(0.0);
    let cpu = usage["cpuHours"].as_f64().unwrap_or(0.0);
    if cpu_limit > 0.0 || cpu > 0.0 {
        rows.push((
            "CPU this month".into(),
            if cpu_limit > 0.0 { format!("{cpu} of {cpu_limit} hours") } else { format!("{cpu} hours") },
        ));
    }
    let storage_limit = limits["storageGb"].as_f64().unwrap_or(0.0);
    let storage = usage["storageGb"].as_f64().unwrap_or(0.0);
    if storage_limit > 0.0 || storage > 0.0 {
        rows.push((
            "Storage".into(),
            if storage_limit > 0.0 { format!("{storage} of {storage_limit} GB") } else { format!("{storage} GB") },
        ));
    }
    let vcpus = limits["vcpus"].as_u64().unwrap_or(0);
    let memory = limits["memoryGb"].as_u64().unwrap_or(0);
    let disk = limits["diskGb"].as_u64().unwrap_or(0);
    if vcpus > 0 || memory > 0 || disk > 0 {
        rows.push(("Included computer".into(), format!("{vcpus} vCPU · {memory} GB RAM · {disk} GB disk")));
    }
    let backups = limits["backupDays"].as_u64().unwrap_or(0);
    if backups > 0 {
        rows.push(("Daily backups".into(), format!("{backups} days")));
    }
}

fn text(value: &Value, key: &str) -> String {
    value[key].as_str().unwrap_or_default().into()
}

fn number(value: &Value, key: &str) -> String {
    value[key].as_u64().map(|number| number.to_string()).unwrap_or_default()
}

fn title(key: &str) -> String {
    let mut letters = key.chars();
    letters.next().map(|first| first.to_uppercase().collect::<String>()).unwrap_or_default() + letters.as_str()
}

fn when(at: i64) -> String {
    crate::tui::view::when(at)
}

impl App {
    pub fn open_subscription(&mut self) {
        self.sheet("subscriptionStatus", json!({}), Reply::Subscription);
        self.overlays.push(Overlay::Subscription(Subscription { data: None, error: None, scroll: 0 }));
    }

    pub(in crate::tui) fn subscription_key(&mut self, mut s: Subscription, k: KeyEvent) -> Option<Overlay> {
        match k.code {
            KeyCode::Esc | KeyCode::Char('q') => return None,
            KeyCode::Down | KeyCode::Char('j') => s.scroll = (s.scroll + 1).min(s.rows().len().saturating_sub(1)),
            KeyCode::Up | KeyCode::Char('k') => s.scroll = s.scroll.saturating_sub(1),
            KeyCode::Char('r') => {
                self.sheet("subscriptionStatus", json!({}), Reply::Subscription);
                s.data = None;
                s.error = None;
                s.scroll = 0;
            }
            _ => {}
        }
        Some(Overlay::Subscription(s))
    }
}
