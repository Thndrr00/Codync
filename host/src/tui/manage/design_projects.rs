//! The design projects shared on this computer (`designProjectsShared`), read-only: the workspace
//! folders, the bots that read each one and what they published. The desktop changes membership.

use crossterm::event::{KeyCode, KeyEvent};
use serde_json::{Value, json};

use super::super::app::{App, Overlay};
use super::Reply;

pub struct DesignProjects {
    /// The host's `projects`; `None` while it loads.
    pub projects: Option<Vec<Value>>,
    pub error: Option<String>,
    pub scroll: usize,
}

impl DesignProjects {
    /// The whole page as label/detail rows; a row without a detail is a heading.
    pub fn rows(&self) -> Vec<(String, String)> {
        let Some(projects) = &self.projects else { return Vec::new() };
        let mut rows = Vec::new();
        if projects.is_empty() {
            rows.push(("No folder is shared yet".into(), String::new()));
        }
        for project in projects {
            let name = project["name"].as_str().filter(|name| !name.is_empty()).unwrap_or("Design project");
            rows.push((name.to_owned(), String::new()));
            rows.push(("Folder".into(), project["path"].as_str().unwrap_or_default().into()));
            let members: Vec<&str> = project["members"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|member| member["name"].as_str())
                .collect();
            rows.push(("Read by".into(), if members.is_empty() { "Nobody yet".into() } else { members.join(", ") }));
            let count = project["artifactCount"].as_u64().unwrap_or(0);
            rows.push((
                "Artifacts".into(),
                if count == 1 { "1 artifact".into() } else { format!("{count} artifacts") },
            ));
        }
        rows
    }
}

impl App {
    /// Opens the shared design projects; an older host answers an unknown method and the page says so.
    pub fn open_design_projects(&mut self) {
        self.sheet("designProjectsShared", json!({}), Reply::DesignProjects);
        self.overlays.push(Overlay::DesignProjects(DesignProjects { projects: None, error: None, scroll: 0 }));
    }

    pub(in crate::tui) fn design_projects_key(&mut self, mut p: DesignProjects, k: KeyEvent) -> Option<Overlay> {
        let n = p.rows().len();
        match k.code {
            KeyCode::Esc | KeyCode::Char('q') => return None,
            KeyCode::Down | KeyCode::Char('j') => p.scroll = (p.scroll + 1).min(n.saturating_sub(1)),
            KeyCode::Up | KeyCode::Char('k') => p.scroll = p.scroll.saturating_sub(1),
            KeyCode::PageDown => p.scroll = (p.scroll + 10).min(n.saturating_sub(1)),
            KeyCode::PageUp => p.scroll = p.scroll.saturating_sub(10),
            KeyCode::Char('r') => {
                self.sheet("designProjectsShared", json!({}), Reply::DesignProjects);
                p.projects = None;
                p.error = None;
            }
            _ => {}
        }
        Some(Overlay::DesignProjects(p))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_shared_project_page_names_its_folder_readers_and_artifacts() {
        let projects = DesignProjects {
            projects: Some(vec![json!({
                "id": "acme-1", "name": "Acme", "path": "/Users/me/acme",
                "members": [{"id": "b1", "name": "Mika"}], "artifactCount": 4
            })]),
            error: None,
            scroll: 0,
        };
        let rows = projects.rows();
        assert!(rows.iter().any(|(label, detail)| label.as_str() == "Acme" && detail.is_empty()));
        assert!(rows.iter().any(|(label, detail)| label.as_str() == "Folder" && detail.as_str() == "/Users/me/acme"));
        assert!(rows.iter().any(|(label, detail)| label.as_str() == "Read by" && detail.as_str() == "Mika"));
        assert!(rows.iter().any(|(label, detail)| label.as_str() == "Artifacts" && detail.as_str() == "4 artifacts"));
    }
}
