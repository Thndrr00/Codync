//! `OpenDesign`'s managed engine update: the channel and minor pin the person chose
//! (`openDesignUpdatePolicy`), a check against `OpenDesign`'s GitHub releases
//! (`openDesignUpdateCheck`) and an install that verifies, unpacks, smoke-tests and only then
//! switches `current` (`openDesignUpdateApply`). A build that fails anywhere never replaces the one
//! that was running.
//!
//! The release list comes from `OD_RELEASE_API`, else `OpenDesign`'s GitHub releases. Both requests
//! are fixed first-party addresses, so they go through [`crate::egress`] with `Policy::Public`: no
//! loopback, no LAN, https only. Nothing is read from the network at host start except when the
//! automatic update is on and due.

use super::{
    OpenDesign, current_link, entry_point, free_port, health, install_dir, node_binary, package_version, remove_path,
    switch_current, token, version_dir, versions_root,
};
use crate::LockExt as _;
use crate::agent::process::Process;
use crate::hub::Hub;
use crate::store::Store;
use anyhow::{Context, Result, anyhow, bail, ensure};
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use tokio::process::Command;

/// Where `OpenDesign` publishes its releases; `OD_RELEASE_API` points a mirror (or a test) elsewhere.
const RELEASE_API: &str = "https://api.github.com/repos/nexu-io/open-design/releases";
/// The policy lives here, as JSON: `{"channel": "stable", "minorPin": "0.13", "auto": true}`.
const KV_POLICY: &str = "opendesign.update";
/// Downloads are kept for a retry: `~/.codync/opendesign/downloads/<version>/<asset>`.
const DOWNLOADS_PATH: &str = ".codync/opendesign/downloads";

const CHECK_TIMEOUT: Duration = Duration::from_secs(10);
const DOWNLOAD_TIMEOUT: Duration = Duration::from_mins(5);
/// A candidate build answers its health check (or doesn't) within this.
const SMOKE_TIMEOUT: Duration = Duration::from_mins(1);

const MAX_RELEASE_LIST: usize = 4 * 1024 * 1024;
const MAX_CHECKSUMS: usize = 256 * 1024;
const MAX_DOWNLOAD: usize = 256 * 1024 * 1024;
const MAX_FILES: usize = 20_000;
const MAX_FILE: u64 = 32 * 1024 * 1024;
const MAX_UNPACKED: u64 = 512 * 1024 * 1024;

const DAY: Duration = Duration::from_hours(24);
/// The automatic update waits a minute after the host starts, then looks at the policy every 10
/// minutes so turning `auto` on doesn't wait for the next day.
const AUTO_START: Duration = Duration::from_mins(1);
const AUTO_POLL: Duration = Duration::from_mins(10);

/// Which releases a person accepts: only finals on `stable`, finals and pre-releases on `prerelease`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Channel {
    #[default]
    Stable,
    Prerelease,
}

impl Channel {
    fn name(self) -> &'static str {
        match self {
            Self::Stable => "stable",
            Self::Prerelease => "prerelease",
        }
    }

    fn parse(raw: &str) -> Result<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "stable" => Ok(Self::Stable),
            "prerelease" | "pre-release" => Ok(Self::Prerelease),
            other => bail!("`channel` is stable or prerelease, not {other}"),
        }
    }

    fn accepts(self, release: &Release) -> bool {
        match self {
            Self::Stable => !release.prerelease,
            Self::Prerelease => true,
        }
    }
}

/// What the updater may install: a channel, an optional `major.minor` pin and whether it runs by
/// itself once a day.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Policy {
    channel: Channel,
    /// `major.minor` the updater stays on; `None` follows the channel wherever it goes.
    minor_pin: Option<String>,
    auto: bool,
}

impl Default for Policy {
    fn default() -> Self {
        Self { channel: Channel::Stable, minor_pin: None, auto: true }
    }
}

/// Where an install is: checked, downloading, verifying, unpacking, smoke-testing or switching.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Phase {
    #[default]
    Idle,
    Checking,
    Downloading,
    Verifying,
    Unpacking,
    BackingUp,
    Testing,
    Switching,
    Done,
    Failed,
}

impl Phase {
    fn name(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Checking => "checking",
            Self::Downloading => "downloading",
            Self::Verifying => "verifying",
            Self::Unpacking => "unpacking",
            Self::BackingUp => "backingUp",
            Self::Testing => "testing",
            Self::Switching => "switching",
            Self::Done => "done",
            Self::Failed => "failed",
        }
    }
}

/// The updater's whole state: the policy and what the last check and install found. The installed
/// version isn't kept here; it's read from the build the host runs, so a rollback shows at once.
#[derive(Default)]
pub(crate) struct Updater {
    pub(crate) policy: Policy,
    latest: Option<String>,
    notes: Option<String>,
    /// The asset a check found: `{name, url, size, checksum}`.
    asset: Option<Value>,
    phase: Phase,
    error: Option<String>,
    checked_at: Option<i64>,
}

impl Updater {
    /// The updater as the saved policy leaves it; a fresh host has checked nothing yet.
    pub(crate) fn load(store: &Store) -> Self {
        Self { policy: load_policy(store), ..Self::default() }
    }

    /// What `openDesignUpdatePolicy`, `openDesignUpdateCheck` and the `update` event report.
    fn view(&self, installed: Option<&str>) -> Value {
        json!({
            "channel": self.policy.channel.name(),
            "minorPin": self.policy.minor_pin.clone(),
            "auto": self.policy.auto,
            "installed": installed,
            "latest": self.latest.clone(),
            "available": available(installed, self.latest.as_deref()),
            "notes": self.notes.clone(),
            "asset": self.asset.clone(),
            "phase": self.phase.name(),
            "error": self.error.clone(),
            "checkedAt": self.checked_at,
        })
    }
}

/// One release as the updater reads it, from GitHub's JSON.
#[derive(Clone, Debug)]
pub(crate) struct Release {
    /// Normalized semver (`0.13.0`), never with a leading `v`.
    version: String,
    prerelease: bool,
    notes: String,
    assets: Vec<Asset>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Asset {
    name: String,
    url: String,
    size: u64,
}

/// What an install needs from a release: the daemon archive and the checksum that must match it.
#[derive(Debug)]
struct Plan {
    version: String,
    asset: Asset,
    checksum: String,
}

impl OpenDesign {
    /// `openDesignUpdatePolicy {}`: the channel, pin, automatic switch and the last check.
    pub fn update_policy(&self) -> Value {
        self.update_view()
    }

    /// `setOpenDesignUpdatePolicy {channel?, minorPin?, auto?}`: only the keys given change.
    pub fn set_update_policy(&self, store: &Store, b: &Value) -> Result<Value> {
        let mut policy = self.update.locked().policy.clone();
        if let Some(channel) = b.get("channel") {
            policy.channel = Channel::parse(channel.as_str().context("`channel` must be a string")?)?;
        }
        if let Some(pin) = b.get("minorPin") {
            policy.minor_pin = match pin.as_str().map(str::trim).filter(|pin| !pin.is_empty()) {
                Some(pin) => Some(parse_pin(pin)?),
                None => None,
            };
        }
        if let Some(auto) = b.get("auto") {
            policy.auto = auto.as_bool().context("`auto` must be a boolean")?;
        }
        save_policy(store, &policy)?;
        self.update.locked().policy = policy;
        self.broadcast();
        Ok(self.update_view())
    }

    /// `openDesignUpdateCheck {}`: reads `OpenDesign`'s releases, picks the newest one this policy
    /// accepts and reports it, with the asset and notes the card shows. Nothing is downloaded.
    pub async fn update_check(self: &Arc<Self>, _hub: &Arc<Hub>) -> Result<Value> {
        let _one_at_a_time = self.updating.lock().await;
        self.note_phase(Phase::Checking);
        let policy = self.update.locked().policy.clone();
        let found = async {
            let releases = releases_of(&fetch_releases().await?);
            let release = pick_release(&releases, &policy)
                .with_context(|| {
                    format!("No OpenDesign release matches the {} channel{}.", policy.channel.name(), pin_hint(&policy))
                })?
                .clone();
            let (asset, manual) = match asset_for(&release) {
                Some(asset) => (asset.clone(), false),
                None => match installer_for(&release) {
                    Some(asset) => (asset.clone(), true),
                    None => bail!("The {} release has no OpenDesign download for this computer.", release.version),
                },
            };
            let checksum = match checksum_asset(&release) {
                Some(checksums) => Some(fetch_text(&checksums.url).await?),
                None => None,
            };
            Ok::<_, anyhow::Error>((release, asset, checksum, manual))
        }
        .await;
        match found {
            Ok((release, asset, checksum, manual)) => {
                {
                    let mut updater = self.update.locked();
                    updater.latest = Some(release.version);
                    updater.notes = Some(release.notes);
                    updater.asset = Some(json!({
                        "name": asset.name,
                        "url": asset.url,
                        "size": asset.size,
                        "checksum": checksum.is_some(),
                        "manual": manual,
                    }));
                    updater.phase = Phase::Idle;
                    updater.error = None;
                    updater.checked_at = Some(crate::store::now_ms());
                }
                self.broadcast();
                Ok(self.update_view())
            }
            Err(error) => {
                let sentence = sentence(&error);
                {
                    let mut updater = self.update.locked();
                    updater.phase = Phase::Failed;
                    updater.error = Some(sentence);
                    updater.checked_at = Some(crate::store::now_ms());
                }
                self.broadcast();
                Err(error)
            }
        }
    }

    /// `openDesignUpdateApply {version}`: download, verify, unpack, smoke-test, then switch
    /// `current` and restart. On any failure the build that was running stays in place and one
    /// sentence says what stopped it.
    pub async fn update_apply(self: &Arc<Self>, hub: &Arc<Hub>, version: &str) -> Result<Value> {
        let _one_at_a_time = self.updating.lock().await;
        let version =
            normalize_version(version).with_context(|| format!("`{version}` isn't an OpenDesign version."))?;
        match self.install(hub, &version).await {
            Ok(state) => Ok(state),
            Err(error) => {
                let sentence = sentence(&error);
                {
                    let mut updater = self.update.locked();
                    updater.phase = Phase::Failed;
                    updater.error = Some(sentence.clone());
                }
                self.broadcast();
                Err(anyhow!(sentence))
            }
        }
    }

    /// The install itself, with the build only moved into `versions/` once it has answered.
    async fn install(self: &Arc<Self>, hub: &Arc<Hub>, version: &str) -> Result<Value> {
        let releases = releases_of(&fetch_releases().await?);
        let release = release_named(&releases, version)
            .with_context(|| format!("OpenDesign {version} isn't in its release list, so it wasn't installed."))?
            .clone();
        let checksums = match checksum_asset(&release) {
            Some(asset) => Some(fetch_text(&asset.url).await?),
            None => None,
        };
        let plan = plan(&release, checksums.as_deref())?;
        let download = downloads_root().join(&plan.version);
        std::fs::create_dir_all(&download).with_context(|| format!("preparing {}", download.display()))?;
        let file = download.join(file_name(&plan.asset.url));

        self.note_phase(Phase::Downloading);
        let bytes = download_asset(&plan.asset.url, &file).await?;
        self.note_phase(Phase::Verifying);
        verify(&bytes, &plan)?;

        self.note_phase(Phase::Unpacking);
        let target = version_dir(&versions_root(), &plan.version)?;
        let staging = versions_root().join(format!(".staging-{}", uuid::Uuid::new_v4()));
        unpack(&bytes, &plan.asset.name, &staging)?;

        self.note_phase(Phase::Testing);
        crate::market::vault::unlock(hub.clone()).await.context("unlocking credential storage for OpenDesign")?;
        let token = token(&hub.store)?;
        if let Err(error) = smoke(&staging, &plan.version, &token).await {
            let _ = remove_path(&staging);
            return Err(error);
        }

        // The build proved it runs, so it replaces any copy of that version and becomes `current`.
        place(&staging, &target)?;

        // The studio is stopped for a consistent copy of its projects and database; a failed
        // backup leaves the build that was running in place.
        self.note_phase(Phase::BackingUp);
        self.stop(&hub.store).await;
        let version = plan.version.clone();
        // Zipping the data folder blocks, so it runs off the async runtime.
        let backed = match tokio::task::spawn_blocking(move || super::backup::before_update(&version)).await {
            Ok(result) => result,
            Err(error) => Err(anyhow::Error::new(error).context("backing up the studio data")),
        };
        if let Err(error) = backed {
            self.start(hub);
            return Err(error);
        }

        self.note_phase(Phase::Switching);
        let previous = std::fs::read_link(current_link()).ok();
        let previous_path = self.settings.locked().path.clone();
        let previous_enabled = self.settings.locked().enabled;
        if let Err(error) = self.rollback(hub, &plan.version).await {
            self.restore(hub, previous.as_deref(), previous_path, previous_enabled).await;
            return Err(error);
        }
        {
            let mut updater = self.update.locked();
            updater.phase = Phase::Done;
            updater.error = None;
            updater.latest = Some(plan.version);
        }
        self.broadcast();
        Ok(self.state())
    }

    /// Puts back the build that was running after a switch that didn't take, and starts it again.
    async fn restore(self: &Arc<Self>, hub: &Arc<Hub>, previous: Option<&Path>, path: Option<PathBuf>, enabled: bool) {
        let link = current_link();
        let restored = match previous {
            Some(target) => switch_current(&link, target),
            None => remove_path(&link),
        };
        if let Err(error) = restored {
            tracing::warn!(error = format!("{error:#}"), "restoring the previous OpenDesign build");
        }
        {
            let mut settings = self.settings.locked();
            settings.path = path;
            settings.enabled = enabled;
        }
        if let Err(error) = self.persist(&hub.store) {
            tracing::warn!(error = format!("{error:#}"), "saving OpenDesign settings after a failed update");
        }
        self.stop(&hub.store).await;
        self.start(hub);
    }

    /// Records what the updater is doing and tells every client, so the card's progress moves.
    fn note_phase(&self, phase: Phase) {
        {
            let mut updater = self.update.locked();
            updater.phase = phase;
            updater.error = None;
        }
        self.broadcast();
    }

    /// The updater's view, with the version of the build the host runs.
    pub(super) fn update_view(&self) -> Value {
        let installed = {
            let settings = self.settings.locked().clone();
            install_dir(&settings).and_then(|path| package_version(&path))
        };
        self.update.locked().view(installed.as_deref())
    }
}

/// On host start and once a day while `auto` is on: check, and install a patch or minor release
/// within the pin, never a major. A failed check is logged and tried again the next day.
pub async fn automatic_loop(hub: Arc<Hub>) {
    let mut checked: Option<tokio::time::Instant> = None;
    let mut wait = AUTO_START;
    loop {
        tokio::time::sleep(wait).await;
        let opendesign = hub.opendesign.clone();
        let auto = opendesign.update.locked().policy.auto;
        if auto && checked.is_none_or(|at: tokio::time::Instant| at.elapsed() >= DAY) {
            checked = Some(tokio::time::Instant::now());
            if let Err(error) = automatic_once(&opendesign, &hub).await {
                tracing::debug!(error = format!("{error:#}"), "automatic OpenDesign update skipped");
            }
        }
        wait = AUTO_POLL;
    }
}

async fn automatic_once(opendesign: &Arc<OpenDesign>, hub: &Arc<Hub>) -> Result<()> {
    let view = opendesign.update_check(hub).await?;
    let Some(latest) = view["latest"].as_str() else { return Ok(()) };
    if !view["available"].as_bool().unwrap_or(false) {
        return Ok(());
    }
    let Some(installed) = view["installed"].as_str() else { return Ok(()) };
    let pin = opendesign.update.locked().policy.minor_pin.clone();
    if !patch_or_minor(installed, latest, pin.as_deref()) {
        return Ok(());
    }
    opendesign.update_apply(hub, latest).await?;
    Ok(())
}

/// A patch or minor step on the same major, inside the pin: what `auto` may install.
fn patch_or_minor(installed: &str, latest: &str, pin: Option<&str>) -> bool {
    let (Ok(installed), Ok(latest)) = (semver::Version::parse(installed), semver::Version::parse(latest)) else {
        return false;
    };
    latest > installed && latest.major == installed.major && pinned(pin, &latest.to_string())
}

/// Whether `version` is on the pin (`major.minor`); no pin follows the channel.
fn pinned(pin: Option<&str>, version: &str) -> bool {
    let Some(pin) = pin else { return true };
    let Some((major, minor)) = pin.split_once('.') else { return true };
    let Ok(version) = semver::Version::parse(version) else { return false };
    major.parse::<u64>().ok() == Some(version.major) && minor.parse::<u64>().ok() == Some(version.minor)
}

/// `0.13`, `v0.13` and `0.13.2` all pin the same minor; anything else is refused.
fn parse_pin(raw: &str) -> Result<String> {
    let raw = raw.trim().trim_start_matches('v');
    let parts: Vec<&str> = raw.split('.').collect();
    let numeric = |part: &&str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
    ensure!(parts.len() >= 2 && parts.iter().all(numeric), "`minorPin` is a major.minor version like 0.13");
    Ok(format!("{}.{}", parts[0], parts[1]))
}

/// The policy a store holds; an unreadable value falls back to the defaults.
fn load_policy(store: &Store) -> Policy {
    let Some(text) = store.kv_get(KV_POLICY) else { return Policy::default() };
    let Ok(value) = serde_json::from_str::<Value>(&text) else { return Policy::default() };
    let channel = value["channel"].as_str().and_then(|raw| Channel::parse(raw).ok()).unwrap_or_default();
    let minor_pin = value["minorPin"].as_str().and_then(|raw| parse_pin(raw).ok());
    let auto = value["auto"].as_bool().unwrap_or(true);
    Policy { channel, minor_pin, auto }
}

fn save_policy(store: &Store, policy: &Policy) -> Result<()> {
    let saved = json!({
        "channel": policy.channel.name(),
        "minorPin": policy.minor_pin,
        "auto": policy.auto,
    });
    store.kv_set(KV_POLICY, &saved.to_string())
}

/// ` (pinned to 0.13)`, for a check's one sentence.
fn pin_hint(policy: &Policy) -> String {
    policy.minor_pin.as_ref().map(|pin| format!(" (pinned to {pin})")).unwrap_or_default()
}

/// Whether `latest` is ahead of what runs; an unknown installed version never offers an update.
fn available(installed: Option<&str>, latest: Option<&str>) -> bool {
    let (Some(installed), Some(latest)) = (installed, latest) else { return false };
    let (Ok(installed), Ok(latest)) = (semver::Version::parse(installed), semver::Version::parse(latest)) else {
        return false;
    };
    latest > installed
}

/// The release list as the updater reads it; drafts and unparsable tags are left out.
fn releases_of(raw: &Value) -> Vec<Release> {
    let Some(list) = raw.as_array() else { return Vec::new() };
    list.iter()
        .filter(|item| !item["draft"].as_bool().unwrap_or(false))
        .filter_map(|item| {
            let tag = item["tag_name"].as_str().or_else(|| item["name"].as_str())?;
            let version = normalize_version(tag)?;
            let parsed = semver::Version::parse(&version).ok()?;
            let notes = item["body"].as_str().unwrap_or_default().trim().to_owned();
            let prerelease = item["prerelease"].as_bool().unwrap_or(false) || !parsed.pre.is_empty();
            let assets = item["assets"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|asset| {
                    Some(Asset {
                        name: asset["name"].as_str()?.to_owned(),
                        url: asset["browser_download_url"].as_str()?.to_owned(),
                        size: asset["size"].as_u64().unwrap_or(0),
                    })
                })
                .collect();
            Some(Release { version, prerelease, notes, assets })
        })
        .collect()
}

/// The newest release this policy accepts; `stable` never takes a pre-release.
fn pick_release<'a>(releases: &'a [Release], policy: &Policy) -> Option<&'a Release> {
    releases
        .iter()
        .filter(|release| policy.channel.accepts(release))
        .filter(|release| pinned(policy.minor_pin.as_deref(), &release.version))
        .max_by(|a, b| compare(&a.version, &b.version))
}

/// The release with exactly `version` (`0.13` and `0.13.0` are the same release).
fn release_named<'a>(releases: &'a [Release], version: &str) -> Option<&'a Release> {
    let wanted = semver::Version::parse(version).ok();
    releases.iter().find(|release| match (wanted.as_ref(), semver::Version::parse(&release.version)) {
        (Some(wanted), Ok(found)) => *wanted == found,
        _ => release.version == version,
    })
}

/// `0.13.0`, from a tag (`v0.13.0`), or `None` for something that isn't a version.
fn normalize_version(raw: &str) -> Option<String> {
    let raw = raw.trim().trim_start_matches('v');
    [raw.to_owned(), format!("{raw}.0"), format!("{raw}.0.0")]
        .into_iter()
        .find_map(|candidate| semver::Version::parse(&candidate).ok())
        .map(|version| version.to_string())
}

fn compare(a: &str, b: &str) -> std::cmp::Ordering {
    match (semver::Version::parse(a), semver::Version::parse(b)) {
        (Ok(a), Ok(b)) => a.cmp(&b),
        _ => super::version_compare(a, b),
    }
}

/// The daemon archive: `opendesign-daemon-*` or `od-*`, as a `.tar.gz`/`.tgz`/`.zip`.
fn is_daemon_asset(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    (name.starts_with("opendesign-daemon") || name.starts_with("od-")) && archive(&name)
}

fn archive(name: &str) -> bool {
    name.ends_with(".tar.gz") || name.ends_with(".tgz") || name.ends_with(".zip")
}

/// This computer's names in an asset: the OS and the architecture a release build is cut for.
fn platform_tokens() -> [Vec<&'static str>; 2] {
    let os = match std::env::consts::OS {
        "macos" => vec!["macos", "darwin", "osx"],
        "windows" => vec!["windows", "win32"],
        _ => vec!["linux"],
    };
    let arch = match std::env::consts::ARCH {
        "aarch64" => vec!["arm64", "aarch64"],
        _ => vec!["x64", "x86_64", "amd64"],
    };
    [os, arch]
}

/// How well an asset's name names this computer: both tokens, the OS only, or neither.
fn platform_score(name: &str) -> u8 {
    let name = name.to_ascii_lowercase();
    let [os, arch] = platform_tokens();
    let os_match = os.iter().any(|token| name.contains(token));
    let arch_match = arch.iter().any(|token| name.contains(token));
    match (os_match, arch_match) {
        (true, true) => 2,
        (true, false) => 1,
        (false, _) => 0,
    }
}

/// The archive an install downloads: the one cut for this computer when the release has it.
fn asset_for(release: &Release) -> Option<&Asset> {
    let mut best: Option<(&Asset, u8)> = None;
    for asset in release.assets.iter().filter(|asset| is_daemon_asset(&asset.name)) {
        let score = platform_score(&asset.name);
        if best.is_none_or(|(_, top)| score > top) {
            best = Some((asset, score));
        }
    }
    best.map(|(asset, _)| asset)
}

/// A desktop installer cut for this computer, when the release has no daemon archive (0.27 ships
/// `.dmg`/`.exe` only). It is reported for a manual install, never downloaded and unpacked.
fn installer_for(release: &Release) -> Option<&Asset> {
    let mut best: Option<(&Asset, u8)> = None;
    for asset in release.assets.iter().filter(|asset| is_installer_asset(&asset.name)) {
        let score = platform_score(&asset.name);
        if best.is_none_or(|(_, top)| score > top) {
            best = Some((asset, score));
        }
    }
    best.map(|(asset, _)| asset)
}

fn is_installer_asset(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    name.ends_with(".dmg") || name.ends_with(".exe") || name.ends_with(".appimage")
}

/// The file that lists every asset's SHA-256, when the release carries one.
fn checksum_asset(release: &Release) -> Option<&Asset> {
    release.assets.iter().find(|asset| is_checksum_asset(&asset.name))
}

fn is_checksum_asset(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    matches!(
        name.as_str(),
        "checksums.txt"
            | "checksums"
            | "checksums.sha256"
            | "sha256"
            | "sha256sums"
            | "sha256sums.txt"
            | "shasums.txt"
            | "shasums"
    ) || name.ends_with(".sha256")
        || name.ends_with(".sha256sum")
        || name.ends_with(".sha256sums")
}

/// The SHA-256 `text` gives `asset`, in the plain (`hash  file`) and BSD (`SHA256 (file) = hash`)
/// forms.
fn checksum_for(text: &str, asset: &str) -> Option<String> {
    let wanted = file_name(asset).to_ascii_lowercase();
    let matches = |name: &str| {
        let name = name.trim().trim_start_matches('*').trim_start_matches("./");
        name.rsplit('/').next().unwrap_or(name).eq_ignore_ascii_case(&wanted)
    };
    for line in text.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("SHA256 (").or_else(|| line.strip_prefix("SHA256(")) {
            let Some((name, hash)) = rest.split_once(')') else { continue };
            let hash = hash.trim_start_matches(['=', ' ']).trim();
            if matches(name) && is_sha256(hash) {
                return Some(hash.to_ascii_lowercase());
            }
            continue;
        }
        let mut parts = line.split_whitespace();
        let Some(hash) = parts.next() else { continue };
        let name: String = parts.collect::<Vec<_>>().join(" ");
        if is_sha256(hash) && matches(&name) {
            return Some(hash.to_ascii_lowercase());
        }
    }
    None
}

fn is_sha256(hash: &str) -> bool {
    hash.len() == 64 && hash.bytes().all(|byte| byte.is_ascii_hexdigit())
}

/// The asset and checksum an install needs; a release without a checksum is never installed.
fn plan(release: &Release, checksums: Option<&str>) -> Result<Plan> {
    let asset = asset_for(release).cloned().with_context(|| match installer_for(release) {
        Some(installer) => format!(
            "OpenDesign {} ships a desktop installer ({}), not a daemon archive; download and install it, then point Settings → OpenDesign at it.",
            release.version, installer.name
        ),
        None => format!("The {} release has no OpenDesign download for this computer.", release.version),
    })?;
    ensure!(asset.url.starts_with("https://"), "The {} download isn't an https address.", release.version);
    let checksum = checksums.and_then(|text| checksum_for(text, &asset.name)).with_context(|| {
        format!(
            "The {} release carries no checksum for {}, so the update wasn't installed.",
            release.version, asset.name
        )
    })?;
    Ok(Plan { version: release.version.clone(), asset, checksum })
}

fn verify(bytes: &[u8], plan: &Plan) -> Result<()> {
    ensure!(
        sha256(bytes).eq_ignore_ascii_case(&plan.checksum),
        "The {} download doesn't match its checksum, so the update wasn't installed.",
        plan.version
    );
    Ok(())
}

fn sha256(bytes: &[u8]) -> String {
    let mut hash = String::with_capacity(64);
    for byte in Sha256::digest(bytes) {
        let _ = write!(hash, "{byte:02x}");
    }
    hash
}

/// `~/.codync/opendesign/downloads`, where each version's download is kept for a retry.
fn downloads_root() -> PathBuf {
    dirs::home_dir().unwrap_or_default().join(DOWNLOADS_PATH)
}

/// The last path component of an address: the name an asset has on disk.
fn file_name(url: &str) -> String {
    url.split(['?', '#'])
        .next()
        .unwrap_or(url)
        .rsplit('/')
        .find(|name| !name.is_empty())
        .unwrap_or("opendesign-download")
        .to_owned()
}

fn release_api() -> String {
    std::env::var("OD_RELEASE_API")
        .ok()
        .map(|url| url.trim().to_owned())
        .filter(|url| !url.is_empty())
        .unwrap_or_else(|| RELEASE_API.to_owned())
}

fn user_agent() -> String {
    format!("codync-host/{}", env!("CARGO_PKG_VERSION"))
}

/// The release list, from `OD_RELEASE_API` or `OpenDesign`'s GitHub releases.
async fn fetch_releases() -> Result<Value> {
    let url = release_api();
    let client = crate::egress::client(crate::egress::Policy::Public, &url).await?;
    let response = client
        .get(url.as_str())
        .header(reqwest::header::USER_AGENT, user_agent())
        .header(reqwest::header::ACCEPT, "application/vnd.github+json")
        .timeout(CHECK_TIMEOUT)
        .send()
        .await
        .with_context(|| format!("asking {url} for OpenDesign's releases"))?;
    let response = response.error_for_status().with_context(|| format!("asking {url} for OpenDesign's releases"))?;
    crate::egress::json(response, MAX_RELEASE_LIST).await.context("reading OpenDesign's releases")
}

/// One release's checksum file. GitHub serves a release asset from another host, so the download
/// follows each redirect through the egress policy like the archive itself.
async fn fetch_text(url: &str) -> Result<String> {
    let response = crate::egress::get_following(crate::egress::Policy::Public, url, CHECK_TIMEOUT)
        .await
        .and_then(|response| response.error_for_status().map_err(anyhow::Error::from))
        .with_context(|| format!("downloading {url}"))?;
    let bytes = crate::egress::body(response, MAX_CHECKSUMS).await.context("reading the checksums")?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

/// A release asset, kept on disk so a failed install can be retried without downloading again.
async fn download_asset(url: &str, dest: &Path) -> Result<Vec<u8>> {
    let response = crate::egress::get_following(crate::egress::Policy::Public, url, DOWNLOAD_TIMEOUT)
        .await
        .and_then(|response| response.error_for_status().map_err(anyhow::Error::from))
        .with_context(|| format!("downloading {url}"))?;
    let bytes = crate::egress::body(response, MAX_DOWNLOAD).await.context("reading the OpenDesign download")?;
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent).with_context(|| format!("preparing {}", parent.display()))?;
    }
    std::fs::write(dest, &bytes).with_context(|| format!("saving {}", dest.display()))?;
    Ok(bytes)
}

/// An archive's files under `dest`: no links, no path that leaves the folder, a size cap. A single
/// folder the archive was zipped with is dropped.
fn unpack(bytes: &[u8], archive_name: &str, dest: &Path) -> Result<()> {
    let name = archive_name.to_ascii_lowercase();
    let files = if name.ends_with(".zip") {
        zip_files(bytes)?
    } else if name.ends_with(".tar.gz") || name.ends_with(".tgz") {
        tar_files(bytes)?
    } else {
        bail!("An OpenDesign update is a .zip or .tar.gz file.");
    };
    let files = below_root(files);
    ensure!(!files.is_empty(), "The update archive has no files, so it wasn't installed.");
    std::fs::create_dir_all(dest).with_context(|| format!("preparing {}", dest.display()))?;
    for (relative, data) in files {
        let target = dest.join(&relative);
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent).with_context(|| format!("preparing {}", parent.display()))?;
        }
        std::fs::write(&target, &data).with_context(|| format!("writing {relative}"))?;
    }
    Ok(())
}

fn zip_files(bytes: &[u8]) -> Result<BTreeMap<String, Vec<u8>>> {
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes)).context("this isn't a zip file")?;
    ensure!(archive.len() <= MAX_FILES * 4, "the update archive has more than {} entries", MAX_FILES * 4);
    let mut files = BTreeMap::new();
    let mut budget = Budget::default();
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index)?;
        // `is_symlink` reads the Unix mode; some writers only keep the file-type bits there.
        let link = entry.is_symlink() || entry.unix_mode().is_some_and(|mode| mode & 0o170_000 == 0o120_000);
        if entry.is_dir() || link {
            continue;
        }
        let Some(path) = entry.enclosed_name() else { continue };
        let Some(relative) = safe_path(&path.to_string_lossy()) else { continue };
        ensure!(entry.size() <= MAX_FILE, "{relative} is larger than {} MB", MAX_FILE / (1024 * 1024));
        budget.add(entry.size())?;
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
        ensure!(size <= MAX_FILE, "{relative} is larger than {} MB", MAX_FILE / (1024 * 1024));
        budget.add(size)?;
        let data = read_entry(&mut entry, &relative)?;
        files.insert(relative, data);
    }
    Ok(files)
}

/// One entry's bytes, never past [`MAX_FILE`].
fn read_entry(entry: &mut impl Read, relative: &str) -> Result<Vec<u8>> {
    let mut data = Vec::new();
    entry.take(MAX_FILE + 1).read_to_end(&mut data)?;
    ensure!(data.len() as u64 <= MAX_FILE, "{relative} is larger than {} MB", MAX_FILE / (1024 * 1024));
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

/// Drops the one folder an archive zipped with its folder adds (`opendesign/package.json`).
fn below_root(files: BTreeMap<String, Vec<u8>>) -> BTreeMap<String, Vec<u8>> {
    if files.keys().any(|path| super::ENTRIES.contains(&path.as_str())) {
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

/// Moves the tested build into `versions/<version>`, keeping any copy of that version until the
/// move succeeded: a failed rename puts the old folder back where it was.
fn place(staging: &Path, target: &Path) -> Result<()> {
    let previous = versions_root().join(format!(".previous-{}", uuid::Uuid::new_v4()));
    let had_previous = target.exists();
    if had_previous {
        std::fs::rename(target, &previous).with_context(|| format!("moving {}", target.display()))?;
    }
    if let Err(error) = std::fs::rename(staging, target) {
        if had_previous {
            let _ = std::fs::rename(&previous, target);
        }
        let _ = remove_path(staging);
        return Err(error).with_context(|| format!("putting OpenDesign in place at {}", target.display()));
    }
    if had_previous {
        let _ = remove_path(&previous);
    }
    Ok(())
}

/// Files an update may still bring, and how many bytes.
#[derive(Default)]
struct Budget {
    files: usize,
    bytes: u64,
}

impl Budget {
    fn add(&mut self, size: u64) -> Result<()> {
        self.files += 1;
        ensure!(self.files <= MAX_FILES, "the update brings more than {MAX_FILES} files");
        self.bytes = self.bytes.saturating_add(size);
        ensure!(
            self.bytes <= MAX_UNPACKED,
            "the update is larger than {} MB once unpacked",
            MAX_UNPACKED / (1024 * 1024)
        );
        Ok(())
    }
}

/// Starts the candidate once, on a free port with the vault token, and probes `/api/health`. A
/// build that reports another version, dies or never answers never becomes `current`.
async fn smoke(install: &Path, expected: &str, token: &str) -> Result<()> {
    let entry = entry_point(install)
        .with_context(|| format!("The {expected} update isn't an OpenDesign install, so it wasn't installed."))?;
    let found = package_version(install);
    ensure!(
        found.as_deref() == Some(expected),
        "The {expected} update reports version {}, so it wasn't installed.",
        found.as_deref().unwrap_or("none")
    );
    let node = tokio::task::spawn_blocking(node_binary).await?.context("Node.js for the OpenDesign daemon")?;

    let data = versions_root()
        .parent()
        .map_or_else(downloads_root, Path::to_path_buf)
        .join(format!("smoke-{}", uuid::Uuid::new_v4()));
    tokio::fs::create_dir_all(&data).await.with_context(|| format!("preparing {}", data.display()))?;
    let port = free_port(0).await?;
    let mut command = Command::new(&node);
    command
        .arg(&entry)
        .arg("serve")
        .arg("--port")
        .arg(port.to_string())
        .arg("--host")
        .arg("127.0.0.1")
        .current_dir(install)
        .env("OD_API_TOKEN", token)
        .env("OD_PORT", port.to_string())
        .env("PORT", port.to_string())
        .env("OD_HOST", "127.0.0.1")
        .env("OD_DATA_DIR", &data)
        .env("NODE_ENV", "production")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    Process::prepare(&mut command);
    let child = command.spawn().with_context(|| format!("starting OpenDesign {expected} for its smoke test"))?;
    let mut process = Process::new(child)?;
    let url = format!("http://127.0.0.1:{port}/api/health");
    let result = probe(&mut process, &url, token, expected).await;
    process.kill().await;
    let _ = std::fs::remove_dir_all(&data);
    result
}

/// Waits for the candidate's health check, watching it die before that.
async fn probe(process: &mut Process, url: &str, token: &str, expected: &str) -> Result<()> {
    let deadline = tokio::time::Instant::now() + SMOKE_TIMEOUT;
    loop {
        if health(url, token).await {
            return Ok(());
        }
        if process.exited()? {
            bail!("The {expected} update stopped before its health check answered, so it wasn't installed.");
        }
        if tokio::time::Instant::now() > deadline {
            bail!("The {expected} update didn't answer its health check, so it wasn't installed.");
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
}

/// One sentence: what went wrong, on one line, ending once.
fn sentence(error: &anyhow::Error) -> String {
    let text = format!("{error:#}").replace(['\n', '\r'], " ");
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let text = text.trim_end_matches([' ', '.', '!', '?']);
    format!("{text}.")
}

#[cfg(test)]
mod tests;
