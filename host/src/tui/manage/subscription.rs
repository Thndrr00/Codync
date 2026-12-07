//! Codync Cloud's plan, hosted computer, limits and links, with the two actions this computer may
//! take without a browser: retry provisioning and prepare a setup bundle to move off it. Both ask
//! for a confirmation first, because either changes the plan's state on the provider or writes the
//! computer's bundle note.
use super::super::app::{After, App, Overlay};
use super::Reply;
use crossterm::event::{KeyCode, KeyEvent};
use serde_json::{Value, json};

/// The action waiting for `y`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Confirm {
    Retry,
    Prepare,
}

pub struct Subscription {
    pub data: Option<Value>,
    pub error: Option<String>,
    pub scroll: usize,
    /// Whether an action is on its way to the host.
    pub busy: bool,
    pub confirm: Option<Confirm>,
}

impl Subscription {
    pub fn idle() -> Self {
        Self { data: None, error: None, scroll: 0, busy: false, confirm: None }
    }

    fn can_retry(&self) -> bool {
        self.data.as_ref().is_some_and(|data| data["actions"]["canRetry"] == true)
    }

    fn can_prepare(&self) -> bool {
        self.data
            .as_ref()
            .is_some_and(|data| data["actions"]["canPrepareMigration"] == true && data["migration"]["state"] == "none")
    }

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
        if data["plan"] == "local" && data["migration"]["state"] == "none" && !self.can_prepare() {
            rows.push(("Moving this computer".into(), "Prepare a setup bundle from the desktop app.".into()));
        }
        // The actions this terminal can offer, named where a person reads them.
        if self.can_retry() {
            rows.push(("Try again".into(), "p asks the provider to set up or check the computer again".into()));
        }
        if self.can_prepare() {
            rows.push((
                "Prepare my setup".into(),
                "m records the bundle a hosted computer imports; the desktop saves the file".into(),
            ));
        }
        for event in data["activity"].as_array().into_iter().flatten() {
            rows.push((text(event, "action"), event["at"].as_i64().map(when).unwrap_or_default()));
        }
        if let Some(warning) = data["warning"].as_str() {
            rows.push(("Review".into(), warning.into()));
        }
        rows
    }

    pub fn footer(&self) -> &'static str {
        if let Some(confirm) = self.confirm {
            match confirm {
                Confirm::Retry => "y tries provisioning again · esc cancels",
                Confirm::Prepare => "y prepares the setup bundle · esc cancels",
            }
        } else if self.busy {
            "Waiting for the host…"
        } else {
            " up/down scroll | p try again | m prepare setup | r refresh | esc close"
        }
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
        self.overlays.push(Overlay::Subscription(Subscription::idle()));
    }

    pub(in crate::tui) fn subscription_key(&mut self, mut s: Subscription, k: KeyEvent) -> Option<Overlay> {
        if s.busy {
            return Some(Overlay::Subscription(s));
        }
        if let Some(confirm) = s.confirm.take() {
            match k.code {
                KeyCode::Char('y') => {
                    let (method, reply) = match confirm {
                        Confirm::Retry => ("retrySubscriptionProvisioning", Reply::SubscriptionRetried),
                        Confirm::Prepare => ("prepareSubscriptionMigration", Reply::SubscriptionPrepared),
                    };
                    self.call(method, json!({}), After::Sheet(reply));
                    s.busy = true;
                    s.error = None;
                }
                KeyCode::Esc => {}
                _ => s.confirm = Some(confirm),
            }
            return Some(Overlay::Subscription(s));
        }
        match k.code {
            KeyCode::Esc | KeyCode::Char('q') => return None,
            KeyCode::Down | KeyCode::Char('j') => {
                s.scroll = (s.scroll + 1).min(s.rows().len().saturating_sub(1));
            }
            KeyCode::Up | KeyCode::Char('k') => s.scroll = s.scroll.saturating_sub(1),
            KeyCode::PageDown => s.scroll = (s.scroll + 10).min(s.rows().len().saturating_sub(1)),
            KeyCode::PageUp => s.scroll = s.scroll.saturating_sub(10),
            KeyCode::Char('p') => {
                if s.can_retry() {
                    s.confirm = Some(Confirm::Retry);
                } else {
                    self.flash("Nothing is waiting to be set up");
                }
            }
            KeyCode::Char('m') => {
                if s.can_prepare() {
                    s.confirm = Some(Confirm::Prepare);
                } else {
                    self.flash("The setup bundle is already ready, or this computer can't prepare one");
                }
            }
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

#[cfg(test)]
mod tests {
    use super::*;

    fn status(actions: Value) -> Subscription {
        Subscription {
            data: Some(json!({
                "plan": "managed", "status": "failed", "notice": "It failed", "nextStep": "Try again",
                "provider": {"available": true, "notice": ""}, "actions": actions,
                "migration": {"state": "none"}, "activity": [], "limits": {}, "usage": {},
            })),
            ..Subscription::idle()
        }
    }

    #[test]
    fn the_actions_follow_the_host_the_same_way_the_apps_do() {
        let retry = status(json!({"canRetry": true, "canPrepareMigration": false}));
        assert!(retry.can_retry() && !retry.can_prepare());
        assert!(retry.rows().iter().any(|(label, _)| label == "Try again"));
        let both = status(json!({"canRetry": false, "canPrepareMigration": true}));
        assert!(both.can_prepare());
        assert!(both.rows().iter().any(|(label, _)| label == "Prepare my setup"));
        let ready = Subscription {
            data: Some(json!({"plan": "local", "actions": {"canRetry": false, "canPrepareMigration": true},
                "migration": {"state": "ready"}, "provider": {}, "limits": {}, "usage": {}})),
            ..Subscription::idle()
        };
        assert!(!ready.can_prepare(), "a ready bundle is not prepared again from the terminal");
    }

    #[test]
    fn a_confirmation_names_the_action_it_guards() {
        let mut sheet = status(json!({"canRetry": true, "canPrepareMigration": false}));
        sheet.confirm = Some(Confirm::Retry);
        assert!(sheet.footer().starts_with("y tries provisioning"));
        sheet.confirm = Some(Confirm::Prepare);
        assert!(sheet.footer().contains("setup bundle"));
        sheet.confirm = None;
        sheet.busy = true;
        assert_eq!(sheet.footer(), "Waiting for the host…");
    }
}
