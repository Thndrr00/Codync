//! Plugins: an `open-design.json` package installed from a folder, an https archive or this
//! computer's registry.
//!
//! A plugin is one of four things (`od.kind`): a `skill` (an instruction folder), a `scenario` (a
//! bot recipe: its instructions, skills, routines and design system), an `atom` (prompt text only)
//! or a `bundle` (a team of bots). Installing never runs anything: the payload is copied into
//! quarantine at `~/.codync/plugins/<id>@<version>`, checked (every declared file exists inside the
//! folder, no path leaves it), hashed, and listed in `~/.codync/plugins/registry.json` with
//! `approved: false`. `approvePlugin` is the owner's review; only then is a skill copied into
//! `~/.codync/skills` or a bot/team created (`scenario` and `bundle`). `pluginScaffold` writes a
//! minimal plugin into a bot's workspace and `pluginValidate` reads it back with the same parser,
//! so a bot can author a plugin and check it before installing it.
//!
//! Limits: a plugin brings at most 400 files of 1 MB each (8 MB unpacked), a download is at most
//! 16 MB and must be `.zip` or `.tar.gz` over https, under the egress policy. Hidden files and
//! folders are never copied, so a plugin can't bring a `.env` or a `.git` folder. There is no
//! cloud registry: the index is a local file the owner can read and edit (revoking a plugin is one
//! of its fields). Clients show the registry and the review queue in Extensions and Extensions
//! health; every install still waits for the owner's approval.

mod install;
pub mod manifest;
pub mod registry;
mod scaffold;

pub(crate) use install::copy_tree;
pub use install::{Staged, approve, revoke, sign_owner, stage, staged};
pub use manifest::Kind;
pub use scaffold::{resolve, scaffold, validate};

/// Methods this module answers (see `api::dispatch`).
pub const METHODS: &[&str] = &[
    "plugins",
    "pluginReviewQueue",
    "pluginReview",
    "pluginDiff",
    "pluginFilePair",
    "installPlugin",
    "approvePlugin",
    "revokePlugin",
    "pluginScaffold",
    "pluginValidate",
];

/// Where installed plugins live: `~/.codync/plugins`.
pub fn root() -> std::path::PathBuf {
    crate::service::data_dir().join("plugins")
}

/// A plugin's quarantine folder: `~/.codync/plugins/<id>@<version>`.
pub fn folder(id: &str, version: &str) -> std::path::PathBuf {
    root().join(format!("{}@{}", component(id), component(version)))
}

/// `plugins`: this computer's index, with what each quarantined payload still says.
pub fn list() -> anyhow::Result<serde_json::Value> {
    registry::list()
}

/// Text of one file a plugin brings (its instructions, routines or team), checked to be inside it.
pub fn read_text(dir: &std::path::Path, relative: &str) -> anyhow::Result<String> {
    install::read_text(dir, relative)
}

/// A path component a folder can hold: letters, digits, `.`, `-` and `_`, never a separator and never
/// a `..`. Manifests are validated before a folder is named, so this is belt and braces.
fn component(text: &str) -> String {
    let mut cleaned = String::new();
    for c in text.chars().take(80) {
        let c = if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.') { c } else { '-' };
        if c == '.' && cleaned.ends_with('.') {
            continue;
        }
        cleaned.push(c);
    }
    let cleaned = cleaned.trim_matches(|c| c == '.' || c == '-');
    if cleaned.is_empty() { "unknown".into() } else { cleaned.to_owned() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_quarantine_folder_cannot_be_talked_into_a_path() {
        let folder = folder("../../etc", "1.0.0/../..");
        let name = folder.file_name().and_then(|n| n.to_str()).expect("a name");
        assert!(!name.contains('/') && !name.contains('\\') && !name.contains(".."), "{name}");
        assert_eq!(component("1.2.0"), "1.2.0");
        assert_eq!(component(""), "unknown");
    }
}
