//! The bot workspace's git panel: status, diff, log, branches, commit, branch/checkout, push and a
//! pull request. Commands run without a shell, with a deadline and bounded output; every mutation is
//! prepared as an approval plan first (see `approvals`) and uses the existing shell capability gate.

use crate::computer::files;
use crate::hub::Hub;
use anyhow::{Context, Result, anyhow, bail, ensure};
use serde_json::{Value, json};
use std::path::Path;
use std::time::Duration;

const STATUS_LIMIT: usize = 1024 * 1024;
const DIFF_LIMIT: usize = 1024 * 1024;
const LOG_LIMIT: usize = 512 * 1024;
const COMMIT_LIMIT: usize = 5000;

/// `gitPanel {botId}`: whether this folder is a repository, its branch, status rows and linkage.
pub async fn panel(hub: &Hub, root: &Path) -> Result<Value> {
    let inside = git(root, &["rev-parse", "--is-inside-work-tree"], STATUS_LIMIT).await;
    let Ok(inside) = inside else {
        return Ok(not_a_repository(false, "Git isn't available on this computer, or this folder can't be read."));
    };
    if !inside["success"].as_bool().unwrap_or(false) {
        return Ok(not_a_repository(true, "This bot's folder isn't a git repository yet."));
    }
    let branch = git(root, &["rev-parse", "--abbrev-ref", "HEAD"], 4096).await?;
    let branch = clean(&branch["stdout"]);
    let status = git(root, &["status", "--porcelain=v1", "--branch"], STATUS_LIMIT).await?;
    let rows = parse_status(&clean(&status["stdout"]));
    let branches = git(root, &["branch", "--format=%(refname:short)%x1f%(HEAD)"], STATUS_LIMIT).await?;
    let branches: Vec<Value> = clean(&branches["stdout"])
        .lines()
        .filter(|line| !line.trim().is_empty())
        .filter_map(|line| {
            let (name, head) = line.split_once('\u{1f}')?;
            Some(json!({"name": name, "current": head.trim() == "*"}))
        })
        .take(200)
        .collect();
    let last = git(root, &["log", "-1", "--format=%h%x1f%at%x1f%s"], 64 * 1024).await.ok();
    let last = last.as_ref().map(|value| {
        let text = clean(&value["stdout"]);
        let mut parts = text.split('\u{1f}');
        json!({"short": parts.next().unwrap_or_default(), "at": parts.next().and_then(|at| at.trim().parse::<i64>().ok()),
            "subject": parts.next().unwrap_or_default()})
    });
    let remote = git(root, &["remote", "get-url", "origin"], 64 * 1024).await.ok().map(|value| clean(&value["stdout"]));
    let remote = remote.filter(|value| !value.is_empty());
    let remote_branches: Vec<Value> =
        match git(root, &["branch", "-r", "--format=%(refname:short)"], STATUS_LIMIT).await {
            Ok(value) if value["success"].as_bool() == Some(true) => clean(&value["stdout"])
                .lines()
                .filter_map(|line| line.trim().strip_prefix("origin/"))
                .filter(|name| !name.is_empty() && *name != "HEAD")
                .take(200)
                .map(|name| json!(name))
                .collect(),
            _ => Vec::new(),
        };
    let default_branch = match git(root, &["symbolic-ref", "--short", "refs/remotes/origin/HEAD"], 4096).await {
        Ok(value) if value["success"].as_bool() == Some(true) => {
            clean(&value["stdout"]).strip_prefix("origin/").unwrap_or_default().to_owned()
        }
        _ => String::new(),
    };
    let default_branch = if default_branch.is_empty() {
        let mut found = None;
        for name in ["main", "master"] {
            if remote_branches.iter().any(|branch| branch == name) || local_branch_exists(root, name).await {
                found = Some(name.to_owned());
                break;
            }
        }
        found
    } else {
        Some(default_branch)
    };
    let (ahead, behind) = match git(root, &["rev-list", "--left-right", "--count", "HEAD...@{u}"], 4096).await {
        Ok(value) if value["success"].as_bool() == Some(true) => {
            let text = clean(&value["stdout"]);
            let mut parts = text.split_whitespace();
            (parts.next().and_then(|n| n.parse::<u64>().ok()), parts.next().and_then(|n| n.parse::<u64>().ok()))
        }
        _ => (None, None),
    };
    Ok(json!({
        "available": true,
        "repository": true,
        "branch": if branch.is_empty() { "HEAD" } else { branch.as_str() },
        "branches": branches,
        "status": rows,
        "clean": rows.is_empty(),
        "lastCommit": last,
        "remote": remote,
        "repositoryName": remote.as_deref().and_then(repo_name),
        "remoteBranches": remote_branches,
        "defaultBranch": default_branch,
        "githubConfigured": crate::github::configuration_state(&hub.store) == "configured",
        "ahead": ahead,
        "behind": behind,
    }))
}

/// A panel reply with every field a client decodes, so an unavailable repository is a normal answer.
fn not_a_repository(available: bool, message: &str) -> Value {
    json!({
        "available": available,
        "repository": false,
        "message": message,
        "branch": Value::Null,
        "branches": [],
        "status": [],
        "clean": true,
        "lastCommit": Value::Null,
        "remote": Value::Null,
        "repositoryName": Value::Null,
        "remoteBranches": [],
        "defaultBranch": Value::Null,
        "githubConfigured": false,
        "ahead": Value::Null,
        "behind": Value::Null,
    })
}

/// `gitDiff {botId, path?, staged?}`: one patch, bounded; an empty answer means there is no change.
pub async fn diff(root: &Path, body: &Value) -> Result<Value> {
    let staged = body["staged"].as_bool().unwrap_or(false);
    let path = body["path"].as_str().map(files::normal_for_filter).transpose()?;
    let mut args = vec!["diff", "--no-color", "--no-ext-diff"];
    if staged {
        args.push("--cached");
    }
    args.push("--");
    if let Some(path) = &path {
        args.push(path);
    }
    let output = git(root, &args, DIFF_LIMIT + 1).await?;
    let text = clean(&output["stdout"]);
    let truncated = text.len() > DIFF_LIMIT;
    let text = if truncated { text.chars().take(DIFF_LIMIT).collect::<String>() } else { text };
    Ok(json!({"path": path, "staged": staged, "diff": text, "truncated": truncated,
        "success": output["success"]}))
}

/// `gitLog {botId, limit?}`: recent commits, newest first.
pub async fn log(root: &Path, body: &Value) -> Result<Value> {
    let limit = body["limit"].as_u64().unwrap_or(30).clamp(1, 100);
    let output = git(root, &["log", &format!("-{limit}"), "--format=%H%x1f%h%x1f%an%x1f%at%x1f%s"], LOG_LIMIT).await?;
    let commits: Vec<Value> = clean(&output["stdout"])
        .lines()
        .filter_map(|line| {
            let mut parts = line.split('\u{1f}');
            Some(json!({
                "hash": parts.next()?,
                "short": parts.next()?,
                "author": parts.next()?,
                "at": parts.next()?.trim().parse::<i64>().ok()?,
                "subject": parts.next()?,
            }))
        })
        .collect();
    Ok(json!({"commits": commits}))
}

/// A commit the person reviewed. `all` stages every change; otherwise only `paths` are staged.
pub fn plan_commit(body: &Value) -> Result<(String, Value)> {
    let message = body["message"].as_str().unwrap_or_default().trim().to_owned();
    ensure!(!message.is_empty() && message.len() <= COMMIT_LIMIT, "Write a commit message of up to 5000 characters");
    ensure!(!message.contains('\0'), "The commit message can't contain a NUL byte");
    let all = body["all"].as_bool().unwrap_or(false);
    let mut paths = Vec::new();
    if !all {
        for path in body["paths"].as_array().map(Vec::as_slice).unwrap_or_default() {
            let path = path.as_str().context("paths must be strings")?;
            paths.push(files::normal_for_filter(path)?);
        }
        ensure!(!paths.is_empty(), "Choose the files to commit, or stage every change");
    }
    let summary = if all { "Commit every change".to_owned() } else { format!("Commit {} file(s)", paths.len()) };
    Ok((summary, json!({"kind": "git.commit", "message": message, "all": all, "paths": paths})))
}

pub async fn apply_commit(root: &Path, plan: &Value) -> Result<Value> {
    let message = plan["message"].as_str().context("invalid plan")?;
    let all = plan["all"].as_bool().unwrap_or(false);
    if all {
        run_ok(root, &["add", "-A"]).await?;
    } else {
        let mut args = vec!["add", "--"];
        let paths: Vec<&str> =
            plan["paths"].as_array().context("invalid plan")?.iter().filter_map(Value::as_str).collect();
        ensure!(!paths.is_empty(), "No files were selected");
        args.extend(paths);
        run_ok(root, &args).await?;
    }
    let output = run_ok(root, &["commit", "-m", message]).await?;
    Ok(json!({"committed": true, "message": message, "stdout": clean(&output["stdout"])}))
}

/// A new branch, created from HEAD and switched to in one reviewed step.
pub async fn plan_branch(root: &Path, body: &Value) -> Result<(String, Value)> {
    let name = valid_branch(body["name"].as_str().context("name is required")?)?;
    let exists = git(root, &["rev-parse", "--verify", &format!("refs/heads/{name}")], 4096).await?;
    ensure!(!exists["success"].as_bool().unwrap_or(false), "A branch with that name already exists");
    Ok((format!("Create branch {name}"), json!({"kind": "git.branch", "name": name})))
}

pub async fn apply_branch(root: &Path, plan: &Value) -> Result<Value> {
    let name = valid_branch(plan["name"].as_str().context("invalid plan")?)?;
    let output = run_ok(root, &["checkout", "-b", &name]).await?;
    Ok(json!({"branch": name, "stdout": clean(&output["stdout"])}))
}

/// Switch to an existing local branch.
pub async fn plan_checkout(root: &Path, body: &Value) -> Result<(String, Value)> {
    let name = valid_branch(body["name"].as_str().context("name is required")?)?;
    let exists = git(root, &["rev-parse", "--verify", &format!("refs/heads/{name}")], 4096).await?;
    ensure!(exists["success"].as_bool().unwrap_or(false), "That branch doesn't exist here");
    Ok((format!("Switch to {name}"), json!({"kind": "git.checkout", "name": name})))
}

pub async fn apply_checkout(root: &Path, plan: &Value) -> Result<Value> {
    let name = valid_branch(plan["name"].as_str().context("invalid plan")?)?;
    let output = run_ok(root, &["checkout", &name]).await?;
    Ok(json!({"branch": name, "stdout": clean(&output["stdout"])}))
}

/// Push the current branch to `origin`.
pub async fn plan_push(root: &Path) -> Result<(String, Value)> {
    let branch = current_branch(root).await?;
    ensure!(branch != "HEAD", "Check out a branch before pushing");
    Ok((format!("Push {branch} to origin"), json!({"kind": "git.push", "branch": branch})))
}

pub async fn apply_push(root: &Path, plan: &Value) -> Result<Value> {
    let branch = valid_branch(plan["branch"].as_str().context("invalid plan")?)?;
    let current = current_branch(root).await?;
    ensure!(current == branch, "The checked-out branch changed; review the push again");
    let output = run_ok(root, &["push", "-u", "origin", &branch]).await?;
    Ok(json!({"branch": branch, "stdout": clean(&output["stdout"]), "stderr": clean(&output["stderr"])}))
}

/// Open a pull request for the current branch through the computer's GitHub connector. The branch
/// has to be on `origin` first: a pull request names commits GitHub can already see, so the review
/// says whether it still needs a push (the host never pushes behind the review's back).
pub async fn plan_pull_request(root: &Path, body: &Value) -> Result<(String, Value)> {
    let title = body["title"].as_str().unwrap_or_default().trim().to_owned();
    ensure!(!title.is_empty() && title.len() <= 256, "Write a pull request title of up to 256 characters");
    let text = body["body"].as_str().unwrap_or_default().trim().to_owned();
    ensure!(text.len() <= 20_000, "Keep the pull request body under 20000 characters");
    let base = valid_branch(body["base"].as_str().context("base is required")?)?;
    let head = current_branch(root).await?;
    ensure!(head != "HEAD" && head != base, "A pull request needs a branch other than its base");
    let remote = git(root, &["remote", "get-url", "origin"], 64 * 1024).await?;
    let repo = repo_name(&clean(&remote["stdout"])).context("The origin remote isn't a GitHub repository")?;
    let pushed = remote_has_branch(root, &head).await;
    let summary = if pushed {
        format!("Pull request {head} -> {base}")
    } else {
        format!("Pull request {head} -> {base} (push {head} first)")
    };
    Ok((
        summary,
        json!({"kind": "git.pullRequest", "repo": repo, "title": title, "body": text, "base": base, "head": head,
            "pushed": pushed}),
    ))
}

/// Create the reviewed pull request. The token stays in the host's vault.
pub async fn apply_pull_request(hub: &Hub, root: &Path, plan: &Value) -> Result<Value> {
    let repo = plan["repo"].as_str().context("invalid plan")?;
    let (owner, name) = repo.split_once('/').context("invalid repository")?;
    let title = plan["title"].as_str().context("invalid plan")?;
    let text = plan["body"].as_str().unwrap_or_default();
    let base = valid_branch(plan["base"].as_str().context("invalid plan")?)?;
    let head = valid_branch(plan["head"].as_str().context("invalid plan")?)?;
    let current = current_branch(root).await?;
    ensure!(current == head, "The checked-out branch changed; review the pull request again");
    ensure!(remote_has_branch(root, &head).await, "Push {head} to origin before opening its pull request");
    let token = crate::github::token(&hub.store)?
        .context("Connect GitHub in Settings → GitHub on this computer to open a pull request")?;
    let client = reqwest::Client::builder().timeout(Duration::from_secs(30)).build()?;
    let response = client
        .post(format!("https://api.github.com/repos/{owner}/{name}/pulls"))
        .header("authorization", format!("Bearer {token}"))
        .header("accept", "application/vnd.github+json")
        .header("x-github-api-version", "2022-11-28")
        .header("user-agent", "codync")
        .json(&json!({"title": title, "body": text, "base": base, "head": head}))
        .send()
        .await?;
    let status = response.status();
    let body: Value = response.json().await.unwrap_or(Value::Null);
    if !status.is_success() {
        let message = body["message"].as_str().unwrap_or("GitHub refused the pull request");
        bail!("GitHub refused the pull request ({status}): {message}");
    }
    Ok(json!({
        "url": body["html_url"].as_str(),
        "number": body["number"].as_u64(),
        "base": base,
        "head": head,
    }))
}

async fn current_branch(root: &Path) -> Result<String> {
    let output = git(root, &["rev-parse", "--abbrev-ref", "HEAD"], 4096).await?;
    let branch = clean(&output["stdout"]);
    ensure!(output["success"].as_bool() == Some(true) && !branch.is_empty(), "This folder has no git branch");
    Ok(branch)
}

/// Whether a local branch exists; used to pick a sensible base when the remote's default is unknown.
async fn local_branch_exists(root: &Path, name: &str) -> bool {
    git(root, &["rev-parse", "--verify", &format!("refs/heads/{name}")], 4096)
        .await
        .is_ok_and(|output| output["success"].as_bool() == Some(true))
}

/// Whether `origin` already has `branch`: a pull request needs its head pushed first.
async fn remote_has_branch(root: &Path, branch: &str) -> bool {
    git(root, &["rev-parse", "--verify", &format!("refs/remotes/origin/{branch}")], 4096)
        .await
        .is_ok_and(|output| output["success"].as_bool() == Some(true))
}

async fn run_ok(root: &Path, args: &[&str]) -> Result<Value> {
    let output = git(root, args, COMMIT_LIMIT * 4).await?;
    if output["success"].as_bool() != Some(true) {
        bail!("git {} failed: {}", args.first().copied().unwrap_or_default(), clean(&output["stderr"]).trim());
    }
    Ok(output)
}

async fn git(root: &Path, args: &[&str], limit: usize) -> Result<Value> {
    let mut command = tokio::process::Command::new(crate::shell::program("git"));
    command.args(args).current_dir(root);
    let run = tokio::time::timeout(Duration::from_secs(30), crate::agent::process::output::run(command, limit));
    run.await.map_err(|_| anyhow!("git took longer than 30 seconds and was stopped"))?
}

fn clean(value: &Value) -> String {
    value.as_str().unwrap_or_default().trim_end().to_owned()
}

/// Status rows: `{path, index, worktree, status}`. A rename keeps both paths in `originalPath`.
fn parse_status(text: &str) -> Vec<Value> {
    let mut rows = Vec::new();
    for line in text.lines().take(2000) {
        if line.starts_with("##") || line.len() < 3 {
            continue;
        }
        let index = line.chars().next().unwrap_or(' ');
        let worktree = line.chars().nth(1).unwrap_or(' ');
        let rest = line.get(3..).unwrap_or_default();
        let (path, original) = match rest.split_once(" -> ") {
            Some((from, to)) => (to.to_owned(), Some(from.to_owned())),
            None => (rest.to_owned(), None),
        };
        rows.push(json!({
            "path": path,
            "originalPath": original,
            "index": index.to_string(),
            "worktree": worktree.to_string(),
            "status": status_word(index, worktree),
        }));
    }
    rows
}

fn status_word(index: char, worktree: char) -> &'static str {
    match (index, worktree) {
        ('?', '?') => "untracked",
        ('!', '!') => "ignored",
        ('R', _) | (_, 'R') => "renamed",
        ('C', _) | (_, 'C') => "copied",
        ('A', _) => "added",
        ('D', _) | (_, 'D') => "deleted",
        ('U', _) | (_, 'U') => "conflict",
        ('M', _) | (_, 'M') => "modified",
        _ => "changed",
    }
}

fn valid_branch(value: &str) -> Result<String> {
    let name = value.trim();
    ensure!(!name.is_empty() && name.len() <= 100, "Use a branch name of 1 to 100 characters");
    ensure!(
        !name.starts_with('-') && !name.starts_with('/') && !name.ends_with('/') && !name.ends_with(".lock"),
        "Invalid branch name"
    );
    ensure!(!name.contains("..") && !name.contains("//") && name != "." && name != "HEAD", "Invalid branch name");
    ensure!(
        name.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | '/')),
        "A branch name uses letters, digits, dot, dash, underscore and slash"
    );
    Ok(name.to_owned())
}

/// `owner/repo` from a GitHub remote, as https or ssh.
fn repo_name(url: &str) -> Option<String> {
    let url = url.trim().trim_end_matches('/').trim_end_matches(".git");
    let rest = url
        .strip_prefix("https://github.com/")
        .or_else(|| url.strip_prefix("http://github.com/"))
        .or_else(|| url.strip_prefix("git@github.com:"))
        .or_else(|| url.strip_prefix("ssh://git@github.com/"))?;
    let (owner, repo) = rest.split_once('/')?;
    if owner.is_empty() || repo.is_empty() || repo.contains('/') {
        return None;
    }
    Some(format!("{owner}/{repo}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_status_rows_and_renames() {
        let rows = parse_status("## main...origin/main\n M src/main.rs\nR  old.rs -> new.rs\n?? notes.md\n");
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0]["status"], "modified");
        assert_eq!(rows[1]["path"], "new.rs");
        assert_eq!(rows[1]["originalPath"], "old.rs");
        assert_eq!(rows[2]["status"], "untracked");
    }

    #[test]
    fn reads_github_remotes_and_refuses_others() {
        assert_eq!(repo_name("https://github.com/acme/site.git").as_deref(), Some("acme/site"));
        assert_eq!(repo_name("git@github.com:acme/site.git").as_deref(), Some("acme/site"));
        assert_eq!(repo_name("ssh://git@github.com/acme/site").as_deref(), Some("acme/site"));
        assert_eq!(repo_name("https://gitlab.com/acme/site.git"), None);
    }

    #[test]
    fn branch_names_are_plain_git_refs() {
        assert!(valid_branch("feature/files").is_ok());
        assert!(valid_branch("-delete").is_err());
        assert!(valid_branch("a..b").is_err());
        assert!(valid_branch("space name").is_err());
    }

    fn repository() -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!("codync-git-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&root).unwrap();
        for args in
            [vec!["init"], vec!["config", "user.email", "test@example.com"], vec!["config", "user.name", "Test"]]
        {
            assert!(std::process::Command::new("git").args(args).current_dir(&root).status().unwrap().success());
        }
        root
    }

    #[tokio::test]
    async fn commits_and_branches_inside_the_workspace() {
        let root = repository();
        std::fs::write(root.join("note.txt"), "one").unwrap();
        let plan = plan_commit(&json!({"message":"first","all":true})).unwrap().1;
        apply_commit(&root, &plan).await.unwrap();
        let commits = log(&root, &json!({"limit":5})).await.unwrap();
        assert_eq!(commits["commits"][0]["subject"], "first");

        let plan = plan_branch(&root, &json!({"name":"feature/test"})).await.unwrap().1;
        apply_branch(&root, &plan).await.unwrap();
        assert_eq!(current_branch(&root).await.unwrap(), "feature/test");
        std::fs::remove_dir_all(root).ok();
    }

    #[tokio::test]
    async fn a_pull_request_says_when_the_branch_is_not_on_origin_yet() {
        let root = repository();
        std::fs::write(root.join("note.txt"), "one").unwrap();
        let plan = plan_commit(&json!({"message":"first","all":true})).unwrap().1;
        apply_commit(&root, &plan).await.unwrap();
        let plan = plan_branch(&json!({"name":"feature/pr"})).await.unwrap().1;
        apply_branch(&root, &plan).await.unwrap();
        // A local repository with a GitHub remote but nothing pushed: the branch is not on origin.
        for args in [
            vec!["remote", "add", "origin", "https://github.com/acme/site.git"],
            vec!["update-ref", "refs/heads/main", "HEAD"],
        ] {
            assert!(std::process::Command::new("git").args(args).current_dir(&root).status().unwrap().success());
        }
        let (summary, plan) =
            plan_pull_request(&root, &json!({"title":"Ship it","body":"","base":"main"})).await.unwrap();
        assert_eq!(plan["pushed"], false);
        assert!(summary.contains("push feature/pr first"), "{summary}");
        assert!(!remote_has_branch(&root, "feature/pr").await);
        assert!(local_branch_exists(&root, "main").await);
        std::fs::remove_dir_all(root).ok();
    }
}
