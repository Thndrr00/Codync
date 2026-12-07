//! ComfyUI's first run: a plan of what the host would put on this computer, and the install itself.
//!
//! Two sources, both verified before anything is kept: a shallow `git clone` of the release tag whose
//! `HEAD` must equal the commit the release tag points at, or an archive the person (or a mirror) pins
//! with `COMFY_ARCHIVE_URL` and `COMFY_ARCHIVE_SHA256`. The archive path is the one that carries a
//! SHA-256; the git path carries the commit id git itself checks object by object.
//!
//! Nothing here installs Python packages unless the person asks: [`ComfyUI::install_dependencies`]
//! creates the checkout's `.venv` and runs `pip install -r requirements.txt` in it, which downloads
//! torch and is measured in gigabytes.

use super::ComfyUI;
use crate::LockExt;
use crate::hub::Hub;
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use tokio::process::Command;

/// Where ComfyUI publishes its releases; `COMFY_RELEASE_API` points a mirror (or a test) elsewhere.
const RELEASE_API: &str = "https://api.github.com/repos/Comfy-Org/ComfyUI/releases/latest";
/// A tag's commit, for the git clone's verification.
const TAG_API: &str = "https://api.github.com/repos/Comfy-Org/ComfyUI/git/ref/tags/";
const REPO: &str = "https://github.com/Comfy-Org/ComfyUI";
const CHECK_TIMEOUT: Duration = Duration::from_secs(20);
const CLONE_TIMEOUT: Duration = Duration::from_mins(10);
const DOWNLOAD_TIMEOUT: Duration = Duration::from_mins(10);
const MAX_RELEASE: usize = 2 * 1024 * 1024;
const MAX_DOWNLOAD: usize = 512 * 1024 * 1024;
const MAX_FILES: usize = 60_000;
const MAX_FILE: u64 = 64 * 1024 * 1024;
const MAX_UNPACKED: u64 = 1024 * 1024 * 1024;
/// `pip install -r requirements.txt` downloads torch: allow it to take a while.
const PIP_TIMEOUT: Duration = Duration::from_mins(45);

/// Where a first-run install is: checking the release, cloning or downloading, verifying, unpacking
/// it into place, and optionally installing its Python packages.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Phase {
    #[default]
    Idle,
    Checking,
    Cloning,
    Downloading,
    Verifying,
    Unpacking,
    Dependencies,
    Done,
    Failed,
}

impl Phase {
    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Checking => "checking",
            Self::Cloning => "cloning",
            Self::Downloading => "downloading",
            Self::Verifying => "verifying",
            Self::Unpacking => "unpacking",
            Self::Dependencies => "dependencies",
            Self::Done => "done",
            Self::Failed => "failed",
        }
    }
}

/// The last install: what it is doing, why it stopped, and the plan it followed.
#[derive(Default)]
pub(super) struct Bootstrap {
    pub(super) phase: Phase,
    pub(super) error: Option<String>,
    pub(super) plan: Option<Value>,
    pub(super) updated_at: Option<i64>,
}

/// One release as the plan reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Release {
    pub(super) tag: String,
    /// `0.47.0`, without its `v`.
    pub(super) version: String,
    /// The tag's commit, when the tag API answered.
    pub(super) commit: Option<String>,
    pub(super) source_tarball: Option<String>,
    pub(super) page: Option<String>,
}

/// How a first-run install gets the checkout.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Source {
    /// A shallow clone of the release tag, checked against its commit.
    Git { commit: String },
    /// A pinned archive, checked against its SHA-256.
    Archive { url: String, sha256: String },
}

impl Source {
    fn method(&self) -> &'static str {
        match self {
            Self::Git { .. } => "git",
            Self::Archive { .. } => "archive",
        }
    }

    fn checksum(&self) -> String {
        match self {
            Self::Git { commit } => format!("commit:{commit}"),
            Self::Archive { sha256, .. } => format!("sha256:{sha256}"),
        }
    }
}

impl ComfyUI {
    /// `comfyBootstrap {}`: what a first-run install would do here, without changing anything.
    pub async fn bootstrap_plan(&self) -> Result<Value> {
        let offline = tokio::time::timeout(CHECK_TIMEOUT, fetch_release()).await;
        let release = match offline {
            Ok(Ok(release)) => release,
            Ok(Err(error)) => {
                // A checkout can also be set up by hand; say why no download is offered.
                let mut value = self.bootstrap_view();
                value["available"] = json!(false);
                value["message"] = json!(format!("{error:#}"));
                return Ok(value);
            }
            Err(_) => {
                let mut value = self.bootstrap_view();
                value["available"] = json!(false);
                value["message"] = json!("ComfyUI's release list took too long to answer; try again.");
                return Ok(value);
            }
        };
        let commit = match release.commit.clone() {
            Some(commit) => Some(commit),
            None => tag_commit(&release.tag).await.ok(),
        };
        // The archive a mirror pins wins, so an offline computer never needs git.
        let pinned = pinned_archive();
        let source = match (&commit, pinned) {
            (_, Some((url, sha256))) => Some(Source::Archive { url, sha256 }),
            (Some(commit), None) => Some(Source::Git { commit: commit.clone() }),
            (None, None) => None,
        };
        let mut plan = self.bootstrap_view();
        plan["release"] = json!({
            "tag": release.tag,
            "version": release.version,
            "commit": commit,
            "page": release.page,
            "tarball": release.source_tarball,
        });
        let target = bootstrap_target();
        plan["target"] = json!(target.to_string_lossy());
        plan["defaultTarget"] = json!(target.to_string_lossy());
        match &source {
            Some(source) => {
                plan["available"] = json!(true);
                plan["method"] = json!(source.method());
                plan["checksum"] = json!(source.checksum());
                if matches!(source, Source::Git { .. }) {
                    plan["requiresGit"] = json!(true);
                }
            }
            None => {
                plan["available"] = json!(false);
                plan["message"] = json!(
                    "ComfyUI's release tag has no commit this host could verify, so the download isn't offered. Set COMFY_ARCHIVE_URL and COMFY_ARCHIVE_SHA256 to install a pinned archive, or choose a checkout you already have."
                );
            }
        }
        plan["checks"] = json!({
            "git": crate::agent::backends::which("git").is_some(),
            "python": super::python_name(),
        });
        plan["requirements"] = json!([
            "Git, unless COMFY_ARCHIVE_URL pins an archive",
            "Python 3.10 or newer, for ComfyUI and its packages",
        ]);
        Ok(plan)
    }

    /// `comfyBootstrapInstall {path?, installDependencies?}`: the download and checkout, verified and
    /// moved into place; Python packages only when asked.
    pub async fn bootstrap_install(
        self: &Arc<Self>,
        hub: &Arc<Hub>,
        path: Option<&str>,
        dependencies: bool,
    ) -> Result<Value> {
        let _maintenance = self.maintenance.lock().await;
        {
            let mut state = self.bootstrap.locked();
            state.phase = Phase::Checking;
            state.error = None;
        }
        self.broadcast();
        let plan = self.bootstrap_plan().await?;
        if plan["available"] != true {
            let message =
                plan["message"].as_str().unwrap_or("ComfyUI can't be downloaded on this computer.").to_owned();
            self.fail(&message);
            bail!(message);
        }
        let target = match path.map(str::trim).filter(|path| !path.is_empty()) {
            Some(path) => PathBuf::from(path),
            None => bootstrap_target(),
        };
        ensure!(
            !target.exists() || is_empty_folder(&target),
            "{} already has files; choose an empty folder",
            target.display()
        );
        let release = plan["release"].clone();
        let tag = release["tag"].as_str().context("the release plan has no tag")?.to_owned();
        let source = match plan["method"].as_str() {
            Some("archive") => {
                let (url, sha256) = pinned_archive().context("the pinned archive disappeared")?;
                Source::Archive { url, sha256 }
            }
            Some("git") => {
                Source::Git { commit: release["commit"].as_str().context("the release plan has no commit")?.to_owned() }
            }
            other => bail!("unknown ComfyUI source {other:?}"),
        };
        {
            let mut state = self.bootstrap.locked();
            state.plan = Some(plan.clone());
            state.phase = match source {
                Source::Git { .. } => Phase::Cloning,
                Source::Archive { .. } => Phase::Downloading,
            };
        }
        self.broadcast();
        let created = match self.fetch_and_place(&source, &tag, &target).await {
            Ok(created) => created,
            Err(error) => {
                self.fail(&format!("{error:#}"));
                return Err(error);
            }
        };
        self.settings.locked().path = Some(target.clone());
        if let Err(error) = self.persist(&hub.store) {
            self.fail(&format!("{error:#}"));
            return Err(error);
        }
        self.broadcast();
        if dependencies {
            if let Err(error) = self.install_dependencies(&target).await {
                self.fail(&format!("{error:#}"));
                return Err(error);
            }
        }
        {
            let mut state = self.bootstrap.locked();
            state.phase = Phase::Done;
            state.error = None;
            state.updated_at = Some(crate::store::now_ms());
        }
        self.broadcast();
        Ok(json!({
            "created": created,
            "plan": plan,
            "bootstrap": self.bootstrap_view(),
            "state": self.state(),
        }))
    }

    /// `comfyBootstrapDependencies {}`: the checkout's own `.venv` and its requirements.
    pub async fn install_dependencies(self: &Arc<Self>) -> Result<Value> {
        let path = self.settings.locked().path.clone().context(
            "ComfyUI doesn't know its install folder yet. Choose the folder that holds main.py in Settings → ComfyUI.",
        )?;
        super::check_install(&path)?;
        let requirements = path.join("requirements.txt");
        ensure!(requirements.is_file(), "This ComfyUI checkout has no requirements.txt to install.");
        {
            let mut state = self.bootstrap.locked();
            state.phase = Phase::Dependencies;
            state.error = None;
        }
        self.broadcast();
        match self.run_dependencies(&path).await {
            Ok(()) => {
                let mut state = self.bootstrap.locked();
                state.phase = Phase::Done;
                state.updated_at = Some(crate::store::now_ms());
                drop(state);
                self.broadcast();
                Ok(
                    json!({"installed": true, "python": super::python_for(&path)?.to_string_lossy(), "bootstrap": self.bootstrap_view()}),
                )
            }
            Err(error) => {
                self.fail(&format!("{error:#}"));
                Err(error)
            }
        }
    }

    /// The first-run install's last phase, error and plan, for the wizard and every client's card.
    pub fn bootstrap_view(&self) -> Value {
        let state = self.bootstrap.locked();
        json!({
            "phase": state.phase.name(),
            "error": state.error,
            "plan": state.plan,
            "updatedAt": state.updated_at,
        })
    }

    fn fail(&self, message: &str) {
        {
            let mut state = self.bootstrap.locked();
            state.phase = Phase::Failed;
            state.error = Some(message.to_owned());
            state.updated_at = Some(crate::store::now_ms());
        }
        self.broadcast();
    }

    /// The checkout, from git or the pinned archive, in a staging folder that only becomes the target
    /// once the source verified.
    async fn fetch_and_place(self: &Arc<Self>, source: &Source, tag: &str, target: &Path) -> Result<usize> {
        let parent = target.parent().context("the install folder has no parent")?;
        std::fs::create_dir_all(parent).with_context(|| format!("preparing {}", parent.display()))?;
        let staging = parent.join(format!(".comfyui-staging-{}", uuid::Uuid::new_v4()));
        let result = match source {
            Source::Git { commit } => self.clone_tag(tag, commit, &staging).await.map(|()| 0),
            Source::Archive { url, sha256 } => self.download_archive(url, sha256, &staging).await,
        };
        if let Err(error) = result {
            let _ = std::fs::remove_dir_all(&staging);
            return Err(error);
        }
        self.phase(Phase::Verifying);
        super::check_install(&staging).with_context(|| format!("{tag} isn't a ComfyUI checkout"))?;
        self.phase(Phase::Unpacking);
        let created = count_files(&staging);
        if target.exists() {
            std::fs::remove_dir(target).with_context(|| format!("replacing {}", target.display()))?;
        }
        std::fs::rename(&staging, target)
            .with_context(|| format!("putting ComfyUI in place at {}", target.display()))?;
        Ok(created)
    }

    /// A shallow clone of `tag`, whose `HEAD` must be `commit`.
    async fn clone_tag(&self, tag: &str, commit: &str, staging: &Path) -> Result<()> {
        let git = crate::agent::backends::which("git").context(
            "ComfyUI's download uses git, and this computer has no git. Install git, or pin an archive with COMFY_ARCHIVE_URL and COMFY_ARCHIVE_SHA256.",
        )?;
        let mut command = Command::new(git);
        command
            .args(["clone", "--depth", "1", "--branch", tag, "--config", "advice.detachedHead=false"])
            .arg(REPO)
            .arg(staging)
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped());
        let output = tokio::time::timeout(CLONE_TIMEOUT, command.output())
            .await
            .context("ComfyUI's download took too long; try again")?
            .context("starting git")?;
        ensure!(
            output.status.success(),
            "git couldn't download {tag}: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        );
        self.phase(Phase::Verifying);
        let head = Command::new("git")
            .args(["-C"])
            .arg(staging)
            .args(["rev-parse", "HEAD"])
            .output()
            .await
            .context("reading the checkout's commit")?;
        ensure!(head.status.success(), "git couldn't read the new checkout's commit");
        let found = String::from_utf8_lossy(&head.stdout).trim().to_owned();
        ensure!(
            found.eq_ignore_ascii_case(commit),
            "The {tag} checkout is at {found}, not the release's commit {commit}, so it wasn't kept."
        );
        Ok(())
    }

    /// The pinned archive, checked against its SHA-256 before anything is unpacked.
    async fn download_archive(self: &Arc<Self>, url: &str, sha256: &str, staging: &Path) -> Result<usize> {
        ensure!(url.starts_with("https://"), "the pinned ComfyUI archive isn't an https address");
        let response = crate::egress::get_following(crate::egress::Policy::Public, url, DOWNLOAD_TIMEOUT)
            .await
            .and_then(|response| response.error_for_status().map_err(anyhow::Error::from))
            .with_context(|| format!("downloading {url}"))?;
        let bytes = crate::egress::body(response, MAX_DOWNLOAD).await.context("reading the ComfyUI archive")?;
        self.phase(Phase::Verifying);
        ensure!(
            sha256_hex(&bytes).eq_ignore_ascii_case(sha256),
            "The ComfyUI archive doesn't match its SHA-256, so it wasn't kept."
        );
        let name = file_name(url);
        let files = unpack(&bytes, &name)?;
        ensure!(!files.is_empty(), "The ComfyUI archive has no files, so it wasn't kept.");
        std::fs::create_dir_all(staging).with_context(|| format!("preparing {}", staging.display()))?;
        write_files(&files, staging)?;
        Ok(files.len())
    }

    /// The checkout's `.venv` and `pip install -r requirements.txt`, from this computer's Python.
    async fn run_dependencies(&self, path: &Path) -> Result<()> {
        let python = super::python_for(path)?;
        let venv = path.join(".venv");
        let venv_python = super::venv_python(path);
        if !venv_python.is_file() {
            let created = tokio::time::timeout(
                Duration::from_mins(5),
                Command::new(&python).arg("-m").arg("venv").arg(&venv).output(),
            )
            .await
            .context("making ComfyUI's .venv took too long")?
            .with_context(|| format!("making {}", venv.display()))?;
            ensure!(
                created.status.success(),
                "Python couldn't make ComfyUI's .venv: {}",
                String::from_utf8_lossy(&created.stderr).trim()
            );
        }
        ensure!(venv_python.is_file(), "ComfyUI's .venv has no Python at {}", venv_python.display());
        let output = tokio::time::timeout(
            PIP_TIMEOUT,
            Command::new(&venv_python)
                .args(["-m", "pip", "install", "-r", "requirements.txt"])
                .current_dir(path)
                .env("PIP_DISABLE_PIP_VERSION_CHECK", "1")
                .output(),
        )
        .await
        .context("ComfyUI's packages took too long; run pip install again when you're ready")?
        .context("starting pip")?;
        ensure!(
            output.status.success(),
            "pip couldn't install ComfyUI's packages: {}",
            tail(&String::from_utf8_lossy(&output.stderr))
        );
        Ok(())
    }

    fn phase(&self, phase: Phase) {
        {
            let mut state = self.bootstrap.locked();
            state.phase = phase;
            state.updated_at = Some(crate::store::now_ms());
        }
        self.broadcast();
    }

    /// `comfyBootstrapCancel`/a new start: forgets a finished or failed install.
    pub fn forget_bootstrap(&self) {
        let mut state = self.bootstrap.locked();
        state.phase = Phase::Idle;
        state.error = None;
        state.plan = None;
        drop(state);
        self.broadcast();
    }
}

/// Where a first-run install goes: `~/.codync/comfyui/ComfyUI`.
pub(super) fn bootstrap_target() -> PathBuf {
    crate::service::data_dir().join("comfyui").join("ComfyUI")
}

/// A mirror's pinned archive, when one is configured.
pub(super) fn pinned_archive() -> Option<(String, String)> {
    let url = std::env::var("COMFY_ARCHIVE_URL").ok()?.trim().to_owned();
    let sha256 = std::env::var("COMFY_ARCHIVE_SHA256").ok()?.trim().to_owned();
    if url.is_empty() || sha256.len() != 64 || !sha256.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    Some((url, sha256))
}

/// The release the plan follows: `COMFY_RELEASE_API` first, ComfyUI's GitHub releases otherwise.
async fn fetch_release() -> Result<Release> {
    let url = std::env::var("COMFY_RELEASE_API")
        .ok()
        .map(|url| url.trim().to_owned())
        .filter(|url| !url.is_empty())
        .unwrap_or_else(|| RELEASE_API.to_owned());
    let client = crate::egress::client(crate::egress::Policy::Public, &url).await?;
    let response = client
        .get(url.as_str())
        .header(reqwest::header::USER_AGENT, user_agent())
        .header(reqwest::header::ACCEPT, "application/vnd.github+json")
        .timeout(CHECK_TIMEOUT)
        .send()
        .await
        .with_context(|| format!("asking {url} for ComfyUI's newest release"))?;
    let response = response.error_for_status().with_context(|| format!("asking {url} for ComfyUI's newest release"))?;
    let value = crate::egress::json(response, MAX_RELEASE).await.context("reading ComfyUI's release")?;
    release_of(&value).with_context(|| "ComfyUI's newest release has no tag to install")
}

fn release_of(value: &Value) -> Option<Release> {
    let tag = value["tag_name"].as_str().or_else(|| value["name"].as_str())?.trim().to_owned();
    let version = tag.trim_start_matches('v').to_owned();
    (!tag.is_empty()).then(|| Release {
        tag,
        version,
        commit: None,
        source_tarball: value["tarball_url"].as_str().map(str::to_owned),
        page: value["html_url"].as_str().map(str::to_owned),
    })
}

/// The commit a tag points at: the object itself, or the commit an annotated tag wraps.
async fn tag_commit(tag: &str) -> Result<String> {
    let url = tag_api(tag);
    let client = crate::egress::client(crate::egress::Policy::Public, &url).await?;
    let first = client
        .get(url.as_str())
        .header(reqwest::header::USER_AGENT, user_agent())
        .header(reqwest::header::ACCEPT, "application/vnd.github+json")
        .timeout(CHECK_TIMEOUT)
        .send()
        .await
        .with_context(|| format!("asking {url} for {tag}"))?
        .error_for_status()
        .with_context(|| format!("asking {url} for {tag}"))?;
    let value = crate::egress::json(first, MAX_RELEASE).await.context("reading the tag")?;
    commit_of(&value).with_context(|| format!("{tag} has no commit"))
}

fn tag_api(tag: &str) -> String {
    std::env::var("COMFY_TAG_API")
        .ok()
        .map(|base| format!("{}{tag}", base.trim_end_matches('/')))
        .filter(|url| !url.is_empty())
        .unwrap_or_else(|| format!("{TAG_API}{tag}"))
}

/// A tag ref's commit, following an annotated tag's own object once.
fn commit_of(value: &Value) -> Option<String> {
    let object = &value["object"];
    if object["type"] == "tag" {
        return None;
    }
    object["sha"].as_str().filter(|sha| is_commit(sha)).map(str::to_owned)
}

/// A full git object id.
fn is_commit(sha: &str) -> bool {
    sha.len() == 40 && sha.chars().all(|c| c.is_ascii_hexdigit())
}

fn user_agent() -> String {
    format!("codync-host/{}", env!("CARGO_PKG_VERSION"))
}

fn is_empty_folder(path: &Path) -> bool {
    path.is_dir() && std::fs::read_dir(path).is_ok_and(|mut entries| entries.next().is_none())
}

fn count_files(root: &Path) -> usize {
    let mut count = 0;
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            let Ok(kind) = entry.file_type() else { continue };
            if kind.is_dir() {
                stack.push(entry.path());
            } else if kind.is_file() {
                count += 1;
            }
        }
    }
    count
}

fn tail(stderr: &str) -> String {
    let text = stderr.replace(['\n', '\r'], " ");
    let joined = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut chars = joined.chars();
    let tail: String = chars.by_ref().rev().take(240).collect::<String>().chars().rev().collect();
    tail
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(64);
    for byte in Sha256::digest(bytes) {
        let _ = write!(out, "{byte:02x}");
    }
    out
}

/// The last path component of an address: the name an archive has on disk.
fn file_name(url: &str) -> String {
    url.split(['?', '#'])
        .next()
        .unwrap_or(url)
        .rsplit('/')
        .find(|name| !name.is_empty())
        .unwrap_or("comfyui-archive")
        .to_owned()
}

/// An archive's files by relative path: no links, nothing outside the folder, with size caps.
fn unpack(bytes: &[u8], archive_name: &str) -> Result<BTreeMap<String, Vec<u8>>> {
    let name = archive_name.to_ascii_lowercase();
    let files = if name.ends_with(".zip") {
        zip_files(bytes)?
    } else if name.ends_with(".tar.gz") || name.ends_with(".tgz") {
        tar_files(bytes)?
    } else {
        bail!("A ComfyUI archive is a .zip or .tar.gz file.");
    };
    Ok(below_root(files))
}

fn zip_files(bytes: &[u8]) -> Result<BTreeMap<String, Vec<u8>>> {
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes)).context("this isn't a zip file")?;
    ensure!(archive.len() <= MAX_FILES * 2, "the ComfyUI archive has more than {} entries", MAX_FILES * 2);
    let mut files = BTreeMap::new();
    let mut budget = Budget::default();
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index)?;
        let link = entry.is_symlink() || entry.unix_mode().is_some_and(|mode| mode & 0o170_000 == 0o120_000);
        if entry.is_dir() || link {
            continue;
        }
        let Some(path) = entry.enclosed_name() else { continue };
        let Some(relative) = safe_path(&path.to_string_lossy()) else { continue };
        ensure!(entry.size() <= MAX_FILE, "{relative} is larger than {} MB", MAX_FILE / (1024 * 1024));
        budget.add(entry.size())?;
        files.insert(relative, read_entry(&mut entry)?);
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
        ensure!(size <= MAX_FILE, "{relative} is larger than {} MB", MAX_FILE / (1024 * 1024));
        budget.add(size)?;
        files.insert(relative, read_entry(&mut entry)?);
    }
    Ok(files)
}

fn read_entry(entry: &mut impl Read) -> Result<Vec<u8>> {
    let mut data = Vec::new();
    entry.take(MAX_FILE + 1).read_to_end(&mut data)?;
    ensure!(data.len() as u64 <= MAX_FILE, "an archive file is larger than {} MB", MAX_FILE / (1024 * 1024));
    Ok(data)
}

/// A path inside an archive, or `None` for one that could leave it.
fn safe_path(raw: &str) -> Option<String> {
    let raw = raw.replace('\\', "/");
    if raw.starts_with('/') || raw.contains(':') {
        return None;
    }
    let parts: Vec<&str> = raw.split('/').filter(|part| !part.is_empty()).collect();
    if parts.is_empty() || parts.iter().any(|part| *part == "." || *part == "..") {
        return None;
    }
    Some(parts.join("/"))
}

/// Drops the one folder an archive zipped with its folder adds (`ComfyUI-main/main.py`).
fn below_root(files: BTreeMap<String, Vec<u8>>) -> BTreeMap<String, Vec<u8>> {
    if files.contains_key("main.py") {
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

fn write_files(files: &BTreeMap<String, Vec<u8>>, dest: &Path) -> Result<()> {
    for (relative, data) in files {
        let target = dest.join(relative);
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent).with_context(|| format!("preparing {}", parent.display()))?;
        }
        std::fs::write(&target, data).with_context(|| format!("writing {relative}"))?;
    }
    Ok(())
}

#[derive(Default)]
struct Budget {
    files: usize,
    bytes: u64,
}

impl Budget {
    fn add(&mut self, size: u64) -> Result<()> {
        self.files += 1;
        ensure!(self.files <= MAX_FILES, "the ComfyUI archive brings more than {MAX_FILES} files");
        self.bytes = self.bytes.saturating_add(size);
        ensure!(
            self.bytes <= MAX_UNPACKED,
            "the ComfyUI archive is larger than {} MB once unpacked",
            MAX_UNPACKED / (1024 * 1024)
        );
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_release_names_its_tag_and_version() {
        let release =
            release_of(&json!({"tag_name": "v0.47.0", "tarball_url": "https://x/t", "html_url": "https://x"})).unwrap();
        assert_eq!(release.tag, "v0.47.0");
        assert_eq!(release.version, "0.47.0");
        assert_eq!(release.commit, None, "the release list carries no commit; the tag API does");
    }

    #[test]
    fn a_tag_ref_gives_its_commit_and_an_annotated_tag_is_not_mistaken_for_one() {
        let commit = "4ff9e8438fef74e5953a852e9ce22b738f0c837a";
        assert_eq!(commit_of(&json!({"object": {"type": "commit", "sha": commit}})).as_deref(), Some(commit));
        assert_eq!(commit_of(&json!({"object": {"type": "tag", "sha": "abc"}})), None);
        assert_eq!(commit_of(&json!({"object": {"type": "commit", "sha": "not-a-sha"}})), None);
    }

    #[test]
    fn the_source_checksum_says_which_kind_it_is() {
        assert_eq!(Source::Git { commit: "a".repeat(40) }.checksum(), format!("commit:{}", "a".repeat(40)));
        assert_eq!(
            Source::Archive { url: "https://x".into(), sha256: "b".repeat(64) }.checksum(),
            format!("sha256:{}", "b".repeat(64))
        );
        assert_eq!(Source::Archive { url: "https://x".into(), sha256: "b".repeat(64) }.method(), "archive");
    }

    #[test]
    fn an_archive_with_one_outer_folder_is_unpacked_below_it() {
        let files = BTreeMap::from([
            ("ComfyUI-0.47/main.py".to_owned(), b"print()".to_vec()),
            ("ComfyUI-0.47/comfy/__init__.py".to_owned(), Vec::new()),
        ]);
        let below = below_root(files);
        assert!(below.contains_key("main.py"));
        assert!(below.contains_key("comfy/__init__.py"));
    }

    #[test]
    fn an_archive_that_already_holds_main_is_left_alone() {
        let files = BTreeMap::from([("main.py".to_owned(), Vec::new()), ("comfy/a.py".to_owned(), Vec::new())]);
        assert_eq!(below_root(files.clone()), files);
    }

    #[test]
    fn paths_that_leave_the_folder_are_refused() {
        assert_eq!(safe_path("comfy/util.py").as_deref(), Some("comfy/util.py"));
        assert_eq!(safe_path("../etc/passwd"), None);
        assert_eq!(safe_path("/etc/passwd"), None);
        assert_eq!(safe_path("C:/Windows/system32"), None);
    }

    #[test]
    fn a_digest_is_lowercase_hex() {
        assert_eq!(sha256_hex(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    }

    #[test]
    fn an_archive_name_is_read_from_its_address() {
        assert_eq!(file_name("https://x/ComfyUI-0.47.tar.gz?download=1"), "ComfyUI-0.47.tar.gz");
    }
}
