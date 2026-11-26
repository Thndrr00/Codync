//! n8n's optional updates: a newer tag is built in a copy of the person's own clone, smoke-tested
//! on a temporary data folder, and only then does the service switch to it. The instance's data
//! (`userData/n8n`: workflows, credentials, SQLite) never moves, so updating the app keeps them.
//!
//! The source stays the person's clone: Codync reads its `origin`, fetches tags and adds a detached
//! `git worktree` under `~/.codync/n8n/versions/<version>`. Building the monorepo is the slow part;
//! the running instance keeps serving while it happens. The switch is one stop, one path change and
//! one start, and an old build stays available for the Versions list.

use super::*;
use semver::Version as Semver;
use std::time::Duration;
use tokio::time::timeout;

/// Built versions live here, one worktree per release.
const VERSIONS: &str = ".codync/n8n/versions";
/// A tag listing is small and quick; a clone behind a slow remote still gets a fair chance.
const GIT_TIMEOUT: Duration = Duration::from_mins(5);
/// Installing dependencies is the long step of an n8n build.
const INSTALL_TIMEOUT: Duration = Duration::from_mins(30);
/// Compiling the monorepo.
const BUILD_TIMEOUT: Duration = Duration::from_mins(35);
/// A candidate is ready when its `/healthz` answers, like a normal start.
const SMOKE_TIMEOUT: Duration = READY_TIMEOUT;
const OUTPUT_CAP: usize = 2 * 1024 * 1024;
const CHECK_TIMEOUT: Duration = Duration::from_secs(30);

/// What the settings card shows about the last check and any update in progress.
#[derive(Clone, Debug)]
pub(super) struct Report {
    phase: String,
    error: Option<String>,
    latest: Option<String>,
    latest_ref: Option<String>,
    checked_at: Option<i64>,
}

impl Default for Report {
    fn default() -> Self {
        Self { phase: "idle".into(), error: None, latest: None, latest_ref: None, checked_at: None }
    }
}

impl Report {
    fn idle(&mut self) {
        self.phase = "idle".into();
        self.error = None;
    }

    fn failed(&mut self, error: impl ToString) {
        self.phase = "error".into();
        self.error = Some(error.to_string());
    }
}

/// One built version on this computer.
#[derive(Clone, Debug)]
struct Installed {
    version: String,
    path: PathBuf,
    current: bool,
}

/// A release tag from the source's `origin`.
#[derive(Clone, Debug)]
struct Candidate {
    version: Semver,
    tag: String,
}

/// `n8nUpdate {}`: everything the Settings card needs.
pub(super) fn view(n8n: &N8n) -> Value {
    let path = n8n.settings.locked().path.clone();
    let report = n8n.update.locked().clone();
    let installed = path.as_deref().and_then(installed_version);
    let versions = list_versions(path.as_deref());
    let available = match (&report.latest, &installed) {
        (Some(latest), Some(installed)) => is_newer(latest, installed),
        (Some(_), None) => true,
        _ => false,
    };
    json!({
        "installed": installed,
        "latest": report.latest,
        "latestRef": report.latest_ref,
        "available": available,
        "phase": report.phase,
        "error": report.error,
        "checkedAt": report.checked_at,
        "path": path.as_ref().map(|p| p.to_string_lossy().into_owned()),
        "manageable": path.as_deref().is_some_and(|p| p.join(".git").exists()),
        "versions": versions.into_iter().map(|v| json!({
            "version": v.version,
            "path": v.path.to_string_lossy(),
            "current": v.current,
        })).collect::<Vec<_>>(),
    })
}

/// Checks the source's `origin` for the newest stable tag. Read-only: nothing is fetched into the
/// clone and nothing is built.
pub(super) async fn check(n8n: &Arc<N8n>, _hub: &Arc<Hub>) -> Result<Value> {
    set_phase(n8n, "checking");
    let path = match current_path(n8n) {
        Ok(path) => path,
        Err(error) => {
            fail(n8n, error);
            return Ok(view(n8n));
        }
    };
    let result = async {
        let root = repo_root(&path).await?;
        newest(&root).await
    }
    .await;
    let mut report = n8n.update.locked();
    report.checked_at = Some(crate::store::now_ms());
    match result {
        Ok(candidate) => {
            report.latest = Some(candidate.version.to_string());
            report.latest_ref = Some(candidate.tag);
            report.idle();
        }
        Err(error) => report.failed(error),
    }
    drop(report);
    n8n.broadcast();
    Ok(view(n8n))
}

/// `n8nUpdateApply {version}`: build a newer tag in its own worktree, smoke-test it and switch.
pub(super) async fn apply(n8n: &Arc<N8n>, hub: &Arc<Hub>, version: &str) -> Result<Value> {
    let _busy = n8n.updating.lock().await;
    let result = apply_inner(n8n, hub, version).await;
    if let Err(error) = &result {
        fail(n8n, format!("{error:#}"));
    }
    Ok(view(n8n))
}

async fn apply_inner(n8n: &Arc<N8n>, hub: &Arc<Hub>, requested: &str) -> Result<()> {
    let path = current_path(n8n)?;
    let root = repo_root(&path).await?;
    ensure_clean(&root).await?;
    set_phase(n8n, "fetching");
    fetch(&root).await?;
    let candidate = match requested.trim() {
        "" | "latest" => newest(&root).await?,
        version => find_candidate(&root, version).await?,
    };
    let dir = version_dir(&candidate.version.to_string())?;
    set_phase(n8n, "building");
    if !is_built(&dir) {
        prepare_worktree(&root, &dir, &candidate.tag).await?;
        build(&dir, n8n).await?;
    }
    set_phase(n8n, "testing");
    if let Err(error) = smoke(&dir).await {
        let _ = remove_worktree(&root, &dir).await;
        return Err(error);
    }
    set_phase(n8n, "switching");
    activate(n8n, hub, &dir).await?;
    let mut report = n8n.update.locked();
    report.latest = Some(candidate.version.to_string());
    report.latest_ref = Some(candidate.tag);
    report.idle();
    drop(report);
    n8n.broadcast();
    Ok(())
}

/// `n8nUpdateUse {version}`: switch to a build this computer already has.
pub(super) async fn use_version(n8n: &Arc<N8n>, hub: &Arc<Hub>, version: &str) -> Result<Value> {
    let _busy = n8n.updating.lock().await;
    let result = async {
        let dir = built_dir(version)?;
        set_phase(n8n, "switching");
        activate(n8n, hub, &dir).await
    }
    .await;
    if let Err(error) = &result {
        fail(n8n, format!("{error:#}"));
    } else {
        n8n.update.locked().idle();
    }
    n8n.broadcast();
    Ok(view(n8n))
}

fn current_path(n8n: &N8n) -> Result<PathBuf> {
    n8n.settings.locked().path.clone().context(
        "n8n doesn't know its install folder yet. Choose the folder that holds packages/cli/bin/automan in Settings → n8n.",
    )
}

fn set_phase(n8n: &N8n, phase: &str) {
    let mut report = n8n.update.locked();
    report.phase = phase.into();
    report.error = None;
    drop(report);
    n8n.broadcast();
}

fn fail(n8n: &N8n, error: impl ToString) {
    n8n.update.locked().failed(error);
    n8n.broadcast();
}

/// The source repository root, even when the configured folder is a subfolder.
async fn repo_root(path: &Path) -> Result<PathBuf> {
    let said = git(path, &["rev-parse", "--show-toplevel"], GIT_TIMEOUT).await?;
    let root = PathBuf::from(said.trim());
    ensure!(root.is_dir(), "{} isn't a git checkout", path.display());
    Ok(root)
}

/// Local modifications would be silently overwritten by a new build, so refuse them.
async fn ensure_clean(root: &Path) -> Result<()> {
    let said = git(root, &["status", "--porcelain", "--untracked-files=no"], GIT_TIMEOUT).await?;
    ensure!(
        said.trim().is_empty(),
        "this n8n checkout has local changes. Commit or stash them before updating from Codync."
    );
    Ok(())
}

async fn fetch(root: &Path) -> Result<()> {
    git(root, &["fetch", "--tags", "--prune", "origin"], GIT_TIMEOUT).await?;
    Ok(())
}

/// The newest stable semver tag on `origin`, without fetching it locally.
async fn newest(root: &Path) -> Result<Candidate> {
    let mut candidates = candidates(root).await?;
    candidates.sort_by(|a, b| a.version.cmp(&b.version));
    candidates.pop().context("n8n's origin publishes no version tags to update from.")
}

async fn candidates(root: &Path) -> Result<Vec<Candidate>> {
    let said = git(root, &["ls-remote", "--tags", "--refs", "origin"], CHECK_TIMEOUT).await?;
    let mut found = Vec::new();
    for line in said.lines() {
        let mut parts = line.split_whitespace();
        let (_sha, Some(reference)) = (parts.next(), parts.next()) else { continue };
        let Some(tag) = reference.strip_prefix("refs/tags/") else { continue };
        let Some(version) = version_of(tag) else { continue };
        if !version.pre.is_empty() {
            continue;
        }
        found.push(Candidate { version, tag: tag.to_owned() });
    }
    Ok(found)
}

async fn find_candidate(root: &Path, version: &str) -> Result<Candidate> {
    let wanted =
        Semver::parse(version.trim_start_matches('v')).with_context(|| format!("`{version}` isn't a version"))?;
    candidates(root)
        .await?
        .into_iter()
        .find(|candidate| candidate.version == wanted)
        .with_context(|| format!("n8n's origin has no tag for {version}"))
}

/// A tag's version, from `1.2.3`, `v1.2.3`, `n8n@1.2.3` or `release-1.2.3`.
fn version_of(tag: &str) -> Option<Semver> {
    let name = tag.rsplit('/').next().unwrap_or(tag);
    // The whole suffix first, so a prerelease keeps its `-rc.1` instead of being read as stable.
    if let Ok(version) = Semver::parse(name.trim_start_matches('v')) {
        return Some(version);
    }
    // A prefix such as `n8n@`, `release-` or a plain `v` names the version after it.
    name.split(['@', '-', '/']).find_map(|part| Semver::parse(part.trim_start_matches('v')).ok())
}

fn is_newer(latest: &str, installed: &str) -> bool {
    match (Semver::parse(latest.trim_start_matches('v')), Semver::parse(installed.trim_start_matches('v'))) {
        (Ok(latest), Ok(installed)) => latest > installed,
        _ => latest != installed,
    }
}

fn installed_version(path: &Path) -> Option<String> {
    for relative in ["packages/cli/package.json", "package.json"] {
        let Ok(text) = std::fs::read_to_string(path.join(relative)) else { continue };
        let Ok(value) = serde_json::from_str::<Value>(&text) else { continue };
        if let Some(version) = value["version"].as_str().filter(|version| !version.trim().is_empty()) {
            return Some(version.to_owned());
        }
    }
    let out = std::process::Command::new("git").arg("-C").arg(path).args(["describe", "--tags", "--abbrev=0"]).output();
    let Ok(out) = out else { return None };
    if !out.status.success() {
        return None;
    }
    let tag = String::from_utf8_lossy(&out.stdout).trim().to_owned();
    version_of(&tag).map(|version| version.to_string())
}

fn versions_root() -> PathBuf {
    dirs::home_dir().unwrap_or_default().join(VERSIONS)
}

fn version_dir(version: &str) -> Result<PathBuf> {
    let clean = version.trim().trim_start_matches('v');
    ensure!(!clean.is_empty(), "a version is required");
    ensure!(
        clean.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '+')),
        "`{version}` isn't a version a folder can be named after"
    );
    Ok(versions_root().join(clean))
}

fn is_built(dir: &Path) -> bool {
    dir.join("packages/cli/bin/automan").is_file()
}

/// A built folder named by the version its package reports (the folder and the version usually
/// match, but a tag prefix or build metadata can differ).
fn built_dir(version: &str) -> Result<PathBuf> {
    let direct = version_dir(version)?;
    if is_built(&direct) {
        return Ok(direct);
    }
    if let Ok(entries) = std::fs::read_dir(versions_root()) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() && is_built(&path) && installed_version(&path).as_deref() == Some(version) {
                return Ok(path);
            }
        }
    }
    bail!("n8n {version} isn't built on this computer")
}

fn list_versions(current: Option<&Path>) -> Vec<Installed> {
    let current = current.and_then(|path| path.canonicalize().ok());
    let Ok(entries) = std::fs::read_dir(versions_root()) else { return Vec::new() };
    let mut found: Vec<Installed> = entries
        .flatten()
        .filter(|entry| entry.path().is_dir())
        .filter_map(|entry| {
            let path = entry.path();
            let version = installed_version(&path)?;
            Some(Installed {
                version,
                current: current.as_ref().is_some_and(|current| path.canonicalize().ok().as_ref() == Some(current)),
                path,
            })
        })
        .collect();
    found.sort_by(|a, b| b.version.cmp(&a.version));
    found
}

async fn prepare_worktree(root: &Path, dir: &Path, reference: &str) -> Result<()> {
    let target = dir.to_string_lossy().into_owned();
    if dir.exists() {
        let _ = git(root, &["worktree", "remove", "--force", &target], GIT_TIMEOUT).await;
        let _ = std::fs::remove_dir_all(dir);
        let _ = git(root, &["worktree", "prune"], GIT_TIMEOUT).await;
    }
    if let Some(parent) = dir.parent() {
        std::fs::create_dir_all(parent).context("preparing the n8n versions folder")?;
    }
    git(root, &["worktree", "add", "--detach", &target, reference], GIT_TIMEOUT).await?;
    Ok(())
}

async fn remove_worktree(root: &Path, dir: &Path) {
    let target = dir.to_string_lossy().into_owned();
    if git(root, &["worktree", "remove", "--force", &target], GIT_TIMEOUT).await.is_err() {
        let _ = std::fs::remove_dir_all(dir);
        let _ = git(root, &["worktree", "prune"], GIT_TIMEOUT).await;
    }
}

/// Installs and builds the monorepo with its own package manager.
async fn build(dir: &Path, n8n: &N8n) -> Result<()> {
    let tool = package_manager(dir)?;
    set_phase(n8n, "installing");
    let mut install = Command::new(&tool.program);
    install.args(&tool.prefix).args(tool.install).current_dir(dir).env("CI", "1");
    run(install, INSTALL_TIMEOUT, "installing n8n's packages").await?;
    set_phase(n8n, "compiling");
    let mut compile = Command::new(&tool.program);
    compile.args(&tool.prefix).args(["run", "build"]).current_dir(dir).env("CI", "1");
    run(compile, BUILD_TIMEOUT, "building n8n").await?;
    ensure!(is_built(dir), "the n8n build finished but packages/cli/bin/automan is missing");
    Ok(())
}

struct Tool {
    program: PathBuf,
    prefix: Vec<String>,
    install: Vec<String>,
}

fn package_manager(dir: &Path) -> Result<Tool> {
    let (manager, install): (&str, &[&str]) = if dir.join("pnpm-lock.yaml").exists() {
        ("pnpm", &["install", "--frozen-lockfile"])
    } else if dir.join("yarn.lock").exists() {
        ("yarn", &["install", "--immutable"])
    } else if dir.join("package-lock.json").exists() {
        ("npm", &["ci"])
    } else {
        ("npm", &["install"])
    };
    if let Some(program) = backends::which(manager) {
        return Ok(Tool { program, prefix: Vec::new(), install: install.iter().map(|s| (*s).to_owned()).collect() });
    }
    if manager != "npm" {
        if let Some(corepack) = backends::which("corepack") {
            return Ok(Tool {
                program: corepack,
                prefix: vec![manager.to_owned()],
                install: install.iter().map(|s| (*s).to_owned()).collect(),
            });
        }
        bail!("n8n's install uses {manager}; install {manager} (or corepack) on this computer first.");
    }
    if let Some(npm) = backends::which("npm") {
        return Ok(Tool { program: npm, prefix: Vec::new(), install: vec!["install".into()] });
    }
    bail!("n8n needs npm on this computer; it wasn't found on PATH.")
}

/// Starts the built instance against a throwaway data folder and waits for `/healthz`.
async fn smoke(dir: &Path) -> Result<()> {
    let node = node_at_least(NODE_MAJOR)?;
    let port = free_port().await?;
    let data = versions_root().join(format!(".smoke-{}", uuid::Uuid::new_v4().simple()));
    std::fs::create_dir_all(&data).context("preparing a temporary n8n data folder")?;
    let bin = dir.join("packages/cli/bin/automan");
    let mut command = Command::new(&node);
    command
        .arg(&bin)
        .current_dir(dir)
        .env("AUTOMAN_USER_FOLDER", &data)
        .env("AUTOMAN_PORT", port.to_string())
        .env("AUTOMAN_HOST", "127.0.0.1")
        .env("AUTOMAN_PROTOCOL", "http")
        .env("AUTOMAN_DIAGNOSTICS_ENABLED", "false")
        .env("NODE_ENV", "production")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .kill_on_drop(true);
    let mut child = command.spawn().context("starting the n8n candidate")?;
    let url = format!("http://127.0.0.1:{port}/healthz");
    let deadline = tokio::time::Instant::now() + SMOKE_TIMEOUT;
    let ready = loop {
        if child.try_wait().ok().flatten().is_some() {
            break false;
        }
        if health(&url).await {
            break true;
        }
        if tokio::time::Instant::now() > deadline {
            break false;
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    };
    let _ = child.kill().await;
    let _ = std::fs::remove_dir_all(&data);
    ensure!(ready, "the new n8n build didn't answer /healthz; the installed version stays in use.");
    Ok(())
}

async fn free_port() -> Result<u16> {
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", 0)).await.context("finding a free port for n8n")?;
    Ok(listener.local_addr().context("reading the n8n port")?.port())
}

/// Copies the instance's data (database, credentials, files) before a version switch, so a
/// migration that a new n8n can't undo still leaves the previous state on disk. The last two
/// backups are kept.
async fn backup_data() -> Result<PathBuf> {
    let source = service::data_dir().join("n8n");
    if !source.is_dir() {
        return Ok(PathBuf::new());
    }
    let root = dirs::home_dir().unwrap_or_default().join(VERSIONS).with_file_name("backups");
    let dest = root.join(crate::store::now_ms().to_string());
    let from = source.clone();
    let to = dest.clone();
    tokio::task::spawn_blocking(move || copy_tree(&from, &to)).await??;
    if let Ok(entries) = std::fs::read_dir(&root) {
        let mut names: Vec<PathBuf> =
            entries.flatten().map(|entry| entry.path()).filter(|path| path.is_dir()).collect();
        names.sort();
        for old in names.into_iter().rev().skip(2) {
            let _ = std::fs::remove_dir_all(old);
        }
    }
    Ok(dest)
}

fn copy_tree(from: &Path, to: &Path) -> Result<()> {
    std::fs::create_dir_all(to).with_context(|| format!("creating {}", to.display()))?;
    for entry in std::fs::read_dir(from).with_context(|| format!("reading {}", from.display()))? {
        let entry = entry?;
        let kind = entry.file_type()?;
        let target = to.join(entry.file_name());
        if kind.is_dir() {
            copy_tree(&entry.path(), &target)?;
        } else if kind.is_file() {
            std::fs::copy(entry.path(), &target).with_context(|| format!("backing up {}", entry.path().display()))?;
        }
        // Links in an n8n data folder are not followed; the real files stay where they are.
    }
    Ok(())
}

/// Stops the instance, points it at `dir`, starts it again, and restores the old build when the
/// new one can't come up. The data folder is never part of this: only the app path changes.
async fn activate(n8n: &Arc<N8n>, hub: &Arc<Hub>, dir: &Path) -> Result<()> {
    let old = n8n.settings.locked().path.clone();
    n8n.stop(&hub.store).await;
    set_phase(n8n, "backing up");
    if let Err(error) = backup_data().await {
        n8n.start(hub);
        return Err(error);
    }
    n8n.settings.locked().path = Some(dir.to_path_buf());
    n8n.persist(&hub.store)?;
    if !n8n.enabled() {
        return Ok(());
    }
    n8n.start(hub);
    if let Err(error) = wait_ready(n8n).await {
        n8n.settings.locked().path = old;
        n8n.persist(&hub.store)?;
        n8n.start(hub);
        return Err(error);
    }
    Ok(())
}

async fn wait_ready(n8n: &Arc<N8n>) -> Result<()> {
    let deadline = tokio::time::Instant::now() + READY_TIMEOUT + Duration::from_secs(5);
    loop {
        match n8n.state.locked().clone() {
            State::Running => return Ok(()),
            State::Error(error) => bail!("the new n8n build didn't start: {error}"),
            _ => {}
        }
        if tokio::time::Instant::now() > deadline {
            bail!("the new n8n build didn't answer /healthz; the previous version stays in use.");
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
}

/// One git command, with prompts disabled and a bounded output.
async fn git(root: &Path, args: &[&str], wait: Duration) -> Result<String> {
    let program = backends::which("git").context("Git isn't on this computer's PATH")?;
    let mut command = Command::new(program);
    command.arg("-C").arg(root).args(args).env("GIT_TERMINAL_PROMPT", "0");
    let said = run(command, wait, "git").await?;
    Ok(said)
}

/// Runs a command, keeping the last part of its output for an error sentence.
async fn run(command: Command, wait: Duration, what: &str) -> Result<String> {
    let answer = timeout(wait, crate::agent::process::output::run(command, OUTPUT_CAP))
        .await
        .with_context(|| format!("{what} didn't finish within {} minutes", wait.as_secs() / 60))??;
    let ok = answer["success"].as_bool().unwrap_or(false);
    let stdout = answer["stdout"].as_str().unwrap_or_default();
    let stderr = answer["stderr"].as_str().unwrap_or_default();
    ensure!(ok, "{what} failed: {}", tail(stderr, stdout));
    Ok(stdout.to_owned())
}

fn tail(stderr: &str, stdout: &str) -> String {
    let said = if stderr.trim().is_empty() { stdout } else { stderr };
    let said = said.trim();
    if said.is_empty() {
        return "it gave no reason".into();
    }
    said.chars().rev().take(800).collect::<String>().chars().rev().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tags_from_common_prefixes_name_their_version() {
        assert_eq!(version_of("1.2.3").map(|v| v.to_string()).as_deref(), Some("1.2.3"));
        assert_eq!(version_of("v1.2.3").map(|v| v.to_string()).as_deref(), Some("1.2.3"));
        assert_eq!(version_of("n8n@1.2.3").map(|v| v.to_string()).as_deref(), Some("1.2.3"));
        assert_eq!(version_of("release-1.2.3").map(|v| v.to_string()).as_deref(), Some("1.2.3"));
        assert!(version_of("nightly").is_none());
        assert!(version_of("2026-01-01").is_none());
    }

    #[test]
    fn a_version_folder_never_leaves_the_versions_root() {
        let dir = version_dir("1.2.3").expect("a version");
        assert!(dir.ends_with("1.2.3"));
        assert!(version_dir("../escape").is_err());
        assert!(version_dir("1.2/3").is_err());
        assert!(version_dir("").is_err());
    }

    #[test]
    fn newer_compares_versions_not_text() {
        assert!(is_newer("1.10.0", "1.9.0"));
        assert!(!is_newer("1.9.0", "1.10.0"));
        assert!(is_newer("2.0.0", "1.99.99"));
        assert!(!is_newer("1.0.0", "1.0.0"));
    }

    #[test]
    fn the_newest_tag_wins_and_prereleases_are_left_out() {
        let tags = ["v1.2.3", "v1.10.0", "v2.0.0-beta.1", "nightly"];
        let mut versions: Vec<Semver> =
            tags.iter().filter_map(|tag| version_of(tag)).filter(|v| v.pre.is_empty()).collect();
        versions.sort();
        assert_eq!(versions.last().map(|v| v.to_string()).as_deref(), Some("1.10.0"));
    }
}
