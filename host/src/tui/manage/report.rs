//! Report a problem from the terminal (`problemReportPreview`, `submitProblemReport`): the person sees
//! exactly what will be sent, then confirms. A failed delivery stays on the computer and is retried;
//! `r` tries a failed recent report again now.

use std::path::Path;

use base64::Engine as _;
use crossterm::event::{KeyCode, KeyEvent};
use serde_json::{Value, json};

use super::super::app::{App, Editor, Kind, Overlay};
use super::Reply;

/// What the sheet is editing or acting on.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ReportField {
    Description,
    Errors,
    Log,
    Screenshot,
    Preview,
    Send,
}

pub struct ReportSheet {
    pub description: Editor,
    pub include_errors: bool,
    pub include_log: bool,
    /// A PNG, JPEG or WebP the terminal reads and sends only because the person named it.
    pub screenshot: Editor,
    /// The bot and failed message the report is about, when one is open. Identifiers only.
    pub bot: Option<String>,
    pub entry: Option<String>,
    pub preview: Option<Value>,
    pub reports: Option<Vec<Value>>,
    pub field: ReportField,
    pub busy: Option<ReportField>,
    pub error: Option<String>,
    pub status: Option<String>,
}

impl Default for ReportSheet {
    fn default() -> Self {
        Self {
            description: Editor::default(),
            include_errors: true,
            include_log: false,
            screenshot: Editor::default(),
            bot: None,
            entry: None,
            preview: None,
            reports: None,
            field: ReportField::Description,
            busy: None,
            error: None,
            status: None,
        }
    }
}

impl App {
    /// "Report a problem…": the sheet, and the reports this computer already keeps.
    pub(in crate::tui) fn open_report(&mut self) {
        let bot = self.selected.clone();
        let entry = bot.as_ref().and_then(|bot| {
            self.lane(bot)
                .into_iter()
                .rev()
                .find(|entry| {
                    entry.data["style"].as_str() == Some("error")
                        || entry.kind == Kind::Notice && entry.data["addFallback"].as_bool() == Some(true)
                })
                .map(|entry| entry.id.clone())
        });
        let mut sheet = ReportSheet { bot, entry, ..ReportSheet::default() };
        sheet.description = Editor::default();
        self.overlays.push(Overlay::Report(sheet));
        self.sheet("problemReports", json!({}), Reply::ReportList);
    }

    pub(in crate::tui) fn report_key(&mut self, mut sheet: ReportSheet, k: KeyEvent) -> Option<Overlay> {
        if k.code == KeyCode::Esc || k.code == KeyCode::Char('q') && sheet.busy.is_none() && !editing(&sheet) {
            return None;
        }
        if sheet.busy.is_some() {
            return Some(Overlay::Report(sheet));
        }
        match k.code {
            KeyCode::Tab => sheet.field = next_field(sheet.field),
            KeyCode::BackTab => sheet.field = previous_field(sheet.field),
            KeyCode::F(2) => self.report_retry(&mut sheet),
            _ => match sheet.field {
                ReportField::Description => {
                    sheet.description.key(k);
                    sheet.preview = None;
                    sheet.status = None;
                }
                ReportField::Screenshot => {
                    sheet.screenshot.key(k);
                    sheet.preview = None;
                    sheet.status = None;
                }
                ReportField::Errors if k.code == KeyCode::Char(' ') || k.code == KeyCode::Enter => {
                    sheet.include_errors = !sheet.include_errors;
                    sheet.preview = None;
                }
                ReportField::Log if k.code == KeyCode::Char(' ') || k.code == KeyCode::Enter => {
                    sheet.include_log = !sheet.include_log;
                    sheet.preview = None;
                }
                ReportField::Preview if k.code == KeyCode::Enter || k.code == KeyCode::Char(' ') => {
                    self.report_preview(&mut sheet);
                }
                ReportField::Send if k.code == KeyCode::Enter || k.code == KeyCode::Char(' ') => {
                    self.report_submit(&mut sheet);
                }
                // A failed report can be tried again now, from any button.
                ReportField::Preview | ReportField::Send if k.code == KeyCode::Char('r') => {
                    self.report_retry(&mut sheet);
                }
                _ => {}
            },
        }
        Some(Overlay::Report(sheet))
    }

    fn report_preview(&mut self, sheet: &mut ReportSheet) {
        let body = match report_body(sheet, false) {
            Ok(body) => body,
            Err(error) => {
                sheet.error = Some(error);
                return;
            }
        };
        sheet.busy = Some(ReportField::Preview);
        sheet.error = None;
        self.sheet("problemReportPreview", body, Reply::ReportPreview);
    }

    fn report_submit(&mut self, sheet: &mut ReportSheet) {
        if sheet.preview.is_none() {
            sheet.error = Some("Preview the report first.".into());
            return;
        }
        let body = match report_body(sheet, true) {
            Ok(body) => body,
            Err(error) => {
                sheet.error = Some(error);
                return;
            }
        };
        sheet.busy = Some(ReportField::Send);
        sheet.error = None;
        self.sheet("submitProblemReport", body, Reply::ReportSubmitted);
    }

    fn report_retry(&mut self, sheet: &mut ReportSheet) {
        let Some(id) = sheet
            .reports
            .as_ref()
            .and_then(|reports| reports.iter().find(|report| report["state"] == "failed"))
            .and_then(|report| report["id"].as_str())
        else {
            sheet.error = Some("No failed report is waiting.".into());
            return;
        };
        sheet.busy = Some(ReportField::Send);
        sheet.error = None;
        self.sheet("retryProblemReport", json!({"id": id}), Reply::ReportRetried);
    }
}

fn editing(sheet: &ReportSheet) -> bool {
    matches!(sheet.field, ReportField::Description | ReportField::Screenshot)
}

fn next_field(field: ReportField) -> ReportField {
    match field {
        ReportField::Description => ReportField::Errors,
        ReportField::Errors => ReportField::Log,
        ReportField::Log => ReportField::Screenshot,
        ReportField::Screenshot => ReportField::Preview,
        ReportField::Preview => ReportField::Send,
        ReportField::Send => ReportField::Description,
    }
}

fn previous_field(field: ReportField) -> ReportField {
    match field {
        ReportField::Description => ReportField::Send,
        ReportField::Errors => ReportField::Description,
        ReportField::Log => ReportField::Errors,
        ReportField::Screenshot => ReportField::Log,
        ReportField::Preview => ReportField::Screenshot,
        ReportField::Send => ReportField::Preview,
    }
}

/// The exact body both preview and submit use. `consent` is only added when the person confirmed.
fn report_body(sheet: &ReportSheet, consent: bool) -> Result<Value, String> {
    let description = sheet.description.text.trim();
    if description.chars().count() < 3 {
        return Err("Describe what went wrong first.".into());
    }
    let screenshot = if sheet.screenshot.text.trim().is_empty() {
        None
    } else {
        Some(screenshot_data(sheet.screenshot.text.trim())?)
    };
    let mut body = json!({
        "kind": "problem",
        "description": description,
        "includeErrors": sheet.include_errors,
        "includeLog": sheet.include_log,
        "platform": std::env::consts::OS,
        "appVersion": env!("CARGO_PKG_VERSION"),
    });
    if let Some(bot) = &sheet.bot {
        body["botId"] = bot.clone().into();
    }
    if let Some(entry) = &sheet.entry {
        body["entryId"] = entry.clone().into();
    }
    if let Some(data) = screenshot {
        body["screenshot"] = data.into();
    }
    if consent {
        body["consent"] = true.into();
    }
    Ok(body)
}

/// The screenshot at `path`, as base64. The host checks the format and size; the terminal only reads it.
fn screenshot_data(path: &str) -> Result<String, String> {
    let bytes = std::fs::read(Path::new(path)).map_err(|_| "The screenshot could not be read.".to_owned())?;
    if bytes.is_empty() {
        return Err("The screenshot is empty.".into());
    }
    Ok(base64::engine::general_purpose::STANDARD.encode(bytes))
}

/// What a report's state says in the list.
pub fn report_state(report: &Value) -> (&'static str, &'static str) {
    match report["state"].as_str() {
        Some("sent") => ("sent", "green"),
        Some("failed") if report["nextAttemptAt"].is_i64() => ("retrying", "amber"),
        Some("failed") => ("not sent", "red"),
        _ => ("sending", "dim"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_report_needs_words_and_only_a_confirmed_one_carries_consent() {
        let mut sheet = ReportSheet::default();
        assert!(report_body(&sheet, true).is_err(), "an empty description is refused");
        sheet.description.text = "It stopped".into();
        let preview = report_body(&sheet, false).unwrap();
        assert!(preview.get("consent").is_none());
        assert_eq!(preview["includeErrors"], true);
        let sent = report_body(&sheet, true).unwrap();
        assert_eq!(sent["consent"], true);
        assert_eq!(sent["platform"], std::env::consts::OS);
    }

    #[test]
    fn a_reports_state_comes_from_the_host() {
        assert_eq!(report_state(&json!({"state": "sent"})).0, "sent");
        assert_eq!(report_state(&json!({"state": "failed", "nextAttemptAt": 1})).0, "retrying");
        assert_eq!(report_state(&json!({"state": "failed", "nextAttemptAt": null})).0, "not sent");
        assert_eq!(report_state(&json!({"state": "sending"})).0, "sending");
    }
}
