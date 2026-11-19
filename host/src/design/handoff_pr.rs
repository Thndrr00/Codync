//! Handoff pull requests: `open_handoff_pr` turns an approved artifact into the exact prompt the
//! bot's own agent follows to open a branch and a pull request.
//!
//! The host never talks to a git host. It reads the workspace's git configuration (a remote and a
//! base branch, locally) and asks the bot to do the work with the tools it already has. Without a
//! remote there is nothing to push to, so the prompt asks for a diff and says where to leave it.

use super::{bot_id, published};
use crate::agent::bot::Cmd;
use crate::chat::artifacts;
use crate::hub::Hub;
use crate::store::now_ms;
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::path::{Component, Path, PathBuf};
use std::process::Command;
use std::sync::Arc;

/// A branch name a person can read, and long enough to stay unique.
const MAX_SLUG: usize = 40;

/// `open_handoff_pr {botId, artifactId, repo?, base?}`: composes the prompt, hands it to the bot's
/// agent as a turn of its own, and answers with that prompt and the artifact's path.
pub async fn call(hub: &Arc<Hub>, b: &Value) -> Result<Value> {
    let bot = bot_id(b)?;
    let id = b["artifactId"].as_str().map(str::trim).filter(|id| !id.is_empty()).context("`artifactId` is required")?;
    let artifact = published(hub, bot, id)?;
    let row = super::bot_row(hub, bot)?;
    ensure!(!row.config.is_group(), "a group has no workspace to open a pull request from");
    let html = artifacts::html_path(bot, id)?;
    let repo = repo_path(&row.config.cwd, b["repo"].as_str())?;
    let is_git = git(&repo, &["rev-parse", "--is-inside-work-tree"]).is_some();
    let remote = if is_git { git(&repo, &["remote", "get-url", "origin"]) } else { None };
    let base = b["base"]
        .as_str()
        .map(str::trim)
        .filter(|base| !base.is_empty())
        .map(str::to_owned)
        .or_else(|| default_base(&repo, remote.as_deref()))
        .unwrap_or_else(|| "main".to_owned());
    let branch = branch_name(&artifact.title);
    let shown = html.display().to_string();
    let prompt = match &remote {
        Some(remote) => remote_prompt(&shown, &repo, &branch, &base, remote),
        None => diff_prompt(&shown, &repo, &branch, &base, is_git),
    };
    let asked = hub.send_cmd(bot, Cmd::Prompt { text: prompt.clone(), call: None }).is_ok();
    Ok(json!({
        "prompt": prompt,
        "path": shown,
        "repo": repo.display().to_string(),
        "branch": branch,
        "base": base,
        "remote": remote,
        "asked": asked,
        "artifactId": artifact.id,
    }))
}

/// The workspace folder the handoff lands in: the bot's own, or a folder inside it.
fn repo_path(cwd: &str, requested: Option<&str>) -> Result<PathBuf> {
    ensure!(!cwd.trim().is_empty(), "this bot has no folder yet");
    let root = Path::new(cwd).canonicalize().with_context(|| format!("opening {cwd}"))?;
    let Some(requested) = requested.map(str::trim).filter(|repo| !repo.is_empty()) else { return Ok(root) };
    ensure!(requested.len() <= 1024, "repo must be at most 1024 bytes");
    let requested = Path::new(requested);
    ensure!(
        requested.is_absolute()
            || requested.components().all(|part| matches!(part, Component::Normal(_) | Component::CurDir)),
        "repo can't leave your workspace"
    );
    let candidate = if requested.is_absolute() { requested.to_path_buf() } else { root.join(requested) };
    let repo = candidate.canonicalize().with_context(|| format!("opening {}", candidate.display()))?;
    ensure!(repo.starts_with(&root), "repo can't leave your workspace");
    ensure!(repo.is_dir(), "repo must be a folder");
    Ok(repo)
}

/// The base branch the branch starts from: the remote's default when git knows it, else the
/// checked-out branch, else `main`.
fn default_base(repo: &Path, remote: Option<&str>) -> Option<String> {
    if remote.is_some()
        && let Some(head) = git(repo, &["symbolic-ref", "--short", "refs/remotes/origin/HEAD"])
    {
        if let Some((_, name)) = head.split_once('/') {
            return Some(name.to_owned());
        }
        return Some(head);
    }
    let current = git(repo, &["rev-parse", "--abbrev-ref", "HEAD"])?;
    (current != "HEAD").then_some(current)
}

/// One git query's trimmed output, when git is installed and the command succeeded.
fn git(repo: &Path, args: &[&str]) -> Option<String> {
    let output = Command::new("git").arg("-C").arg(repo).args(args).output().ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    (!text.is_empty()).then_some(text)
}

/// `codync/<title-slug>-<stamp>`: one branch per handoff, never a shared name.
fn branch_name(title: &str) -> String {
    let mut slug = String::new();
    for character in title.chars() {
        if character.is_ascii_alphanumeric() {
            slug.push(character.to_ascii_lowercase());
        } else if !slug.is_empty() && !slug.ends_with('-') {
            slug.push('-');
        }
        if slug.len() >= MAX_SLUG {
            break;
        }
    }
    let slug = slug.trim_matches('-');
    let slug = if slug.is_empty() { "artifact" } else { slug };
    format!("codync/{slug}-{}", now_ms())
}

fn remote_prompt(html: &str, repo: &Path, branch: &str, base: &str, remote: &str) -> String {
    let folder = repo.display();
    format!(
        "Open a handoff pull request from Codync.\n\
         \n\
         Artifact HTML: {html}\n\
         Repository: {folder}\n\
         Remote: {remote}\n\
         Base branch: {base}\n\
         New branch: {branch}\n\
         \n\
         1. Create {branch} from {base} in {folder}; never commit to {base} directly.\n\
         2. Add the artifact's HTML as design/{branch_slug}.html, or the path the user named when they asked for the handoff. \
         Keep the file self-contained; make it the implementation the artifact shows, not a redesign.\n\
         3. Commit with the message \"feat: add the design handoff\" and the artifact's title.\n\
         4. Push {branch} to {remote}.\n\
         5. Open a pull request against {base} whose body links the artifact, lists what it contains and says what is \
         still static (images, links, copy the user must replace).\n\
         \n\
         The user asked for a handoff of this artifact. Report the pull request's URL, or the exact command that failed.",
        branch_slug = branch.rsplit('/').next().unwrap_or("handoff"),
    )
}

fn diff_prompt(html: &str, repo: &Path, branch: &str, base: &str, is_git: bool) -> String {
    let folder = repo.display();
    let state = if is_git {
        "This repository has no git remote, so nothing can be pushed."
    } else {
        "This folder isn't a git repository and there is no remote, so nothing can be pushed."
    };
    format!(
        "Prepare a design handoff as a diff.\n\
         \n\
         Artifact HTML: {html}\n\
         Repository: {folder}\n\
         Intended branch: {branch}\n\
         Intended base: {base}\n\
         \n\
         {state}\n\
         \n\
         1. Leave {folder} as it is; do not commit or push.\n\
         2. Write a unified diff that adds the artifact's HTML as design/{branch_slug}.html, against {base}.\n\
         3. Save it as design-handoff/{branch_slug}.patch in your workspace and tell the user its path and what they \
         need to do to apply it.\n\
         \n\
         The user asked for a handoff of this artifact. Report the patch's path; never push to {base}.",
        branch_slug = branch.rsplit('/').next().unwrap_or("handoff")
    )
}
