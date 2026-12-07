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

/// Which part of the team the screen shows: the room, the board, handoffs or the audit trail.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TeamPage {
    Room,
    Tasks,
    Handoffs,
    Audit,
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
    /// Which part of the team is shown.
    pub page: TeamPage,
    /// The audit trail's filter: `roles`, `cards`, `handoffs`, `interventions` or empty for all.
    pub audit_kind: &'static str,
    /// The board's order: `updated`, `created`, `state` or `title`.
    pub board_sort: &'static str,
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
            match self.page {
                TeamPage::Audit => "up/down scroll · a cycle kind · r refresh · 1 room · esc close",
                TeamPage::Tasks => "up/down scroll · o cycle order · r refresh · 1 room · esc close",
                _ => {
                    "1 room · 2 tasks · 3 handoffs · 4 audit · up/down scroll · tab pick · p pause · s summary · h handoff · t task · r refresh · esc close"
                }
            }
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

    /// The rows for the page the person is on: the room (summary, bots, blockers and the role
    /// matrix), the task board, handoffs, or the audit trail with its kind filter.
    pub fn rows(&self) -> Vec<(String, String)> {
        let Some(data) = &self.data else { return Vec::new() };
        let mut rows = self.draft.as_ref().map(|draft| self.draft_rows(draft)).unwrap_or_default();
        match self.page {
            TeamPage::Room => self.room_rows(data, &mut rows),
            TeamPage::Tasks => self.task_rows(data, &mut rows),
            TeamPage::Handoffs => self.handoff_rows(data, &mut rows),
            TeamPage::Audit => self.audit_rows(data, &mut rows),
        }
        rows
    }

    fn room_rows(&self, data: &Value, rows: &mut Vec<(String, String)>) {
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
    }

    fn task_rows(&self, data: &Value, rows: &mut Vec<(String, String)>) {
        rows.push(("Task board".into(), format!("order: {}", self.board_sort)));
        let mut tasks = data["tasks"].as_array().cloned().unwrap_or_default();
        sort_tasks(&mut tasks, self.board_sort);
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
    }

    fn handoff_rows(&self, data: &Value, rows: &mut Vec<(String, String)>) {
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
            let computer = handoff["computer"].as_str().map(|computer| format!(" · {computer}")).unwrap_or_default();
            rows.push((title.into(), format!("{from} → {to} · {status}{computer}")));
        }
    }

    fn audit_rows(&self, data: &Value, rows: &mut Vec<(String, String)>) {
        let kind = if self.audit_kind.is_empty() { "everything" } else { self.audit_kind };
        rows.push(("Team audit".into(), format!("kind: {kind}")));
        // The overview's lines already carry a `kind`; the terminal filters them here so the
        // screen works against a host before `teamAudit` existed.
        let lines: Vec<Value> = data["audit"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|line| self.audit_kind.is_empty() || line["kind"].as_str() == Some(self.audit_kind))
            .cloned()
            .collect();
        if lines.is_empty() {
            rows.push(("No team changes yet".into(), String::new()));
        }
        for line in &lines {
            let action = line["action"].as_str().unwrap_or("Change");
            let detail = line["detail"].as_str().unwrap_or("");
            let by = line["by"].as_str().unwrap_or("local");
            rows.push((action.into(), format!("{} · by {by} · {detail}", line["kind"].as_str().unwrap_or("change"))));
        }
    }
}

/// The board's order, matching `teams::board`: newest touch first, newest card first, to do to
/// done, or titles A to Z.
fn sort_tasks(tasks: &mut [Value], sort: &str) {
    match sort {
        "created" => tasks.sort_by_key(|task| std::cmp::Reverse(task["createdAt"].as_i64().unwrap_or(0))),
        "state" => {
            let rank = |state: &str| match state {
                "todo" => 0,
                "doing" => 1,
                "blocked" => 2,
                _ => 3,
            };
            tasks.sort_by_key(|task| rank(task["state"].as_str().unwrap_or("todo")));
        }
        "title" => tasks.sort_by_key(|task| task["title"].as_str().unwrap_or("").to_lowercase()),
        _ => tasks.sort_by_key(|task| {
            let state = task["state"].as_str().unwrap_or("todo");
            (state != "blocked", state == "done", std::cmp::Reverse(task["updatedAt"].as_i64().unwrap_or(0)))
        }),
    }
}

impl App {
    /// Opens the team screen; an older host answers an unknown method.
    pub fn open_team(&mut self) {
        self.sheet("teamOverview", json!({}), Reply::Team);
        self.overlays.push(Overlay::Team(Team {
            data: None,
            error: None,
            scroll: 0,
            pick: 0,
            draft: None,
            page: TeamPage::Room,
            audit_kind: "",
            board_sort: "updated",
        }));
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
            KeyCode::Char('1') => {
                t.page = TeamPage::Room;
                t.scroll = 0;
            }
            KeyCode::Char('2') => {
                t.page = TeamPage::Tasks;
                t.scroll = 0;
            }
            KeyCode::Char('3') => {
                t.page = TeamPage::Handoffs;
                t.scroll = 0;
            }
            KeyCode::Char('4') => {
                t.page = TeamPage::Audit;
                t.scroll = 0;
            }
            // `a` cycles the audit trail's kind: everything, roles, cards, handoffs, interventions.
            KeyCode::Char('a') if t.page == TeamPage::Audit => {
                t.audit_kind = match t.audit_kind {
                    "" => "roles",
                    "roles" => "cards",
                    "cards" => "handoffs",
                    "handoffs" => "interventions",
                    _ => "",
                };
                t.scroll = 0;
            }
            // `o` cycles the board's order; the host's own order comes first.
            KeyCode::Char('o') if t.page == TeamPage::Tasks => {
                t.board_sort = match t.board_sort {
                    "updated" => "created",
                    "created" => "state",
                    "state" => "title",
                    _ => "updated",
                };
                t.scroll = 0;
            }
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

    fn board() -> Team {
        Team {
            data: Some(json!({
                "summary": {"working": 1, "needsInput": 0, "blocked": 1, "tasksOpen": 2, "handoffsActive": 0},
                "nodes": [{"botId": "b", "name": "Builder", "lead": true, "status": "working",
                           "activity": "tests", "tasks": 1, "budget": {"used": 10, "limit": 100}}],
                "blockers": [{"title": "Waiting", "detail": "API key", "botId": "b"}],
                "tasks": [
                    {"id": "t1", "title": "Ship", "state": "doing", "botId": "b", "updatedAt": 2, "evidence": []},
                    {"id": "t2", "title": "Docs", "state": "blocked", "botId": "b", "updatedAt": 1, "evidence": []},
                ],
                "handoffs": [],
                "roleMatrix": [{"role": "reader", "chat": false, "approve": false, "changeRules": false,
                                "installExtensions": false, "viewArtifacts": true}],
                "audit": [
                    {"at": 2, "action": "A team card added", "detail": "b todo", "by": "phone", "kind": "cards"},
                    {"at": 1, "action": "A bot's role changed", "detail": "b phone reader", "by": "local", "kind": "roles"},
                ],
            })),
            error: None,
            scroll: 0,
            pick: 0,
            draft: None,
            page: TeamPage::Room,
            audit_kind: "",
            board_sort: "updated",
        }
    }

    #[test]
    fn rows_show_the_summary_tasks_and_roles() {
        let team = board();
        let rows = team.rows();
        assert!(rows.iter().any(|(label, _)| label.contains("Builder")));
        assert!(rows.iter().any(|(label, detail)| label == "reader" && detail.contains("artifacts ✓")));
    }

    #[test]
    fn the_task_page_orders_the_cards_the_same_way_the_host_does() {
        let mut team = board();
        team.page = TeamPage::Tasks;
        let labels: Vec<String> = team.rows().into_iter().map(|(label, _)| label).collect();
        let ship = labels.iter().position(|label| label == "Ship").unwrap();
        let docs = labels.iter().position(|label| label == "Docs").unwrap();
        assert!(docs < ship, "a blocked card comes first in the board's own order");

        team.board_sort = "title";
        let labels: Vec<String> = team.rows().into_iter().map(|(label, _)| label).collect();
        assert!(labels.iter().position(|label| label == "Docs") < labels.iter().position(|label| label == "Ship"));
    }

    #[test]
    fn the_audit_page_filters_by_kind() {
        let mut team = board();
        team.page = TeamPage::Audit;
        let all = team.rows();
        assert!(all.iter().any(|(label, _)| label.contains("role changed")));
        assert!(all.iter().any(|(label, _)| label.contains("card added")));
        assert!(all.iter().any(|(_, detail)| detail.contains("by phone")));

        team.audit_kind = "roles";
        let roles = team.rows();
        assert!(roles.iter().any(|(label, _)| label.contains("role changed")));
        assert!(!roles.iter().any(|(label, _)| label.contains("card added")));
    }

    #[test]
    fn every_page_names_its_own_keys_for_the_footer() {
        let mut team = board();
        team.page = TeamPage::Audit;
        assert!(team.footer().contains("a cycle kind"));
        team.page = TeamPage::Tasks;
        assert!(team.footer().contains("o cycle order"));
        team.page = TeamPage::Room;
        assert!(team.footer().contains("4 audit"));
    }
}
