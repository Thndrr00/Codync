//! ComfyUI's managed maintenance: a data backup, a fast-forward of the checkout's git upstream,
//! and the rollback to the commit the last update replaced. Git is the person's own checkout; nothing
//! is downloaded except what `git fetch` and `git pull` already would.

use super::{ComfyUI, KV_PREVIOUS, State, backup};
use crate::LockExt;
use crate::hub::Hub;
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;
use tokio::process::Command;

impl ComfyUI {
    /// `backupComfy`: a backup of the person's data; a running service pauses while it reads.
    pub async fn backup_now(self: &Arc<Self>) -> Result<Value> {
        let _maintenance = self.maintenance.lock().await;
        let path = self.settings.locked().path.clone().context("Choose the ComfyUI install folder first.")?;
        let was_running = matches!(*self.state.locked(), State::Running);
        if was_running {
            self.generation.fetch_add(1, Ordering::SeqCst);
            self.stop_process().await;
            self.set_state(State::Stopped);
        }
        let written = backup::now(&path, "manual");
        if was_running {
            self.start();
        }
        let written = written?;
        let mut answer = backup::list();
        answer["created"] = json!(written.map(|path| path.to_string_lossy().into_owned()));
        Ok(answer)
    }

    /// `comfyUpdate`: the checkout's commit and whether its upstream moved.
    pub async fn update_info(&self) -> Value {
        let Some(path) = self.settings.locked().path.clone() else {
            return json!({"manageable": false, "message": "Choose the ComfyUI install folder first."});
        };
        let mut value = tokio::task::spawn_blocking(move || update_info(&path)).await.unwrap_or_else(
            |error| json!({"manageable": false, "message": format!("Couldn't read the ComfyUI checkout: {error}")}),
        );
        if let Some(previous) = self.previous.locked().clone() {
            value["previous"] = json!(previous);
        }
        value
    }

    /// `comfyUpdateCheck`: fetches the upstream and reports the new commit; changes nothing.
    pub async fn update_check(self: &Arc<Self>) -> Result<Value> {
        let _maintenance = self.maintenance.lock().await;
        let path = self.git_path()?;
        let fetched = tokio::time::timeout(Duration::from_secs(90), git(&path, &["fetch", "--quiet", "origin"])).await;
        match fetched {
            Ok(Ok(())) => {}
            Ok(Err(error)) => bail!("Couldn't check ComfyUI's upstream: {error:#}"),
            Err(_) => bail!("ComfyUI's upstream took too long to answer; try again."),
        }
        Ok(update_info(&path))
    }

    /// `comfyUpdateApply`: backs up the person's data, fast-forwards the checkout and restarts it.
    pub async fn update_apply(self: &Arc<Self>, hub: &Arc<Hub>) -> Result<Value> {
        let _maintenance = self.maintenance.lock().await;
        let path = self.git_path()?;
        let was_running = matches!(*self.state.locked(), State::Running) || self.enabled();
        let before = git_text(&path, &["rev-parse", "HEAD"]).await?;
        if was_running {
            self.generation.fetch_add(1, Ordering::SeqCst);
            self.stop_process().await;
            self.set_state(State::Stopped);
        }
        if let Err(error) = backup::now(&path, "before-update") {
            if was_running {
                self.start();
            }
            return Err(error.context("backing up ComfyUI before its update"));
        }
        let pulled = tokio::time::timeout(Duration::from_mins(10), git(&path, &["pull", "--ff-only"]));
        match pulled {
            Ok(Ok(())) => {}
            Ok(Err(error)) => {
                if was_running {
                    self.start();
                }
                bail!("ComfyUI's update didn't apply: {error:#}. Its folder and your workflows are unchanged.");
            }
            Err(_) => {
                if was_running {
                    self.start();
                }
                bail!("ComfyUI's update took too long and was left unfinished. Its folder is unchanged.");
            }
        }
        hub.store.kv_set(KV_PREVIOUS, before.trim())?;
        *self.previous.locked() = Some(before.trim().to_owned());
        if was_running {
            self.start();
        }
        let mut answer = update_info(&path);
        answer["previous"] = json!(before.trim());
        answer["updated"] = json!(true);
        answer["backup"] = backup::newest().unwrap_or(Value::Null);
        Ok(answer)
    }

    /// `comfyRollback`: returns the checkout to the commit the last update replaced.
    pub async fn rollback(self: &Arc<Self>, hub: &Arc<Hub>) -> Result<Value> {
        let _maintenance = self.maintenance.lock().await;
        let path = self.git_path()?;
        let previous = hub
            .store
            .kv_get(KV_PREVIOUS)
            .filter(|commit| !commit.trim().is_empty())
            .context("There's no previous ComfyUI commit to return to.")?;
        let was_running = self.enabled();
        if was_running {
            self.generation.fetch_add(1, Ordering::SeqCst);
            self.stop_process().await;
            self.set_state(State::Stopped);
        }
        if let Err(error) = backup::now(&path, "before-rollback") {
            if was_running {
                self.start();
            }
            return Err(error.context("backing up ComfyUI before its rollback"));
        }
        if let Err(error) = git(&path, &["reset", "--hard", previous.trim()]).await {
            if was_running {
                self.start();
            }
            return Err(error.context("returning ComfyUI to its previous commit"));
        }
        hub.store.kv_delete(KV_PREVIOUS)?;
        *self.previous.locked() = None;
        if was_running {
            self.start();
        }
        let mut answer = update_info(&path);
        answer["rolledBack"] = json!(true);
        Ok(answer)
    }

    fn git_path(&self) -> Result<PathBuf> {
        let path = self.settings.locked().path.clone().context("Choose the ComfyUI install folder first.")?;
        ensure!(path.join(".git").exists(), "This ComfyUI folder isn't a git checkout, so Codync can't update it.");
        Ok(path)
    }
}

/// The checkout's current and upstream commit, read without fetching.
fn update_info(path: &Path) -> Value {
    if !path.join(".git").exists() {
        return json!({"manageable": false, "message": "This ComfyUI folder isn't a git checkout, so Codync can't update it."});
    }
    let head = sync_git(path, &["rev-parse", "--short", "HEAD"]);
    let upstream = sync_git(path, &["rev-parse", "--short", "@{u}"]);
    let branch = sync_git(path, &["rev-parse", "--abbrev-ref", "--symbolic-full-name", "@{u}"]);
    let (Ok(head), Ok(upstream)) = (head, upstream) else {
        return json!({
            "manageable": false,
            "message": "This ComfyUI checkout has no upstream branch to update from.",
        });
    };
    let installed = head.trim().to_owned();
    let latest = upstream.trim().to_owned();
    let update_available = installed != latest;
    json!({
        "manageable": true,
        "installed": installed,
        "latest": latest,
        "upstream": branch.map(|value| value.trim().to_owned()).unwrap_or_default(),
        "updateAvailable": update_available,
        "backup": backup::newest(),
    })
}

fn sync_git(path: &Path, args: &[&str]) -> Result<String> {
    let output = std::process::Command::new("git").args(args).current_dir(path).output()?;
    ensure!(output.status.success(), "git {} failed", args.join(" "));
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

async fn git_text(path: &Path, args: &[&str]) -> Result<String> {
    let output = git_output(path, args).await?;
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

async fn git(path: &Path, args: &[&str]) -> Result<()> {
    git_output(path, args).await.map(|_| ())
}

async fn git_output(path: &Path, args: &[&str]) -> Result<std::process::Output> {
    let output = Command::new("git").args(args).current_dir(path).output().await.context("running git")?;
    ensure!(
        output.status.success(),
        "git {} failed: {}",
        args.join(" "),
        String::from_utf8_lossy(&output.stderr).trim()
    );
    Ok(output)
}
