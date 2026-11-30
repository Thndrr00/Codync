//! Security inventory and local device revocation. No account sign-in in the TUI.
use super::super::app::{App, Overlay};
use super::Reply;
use crossterm::event::{KeyCode, KeyEvent};
use serde_json::{Value, json};

pub struct SecurityCenter {
    pub data: Option<Value>,
    pub error: Option<String>,
    pub scroll: usize,
    pub selected: usize,
    pub confirm: Option<String>,
}
impl SecurityCenter {
    pub fn rows(&self) -> Vec<(String, String)> {
        let Some(data) = &self.data else { return vec![] };
        let mut rows = vec![
            ("Computer signing key".into(), text(data, "signKey")),
            ("Computer encryption key".into(), text(data, "boxKey")),
        ];
        for (index, device) in data["devices"].as_array().into_iter().flatten().enumerate() {
            rows.push((
                format!("{} {}", if index == self.selected { ">" } else { " " }, text(device, "name")),
                String::new(),
            ));
            rows.push(("Public device key".into(), text(device, "key")));
            rows.push(("State".into(), if device["connected"] == true { "Connected" } else { "Disconnected" }.into()));
            rows.push(("Source".into(), text(device, "source")));
            rows.push((
                "Scopes".into(),
                device["scopes"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .collect::<Vec<_>>()
                    .join(", "),
            ));
            rows.push((
                "Last access".into(),
                device["lastSeenAt"].as_i64().map(crate::tui::view::when).unwrap_or_else(|| "Not recorded".into()),
            ));
            for alert in device["alerts"].as_array().into_iter().flatten().filter_map(Value::as_str) {
                rows.push(("Review access".into(), alert.into()));
            }
        }
        if data["devices"].as_array().is_none_or(Vec::is_empty) {
            rows.push(("No devices have access.".into(), String::new()));
        }
        if let Some(key) = &self.confirm {
            rows.push(("Revoke this key? y confirms".into(), key.clone()));
        }
        rows.push(("Security activity".into(), text(data, "activityNotice")));
        for event in data["activity"].as_array().into_iter().flatten() {
            rows.push((text(event, "action"), event["at"].as_i64().map(crate::tui::view::when).unwrap_or_default()));
        }
        rows
    }
}
fn text(value: &Value, key: &str) -> String {
    value[key].as_str().unwrap_or_default().into()
}
impl App {
    pub fn open_security_center(&mut self) {
        self.sheet("securityCenter", json!({}), Reply::SecurityCenter);
        self.overlays.push(Overlay::SecurityCenter(SecurityCenter {
            data: None,
            error: None,
            scroll: 0,
            selected: 0,
            confirm: None,
        }));
    }
    pub(in crate::tui) fn security_center_key(&mut self, mut s: SecurityCenter, k: KeyEvent) -> Option<Overlay> {
        match k.code {
            KeyCode::Esc if s.confirm.is_some() => {
                s.confirm = None;
            }
            KeyCode::Esc | KeyCode::Char('q') => return None,
            KeyCode::Down | KeyCode::Char('j') => s.scroll = (s.scroll + 1).min(s.rows().len().saturating_sub(1)),
            KeyCode::Up | KeyCode::Char('k') => s.scroll = s.scroll.saturating_sub(1),
            KeyCode::Tab => {
                let count = s.data.as_ref().and_then(|v| v["devices"].as_array()).map_or(0, Vec::len);
                s.selected = if count == 0 { 0 } else { (s.selected + 1) % count };
                s.confirm = None;
            }
            KeyCode::Char('x') => {
                if let Some(device) =
                    s.data.as_ref().and_then(|v| v["devices"].as_array()).and_then(|d| d.get(s.selected))
                    && device["canRevoke"] == true
                {
                    s.confirm = Some(text(device, "key"));
                }
            }
            KeyCode::Char('y') => {
                if let Some(key) = s.confirm.take() {
                    self.sheet("revokeSecurityDevice", json!({"key": key}), Reply::SecurityRevoked);
                }
            }
            KeyCode::Char('r') => {
                self.sheet("securityCenter", json!({}), Reply::SecurityCenter);
                s.data = None;
                s.error = None;
                s.confirm = None;
            }
            _ => {}
        }
        Some(Overlay::SecurityCenter(s))
    }
}
