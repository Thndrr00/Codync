//! Getting a plugin onto this computer: from a folder, an https archive or the local registry,
//! into quarantine, checked and hashed. Nothing is executed: files are read, copied and written.
//!
//! Quarantine is `~/.codync/plugins/<id>@<version>`. A staged plugin is listed in the registry with
//! `approved: false`; `approvePlugin` is the owner's review, and only approval installs anything.

use super::manifest::{self, Manifest};
use super::registry;
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};
use std::collections::BTreeMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Most files a plugin may bring.
pub const MAX_FILES: usize = 400;
/// Largest file a plugin may bring.
pub const MAX_FILE: u64 = 1024 * 1024;
/// Largest plugin once unpacked.
pub const MAX_TOTAL: u64 = 8 * 1024 * 1024;
/// Largest archive downloaded.
pub const MAX_DOWNLOAD: usize = 16 * 1024 * 1024;
const DOWNLOAD_TIMEOUT: Duration = Duration::from_mins(2);

/// What the registry names as the signature's maker: the host's own SHA-256, not an identity.
const SIGNED_BY: &str = "sha256";

/// A plugin sitting in quarantine, checked and hashed.
pub struct Staged {
    pub dir: PathBuf,
    pub manifest: Manifest,
    pub sha256: String,
    /// SHA-256 over the manifest and payload: integrity, not identity.
    pub signature: String,
    pub approved: bool,
}

impl Staged {
    /// What a client sees before it asks the owner to approve it.
    pub fn public(&self) -> Value {
        let mut value = manifest::public(&self.manifest);
        if let Some(object) = value.as_object_mut() {
            object.insert("sha256".into(), json!(self.sha256));
            object.insert("signature".into(), json!(self.signature));
            object.insert("signedBy".into(), json!(SIGNED_BY));
            object.insert("path".into(), json!(self.dir.to_string_lossy()));
            object.insert("installed".into(), json!(true));
            object.insert("approved".into(), json!(self.approved));
        }
        value
    }
}

/// Where a plugin comes from.
enum Source {
    Folder(PathBuf),
    Archive(String),
    Registry { id: String, version: Option<String> },
}

/// Copies, downloads or restores `source` into quarantine and records it, unapproved.
pub async fn stage(source: &str) -> Result<Staged> {
    match parse_source(source)? {
        Source::Folder(from) => stage_folder(&from),
        Source::Archive(url) => stage_archive(&url).await,
        Source::Registry { id, version } => restore(&id, version.as_deref()),
    }
}

/// A staged plugin, from its registry entry and its payload.
pub fn staged(id: &str, version: &str) -> Result<Staged> {
    let entry = registry::find(id, Some(version))?;
    ensure!(entry.installed, "{} isn't installed on this computer", entry.id);
    ensure!(!entry.revoked, "{id} {version} was revoked");
    let dir = entry.folder();
    let plugin = manifest::load(&dir).context("the quarantined plugin no longer checks out")?;
    let sha256 = digest(&dir)?;
    ensure!(sha256 == entry.sha256, "{id} {version} changed on disk since it was installed: install it again");
    let signature = signature_of(&dir, &sha256)?;
    ensure!(
        entry.signature.is_empty() || signature == entry.signature,
        "{id} {version} changed on disk since it was installed: install it again"
    );
    Ok(Staged { dir, manifest: plugin, sha256, signature, approved: entry.approved })
}

/// The owner's approval of a plugin they reviewed: what the client shows back. The folder is read
/// again and must still hold the payload that was installed; approval records its computed digest
/// and signature (integrity, not identity).
pub fn approve(id: &str, version: &str) -> Result<Value> {
    let held = registry::find(id, Some(version))?;
    ensure!(held.installed, "{} isn't installed on this computer", held.id);
    ensure!(!held.revoked, "{id} {version} was revoked");
    let dir = held.folder();
    let sha256 = digest(&dir).context("re-reading the plugin before approval")?;
    ensure!(
        !held.sha256.is_empty() && held.sha256 == sha256,
        "{id} {version} changed on disk since it was installed: install it again"
    );
    let signature = signature_of(&dir, &sha256)?;
    let entry = registry::update(move |all| {
        let Some(entry) = all.iter_mut().find(|entry| entry.id == id && entry.version == version) else {
            return Err(anyhow::anyhow!("this computer's registry has no plugin {id} {version}"));
        };
        ensure!(entry.installed, "{} isn't installed on this computer", entry.id);
        ensure!(!entry.revoked, "{id} {version} was revoked");
        ensure!(entry.sha256 == sha256, "{id} {version} changed on disk since it was installed: install it again");
        entry.approved = true;
        entry.sha256 = sha256.clone();
        entry.signature = signature.clone();
        entry.signed_by = SIGNED_BY.into();
        Ok(entry.clone())
    })?;
    Ok(entry.public())
}

/// Records the owner's identity signature, made with this computer's key when they approved the
/// plugin. Approval itself is already recorded; this only adds who (which computer) approved.
pub fn sign_owner(id: &str, version: &str, signature: &crate::signing::Signature) -> Result<Value> {
    let entry = registry::update(|all| {
        let Some(entry) = all.iter_mut().find(|entry| entry.id == id && entry.version == version) else {
            return Err(anyhow::anyhow!("this computer's registry has no plugin {id} {version}"));
        };
        ensure!(entry.approved, "{id} {version} is not approved");
        entry.owner_signature = signature.signature.clone();
        entry.owner_key_id = signature.key_id.clone();
        entry.owner_signed_at = Some(signature.signed_at);
        Ok(entry.clone())
    })?;
    Ok(entry.public())
}

/// Takes back approval: the plugin is neither used nor installable again at this version.
pub fn revoke(id: &str, version: Option<&str>) -> Result<Value> {
    Ok(registry::revoke(id, version)?.public())
}

/// Text of one file inside a plugin folder (its instructions, its routines, its team), never more
/// than 256 KB.
pub fn read_text(dir: &Path, relative: &str) -> Result<String> {
    let target = manifest::inside(dir, relative)?;
    let meta = std::fs::metadata(&target)?;
    ensure!(meta.len() <= 256 * 1024, "{relative} is larger than 256 KB");
    std::fs::read_to_string(&target).with_context(|| format!("reading {relative}"))
}

fn stage_folder(from: &Path) -> Result<Staged> {
    let plugin = manifest::load(from).with_context(|| format!("reading {}", from.display()))?;
    registry::ensure_not_revoked(&plugin.name, &plugin.version)?;
    let staging = staging_dir();
    let _ = std::fs::remove_dir_all(&staging);
    copy_tree(from, &staging).context("copying the plugin")?;
    manifest::load(&staging).context("the copied plugin doesn't check out")?;
    let sha256 = digest(&staging)?;
    let dir = super::folder(&plugin.name, &plugin.version);
    replace(&staging, &dir)?;
    record(&plugin, &dir, sha256, false)
}

async fn stage_archive(url: &str) -> Result<Staged> {
    let bytes = download(url).await?;
    let staging = staging_dir();
    let _ = std::fs::remove_dir_all(&staging);
    unpack(&bytes, url, &staging).context("unpacking the plugin")?;
    let plugin = manifest::load(&staging).context("the unpacked plugin doesn't check out")?;
    registry::ensure_not_revoked(&plugin.name, &plugin.version)?;
    let sha256 = digest(&staging)?;
    let dir = super::folder(&plugin.name, &plugin.version);
    replace(&staging, &dir)?;
    record(&plugin, &dir, sha256, false)
}

/// Re-reads a plugin this computer already has, keeping its approval when the payload is unchanged.
fn restore(id: &str, version: Option<&str>) -> Result<Staged> {
    let entry = registry::find(id, version)?;
    ensure!(!entry.revoked, "{id} was revoked: install a newer version instead");
    ensure!(entry.installed, "{id} isn't installed on this computer");
    let dir = entry.folder();
    let plugin = manifest::load(&dir).context("the quarantined plugin no longer checks out")?;
    let sha256 = digest(&dir)?;
    ensure!(entry.sha256.is_empty() || entry.sha256 == sha256, "{id} changed on disk since it was installed");
    record(&plugin, &dir, sha256, entry.approved)
}

/// Lists a staged plugin as installed. A payload that arrived from outside always starts unapproved,
/// even at a version that was approved before: an approval is about the files, not the name.
fn record(plugin: &Manifest, dir: &Path, sha256: String, approved: bool) -> Result<Staged> {
    let signature = signature_of(dir, &sha256)?;
    let entry = registry::Entry {
        id: plugin.name.clone(),
        version: plugin.version.clone(),
        title: manifest::title(plugin),
        kind: plugin.od.kind.as_str().to_owned(),
        sha256: sha256.clone(),
        signature: signature.clone(),
        signed_by: SIGNED_BY.to_owned(),
        owner_key_id: String::new(),
        owner_signature: String::new(),
        owner_signed_at: None,
        installed: true,
        approved,
        revoked: false,
    };
    registry::put(&entry)?;
    Ok(Staged { dir: dir.to_path_buf(), manifest: plugin.clone(), sha256, signature, approved })
}

fn parse_source(raw: &str) -> Result<Source> {
    let raw = raw.trim();
    ensure!(!raw.is_empty(), "`source` is required");
    if raw.starts_with("https://") {
        ensure!(is_archive(raw), "a plugin download is a .zip or .tar.gz file");
        return Ok(Source::Archive(raw.to_owned()));
    }
    ensure!(!raw.starts_with("http://"), "a plugin download uses https");
    let path = expand_home(raw);
    if path.is_dir() {
        return Ok(Source::Folder(path));
    }
    let (id, version) = split_id(raw);
    if let Ok(entry) = registry::find(id, version)
        && entry.installed
    {
        return Ok(Source::Registry { id: id.to_owned(), version: version.map(str::to_owned) });
    }
    bail!("there's no plugin folder at {raw}, and this computer's registry doesn't list it")
}

/// `~` at the front of a path the person typed.
fn expand_home(raw: &str) -> PathBuf {
    for prefix in ["~/", "~\\"] {
        if let Some(rest) = raw.strip_prefix(prefix)
            && let Some(home) = dirs::home_dir()
        {
            return home.join(rest);
        }
    }
    PathBuf::from(raw)
}

fn is_archive(url: &str) -> bool {
    let file = url.split(['?', '#']).next().unwrap_or(url).to_lowercase();
    [".zip", ".tar.gz", ".tgz"].iter().any(|ext| file.ends_with(ext))
}

/// `name` or `name@version`, as the registry writes it.
fn split_id(raw: &str) -> (&str, Option<&str>) {
    match raw.split_once('@') {
        Some((id, version)) if !version.is_empty() => (id, Some(version)),
        _ => (raw, None),
    }
}

/// Downloads under the egress policy (the person typed the address, so it may be their own network).
async fn download(url: &str) -> Result<Vec<u8>> {
    let response = crate::egress::get_following(crate::egress::Policy::UserChosen, url, DOWNLOAD_TIMEOUT)
        .await
        .with_context(|| format!("downloading {url}"))?;
    crate::egress::body(response, MAX_DOWNLOAD).await.context("reading the download")
}

/// Writes an archive's files under `dest`, dropping the one folder an archive zipped with its
/// folder adds. Paths that could escape, links, hidden entries and nested packages are left out.
fn unpack(bytes: &[u8], url: &str, dest: &Path) -> Result<()> {
    let file = url.split(['?', '#']).next().unwrap_or(url).to_lowercase();
    let files = if file.ends_with(".zip") {
        zip_files(bytes)?
    } else if file.ends_with(".tar.gz") || file.ends_with(".tgz") {
        tar_files(bytes)?
    } else {
        bail!("a plugin download is a .zip or .tar.gz file");
    };
    let files = below_root(files);
    ensure!(files.contains_key(manifest::FILE), "the archive has no {}", manifest::FILE);
    std::fs::create_dir_all(dest)?;
    for (relative, data) in files {
        let target = dest.join(&relative);
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&target, &data).with_context(|| format!("writing {relative}"))?;
    }
    Ok(())
}

fn zip_files(bytes: &[u8]) -> Result<BTreeMap<String, Vec<u8>>> {
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes)).context("this isn't a zip file")?;
    ensure!(archive.len() <= MAX_FILES * 4, "the archive has more than {} entries", MAX_FILES * 4);
    let mut files = BTreeMap::new();
    let mut budget = Budget::default();
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index)?;
        if entry.is_dir() || entry.is_symlink() {
            continue;
        }
        let Some(path) = entry.enclosed_name() else { continue };
        let Some(relative) = safe_path(&path.to_string_lossy()) else { continue };
        ensure!(entry.size() <= MAX_FILE, "{relative} is larger than 1 MB");
        budget.file(entry.size())?;
        let data = read_entry(&mut entry, &relative)?;
        files.insert(relative, data);
    }
    Ok(files)
}

fn tar_files(bytes: &[u8]) -> Result<BTreeMap<String, Vec<u8>>> {
    let decoder = flate2::read::GzDecoder::new(bytes);
    let mut archive = tar::Archive::new(decoder);
    let mut files = BTreeMap::new();
    let mut budget = Budget::default();
    for entry in archive.entries().context("this isn't a tar.gz file")? {
        let mut entry = entry?;
        if !entry.header().entry_type().is_file() {
            continue;
        }
        let path = entry.path()?.to_string_lossy().replace('\\', "/");
        let Some(relative) = safe_path(&path) else { continue };
        let size = entry.size();
        ensure!(size <= MAX_FILE, "{relative} is larger than 1 MB");
        budget.file(size)?;
        let data = read_entry(&mut entry, &relative)?;
        files.insert(relative, data);
    }
    Ok(files)
}

/// One entry's bytes, never past [`MAX_FILE`].
fn read_entry(entry: &mut impl Read, relative: &str) -> Result<Vec<u8>> {
    let mut data = Vec::new();
    entry.take(MAX_FILE + 1).read_to_end(&mut data)?;
    ensure!(data.len() as u64 <= MAX_FILE, "{relative} is larger than 1 MB");
    Ok(data)
}

/// A path inside an archive, or `None` for entries that could leave it or are never payload.
fn safe_path(raw: &str) -> Option<String> {
    let raw = raw.replace('\\', "/");
    if raw.starts_with('/') || raw.contains(':') {
        return None;
    }
    let parts: Vec<&str> = raw.split('/').filter(|part| !part.is_empty()).collect();
    if parts.is_empty() || parts.iter().any(|part| *part == "." || *part == ".." || part.starts_with('.')) {
        return None;
    }
    Some(parts.join("/"))
}

/// Drops the single folder an archive zipped with its folder adds (`plugin-x/open-design.json`).
fn below_root(files: BTreeMap<String, Vec<u8>>) -> BTreeMap<String, Vec<u8>> {
    if files.contains_key(manifest::FILE) {
        return files;
    }
    let mut roots: Vec<&str> = files.keys().filter_map(|path| path.split_once('/').map(|(root, _)| root)).collect();
    roots.sort_unstable();
    roots.dedup();
    let [root] = roots.as_slice() else { return files };
    let prefix = format!("{root}/");
    files
        .into_iter()
        .filter_map(|(path, data)| path.strip_prefix(&prefix).map(|rest| (rest.to_owned(), data)))
        .collect()
}

/// Files a payload may still bring, and how many bytes.
#[derive(Default)]
struct Budget {
    files: usize,
    bytes: u64,
}

impl Budget {
    fn file(&mut self, size: u64) -> Result<()> {
        self.files += 1;
        ensure!(self.files <= MAX_FILES, "a plugin brings at most {MAX_FILES} files");
        self.bytes = self.bytes.saturating_add(size);
        ensure!(self.bytes <= MAX_TOTAL, "a plugin is at most 8 MB once unpacked");
        Ok(())
    }
}

/// Copies a plugin folder: no link, no hidden entry, nothing larger than the limits.
pub fn copy_tree(from: &Path, to: &Path) -> Result<usize> {
    copy_dir(from, to, 0, &mut Budget::default())
}

fn copy_dir(from: &Path, to: &Path, depth: u8, budget: &mut Budget) -> Result<usize> {
    ensure!(depth <= 8, "a plugin folder is at most 8 levels deep");
    std::fs::create_dir_all(to)?;
    let mut copied = 0;
    for entry in std::fs::read_dir(from).with_context(|| format!("reading {}", from.display()))? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        // A link could point anywhere, and a hidden entry is a secret (`.env`) or a repository (`.git`).
        if name.starts_with('.') {
            continue;
        }
        let kind = entry.file_type()?;
        if kind.is_symlink() {
            continue;
        }
        let target = to.join(&name);
        if kind.is_dir() {
            copied += copy_dir(&entry.path(), &target, depth + 1, budget)?;
            continue;
        }
        ensure!(kind.is_file(), "{name} isn't a file or a folder");
        let size = entry.metadata()?.len();
        ensure!(size <= MAX_FILE, "{name} is larger than 1 MB");
        budget.file(size)?;
        std::fs::copy(entry.path(), &target).with_context(|| format!("copying {name}"))?;
        copied += 1;
    }
    Ok(copied)
}

/// SHA-256 over the manifest and the payload digest: the registry's `signature`. It proves the
/// bytes are the ones that were reviewed, not who made them.
fn signature_of(dir: &Path, payload: &str) -> Result<String> {
    let file = dir.join(manifest::FILE);
    let manifest = std::fs::read(&file).with_context(|| format!("reading {}", file.display()))?;
    let mut hash = Sha256::new();
    hash.update(b"codync-plugin-integrity-v1\0");
    hash.update((manifest.len() as u64).to_le_bytes());
    hash.update(&manifest);
    hash.update(payload.as_bytes());
    Ok(hex(&hash.finalize()))
}

/// SHA-256 over every file in `dir`, by path: the hash the registry keeps.
pub fn digest(dir: &Path) -> Result<String> {
    let mut files = Vec::new();
    list_files(dir, "", &mut files)?;
    files.sort();
    let mut hash = Sha256::new();
    for relative in files {
        let path = dir.join(&relative);
        let bytes = std::fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
        hash.update(relative.as_bytes());
        hash.update([0u8]);
        hash.update((bytes.len() as u64).to_le_bytes());
        hash.update(&bytes);
    }
    Ok(hex(&hash.finalize()))
}

fn list_files(dir: &Path, prefix: &str, out: &mut Vec<String>) -> Result<()> {
    for entry in std::fs::read_dir(dir).with_context(|| format!("reading {}", dir.display()))? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let relative = if prefix.is_empty() { name } else { format!("{prefix}/{name}") };
        let kind = entry.file_type()?;
        if kind.is_symlink() {
            continue;
        }
        if kind.is_dir() {
            list_files(&entry.path(), &relative, out)?;
        } else if kind.is_file() {
            out.push(relative);
        }
    }
    Ok(())
}

fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    bytes.iter().fold(String::with_capacity(64), |mut text, byte| {
        let _ = write!(text, "{byte:02x}");
        text
    })
}

fn staging_dir() -> PathBuf {
    super::root().join(format!(".staging-{}", uuid::Uuid::new_v4().simple()))
}

/// Moves a checked staging folder into quarantine, replacing an older payload of the same version.
fn replace(staging: &Path, dir: &Path) -> Result<()> {
    if let Some(parent) = dir.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let _ = std::fs::remove_dir_all(dir);
    std::fs::rename(staging, dir).with_context(|| format!("moving the plugin into {}", dir.display()))
}

#[cfg(test)]
#[path = "install_tests.rs"]
mod tests;
