//! The team screen: the lead bot's control room (summary, live work, budgets and blockers), the
//! task board, handoffs and who may do what. Safe actions only: pause a bot and ask it for a
//! summary; the desktop keeps the full editors.

use crossterm::event::{KeyCode, KeyEvent};
use serde_json::{Value, json};

use super::super::app::{App, Overlay};
use super::Reply;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Handoff,
    Task,
}

/// A card being written: title, then context (handoffs only), then the target.
pub struct Draft {
    pub kind: Kind,
    pub title: String,
    pub context: String,
    /// 0 is the automatic target (or unassigned for a task), then the nodes.
    pub target: usize,
    pub field: usize,
}

pub struct Team {
    /// The host's answer; `None` while it loads.
    pub data: Option<Value>,
    pub error: Option<String>,
    pub scroll: usize,
    /// Which bot the safe actions act on.
    pub pick: usize,
    pub draft: Option<Draft>,
}

impl Team {
    fn nodes(&self) -> Vec<Value> {
        self.data.as_ref().and_then(|data| data["nodes"].as_array().cloned()).unwrap_or_default()
    }

    fn target_name(&self, target: usize) -> String {
        if target == 0 {
            return if self.draft.as_ref().is_some_and(|draft| draft.kind == Kind::Task) {
                "Unassigned".to_owned()
            } else {
                "Choose by health and load".to_owned()
            };
        }
        self.nodes().get(target - 1).and_then(|node| node["name"].as_str()).unwrap_or("Bot").to_owned()
    }

    pub fn footer(&self) -> &'static str {
        if self.draft.is_some() {
            "type · tab next · left/right target · enter send · esc cancel"
        } else {
            "up/down scroll · tab pick · p pause · s summary · h handoff · t task · r refresh · esc close"
        }
    }

    fn draft_rows(&self, draft: &Draft) -> Vec<(String, String)> {
        let prompt = match draft.kind {
            Kind::Handoff => "New handoff",
            Kind::Task => "New task",
        };
        let target = if draft.kind == Kind::Task { "Owner" } else { "Target" };
        vec![
            (prompt.into(), "Tab next · Enter send · Esc cancel".into()),
            ("Title".into(), draft.title.clone()),
            (if draft.kind == Kind::Handoff { "Context" } else { "Detail" }.into(), draft.context.replace('\n', " ")),
            (target.into(), self.target_name(draft.target)),
        ]
    }

    fn selected(&self) -> Option<String> {
        let nodes = self.nodes();
        nodes.get(self.pick.min(nodes.len().saturating_sub(1)))?.get("botId")?.as_str().map(str::to_owned)
    }

    /// The control room, then every bot, blockers, tasks, handoffs and the role matrix.
    pub fn rows(&self) -> Vec<(String, String)> {
        let Some(data) = &self.data else { return Vec::new() };
        let mut rows = self.draft.as_ref().map(|draft| self.draft_rows(draft)).unwrap_or_default();
        let summary = &data["summary"];
        let count = |key: &str| summary[key].as_u64().unwrap_or(0);
        rows.push((
            "Summary".into(),
            format!(
                "{} working · {} needs you · {} blocked · {} tasks · {} handoffs",
                count("working"),
                count("needsInput"),
                count("blocked"),
                count("tasksOpen"),
                count("handoffsActive")
            ),
        ));
        let nodes = self.nodes();
        for (index, node) in nodes.iter().enumerate() {
            let marker = if index == self.pick.min(nodes.len().saturating_sub(1)) { "▸" } else { " " };
            let name = node["name"].as_str().unwrap_or("Bot");
            let lead = if node["lead"] == true { " ★" } else { "" };
            let status = status_label(node["status"].as_str().unwrap_or("idle"));
            let activity = node["activity"].as_str().unwrap_or("").trim();
            let tasks = node["tasks"].as_u64().unwrap_or(0);
            let used = node["budget"]["used"].as_u64().unwrap_or(0);
            let limit = node["budget"]["limit"].as_u64();
            let budget = limit.map_or_else(|| format!("{used} tok"), |limit| format!("{used}/{limit} tok"));
            let detail = if activity.is_empty() {
                format!("{status} · {tasks} open · {budget}")
            } else {
                format!("{status} · {activity} · {tasks} open · {budget}")
            };
            rows.push((format!("{marker} {name}{lead}"), detail));
        }
        rows.push(("Blockers".into(), String::new()));
        let blockers = data["blockers"].as_array().cloned().unwrap_or_default();
        if blockers.is_empty() {
            rows.push(("Nothing is blocked".into(), String::new()));
        }
        for blocker in &blockers {
            let title = blocker["title"].as_str().unwrap_or("Blocked");
            let detail = blocker["detail"].as_str().unwrap_or("").trim();
            let bot = blocker["botId"].as_str().unwrap_or("");
            rows.push((format!("! {title}"), format!("{bot} · {detail}")));
        }
        rows.push(("Tasks".into(), String::new()));
        let tasks = data["tasks"].as_array().cloned().unwrap_or_default();
        if tasks.is_empty() {
            rows.push(("No tasks yet".into(), String::new()));
        }
        for task in &tasks {
            let state = task["state"].as_str().unwrap_or("todo");
            let title = task["title"].as_str().unwrap_or("Task");
            let owner = task["botId"].as_str().unwrap_or("unassigned");
            let blocker = task["blocker"].as_str().unwrap_or("");
            let evidence = task["evidence"].as_array().map_or(0, Vec::len);
            let mut detail = format!("{state} · {owner} · {evidence} evidence");
            if !blocker.is_empty() {
                detail.push_str(&format!(" · {blocker}"));
            }
            rows.push((title.into(), detail));
        }
        rows.push(("Handoffs".into(), String::new()));
        let handoffs = data["handoffs"].as_array().cloned().unwrap_or_default();
        if handoffs.is_empty() {
            rows.push(("No handoffs yet".into(), String::new()));
        }
        for handoff in &handoffs {
            let title = handoff["title"].as_str().unwrap_or("Handoff");
            let from = handoff["fromBotId"].as_str().unwrap_or("");
            let to = handoff["toBotId"].as_str().unwrap_or("");
            let status = handoff["status"].as_str().unwrap_or("queued");
            rows.push((title.into(), format!("{from} → {to} · {status}")));
        }
        rows.push(("Who can do what".into(), String::new()));
        for matrix in data["roleMatrix"].as_array().into_iter().flatten() {
            let role = matrix["role"].as_str().unwrap_or("");
            let mark = |key: &str| if matrix[key] == true { "✓" } else { "·" };
            rows.push((
                role.to_owned(),
                format!(
                    "chat {} · approve {} · rules {} · extensions {} · artifacts {}",
                    mark("chat"),
                    mark("approve"),
                    mark("changeRules"),
                    mark("installExtensions"),
                    mark("viewArtifacts")
                ),
            ));
        }
        let audit = data["audit"].as_array().cloned().unwrap_or_default();
        if !audit.is_empty() {
            rows.push(("Recent changes".into(), String::new()));
            for line in audit.iter().take(8) {
                let action = line["action"].as_str().unwrap_or("Change");
                let detail = line["detail"].as_str().unwrap_or("");
                rows.push((action.into(), detail.into()));
            }
        }
        rows
    }
}

impl App {
    /// Opens the team screen; an older host answers an unknown method.
    pub fn open_team(&mut self) {
        self.sheet("teamOverview", json!({}), Reply::Team);
        self.overlays.push(Overlay::Team(Team { data: None, error: None, scroll: 0, pick: 0, draft: None }));
    }

    fn send_team_draft(&mut self, draft: &Draft, nodes: &[Value]) {
        let target = draft
            .target
            .checked_sub(1)
            .and_then(|index| nodes.get(index))
            .and_then(|node| node["botId"].as_str())
            .map(str::to_owned);
        match draft.kind {
            Kind::Handoff => {
                self.sheet(
                    "handoffTask",
                    json!({"title": draft.title.trim(), "context": draft.context.trim(), "toBotId": target}),
                    Reply::TeamChanged,
                );
            }
            Kind::Task => {
                self.sheet(
                    "createTeamTask",
                    json!({"title": draft.title.trim(), "detail": draft.context.trim(), "botId": target, "state": "todo"}),
                    Reply::TeamChanged,
                );
            }
        }
    }

    pub(in crate::tui) fn team_key(&mut self, mut t: Team, k: KeyEvent) -> Option<Overlay> {
        let nodes = t.nodes();
        if let Some(mut draft) = t.draft.take() {
            let mut send = false;
            match k.code {
                KeyCode::Esc => return Some(Overlay::Team(t)),
                KeyCode::Tab => draft.field = (draft.field + 1) % 3,
                KeyCode::BackTab => draft.field = (draft.field + 2) % 3,
                KeyCode::Backspace => match draft.field {
                    0 => {
                        draft.title.pop();
                    }
                    1 => {
                        draft.context.pop();
                    }
                    _ => {}
                },
                KeyCode::Left if draft.field == 2 => draft.target = draft.target.saturating_sub(1),
                KeyCode::Right if draft.field == 2 => draft.target = (draft.target + 1).min(nodes.len()),
                KeyCode::Enter if draft.kind == Kind::Handoff && draft.field == 1 => draft.context.push('\n'),
                KeyCode::Enter => send = true,
                KeyCode::Char('s') if k.modifiers.contains(crossterm::event::KeyModifiers::CONTROL) => send = true,
                KeyCode::Char(c) if draft.field < 2 => {
                    if draft.field == 0 {
                        draft.title.push(c);
                    } else {
                        draft.context.push(c);
                    }
                }
                _ => {}
            }
            let ready =
                !draft.title.trim().is_empty() && (draft.kind == Kind::Task || !draft.context.trim().is_empty());
            if send && ready {
                self.send_team_draft(&draft, &nodes);
                t.data = None;
                t.error = None;
            } else {
                t.draft = Some(draft);
            }
            return Some(Overlay::Team(t));
        }
        let n = t.rows().len();
        let bots = nodes.len();
        match k.code {
            KeyCode::Esc | KeyCode::Char('q') => return None,
            KeyCode::Down | KeyCode::Char('j') => t.scroll = (t.scroll + 1).min(n.saturating_sub(1)),
            KeyCode::Up | KeyCode::Char('k') => t.scroll = t.scroll.saturating_sub(1),
            KeyCode::PageDown => t.scroll = (t.scroll + 10).min(n.saturating_sub(1)),
            KeyCode::PageUp => t.scroll = t.scroll.saturating_sub(10),
            KeyCode::Home | KeyCode::Char('g') => t.scroll = 0,
            KeyCode::End | KeyCode::Char('G') => t.scroll = n.saturating_sub(1),
            KeyCode::Tab if bots > 0 => t.pick = (t.pick + 1) % bots,
            KeyCode::BackTab if bots > 0 => t.pick = (t.pick + bots - 1) % bots,
            KeyCode::Char('r') => {
                self.sheet("teamOverview", json!({}), Reply::Team);
                t.data = None;
                t.error = None;
            }
            KeyCode::Char('p') => {
                if let Some(bot) = t.selected() {
                    self.sheet("teamAction", json!({"action": "pause", "botId": bot}), Reply::Team);
                    t.data = None;
                    t.error = None;
                }
            }
            KeyCode::Char('s') => {
                if let Some(bot) = t.selected() {
                    self.sheet("teamAction", json!({"action": "askSummary", "botId": bot}), Reply::Team);
                    t.data = None;
                    t.error = None;
                }
            }
            KeyCode::Char('h') => {
                t.draft = Some(Draft {
                    kind: Kind::Handoff,
                    title: String::new(),
                    context: String::new(),
                    target: 0,
                    field: 0,
                });
            }
            KeyCode::Char('t') => {
                t.draft =
                    Some(Draft { kind: Kind::Task, title: String::new(), context: String::new(), target: 0, field: 0 });
            }
            _ => {}
        }
        Some(Overlay::Team(t))
    }
}

fn status_label(status: &str) -> &'static str {
    match status {
        "working" => "Working",
        "needsInput" => "Needs you",
        "error" => "Error",
        _ => "Idle",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_show_the_summary_tasks_and_roles() {
        let team = Team {
            data: Some(json!({
                "summary": {"working": 1, "needsInput": 0, "blocked": 1, "tasksOpen": 2, "handoffsActive": 0},
                "nodes": [{"botId": "b", "name": "Builder", "lead": true, "status": "working",
                           "activity": "tests", "tasks": 1, "budget": {"used": 10, "limit": 100}}],
                "blockers": [{"title": "Waiting", "detail": "API key", "botId": "b"}],
                "tasks": [{"id": "t", "title": "Ship", "state": "doing", "botId": "b", "evidence": []}],
                "handoffs": [],
                "roleMatrix": [{"role": "reader", "chat": false, "approve": false, "changeRules": false,
                                "installExtensions": false, "viewArtifacts": true}],
            })),
            error: None,
            scroll: 0,
            pick: 0,
            draft: None,
        };
        let rows = team.rows();
        assert!(rows.iter().any(|(label, _)| label.contains("Builder")));
        assert!(rows.iter().any(|(label, _)| label == "Ship"));
        assert!(rows.iter().any(|(label, detail)| label == "reader" && detail.contains("artifacts ✓")));
    }
}
