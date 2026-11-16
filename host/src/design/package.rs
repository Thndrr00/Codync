//! Design packages: a local `.zip` of HTML, SVG or a Penpot export unpacked into a bot's
//! workspace under `design-imports/<name>/`.
//!
//! The zip is validated before anything is written: only plain files below its root, at most 200
//! of them and 20 MB once unpacked, with one HTML, SVG or Penpot file to prove what it is. Paths
//! that would leave the folder, links, hidden files and nested archives are skipped and reported.

use crate::hub::Hub;
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::fs::File;
use std::io::Read as _;
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

pub const METHODS: &[&str] = &["importDesignPackage"];

/// A package at most this large on disk, and this large once unpacked.
const MAX_BYTES: u64 = 20 * 1024 * 1024;
const MAX_FILES: usize = 200;
/// The folder a package lands in, inside the bot's workspace.
const FOLDER: &str = "design-imports";

pub async fn call(hub: &Arc<Hub>, method: &str, b: &Value) -> Result<Value> {
    match method {
        "importDesignPackage" => import(hub, b).await,
        other => bail!("unknown design package method {other}"),
    }
}

/// `importDesignPackage {path, botId}`: the local zip at `path` (absolute, or relative to the bot's
/// workspace) unpacked under `design-imports/<name>/`, and the files it wrote.
async fn import(hub: &Arc<Hub>, b: &Value) -> Result<Value> {
    let path = b["path"].as_str().map(str::trim).filter(|path| !path.is_empty()).context("path is required")?;
    let bot = b["botId"]
        .as_str()
        .map(str::trim)
        .filter(|id| !id.is_empty())
        .context("botId is required: a design package unpacks into a bot's workspace")?;
    let row = hub.store.bot(bot)?.filter(|row| !row.deleted).context("unknown bot")?;
    ensure!(!row.config.is_group(), "a group has no workspace to import into");
    let workspace = PathBuf::from(&row.config.cwd);
    ensure!(workspace.is_dir(), "the bot's workspace folder is gone");
    let requested = path.to_owned();
    let imported = tokio::task::spawn_blocking(move || {
        let archive = source_path(&workspace, &requested)?;
        let name = package_name(&archive);
        unpack(&archive, &workspace.join(FOLDER), &name)
    })
    .await??;
    Ok(imported.into_json())
}

/// One unpacked package, ready to answer a client.
#[derive(Debug)]
struct Imported {
    name: String,
    dir: PathBuf,
    files: Vec<(String, u64)>,
    skipped: Vec<String>,
    bytes: u64,
}

impl Imported {
    fn into_json(self) -> Value {
        let count = self.files.len();
        let files: Vec<Value> =
            self.files.into_iter().map(|(path, bytes)| json!({"path": path, "bytes": bytes})).collect();
        json!({
            "name": self.name,
            "path": self.dir.display().to_string(),
            "count": count,
            "bytes": self.bytes,
            "files": files,
            "skipped": self.skipped,
        })
    }
}

/// The zip named by `requested`: absolute, or relative to the bot's workspace and never above it.
fn source_path(workspace: &Path, requested: &str) -> Result<PathBuf> {
    ensure!(requested.len() <= 1024, "path must be at most 1024 bytes");
    let relative = Path::new(requested);
    let candidate = if relative.is_absolute() { relative.to_path_buf() } else { workspace.join(relative) };
    let path = std::fs::canonicalize(&candidate).with_context(|| format!("opening {requested}"))?;
    if !relative.is_absolute() {
        let root = std::fs::canonicalize(workspace).context("opening the bot's workspace")?;
        ensure!(path.starts_with(&root), "path can't leave the bot's workspace");
    }
    ensure!(path.is_file(), "the design package path is not a file");
    ensure!(
        path.extension().is_some_and(|extension| extension.eq_ignore_ascii_case("zip")),
        "a design package is a .zip file"
    );
    let size = std::fs::metadata(&path)?.len();
    ensure!(size <= MAX_BYTES, "a design package can be at most 20 MB");
    Ok(path)
}

/// The archive's file name as a folder name: lowercase ASCII, words joined by one hyphen.
fn package_name(archive: &Path) -> String {
    let name = archive.file_stem().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
    slug(&name)
}

fn slug(name: &str) -> String {
    let mut slug = String::new();
    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
        } else if !slug.is_empty() && !slug.ends_with('-') {
            slug.push('-');
        }
        if slug.len() >= 48 {
            break;
        }
    }
    let slug = slug.trim_matches('-');
    if slug.is_empty() { "package".to_owned() } else { slug.to_owned() }
}

/// Reads the archive into memory first, so a bad package leaves nothing on disk.
fn unpack(archive: &Path, imports: &Path, name: &str) -> Result<Imported> {
    let (files, skipped) = read_entries(archive)?;
    let files = below_root(files);
    ensure!(files.keys().any(|path| is_design_file(path)), "the package has no HTML, SVG or Penpot files");
    std::fs::create_dir_all(imports).with_context(|| format!("creating {}", imports.display()))?;
    let dir = new_dir(imports, name)?;
    if let Err(error) = write_files(&files, &dir) {
        let _ = std::fs::remove_dir_all(&dir);
        return Err(error);
    }
    let bytes: u64 = files.values().map(|data| data.len() as u64).sum();
    let imported = Imported {
        name: dir.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default(),
        dir,
        files: files.into_iter().map(|(path, data)| (path, data.len() as u64)).collect(),
        skipped,
        bytes,
    };
    Ok(imported)
}

/// Every safe entry, keyed by its path below the archive's root, and the entries left out.
fn read_entries(archive: &Path) -> Result<(BTreeMap<String, Vec<u8>>, Vec<String>)> {
    let file = File::open(archive).with_context(|| format!("opening {}", archive.display()))?;
    let mut zip = zip::ZipArchive::new(file).context("this isn't a zip file")?;
    ensure!(zip.len() <= MAX_FILES * 4, "the package has more than {} entries", MAX_FILES * 4);
    let mut files = BTreeMap::new();
    let mut skipped = Vec::new();
    let mut total = 0u64;
    for index in 0..zip.len() {
        let mut entry = zip.by_index(index)?;
        if entry.is_dir() {
            continue;
        }
        let name = entry.name().map(|name| name.to_string()).unwrap_or_default();
        if is_noise(&name) {
            continue;
        }
        if entry.is_symlink() {
            skipped.push(name);
            continue;
        }
        let Some(path) = entry.enclosed_name() else {
            skipped.push(name);
            continue;
        };
        let Some(relative) = safe_entry(&path) else {
            skipped.push(name);
            continue;
        };
        if is_nested_archive(&relative) {
            skipped.push(name);
            continue;
        }
        ensure!(files.len() < MAX_FILES, "a design package can hold at most {MAX_FILES} files");
        ensure!(entry.size() <= MAX_BYTES, "{relative} is larger than 20 MB");
        let room = MAX_BYTES - total;
        let mut data = Vec::new();
        entry.take(room + 1).read_to_end(&mut data)?;
        ensure!(data.len() as u64 <= room, "the package holds more than 20 MB once unpacked");
        total += data.len() as u64;
        files.insert(relative, data);
    }
    Ok((files, skipped))
}

/// A path a package may write, or `None` for one that could leave the folder or is never payload.
fn safe_entry(path: &Path) -> Option<String> {
    let mut parts = Vec::new();
    for component in path.components() {
        match component {
            Component::Normal(part) => {
                let part = part.to_str()?;
                let lower = part.to_ascii_lowercase();
                if part.is_empty()
                    || part.starts_with('.')
                    || part.contains(':')
                    || part.contains('\\')
                    || lower == "node_modules"
                {
                    return None;
                }
                parts.push(part.to_owned());
            }
            Component::CurDir => {}
            _ => return None,
        }
    }
    (!parts.is_empty()).then(|| parts.join("/"))
}

/// Drops the one top-level folder an export zipped with its folder adds, when every file has it.
fn below_root(files: BTreeMap<String, Vec<u8>>) -> BTreeMap<String, Vec<u8>> {
    let mut root: Option<String> = None;
    let mut shared = true;
    for path in files.keys() {
        match path.split_once('/') {
            Some((first, rest)) if !rest.is_empty() => match &root {
                Some(current) if current == first => {}
                Some(_) => {
                    shared = false;
                    break;
                }
                None => root = Some(first.to_owned()),
            },
            _ => {
                shared = false;
                break;
            }
        }
    }
    if !shared {
        return files;
    }
    let Some(root) = root else { return files };
    let prefix = format!("{root}/");
    files
        .into_iter()
        .filter_map(|(path, data)| path.strip_prefix(&prefix).map(|path| (path.to_owned(), data)))
        .collect()
}

/// Writes every file below `dest`, making its folders.
fn write_files(files: &BTreeMap<String, Vec<u8>>, dest: &Path) -> Result<()> {
    for (relative, data) in files {
        let target = dest.join(relative);
        ensure!(target.starts_with(dest), "{relative} can't leave the import folder");
        let parent = target.parent().context("an imported file has no folder")?;
        std::fs::create_dir_all(parent).with_context(|| format!("creating {}", parent.display()))?;
        std::fs::write(&target, data).with_context(|| format!("writing {relative}"))?;
    }
    Ok(())
}

/// Creates `<name>`, or `<name>-2`… so a second import never replaces the first.
fn new_dir(imports: &Path, name: &str) -> Result<PathBuf> {
    for index in 1..=99 {
        let folder = if index == 1 { name.to_owned() } else { format!("{name}-{index}") };
        let candidate = imports.join(&folder);
        match std::fs::create_dir(&candidate) {
            Ok(()) => return Ok(candidate),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error).with_context(|| format!("creating {}", candidate.display())),
        }
    }
    bail!("there are already 99 imports named {name}; remove one first")
}

/// What a Mac's zip adds, left out without a word.
fn is_noise(path: &str) -> bool {
    path.starts_with("__MACOSX/") || path.rsplit('/').next() == Some(".DS_Store")
}

/// Secrets, links and nested packages are never written; the caller reports them as skipped.
fn is_nested_archive(path: &str) -> bool {
    let file = path.rsplit('/').next().unwrap_or_default().to_ascii_lowercase();
    [".zip", ".tar", ".gz", ".tgz", ".7z", ".rar"].iter().any(|extension| file.ends_with(extension))
}

/// Whether the package holds the kind of file it claims to: HTML, SVG or a Penpot export.
fn is_design_file(path: &str) -> bool {
    let extension = path.rsplit('.').next().unwrap_or_default().to_ascii_lowercase();
    match extension.as_str() {
        "html" | "htm" | "svg" | "penpot" => true,
        // A Penpot export is a zip of `manifest.json` and the pages beside it.
        "json" => path == "manifest.json" || path.starts_with("pages/") || path.contains("/pages/"),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write as _;

    fn temp(label: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("codync-design-package-{label}-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).expect("temp dir");
        dir
    }

    fn zip_with(dir: &Path, name: &str, entries: &[(&str, &[u8])]) -> PathBuf {
        let path = dir.join(name);
        let mut writer = zip::ZipWriter::new(File::create(&path).expect("zip"));
        let options = zip::write::SimpleFileOptions::default();
        for (entry, data) in entries {
            writer.start_file(*entry, options).expect("entry");
            writer.write_all(data).expect("bytes");
        }
        writer.finish().expect("finish");
        path
    }

    #[test]
    fn a_package_cannot_write_outside_its_folder() {
        let dir = temp("traversal");
        let archive = zip_with(
            &dir,
            "Acme Kit.zip",
            &[
                ("../escape.html", b"<html>escape</html>"),
                ("kit/index.html", b"<html>ok</html>"),
                ("__MACOSX/._index.html", b"x"),
                ("kit/.env", b"secret"),
            ],
        );
        let imports = dir.join("imports");
        let imported = unpack(&archive, &imports, &package_name(&archive)).expect("unpack");
        assert_eq!(imported.name, "acme-kit");
        let paths: Vec<&str> = imported.files.iter().map(|(path, _)| path.as_str()).collect();
        assert_eq!(paths, ["index.html"], "the root folder is dropped and secrets stay out");
        assert!(imports.join("acme-kit/index.html").is_file());
        assert!(!imports.join("acme-kit/.env").exists(), "hidden files stay out");
        assert!(!dir.join("escape.html").exists(), "nothing is written above the folder");
        assert!(!imports.join("escape.html").exists());
        assert!(imported.skipped.iter().any(|path| path.contains("escape.html")), "{:?}", imported.skipped);
        std::fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn a_package_over_the_file_cap_is_refused() {
        let dir = temp("cap");
        let path = dir.join("many.zip");
        let mut writer = zip::ZipWriter::new(File::create(&path).expect("zip"));
        let options = zip::write::SimpleFileOptions::default();
        for index in 0..=MAX_FILES {
            writer.start_file(format!("page-{index}.html"), options).expect("entry");
            writer.write_all(b"<html></html>").expect("bytes");
        }
        writer.finish().expect("finish");
        let imports = dir.join("imports");
        let error = unpack(&path, &imports, "many").expect_err("over the cap").to_string();
        assert!(error.contains(&MAX_FILES.to_string()), "{error}");
        assert!(!imports.join("many").exists(), "a refused package leaves nothing behind");
        std::fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn a_package_needs_a_design_file() {
        let dir = temp("files");
        let archive = zip_with(&dir, "notes.zip", &[("notes.txt", b"hello")]);
        let error = unpack(&archive, &dir.join("imports"), "notes").expect_err("no design file").to_string();
        assert!(error.contains("HTML"), "{error}");
        std::fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn names_are_slugs_and_never_escape() {
        assert_eq!(slug("Acme Kit!"), "acme-kit");
        assert_eq!(slug("***"), "package");
        assert!(!slug("../etc/passwd").contains('/'));
        assert!(safe_entry(Path::new("../escape.html")).is_none());
        assert!(safe_entry(Path::new("a/../../b.html")).is_none());
        assert_eq!(safe_entry(Path::new("kit/index.html")), Some("kit/index.html".into()));
    }
}
