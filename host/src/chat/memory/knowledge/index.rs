//! Reading a pack's source into its index: the text files of a folder (or one file), within fixed limits, without
//! following links or entering hidden and build folders. What is left out is listed with the reason.

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// The most files one pack indexes.
pub const FILES_MAX: usize = 400;
/// The largest file indexed.
pub const FILE_BYTES_MAX: u64 = 1024 * 1024;
/// The most text one pack holds.
pub const TOTAL_BYTES_MAX: u64 = 20 * 1024 * 1024;
const DEPTH_MAX: usize = 8;
/// Folders that hold tools' output or dependencies, not knowledge.
const SKIPPED_DIRS: [&str; 6] = ["node_modules", "target", "build", "dist", "__pycache__", "vendor"];
/// Formats that aren't text; read their text export instead.
const BINARY: [&str; 20] = [
    "png", "jpg", "jpeg", "gif", "webp", "heic", "ico", "pdf", "zip", "gz", "tar", "7z", "mp3", "mp4", "mov", "wav",
    "exe", "dll", "so", "dylib",
];

/// One file of a pack, as the bot reads it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Doc {
    /// Relative to the pack's root, with `/`.
    pub path: String,
    pub lines: Vec<String>,
}

pub struct Built {
    pub docs: Vec<Doc>,
    pub signature: String,
    pub skipped: Vec<String>,
}

/// The source a person typed, checked: an absolute, existing folder or file, outside Codync's own data. The path
/// is kept as typed (made absolute), so Windows paths don't gain the extended-length prefix.
pub fn source(path: &str) -> Result<PathBuf> {
    let path = Path::new(path.trim());
    if !path.is_absolute() {
        bail!("Give the folder or document's full path.");
    }
    let real = path.canonicalize().with_context(|| format!("{} doesn't exist or can't be read.", path.display()))?;
    let data = crate::service::data_dir();
    if data.canonicalize().is_ok_and(|data| real.starts_with(&data)) {
        bail!("A folder holding Codync's own data can't be a knowledge pack.");
    }
    if !real.is_dir() && !real.is_file() {
        bail!("{} is neither a folder nor a file.", path.display());
    }
    Ok(std::path::absolute(path)?)
}

/// Every candidate file under `root` (or `root` itself), sorted, with what was left out on the way.
fn walk(root: &Path) -> Result<(Vec<Found>, Vec<String>)> {
    let meta = std::fs::metadata(root).with_context(|| format!("Couldn't read {}.", root.display()))?;
    if meta.is_file() {
        let name = root.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        return Ok((vec![(name, root.to_path_buf(), meta)], Vec::new()));
    }
    let (mut files, mut skipped) = (Vec::new(), Vec::new());
    let data = crate::service::data_dir().canonicalize().ok();
    let mut stack = vec![(root.to_path_buf(), 0usize)];
    while let Some((dir, depth)) = stack.pop() {
        let mut entries: Vec<_> = std::fs::read_dir(&dir)
            .with_context(|| format!("Couldn't list {}.", dir.display()))?
            .filter_map(std::result::Result::ok)
            .collect();
        entries.sort_by_key(std::fs::DirEntry::file_name);
        for entry in entries.into_iter().rev() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let path = entry.path();
            let rel = path.strip_prefix(root).unwrap_or(&path).to_string_lossy().replace('\\', "/");
            if data.as_ref().is_some_and(|data| path.starts_with(data)) {
                skipped.push(format!("{rel}: inside Codync's data"));
                continue;
            }
            let Ok(meta) = std::fs::symlink_metadata(&path) else {
                skipped.push(format!("{rel}: unreadable"));
                continue;
            };
            if name.starts_with('.') || meta.file_type().is_symlink() {
                continue;
            }
            if meta.is_dir() {
                if SKIPPED_DIRS.contains(&name.as_str()) {
                    skipped.push(format!("{rel}/: build or dependency folder"));
                } else if depth + 1 >= DEPTH_MAX {
                    skipped.push(format!("{rel}/: deeper than {DEPTH_MAX} folders"));
                } else {
                    stack.push((path, depth + 1));
                }
            } else if meta.is_file() {
                files.push((rel, path, meta));
            }
        }
    }
    files.sort_by(|a, b| a.0.cmp(&b.0));
    Ok((files, skipped))
}

/// What the source looks like now (names, sizes and modification times), to tell whether it changed.
pub fn signature(root: &Path) -> Result<String> {
    Ok(listing(&walk(root)?.0))
}

type Found = (String, PathBuf, std::fs::Metadata);

fn listing(files: &[Found]) -> String {
    let mut listing = String::new();
    for (rel, _, meta) in files {
        let mtime = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map_or(0, |d| d.as_millis());
        let _ = writeln!(listing, "{rel}\t{}\t{mtime}", meta.len());
    }
    codync_mem::files::hash(&listing)
}

pub fn build(root: &Path) -> Result<Built> {
    let (files, mut skipped) = walk(root)?;
    let signature = listing(&files);
    let (mut docs, mut total) = (Vec::new(), 0u64);
    for (rel, path, meta) in files {
        let extension = path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
        if BINARY.contains(&extension.as_str()) {
            skipped.push(format!("{rel}: .{extension} isn't text; attach a text export of it"));
        } else if meta.len() > FILE_BYTES_MAX {
            skipped.push(format!("{rel}: over {} KB", FILE_BYTES_MAX / 1024));
        } else if docs.len() >= FILES_MAX {
            skipped.push(format!("{rel}: past the {FILES_MAX}-file limit"));
        } else if total + meta.len() > TOTAL_BYTES_MAX {
            skipped.push(format!("{rel}: past the {} MB limit", TOTAL_BYTES_MAX / 1024 / 1024));
        } else {
            match text(&path) {
                Some(content) => {
                    total += meta.len();
                    docs.push(Doc { path: rel, lines: content.lines().map(str::to_owned).collect() });
                }
                None => skipped.push(format!("{rel}: not UTF-8 text")),
            }
        }
    }
    if docs.is_empty() {
        bail!("{} has no text files to index.", root.display());
    }
    Ok(Built { docs, signature, skipped })
}

fn text(path: &Path) -> Option<String> {
    let bytes = std::fs::read(path).ok()?;
    if bytes.iter().take(8192).any(|b| *b == 0) {
        return None;
    }
    String::from_utf8(bytes).ok()
}
