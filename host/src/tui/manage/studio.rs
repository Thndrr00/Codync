//! The OpenDesign studio this computer runs (`studioOverview`), read-only: state, catalog, project
//! folders, render queue, kept backups and update status. The desktop keeps the actions; every
//! other client can read the same answer.

use crossterm::event::{KeyCode, KeyEvent};
use serde_json::{Value, json};

use super::super::app::{App, Overlay};
use super::Reply;

pub struct Studio {
    /// The host's answer; `None` while it loads.
    pub overview: Option<Value>,
    /// Why it didn't come, when it didn't.
    pub error: Option<String>,
    pub scroll: usize,
    pub request: Option<Value>,
    pub history: Vec<Option<Value>>,
}

impl Studio {
    /// The whole page as label/detail rows; a row without a detail is a heading.
    pub fn rows(&self) -> Vec<(String, String)> {
        let Some(v) = &self.overview else { return Vec::new() };
        let mut rows = Vec::new();
        if self.request.is_some() {
            if let Some(items) = v["items"].as_array() {
                for item in items {
                    rows.push((
                        item["label"].as_str().unwrap_or_default().into(),
                        item["detail"].as_str().unwrap_or_default().into(),
                    ));
                }
                if let Some(content) = v["content"].as_str() {
                    rows.extend(content.lines().map(|line| (line.to_owned(), String::new())));
                }
                if rows.is_empty() {
                    rows.push(("No items here yet.".into(), String::new()));
                }
            }
            return rows;
        }
        rows.push(("State".into(), state_label(v["state"].as_str().unwrap_or("stopped")).into()));
        if let Some(version) = v["version"].as_str().filter(|version| !version.is_empty()) {
            rows.push(("Version".into(), version.into()));
        }
        if let Some(space) = v["space"].as_u64() {
            rows.push(("Space used".into(), bytes_text(space).into()));
        }
        if let Some(error) = v["error"].as_str().filter(|error| !error.is_empty()) {
            rows.push(("Error".into(), error.into()));
        }
        rows.push(("Catalog".into(), String::new()));
        catalog_row(&mut rows, "Skills", &v["catalog"], "skills", "skillNames");
        catalog_row(&mut rows, "Templates", &v["catalog"], "templates", "templateNames");
        rows.push(("Plugins".into(), count_text(&v["catalog"], "plugins")));
        let media = &v["catalog"]["media"];
        rows.push(("Image models".into(), count_text(media, "images")));
        rows.push(("Video models".into(), count_text(media, "videos")));
        rows.push(("Projects".into(), String::new()));
        for project in v["projects"].as_array().into_iter().flatten() {
            let id = project["id"].as_str().unwrap_or_default();
            rows.push((format!("  {}", project["name"].as_str().unwrap_or(id)), id.into()));
        }
        if v["projects"].as_array().is_none_or(|projects| projects.is_empty()) {
            rows.push(("  No project folders yet".into(), String::new()));
        }
        rows.push(("Render queue".into(), String::new()));
        for render in v["renders"].as_array().into_iter().flatten() {
            let name = render["projectName"].as_str().or_else(|| render["project"].as_str()).unwrap_or("Render");
            let mut detail: Vec<String> =
                [render["kind"].as_str(), render["state"].as_str()].into_iter().flatten().map(str::to_owned).collect();
            if let Some(progress) = render["progress"].as_f64() {
                detail.push(format!("{}%", (progress * 100.0).round()));
            }
            rows.push((format!("  {name}"), detail.join(" · ")));
        }
        if v["renders"].as_array().is_none_or(|renders| renders.is_empty()) {
            rows.push(("  No renders are queued".into(), String::new()));
        }
        rows.push(("Backups".into(), String::new()));
        for backup in v["backups"].as_array().into_iter().flatten() {
            let name = backup["name"].as_str().unwrap_or("Backup");
            let detail = [backup["size"].as_u64().map(bytes_text), backup["createdAt"].as_i64().map(ago)]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(" · ");
            rows.push((format!("  {name}"), detail));
        }
        if v["backups"].as_array().is_none_or(|backups| backups.is_empty()) {
            let message = v["backupsMessage"].as_str().unwrap_or("No studio data has been backed up yet.");
            rows.push((format!("  {message}"), String::new()));
        }
        rows.push(("Updates".into(), String::new()));
        rows.push(("Installed".into(), v["update"]["installed"].as_str().unwrap_or("Unknown").into()));
        if let Some(latest) = v["update"]["latest"].as_str().filter(|latest| !latest.is_empty()) {
            let ready = v["update"]["available"].as_bool().unwrap_or(false);
            rows.push(("Latest".into(), if ready { format!("{latest} · update ready") } else { latest.into() }));
        }
        rows
    }
}

impl App {
    /// Opens the studio page; an older host answers an unknown method and the page says so.
    pub fn open_studio(&mut self) {
        self.sheet("studioOverview", json!({}), Reply::Studio);
        self.overlays.push(Overlay::Studio(Studio {
            overview: None,
            error: None,
            scroll: 0,
            request: None,
            history: vec![],
        }));
    }

    pub(in crate::tui) fn studio_key(&mut self, mut s: Studio, k: KeyEvent) -> Option<Overlay> {
        let n = s.rows().len();
        match k.code {
            KeyCode::Esc | KeyCode::Char('q') => return None,
            KeyCode::Down | KeyCode::Char('j') => s.scroll = (s.scroll + 1).min(n.saturating_sub(1)),
            KeyCode::Up | KeyCode::Char('k') => s.scroll = s.scroll.saturating_sub(1),
            KeyCode::PageDown => s.scroll = (s.scroll + 10).min(n.saturating_sub(1)),
            KeyCode::PageUp => s.scroll = s.scroll.saturating_sub(10),
            KeyCode::Char('b') if s.request.is_none() => {
                s.history.push(None);
                s.request = Some(json!({}));
                s.overview = None;
                s.error = None;
                self.sheet("studioBrowse", json!({}), Reply::Studio);
            }
            KeyCode::Backspace => {
                if let Some(previous) = s.history.pop() {
                    s.request = previous;
                    s.overview = None;
                    s.error = None;
                    self.sheet(
                        if s.request.is_some() { "studioBrowse" } else { "studioOverview" },
                        s.request.clone().unwrap_or_else(|| json!({})),
                        Reply::Studio,
                    );
                }
            }
            KeyCode::Enter if s.request.is_some() => {
                if let Some(next) = s
                    .overview
                    .as_ref()
                    .and_then(|v| v["items"].as_array())
                    .and_then(|items| items.get(s.scroll))
                    .map(|item| item["request"].clone())
                {
                    s.history.push(s.request.clone());
                    s.request = Some(next.clone());
                    s.overview = None;
                    s.error = None;
                    self.sheet("studioBrowse", next, Reply::Studio);
                }
            }
            KeyCode::Char('r') => {
                self.sheet(
                    if s.request.is_some() { "studioBrowse" } else { "studioOverview" },
                    s.request.clone().unwrap_or_else(|| json!({})),
                    Reply::Studio,
                );
                s.overview = None;
                s.error = None;
            }
            _ => {}
        }
        Some(Overlay::Studio(s))
    }
}

fn catalog_row(rows: &mut Vec<(String, String)>, label: &str, catalog: &Value, count: &str, names: &str) {
    let count = catalog[count].as_u64();
    let names: Vec<&str> = catalog[names]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .filter(|name| !name.trim().is_empty())
        .take(3)
        .collect();
    let detail = match (count, names.is_empty()) {
        (Some(count), false) => format!("{count} · {}", names.join(", ")),
        (Some(count), true) => count.to_string(),
        (None, _) => "Not reported".into(),
    };
    rows.push((label.into(), detail));
}

fn count_text(value: &Value, key: &str) -> String {
    value[key].as_u64().map_or_else(|| "Not reported".into(), |count| count.to_string())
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

fn bytes_text(bytes: u64) -> String {
    if bytes >= 1024 * 1024 * 1024 {
        format!("{:.1} GB", bytes as f64 / (1024.0 * 1024.0 * 1024.0))
    } else {
        format!("{:.0} MB", bytes as f64 / (1024.0 * 1024.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_studio_page_reads_projects_renders_and_backups() {
        let s = Studio {
            overview: Some(json!({
                "state": "running",
                "version": "0.27.1",
                "projects": [{"id": "acme", "name": "Acme"}],
                "catalog": {"skills": 2, "skillNames": ["Logo", "Deck"]},
                "renders": [{"id": "r1", "projectName": "Acme", "kind": "pdf", "state": "running", "progress": 0.5}],
                "backups": [{"name": "1-manual.zip", "size": 2048, "createdAt": 1763913600000}],
                "update": {"installed": "0.27.1", "latest": "0.27.2", "available": true},
            })),
            error: None,
            scroll: 0,
            request: None,
            history: vec![],
        };
        let rows = s.rows();
        assert!(rows.iter().any(|(label, detail)| label.as_str() == "  Acme" && detail.as_str() == "acme"));
        assert!(rows.iter().any(|(label, detail)| label.as_str() == "  Acme" && detail.contains("pdf")));
        assert!(rows.iter().any(|(label, _)| label.as_str() == "  1-manual.zip"));
        assert!(rows.iter().any(|(label, detail)| label.as_str() == "Latest" && detail.contains("update ready")));
        assert!(!rows.iter().any(|(_, detail)| detail.contains("/home/")));
    }
}

/// A backup's age, as the TUI's transcript stamps it: "3d" or "Sep 3".
fn ago(milliseconds: i64) -> String {
    let now = crate::store::now_ms();
    let seconds = now.saturating_sub(milliseconds) / 1000;
    match seconds {
        0..60 => "now".into(),
        60..3600 => format!("{}m", seconds / 60),
        3600..86_400 => format!("{}h", seconds / 3600),
        86_400..604_800 => format!("{}d", seconds / 86_400),
        _ => crate::tui::view::when(milliseconds),
    }
}
