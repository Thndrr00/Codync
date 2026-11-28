//! `handoffChecklist {botId, artifactId}`: the five lines a handoff must complete.

use super::{artifact_id, bot_id, workspace};
use crate::design::library::published;
use crate::hub::Hub;
use anyhow::Result;
use serde_json::{Value, json};
use std::path::Path;
use std::process::Command;

/// `handoffChecklist {botId, artifactId}`: what an engineer still has to do before this artifact
/// ships, as five items with a ready flag and one sentence of evidence.
pub(super) fn checklist(hub: &Hub, b: &Value) -> Result<Value> {
    let bot = bot_id(b)?;
    let id = artifact_id(b)?;
    let artifact = published(hub, bot, id)?;
    let workspace = workspace(hub, bot);
    let (tokens, tests, remote) = match &workspace {
        Ok(workspace) => (
            workspace_has_tokens(hub, &workspace.row, &workspace.path),
            tests_present(&workspace.path),
            git_remote(&workspace.path),
        ),
        Err(_) => (false, false, None),
    };
    let html = crate::design::library::read_html(&artifact)?;
    let items = checklist_items(&html, tokens, tests, remote.as_deref());
    let ready = items.iter().all(|item| item.ready);
    Ok(json!({
        "artifactId": artifact.id,
        "items": items,
        "ready": ready,
    }))
}

/// One checklist line: the step's id, its label, whether it is done and the evidence.
#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct ChecklistItem {
    pub(super) id: &'static str,
    pub(super) label: &'static str,
    pub(super) ready: bool,
    pub(super) detail: String,
}

/// The five items, in the order a handoff completes them.
pub(super) fn checklist_items(html: &str, tokens: bool, tests: bool, remote: Option<&str>) -> Vec<ChecklistItem> {
    let (states, states_detail) = states_present(html);
    let issues = crate::design::lint::check(html);
    let errors = issues.iter().filter(|issue| issue.level == crate::design::lint::Level::Error).count();
    let warnings = issues.len().saturating_sub(errors);
    let a11y_detail = match (errors, warnings) {
        (0, 0) => "No accessibility lint issues.".to_owned(),
        (0, warnings) => format!(
            "{warnings} warning{} from the accessibility lint; read each one.",
            if warnings == 1 { "" } else { "s" }
        ),
        (errors, _) => format!(
            "{errors} error{} from the accessibility lint that must be fixed.",
            if errors == 1 { "" } else { "s" }
        ),
    };
    vec![
        ChecklistItem {
            id: "tokens",
            label: "Tokens synced",
            ready: tokens,
            detail: if tokens {
                "The bot follows a design system or project, or the workspace has tokens.css.".to_owned()
            } else {
                "Write the design system's tokens.css in the workspace, or pick the system in the bot's settings."
                    .to_owned()
            },
        },
        ChecklistItem { id: "states", label: "States covered", ready: states, detail: states_detail },
        ChecklistItem { id: "a11y", label: "Accessibility checked", ready: errors == 0, detail: a11y_detail },
        ChecklistItem {
            id: "tests",
            label: "Tests written",
            ready: tests,
            detail: if tests {
                "The workspace has a test file or folder.".to_owned()
            } else {
                "Add a test that renders the components and checks their content and states.".to_owned()
            },
        },
        ChecklistItem {
            id: "pr",
            label: "Pull request open",
            ready: remote.is_some(),
            detail: match remote {
                Some(remote) => format!("The workspace pushes to {remote}; open the handoff PR."),
                None => "No git remote yet; add one, then open the handoff PR.".to_owned(),
            },
        },
    ]
}

/// Whether the artifact covers the states a handoff promises: hover and focus on every control.
fn states_present(html: &str) -> (bool, String) {
    let lower = html.to_ascii_lowercase();
    let interactive =
        ["<button", "<a ", "<input", "<select", "<textarea", "<summary"].iter().any(|tag| lower.contains(tag));
    if !interactive {
        return (lower.contains("prefers-reduced-motion"), "No interactive elements to cover.".to_owned());
    }
    let mut missing = Vec::new();
    if !lower.contains(":hover") {
        missing.push("hover");
    }
    if !lower.contains(":focus") {
        missing.push("focus");
    }
    if !lower.contains("disabled") {
        missing.push("disabled");
    }
    if !lower.contains("prefers-reduced-motion") {
        missing.push("reduced motion");
    }
    if missing.is_empty() {
        (true, "Hover, focus, disabled and reduced motion are covered.".to_owned())
    } else {
        (false, format!("Still missing: {}.", missing.join(", ")))
    }
}

/// Whether the bot's workspace carries the tokens its handoff names: its effective design system or
/// project, or a `tokens.css` a previous step wrote.
fn workspace_has_tokens(hub: &Hub, row: &crate::store::BotRow, workspace: &Path) -> bool {
    let named = |value: Option<&str>| value.is_some_and(|id| !id.trim().is_empty());
    crate::design::effective_system(&hub.store, &row.config).is_some()
        || named(row.config.design_project.as_deref())
        || workspace.join("design/tokens.css").is_file()
        || workspace.join("tokens.css").is_file()
}

/// Whether the workspace has a test file or a test folder, without walking a dependency tree.
fn tests_present(root: &Path) -> bool {
    let mut stack = vec![(root.to_path_buf(), 0u8)];
    while let Some((dir, depth)) = stack.pop() {
        if depth > 3 {
            continue;
        }
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
            if matches!(name.as_str(), "node_modules" | ".git" | "target" | "dist" | "build") {
                continue;
            }
            let path = entry.path();
            if path.is_dir() {
                if matches!(name.as_str(), "test" | "tests" | "__tests__" | "spec" | "specs") {
                    return true;
                }
                stack.push((path, depth + 1));
            } else if name.contains(".test.") || name.contains(".spec.") || name.ends_with("_test.rs") {
                return true;
            }
        }
    }
    false
}

/// The workspace's `origin` URL, when git answers and there is one.
fn git_remote(root: &Path) -> Option<String> {
    let output = Command::new("git").arg("-C").arg(root).args(["remote", "get-url", "origin"]).output().ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    (!text.is_empty()).then_some(text)
}
