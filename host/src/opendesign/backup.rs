//! The studio's data folder, zipped before a managed update replaces its build (`H5`).
//!
//! The backup lives beside the data, not inside it, so a backup never backs itself up. Only files
//! under the folder are read, symlinks are skipped, and the zip is written under a temporary name
//! and renamed only when complete. A fresh studio without a data folder has nothing to save.

use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::fs::File;
use std::io::copy;
use std::path::{Path, PathBuf};

/// Backups kept beside the studio data; the oldest are removed after each successful one.
const KEEP: usize = 5;
/// A data folder past these limits is refused rather than silently truncated.
const MAX_FILES: usize = 50_000;
const MAX_BYTES: u64 = 2 * 1024 * 1024 * 1024;
/// At the data folder's root: the builds and downloads a backup never needs. They live under the
/// same folder as the data, so zipping them would make every backup as large as the studio itself.
const SKIP_AT_ROOT: [&str; 3] = ["versions", "downloads", "current"];

/// Zips this computer's studio data before `version` replaces the running build. `Ok(None)` when
/// there is no data folder yet.
pub(super) fn before_update(version: &str) -> Result<Option<PathBuf>> {
    write(Some(version))
}

/// Zips the studio data because the person asked (`backupOpenDesign`), without replacing a build.
/// The caller stops the studio first: its database must not be written while the zip reads it.
pub(super) fn now() -> Result<Option<PathBuf>> {
    write(None)
}

/// `openDesignBackups`: the zips kept beside the data folder, newest first, plus where they live.
/// A computer without backups answers with an empty list and one sentence, never an error.
pub(super) fn list() -> Value {
    match folder() {
        Ok(folder) => list_at(&folder),
        Err(error) => json!({"backups": [], "message": sentence(&error)}),
    }
}

/// The zips in one backups folder, newest first.
fn list_at(folder: &Path) -> Value {
    let mut backups: Vec<Value> = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_file()))
        .filter(|entry| {
            entry
                .path()
                .extension()
                .and_then(std::ffi::OsStr::to_str)
                .is_some_and(|extension| extension.eq_ignore_ascii_case("zip"))
        })
        .filter_map(|entry| {
            let path = entry.path();
            let meta = std::fs::metadata(&path).ok()?;
            Some(json!({
                "name": path.file_name()?.to_string_lossy(),
                "path": path.to_string_lossy(),
                "size": meta.len(),
                "createdAt": meta.modified().ok()
                    .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
                    .and_then(|age| u64::try_from(age.as_millis()).ok()),
            }))
        })
        .collect();
    backups.sort_by(|a, b| b["name"].as_str().cmp(&a["name"].as_str()));
    if backups.is_empty() {
        return json!({
            "backups": [],
            "path": folder.to_string_lossy(),
            "message": "No studio data has been backed up yet; Codync writes one before each managed update.",
        });
    }
    json!({"backups": backups, "path": folder.to_string_lossy()})
}

/// Zips the data folder under a temporary name and renames it only when complete. `version` names
/// the build a managed update is about to replace; `None` is the person's own backup.
fn write(version: Option<&str>) -> Result<Option<PathBuf>> {
    let data = super::data_folder();
    if !data.is_dir() {
        return Ok(None);
    }
    let folder = folder()?;
    std::fs::create_dir_all(&folder).with_context(|| format!("preparing {}", folder.display()))?;
    let suffix = version.map(safe).unwrap_or_else(|| "manual".to_owned());
    let path = folder.join(format!("{}-{suffix}.zip", crate::store::now_ms()));
    let partial = folder.join(format!(".partial-{}", uuid::Uuid::new_v4()));
    if let Err(error) = write_zip(&data, &partial) {
        let _ = std::fs::remove_file(&partial);
        return Err(error);
    }
    std::fs::rename(&partial, &path).with_context(|| format!("keeping {}", path.display()))?;
    prune(&folder)?;
    Ok(Some(path))
}

/// `<data>/../opendesign-backups`: beside the data, so a backup never backs itself up.
fn folder() -> Result<PathBuf> {
    let data = super::data_folder();
    let parent = data.parent().context("the studio data folder has no parent")?;
    Ok(parent.join("opendesign-backups"))
}

/// The one sentence a failed listing shows, without its error chain.
fn sentence(error: &anyhow::Error) -> String {
    format!("{error:#}")
}

/// One folder as a deflated zip. Every entry is read from under `root`; a symlink is never followed.
fn write_zip(root: &Path, dest: &Path) -> Result<()> {
    let file = File::create(dest).with_context(|| format!("creating {}", dest.display()))?;
    let mut zip = zip::ZipWriter::new(file);
    let options = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    let mut files = 0usize;
    let mut bytes = 0u64;
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).with_context(|| format!("reading {}", dir.display()))? {
            let entry = entry.with_context(|| format!("reading {}", dir.display()))?;
            let path = entry.path();
            if dir.as_path() == root && entry.file_name().to_str().is_some_and(|name| SKIP_AT_ROOT.contains(&name)) {
                continue;
            }
            let meta = std::fs::symlink_metadata(&path).with_context(|| format!("reading {}", path.display()))?;
            if meta.file_type().is_symlink() {
                continue;
            }
            if meta.is_dir() {
                stack.push(path);
                continue;
            }
            if !meta.is_file() {
                continue;
            }
            files += 1;
            ensure!(files <= MAX_FILES, "the studio data has more than {MAX_FILES} files, so it wasn't updated.");
            bytes = bytes.checked_add(meta.len()).context("the studio data is too large to back up")?;
            ensure!(bytes <= MAX_BYTES, "the studio data is larger than 2 GB, so it wasn't updated.");
            let name = path
                .strip_prefix(root)
                .with_context(|| format!("naming {}", path.display()))?
                .to_string_lossy()
                .replace('\\', "/");
            zip.start_file(name, options).with_context(|| format!("writing {}", path.display()))?;
            let mut input = File::open(&path).with_context(|| format!("opening {}", path.display()))?;
            copy(&mut input, &mut zip).with_context(|| format!("copying {}", path.display()))?;
        }
    }
    let file = zip.finish().context("finishing the studio backup")?;
    file.sync_all().context("flushing the studio backup")?;
    Ok(())
}

/// The five newest zips; an interrupted `.partial-` file is left for `before_update` to remove.
fn prune(folder: &Path) -> Result<()> {
    let mut backups: Vec<PathBuf> = std::fs::read_dir(folder)
        .with_context(|| format!("reading {}", folder.display()))?
        .filter_map(std::result::Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            path.extension()
                .and_then(std::ffi::OsStr::to_str)
                .is_some_and(|extension| extension.eq_ignore_ascii_case("zip"))
        })
        .collect();
    backups.sort_by(|a, b| b.file_name().cmp(&a.file_name()));
    for old in backups.into_iter().skip(KEEP) {
        let _ = std::fs::remove_file(old);
    }
    Ok(())
}

/// A version as one file-name segment.
fn safe(version: &str) -> String {
    let name: String =
        version.chars().map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '-' { c } else { '-' }).collect();
    if name.is_empty() { "build".to_owned() } else { name }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read as _;

    #[test]
    fn a_data_folder_becomes_a_zip_with_its_relative_files() {
        let root = std::env::temp_dir().join(format!("codync-opendesign-backup-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(root.join("projects/acme")).expect("data");
        std::fs::write(root.join("projects/acme/page.html"), "<h1>Acme</h1>").expect("page");
        std::fs::write(root.join("codync.sqlite"), b"sqlite").expect("database");
        // The installed builds live under the same folder: a backup keeps the data, not the builds.
        std::fs::create_dir_all(root.join("versions/0.27.0")).expect("build");
        std::fs::write(root.join("versions/0.27.0/package.json"), b"{}").expect("build file");
        let dest = root.with_extension("zip");
        write_zip(&root, &dest).expect("zip");
        let mut archive = zip::ZipArchive::new(File::open(&dest).expect("file")).expect("archive");
        let mut names: Vec<String> = (0..archive.len())
            .map(|at| {
                let entry = archive.by_index(at).expect("entry");
                entry.name().expect("name").into_owned()
            })
            .collect();
        names.sort();
        assert_eq!(names, ["codync.sqlite", "projects/acme/page.html"]);
        let mut page = String::new();
        archive.by_name("projects/acme/page.html").expect("page entry").read_to_string(&mut page).expect("read");
        assert_eq!(page, "<h1>Acme</h1>");
        let _ = std::fs::remove_dir_all(&root);
        let _ = std::fs::remove_file(&dest);
    }

    #[test]
    fn pruning_keeps_the_newest_five_and_leaves_a_partial_alone() {
        let folder = std::env::temp_dir().join(format!("codync-opendesign-prune-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&folder).expect("folder");
        for at in 0..7 {
            std::fs::write(folder.join(format!("000{at}-0.27.0.zip")), b"zip").expect("backup");
        }
        std::fs::write(folder.join(".partial-in-progress"), b"zip").expect("partial");
        prune(&folder).expect("prune");
        let mut names: Vec<String> = std::fs::read_dir(&folder)
            .expect("read")
            .map(|entry| entry.expect("entry").file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        assert_eq!(
            names,
            [
                ".partial-in-progress",
                "0002-0.27.0.zip",
                "0003-0.27.0.zip",
                "0004-0.27.0.zip",
                "0005-0.27.0.zip",
                "0006-0.27.0.zip"
            ]
        );
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_backup_list_is_newest_first_and_skips_partials() {
        let folder = std::env::temp_dir().join(format!("codync-opendesign-list-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&folder).expect("folder");
        std::fs::write(folder.join("0001-0.27.0.zip"), b"one").expect("first");
        std::fs::write(folder.join("0002-manual.zip"), b"second").expect("second");
        std::fs::write(folder.join(".partial-in-progress"), b"zip").expect("partial");
        let list = list_at(&folder);
        let backups = list["backups"].as_array().expect("list");
        assert_eq!(backups.len(), 2);
        assert_eq!(backups[0]["name"], "0002-manual.zip");
        assert_eq!(backups[1]["name"], "0001-0.27.0.zip");
        assert_eq!(backups[0]["size"].as_u64(), Some(6));
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn an_empty_backup_folder_explains_itself() {
        let folder = std::env::temp_dir().join(format!("codync-opendesign-empty-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&folder).expect("folder");
        let list = list_at(&folder);
        assert_eq!(list["backups"].as_array().map(Vec::len), Some(0));
        assert!(list["message"].as_str().is_some_and(|message| message.contains("No studio data")));
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_version_is_one_safe_file_segment() {
        assert_eq!(safe("0.27.2"), "0.27.2");
        assert_eq!(safe("../0.27/2"), "..-0.27-2");
        assert_eq!(safe(""), "build");
    }
}
