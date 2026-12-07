//! The team screen: the lead bot's control room (summary, live work, budgets and blockers), the
//! role matrix, the task board, handoffs and the audit trail, with the same actions the apps
//! offer: pause a bot, ask it for a summary, assign a role, create or edit a card, send a handoff,
//! and close one by hand. Every action goes through the host methods the other clients use;
//! nothing is decided here.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use serde_json::{Value, json};

use super::super::app::{App, Overlay};
use super::Reply;

/// What a key acts on: a bot, a card, a handoff or a device's role row.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Focus {
    Node(usize),
    Task(usize),
    Handoff(usize),
    Role(usize),
}

/// The roles a person may hold, most allowed first.
pub const ROLES: [&str; 4] = ["owner", "editor", "operator", "reader"];

/// A card being written: title, then detail (a handoff's context), then the target bot.
pub struct Draft {
    pub kind: Kind,
    /// A card being edited keeps its id; `None` creates one.
    pub task: Option<String>,
    pub title: String,
    pub context: String,
    /// 0 is the automatic target (a handoff) or unassigned (a card), then the nodes.
    pub target: usize,
    /// 0 title, 1 detail/context, 2 target.
    pub field: usize,
}

impl Draft {
    fn ready(&self) -> bool {
        !self.title.trim().is_empty() && (self.kind == Kind::Task || !self.context.trim().is_empty())
    }
}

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

pub struct Team {
    /// The host's answer; `None` while it loads.
    pub data: Option<Value>,
    pub error: Option<String>,
    pub scroll: usize,
    /// Where the cursor is in the list; kept across refreshes so a role change stays on its row.
    pub focus: Option<Focus>,
    /// The bot a Tab press stepped to, for `p` and `s` when the cursor has no bot of its own.
    pub pick: usize,
    pub draft: Option<Draft>,
    /// The role picker's target: bot id, actor key, actor name, highlighted role index.
    pub role: Option<(String, String, String, usize)>,
    /// The handoff waiting for `y`: its id and title.
    pub confirm_close: Option<(String, String)>,
    /// Which part of the team is shown.
    pub page: TeamPage,
    /// The audit trail's filter: `roles`, `cards`, `handoffs`, `interventions` or empty for all.
    pub audit_kind: &'static str,
    /// The board's order: `updated`, `created`, `state` or `title`.
    pub board_sort: &'static str,
}

impl Team {
    pub fn idle() -> Self {
        Self {
            data: None,
            error: None,
            scroll: 0,
            focus: None,
            pick: 0,
            draft: None,
            role: None,
            confirm_close: None,
            page: TeamPage::Room,
            audit_kind: "",
            board_sort: "updated",
        }
    }

    fn nodes(&self) -> Vec<Value> {
        self.data.as_ref().and_then(|data| data["nodes"].as_array().cloned()).unwrap_or_default()
    }

    fn tasks(&self) -> Vec<Value> {
        self.data.as_ref().and_then(|data| data["tasks"].as_array().cloned()).unwrap_or_default()
    }

    fn handoffs(&self) -> Vec<Value> {
        self.data.as_ref().and_then(|data| data["handoffs"].as_array().cloned()).unwrap_or_default()
    }

    /// The cards in the order the page shows them: the room keeps the host's own, the board its
    /// chosen order.
    fn listed_tasks(&self) -> Vec<Value> {
        let mut tasks = self.tasks();
        if self.page == TeamPage::Tasks {
            sort_tasks(&mut tasks, self.board_sort);
        }
        tasks
    }

    /// Every device that may hold a role, in the order the roles section lists them:
    /// (bot id, bot name, actor key, actor name, role, this computer, is you).
    fn role_rows(&self) -> Vec<(String, String, String, String, String, bool, bool)> {
        let Some(data) = &self.data else { return Vec::new() };
        let mut out = Vec::new();
        for bot in data["roles"].as_array().into_iter().flatten() {
            let bot_id = bot["botId"].as_str().unwrap_or_default().to_owned();
            let bot_name = bot["name"].as_str().map_or_else(|| bot_id.clone(), str::to_owned);
            for actor in bot["roles"].as_array().into_iter().flatten() {
                out.push((
                    bot_id.clone(),
                    bot_name.clone(),
                    actor["actor"].as_str().unwrap_or_default().to_owned(),
                    actor["name"].as_str().unwrap_or_default().to_owned(),
                    actor["role"].as_str().unwrap_or("owner").to_owned(),
                    actor["actor"].as_str() == Some("local"),
                    actor["you"] == true,
                ));
            }
        }
        out
    }

    /// The rows shown, each with the item a key acts on when it is under the cursor.
    pub fn rows(&self) -> Vec<((String, String), Option<Focus>)> {
        let Some(data) = &self.data else { return Vec::new() };
        let mut rows = self.draft.as_ref().map(|draft| self.draft_rows(draft)).unwrap_or_default();
        match self.page {
            TeamPage::Room => self.room_rows(data, &mut rows),
            TeamPage::Tasks => self.task_rows(&mut rows),
            TeamPage::Handoffs => self.handoff_rows(&mut rows),
            TeamPage::Audit => self.audit_rows(&mut rows),
        }
        rows
    }

    /// The room: the summary, the bots, the blockers, the cards, the handoffs, who can do what and
    /// the newest changes.
    fn room_rows(&self, data: &Value, rows: &mut Vec<((String, String), Option<Focus>)>) {
        let summary = &data["summary"];
        let count = |key: &str| summary[key].as_u64().unwrap_or(0);
        rows.push((
            (
                "Summary".into(),
                format!(
                    "{} working · {} needs you · {} blocked · {} tasks · {} handoffs",
                    count("working"),
                    count("needsInput"),
                    count("blocked"),
                    count("tasksOpen"),
                    count("handoffsActive")
                ),
            ),
            None,
        ));
        let nodes = self.nodes();
        for (index, node) in nodes.iter().enumerate() {
            let marker = if self.focus == Some(Focus::Node(index)) { "▸" } else { " " };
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
            rows.push(((format!("{marker} {name}{lead}"), detail), Some(Focus::Node(index))));
        }
        rows.push((("Blockers".into(), String::new()), None));
        let blockers = data["blockers"].as_array().cloned().unwrap_or_default();
        if blockers.is_empty() {
            rows.push((("Nothing is blocked".into(), String::new()), None));
        }
        for blocker in &blockers {
            let title = blocker["title"].as_str().unwrap_or("Blocked");
            let detail = blocker["detail"].as_str().unwrap_or("").trim();
            let bot = blocker["botId"].as_str().unwrap_or("");
            rows.push(((format!("! {title}"), format!("{bot} · {detail}")), None));
        }
        rows.push((("Tasks".into(), String::new()), None));
        let tasks = self.listed_tasks();
        if tasks.is_empty() {
            rows.push((("No tasks yet".into(), "t creates one".into()), None));
        }
        for (index, task) in tasks.iter().enumerate() {
            let (title, detail) = task_line(task);
            let marker = if self.focus == Some(Focus::Task(index)) { "▸" } else { " " };
            rows.push(((format!("{marker} {title}"), detail), Some(Focus::Task(index))));
        }
        rows.push((("Handoffs".into(), String::new()), None));
        let handoffs = self.handoffs();
        if handoffs.is_empty() {
            rows.push((("No handoffs yet".into(), "h hands work off".into()), None));
        }
        for (index, handoff) in handoffs.iter().enumerate() {
            let marker = if self.focus == Some(Focus::Handoff(index)) { "▸" } else { " " };
            rows.push((
                (format!("{marker} {}", handoff["title"].as_str().unwrap_or("Handoff")), handoff_line(handoff)),
                Some(Focus::Handoff(index)),
            ));
        }
        rows.push((("Who can do what".into(), String::new()), None));
        for matrix in data["roleMatrix"].as_array().into_iter().flatten() {
            let role = matrix["role"].as_str().unwrap_or("");
            let mark = |key: &str| if matrix[key] == true { "✓" } else { "·" };
            rows.push((
                (
                    role.to_owned(),
                    format!(
                        "chat {} · approve {} · rules {} · extensions {} · artifacts {}",
                        mark("chat"),
                        mark("approve"),
                        mark("changeRules"),
                        mark("installExtensions"),
                        mark("viewArtifacts")
                    ),
                ),
                None,
            ));
        }
        for (index, (_, bot_name, _, name, role, local, you)) in self.role_rows().iter().enumerate() {
            let here = self.focus == Some(Focus::Role(index));
            let marker = if here { "▸" } else { " " };
            let also = if *you { " (you)" } else { "" };
            let locked = if *local { " · this computer, always the owner".to_owned() } else { String::new() };
            let value = if *local { "owner".to_owned() } else { role.clone() };
            rows.push((
                (format!("{marker} {name}{also}"), format!("{bot_name} · {value}{locked}")),
                Some(Focus::Role(index)),
            ));
        }
        let audit = data["audit"].as_array().cloned().unwrap_or_default();
        if !audit.is_empty() {
            rows.push((("Recent changes".into(), String::new()), None));
            for line in audit.iter().take(8) {
                let action = line["action"].as_str().unwrap_or("Change");
                let detail = line["detail"].as_str().unwrap_or("");
                rows.push(((action.into(), detail.into()), None));
            }
        }
    }

    /// The board in its chosen order.
    fn task_rows(&self, rows: &mut Vec<((String, String), Option<Focus>)>) {
        rows.push((("Task board".into(), format!("order: {}", self.board_sort)), None));
        let tasks = self.listed_tasks();
        if tasks.is_empty() {
            rows.push((("No tasks yet".into(), "t creates one".into()), None));
        }
        for (index, task) in tasks.iter().enumerate() {
            let (title, detail) = task_line(task);
            let marker = if self.focus == Some(Focus::Task(index)) { "▸" } else { " " };
            rows.push(((format!("{marker} {title}"), detail), Some(Focus::Task(index))));
        }
    }

    fn handoff_rows(&self, rows: &mut Vec<((String, String), Option<Focus>)>) {
        rows.push((("Handoffs".into(), String::new()), None));
        let handoffs = self.handoffs();
        if handoffs.is_empty() {
            rows.push((("No handoffs yet".into(), "h hands work off".into()), None));
        }
        for (index, handoff) in handoffs.iter().enumerate() {
            let marker = if self.focus == Some(Focus::Handoff(index)) { "▸" } else { " " };
            rows.push((
                (format!("{marker} {}", handoff["title"].as_str().unwrap_or("Handoff")), handoff_line(handoff)),
                Some(Focus::Handoff(index)),
            ));
        }
    }

    fn audit_rows(&self, rows: &mut Vec<((String, String), Option<Focus>)>) {
        let kind = if self.audit_kind.is_empty() { "everything" } else { self.audit_kind };
        rows.push((("Team audit".into(), format!("kind: {kind}")), None));
        // The overview's lines already carry a `kind`; the terminal filters them here so the
        // screen works against a host before `teamAudit` existed.
        let lines: Vec<Value> = self
            .data
            .as_ref()
            .and_then(|data| data["audit"].as_array().cloned())
            .unwrap_or_default()
            .into_iter()
            .filter(|line| self.audit_kind.is_empty() || line["kind"].as_str() == Some(self.audit_kind))
            .collect();
        if lines.is_empty() {
            rows.push((("No team changes yet".into(), String::new()), None));
        }
        for line in &lines {
            let action = line["action"].as_str().unwrap_or("Change");
            let detail = line["detail"].as_str().unwrap_or("");
            let by = line["by"].as_str().unwrap_or("local");
            rows.push((
                (action.into(), format!("{} · by {by} · {detail}", line["kind"].as_str().unwrap_or("change"))),
                None,
            ));
        }
    }

    /// The draft's own rows come first, and its index tells the cursor what it edits.
    fn draft_rows(&self, draft: &Draft) -> Vec<((String, String), Option<Focus>)> {
        let prompt = match (draft.kind, &draft.task) {
            (Kind::Handoff, _) => "New handoff",
            (Kind::Task, Some(_)) => "Edit task",
            (Kind::Task, None) => "New task",
        };
        let active = |field: usize| if draft.field == field { "» " } else { "  " };
        let detail = if draft.kind == Kind::Handoff { "Context" } else { "Detail" };
        let target = if draft.kind == Kind::Task { "Owner" } else { "Target" };
        vec![
            ((prompt.into(), "Tab next · Enter send · Esc cancel".into()), None),
            ((format!("{}Title", active(0)), draft.title.clone()), None),
            ((format!("{}{detail}", active(1)), draft.context.replace('\n', " ")), None),
            ((format!("{}{target}", active(2)), self.target_name(draft)), None),
        ]
    }

    fn target_name(&self, draft: &Draft) -> String {
        if draft.target == 0 {
            return if draft.kind == Kind::Task {
                "Unassigned".to_owned()
            } else {
                "Choose by health and load".to_owned()
            };
        }
        self.nodes().get(draft.target - 1).and_then(|node| node["name"].as_str()).unwrap_or("Bot").to_owned()
    }

    pub fn footer(&self) -> &'static str {
        if self.confirm_close.is_some() {
            "y closes it by hand · esc cancels"
        } else if self.role.is_some() {
            "←→ role · enter save · esc cancel"
        } else if self.draft.is_some() {
            "type · tab next · ←→ target · enter send · esc cancel"
        } else {
            match self.page {
                TeamPage::Audit => "↑↓ scroll · a cycle kind · r refresh · 1 room · esc",
                TeamPage::Tasks => "↑↓ scroll · o cycle order · e edit card · t new card · r refresh · 1 room · esc",
                TeamPage::Handoffs => "↑↓ scroll · x close · h handoff · r refresh · 1 room · esc",
                TeamPage::Room => {
                    "1 room · 2 tasks · 3 handoffs · 4 audit · ↑↓ scroll · tab pick · e role · p pause · s summary · h handoff · t card · r refresh · esc"
                }
            }
        }
    }

    /// The bot a key acts on: the bot under the cursor, whether its own row or a device's role row.
    /// A card or handoff row names no bot to pause, so `p` and `s` ask for a bot row.
    fn selected_bot(&self) -> Option<String> {
        let nodes = self.nodes();
        let index = match self.focus? {
            Focus::Node(index) => index,
            Focus::Role(index) => {
                let bot_id = self.role_rows().get(index)?.0.clone();
                nodes.iter().position(|node| node["botId"].as_str() == Some(bot_id.as_str()))?
            }
            Focus::Task(_) | Focus::Handoff(_) => return None,
        };
        nodes.get(index)?.get("botId")?.as_str().map(str::to_owned)
    }

    fn selected_task(&self) -> Option<Value> {
        let Some(Focus::Task(index)) = self.focus else { return None };
        self.listed_tasks().get(index).cloned()
    }

    fn selected_handoff(&self) -> Option<Value> {
        let Some(Focus::Handoff(index)) = self.focus else { return None };
        self.handoffs().get(index).cloned()
    }

    /// The device whose role row is under the cursor: bot id, actor, name, current role.
    fn selected_role(&self) -> Option<(String, String, String, String)> {
        let Some(Focus::Role(index)) = self.focus else { return None };
        let (bot, _, actor, name, role, local, _) = self.role_rows().get(index)?.clone();
        (!local).then_some((bot, actor, name, role))
    }

    /// The index in [`Self::rows`] of the row that holds `focus`, for the highlight.
    pub fn row_index(&self, focus: Focus) -> Option<usize> {
        self.rows().iter().position(|(_, target)| target.is_some_and(|item| same(item, focus)))
    }
}

/// A card's title and the line under it: its state, owner, evidence and blocker.
fn task_line(task: &Value) -> (String, String) {
    let state = task["state"].as_str().unwrap_or("todo");
    let title = task["title"].as_str().unwrap_or("Task");
    let owner = task["botId"].as_str().unwrap_or("unassigned");
    let blocker = task["blocker"].as_str().unwrap_or("");
    let evidence = task["evidence"].as_array().map_or(0, Vec::len);
    let mut detail = format!("{state} · {owner} · {evidence} evidence");
    if !blocker.is_empty() {
        detail.push_str(&format!(" · {blocker}"));
    }
    (title.to_owned(), detail)
}

/// A handoff's line: who sent it, to whom, whether it settled, and the other computer when it left
/// this one.
fn handoff_line(handoff: &Value) -> String {
    let from = handoff["fromBotId"].as_str().unwrap_or("");
    let to = handoff["toBotId"].as_str().unwrap_or("");
    let status = handoff["status"].as_str().unwrap_or("queued");
    let computer = handoff["computer"].as_str().map(|computer| format!(" · {computer}")).unwrap_or_default();
    format!("{from} → {to} · {status}{computer}")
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
        self.overlays.push(Overlay::Team(Team::idle()));
    }

    fn refresh_team(&mut self, t: &mut Team) {
        self.sheet("teamOverview", json!({}), Reply::Team);
        t.data = None;
        t.error = None;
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
                let (method, body) = match &draft.task {
                    Some(id) => (
                        "updateTeamTask",
                        json!({
                            "taskId": id,
                            "title": draft.title.trim(),
                            "detail": draft.context.trim(),
                            "botId": target.unwrap_or_default(),
                        }),
                    ),
                    None => (
                        "createTeamTask",
                        json!({
                            "title": draft.title.trim(),
                            "detail": draft.context.trim(),
                            "botId": target,
                            "state": "todo",
                        }),
                    ),
                };
                self.sheet(method, body, Reply::TeamChanged);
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
                KeyCode::Char('s') if k.modifiers.contains(KeyModifiers::CONTROL) => send = true,
                KeyCode::Char(c) if draft.field < 2 => {
                    if draft.field == 0 {
                        draft.title.push(c);
                    } else {
                        draft.context.push(c);
                    }
                }
                _ => {}
            }
            if send && draft.ready() {
                self.send_team_draft(&draft, &nodes);
                t.data = None;
                t.error = None;
            } else {
                if send {
                    self.flash(match draft.kind {
                        Kind::Task => "A card needs a title first",
                        Kind::Handoff => "A handoff needs a title and its context",
                    });
                }
                t.draft = Some(draft);
            }
            return Some(Overlay::Team(t));
        }
        if let Some((bot, actor, name, at)) = t.role.take() {
            let at = at.min(ROLES.len() - 1);
            t.role = match k.code {
                KeyCode::Esc => None,
                KeyCode::Left | KeyCode::Char('h') => Some((bot, actor, name, (at + ROLES.len() - 1) % ROLES.len())),
                KeyCode::Right | KeyCode::Char('l') | KeyCode::Tab => Some((bot, actor, name, (at + 1) % ROLES.len())),
                KeyCode::Enter => {
                    self.sheet(
                        "setTeamRole",
                        json!({"botId": bot, "actor": actor, "role": ROLES[at]}),
                        Reply::TeamChanged,
                    );
                    t.data = None;
                    t.error = None;
                    None
                }
                _ => Some((bot, actor, name, at)),
            };
            return Some(Overlay::Team(t));
        }
        if let Some((id, title)) = t.confirm_close.take() {
            match k.code {
                KeyCode::Char('y') => {
                    self.sheet("handoffClose", json!({"handoffId": id, "status": "cancelled"}), Reply::TeamChanged);
                    t.data = None;
                    t.error = None;
                }
                KeyCode::Esc => {}
                _ => t.confirm_close = Some((id, title)),
            }
            return Some(Overlay::Team(t));
        }
        let n = t.rows().len();
        let bots = nodes.len();
        match k.code {
            KeyCode::Esc | KeyCode::Char('q') => return None,
            KeyCode::Down | KeyCode::Char('j') => {
                t.scroll = (t.scroll + 1).min(n.saturating_sub(1));
                step_focus(&mut t, 1);
            }
            KeyCode::Up | KeyCode::Char('k') => {
                t.scroll = t.scroll.saturating_sub(1);
                step_focus(&mut t, -1);
            }
            KeyCode::PageDown => t.scroll = (t.scroll + 10).min(n.saturating_sub(1)),
            KeyCode::PageUp => t.scroll = t.scroll.saturating_sub(10),
            KeyCode::Home | KeyCode::Char('g') => t.scroll = 0,
            KeyCode::End | KeyCode::Char('G') => t.scroll = n.saturating_sub(1),
            KeyCode::Tab if bots > 0 => {
                t.pick = (t.pick + 1) % bots;
                t.focus = Some(Focus::Node(t.pick));
            }
            KeyCode::BackTab if bots > 0 => {
                t.pick = (t.pick + bots - 1) % bots;
                t.focus = Some(Focus::Node(t.pick));
            }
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
            KeyCode::Char('r') => self.refresh_team(&mut t),
            KeyCode::Char('p') => {
                if let Some(bot) = t.selected_bot() {
                    self.sheet("teamAction", json!({"action": "pause", "botId": bot}), Reply::Team);
                    t.data = None;
                    t.error = None;
                } else {
                    self.flash("Pick a bot to pause");
                }
            }
            KeyCode::Char('s') => {
                if let Some(bot) = t.selected_bot() {
                    self.sheet("teamAction", json!({"action": "askSummary", "botId": bot}), Reply::Team);
                    t.data = None;
                    t.error = None;
                } else {
                    self.flash("Pick a bot to ask for a summary");
                }
            }
            KeyCode::Char('e') => {
                if let Some(task) = t.selected_task() {
                    t.draft = Some(edit_task_draft(&task, &nodes));
                } else if let Some((bot, actor, name, role)) = t.selected_role() {
                    let at = ROLES.iter().position(|r| *r == role).unwrap_or(0);
                    t.role = Some((bot, actor, name, at));
                } else {
                    self.flash("Pick a card to edit, or a device row to change its role");
                }
            }
            KeyCode::Char('h') => {
                t.draft = Some(Draft {
                    kind: Kind::Handoff,
                    task: None,
                    title: String::new(),
                    context: String::new(),
                    target: 0,
                    field: 0,
                });
            }
            KeyCode::Char('t') => t.draft = Some(new_task_draft()),
            KeyCode::Char('x') => {
                if let Some(handoff) = t.selected_handoff() {
                    let id = handoff["id"].as_str().unwrap_or_default().to_owned();
                    let title = handoff["title"].as_str().unwrap_or("Handoff").to_owned();
                    t.confirm_close = Some((id, title));
                } else {
                    self.flash("Pick a handoff to close");
                }
            }
            _ => {}
        }
        Some(Overlay::Team(t))
    }
}

/// One step through the pickable rows: from the current focus to the next bot, card, handoff or role.
fn step_focus(t: &mut Team, delta: isize) {
    let pickable: Vec<Focus> = t.rows().iter().filter_map(|(_, target)| *target).collect();
    if pickable.is_empty() {
        return;
    }
    let at = t.focus.and_then(|focus| pickable.iter().position(|item| same(*item, focus)));
    let next = match at {
        Some(index) => usize::try_from((index as isize + delta).clamp(0, pickable.len() as isize - 1)).unwrap_or(0),
        None if delta >= 0 => 0,
        None => pickable.len() - 1,
    };
    t.focus = Some(pickable[next]);
    if let Focus::Node(index) = pickable[next] {
        t.pick = index;
    }
    // Keep the highlighted row in view: the scroll follows the focus rather than only stepping.
    if let Some(row) = t.row_index(pickable[next]) {
        t.scroll = row;
    }
}

fn same(a: Focus, b: Focus) -> bool {
    match (a, b) {
        (Focus::Node(x), Focus::Node(y))
        | (Focus::Task(x), Focus::Task(y))
        | (Focus::Handoff(x), Focus::Handoff(y))
        | (Focus::Role(x), Focus::Role(y)) => x == y,
        _ => false,
    }
}

fn new_task_draft() -> Draft {
    Draft { kind: Kind::Task, task: None, title: String::new(), context: String::new(), target: 0, field: 0 }
}

fn edit_task_draft(task: &Value, nodes: &[Value]) -> Draft {
    let target = task["botId"]
        .as_str()
        .and_then(|id| nodes.iter().position(|node| node["botId"].as_str() == Some(id)))
        .map_or(0, |index| index + 1);
    Draft {
        kind: Kind::Task,
        task: task["id"].as_str().map(str::to_owned),
        title: task["title"].as_str().unwrap_or_default().to_owned(),
        context: task["detail"].as_str().unwrap_or_default().to_owned(),
        target,
        field: 0,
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

    fn team(data: Value) -> Team {
        Team { data: Some(data), ..Team::idle() }
    }

    fn sample() -> Team {
        team(json!({
            "summary": {"working": 1, "needsInput": 0, "blocked": 1, "tasksOpen": 2, "handoffsActive": 0},
            "nodes": [{"botId": "b", "name": "Builder", "lead": true, "status": "working",
                       "activity": "tests", "tasks": 1, "budget": {"used": 10, "limit": 100}}],
            "blockers": [{"title": "Waiting", "detail": "API key", "botId": "b"}],
            "tasks": [{"id": "t", "title": "Ship", "state": "doing", "botId": "b", "evidence": []}],
            "handoffs": [{"id": "h", "title": "Docs", "fromBotId": "b", "toBotId": "c", "status": "queued"}],
            "roleMatrix": [{"role": "reader", "chat": false, "approve": false, "changeRules": false,
                            "installExtensions": false, "viewArtifacts": true}],
            "roles": [{"botId": "b", "name": "Builder", "roles": [
                {"actor": "local", "name": "This computer", "role": "owner", "you": true, "assigned": true},
                {"actor": "phone", "name": "Phone", "role": "reader", "you": false, "assigned": false}
            ]}],
            "audit": [{"action": "A bot's role changed", "detail": "b phone editor"}],
        }))
    }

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
            ..Team::idle()
        }
    }

    #[test]
    fn rows_show_the_summary_tasks_roles_and_cards_with_targets() {
        let team = sample();
        let rows = team.rows();
        assert!(rows.iter().any(|((label, _), _)| label.contains("Builder")));
        assert!(rows.iter().any(|((label, _), target)| label == "Ship" && *target == Some(Focus::Task(0))));
        assert!(rows.iter().any(|((label, detail), _)| label == "reader" && detail.contains("artifacts ✓")));
        assert!(rows.iter().any(|((label, _), target)| label.contains("Phone") && *target == Some(Focus::Role(1))));
        assert!(rows.iter().any(|((label, _), _)| label == "A bot's role changed"));
    }

    #[test]
    fn an_empty_board_says_how_to_add_one() {
        let team = team(json!({"summary": {}, "nodes": [], "blockers": [], "tasks": [], "handoffs": [],
            "roleMatrix": [], "roles": []}));
        let rows = team.rows();
        assert!(rows.iter().any(|((label, detail), _)| label == "No tasks yet" && detail.contains("t creates")));
        assert!(rows.iter().any(|((label, detail), _)| label == "No handoffs yet" && detail.contains("h hands")));
    }

    #[test]
    fn a_draft_needs_a_title_and_a_handoff_needs_its_context() {
        let mut draft = new_task_draft();
        assert!(!draft.ready());
        draft.title = "Ship".into();
        assert!(draft.ready(), "a card needs only a title");
        let handoff = Draft {
            kind: Kind::Handoff,
            task: None,
            title: "Ship".into(),
            context: String::new(),
            target: 0,
            field: 0,
        };
        assert!(!handoff.ready(), "a handoff also needs its context");
    }

    #[test]
    fn editing_a_card_keeps_its_owner_and_id() {
        let nodes = vec![json!({"botId": "b", "name": "Builder"}), json!({"botId": "c", "name": "Docs"})];
        let task = json!({"id": "t1", "title": "Ship", "detail": "before the release", "botId": "c"});
        let draft = edit_task_draft(&task, &nodes);
        assert_eq!(draft.task.as_deref(), Some("t1"));
        assert_eq!(draft.target, 2, "the second node is the current owner");
        assert_eq!(draft.context, "before the release");
    }

    #[test]
    fn the_cursor_steps_through_bots_cards_handoffs_and_roles() {
        let mut team = sample();
        assert_eq!(team.focus, None);
        step_focus(&mut team, 1);
        assert_eq!(team.focus, Some(Focus::Node(0)));
        assert_eq!(team.pick, 0, "stepping onto a bot keeps its pick");
        step_focus(&mut team, 1);
        assert_eq!(team.focus, Some(Focus::Task(0)));
        step_focus(&mut team, 1);
        assert_eq!(team.focus, Some(Focus::Handoff(0)));
        step_focus(&mut team, 1);
        assert_eq!(team.focus, Some(Focus::Role(0)));
        step_focus(&mut team, 1);
        assert_eq!(team.focus, Some(Focus::Role(1)), "the last row holds at the end");
    }

    #[test]
    fn rows_show_the_summary_tasks_and_roles() {
        let team = board();
        let rows = team.rows();
        assert!(rows.iter().any(|((label, _), _)| label.contains("Builder")));
        assert!(rows.iter().any(|((label, detail), _)| label == "reader" && detail.contains("artifacts ✓")));
    }

    #[test]
    fn the_task_page_orders_the_cards_the_same_way_the_host_does() {
        let mut team = board();
        team.page = TeamPage::Tasks;
        let labels: Vec<String> = team.rows().into_iter().map(|((label, _), _)| label.trim().to_owned()).collect();
        let ship = labels.iter().position(|label| label == "Ship").unwrap();
        let docs = labels.iter().position(|label| label == "Docs").unwrap();
        assert!(docs < ship, "a blocked card comes first in the board's own order");

        team.board_sort = "title";
        let labels: Vec<String> = team.rows().into_iter().map(|((label, _), _)| label).collect();
        assert!(
            labels.iter().position(|label| label.contains("Docs"))
                < labels.iter().position(|label| label.contains("Ship"))
        );
    }

    #[test]
    fn the_audit_page_filters_by_kind() {
        let mut team = board();
        team.page = TeamPage::Audit;
        let all = team.rows();
        assert!(all.iter().any(|((label, _), _)| label.contains("role changed")));
        assert!(all.iter().any(|((label, _), _)| label.contains("card added")));
        assert!(all.iter().any(|((_, detail), _)| detail.contains("by phone")));

        team.audit_kind = "roles";
        let roles = team.rows();
        assert!(roles.iter().any(|((label, _), _)| label.contains("role changed")));
        assert!(!roles.iter().any(|((label, _), _)| label.contains("card added")));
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
