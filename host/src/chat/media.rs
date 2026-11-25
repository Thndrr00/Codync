//! What the media tools share: a file the bot names inside its workspace, and the timestamped
//! name a generated image, audio file, video or GIF takes beside its work.
//!
//! Every generated file starts with the prefix of what it is (`image-`, `audio-`, `video-`,
//! `storyboard-`, `gif-`), which is what the asset library lists and deletes: a tool can never
//! reach the bot's own source files through it.

use anyhow::{Context, Result, bail, ensure};
use std::io::Write as _;
use std::path::{Component, Path, PathBuf};
use std::time::Duration;

use crate::hub::Hub;

/// A binary's own words are short; this keeps a bad one from streaming megabytes at us.
const MAX_OUTPUT: usize = 256 * 1024;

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
    Ok(self::bot(hub, bot, what)?.0)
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

/// A file the bot named, its size checked from the file itself before anything reads it: a file
/// over `cap` bytes is refused, never cut.
pub(crate) fn capped_file(cwd: &str, requested: &str, what: &str, cap: u64) -> Result<(PathBuf, u64)> {
    let path = workspace_file(cwd, requested, what)?;
    let meta = std::fs::metadata(&path).with_context(|| format!("reading {}", path.display()))?;
    ensure!(meta.is_file(), "{} isn't a file", path.display());
    ensure!(
        meta.len() <= cap,
        "{} is {} MiB, larger than the {} MiB this tool handles",
        path.display(),
        mebibytes(meta.len()),
        cap / (1024 * 1024)
    );
    Ok((path, meta.len()))
}

/// A file a tool will write: a new timestamped name under `prefix`, or `requested` inside the
/// bot's workspace. A requested path must end in `extension` and must not exist yet.
pub(crate) fn target_file(cwd: &str, requested: Option<&str>, prefix: &str, extension: &str) -> Result<PathBuf> {
    ensure!(!cwd.trim().is_empty(), "this bot has no folder yet");
    let base = Path::new(cwd);
    let root = base.canonicalize().with_context(|| format!("your working directory ({cwd}) doesn't exist"))?;
    let Some(requested) = requested.map(str::trim).filter(|path| !path.is_empty()) else {
        let stamp = crate::store::now_ms();
        for attempt in 0..8u32 {
            let name = if attempt == 0 {
                format!("{prefix}-{stamp}.{extension}")
            } else {
                format!("{prefix}-{stamp}-{attempt}.{extension}")
            };
            let path = base.join(name);
            if !path.exists() {
                return Ok(path);
            }
        }
        bail!("couldn't find a free {prefix} name in {}", base.display());
    };
    ensure!(requested.len() <= 2048, "path must be at most 2048 bytes");
    let requested = Path::new(requested);
    ensure!(
        !requested.components().any(|part| matches!(part, Component::ParentDir)),
        "path can't leave your workspace"
    );
    let relative = !requested.is_absolute();
    if relative {
        ensure!(
            requested.components().all(|part| matches!(part, Component::Normal(_) | Component::CurDir)),
            "path can't leave your workspace"
        );
    }
    let mut candidate = if relative { base.join(requested) } else { requested.to_owned() };
    // A name without an extension takes the tool's own: `out: "clips/intro"` writes `clips/intro.mp4`.
    if candidate.extension().is_none() {
        candidate.set_extension(extension);
    }
    ensure!(
        candidate.extension().is_some_and(|ext| ext.eq_ignore_ascii_case(extension)),
        "out must name a .{extension} file"
    );
    let parent = candidate.parent().context("out must name a file")?;
    let existing = parent.ancestors().find(|path| path.exists()).context("out must name a file")?;
    let existing = existing.canonicalize().with_context(|| format!("reading {}", existing.display()))?;
    ensure!(existing.starts_with(&root), "path can't leave your workspace");
    std::fs::create_dir_all(parent).with_context(|| format!("creating {}", parent.display()))?;
    let real_parent = parent.canonicalize().with_context(|| format!("creating {}", parent.display()))?;
    ensure!(real_parent.starts_with(&root), "path can't leave your workspace");
    let name = candidate.file_name().context("out must name a file")?;
    let path = parent.join(name);
    ensure!(!path.exists(), "{} already exists; choose another out name", path.display());
    Ok(path)
}

/// A tool's private temporary folder; dropping it removes everything inside.
pub(crate) struct Scratch {
    path: PathBuf,
}

impl Scratch {
    pub(crate) fn new(prefix: &str) -> Result<Self> {
        let path = std::env::temp_dir().join(format!("codync-{prefix}-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&path).with_context(|| format!("creating {}", path.display()))?;
        Ok(Self { path })
    }

    pub(crate) fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        if let Err(error) = std::fs::remove_dir_all(&self.path) {
            tracing::debug!(error = %error, path = %self.path.display(), "couldn't remove a tool's temporary folder");
        }
    }
}

/// A byte count in MiB with one decimal, for the sentences a person reads.
fn mebibytes(bytes: u64) -> String {
    let tenths = bytes.saturating_mul(10) / (1024 * 1024);
    format!("{}.{}", tenths / 10, tenths % 10)
}

/// The path a derived file takes beside `source`: `<stem>-<suffix>.<extension>`, then `-2`, `-3`…
/// while that name is taken. Never an existing file.
pub(crate) fn beside_path(source: &Path, suffix: &str, extension: &str) -> Result<PathBuf> {
    let dir = source.parent().with_context(|| format!("{} has no folder", source.display()))?;
    let stem =
        source.file_stem().with_context(|| format!("{} has no name", source.display()))?.to_string_lossy().into_owned();
    // Optimizing an already optimized file keeps one suffix: `shot-optimized-optimized.png` is
    // never a name a person wants.
    let stem = stem.strip_suffix(&format!("-{suffix}")).filter(|rest| !rest.is_empty()).unwrap_or(&stem);
    for attempt in 0..8u32 {
        let name = if attempt == 0 {
            format!("{stem}-{suffix}.{extension}")
        } else {
            format!("{stem}-{suffix}-{}.{extension}", attempt + 1)
        };
        let path = dir.join(name);
        if !path.exists() {
            return Ok(path);
        }
    }
    bail!("couldn't find a free {stem}-{suffix} name in {}", dir.display())
}

/// Writes `bytes` at [`beside_path`], never over another file.
pub(crate) fn write_beside(source: &Path, bytes: &[u8], suffix: &str, extension: &str) -> Result<PathBuf> {
    let path = beside_path(source, suffix, extension)?;
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .with_context(|| format!("writing {}", path.display()))?;
    file.write_all(bytes)?;
    file.sync_all()?;
    Ok(path)
}

/// How much smaller `after` is than `before`, in percent with one decimal; negative when the
/// result grew.
// A file this host handles is a few MiB: far inside the range `f64` counts exactly.
#[allow(clippy::cast_precision_loss)]
pub(crate) fn saved_percent(before: u64, after: u64) -> f64 {
    if before == 0 {
        return 0.0;
    }
    let percent = (before as f64 - after as f64) / before as f64 * 100.0;
    (percent * 10.0).round() / 10.0
}

/// Runs one binary to completion under the host's process-tree ownership, so stopping the tool
/// stops it, with its own time limit and a capped output. Answers whether it succeeded and what it
/// wrote to stderr.
pub(crate) async fn run_command(
    command: tokio::process::Command,
    timeout: Duration,
    what: &str,
) -> Result<(bool, String)> {
    let answer = tokio::time::timeout(timeout, crate::agent::process::output::run(command, MAX_OUTPUT))
        .await
        .with_context(|| format!("{what} didn't finish within {} seconds", timeout.as_secs()))?
        .map_err(|error| error.context(format!("running {what}")))?;
    Ok((answer["success"].as_bool().unwrap_or(false), answer["stderr"].as_str().unwrap_or_default().to_owned()))
}

/// A store with one bot whose workspace is a fresh folder, for the media tools' tests.
#[cfg(test)]
pub(crate) fn test_bot(name: &str) -> (std::sync::Arc<Hub>, PathBuf) {
    use crate::remote::identity::Identity;
    use crate::store::{BotConfig, Store};
    let dir = std::env::temp_dir().join(format!("codync-media-{name}-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let store = Store::open(Path::new(":memory:")).unwrap();
    let config: BotConfig = serde_json::from_value(serde_json::json!({
        "id": "bot", "name": "bot", "cwd": dir.to_string_lossy()
    }))
    .unwrap();
    store.save_bot(&config).unwrap();
    let hub = Hub::new(store, "media-test".into(), Identity::load_or_create(&dir).unwrap(), "test".into(), 0);
    (hub, dir)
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
        for (path, why) in [("../shot.png", "leave your workspace"), ("missing.png", "doesn't exist"), ("", "required")]
        {
            let error = workspace_file(&cwd, path, "the image").unwrap_err().to_string();
            assert!(error.contains(why), "{path}: {error}");
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_target_file_is_new_inside_the_workspace() {
        let dir = scratch_dir("targets");
        std::fs::write(dir.join("taken.mp4"), b"old").unwrap();
        let cwd = dir.to_string_lossy().into_owned();

        let generated = target_file(&cwd, None, "video", "mp4").unwrap();
        assert!(generated.starts_with(&dir));
        assert!(generated.to_string_lossy().contains("video-"));
        assert!(!generated.exists());

        let nested = target_file(&cwd, Some("clips/intro"), "video", "mp4").unwrap();
        assert!(nested.to_string_lossy().contains("intro"));
        std::fs::write(&nested, b"rendered").unwrap();
        assert!(target_file(&cwd, Some("clips/intro.mp4"), "video", "mp4").is_err(), "no overwriting");
        assert!(target_file(&cwd, Some("taken.mp4"), "video", "mp4").is_err(), "an existing file is refused");
        for (requested, why) in [("../outside.mp4", "leave your workspace"), ("clip.mov", "name a .mp4 file")] {
            let error = target_file(&cwd, Some(requested), "video", "mp4").unwrap_err().to_string();
            assert!(error.contains(why), "{requested}: {error}");
        }
        let outside_dir = scratch_dir("targets-outside");
        let outside = outside_dir.join("escape.mp4");
        let error = target_file(&cwd, Some(&outside.to_string_lossy()), "video", "mp4").unwrap_err().to_string();
        assert!(error.contains("leave your workspace"), "{error}");
        assert!(!outside.exists(), "an outside target is never created");
        std::fs::remove_dir_all(&outside_dir).unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
