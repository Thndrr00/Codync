//! The next seven days of a bot's routines (`routineCalendar`), read-only: clock occurrences and
//! the runs that stood for them, newest next first.

use crossterm::event::{KeyCode, KeyEvent};
use serde_json::{Value, json};

use super::super::app::{App, Overlay};
use super::Reply;

pub struct RoutineCalendar {
    pub bot: String,
    /// The host's answer; `None` while it loads.
    pub data: Option<Value>,
    pub error: Option<String>,
    pub scroll: usize,
}

impl RoutineCalendar {
    /// One row per occurrence, oldest first; the label is "when", the detail is the routine and state.
    pub fn rows(&self) -> Vec<(String, String)> {
        let Some(data) = &self.data else { return Vec::new() };
        let names: Vec<(String, String)> = data["routines"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|routine| {
                let id = routine["id"].as_str()?;
                Some((id.to_owned(), routine["name"].as_str().unwrap_or(id).to_owned()))
            })
            .collect();
        let name_of = |id: &str| {
            names
                .iter()
                .find(|(routine, _)| routine.as_str() == id)
                .map_or_else(|| id.to_owned(), |(_, name)| name.clone())
        };
        let mut entries: Vec<(i64, String)> = Vec::new();
        for run in data["runs"].as_array().into_iter().flatten() {
            let Some(routine) = run["routineId"].as_str() else { continue };
            let at = run["scheduledFor"].as_i64().or_else(|| run["createdAt"].as_i64()).unwrap_or_default();
            let status = run["status"].as_str().unwrap_or("run");
            let conflict = run["conflict"].as_u64().unwrap_or(1);
            let suffix = if conflict > 1 { format!(" · {conflict} at once") } else { String::new() };
            entries.push((at, format!("{} · {}{suffix}", name_of(routine), status_label(status))));
        }
        for occurrence in data["scheduled"].as_array().into_iter().flatten() {
            let Some(routine) = occurrence["routineId"].as_str() else { continue };
            let at = occurrence["at"].as_i64().unwrap_or_default();
            if entries
                .iter()
                .any(|(when, detail)| *when == at && detail.starts_with(&format!("{} · ", name_of(routine))))
            {
                continue;
            }
            let conflict = occurrence["conflict"].as_u64().unwrap_or(1);
            let suffix = if conflict > 1 { format!(" · {conflict} at once") } else { String::new() };
            entries.push((at, format!("{} · Scheduled{suffix}", name_of(routine))));
        }
        entries.sort_by_key(|(at, _)| *at);
        entries.into_iter().map(|(at, detail)| (crate::tui::view::when(at), detail)).collect()
    }
}

impl App {
    /// Opens the next seven days of `bot`'s routines; an older host answers an unknown method.
    pub fn open_routine_calendar(&mut self, bot: String) {
        let now = crate::store::now_ms();
        let day = 86_400_000;
        let from = now - now.rem_euclid(day);
        self.sheet(
            "routineCalendar",
            json!({"botId": bot, "from": from, "to": from + 7 * day}),
            Reply::RoutineCalendar,
        );
        self.overlays.push(Overlay::RoutineCalendar(RoutineCalendar { bot, data: None, error: None, scroll: 0 }));
    }

    pub(in crate::tui) fn routine_calendar_key(&mut self, mut c: RoutineCalendar, k: KeyEvent) -> Option<Overlay> {
        let n = c.rows().len();
        match k.code {
            KeyCode::Esc | KeyCode::Char('q') => return None,
            KeyCode::Down | KeyCode::Char('j') => c.scroll = (c.scroll + 1).min(n.saturating_sub(1)),
            KeyCode::Up | KeyCode::Char('k') => c.scroll = c.scroll.saturating_sub(1),
            KeyCode::PageDown => c.scroll = (c.scroll + 10).min(n.saturating_sub(1)),
            KeyCode::PageUp => c.scroll = c.scroll.saturating_sub(10),
            KeyCode::Char('r') => {
                let bot = c.bot.clone();
                let now = crate::store::now_ms();
                let day = 86_400_000;
                let from = now - now.rem_euclid(day);
                self.sheet(
                    "routineCalendar",
                    json!({"botId": bot, "from": from, "to": from + 7 * day}),
                    Reply::RoutineCalendar,
                );
                c.data = None;
                c.error = None;
            }
            _ => {}
        }
        Some(Overlay::RoutineCalendar(c))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_run_and_its_occurrence_are_one_calendar_row() {
        let c = RoutineCalendar {
            bot: "b".into(),
            data: Some(json!({
                "routines": [{"id":"r","name":"Morning"}],
                "runs": [{"id":"run","routineId":"r","status":"failed","createdAt":10,"scheduledFor":1000}],
                "scheduled": [{"routineId":"r","at":1000},{"routineId":"r","at":2000}],
            })),
            error: None,
            scroll: 0,
        };
        let rows = c.rows();
        assert_eq!(rows.len(), 2);
        assert!(rows.iter().any(|(_, detail)| detail.contains("Morning · Failed")));
        assert!(rows.iter().any(|(_, detail)| detail.contains("Morning · Scheduled")));
    }
}

fn status_label(status: &str) -> &str {
    match status {
        "pending" => "Queued",
        "starting" => "Starting",
        "running" => "Running",
        "recovering" => "Resuming",
        "failed" => "Failed",
        "interrupted" => "Interrupted",
        "cancelled" => "Skipped",
        _ => status,
    }
}
