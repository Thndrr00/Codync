#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `features/connectors/review.ts` (Apache 2.0): the review step of connecting a
//! service on the phone — where a connect sheet opens, what the review shows for a connection, the person's choices
//! (each tool's level, the waiting ones they decided), "accept the suggestions", "review again", and a tool list by
//! subject with the search's hits.
//!
//! A sensitive tool may only ask or be off. A server connected by its address is in the servers' list; while the list
//! catches up it is loading. Only `botInsights` uses this.
//!
//! `bdots_tool_labels` names a tool, its subject and searches it; this decides its level.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};

/// A catalog service's steps.
pub const CATALOG_STEPS: &[&str] = &["about", "connect", "review", "who"];

/// A server's steps: its tools never hold its flow.
pub const ADDRESS_STEPS: &[&str] = &["connect", "who"];

/// Each step's name for the progress dashes ("about" is the phone's own).
pub const STEP_KEYS: &[(&str, &str)] = &[
    ("about", "mobile.connectors.review.stepAbout"),
    ("connect", "connectFlow.step.0"),
    ("review", "connectFlow.step.1"),
    ("who", "connectFlow.step.2"),
];

/// The levels a tool usually takes: read, write, ask, off.
pub const REVIEW_LEVELS: &[&str] = &["read", "write", "approval", "off"];

/// A sensitive tool (delete, send, pay…) may only ask or be off.
pub const SENSITIVE_LEVELS: &[&str] = &["approval", "off"];

/// Where a connect sheet is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    About,
    Connect,
    Done,
    Review,
    Who,
}

impl Step {
    pub fn as_str(self) -> &'static str {
        match self {
            Step::About => "about",
            Step::Connect => "connect",
            Step::Done => "done",
            Step::Review => "review",
            Step::Who => "who",
        }
    }

    fn of(name: &str) -> Option<Step> {
        match name {
            "about" => Some(Step::About),
            "connect" => Some(Step::Connect),
            "done" => Some(Step::Done),
            "review" => Some(Step::Review),
            "who" => Some(Step::Who),
            _ => None,
        }
    }
}

/// A tool as the review lists it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReviewTool {
    pub name: String,
    pub label: String,
    pub subject: String,
    /// The server's decision or our suggestion.
    pub level: String,
    pub suggested: String,
    pub sensitive: bool,
    /// Waits in "needs your decision".
    pub pending: bool,
    /// The levels this tool can take, when fewer than the usual.
    pub levels: Option<Vec<String>>,
}

/// The person's choices so far.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReviewState {
    pub levels: BTreeMap<String, String>,
    pub decided: BTreeSet<String>,
}

/// Tools by subject, only subjects the search matches.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubjectGroup {
    pub subject: String,
    pub label: String,
    pub tools: Vec<ReviewTool>,
    /// The tools the search matches, with whether the technical name matched.
    pub hits: Vec<(String, bool)>,
}

/// A link to a screen.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Href {
    pub pathname: String,
    pub params: BTreeMap<String, String>,
}

/// Where a sheet opens: a new service on what it does, a connection on who uses it; `start` asks for a step.
pub fn first_step(existing: bool, admin: bool, start: Option<&str>) -> Step {
    if !existing {
        return Step::About;
    }
    match start.and_then(Step::of) {
        Some(Step::Connect) if admin => Step::Connect,
        Some(step @ (Step::Done | Step::Review)) if admin => step,
        _ => Step::Who,
    }
}

/// Each step's name for the progress dashes.
pub fn step_name_key(step: Step) -> &'static str {
    STEP_KEYS.iter().find(|(name, _)| *name == step.as_str()).map_or("", |(_, key)| *key)
}

/// What the review shows for a connection: a server's own tools, our catalog, loading, or nothing yet.
pub fn review_target(has_server: bool, is_catalog: bool, servers_known: bool, fetching: bool) -> &'static str {
    if has_server {
        return "server";
    }
    if is_catalog {
        return "catalog";
    }
    if fetching || !servers_known { "loading" } else { "none" }
}

/// How many tools wait in "needs your decision".
pub fn pending_tools(tools: &[ReviewTool]) -> usize {
    tools.iter().filter(|tool| tool.pending).count()
}

/// Nothing chosen yet.
pub fn empty_review() -> ReviewState {
    ReviewState::default()
}

/// A tool's level: the person's choice, else the server's.
pub fn chosen_level(state: &ReviewState, tool: &ReviewTool) -> String {
    state.levels.get(&tool.name).cloned().unwrap_or_else(|| tool.level.clone())
}

/// Still waiting: the name couldn't decide it and the person hasn't yet.
pub fn is_waiting(state: &ReviewState, tool: &ReviewTool) -> bool {
    tool.pending && !state.decided.contains(&tool.name)
}

/// The levels a tool can take (sensitive ones only ask or are off).
pub fn level_choices(tool: &ReviewTool) -> Vec<String> {
    tool.levels.clone().unwrap_or_else(|| {
        let levels = if tool.sensitive { SENSITIVE_LEVELS } else { REVIEW_LEVELS };
        levels.iter().map(|level| (*level).to_owned()).collect()
    })
}

/// Picking a level; on a waiting tool it is also the decision.
pub fn choose(state: &ReviewState, tool: &ReviewTool, level: &str) -> ReviewState {
    let mut next = state.clone();
    next.levels.insert(tool.name.clone(), level.to_owned());
    if tool.pending {
        next.decided.insert(tool.name.clone());
    }
    next
}

/// "OK" on a waiting tool: keeps the level it shows.
pub fn confirm(state: &ReviewState, tool: &ReviewTool) -> ReviewState {
    choose(state, tool, &chosen_level(state, tool))
}

/// "Accept the suggestions": every waiting tool keeps its suggestion.
pub fn accept_all(state: &ReviewState, tools: &[ReviewTool]) -> ReviewState {
    let mut next = state.clone();
    for tool in tools.iter().filter(|tool| is_waiting(state, tool)) {
        next.decided.insert(tool.name.clone());
    }
    next
}

/// "Review the suggestions": the decided ones wait again (their levels stay).
pub fn review_again(state: &ReviewState) -> ReviewState {
    ReviewState { levels: state.levels.clone(), decided: BTreeSet::new() }
}

/// Tools by subject, only subjects the search matches, as the web lists them.
pub fn subjects_of(tools: &[ReviewTool], query: &str) -> Vec<SubjectGroup> {
    let mut groups: Vec<(String, Vec<ReviewTool>)> = Vec::new();
    for tool in tools {
        match groups.iter().position(|(subject, _)| subject == &tool.subject) {
            Some(index) => groups[index].1.push(tool.clone()),
            None => groups.push((tool.subject.clone(), vec![tool.clone()])),
        }
    }
    groups
        .into_iter()
        .map(|(subject, tools)| {
            let hits: Vec<(String, bool)> = tools
                .iter()
                .filter_map(|tool| {
                    let matched = crate::bdots_tool_labels::match_tool(&tool.label, &tool.name, query);
                    matched["ok"]
                        .as_bool()
                        .filter(|ok| *ok)
                        .map(|_| (tool.name.clone(), matched["tech"].as_bool().unwrap_or(false)))
                })
                .collect();
            SubjectGroup { label: crate::bdots_tool_labels::subject_label(&subject), subject, tools, hits }
        })
        .filter(|group| !group.hits.is_empty())
        .collect()
}

/// The waiting tools the search matches.
pub fn waiting_hits(state: &ReviewState, tools: &[ReviewTool], query: &str) -> Vec<(String, bool)> {
    tools
        .iter()
        .filter(|tool| is_waiting(state, tool))
        .filter_map(|tool| {
            let matched = crate::bdots_tool_labels::match_tool(&tool.label, &tool.name, query);
            matched["ok"]
                .as_bool()
                .filter(|ok| *ok)
                .map(|_| (tool.name.clone(), matched["tech"].as_bool().unwrap_or(false)))
        })
        .collect()
}

/// Back from a sign-in that finished on the link route: Conectores opens that connection's confirmation.
pub fn return_href(connection_id: &str) -> Href {
    Href {
        pathname: "/connectors".to_owned(),
        params: BTreeMap::from([("connected".to_owned(), connection_id.to_owned())]),
    }
}

/// A tool for the card.
fn tool_json(tool: &ReviewTool) -> Value {
    json!({
        "name": tool.name,
        "label": tool.label,
        "subject": tool.subject,
        "level": tool.level,
        "suggested": tool.suggested,
        "sensitive": tool.sensitive,
        "pending": tool.pending,
        "levels": tool.levels,
    })
}

/// The state the card reads.
pub fn view() -> Value {
    let tools = vec![
        ReviewTool {
            name: "get_file".to_owned(),
            label: "Read file".to_owned(),
            subject: "files".to_owned(),
            level: "read".to_owned(),
            suggested: "read".to_owned(),
            sensitive: false,
            pending: false,
            levels: None,
        },
        ReviewTool {
            name: "delete_file".to_owned(),
            label: "Delete file".to_owned(),
            subject: "files".to_owned(),
            level: "approval".to_owned(),
            suggested: "approval".to_owned(),
            sensitive: true,
            pending: true,
            levels: None,
        },
        ReviewTool {
            name: "send_mail".to_owned(),
            label: "Send mail".to_owned(),
            subject: "mail".to_owned(),
            level: "approval".to_owned(),
            suggested: "approval".to_owned(),
            sensitive: false,
            pending: true,
            levels: Some(vec!["read".to_owned(), "off".to_owned()]),
        },
    ];
    let empty = empty_review();
    let chosen = choose(&empty, &tools[0], "off");
    let confirmed = confirm(&empty, &tools[1]);
    let accepted = accept_all(&empty, &tools);
    let again = review_again(&accepted);
    let subjects = subjects_of(&tools, "file");
    let subjects_all = subjects_of(&tools, "");
    let waiting = waiting_hits(&empty, &tools, "");
    let technical = waiting_hits(&empty, &tools, "delete_file");
    let href = return_href("c1");
    json!({
        "headline": format!("{} steps · {} tools", CATALOG_STEPS.len(), tools.len()),
        "tone": "accent",
        "icon": "checklist",
        "steps": {
            "catalog": CATALOG_STEPS,
            "address": ADDRESS_STEPS,
            "keys": STEP_KEYS.iter().map(|(step, key)| json!({ "step": step, "key": key })).collect::<Vec<_>>(),
            "new": first_step(false, false, None).as_str(),
            "existing": first_step(true, false, None).as_str(),
            "connectAdmin": first_step(true, true, Some("connect")).as_str(),
            "connectViewer": first_step(true, false, Some("connect")).as_str(),
            "reviewAdmin": first_step(true, true, Some("review")).as_str(),
            "reviewViewer": first_step(true, false, Some("review")).as_str(),
            "key": step_name_key(Step::Review),
            "unknown": step_name_key(Step::Done),
        },
        "targets": {
            "server": review_target(true, false, true, false),
            "catalog": review_target(false, true, true, false),
            "loading": review_target(false, false, false, true),
            "none": review_target(false, false, true, false),
        },
        "levels": {
            "read": REVIEW_LEVELS,
            "sensitive": SENSITIVE_LEVELS,
            "usual": level_choices(&tools[0]),
            "sensitiveChoices": level_choices(&tools[1]),
            "fewer": level_choices(&tools[2]),
        },
        "tools": tools.iter().map(tool_json).collect::<Vec<_>>(),
        "pending": pending_tools(&tools),
        "state": {
            "empty": empty.levels.len(),
            "chosen": chosen_level(&chosen, &tools[0]),
            "waitingBefore": is_waiting(&empty, &tools[1]),
            "waitingAfter": is_waiting(&confirmed, &tools[1]),
            "confirmedLevel": confirmed.levels.get(&tools[1].name),
            "accepted": accepted.decided.iter().cloned().collect::<Vec<_>>(),
            "again": again.decided.len(),
            "levelsKept": again.levels.len(),
        },
        "subjects": subjects.iter().map(|group| json!({
            "subject": group.subject,
            "label": group.label,
            "tools": group.tools.iter().map(|tool| tool.name.clone()).collect::<Vec<_>>(),
            "hits": group.hits.iter().map(|(name, tech)| json!({ "name": name, "tech": tech })).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
        "subjectsAll": subjects_all.len(),
        "waiting": {
            "all": waiting.iter().map(|(name, tech)| json!({ "name": name, "tech": tech })).collect::<Vec<_>>(),
            "technical": technical.iter().map(|(name, tech)| json!({ "name": name, "tech": tech })).collect::<Vec<_>>(),
        },
        "href": { "pathname": href.pathname, "params": href.params },
        "line": format!("{} · {}", pending_tools(&tools), subjects.len()),
        "summary": [
            { "key": "steps", "value": CATALOG_STEPS.len().to_string() },
            { "key": "tools", "value": tools.len().to_string() },
            { "key": "pending", "value": pending_tools(&tools).to_string() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tool(
        name: &str,
        subject: &str,
        level: &str,
        sensitive: bool,
        pending: bool,
        levels: Option<&[&str]>,
    ) -> ReviewTool {
        ReviewTool {
            name: name.to_owned(),
            label: name.replace('_', " "),
            subject: subject.to_owned(),
            level: level.to_owned(),
            suggested: level.to_owned(),
            sensitive,
            pending,
            levels: levels.map(|levels| levels.iter().map(|level| (*level).to_owned()).collect()),
        }
    }

    fn tools() -> Vec<ReviewTool> {
        vec![
            tool("get_file", "files", "read", false, false, None),
            tool("delete_file", "files", "approval", true, true, None),
            tool("send_mail", "mail", "approval", false, true, Some(&["read", "off"])),
        ]
    }

    #[test]
    fn the_steps() {
        assert_eq!(CATALOG_STEPS.len(), 4);
        assert_eq!(ADDRESS_STEPS.len(), 2);
        assert_eq!(STEP_KEYS.len(), 4);
        // a new service opens on what it does
        assert_eq!(first_step(false, false, None), Step::About);
        // a connection opens on who uses it; an admin may ask for another step
        assert_eq!(first_step(true, false, None), Step::Who);
        assert_eq!(first_step(true, true, Some("connect")), Step::Connect);
        assert_eq!(first_step(true, false, Some("connect")), Step::Who);
        assert_eq!(first_step(true, true, Some("review")), Step::Review);
        assert_eq!(first_step(true, true, Some("done")), Step::Done);
        assert_eq!(first_step(true, false, Some("review")), Step::Who);
        assert_eq!(first_step(true, true, Some("nope")), Step::Who);
        assert_eq!(step_name_key(Step::Review), "connectFlow.step.1");
        assert_eq!(step_name_key(Step::Done), "");
        // what the review shows
        assert_eq!(review_target(true, false, true, false), "server");
        assert_eq!(review_target(false, true, true, false), "catalog");
        assert_eq!(review_target(false, false, false, true), "loading");
        assert_eq!(review_target(false, false, true, false), "none");
    }

    #[test]
    fn the_choices() {
        let tools = tools();
        assert_eq!(pending_tools(&tools), 2);
        let empty = empty_review();
        // each tool's level: the person's, else the server's
        assert_eq!(chosen_level(&empty, &tools[0]), "read");
        let chosen = choose(&empty, &tools[0], "off");
        assert_eq!(chosen_level(&chosen, &tools[0]), "off");
        // a waiting tool leaves the group when picked
        assert!(is_waiting(&empty, &tools[1]));
        let picked = choose(&empty, &tools[1], "off");
        assert!(!is_waiting(&picked, &tools[1]));
        // a non-waiting tool picked changes its level but decides nothing
        let other = choose(&empty, &tools[0], "off");
        assert!(other.decided.is_empty());
        // OK keeps the level it shows
        let confirmed = confirm(&empty, &tools[1]);
        assert_eq!(confirmed.levels.get("delete_file").map(String::as_str), Some("approval"));
        assert!(!is_waiting(&confirmed, &tools[1]));
        // the levels a tool can take
        assert_eq!(level_choices(&tools[0]), ["read", "write", "approval", "off"]);
        assert_eq!(level_choices(&tools[1]), ["approval", "off"]);
        assert_eq!(level_choices(&tools[2]), ["read", "off"]);
        // accept the suggestions, then review again
        let accepted = accept_all(&empty, &tools);
        assert_eq!(accepted.decided.len(), 2);
        assert!(accepted.levels.is_empty());
        let again = review_again(&accepted);
        assert!(again.decided.is_empty());
        assert_eq!(again.levels, accepted.levels);
    }

    #[test]
    fn the_subjects() {
        let tools = tools();
        // only subjects the search matches, by first appearance
        let files = subjects_of(&tools, "file");
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].subject, "files");
        assert_eq!(files[0].label, "Files");
        assert_eq!(files[0].tools.len(), 2);
        assert_eq!(files[0].hits, [("get_file".to_owned(), false), ("delete_file".to_owned(), false)]);
        // the technical name matches too
        let tech = subjects_of(&tools, "delete_file");
        assert_eq!(tech.len(), 1);
        assert_eq!(tech[0].hits, [("delete_file".to_owned(), true)]);
        // nothing asked shows every subject
        assert_eq!(subjects_of(&tools, "").len(), 2);
        assert!(subjects_of(&tools, "zzz").is_empty());
        // the waiting tools the search matches
        let waiting = waiting_hits(&empty_review(), &tools, "");
        assert_eq!(waiting.len(), 2);
        let named = waiting_hits(&empty_review(), &tools, "delete_file");
        assert_eq!(named, [("delete_file".to_owned(), true)]);
        // back from a sign-in
        let href = return_href("c1");
        assert_eq!(href.pathname, "/connectors");
        assert_eq!(href.params["connected"], "c1");
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["steps"]["new"], "about");
        assert_eq!(state["steps"]["connectAdmin"], "connect");
        assert_eq!(state["steps"]["reviewViewer"], "who");
        assert_eq!(state["steps"]["key"], "connectFlow.step.1");
        assert_eq!(state["targets"]["catalog"], "catalog");
        assert_eq!(state["levels"]["usual"].as_array().unwrap().len(), 4);
        assert_eq!(state["levels"]["sensitiveChoices"].as_array().unwrap().len(), 2);
        assert_eq!(state["pending"], 2);
        assert_eq!(state["state"]["chosen"], "off");
        assert_eq!(state["state"]["waitingBefore"], true);
        assert_eq!(state["state"]["waitingAfter"], false);
        assert_eq!(state["state"]["again"], 0);
        assert_eq!(state["subjects"][0]["subject"], "files");
        assert_eq!(state["subjects"][0]["hits"][0]["name"], "get_file");
        assert_eq!(state["waiting"]["all"].as_array().unwrap().len(), 2);
        assert_eq!(state["href"]["pathname"], "/connectors");
        assert_eq!(state["summary"][0]["key"], "steps");
    }
}
