//! Files sent with a message. A client uploads each file in chunks (the channel caps a
//! message at 1 MiB), then names the uploads in `send`; the agent gets their paths.

use crate::agent::workspace;
use crate::service;
use crate::store::BotConfig;
use anyhow::{Context as _, Result, bail};
use serde_json::{Value, json};
use std::io::Write as _;
use std::path::{Path, PathBuf};

/// Largest file accepted.
pub const MAX_FILE: u64 = 100 * 1024 * 1024;

/// Inside a personal workspace, so reading an upload needs no extra approval.
/// A group (no workspace) keeps its members' shared files in its data folder.
pub fn root(cfg: &BotConfig) -> PathBuf {
    if workspace::is_managed(cfg) {
        Path::new(&cfg.cwd).join("uploads")
    } else {
        service::data_dir().join("bots").join(&cfg.id).join("uploads")
    }
}

/// `uploads/<upload id>/`, the id checked so it can't leave the folder.
fn dir(root: &Path, upload: &str) -> Result<PathBuf> {
    uuid::Uuid::parse_str(upload).context("invalid upload id")?;
    Ok(root.join(upload.to_ascii_lowercase()))
}

/// The file's own name only: no folders, no hidden or empty names. The name is composed first
/// (OpenBot `triage-18962`): a Mac saves `café.png` decomposed, Linux compares names byte by byte,
/// and the agent writes the composed form back, so the file it named did not exist.
fn clean_name(name: &str) -> Result<String> {
    let name = name.rsplit(['/', '\\']).next().unwrap_or_default().trim();
    if name.is_empty() || name.starts_with('.') || name.len() > 200 {
        bail!("invalid file name");
    }
    Ok(icu_normalizer::ComposingNormalizerBorrowed::new_nfc().normalize(name).into_owned())
}

/// Appends one chunk at `offset`. A repeated chunk (a retry) is accepted as is.
/// Returns the attachment once `done`.
pub fn append(root: &Path, upload: &str, name: &str, offset: u64, data: &[u8], done: bool) -> Result<Option<Value>> {
    let dir = dir(root, upload)?;
    let path = dir.join(clean_name(name)?);
    std::fs::create_dir_all(&dir).context("creating the upload folder")?;
    let len = std::fs::metadata(&path).map_or(0, |m| m.len());
    let end = offset + data.len() as u64;
    if end > MAX_FILE {
        bail!("file is larger than {} MB", MAX_FILE / 1024 / 1024);
    }
    if offset == len {
        let mut file =
            std::fs::OpenOptions::new().create(true).append(true).open(&path).context("opening the upload")?;
        file.write_all(data).context("writing the upload")?;
    } else if end != len {
        bail!("upload out of order: at {len}, got {offset}");
    }
    Ok(done.then(|| json!({"id": upload, "name": path.file_name().map(|n| n.to_string_lossy()), "size": end})))
}

/// A finished upload: its path and chat metadata.
pub fn resolve(root: &Path, upload: &str) -> Result<(PathBuf, Value)> {
    let dir = dir(root, upload)?;
    let file = std::fs::read_dir(&dir)
        .context("unknown upload")?
        .filter_map(Result::ok)
        .find(|e| e.file_type().is_ok_and(|t| t.is_file()))
        .context("empty upload")?;
    let size = file.metadata().map_or(0, |m| m.len());
    let name = file.file_name().to_string_lossy().into_owned();
    Ok((file.path(), json!({"id": upload, "name": name, "size": size})))
}

/// Where a sent attachment (`{id, name}` chat metadata) lives: the composed name it is saved under,
/// or the name an upload saved before names were composed still has on disk (OpenBot `triage-18962`).
pub fn path_of(root: &Path, meta: &Value) -> Option<PathBuf> {
    let raw = meta["name"].as_str()?;
    let folder = dir(root, meta["id"].as_str()?).ok()?;
    let composed = folder.join(clean_name(raw).ok()?);
    let stored = folder.join(raw.rsplit(['/', '\\']).next().unwrap_or_default());
    if composed.is_file() || !stored.is_file() {
        return Some(composed);
    }
    Some(stored)
}

/// Up to `len` bytes of a finished upload from `offset`, and its full size.
pub fn read(root: &Path, upload: &str, offset: u64, len: usize) -> Result<(Vec<u8>, u64)> {
    use std::io::{Read as _, Seek as _, SeekFrom};
    let (path, _) = resolve(root, upload)?;
    let mut file = std::fs::File::open(&path).context("opening the upload")?;
    let size = file.metadata().context("reading the upload")?.len();
    file.seek(SeekFrom::Start(offset)).context("reading the upload")?;
    let mut data = Vec::with_capacity(len);
    file.take(len as u64).read_to_end(&mut data).context("reading the upload")?;
    Ok((data, size))
}

/// Deletes an upload and its folder.
pub fn remove(root: &Path, upload: &str) -> Result<()> {
    std::fs::remove_dir_all(dir(root, upload)?).context("deleting the upload")
}

/// What the agent reads after the message text.
pub fn prompt_suffix(paths: &[PathBuf]) -> String {
    let list: Vec<String> = paths.iter().map(|p| format!("- {}", p.display())).collect();
    format!("\n\n[Attached files — read them from these paths]\n{}", list.join("\n"))
}

/// What the agent reads when an attached file is no longer on the disk (a server restart that lost
/// it, or a file the person took away). The person has to attach it again (openbot 0.85.0, #21203).
pub fn missing_suffix(names: &[String]) -> String {
    let list: Vec<String> = names.iter().map(|name| format!("- {name}")).collect();
    format!(
        "\n\n[Attached files that are no longer available — ask the person to attach them again]\n{}",
        list.join("\n")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removing_an_upload_stays_inside_the_folder() {
        let root = std::env::temp_dir().join(format!("codync-uploads-{}", uuid::Uuid::new_v4()));
        let upload = uuid::Uuid::new_v4().to_string();
        append(&root, &upload, "a.txt", 0, b"hi", true).expect("upload");
        assert!(remove(&root, "../other").is_err());
        remove(&root, &upload).expect("remove");
        assert!(resolve(&root, &upload).is_err());
        std::fs::remove_dir_all(&root).expect("clean up");
    }

    #[test]
    fn names_stay_inside_the_folder() {
        assert_eq!(clean_name("../../etc/passwd").expect("last component"), "passwd");
        assert_eq!(clean_name("C:\\x\\photo.jpg").expect("last component"), "photo.jpg");
        assert!(clean_name("..").is_err());
        assert!(clean_name(".ssh").is_err());
        assert!(clean_name("dir/").is_err());
    }

    #[test]
    fn vowel_tone_and_accent_marks_keep_their_original_names() {
        // OpenBot 0.70.0: combining marks are safe in file names. Only separators, hidden names and
        // an overlong name are refused; a mark is never replaced with "-".
        for name in ["ชุดคำถาม.docx", "प्रश्नपत्रिका.pdf", "كِتاب.docx"]
        {
            assert_eq!(clean_name(name).expect("a name with vowel, tone or accent marks"), name);
        }
        // A decomposed accent keeps its letter: composition only joins the mark to it.
        assert_eq!(clean_name("cafe\u{0301}.txt").expect("an accent"), "caf\u{e9}.txt");
    }

    #[test]
    fn a_decomposed_name_is_saved_composed() {
        // OpenBot triage-18962: a Mac saves "café" decomposed, the agent writes it composed.
        let decomposed = "Captura de Tela 2026-11-29 a\u{0300}s 02.49.12.png";
        assert_eq!(
            clean_name(decomposed).expect("an accented name"),
            "Captura de Tela 2026-11-29 \u{e0}s 02.49.12.png"
        );
        let root = std::env::temp_dir().join(format!("codync-uploads-{}", uuid::Uuid::new_v4()));
        let id = uuid::Uuid::new_v4().to_string();
        let done = append(&root, &id, decomposed, 0, b"png", true).expect("upload").expect("done");
        let (path, _) = resolve(&root, &id).expect("resolve");
        let composed = path.with_file_name("Captura de Tela 2026-11-29 \u{e0}s 02.49.12.png");
        assert_eq!(path, composed, "the file is written composed");
        assert_eq!(path_of(&root, &done), Some(path.clone()), "the chat names the file it saved");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn an_upload_saved_before_names_were_composed_keeps_its_file() {
        // Old uploads keep the bytes on disk; the chat must still find them.
        let root = std::env::temp_dir().join(format!("codync-uploads-{}", uuid::Uuid::new_v4()));
        let id = uuid::Uuid::new_v4().to_string();
        let decomposed = "cafe\u{0301}.txt";
        let dir = dir(&root, &id).expect("a valid id");
        std::fs::create_dir_all(&dir).expect("folder");
        std::fs::write(dir.join(decomposed), b"old").expect("the old name on disk");
        let meta = json!({"id": id, "name": decomposed});
        let found = path_of(&root, &meta).expect("a path");
        assert!(found.is_file(), "the file saved under the old name is found");
        assert_eq!(std::fs::read_to_string(&found).expect("read"), "old");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn chunks_append_and_retries_are_idempotent() {
        let root = std::env::temp_dir().join(format!("codync-uploads-{}", uuid::Uuid::new_v4()));
        let root = root.as_path();
        let id = uuid::Uuid::new_v4().to_string();
        assert!(dir(root, "../x").is_err());
        assert!(append(root, &id, "a.txt", 0, b"hello ", false).expect("first").is_none());
        assert!(append(root, &id, "a.txt", 0, b"hello ", false).is_ok(), "retry of the first chunk");
        assert!(append(root, &id, "a.txt", 3, b"xx", false).is_err(), "out of order");
        let done = append(root, &id, "a.txt", 6, b"world", true).expect("last").expect("done");
        assert_eq!(done["size"], 11);
        let (path, meta) = resolve(root, &id).expect("resolve");
        assert_eq!(std::fs::read_to_string(&path).expect("read"), "hello world");
        assert_eq!(meta["name"], "a.txt");
        assert_eq!(read(root, &id, 6, 100).expect("read"), (b"world".to_vec(), 11));
        assert!(path.starts_with(root));
        assert_eq!(path_of(root, &done), Some(path));
        let _ = std::fs::remove_dir_all(root);
    }
}
