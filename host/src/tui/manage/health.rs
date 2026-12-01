//! Extension health: connector tests and enablement, vault references, the plugin review queue and
//! the ACP adapter panel. The terminal has the full actions; values are typed only when a provider
//! key is rotated and never come back.

use crossterm::event::{KeyCode, KeyEvent};
use serde_json::{Value, json};

use super::super::app::{App, Editor, Overlay};
use super::Reply;

pub struct Health {
    pub data: Option<Value>,
    pub error: Option<String>,
    pub busy: bool,
    pub cursor: usize,
    pub scroll: usize,
    pub mode: HealthMode,
}

#[derive(Clone, PartialEq, Eq)]
enum Target {
    Connector(String),
    Credential(String),
    Plugin { id: String, version: String },
}

#[derive(Clone)]
pub enum Pending {
    TestConnector(String),
    ToggleConnector(String, bool),
    Reinstall(String),
    TestCredential(String),
    Rotate(String, Option<String>),
    Approve(String, String),
    Revoke(String, String),
}

#[derive(Clone)]
pub enum HealthMode {
    Browse,
    Confirm(Pending, String),
    Rotate(String, Editor),
}

struct Row {
    label: String,
    detail: String,
    target: Option<Target>,
}

impl Health {
    /// The page's lines, with the selected actionable row marked.
    pub fn lines(&self) -> Vec<(String, String)> {
        self.rows().into_iter().map(|row| (row.label, row.detail)).collect()
    }

    pub fn footer(&self) -> String {
        match &self.mode {
            HealthMode::Confirm(_, prompt) => format!(" {prompt} y confirm · esc cancel"),
            HealthMode::Rotate(_, editor) => format!(" New value: {} · enter save · esc cancel", editor.text),
            HealthMode::Browse => {
                " ↑↓ select · t test · x on/off · i reinstall · o rotate · a approve · v revoke · r refresh · esc close"
                    .into()
            }
        }
    }

    fn rows(&self) -> Vec<Row> {
        let Some(data) = &self.data else { return Vec::new() };
        let mut rows = Vec::new();
        rows.push(Row { label: "Connectors".into(), detail: String::new(), target: None });
        for item in data["connectors"]["items"].as_array().into_iter().flatten() {
            let id = text(item, "id").to_owned();
            let mut detail = format!(
                "{} · {} · {} tools",
                if item["enabled"] == true { "on" } else { "off" },
                text(item, "auth"),
                item["toolCount"].as_u64().unwrap_or(0)
            );
            if let Some(failure) = item.get("lastFailure").filter(|failure| failure.is_object()) {
                detail.push_str(&format!(" · {}: {}", text(failure, "kind"), text(failure, "message")));
            }
            rows.push(Row { label: text(item, "name").to_owned(), detail, target: Some(Target::Connector(id)) });
        }
        rows.push(Row { label: "Credentials".into(), detail: "references only".into(), target: None });
        for item in data["credentials"]["items"].as_array().into_iter().flatten() {
            let id = text(item, "id").to_owned();
            let detail = format!(
                "{} · {}{}",
                text(item, "serviceName"),
                if item["requiresValue"] == true { "needs a new value" } else { "rotates here" },
                if item["updatedAt"].is_number() { " · updated" } else { "" }
            );
            rows.push(Row { label: text(item, "label").to_owned(), detail, target: Some(Target::Credential(id)) });
        }
        let activity = data["credentialAudit"]["lines"].as_array().map_or(0, Vec::len);
        if activity > 0 {
            rows.push(Row { label: "Credential activity".into(), detail: format!("{activity} lines"), target: None });
            for line in data["credentialAudit"]["lines"].as_array().into_iter().flatten().take(5) {
                rows.push(Row {
                    label: format!("  {}", text(line, "action")),
                    detail: text(line, "detail").to_owned(),
                    target: None,
                });
            }
        }
        rows.push(Row {
            label: "Plugin review".into(),
            detail: "nothing installs until approved".into(),
            target: None,
        });
        for item in data["plugins"]["items"].as_array().into_iter().flatten() {
            let target = Target::Plugin { id: text(item, "id").to_owned(), version: text(item, "version").to_owned() };
            let detail = format!(
                "{} · {} · {} files · {}",
                text(item, "kind"),
                text(item, "version"),
                item["fileCount"].as_u64().unwrap_or(0),
                item["permissions"]["actions"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .collect::<Vec<_>>()
                    .join(" ")
            );
            rows.push(Row { label: text(item, "title").to_owned(), detail, target: Some(target) });
            if let Some(diff) = item.get("diff").filter(|diff| diff.is_object()) {
                let files = &diff["files"];
                rows.push(Row {
                    label: format!("  changes since {}", text(item, "diffFrom")),
                    detail: format!(
                        "+ {} · ~ {} · − {}",
                        files["added"].as_array().map_or(0, Vec::len),
                        files["changed"].as_array().map_or(0, Vec::len),
                        files["removed"].as_array().map_or(0, Vec::len)
                    ),
                    target: None,
                });
                for capability in diff["manifest"]["capabilitiesAdded"].as_array().into_iter().flatten() {
                    rows.push(Row {
                        label: format!("  new permission: {}", capability.as_str().unwrap_or_default()),
                        detail: "approving this version grants it".into(),
                        target: None,
                    });
                }
            }
            for file in item["files"].as_array().into_iter().flatten().take(5) {
                rows.push(Row {
                    label: format!("  {}", text(file, "path")),
                    detail: format!("{} bytes", file["size"].as_u64().unwrap_or(0)),
                    target: None,
                });
            }
        }
        rows.push(Row { label: "Agent adapters".into(), detail: "workarounds and failures".into(), target: None });
        for adapter in data["adapters"]["adapters"].as_array().into_iter().flatten() {
            rows.push(Row {
                label: text(adapter, "name").to_owned(),
                detail: format!(
                    "{} · {} · {} workarounds · {} upstream issues",
                    text(&adapter["health"], "message"),
                    adapter["version"].as_str().unwrap_or("version unknown"),
                    adapter["workarounds"].as_array().map_or(0, Vec::len),
                    adapter["upstreamIssues"].as_array().map_or(0, Vec::len)
                ),
                target: None,
            });
            for workaround in adapter["workarounds"].as_array().into_iter().flatten() {
                let upstream = text(workaround, "upstream");
                let detail = if upstream.is_empty() {
                    format!("{} · {}", text(workaround, "patch"), text(workaround, "dropWhen"))
                } else {
                    format!("{} · {} · {upstream}", text(workaround, "patch"), text(workaround, "dropWhen"))
                };
                rows.push(Row { label: format!("  {}", text(workaround, "defect")), detail, target: None });
            }
            for failure in adapter["failures"].as_array().into_iter().flatten() {
                rows.push(Row {
                    label: format!("  {} · {}", text(failure, "botName"), text(failure, "text")),
                    detail: String::new(),
                    target: None,
                });
            }
        }
        for (index, row) in rows.iter_mut().enumerate() {
            if index == self.cursor {
                row.label = format!("▶ {}", row.label);
            } else if row.target.is_some() {
                row.label = format!("  {}", row.label);
            }
        }
        rows
    }

    /// Rows a person can act on, so arrows skip section headings and workaround notes.
    fn selectable(&self) -> Vec<usize> {
        self.rows().iter().enumerate().filter(|(_, row)| row.target.is_some()).map(|(index, _)| index).collect()
    }

    fn target(&self) -> Option<Target> {
        self.rows().get(self.cursor).and_then(|row| row.target.clone())
    }

    fn move_by(&mut self, delta: isize) {
        let selectable = self.selectable();
        if selectable.is_empty() {
            return;
        }
        let current = selectable.iter().position(|index| *index == self.cursor).unwrap_or(0) as isize;
        let next = (current + delta).clamp(0, selectable.len() as isize - 1) as usize;
        self.cursor = selectable[next];
        self.scroll = self.scroll.min(self.cursor);
    }

    fn connector(&self, id: &str) -> Option<&Value> {
        self.data.as_ref()?["connectors"]["items"].as_array()?.iter().find(|item| item["id"] == id)
    }

    fn credential(&self, id: &str) -> Option<&Value> {
        self.data.as_ref()?["credentials"]["items"].as_array()?.iter().find(|item| item["id"] == id)
    }
}

impl App {
    /// Opens the extension health center; an older host answers an unknown method.
    pub fn open_health(&mut self) {
        self.sheet("extensionsHealth", json!({}), Reply::Health);
        self.overlays.push(Overlay::Health(Health {
            data: None,
            error: None,
            busy: false,
            cursor: 0,
            scroll: 0,
            mode: HealthMode::Browse,
        }));
    }

    pub(in crate::tui) fn health_key(&mut self, mut health: Health, key: KeyEvent) -> Option<Overlay> {
        match health.mode.clone() {
            HealthMode::Confirm(pending, prompt) => {
                if key.code == KeyCode::Char('y') {
                    self.run_health(&mut health, pending);
                } else if key.code == KeyCode::Esc {
                    health.mode = HealthMode::Browse;
                } else {
                    health.error = Some(format!("{prompt} Press y to confirm or esc to cancel."));
                }
                return Some(Overlay::Health(health));
            }
            HealthMode::Rotate(id, mut editor) => {
                match key.code {
                    KeyCode::Esc => health.mode = HealthMode::Browse,
                    KeyCode::Enter if !editor.text.trim().is_empty() => {
                        self.run_health(&mut health, Pending::Rotate(id, Some(editor.text.trim().to_owned())));
                    }
                    _ => {
                        editor.key(key);
                        health.mode = HealthMode::Rotate(id, editor);
                    }
                }
                return Some(Overlay::Health(health));
            }
            HealthMode::Browse => {}
        }
        if health.busy {
            return Some(Overlay::Health(health));
        }
        match key.code {
            KeyCode::Esc | KeyCode::Char('q') => return None,
            KeyCode::Down | KeyCode::Char('j') => health.move_by(1),
            KeyCode::Up | KeyCode::Char('k') => health.move_by(-1),
            KeyCode::PageDown => health.move_by(10),
            KeyCode::PageUp => health.move_by(-10),
            KeyCode::Char('r') => {
                self.sheet("extensionsHealth", json!({}), Reply::Health);
                health.data = None;
                health.error = None;
            }
            KeyCode::Char('t' | 'c') | KeyCode::Enter => match health.target() {
                Some(Target::Connector(id)) => self.run_health(&mut health, Pending::TestConnector(id)),
                Some(Target::Credential(id)) => self.run_health(&mut health, Pending::TestCredential(id)),
                Some(Target::Plugin { .. }) | None => {}
            },
            KeyCode::Char('x') => {
                if let Some(Target::Connector(id)) = health.target() {
                    let enabled = health.connector(&id).is_some_and(|item| item["enabled"] == true);
                    self.run_health(&mut health, Pending::ToggleConnector(id, !enabled));
                }
            }
            KeyCode::Char('i') => {
                if let Some(Target::Connector(id)) = health.target() {
                    health.mode =
                        HealthMode::Confirm(Pending::Reinstall(id), "Refresh this connector and test it?".into());
                }
            }
            KeyCode::Char('o') => {
                if let Some(Target::Credential(id)) = health.target() {
                    let requires = health.credential(&id).is_some_and(|item| item["requiresValue"] == true);
                    if requires {
                        health.mode = HealthMode::Rotate(id, Editor::default());
                    } else {
                        health.mode = HealthMode::Confirm(Pending::Rotate(id, None), "Rotate this credential?".into());
                    }
                }
            }
            KeyCode::Char('a') => {
                if let Some(Target::Plugin { id, version }) = health.target() {
                    health.mode = HealthMode::Confirm(
                        Pending::Approve(id, version),
                        "Approve this plugin and install what it carries?".into(),
                    );
                }
            }
            KeyCode::Char('v') => {
                if let Some(Target::Plugin { id, version }) = health.target() {
                    health.mode = HealthMode::Confirm(Pending::Revoke(id, version), "Revoke this plugin?".into());
                }
            }
            _ => {}
        }
        Some(Overlay::Health(health))
    }

    fn run_health(&mut self, health: &mut Health, pending: Pending) {
        health.busy = true;
        health.error = None;
        health.mode = HealthMode::Browse;
        let (method, body) = match pending {
            Pending::TestConnector(id) => ("connectorTest", json!({"id":id})),
            Pending::ToggleConnector(id, enabled) => ("setConnectorEnabled", json!({"id":id,"enabled":enabled})),
            Pending::Reinstall(id) => ("reinstallConnector", json!({"id":id})),
            Pending::TestCredential(id) => ("credentialTest", json!({"id":id})),
            Pending::Rotate(id, value) => ("credentialRotate", json!({"id":id,"value":value})),
            Pending::Approve(id, version) => ("approvePlugin", json!({"id":id,"version":version})),
            Pending::Revoke(id, version) => ("revokePlugin", json!({"id":id,"version":version})),
        };
        self.sheet(method, body, Reply::HealthAction);
    }
}

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value[key].as_str().unwrap_or_default()
}
