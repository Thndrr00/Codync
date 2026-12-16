#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `apps/mobile/src/features/coding/logic.ts` (Apache 2.0): code sessions on
//! the phone — where the list, a new session and its screens live, a session's branch, its state and its stats, a
//! diff's link, and the worktree's folders.
//!
//! A session's branch drops the `agentes/<handle>/` its agent's branches start with. A project only on the agent's
//! computer is a plain name; one with an owner and a name is remote. A folder lists its folders (how many files each
//! holds) then its files, by name. Only `botInsights` uses this.
//!
//! `bdots_app_links` owns `encode_component`; `bdots_links` builds other links.

use serde_json::{Value, json};

/// The phone's Code list.
pub const CODING_HREF: &str = "/coding";

/// A new session.
pub const CODING_NEW_HREF: &str = "/coding/new";

/// Where a session works.
pub const CODING_WHERE_HREF: &str = "/coding/where";

/// The letter `git status` gives each kind of change.
pub const CHANGE_LETTERS: &[(&str, &str)] =
    &[("modified", "M"), ("added", "A"), ("deleted", "D"), ("renamed", "R"), ("untracked", "U")];

/// What a diff shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DiffOpen {
    /// The whole branch since its base.
    Base,
    /// One change not committed.
    Uncommitted(String),
    /// One commit.
    Commit(String),
}

/// A code session, as the list reads it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Session {
    pub id: String,
    /// A project name, or `owner/repo`.
    pub repo: String,
    pub local: bool,
    pub last_at: i64,
    /// `idle`, `working`, `waiting`…
    pub work: String,
    pub pr: Option<u32>,
    pub stat_at: bool,
    pub added: u64,
    pub removed: u64,
}

/// A path as a row shows it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Split {
    pub name: String,
    pub dir: String,
}

/// One folder's entries.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Folders {
    /// `(name, path, files in it)`, by name.
    pub folders: Vec<(String, String, usize)>,
    pub files: Vec<String>,
}

/// A session's conversation: its thread in its channel.
pub fn chat_href(channel_id: &str, thread_id: Option<&str>) -> String {
    match thread_id.filter(|thread| *thread != channel_id) {
        Some(thread) => format!("/chat/{channel_id}?thread={thread}"),
        None => format!("/chat/{channel_id}"),
    }
}

/// Whether a project lives only on the agent's computer: a name with no owner.
pub fn is_local_place(repo: &str) -> bool {
    !repo.contains('/') && !repo.contains(':')
}

/// A project only on the agent's computer: a name with no owner.
pub fn is_local_repo(repo: &str) -> bool {
    !repo.is_empty() && is_local_place(repo)
}

/// A session's branch without the `agentes/<handle>/` its agent's branches start with.
pub fn short_branch(branch: &str) -> String {
    match branch.strip_prefix("agentes/") {
        Some(rest) => rest.split_once('/').map_or(branch.to_owned(), |(_, tail)| tail.to_owned()),
        None => branch.to_owned(),
    }
}

/// A session's Git and Files.
pub fn session_code_href(session_id: &str) -> String {
    format!("/coding/{session_id}")
}

/// A session's people.
pub fn session_people_href(session_id: &str) -> String {
    format!("/coding/{session_id}/people")
}

/// A session's terminal: a shell in its worktree.
pub fn session_terminal_href(session_id: &str) -> String {
    format!("/coding/{session_id}/terminal")
}

/// A session's folder.
pub fn session_folder_href(session_id: &str, dir: &str) -> String {
    format!("/coding/{session_id}/files?dir={}", crate::bdots_app_links::encode_component(dir))
}

/// A session's file.
pub fn session_file_href(session_id: &str, path: &str) -> String {
    format!("/coding/{session_id}/file?path={}", crate::bdots_app_links::encode_component(path))
}

/// A diff's link: the branch since its base, a change not committed, or a commit.
pub fn session_diff_href(session_id: &str, diff: &DiffOpen) -> String {
    match diff {
        DiffOpen::Base => format!("/coding/{session_id}/diff?scope=base"),
        DiffOpen::Uncommitted(path) => format!(
            "/coding/{session_id}/diff?scope=uncommitted&path={}",
            crate::bdots_app_links::encode_component(path)
        ),
        DiffOpen::Commit(sha) => format!("/coding/{session_id}/diff?scope=commit&sha={sha}"),
    }
}

/// The sessions by project: the newest project first, each newest first.
pub fn sessions_by_repo(list: &[Session]) -> Vec<(String, bool, Vec<Session>)> {
    let mut newest = list.to_vec();
    newest.sort_by(|left, right| right.last_at.cmp(&left.last_at));
    let mut groups: Vec<(String, bool, Vec<Session>)> = Vec::new();
    for session in newest {
        match groups.iter_mut().find(|(repo, _, _)| repo == &session.repo) {
            Some((_, _, sessions)) => sessions.push(session),
            None => {
                let local = session.local || is_local_repo(&session.repo);
                groups.push((session.repo.clone(), local, vec![session]));
            }
        }
    }
    groups
}

/// A session's state in words, its PR, and whether it waits on you.
pub fn session_state(session: &Session) -> (String, Option<u32>, bool) {
    if session.work == "idle" {
        if let Some(pr) = session.pr {
            return ("codeSessions.state.pr".to_owned(), Some(pr), false);
        }
    }
    (format!("codeSessions.state.{}", session.work), None, session.work == "waiting")
}

/// "+52 −10", nothing until the change was read once or when nothing changed.
pub fn stat_words(session: &Session) -> Option<String> {
    if !session.stat_at || session.added + session.removed == 0 {
        return None;
    }
    Some(format!("+{} −{}", session.added, session.removed))
}

/// The letter `git status` gives a kind of change.
pub fn change_letter(status: &str) -> &'static str {
    CHANGE_LETTERS.iter().find(|(kind, _)| *kind == status).map_or("M", |(_, letter)| *letter)
}

/// A path as a row shows it: the file's name, then its folder.
pub fn split_path(path: &str) -> Split {
    match path.rsplit_once('/') {
        Some((dir, name)) => Split { name: name.to_owned(), dir: dir.to_owned() },
        None => Split { name: path.to_owned(), dir: String::new() },
    }
}

/// One folder's entries from the worktree's paths: its folders, then its files, by name.
pub fn folder_entries(paths: &[String], dir: &str) -> Folders {
    let prefix = if dir.is_empty() { String::new() } else { format!("{dir}/") };
    let mut folders: Vec<(String, usize)> = Vec::new();
    let mut files: Vec<String> = Vec::new();
    for path in paths {
        let Some(rest) = path.strip_prefix(&prefix) else { continue };
        match rest.split_once('/') {
            None => files.push(path.clone()),
            Some((name, _)) => match folders.iter_mut().find(|(seen, _)| seen == name) {
                Some((_, count)) => *count += 1,
                None => folders.push((name.to_owned(), 1)),
            },
        }
    }
    folders.sort_by_key(|(name, _)| name.to_lowercase());
    files.sort_by_key(|file| file.to_lowercase());
    Folders {
        folders: folders.into_iter().map(|(name, count)| (name.clone(), format!("{prefix}{name}"), count)).collect(),
        files,
    }
}

/// The state the card reads.
pub fn view() -> Value {
    let sessions = vec![
        Session {
            id: "s1".to_owned(),
            repo: "owner/repo".to_owned(),
            last_at: 3_000,
            work: "waiting".to_owned(),
            stat_at: true,
            added: 52,
            removed: 10,
            ..Session::default()
        },
        Session {
            id: "s2".to_owned(),
            repo: "my-app".to_owned(),
            local: true,
            last_at: 5_000,
            work: "idle".to_owned(),
            pr: Some(212),
            ..Session::default()
        },
        Session {
            id: "s3".to_owned(),
            repo: "owner/repo".to_owned(),
            last_at: 1_000,
            work: "working".to_owned(),
            ..Session::default()
        },
    ];
    let groups = sessions_by_repo(&sessions);
    let paths = vec!["src/a.ts".to_owned(), "src/b.ts".to_owned(), "src/ui/c.ts".to_owned(), "README.md".to_owned()];
    let top = folder_entries(&paths, "");
    let src = folder_entries(&paths, "src");
    json!({
        "headline": format!("{} sessions · {} repos", sessions.len(), groups.len()),
        "tone": "accent",
        "icon": "chevron.left.forwardslash.chevron.right",
        "groups": groups.iter().map(|(repo, local, sessions)| json!({
            "repo": repo, "local": local, "sessions": sessions.len(), "newest": sessions[0].id,
        })).collect::<Vec<_>>(),
        "state": {
            "waiting": session_state(&sessions[0]).0,
            "pr": session_state(&sessions[1]).1,
            "waits": session_state(&sessions[0]).2,
        },
        "stats": { "words": stat_words(&sessions[0]), "none": stat_words(&sessions[1]) },
        "letters": ["modified", "added", "deleted", "renamed", "untracked"].map(change_letter),
        "split": { "named": split_path("src/a.ts"), "plain": split_path("README.md") },
        "folders": {
            "top": {
                "folders": top.folders.iter().map(|(name, path, count)| json!({ "name": name, "path": path, "count": count })).collect::<Vec<_>>(),
                "files": top.files,
            },
            "src": {
                "folders": src.folders.iter().map(|(name, path, count)| json!({ "name": name, "path": path, "count": count })).collect::<Vec<_>>(),
                "files": src.files,
            },
        },
        "branch": short_branch("agentes/atlas/fix-bug"),
        "local": { "yes": is_local_repo("my-app"), "no": is_local_repo("owner/repo"), "empty": is_local_repo("") },
        "hrefs": {
            "chat": chat_href("c1", Some("t1")),
            "code": session_code_href("s1"),
            "people": session_people_href("s1"),
            "terminal": session_terminal_href("s1"),
            "folder": session_folder_href("s1", "a b"),
            "file": session_file_href("s1", "src/a b.ts"),
            "base": session_diff_href("s1", &DiffOpen::Base),
            "uncommitted": session_diff_href("s1", &DiffOpen::Uncommitted("a b".to_owned())),
            "commit": session_diff_href("s1", &DiffOpen::Commit("abc".to_owned())),
        },
        "list": CODING_HREF,
        "new": CODING_NEW_HREF,
        "where": CODING_WHERE_HREF,
        "line": format!("{} repos · {}", groups.len(), short_branch("agentes/atlas/fix-bug")),
        "summary": [
            { "key": "sessions", "value": sessions.len().to_string() },
            { "key": "repos", "value": groups.len().to_string() },
            { "key": "files", "value": top.files.len().to_string() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session(id: &str, repo: &str, last_at: i64, work: &str) -> Session {
        Session { id: id.to_owned(), repo: repo.to_owned(), last_at, work: work.to_owned(), ..Session::default() }
    }

    #[test]
    fn constants() {
        assert_eq!(CODING_HREF, "/coding");
        assert_eq!((CODING_NEW_HREF, CODING_WHERE_HREF), ("/coding/new", "/coding/where"));
        assert_eq!(CHANGE_LETTERS.len(), 5);
    }

    #[test]
    fn a_sessions_branch() {
        assert_eq!(short_branch("agentes/atlas/fix-bug"), "fix-bug");
        assert_eq!(short_branch("main"), "main");
        // the agent's part gone, the rest of the path kept
        assert_eq!(short_branch("agentes/atlas/feat/x"), "feat/x");
        // something else that starts the same way is left alone
        assert_eq!(short_branch("agentes/atlas"), "agentes/atlas");
    }

    #[test]
    fn a_project_and_its_state() {
        assert!(is_local_place("my-app"));
        assert!(!is_local_place("owner/repo"));
        assert!(!is_local_place("C:\\repo"));
        assert!(is_local_repo("my-app"));
        assert!(!is_local_repo("owner/repo"));
        assert!(!is_local_repo(""));
        // idle with a PR says the PR; waiting reads amber
        let mut pr = session("a", "r", 0, "idle");
        pr.pr = Some(212);
        assert_eq!(session_state(&pr), ("codeSessions.state.pr".to_owned(), Some(212), false));
        assert_eq!(
            session_state(&session("b", "r", 0, "waiting")),
            ("codeSessions.state.waiting".to_owned(), None, true)
        );
        // the stats
        let mut stats = session("c", "r", 0, "idle");
        assert_eq!(stat_words(&stats), None);
        stats.stat_at = true;
        stats.added = 52;
        stats.removed = 10;
        assert_eq!(stat_words(&stats).as_deref(), Some("+52 −10"));
        // nothing changed: no words
        stats.added = 0;
        stats.removed = 0;
        assert_eq!(stat_words(&stats), None);
        // git's letters
        assert_eq!(change_letter("untracked"), "U");
        assert_eq!(change_letter("renamed"), "R");
        assert_eq!(change_letter("weird"), "M");
    }

    #[test]
    fn the_projects() {
        let groups = sessions_by_repo(&[
            session("a", "owner/repo", 1_000, "idle"),
            session("b", "my-app", 5_000, "idle"),
            session("c", "owner/repo", 3_000, "working"),
        ]);
        assert_eq!(groups.len(), 2);
        // the newest project first, its sessions newest first
        assert_eq!(groups[0].0, "my-app");
        assert!(groups[0].1);
        assert_eq!(groups[1].0, "owner/repo");
        assert_eq!(groups[1].2.iter().map(|s| s.id.as_str()).collect::<Vec<_>>(), ["c", "a"]);
        // a plain name is local even without the flag
        let groups = sessions_by_repo(&[session("a", "plain", 0, "idle")]);
        assert!(groups[0].1);
    }

    #[test]
    fn a_path_and_the_folders() {
        let split = split_path("src/a.ts");
        assert_eq!((split.name.as_str(), split.dir.as_str()), ("a.ts", "src"));
        let split = split_path("README.md");
        assert_eq!((split.name.as_str(), split.dir.as_str()), ("README.md", ""));
        let paths =
            vec!["src/a.ts".to_owned(), "src/b.ts".to_owned(), "src/ui/c.ts".to_owned(), "README.md".to_owned()];
        let top = folder_entries(&paths, "");
        assert_eq!(top.folders, [("src".to_owned(), "src".to_owned(), 3)]);
        assert_eq!(top.files, ["README.md"]);
        let src = folder_entries(&paths, "src");
        assert_eq!(src.folders, [("ui".to_owned(), "src/ui".to_owned(), 1)]);
        assert_eq!(src.files, ["src/a.ts", "src/b.ts"]);
        // another folder: nothing of it
        assert!(folder_entries(&paths, "docs").folders.is_empty());
        assert!(folder_entries(&paths, "docs").files.is_empty());
    }

    #[test]
    fn the_hrefs() {
        assert_eq!(chat_href("c1", Some("t1")), "/chat/c1?thread=t1");
        // a thread that is the channel says nothing
        assert_eq!(chat_href("c1", Some("c1")), "/chat/c1");
        assert_eq!(chat_href("c1", None), "/chat/c1");
        assert_eq!(session_code_href("s1"), "/coding/s1");
        assert_eq!(session_people_href("s1"), "/coding/s1/people");
        assert_eq!(session_terminal_href("s1"), "/coding/s1/terminal");
        assert_eq!(session_folder_href("s1", "a b"), "/coding/s1/files?dir=a%20b");
        assert_eq!(session_file_href("s1", "src/a b.ts"), "/coding/s1/file?path=src%2Fa%20b.ts");
        assert_eq!(session_diff_href("s1", &DiffOpen::Base), "/coding/s1/diff?scope=base");
        assert_eq!(
            session_diff_href("s1", &DiffOpen::Uncommitted("a b".to_owned())),
            "/coding/s1/diff?scope=uncommitted&path=a%20b"
        );
        assert_eq!(
            session_diff_href("s1", &DiffOpen::Commit("abc".to_owned())),
            "/coding/s1/diff?scope=commit&sha=abc"
        );
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["groups"][0]["repo"], "my-app");
        assert_eq!(state["state"]["waiting"], "codeSessions.state.waiting");
        assert_eq!(state["state"]["pr"], 212);
        assert_eq!(state["stats"]["words"], "+52 −10");
        assert_eq!(state["split"]["plain"]["dir"], "");
        assert_eq!(state["folders"]["top"]["files"][0], "README.md");
        assert_eq!(state["branch"], "fix-bug");
        assert_eq!(state["local"]["yes"], true);
        assert_eq!(state["hrefs"]["commit"], "/coding/s1/diff?scope=commit&sha=abc");
        assert_eq!(state["summary"][0]["key"], "sessions");
    }
}
