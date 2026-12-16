#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `apps/mobile/src/features/issues/logic.ts` (Apache 2.0): tasks ("issues")
//! on the phone — the row's state, its filters, the list by stage and board column, the column picker, and a new
//! task's due date.
//!
//! "Committed" is nobody's to set: an issue is in progress when an agent starts, in review when it links a PR, and
//! in progress with no run alive is stalled. The list is grouped by stage, so only what happens inside one shows on
//! its row (working, waiting on you, stalled, a PR in review). Only `botInsights` uses this.
//!
//! `bdots_calendar_pager` owns the day arithmetic; `bdots_markdown` reads a title's code and bold.

use serde_json::{Value, json};

/// The board's columns on the phone, in the web's order.
pub const BOARD_STAGES: &[&str] = &["todo", "in_progress", "in_review", "done"];

/// The list's filters.
pub const ISSUE_FILTERS: &[&str] = &["open", "mine", "agents", "done"];

/// "Due" in the new-task sheet: simple choices, no date picker.
pub const DUE_CHOICES: &[&str] = &["none", "today", "tomorrow", "friday", "nextWeek"];

/// The stages a list shows open, and the closed ones.
const OPEN_STAGES: &[&str] = &["in_progress", "in_review", "todo"];
const CLOSED_STAGES: &[&str] = &["done", "canceled"];
const ALL_STAGES: &[&str] = &["todo", "in_progress", "in_review", "done", "canceled"];

/// An agent's live run on an issue.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Work {
    /// `running`, `waiting_approval`, `waiting_input`, `stalled`…
    pub state: String,
    /// The tools it called, oldest first.
    pub steps: Vec<String>,
}

/// A task.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Issue {
    pub id: String,
    pub number: i64,
    /// `todo`, `in_progress`, `in_review`, `done`, `canceled`.
    pub status: String,
    pub column_id: Option<String>,
    /// `(type, id)` pairs: `person` or `agent`.
    pub assignees: Vec<(String, String)>,
    pub criteria: Vec<bool>,
    pub pull_requests: Vec<String>,
    pub due_date: Option<String>,
    pub board_rank: i64,
    pub updated_at: Option<String>,
    pub work: Option<Work>,
}

/// A board column inside a stage.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Column {
    pub id: String,
    pub name: Option<String>,
    pub stage: String,
}

/// One stage's section in the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Section {
    pub stage: &'static str,
    pub count: usize,
    /// Show each column's name: the stage has more than one column, or a named one.
    pub show_columns: bool,
    pub groups: Vec<(Option<Column>, Vec<Issue>)>,
}

/// A task's title as plain words, its code and bold marks left out.
pub fn task_title_text(title: &str) -> String {
    crate::bdots_markdown::code_and_bold_parts(title).iter().map(|(text, _)| text.as_str()).collect()
}

/// Whether an issue is still open.
pub fn is_open(status: &str) -> bool {
    status != "done" && status != "canceled"
}

/// Whether a person or agent is on it.
pub fn is_assignee(issue: &Issue, kind: &str, id: &str) -> bool {
    issue.assignees.iter().any(|(assignee_kind, assignee_id)| assignee_kind == kind && assignee_id == id)
}

/// What a row shows as its state (the chip).
pub fn issue_state(issue: &Issue) -> &'static str {
    if issue.status == "done" {
        return "done";
    }
    if issue.status == "canceled" {
        return "canceled";
    }
    if let Some(work) = &issue.work {
        match work.state.as_str() {
            "running" => return "running",
            "waiting_approval" | "waiting_input" => return "waiting",
            "stalled" => return "stalled",
            _ => {}
        }
    }
    if issue.status == "in_review" {
        return "review";
    }
    if issue.status == "in_progress" {
        return "progress";
    }
    "todo"
}

/// The state a row in the list still says, the section already saying its stage.
pub fn list_state(issue: &Issue) -> Option<&'static str> {
    let state = issue_state(issue);
    if matches!(state, "running" | "waiting" | "stalled") {
        return Some(state);
    }
    if state == "review" && latest_pr(issue).is_some() {
        return Some(state);
    }
    None
}

/// The agent on it waits on a person.
pub fn waits_on_you(issue: &Issue) -> bool {
    issue_state(issue) == "waiting"
}

/// Whether an issue passes a filter.
pub fn passes_filter(issue: &Issue, filter: &str, me: Option<&str>) -> bool {
    match filter {
        "open" => is_open(&issue.status),
        "mine" => {
            is_open(&issue.status) && (me.is_some_and(|me| is_assignee(issue, "person", me)) || waits_on_you(issue))
        }
        "agents" => is_open(&issue.status) && issue.assignees.iter().any(|(kind, _)| kind == "agent"),
        "done" => !is_open(&issue.status),
        _ => false,
    }
}

/// The stage's columns, in board order.
pub fn stage_columns(columns: &[Column], stage: &str) -> Vec<Column> {
    columns.iter().filter(|column| column.stage == stage).cloned().collect()
}

/// The board is customized in this stage: more than one column, or a column with its own name.
pub fn stage_customized(columns: &[Column]) -> bool {
    columns.len() > 1 || columns.iter().any(|column| column.name.is_some())
}

/// The column an issue sits in: its own when it belongs to its stage, else the stage's first.
pub fn column_of_issue(issue: &Issue, columns: &[Column]) -> Option<Column> {
    if let Some(own) = issue.column_id.as_deref() {
        if let Some(found) = columns.iter().find(|column| column.id == own && column.stage == issue.status) {
            return Some(found.clone());
        }
    }
    columns.iter().find(|column| column.stage == issue.status).cloned()
}

/// Inside a column: the board's order, then the newest number.
pub fn board_order(issues: &[Issue]) -> Vec<Issue> {
    let mut out = issues.to_vec();
    out.sort_by(|left, right| left.board_rank.cmp(&right.board_rank).then_with(|| right.number.cmp(&left.number)));
    out
}

/// What needs someone comes first, then what is moving.
fn urgency(issue: &Issue) -> u8 {
    match issue_state(issue) {
        "waiting" => 0,
        "running" => 1,
        "stalled" => 2,
        _ => 3,
    }
}

/// The list's sections, one per stage, and inside each its columns in board order.
pub fn issue_sections(list: &[Issue], filter: &str, me: Option<&str>, columns: &[Column]) -> Vec<Section> {
    let shown: Vec<&Issue> = list.iter().filter(|issue| passes_filter(issue, filter, me)).collect();
    let stages = if filter == "done" { CLOSED_STAGES } else { OPEN_STAGES };
    let mut out = Vec::new();
    for stage in stages {
        let items: Vec<&Issue> = shown.iter().filter(|issue| issue.status == *stage).copied().collect();
        if items.is_empty() {
            continue;
        }
        let cols = stage_columns(columns, stage);
        let mut groups: Vec<(Option<Column>, Vec<Issue>)> = Vec::new();
        let loose: Vec<Issue> = items
            .iter()
            .filter(|issue| column_of_issue(issue, &cols).is_none())
            .map(|issue| (*issue).clone())
            .collect();
        if !loose.is_empty() {
            groups.push((None, board_order(&loose)));
        }
        for column in &cols {
            let in_column: Vec<Issue> = items
                .iter()
                .filter(|issue| column_of_issue(issue, &cols).is_some_and(|own| own.id == column.id))
                .map(|issue| (*issue).clone())
                .collect();
            if !in_column.is_empty() {
                groups.push((Some(column.clone()), board_order(&in_column)));
            }
        }
        out.push(Section { stage, count: items.len(), show_columns: stage_customized(&cols), groups });
    }
    out
}

/// Tasks as one list: what waits on you, then each open stage, then what was finished today.
pub fn task_list_sections(list: &[Issue], me: Option<&str>, today: &str) -> Vec<(&'static str, Vec<Issue>)> {
    let mine: Vec<Issue> = list.iter().filter(|issue| passes_filter(issue, "mine", me)).cloned().collect();
    let taken: Vec<&str> = mine.iter().map(|issue| issue.id.as_str()).collect();
    let rank = |issues: &mut Vec<Issue>| {
        issues.sort_by(|left, right| {
            urgency(left)
                .cmp(&urgency(right))
                .then_with(|| left.board_rank.cmp(&right.board_rank).then_with(|| right.number.cmp(&left.number)))
        });
    };
    let stage = |status: &str| {
        let mut items: Vec<Issue> = list
            .iter()
            .filter(|issue| issue.status == status && !taken.contains(&issue.id.as_str()))
            .cloned()
            .collect();
        rank(&mut items);
        items
    };
    let done_today: Vec<Issue> = list
        .iter()
        .filter(|issue| issue.status == "done" && issue.updated_at.as_deref().is_some_and(|at| at.starts_with(today)))
        .cloned()
        .collect();
    let mut mine = mine;
    rank(&mut mine);
    let sections = vec![
        ("mine", mine),
        ("in_progress", stage("in_progress")),
        ("in_review", stage("in_review")),
        ("todo", stage("todo")),
        ("doneToday", done_today),
    ];
    sections.into_iter().filter(|(_, items)| !items.is_empty()).collect()
}

/// The column picker: the stages in board order, each with its columns (stages without columns left out).
pub fn column_choices(columns: &[Column]) -> Vec<(&'static str, Vec<Column>)> {
    ALL_STAGES
        .iter()
        .filter_map(|stage| {
            let cols = stage_columns(columns, stage);
            if cols.is_empty() { None } else { Some((*stage, cols)) }
        })
        .collect()
}

/// Criteria checked and in all ("2/4"); none without criteria.
pub fn criteria_progress(issue: &Issue) -> Option<(usize, usize)> {
    if issue.criteria.is_empty() {
        return None;
    }
    Some((issue.criteria.iter().filter(|done| **done).count(), issue.criteria.len()))
}

/// The last PR linked.
pub fn latest_pr(issue: &Issue) -> Option<String> {
    issue.pull_requests.last().cloned()
}

/// The step the agent is on now (its last tool call), only while it works.
pub fn current_step(work: Option<&Work>) -> Option<String> {
    let work = work?;
    if work.state == "stalled" { None } else { work.steps.last().cloned() }
}

/// Whole minutes since the run started, at least 0.
pub fn minutes_since(start_ms: i64, now_ms: i64) -> i64 {
    ((now_ms - start_ms) / 60_000).max(0)
}

/// Late: the due date passed while the issue is open.
pub fn is_late(due_date: Option<&str>, status: &str, today: &str) -> bool {
    due_date.is_some_and(|due| is_open(status) && due < today)
}

/// The day a due choice means (none for no due date).
pub fn due_date_of(choice: &str, today: crate::bdots_calendar_pager::Day) -> Option<String> {
    use crate::bdots_calendar_pager::{add_days, weekday_index, ymd};
    match choice {
        "none" => None,
        "today" => Some(ymd(today)),
        "tomorrow" => Some(ymd(add_days(today, 1))),
        "friday" => {
            let ahead = (5 - weekday_index(today) as i64).rem_euclid(7);
            Some(ymd(add_days(today, if ahead == 0 { 7 } else { ahead })))
        }
        "nextWeek" => Some(ymd(add_days(today, 7))),
        _ => None,
    }
}

/// The issue number from a route param ("134"); none when it isn't one.
pub fn issue_number_of(raw: &str) -> Option<i64> {
    if raw.is_empty() || raw.len() > 9 || !raw.chars().all(|ch| ch.is_ascii_digit()) {
        return None;
    }
    raw.parse::<i64>().ok().filter(|number| *number >= 1)
}

/// The state the card reads.
pub fn view() -> Value {
    let columns = vec![
        Column { id: "c1".to_owned(), name: None, stage: "in_progress".to_owned() },
        Column { id: "c2".to_owned(), name: Some("QA".to_owned()), stage: "in_review".to_owned() },
        Column { id: "c3".to_owned(), name: None, stage: "in_review".to_owned() },
    ];
    let issue = |id: &str, number: i64, status: &str, rank: i64| Issue {
        id: id.to_owned(),
        number,
        status: status.to_owned(),
        board_rank: rank,
        ..Issue::default()
    };
    let list = vec![
        Issue {
            assignees: vec![("person".to_owned(), "me".to_owned())],
            criteria: vec![true, false, true],
            pull_requests: vec!["#212".to_owned()],
            work: Some(Work { state: "running".to_owned(), steps: vec!["npm test".to_owned()] }),
            updated_at: Some("2026-12-11T09:00:00Z".to_owned()),
            ..issue("a", 134, "in_progress", 1)
        },
        Issue {
            work: Some(Work { state: "waiting_input".to_owned(), steps: vec![] }),
            due_date: Some("2026-12-01".to_owned()),
            ..issue("b", 130, "in_progress", 2)
        },
        Issue { column_id: Some("c2".to_owned()), ..issue("c", 120, "in_review", 0) },
        issue("d", 100, "todo", 0),
        Issue { updated_at: Some("2026-12-11T08:00:00Z".to_owned()), ..issue("e", 90, "done", 0) },
    ];
    let open = issue_sections(&list, "open", Some("me"), &columns);
    let tasks = task_list_sections(&list, Some("me"), "2026-12-11");
    let today = crate::bdots_calendar_pager::Day { y: 2026, m: 12, d: 11 };
    json!({
        "headline": format!("{} open · {} done", open.len(), issue_sections(&list, "done", None, &[]).len()),
        "tone": if waits_on_you(&list[1]) { "accent" } else { "secondary" },
        "icon": "checklist",
        "states": list.iter().map(|issue| json!({
            "id": issue.id, "state": issue_state(issue), "row": list_state(issue),
        })).collect::<Vec<_>>(),
        "title": task_title_text("**Ship** the `fix`"),
        "filters": ISSUE_FILTERS,
        "passes": {
            "open": passes_filter(&list[0], "open", Some("me")),
            "mine": passes_filter(&list[0], "mine", Some("me")),
            "agents": passes_filter(&list[0], "agents", None),
            "done": passes_filter(&list[4], "done", None),
        },
        "sections": open.iter().map(|section| json!({
            "stage": section.stage,
            "count": section.count,
            "showColumns": section.show_columns,
            "groups": section.groups.iter().map(|(column, items)| json!({
                "column": column.as_ref().map(|column| column.name.clone().unwrap_or_else(|| column.id.clone())),
                "items": items.iter().map(|issue| issue.number).collect::<Vec<_>>(),
            })).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
        "tasks": tasks.iter().map(|(key, items)| json!({ "key": key, "items": items.len() })).collect::<Vec<_>>(),
        "order": board_order(&list).iter().map(|issue| issue.id.clone()).collect::<Vec<_>>(),
        "choices": column_choices(&columns).iter().map(|(stage, cols)| json!({ "stage": stage, "columns": cols.len() })).collect::<Vec<_>>(),
        "criteria": criteria_progress(&list[0]),
        "pr": latest_pr(&list[0]),
        "step": current_step(list[0].work.as_ref()),
        "minutes": minutes_since(0, 6 * 60_000),
        "late": is_late(list[1].due_date.as_deref(), &list[1].status, "2026-12-11"),
        "due": {
            "today": due_date_of("today", today),
            "tomorrow": due_date_of("tomorrow", today),
            "friday": due_date_of("friday", today),
            "nextWeek": due_date_of("nextWeek", today),
        },
        "number": issue_number_of("134"),
        "badNumber": issue_number_of("x1"),
        "stages": BOARD_STAGES,
        "dueChoices": DUE_CHOICES,
        "line": format!("{} sections · {} tasks", open.len(), tasks.len()),
        "summary": [
            { "key": "sections", "value": open.len().to_string() },
            { "key": "open", "value": open.iter().map(|section| section.count).sum::<usize>().to_string() },
            { "key": "tasks", "value": tasks.len().to_string() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn issue(id: &str, number: i64, status: &str, rank: i64) -> Issue {
        Issue { id: id.to_owned(), number, status: status.to_owned(), board_rank: rank, ..Issue::default() }
    }

    fn column(id: &str, stage: &str, name: Option<&str>) -> Column {
        Column { id: id.to_owned(), name: name.map(str::to_owned), stage: stage.to_owned() }
    }

    #[test]
    fn constants() {
        assert_eq!(BOARD_STAGES, ["todo", "in_progress", "in_review", "done"]);
        assert_eq!(ISSUE_FILTERS.len(), 4);
        assert_eq!(DUE_CHOICES.len(), 5);
    }

    #[test]
    fn a_title_without_marks() {
        assert_eq!(task_title_text("**Ship** the `fix`"), "Ship the fix");
        assert_eq!(task_title_text("plain"), "plain");
    }

    #[test]
    fn the_states() {
        let mut task = issue("a", 1, "in_progress", 0);
        task.work = Some(Work { state: "running".to_owned(), steps: vec![] });
        assert_eq!(issue_state(&task), "running");
        task.work = Some(Work { state: "waiting_approval".to_owned(), steps: vec![] });
        assert_eq!(issue_state(&task), "waiting");
        assert!(waits_on_you(&task));
        task.work = Some(Work { state: "stalled".to_owned(), steps: vec![] });
        assert_eq!(issue_state(&task), "stalled");
        // no run: its status says it
        assert_eq!(issue_state(&issue("b", 2, "in_progress", 0)), "progress");
        assert_eq!(issue_state(&issue("c", 3, "in_review", 0)), "review");
        assert_eq!(issue_state(&issue("d", 4, "todo", 0)), "todo");
        assert_eq!(issue_state(&issue("e", 5, "done", 0)), "done");
        assert_eq!(issue_state(&issue("f", 6, "canceled", 0)), "canceled");
        // the list's row says only what happens inside its stage
        assert_eq!(list_state(&issue("g", 7, "in_progress", 0)), None);
        assert_eq!(list_state(&issue("h", 8, "in_progress", 0)).is_none(), true);
        let mut review = issue("i", 9, "in_review", 0);
        review.pull_requests = vec!["#1".to_owned()];
        assert_eq!(list_state(&review), Some("review"));
        assert_eq!(list_state(&issue("j", 10, "in_review", 0)), None);
    }

    #[test]
    fn the_filters() {
        let mut mine = issue("a", 1, "todo", 0);
        mine.assignees = vec![("person".to_owned(), "me".to_owned())];
        assert!(passes_filter(&mine, "open", None));
        assert!(passes_filter(&mine, "mine", Some("me")));
        assert!(!passes_filter(&mine, "mine", Some("other")));
        let mut waiting = issue("b", 2, "todo", 0);
        waiting.work = Some(Work { state: "waiting_input".to_owned(), steps: vec![] });
        assert!(passes_filter(&waiting, "mine", None));
        let mut agent = issue("c", 3, "todo", 0);
        agent.assignees = vec![("agent".to_owned(), "atlas".to_owned())];
        assert!(passes_filter(&agent, "agents", None));
        assert!(!passes_filter(&agent, "agents", Some("me")));
        assert!(!passes_filter(&mine, "done", None));
        assert!(passes_filter(&issue("d", 4, "done", 0), "done", None));
        assert!(!passes_filter(&issue("e", 5, "done", 0), "open", None));
        assert!(is_open("todo") && !is_open("done") && !is_open("canceled"));
        assert!(is_assignee(&mine, "person", "me"));
        assert!(!is_assignee(&mine, "agent", "me"));
    }

    #[test]
    fn the_columns() {
        let columns =
            vec![column("c1", "in_review", None), column("c2", "in_review", Some("QA")), column("c3", "todo", None)];
        assert_eq!(stage_columns(&columns, "in_review").len(), 2);
        assert!(stage_customized(&stage_columns(&columns, "in_review")));
        assert!(!stage_customized(&stage_columns(&columns, "todo")));
        // its own column, else the stage's first
        let mut own = issue("a", 1, "in_review", 0);
        own.column_id = Some("c2".to_owned());
        assert_eq!(column_of_issue(&own, &columns).map(|column| column.id), Some("c2".to_owned()));
        assert_eq!(
            column_of_issue(&issue("b", 2, "in_review", 0), &columns).map(|column| column.id),
            Some("c1".to_owned())
        );
        // a column of another stage isn't its own
        let mut wrong = issue("c", 3, "todo", 0);
        wrong.column_id = Some("c2".to_owned());
        assert_eq!(column_of_issue(&wrong, &columns).map(|column| column.id), Some("c3".to_owned()));
        assert_eq!(column_of_issue(&issue("d", 4, "done", 0), &columns), None);
        // the picker
        let choices = column_choices(&columns);
        assert_eq!(choices.len(), 2);
        assert_eq!(choices[0].0, "todo");
        assert_eq!(choices[1].1.len(), 2);
        // the board's order: rank, then the newest
        let order = board_order(&[issue("a", 1, "todo", 2), issue("b", 9, "todo", 1), issue("c", 5, "todo", 1)]);
        assert_eq!(order.iter().map(|issue| issue.id.as_str()).collect::<Vec<_>>(), ["b", "c", "a"]);
    }

    #[test]
    fn the_sections() {
        let columns = vec![column("c1", "todo", None), column("c2", "todo", Some("Bugs"))];
        let list = vec![issue("a", 1, "todo", 0), issue("b", 2, "todo", 0), issue("c", 3, "done", 0)];
        let sections = issue_sections(&list, "open", None, &columns);
        assert_eq!(sections.len(), 1);
        assert_eq!(sections[0].stage, "todo");
        assert_eq!(sections[0].count, 2);
        // both loose in the stage's first column, and its names show
        assert!(sections[0].show_columns);
        assert_eq!(sections[0].groups.len(), 1);
        // closed ones under the done filter
        let done = issue_sections(&list, "done", None, &[]);
        assert_eq!(done.len(), 1);
        assert_eq!(done[0].stage, "done");
    }

    #[test]
    fn the_task_list() {
        let mut mine = issue("a", 1, "in_progress", 0);
        mine.assignees = vec![("person".to_owned(), "me".to_owned())];
        let list = vec![
            mine,
            issue("b", 2, "in_progress", 0),
            issue("c", 3, "todo", 0),
            Issue { updated_at: Some("2026-12-11T10:00:00Z".to_owned()), ..issue("d", 4, "done", 0) },
            Issue { updated_at: Some("2026-12-10T10:00:00Z".to_owned()), ..issue("e", 5, "done", 0) },
        ];
        let sections = task_list_sections(&list, Some("me"), "2026-12-11");
        let keys: Vec<&str> = sections.iter().map(|(key, _)| *key).collect();
        assert_eq!(keys, ["mine", "in_progress", "todo", "doneToday"]);
        // each task once: mine isn't repeated under its stage
        assert_eq!(sections[0].1.len(), 1);
        assert_eq!(sections[1].1.len(), 1);
        // only what was finished today
        assert_eq!(sections[3].1.len(), 1);
    }

    #[test]
    fn the_details() {
        let mut task = issue("a", 1, "in_progress", 0);
        assert_eq!(criteria_progress(&task), None);
        task.criteria = vec![true, false, true, true];
        assert_eq!(criteria_progress(&task), Some((3, 4)));
        task.pull_requests = vec!["#1".to_owned(), "#212".to_owned()];
        assert_eq!(latest_pr(&task).as_deref(), Some("#212"));
        task.work = Some(Work { state: "running".to_owned(), steps: vec!["npm test".to_owned()] });
        assert_eq!(current_step(task.work.as_ref()).as_deref(), Some("npm test"));
        task.work = Some(Work { state: "stalled".to_owned(), steps: vec!["x".to_owned()] });
        assert_eq!(current_step(task.work.as_ref()), None);
        assert_eq!(current_step(None), None);
        assert_eq!(minutes_since(0, 6 * 60_000), 6);
        assert_eq!(minutes_since(1_000, 500), 0);
    }

    #[test]
    fn the_due_date() {
        assert!(is_late(Some("2026-12-01"), "todo", "2026-12-11"));
        assert!(!is_late(Some("2026-12-11"), "todo", "2026-12-11"));
        assert!(!is_late(Some("2026-12-01"), "done", "2026-12-11"));
        assert!(!is_late(None, "todo", "2026-12-11"));
        let today = crate::bdots_calendar_pager::Day { y: 2026, m: 12, d: 11 };
        assert_eq!(due_date_of("none", today), None);
        assert_eq!(due_date_of("today", today).as_deref(), Some("2026-12-11"));
        assert_eq!(due_date_of("tomorrow", today).as_deref(), Some("2026-12-12"));
        // Friday from Friday: a week on
        assert_eq!(due_date_of("friday", today).as_deref(), Some("2026-12-18"));
        // from Monday: that week's Friday
        let monday = crate::bdots_calendar_pager::Day { y: 2026, m: 12, d: 7 };
        assert_eq!(due_date_of("friday", monday).as_deref(), Some("2026-12-11"));
        assert_eq!(due_date_of("nextWeek", today).as_deref(), Some("2026-12-18"));
        assert_eq!(due_date_of("weird", today), None);
        // the route's number
        assert_eq!(issue_number_of("134"), Some(134));
        assert_eq!(issue_number_of("0"), None);
        assert_eq!(issue_number_of("x1"), None);
        assert_eq!(issue_number_of("1234567890"), None);
        assert_eq!(issue_number_of(""), None);
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["title"], "Ship the fix");
        assert_eq!(state["states"][0]["state"], "running");
        assert_eq!(state["passes"]["mine"], true);
        assert_eq!(state["sections"].as_array().unwrap().len(), 3);
        assert_eq!(state["tasks"].as_array().unwrap().len(), 4);
        assert_eq!(state["criteria"], json!([2, 3]));
        assert_eq!(state["pr"], "#212");
        assert_eq!(state["step"], "npm test");
        assert_eq!(state["minutes"], 6);
        assert_eq!(state["late"], true);
        assert_eq!(state["due"]["friday"], "2026-12-18");
        assert_eq!(state["number"], 134);
        assert_eq!(state["summary"][0]["key"], "sections");
    }
}
