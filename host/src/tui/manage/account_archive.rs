//! One portable account file from the terminal: write it, preview an import, then import it.
use crossterm::event::{KeyCode, KeyEvent};
use serde_json::{Value, json};

use super::super::app::{After, App, Editor, Overlay};
use super::Reply;
use crate::account_archive::Section;

pub struct AccountArchive {
    /// Where the file is written or read.
    pub path: Editor,
    pub preview: Option<Value>,
    pub report: Option<Value>,
    pub error: Option<String>,
    pub scroll: usize,
    pub keep_both: bool,
    /// The import waits for `y`.
    pub confirm: bool,
    pub busy: bool,
}

impl AccountArchive {
    pub fn rows(&self) -> Vec<(String, String)> {
        let mut rows = vec![
            ("File".into(), self.path.text.clone()),
            ("F5".into(), "Export this account to the file".into()),
            ("F6".into(), "Preview importing the file".into()),
            ("F7".into(), "Import after the preview (then y)".into()),
            (
                "Conflicts".into(),
                if self.keep_both { "Keep both (renamed)".into() } else { "Keep what is here".into() },
            ),
        ];
        if let Some(preview) = &self.preview {
            rows.push(("Preview".into(), String::new()));
            for section in preview["sections"].as_array().into_iter().flatten() {
                rows.push((
                    text(section, "section"),
                    format!(
                        "{} new · {} conflicts · {} already here · {} unavailable",
                        section["new"].as_u64().unwrap_or(0),
                        section["conflicts"].as_u64().unwrap_or(0),
                        section["same"].as_u64().unwrap_or(0),
                        section["unavailable"].as_u64().unwrap_or(0)
                    ),
                ));
                for item in section["items"].as_array().into_iter().flatten() {
                    rows.push((text(item, "title"), format!("{} — {}", text(item, "status"), text(item, "detail"))));
                }
            }
            if preview["sections"].as_array().is_none_or(Vec::is_empty) {
                rows.push(("This file has nothing to import.".into(), String::new()));
            }
            rows.push(("Note".into(), text(preview, "notice")));
        }
        if let Some(report) = &self.report {
            rows.push(("Imported".into(), String::new()));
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
        if self.confirm {
            rows.push(("Import this file?".into(), "y confirms; any other key cancels".into()));
        }
        rows
    }
}

fn text(value: &Value, key: &str) -> String {
    value[key].as_str().unwrap_or_default().to_owned()
}

fn file_body(path: &str, resolution: &str) -> anyhow::Result<Value> {
    let text = std::fs::read_to_string(path).map_err(|error| anyhow::anyhow!("Couldn't read {path}: {error}"))?;
    let archive: Value = serde_json::from_str(&text).map_err(|_| anyhow::anyhow!("{path} isn't an account file"))?;
    Ok(json!({"archive": archive, "resolution": resolution}))
}

fn sections_body(path: &str, resolution: &str) -> anyhow::Result<Value> {
    let mut body = file_body(path, resolution)?;
    body["sections"] = serde_json::to_value(Section::ALL)?;
    Ok(body)
}

impl App {
    pub fn open_account_archive(&mut self) {
        let path = dirs::home_dir()
            .map(|home| home.join("Codync Account.json"))
            .unwrap_or_else(|| std::path::PathBuf::from("Codync Account.json"));
        self.overlays.push(Overlay::AccountArchive(AccountArchive {
            path: Editor::with(&path.to_string_lossy()),
            preview: None,
            report: None,
            error: None,
            scroll: 0,
            keep_both: false,
            confirm: false,
            busy: false,
        }));
    }

    pub(in crate::tui) fn account_archive_key(&mut self, mut s: AccountArchive, k: KeyEvent) -> Option<Overlay> {
        let resolution = if s.keep_both { "keepBoth" } else { "skip" };
        match k.code {
            KeyCode::Esc => return None,
            KeyCode::F(5) => {
                self.call("exportAccount", json!({}), After::Sheet(Reply::AccountExported(s.path.text.clone())));
                s.busy = true;
                s.error = None;
                s.report = None;
            }
            KeyCode::F(6) => {
                s.error = None;
                s.report = None;
                s.confirm = false;
                match sections_body(&s.path.text, resolution) {
                    Ok(body) => {
                        self.call("previewAccountImport", body, After::Sheet(Reply::AccountArchive));
                        s.busy = true;
                    }
                    Err(error) => s.error = Some(format!("{error}")),
                }
            }
            KeyCode::F(7) if s.preview.is_some() => s.confirm = true,
            KeyCode::Char('y') if s.confirm => {
                s.confirm = false;
                match sections_body(&s.path.text, resolution) {
                    Ok(mut body) => {
                        if let Some(home) = dirs::home_dir() {
                            body["cwd"] = home.to_string_lossy().into_owned().into();
                        }
                        self.call("importAccount", body, After::Sheet(Reply::AccountImported));
                        s.busy = true;
                    }
                    Err(error) => s.error = Some(format!("{error}")),
                }
            }
            KeyCode::Char('y') => s.confirm = false,
            KeyCode::Tab => {
                s.keep_both = !s.keep_both;
                // The preview counted the other choice; ask for it again before importing.
                s.preview = None;
                s.confirm = false;
            }
            KeyCode::Down | KeyCode::Char('j') => s.scroll = (s.scroll + 1).min(s.rows().len().saturating_sub(1)),
            KeyCode::Up | KeyCode::Char('k') => s.scroll = s.scroll.saturating_sub(1),
            KeyCode::PageDown => s.scroll = (s.scroll + 10).min(s.rows().len().saturating_sub(1)),
            KeyCode::PageUp => s.scroll = s.scroll.saturating_sub(10),
            _ => {
                s.path.key(k);
            }
        }
        Some(Overlay::AccountArchive(s))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn body_carries_the_file_and_the_chosen_resolution() {
        let path = std::env::temp_dir().join(format!("codync-account-cli-{}.json", uuid::Uuid::new_v4()));
        std::fs::write(&path, r#"{"format":"codync-account","version":1}"#).unwrap();
        let body = sections_body(&path.to_string_lossy(), "keepBoth").unwrap();
        assert_eq!(body["resolution"], "keepBoth");
        assert_eq!(body["sections"].as_array().unwrap().len(), 5);
        std::fs::remove_file(path).unwrap();
    }
}
