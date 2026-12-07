//! The services this computer runs (`servicesOverview`), read-only: n8n and OpenDesign. Starting,
//! stopping, ports and updates stay in Settings on the computer.

use crossterm::event::{KeyCode, KeyEvent};
use serde_json::{Value, json};

use super::super::app::{App, Overlay};
use super::Reply;

pub struct Services {
    /// The host's answer; `None` while it loads.
    pub data: Option<Value>,
    pub error: Option<String>,
    pub scroll: usize,
}

impl Services {
    /// A heading per service and its state, version and port.
    pub fn rows(&self) -> Vec<(String, String)> {
        let Some(data) = &self.data else { return Vec::new() };
        let mut rows = Vec::new();
        for service in data["services"].as_array().into_iter().flatten() {
            let name = service["name"].as_str().unwrap_or("Service");
            rows.push((name.to_owned(), String::new()));
            rows.push(("State".into(), state_label(service["state"].as_str().unwrap_or("stopped")).into()));
            if let Some(version) = service["version"].as_str().filter(|version| !version.is_empty()) {
                rows.push(("Version".into(), version.into()));
            }
            if let Some(port) = service["port"].as_u64() {
                rows.push(("Port".into(), port.to_string()));
            }
            if let Some(queue) = service.get("queue").filter(|queue| queue["available"] == true) {
                let running = queue["running"].as_u64().unwrap_or(0);
                let pending = queue["pending"].as_u64().unwrap_or(0);
                rows.push(("Queue".into(), format!("{running} running · {pending} waiting")));
            }
            if let Some(setup) = bootstrap_line(&service["bootstrap"]) {
                rows.push(("Setup".into(), setup));
            }
        }
        if rows.is_empty() {
            rows.push(("No services are configured on this computer yet".into(), String::new()));
        }
        rows
    }
}

impl App {
    /// Opens the services this computer runs; an older host answers an unknown method.
    pub fn open_services(&mut self) {
        self.sheet("servicesOverview", json!({}), Reply::Services);
        self.overlays.push(Overlay::Services(Services { data: None, error: None, scroll: 0 }));
    }

    pub(in crate::tui) fn services_key(&mut self, mut s: Services, k: KeyEvent) -> Option<Overlay> {
        let n = s.rows().len();
        match k.code {
            KeyCode::Esc | KeyCode::Char('q') => return None,
            KeyCode::Down | KeyCode::Char('j') => s.scroll = (s.scroll + 1).min(n.saturating_sub(1)),
            KeyCode::Up | KeyCode::Char('k') => s.scroll = s.scroll.saturating_sub(1),
            KeyCode::PageDown => s.scroll = (s.scroll + 10).min(n.saturating_sub(1)),
            KeyCode::PageUp => s.scroll = s.scroll.saturating_sub(10),
            KeyCode::Char('r') => {
                self.sheet("servicesOverview", json!({}), Reply::Services);
                s.data = None;
                s.error = None;
            }
            _ => {}
        }
        Some(Overlay::Services(s))
    }
}

fn state_label(state: &str) -> &'static str {
    match state {
        "running" => "Running",
        "starting" => "Starting…",
        "missing" => "Not installed",
        "error" => "Not running",
        _ => "Stopped",
    }
}

/// The first-run install's line: no checkout yet, or why the last attempt stopped.
fn bootstrap_line(bootstrap: &Value) -> Option<String> {
    if let Some(error) = bootstrap["error"].as_str().filter(|error| !error.is_empty()) {
        return Some(error.to_owned());
    }
    (bootstrap["needed"] == true).then(|| "No checkout yet; set it up in Settings on the computer".into())
}
