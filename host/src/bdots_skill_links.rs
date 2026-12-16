#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `lib/skills.ts` (Apache 2.0): skills brought from a link.
//!
//! Which picked skills stay picked (two of one name can't both be installed: picking one lets go of the other, and "All"
//! takes the first); how many a link's choices can install at once; and a repository's link on GitHub. A link none of the
//! workspace's GitHub reads: which of its connections is at hand (`none`, `refused` when GitHub no longer takes its token,
//! `ok` when it works and can't see the repository), whether the GitHub App is installed, and whether to offer connecting
//! it. The repositories a query reaches, by account. What "Update from the link" says; why a daily update refused for its
//! starter's rights can be turned on again; the update waiting for a person (not the one already dismissed) and the list's
//! word for it; the ways to read a waiting update on the skill's page (what the agents changed since its link last wrote
//! it, what its link changed since, and the skill now against its link's version); the agents' changes since that write;
//! and the skills a person may turn on for an agent (the team's and their own).
//!
//! Only `botInsights` uses this. `bdots_error_facts` holds the failed request a hidden repository comes from.

use serde_json::{Value, json};

/// The files a skill's page lists: a skill can hold thousands, and its agents read them, not the person.
pub const SKILL_FILES_SHOWN: i64 = 200;

/// What "Update from the link" says, by what it did.
pub const SKILL_UPDATE_TOAST: &[(&str, &str)] =
    &[("updated", "skills.refreshed"), ("unchanged", "skills.upToDate"), ("waiting", "skills.waitingToast")];

/// A skill a link holds, to pick from.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SkillChoice {
    pub path: String,
    pub name: String,
}

/// A link none of the workspace's GitHub reads.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HiddenRepo {
    pub repo: String,
    pub connection: String,
    pub app: bool,
}

/// A skill's text: what it is for and its SKILL.md.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SkillText {
    pub body: String,
    pub description: String,
}

/// One way to read a waiting update on the skill's page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SkillPendingView {
    pub id: &'static str,
    pub before: SkillText,
    pub after: SkillText,
}

/// An update from a skill's link, waiting for a person.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PendingUpdate {
    pub edited: bool,
    pub dismissed: bool,
}

/// What the link last wrote, and when.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SkillBase {
    pub text: SkillText,
    pub at: i64,
}

/// What a link's update carries, and the base it was made on.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Pending {
    pub body: String,
    pub description: String,
    pub base: Option<SkillBase>,
    pub at: i64,
}

/// An agent's change to a skill.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AgentChange {
    pub agent_id: String,
    pub at: i64,
    pub undone: bool,
}

/// A skill's page, as its update reads it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SkillDetail {
    pub body: String,
    pub description: String,
    pub pending: Option<Pending>,
    pub pending_update: Option<PendingUpdate>,
    pub changes: Vec<AgentChange>,
}

/// A repository a workspace's GitHub reaches.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Repo {
    pub full_name: String,
}

/// One account's repositories.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RepoAccount {
    pub login: String,
    pub repositories: Vec<Repo>,
}

/// The picked skills' paths after checking (`on`) or unchecking these.
pub fn pick_skills(picked: &[String], paths: &[String], on: bool, choices: &[SkillChoice]) -> Vec<String> {
    let mut next: Vec<String> = picked.to_vec();
    let name_of = |path: &str| choices.iter().find(|choice| choice.path == path).map(|choice| choice.name.as_str());
    for path in paths {
        if !on {
            next.retain(|known| known != path);
            continue;
        }
        let name = name_of(path);
        let twins: Vec<String> =
            next.iter().filter(|known| *known != path && name.is_some() && name_of(known) == name).cloned().collect();
        if !twins.is_empty() && paths.len() > 1 {
            continue;
        }
        next.retain(|known| !twins.contains(known));
        if !next.contains(path) {
            next.push(path.clone());
        }
    }
    next
}

/// How many skills a link's choices can install at once: one of each name.
pub fn pickable_count(choices: &[SkillChoice]) -> i64 {
    let mut names: Vec<&str> = choices.iter().map(|choice| choice.name.as_str()).collect();
    names.sort_unstable();
    names.dedup();
    names.len() as i64
}

/// A repository's link on GitHub, as the import reads it.
pub fn github_repo_link(full_name: &str) -> String {
    format!("https://github.com/{full_name}")
}

/// The owner of a GitHub link ("acme" in `https://github.com/acme/repo`).
fn owner_of(url: &str) -> String {
    let rest = url.trim().strip_prefix("https://github.com/").unwrap_or("");
    rest.split(['/', '?', '#']).next().unwrap_or("").to_owned()
}

/// The owner a link names, for the app's words ("read by the GitHub app in acme").
pub fn repo_owner(url: &str) -> String {
    owner_of(url)
}

/// A link none of the workspace's GitHub reads (`github.repo_missing`): its connection and whether the App is installed.
pub fn hidden_repo_of(failure: Option<&crate::bdots_error_facts::Failure>) -> Option<HiddenRepo> {
    let failure = failure.filter(|failure| failure.code == "github.repo_missing")?;
    let connection = failure.params.get("connection").and_then(Value::as_str).unwrap_or("");
    Some(HiddenRepo {
        repo: failure.params.get("repo").and_then(Value::as_str).unwrap_or("").to_owned(),
        connection: if connection == "refused" || connection == "ok" {
            connection.to_owned()
        } else {
            "none".to_owned()
        },
        app: failure.params.get("app").and_then(Value::as_bool) == Some(true),
    })
}

/// Whether to offer "Connect GitHub": whenever no connection works (none, or one GitHub refuses) and the person may.
pub fn hidden_repo_connect(hidden: &HiddenRepo, may_connect: bool) -> bool {
    may_connect && hidden.connection != "ok"
}

/// The repositories the workspace's GitHub reaches whose name has the query, by account (those left with none out).
pub fn search_repos(accounts: &[RepoAccount], query: &str) -> Vec<RepoAccount> {
    let query = query.trim().to_lowercase();
    accounts
        .iter()
        .map(|account| RepoAccount {
            login: account.login.clone(),
            repositories: account
                .repositories
                .iter()
                .filter(|repo| query.is_empty() || repo.full_name.to_lowercase().contains(&query))
                .cloned()
                .collect(),
        })
        .filter(|account| !account.repositories.is_empty())
        .collect()
}

/// A daily update refused for its starter's rights: "Turn on again" restores it with the presser's.
pub fn relights_skill_update(code: Option<&str>) -> bool {
    matches!(code, Some("skill.auto_update_owner_gone") | Some("auto_update_owner_gone") | Some("forbidden"))
}

/// The update from its link that waits for a person (not kept out), or none.
pub fn waiting_update(update: Option<&PendingUpdate>) -> Option<PendingUpdate> {
    update.filter(|update| !update.dismissed).cloned()
}

/// The list's word for a waiting update: the link and the agents both changed it, or files that run to review.
pub fn skill_waiting_chip(pending: &PendingUpdate) -> &'static str {
    if pending.edited { "skills.waitingChipEdited" } else { "skills.waitingChip" }
}

/// One way to read a waiting update: what the agents changed since its link last wrote it, what its link changed since,
/// and the skill now against its link's version. Without what its link last wrote, only the last.
pub fn skill_pending_views(skill: &SkillDetail) -> Vec<SkillPendingView> {
    let Some(pending) = &skill.pending else { return Vec::new() };
    let now = SkillText { body: skill.body.clone(), description: skill.description.clone() };
    let link = SkillText { body: pending.body.clone(), description: pending.description.clone() };
    if !skill.pending_update.as_ref().is_some_and(|update| update.edited) {
        return vec![SkillPendingView { id: "link", before: now, after: link }];
    }
    let Some(base) = &pending.base else {
        return vec![SkillPendingView { id: "compare", before: now, after: link }];
    };
    vec![
        SkillPendingView { id: "agents", before: base.text.clone(), after: now.clone() },
        SkillPendingView { id: "link", before: base.text.clone(), after: link.clone() },
        SkillPendingView { id: "compare", before: now, after: link },
    ]
}

/// The agents' changes since its link last wrote it: none when that isn't known.
pub fn changes_since_link(skill: &SkillDetail) -> Vec<AgentChange> {
    let Some(since) = skill.pending.as_ref().and_then(|pending| pending.base.as_ref()).map(|base| base.at) else {
        return Vec::new();
    };
    skill.changes.iter().filter(|change| !change.undone && change.at > since).cloned().collect()
}

/// The skills a person may turn on for an agent: the team's and their own personal ones.
pub fn skills_to_give(owner_ids: &[Option<String>], user_id: &str) -> Vec<usize> {
    owner_ids
        .iter()
        .enumerate()
        .filter(|(_, owner)| owner.as_deref().is_none_or(|owner| owner.is_empty() || owner == user_id))
        .map(|(index, _)| index)
        .collect()
}

fn text_json(text: &SkillText) -> Value {
    json!({ "body": text.body, "description": text.description })
}

/// The state the card reads.
pub fn view() -> Value {
    use crate::bdots_error_facts::Failure;
    let choices = vec![
        SkillChoice { path: "a/SKILL.md".to_owned(), name: "review".to_owned() },
        SkillChoice { path: "b/SKILL.md".to_owned(), name: "review".to_owned() },
        SkillChoice { path: "c/SKILL.md".to_owned(), name: "write".to_owned() },
    ];
    let picked = vec!["a/SKILL.md".to_owned()];
    let picked_one = pick_skills(&picked, &["b/SKILL.md".to_owned()], true, &choices);
    let picked_all = pick_skills(&picked, &["b/SKILL.md".to_owned(), "c/SKILL.md".to_owned()], true, &choices);
    let unpicked = pick_skills(&picked, &["a/SKILL.md".to_owned()], false, &choices);
    let hidden = Failure {
        code: "github.repo_missing".to_owned(),
        params: json!({ "repo": "acme/loja", "connection": "refused", "app": true }),
        ..Failure::default()
    };
    let accounts = vec![
        RepoAccount {
            login: "acme".to_owned(),
            repositories: vec![Repo { full_name: "acme/loja".to_owned() }, Repo { full_name: "acme/site".to_owned() }],
        },
        RepoAccount { login: "other".to_owned(), repositories: vec![Repo { full_name: "other/thing".to_owned() }] },
    ];
    let detail = SkillDetail {
        body: "now".to_owned(),
        description: "Now".to_owned(),
        pending: Some(Pending {
            body: "link".to_owned(),
            description: "Link".to_owned(),
            base: Some(SkillBase {
                text: SkillText { body: "base".to_owned(), description: "Base".to_owned() },
                at: 100,
            }),
            at: 200,
        }),
        pending_update: Some(PendingUpdate { edited: true, dismissed: false }),
        changes: vec![
            AgentChange { agent_id: "a1".to_owned(), at: 150, undone: false },
            AgentChange { agent_id: "a2".to_owned(), at: 50, undone: false },
            AgentChange { agent_id: "a3".to_owned(), at: 300, undone: true },
        ],
    };
    let views = skill_pending_views(&detail);
    let hidden_repo = hidden_repo_of(Some(&hidden));
    let waiting = waiting_update(detail.pending_update.as_ref());
    json!({
        "headline": format!("{} choices · {} views", choices.len(), views.len()),
        "tone": "accent",
        "icon": "sparkles",
        "filesShown": SKILL_FILES_SHOWN,
        "toasts": SKILL_UPDATE_TOAST,
        "picks": {
            "one": picked_one,
            "all": picked_all,
            "off": unpicked,
            "count": pickable_count(&choices),
        },
        "link": {
            "repo": github_repo_link("acme/loja"),
            "owner": repo_owner("https://github.com/acme/loja?tab=readme"),
            "none": repo_owner("https://gitlab.com/acme/loja"),
        },
        "hidden": hidden_repo.as_ref().map(|hidden| json!({
            "repo": hidden.repo,
            "connection": hidden.connection,
            "app": hidden.app,
            "connect": hidden_repo_connect(hidden, true),
            "askAccess": hidden_repo_connect(hidden, false),
        })),
        "missing": hidden_repo_of(None).map(|hidden| json!({ "repo": hidden.repo })),
        "repos": {
            "all": search_repos(&accounts, "").len(),
            "loja": search_repos(&accounts, " LOJA ").iter().map(|account| account.login.clone()).collect::<Vec<_>>(),
            "none": search_repos(&accounts, "zzz"),
        },
        "update": {
            "relights": relights_skill_update(Some("forbidden")),
            "other": relights_skill_update(Some("nope")),
            "waiting": waiting.as_ref().map(|update| skill_waiting_chip(update)),
            "kept": waiting_update(Some(&PendingUpdate { edited: false, dismissed: true })).map(|update| json!({ "edited": update.edited })),
        },
        "views": views.iter().map(|view| json!({
            "id": view.id,
            "before": text_json(&view.before),
            "after": text_json(&view.after),
        })).collect::<Vec<_>>(),
        "changes": changes_since_link(&detail).iter().map(|change| change.agent_id.clone()).collect::<Vec<_>>(),
        "give": skills_to_give(&[None, Some("u1".to_owned()), Some("u2".to_owned())], "u1"),
        "line": format!("{} · {}", SKILL_UPDATE_TOAST.len(), pickable_count(&choices)),
        "summary": [
            { "key": "choices", "value": choices.len().to_string() },
            { "key": "views", "value": views.len().to_string() },
            { "key": "changes", "value": changes_since_link(&detail).len().to_string() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bdots_error_facts::Failure;

    fn choice(path: &str, name: &str) -> SkillChoice {
        SkillChoice { path: path.to_owned(), name: name.to_owned() }
    }

    #[test]
    fn the_picks() {
        let choices = vec![choice("a", "review"), choice("b", "review"), choice("c", "write")];
        let picked = vec!["a".to_owned()];
        // two of one name can't both be installed: picking one lets go of the other
        assert_eq!(pick_skills(&picked, &["b".to_owned()], true, &choices), ["b"]);
        // "All" takes the first of a name
        assert_eq!(pick_skills(&picked, &["b".to_owned(), "c".to_owned()], true, &choices), ["a", "c"]);
        assert_eq!(pick_skills(&picked, &["a".to_owned()], false, &choices), Vec::<String>::new());
        assert_eq!(pick_skills(&[], &["x".to_owned()], true, &choices), ["x"]);
        // one of each name
        assert_eq!(pickable_count(&choices), 2);
        assert_eq!(pickable_count(&[]), 0);
        assert_eq!(github_repo_link("acme/loja"), "https://github.com/acme/loja");
        assert_eq!(repo_owner("https://github.com/acme/loja?tab=readme"), "acme");
        assert_eq!(repo_owner("https://gitlab.com/acme/loja"), "");
    }

    #[test]
    fn the_hidden_and_the_repos() {
        // a link none of the workspace's GitHub reads
        let error = Failure {
            code: "github.repo_missing".to_owned(),
            params: json!({ "repo": "acme/loja", "connection": "refused", "app": true }),
            ..Failure::default()
        };
        let hidden = hidden_repo_of(Some(&error)).unwrap_or_default();
        assert_eq!(hidden.repo, "acme/loja");
        assert_eq!(hidden.connection, "refused");
        assert!(hidden.app);
        // a connection that works but can't see the repository is given access on GitHub, never replaced
        assert!(hidden_repo_connect(&hidden, true));
        assert!(!hidden_repo_connect(&hidden, false));
        let unseen = HiddenRepo { connection: "ok".to_owned(), ..hidden.clone() };
        assert!(!hidden_repo_connect(&unseen, true));
        // an unknown connection reads as none, and another error is no hidden repository
        let odd = Failure {
            code: "github.repo_missing".to_owned(),
            params: json!({ "connection": "nope" }),
            ..Failure::default()
        };
        assert_eq!(hidden_repo_of(Some(&odd)).map(|hidden| hidden.connection), Some("none".to_owned()));
        assert_eq!(hidden_repo_of(Some(&Failure { code: "nope".to_owned(), ..Failure::default() })), None);
        assert_eq!(hidden_repo_of(None), None);
        // the repositories a query reaches, by account
        let accounts = vec![
            RepoAccount {
                login: "acme".to_owned(),
                repositories: vec![
                    Repo { full_name: "acme/loja".to_owned() },
                    Repo { full_name: "acme/site".to_owned() },
                ],
            },
            RepoAccount { login: "other".to_owned(), repositories: vec![Repo { full_name: "other/thing".to_owned() }] },
        ];
        assert_eq!(search_repos(&accounts, "").len(), 2);
        let found = search_repos(&accounts, " LOJA ");
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].repositories.len(), 1);
        assert!(search_repos(&accounts, "zzz").is_empty());
    }

    #[test]
    fn the_updates() {
        // turning a refused daily update on again
        assert!(relights_skill_update(Some("skill.auto_update_owner_gone")));
        assert!(relights_skill_update(Some("auto_update_owner_gone")));
        assert!(relights_skill_update(Some("forbidden")));
        assert!(!relights_skill_update(Some("nope")));
        assert!(!relights_skill_update(None));
        // the update waiting for a person, and the list's word for it
        let waiting = waiting_update(Some(&PendingUpdate { edited: true, dismissed: false })).unwrap_or_default();
        assert!(waiting.edited);
        assert_eq!(skill_waiting_chip(&waiting), "skills.waitingChipEdited");
        assert_eq!(skill_waiting_chip(&PendingUpdate::default()), "skills.waitingChip");
        assert_eq!(waiting_update(Some(&PendingUpdate { edited: false, dismissed: true })), None);
        assert_eq!(waiting_update(None), None);
        // the ways to read a waiting update
        let detail = SkillDetail {
            body: "now".to_owned(),
            description: "Now".to_owned(),
            pending: Some(Pending {
                body: "link".to_owned(),
                description: "Link".to_owned(),
                base: Some(SkillBase {
                    text: SkillText { body: "base".to_owned(), description: "Base".to_owned() },
                    at: 100,
                }),
                at: 200,
            }),
            pending_update: Some(PendingUpdate { edited: true, dismissed: false }),
            changes: vec![
                AgentChange { agent_id: "a1".to_owned(), at: 150, undone: false },
                AgentChange { agent_id: "a2".to_owned(), at: 50, undone: false },
                AgentChange { agent_id: "a3".to_owned(), at: 300, undone: true },
            ],
        };
        let views = skill_pending_views(&detail);
        assert_eq!(views.iter().map(|view| view.id).collect::<Vec<_>>(), ["agents", "link", "compare"]);
        assert_eq!(views[0].before.body, "base");
        assert_eq!(views[0].after.body, "now");
        assert_eq!(views[1].after.body, "link");
        // an update the agents didn't change has one: what it changes
        let quiet = SkillDetail { pending_update: Some(PendingUpdate::default()), ..detail.clone() };
        assert_eq!(skill_pending_views(&quiet).iter().map(|view| view.id).collect::<Vec<_>>(), ["link"]);
        // without the link's base, only the last
        let no_base =
            SkillDetail { pending: Some(Pending { body: "link".to_owned(), ..Pending::default() }), ..detail.clone() };
        assert_eq!(skill_pending_views(&no_base).iter().map(|view| view.id).collect::<Vec<_>>(), ["compare"]);
        assert!(skill_pending_views(&SkillDetail::default()).is_empty());
        // the agents' changes since its link last wrote it
        assert_eq!(
            changes_since_link(&detail).iter().map(|change| change.agent_id.as_str()).collect::<Vec<_>>(),
            ["a1"]
        );
        assert!(changes_since_link(&no_base).is_empty());
        // the skills a person may turn on for an agent
        let owners = [None, Some("u1".to_owned()), Some("u2".to_owned()), Some(String::new())];
        assert_eq!(skills_to_give(&owners, "u1"), [0, 1, 3]);
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["filesShown"], 200);
        assert_eq!(state["toasts"].as_array().unwrap().len(), 3);
        assert_eq!(state["picks"]["one"], json!(["b/SKILL.md"]));
        assert_eq!(state["picks"]["all"], json!(["a/SKILL.md", "c/SKILL.md"]));
        assert_eq!(state["picks"]["off"], json!([]));
        assert_eq!(state["picks"]["count"], 2);
        assert_eq!(state["link"]["repo"], "https://github.com/acme/loja");
        assert_eq!(state["link"]["owner"], "acme");
        assert_eq!(state["hidden"]["connection"], "refused");
        assert_eq!(state["hidden"]["connect"], true);
        assert_eq!(state["hidden"]["askAccess"], false);
        assert_eq!(state["missing"], null);
        assert_eq!(state["repos"]["all"], 2);
        assert_eq!(state["repos"]["loja"], json!(["acme"]));
        assert_eq!(state["repos"]["none"], json!([]));
        assert_eq!(state["update"]["relights"], true);
        assert_eq!(state["update"]["waiting"], "skills.waitingChipEdited");
        assert_eq!(state["update"]["kept"], null);
        assert_eq!(state["views"].as_array().unwrap().len(), 3);
        assert_eq!(state["views"][0]["id"], "agents");
        assert_eq!(state["changes"], json!(["a1"]));
        assert_eq!(state["give"], json!([0, 1]));
        assert_eq!(state["summary"][1]["key"], "views");
    }
}
