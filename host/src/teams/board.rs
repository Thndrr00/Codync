//! The team board's filters, its order and the views a person saves: the same rules run here, so
//! the four clients only render what the host arranged. A view is a name and the filter it keeps
//! (`teamBoardViews` / `saveTeamBoardView` / `deleteTeamBoardView`); the views belong to this
//! computer, so every client signed in to it sees the same ones.
//!
//! `teamTasks` and `teamOverview` arrange their cards with [`arrange`]: a `view` applies a saved
//! filter, and an explicit `query`, `owner`, `state` or `sort` overrides it, so a person can widen
//! a view for one look without changing it.

use super::tasks::{State, Task};
use crate::api::devices::Caller;
use crate::hub::Hub;
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

const KV: &str = "teams.boardViews";
const MAX_VIEWS: usize = 40;
const MAX_NAME: usize = 60;
const MAX_QUERY: usize = 200;
/// The owner value that keeps cards nobody took.
const UNASSIGNED: &str = "unassigned";

/// What a board shows: words that must all appear, a state, and an owner.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Filter {
    /// Words in the title, detail or evidence; empty keeps every card.
    #[serde(default)]
    pub query: String,
    /// A bot id, or `unassigned`.
    #[serde(default)]
    pub owner: Option<String>,
    /// One state, or none for all of them.
    #[serde(default)]
    pub state: Option<String>,
}

impl Filter {
    /// Reads a filter from a `filter` object or, when there is none, the body's own keys, so a
    /// client can ask `{query, owner, state}` without wrapping them.
    fn of(b: &Value) -> Self {
        let source = b.get("filter").filter(|filter| filter.is_object()).unwrap_or(b);
        let owner = source["owner"].as_str().map(str::trim).filter(|owner| !owner.is_empty()).map(str::to_owned);
        let state = source["state"].as_str().map(str::trim).filter(|state| !state.is_empty()).map(str::to_owned);
        Self { query: source["query"].as_str().unwrap_or_default().trim().to_owned(), owner, state }
    }

    fn keeps(&self, task: &Task, state: Option<State>) -> bool {
        if !self.query.is_empty() {
            let needle = self.query.to_lowercase();
            let in_evidence = task.evidence.iter().any(|item| item.text.to_lowercase().contains(&needle));
            if !(task.title.to_lowercase().contains(&needle)
                || task.detail.to_lowercase().contains(&needle)
                || in_evidence)
            {
                return false;
            }
        }
        if let Some(owner) = &self.owner {
            let matches = if owner == UNASSIGNED {
                task.bot_id.is_none()
            } else {
                task.bot_id.as_deref() == Some(owner.as_str())
            };
            if !matches {
                return false;
            }
        }
        state.is_none_or(|state| state == task.state)
    }
}

/// A board's order; `Updated` with `newest` is the default the board always had.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Sort {
    /// The last card touched first (the board's own order).
    #[default]
    Updated,
    Created,
    /// To do, doing, blocked then done.
    State,
    Title,
}

impl Sort {
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim() {
            "updated" | "touched" => Some(Self::Updated),
            "created" | "newest" => Some(Self::Created),
            "state" => Some(Self::State),
            "title" | "name" => Some(Self::Title),
            _ => None,
        }
    }

    /// The direction each order reads naturally: the newest touch and creation first, a state from
    /// to do to done, a title from A to Z. `descending` reverses it.
    fn default_descending(self) -> bool {
        matches!(self, Self::Updated | Self::Created)
    }

    fn label(self) -> &'static str {
        match self {
            Self::Updated => "updated",
            Self::Created => "created",
            Self::State => "state",
            Self::Title => "title",
        }
    }
}

/// A named filter and order a person keeps on this computer.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct View {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub filter: Filter,
    #[serde(default)]
    pub sort: Sort,
    /// `None` keeps the order's natural direction; `true` reverses it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub descending: Option<bool>,
    pub created_at: i64,
    pub updated_at: i64,
}

/// The saved views; an unreadable value is an error, never an empty list a write would replace.
fn views(hub: &Hub) -> Result<Vec<View>> {
    super::read(&hub.store, KV)
}

fn save_views(hub: &Hub, views: &[View]) -> Result<()> {
    super::write(&hub.store, KV, &views)
}

fn checked_name(value: Option<&str>) -> Result<String> {
    let name = value.unwrap_or_default().trim();
    ensure!(!name.is_empty(), "a view needs a name");
    ensure!(name.chars().count() <= MAX_NAME, "a view's name is at most {MAX_NAME} characters");
    Ok(name.to_owned())
}

fn checked_filter(filter: &Filter) -> Result<()> {
    ensure!(filter.query.chars().count() <= MAX_QUERY, "a view's search is at most {MAX_QUERY} characters");
    if let Some(state) = &filter.state {
        State::parse(state)?;
    }
    Ok(())
}

fn named<'a>(views: &'a [View], b: &Value) -> Option<&'a View> {
    let id = b["view"].as_str().filter(|id| !id.is_empty())?;
    views.iter().find(|view| view.id == id)
}

/// Which filter and order a body asks for: its saved view, with any explicit field laid over it.
/// Returns the filter, the order and the direction it reads in.
fn wanted(views: &[View], b: &Value) -> (Filter, Sort, bool) {
    let view = named(views, b);
    let mut filter = view.map(|view| view.filter.clone()).unwrap_or_default();
    let explicit = Filter::of(b);
    let filter_given = b.get("filter").is_some();
    if b["query"].as_str().is_some() || (filter_given && b["filter"].get("query").is_some()) {
        filter.query = explicit.query;
    }
    if b["owner"].as_str().is_some() || (filter_given && b["filter"].get("owner").is_some()) {
        filter.owner = explicit.owner;
    }
    if b["state"].as_str().is_some() || (filter_given && b["filter"].get("state").is_some()) {
        filter.state = explicit.state;
    }
    let sort = b["sort"].as_str().and_then(Sort::parse).or_else(|| view.map(|view| view.sort)).unwrap_or_default();
    let descending = b["descending"]
        .as_bool()
        .or_else(|| view.and_then(|view| view.descending))
        .unwrap_or_else(|| sort.default_descending());
    (filter, sort, descending)
}

fn rank(state: State) -> u8 {
    match state {
        State::Todo => 0,
        State::Doing => 1,
        State::Blocked => 2,
        State::Done => 3,
    }
}

/// Keeps the cards a body's view or filter wants, in the order it asks for.
pub(super) fn arrange(hub: &Hub, tasks: &mut Vec<Task>, b: &Value) -> Result<()> {
    let views = views(hub)?;
    let (filter, sort, descending) = wanted(&views, b);
    let state = filter.state.as_deref().map(State::parse).transpose()?;
    tasks.retain(|task| filter.keeps(task, state));
    match sort {
        // The board's own order: blocked first, then the most recently touched.
        Sort::Updated if descending => {
            tasks.sort_by_key(|task| (task.state != State::Blocked, task.state == State::Done, -task.updated_at));
        }
        Sort::Updated => tasks.sort_by_key(|task| task.updated_at),
        Sort::Created if descending => tasks.sort_by_key(|task| -task.created_at),
        Sort::Created => tasks.sort_by_key(|task| task.created_at),
        Sort::State => {
            tasks.sort_by_key(|task| (rank(task.state), if descending { -task.updated_at } else { task.updated_at }));
        }
        Sort::Title => {
            tasks.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase()));
            if descending {
                tasks.reverse();
            }
        }
    }
    Ok(())
}

/// The saved views, and the orders a client may send back with `sort`.
pub fn list(hub: &Hub, _caller: &Caller, _b: &Value) -> Result<Value> {
    let views = views(hub)?;
    let sorts: Vec<Value> = [Sort::Updated, Sort::Created, Sort::State, Sort::Title]
        .into_iter()
        .map(|sort| json!({"id": sort.label(), "descending": sort.default_descending()}))
        .collect();
    Ok(json!({"views": views, "sorts": sorts}))
}

/// Adds a view, or replaces the one whose `id` it names.
pub fn save(hub: &Hub, _caller: &Caller, b: &Value) -> Result<Value> {
    let name = checked_name(b["name"].as_str())?;
    let filter = b.get("filter").cloned().map(serde_json::from_value).transpose()?.unwrap_or_default();
    checked_filter(&filter)?;
    let sort = b["sort"].as_str().and_then(Sort::parse).unwrap_or_default();
    let descending = b["descending"].as_bool().unwrap_or_else(|| sort.default_descending());
    // A view keeps an explicit direction only when it goes against the order's natural one.
    let reversed = (descending != sort.default_descending()).then_some(descending);
    let now = crate::store::now_ms();
    let mut all = views(hub)?;
    let id = b["id"].as_str().filter(|id| !id.is_empty()).map(str::to_owned);
    let view = match id.as_deref().and_then(|id| all.iter().position(|view| view.id == id)) {
        Some(index) => {
            let mut view = all[index].clone();
            view.name = name;
            view.filter = filter;
            view.sort = sort;
            view.descending = reversed;
            view.updated_at = now;
            all[index] = view.clone();
            view
        }
        None => {
            ensure!(all.len() < MAX_VIEWS, "this computer already keeps {MAX_VIEWS} board views");
            let view = View {
                id: uuid::Uuid::new_v4().to_string(),
                name,
                filter,
                sort,
                descending: reversed,
                created_at: now,
                updated_at: now,
            };
            all.insert(0, view.clone());
            view
        }
    };
    save_views(hub, &all)?;
    Ok(json!({"view": view, "views": all}))
}

/// Forgets a view by id.
pub fn remove(hub: &Hub, _caller: &Caller, b: &Value) -> Result<Value> {
    let id = b["id"].as_str().filter(|id| !id.is_empty()).ok_or_else(|| anyhow::anyhow!("`id` is required"))?;
    let mut all = views(hub)?;
    let before = all.len();
    all.retain(|view| view.id != id);
    ensure!(all.len() != before, "no board view has that id");
    save_views(hub, &all)?;
    Ok(json!({"views": all}))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::teams::tasks::{Evidence, Link};
    use std::path::Path;

    fn hub() -> std::sync::Arc<Hub> {
        let dir = std::env::temp_dir().join(format!("codync-team-board-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let store = crate::store::Store::open(Path::new(":memory:")).unwrap();
        let identity = crate::remote::identity::Identity::load_or_create(&dir).unwrap();
        Hub::new(store, "h".into(), identity, "t".into(), 0)
    }

    fn task(id: &str, title: &str, bot: Option<&str>, state: State, at: i64) -> Task {
        Task {
            id: id.into(),
            title: title.into(),
            detail: String::new(),
            bot_id: bot.map(str::to_owned),
            state,
            blocker: None,
            conversation: None::<Link>,
            routine_id: None,
            created_by: "local".into(),
            created_at: at,
            updated_at: at,
            evidence: Vec::new(),
        }
    }

    fn board() -> Vec<Task> {
        vec![
            task("a", "Fix login", Some("builder"), State::Todo, 1),
            task("b", "Write docs", None, State::Blocked, 3),
            task("c", "Ship release", Some("reviewer"), State::Done, 2),
        ]
    }

    fn ids(tasks: &[Task]) -> Vec<&str> {
        tasks.iter().map(|task| task.id.as_str()).collect()
    }

    #[test]
    fn the_default_order_puts_blocked_first_and_the_newest_touch_next() {
        let hub = hub();
        let mut tasks = board();
        arrange(&hub, &mut tasks, &json!({})).unwrap();
        assert_eq!(ids(&tasks), ["b", "a", "c"]);
    }

    #[test]
    fn a_query_owner_and_state_narrow_the_board() {
        let hub = hub();
        let mut tasks = board();
        arrange(&hub, &mut tasks, &json!({"query": "docs"})).unwrap();
        assert_eq!(ids(&tasks), ["b"]);
        tasks = board();
        arrange(&hub, &mut tasks, &json!({"owner": "unassigned"})).unwrap();
        assert_eq!(ids(&tasks), ["b"]);
        tasks = board();
        arrange(&hub, &mut tasks, &json!({"owner": "reviewer"})).unwrap();
        assert_eq!(ids(&tasks), ["c"]);
        tasks = board();
        arrange(&hub, &mut tasks, &json!({"state": "todo"})).unwrap();
        assert_eq!(ids(&tasks), ["a"]);
    }

    #[test]
    fn the_order_can_be_chosen_and_reversed() {
        let hub = hub();
        let mut tasks = board();
        arrange(&hub, &mut tasks, &json!({"sort": "title"})).unwrap();
        assert_eq!(ids(&tasks), ["a", "c", "b"], "Fix, Ship, Write read A to Z");
        tasks = board();
        arrange(&hub, &mut tasks, &json!({"sort": "title", "descending": true})).unwrap();
        assert_eq!(ids(&tasks), ["b", "c", "a"]);
        tasks = board();
        arrange(&hub, &mut tasks, &json!({"sort": "state"})).unwrap();
        assert_eq!(ids(&tasks), ["a", "b", "c"], "to do, blocked, done");
        tasks = board();
        arrange(&hub, &mut tasks, &json!({"sort": "created"})).unwrap();
        assert_eq!(ids(&tasks), ["b", "c", "a"], "the newest card first");
        tasks = board();
        arrange(&hub, &mut tasks, &json!({"sort": "created", "descending": false})).unwrap();
        assert_eq!(ids(&tasks), ["a", "c", "b"]);
    }

    #[test]
    fn a_saved_view_keeps_its_filter_and_an_explicit_field_widens_it() {
        let hub = hub();
        let saved =
            save(&hub, &Caller::Local, &json!({"name": "Mine", "filter": {"owner": "builder"}, "sort": "title"}))
                .unwrap();
        let id = saved["view"]["id"].as_str().unwrap();
        let mut tasks = board();
        arrange(&hub, &mut tasks, &json!({"view": id})).unwrap();
        assert_eq!(ids(&tasks), ["a"]);
        tasks = board();
        arrange(&hub, &mut tasks, &json!({"view": id, "owner": "unassigned"})).unwrap();
        assert_eq!(ids(&tasks), ["b"], "the explicit owner overrides the view for one look");
        let views = list(&hub, &Caller::Local, &json!({})).unwrap();
        assert_eq!(views["views"].as_array().unwrap().len(), 1, "the saved view itself did not change");
    }

    #[test]
    fn saving_the_same_id_edits_and_deleting_forgets_it() {
        let hub = hub();
        let saved = save(&hub, &Caller::Local, &json!({"name": "Week", "filter": {"query": "docs"}})).unwrap();
        let id = saved["view"]["id"].as_str().unwrap().to_owned();
        let edited =
            save(&hub, &Caller::Local, &json!({"id": id, "name": "Docs", "filter": {"query": "login"}})).unwrap();
        assert_eq!(edited["views"].as_array().unwrap().len(), 1);
        assert_eq!(edited["view"]["name"], "Docs");
        let left = remove(&hub, &Caller::Local, &json!({"id": id})).unwrap();
        assert!(left["views"].as_array().unwrap().is_empty());
        assert!(remove(&hub, &Caller::Local, &json!({"id": id})).is_err(), "deleting twice is refused");
    }

    #[test]
    fn a_view_needs_a_name_and_a_known_state() {
        let hub = hub();
        assert!(save(&hub, &Caller::Local, &json!({"name": "  "})).is_err());
        assert!(save(&hub, &Caller::Local, &json!({"name": "X", "filter": {"state": "later"}})).is_err());
    }

    #[test]
    fn an_unreadable_view_list_is_an_error_not_an_empty_board() {
        let hub = hub();
        hub.store.kv_set(KV, "{ not views").unwrap();
        assert!(views(&hub).is_err());
        assert!(
            arrange(&hub, &mut board(), &json!({})).is_err(),
            "a filter that can't be read must not silently drop cards"
        );
    }

    #[test]
    fn evidence_words_find_a_card() {
        let hub = hub();
        let mut tasks = board();
        tasks[0].evidence.push(Evidence { at: 2, by: "builder".into(), text: "opened the PR".into() });
        arrange(&hub, &mut tasks, &json!({"query": "pr"})).unwrap();
        assert_eq!(ids(&tasks), ["a"]);
    }
}
