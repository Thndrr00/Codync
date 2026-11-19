//! What the media tools share: a file the bot names inside its workspace, and the timestamped
//! name a generated image, audio file, video or GIF takes beside its work.
//!
//! Every generated file starts with the prefix of what it is (`image-`, `audio-`, `video-`,
//! `storyboard-`, `gif-`), which is what the asset library lists and deletes: a tool can never
//! reach the bot's own source files through it.

use anyhow::{Context, Result, bail, ensure};
use std::io::Write as _;
use std::path::{Component, Path, PathBuf};

use crate::hub::Hub;

/// The bot's workspace and its own provider settings; a group has none.
pub(crate) fn bot(hub: &Hub, bot: &str, what: &str) -> Result<(String, crate::store::BotConfig)> {
    let row = hub.store.bot(bot)?.filter(|row| !row.deleted).context("Unknown bot.")?;
    ensure!(!row.config.is_group(), "a group has no workspace to save {what} in");
    ensure!(!row.config.cwd.trim().is_empty(), "this bot has no folder yet");
    let cwd = row.config.cwd.clone();
    Ok((cwd, row.config))
}

/// The workspace a media tool writes in; a group has none.
pub(crate) fn workspace(hub: &Hub, bot: &str, what: &str) -> Result<String> {
    Ok(bot(hub, bot, what)?.0)
}

/// The prefixes of the files the media tools write, and the kind of each, in the order the names
/// are checked.
const KINDS: [(&str, &str); 5] =
    [("image", "image"), ("audio", "audio"), ("video", "video"), ("storyboard", "video"), ("gif", "gif")];

/// The `kind` of a generated file, from the prefix of its name; `None` for anything else.
pub(crate) fn kind_of(name: &str) -> Option<&'static str> {
    KINDS
        .iter()
        .find(|(prefix, _)| name.strip_prefix(prefix).is_some_and(|rest| rest.len() > 1 && rest.starts_with('-')))
        .map(|(_, kind)| *kind)
}

/// A file the bot named, canonicalized, and never outside its working directory.
pub(crate) fn workspace_file(cwd: &str, requested: &str, what: &str) -> Result<PathBuf> {
    ensure!(!cwd.trim().is_empty(), "this bot has no folder yet");
    ensure!(requested.len() <= 2048, "path must be at most 2048 bytes");
    let requested = Path::new(requested);
    ensure!(!requested.as_os_str().is_empty(), "path is required");
    let relative = !requested.is_absolute();
    if relative {
        ensure!(
            requested.components().all(|part| matches!(part, Component::Normal(_) | Component::CurDir)),
            "path can't leave your workspace"
        );
    }
    let root =
        Path::new(cwd).canonicalize().with_context(|| format!("your working directory ({cwd}) doesn't exist"))?;
    let candidate = if relative { root.join(requested) } else { requested.to_owned() };
    let path = candidate.canonicalize().with_context(|| format!("{what} {} doesn't exist", candidate.display()))?;
    ensure!(path.starts_with(&root), "path can't leave your workspace");
    Ok(path)
}

/// Writes `bytes` beside the bot's work as `<prefix>-<timestamp>.<extension>`, never over another
/// file.
pub(crate) fn write_new(cwd: &str, bytes: &[u8], prefix: &str, extension: &str) -> Result<PathBuf> {
    create_new(cwd, prefix, extension, |file| {
        file.write_all(bytes)?;
        file.sync_all()
    })
}

/// Copies `source` beside the bot's work as `<prefix>-<timestamp>.<extension>`, never over another
/// file.
pub(crate) fn copy_new(cwd: &str, source: &Path, prefix: &str, extension: &str) -> Result<PathBuf> {
    create_new(cwd, prefix, extension, |file| {
        let mut source = std::fs::File::open(source)?;
        std::io::copy(&mut source, file)?;
        file.sync_all()
    })
}

fn create_new(
    cwd: &str,
    prefix: &str,
    extension: &str,
    fill: impl Fn(&mut std::fs::File) -> std::io::Result<()>,
) -> Result<PathBuf> {
    let dir = Path::new(cwd);
    ensure!(dir.is_dir(), "your working directory ({cwd}) doesn't exist");
    let stamp = crate::store::now_ms();
    for attempt in 0..8u32 {
        let name = if attempt == 0 {
            format!("{prefix}-{stamp}.{extension}")
        } else {
            format!("{prefix}-{stamp}-{attempt}.{extension}")
        };
        let path = dir.join(name);
        match std::fs::OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(mut file) => {
                if let Err(error) = fill(&mut file) {
                    drop(file);
                    let _ = std::fs::remove_file(&path);
                    return Err(error).with_context(|| format!("writing {}", path.display()));
                }
                return Ok(path);
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error).with_context(|| format!("writing {}", path.display())),
        }
    }
    bail!("couldn't find a free {prefix} name in {cwd}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("codync-media-{name}-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn a_generated_name_tells_what_it_is() {
        assert_eq!(kind_of("image-1699.png"), Some("image"));
        assert_eq!(kind_of("audio-1699-1.mp3"), Some("audio"));
        assert_eq!(kind_of("video-1699.mp4"), Some("video"));
        assert_eq!(kind_of("storyboard-1699.mp4"), Some("video"));
        assert_eq!(kind_of("gif-1699.gif"), Some("gif"));
        for other in ["image.png", "imagework-1.png", "notes.md", "image-"] {
            assert_eq!(kind_of(other), None, "accepted {other}");
        }
    }

    #[test]
    fn a_workspace_file_never_leaves_the_workspace() {
        let dir = scratch_dir("paths");
        std::fs::write(dir.join("shot.png"), b"png").unwrap();
        let cwd = dir.to_string_lossy().into_owned();

        assert_eq!(
            workspace_file(&cwd, "shot.png", "the image").unwrap(),
            dir.join("shot.png").canonicalize().unwrap()
        );
        assert!(workspace_file(&cwd, &dir.join("shot.png").to_string_lossy(), "the image").is_ok());
        for (path, why) in
            [("../shot.png", "leave your workspace"), ("missing.png", "doesn't exist"), ("", "required")]
        {
            let error = workspace_file(&cwd, path, "the image").unwrap_err().to_string();
            assert!(error.contains(why), "{path}: {error}");
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
