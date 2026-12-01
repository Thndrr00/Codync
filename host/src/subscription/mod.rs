//! Codync Cloud: the account's plan, its hosted computer, limits and the way off this computer.
//!
//! The host owns the state and every app reads it through `subscriptionStatus`; the terminal UI,
//! desktop, iPhone and Android show the same sentences. The free default is a local plan, so no
//! other method consults this module and nothing stops working without a subscription. A chosen
//! provider plugs in through [`provisioner::Provisioner`]; until then the local adapter refuses to
//! create a machine instead of pretending to. A verified entitlement (from the cloud's state pull
//! or a provider adapter) replaces the document with [`apply`].

mod model;
mod provisioner;
mod status;

pub use model::{
    Activity, DAY_MS, Entitlement, Limits, Machine, MachineState, Migration, MigrationState, Plan, State, Usage,
};
pub use provisioner::{ProvisionError, ProvisionRequest, ProvisionResult, Provisioner, adapter, configured_name};
pub use status::{Actions, Links, ProviderView, Status, links, status, status_for};

use crate::api::devices::{Caller, Forbidden};
use crate::hub::Hub;
use crate::store::{Store, now_ms};
use anyhow::{Context, Result, bail, ensure};
use serde_json::Value;
use std::sync::Arc;
use std::time::Duration;

/// Methods this module answers (see `api::host`).
pub const METHODS: &[&str] = &["subscriptionStatus", "retrySubscriptionProvisioning", "prepareSubscriptionMigration"];

const ENTITLEMENT: &str = "subscription.entitlement";
const MIGRATION: &str = "subscription.migration";
const ACTIVITY: &str = "subscription.activity";
const ACTIVITY_LIMIT: usize = 20;
/// The recommended first machine when a plan doesn't publish its own size.
const DEFAULT_VCPUS: u32 = 2;
const DEFAULT_MEMORY_GB: u32 = 4;
const DEFAULT_DISK_GB: u32 = 40;
/// How often the background sweep checks a lapsed plan.
const SWEEP: Duration = Duration::from_secs(10 * 60);

/// `subscriptionStatus {}` → the plan, limits and hosted computer. `retrySubscriptionProvisioning
/// {}` asks the provider again after a failure. `prepareSubscriptionMigration {}` records that a
/// setup bundle is ready to import on a hosted computer (the file itself is `exportAccount`).
pub async fn call(hub: &Arc<Hub>, caller: &Caller, method: &str, _b: &Value) -> Result<Value> {
    let local = matches!(caller, Caller::Local);
    match method {
        "subscriptionStatus" => status_value(hub, local),
        "retrySubscriptionProvisioning" => retry(hub, local).await,
        "prepareSubscriptionMigration" => {
            if !local {
                return Err(Forbidden.into());
            }
            prepare(hub).await
        }
        other => bail!("unknown subscription method {other}"),
    }
}

fn status_value(hub: &Hub, local: bool) -> Result<Value> {
    Ok(serde_json::to_value(status(&hub.store, local))?)
}

/// The saved plan, or the free default with a warning when it can't be read.
pub fn stored(store: &Store) -> (Entitlement, Option<String>) {
    let Some(text) = store.kv_get(ENTITLEMENT) else { return (Entitlement::local(), None) };
    match serde_json::from_str::<Entitlement>(&text) {
        Ok(document) => match document.sane() {
            Ok(document) => (document, None),
            Err(error) => {
                tracing::warn!(%error, "the saved subscription is incomplete");
                (
                    Entitlement::local(),
                    Some("The saved plan was incomplete, so this computer is on the free plan. Choose a plan again to replace it.".into()),
                )
            }
        },
        Err(error) => {
            tracing::warn!(%error, "the saved subscription couldn't be read");
            (
                Entitlement::local(),
                Some("The saved plan couldn't be read, so this computer is on the free plan. Choose a plan again to replace it.".into()),
            )
        }
    }
}

/// Replaces the document after a provider or the cloud verified it, and records what changed.
pub fn apply(store: &Store, document: Entitlement) -> Result<Entitlement> {
    let (previous, _) = stored(store);
    let next = document.sane()?;
    store.kv_set(ENTITLEMENT, &serde_json::to_string(&next)?)?;
    if let Some(action) = transition(&previous, &next) {
        record(store, &action)?;
    }
    Ok(next)
}

/// A short, user-facing sentence for a change, or `None` when nothing changed.
fn transition(previous: &Entitlement, next: &Entitlement) -> Option<String> {
    if previous.plan != next.plan {
        return Some(match next.plan {
            Plan::Managed => "Added a Codync Cloud plan".into(),
            Plan::Local => "Removed the Codync Cloud plan".into(),
        });
    }
    if previous.status != next.status {
        return Some(
            match next.status {
                State::LocalOnly => "Back on the free plan",
                State::Provisioning => "Started creating the cloud computer",
                State::Active => "The cloud computer is ready",
                State::PastDue => "A payment didn't go through",
                State::Canceled => "The Codync Cloud plan ended",
                State::Failed => "Creating the cloud computer failed",
            }
            .into(),
        );
    }
    if previous.hosted_computer.as_ref().map(|machine| machine.state)
        != next.hosted_computer.as_ref().map(|machine| machine.state)
    {
        return Some("The cloud computer changed state".into());
    }
    None
}

/// The last migration note, defaulted when absent or unreadable.
pub fn migration(store: &Store) -> Migration {
    let Some(text) = store.kv_get(MIGRATION) else { return Migration::default() };
    match serde_json::from_str::<Migration>(&text) {
        Ok(migration) => migration,
        Err(error) => {
            tracing::warn!(%error, "the saved migration note couldn't be read");
            Migration::default()
        }
    }
}

/// The recorded decisions, newest first.
pub fn activity(store: &Store) -> Vec<Activity> {
    let Some(text) = store.kv_get(ACTIVITY) else { return Vec::new() };
    match serde_json::from_str::<Vec<Activity>>(&text) {
        Ok(list) => list.into_iter().take(ACTIVITY_LIMIT).collect(),
        Err(error) => {
            tracing::warn!(%error, "the saved subscription activity couldn't be read");
            Vec::new()
        }
    }
}

fn record(store: &Store, action: &str) -> Result<()> {
    let mut list = activity(store);
    list.insert(0, Activity { at: now_ms(), action: action.to_owned() });
    list.truncate(ACTIVITY_LIMIT);
    store.kv_set(ACTIVITY, &serde_json::to_string(&list)?)
}

/// `retrySubscriptionProvisioning {}`: asks the configured adapter to create the machine again.
async fn retry(hub: &Arc<Hub>, local: bool) -> Result<Value> {
    let (current, _) = stored(&hub.store);
    ensure!(current.plan == Plan::Managed, "This computer has no Codync Cloud plan to set up.");
    ensure!(
        matches!(current.status, State::Provisioning | State::Failed),
        "Your cloud computer isn't waiting to be set up."
    );
    let name = configured_name(&current);
    let provisioner = adapter(Some(&name));
    if !provisioner.available() {
        // Recorded as the plan's failure reason: the apps show it in place, not as a passing toast.
        record(&hub.store, "Tried to set up the cloud computer again")?;
        apply(
            &hub.store,
            Entitlement {
                status: State::Failed,
                failure: Some(provisioner.notice()),
                failure_retryable: false,
                last_step: None,
                updated_at: now_ms(),
                ..current
            },
        )?;
        return status_value(hub, local);
    }
    if current.hosted_computer.is_some() {
        describe_with(&hub.store, provisioner.as_ref(), now_ms()).await?;
    } else {
        provision_with(&hub.store, provisioner.as_ref(), &crate::service::host_name(), now_ms()).await?;
    }
    status_value(hub, local)
}

/// Asks the provider how a machine already recorded is doing, and saves its answer. This is the
/// retry path for a machine that exists: it never creates a second one.
pub(crate) async fn describe_with(store: &Store, provisioner: &dyn Provisioner, now: i64) -> Result<Entitlement> {
    let (mut current, _) = stored(store);
    ensure!(current.plan == Plan::Managed, "This computer has no Codync Cloud plan to check.");
    let Some(machine) = current.hosted_computer.clone() else {
        bail!("This plan has no cloud computer to check.");
    };
    match provisioner.describe(&machine.id).await {
        Ok(machine) => {
            current.hosted_computer = Some(machine.clone());
            current.status = match machine.state {
                MachineState::Running => State::Active,
                MachineState::Failed => State::Failed,
                MachineState::Provisioning | MachineState::Stopped => State::Provisioning,
            };
            let provider_name = provisioner.name();
            current.failure = (current.status == State::Failed)
                .then(|| format!("The {provider_name} provider couldn't start the computer."));
            current.failure_retryable = true;
            current.last_step =
                (current.status == State::Provisioning).then(|| "Waiting for the computer to come online".into());
        }
        Err(error) => {
            current.status = State::Failed;
            current.failure = Some(error.message);
            current.failure_retryable = error.retryable;
            current.last_step = None;
        }
    }
    current.updated_at = now;
    apply(store, current)
}

/// Creates the machine through `provisioner` and saves what it answered. Split from [`retry`] so
/// tests can drive a fake adapter without a cloud account.
pub(crate) async fn provision_with(
    store: &Store,
    provisioner: &dyn Provisioner,
    machine_name: &str,
    now: i64,
) -> Result<Entitlement> {
    let (mut current, _) = stored(store);
    ensure!(current.plan == Plan::Managed, "This computer has no Codync Cloud plan to set up.");
    ensure!(
        matches!(current.status, State::Provisioning | State::Failed),
        "Your cloud computer isn't waiting to be set up."
    );
    ensure!(current.hosted_computer.is_none(), "Your cloud computer is already being set up.");
    let limits = current.limits.clone();
    current.status = State::Provisioning;
    current.failure = None;
    current.failure_retryable = true;
    current.last_step = Some("Requesting a computer".into());
    current.updated_at = now;
    store.kv_set(ENTITLEMENT, &serde_json::to_string(&current)?)?;
    record(store, "Asked the provider to create the cloud computer")?;
    let provider_name = provisioner.name();
    let request = ProvisionRequest {
        name: machine_name.to_owned(),
        vcpus: if limits.vcpus == 0 { DEFAULT_VCPUS } else { limits.vcpus },
        memory_gb: if limits.memory_gb == 0 { DEFAULT_MEMORY_GB } else { limits.memory_gb },
        disk_gb: if limits.disk_gb == 0 { DEFAULT_DISK_GB } else { limits.disk_gb },
        region: None,
    };
    match provisioner.provision(request).await {
        Ok(machine) => {
            current.hosted_computer = Some(machine.clone());
            current.status = match machine.state {
                MachineState::Running => State::Active,
                MachineState::Failed => State::Failed,
                MachineState::Provisioning | MachineState::Stopped => State::Provisioning,
            };
            current.failure = (current.status == State::Failed)
                .then(|| format!("The {provider_name} provider couldn't start the computer."));
            current.failure_retryable = true;
            current.last_step =
                (current.status == State::Provisioning).then(|| "Waiting for the computer to come online".into());
        }
        Err(error) => {
            current.status = State::Failed;
            current.failure = Some(error.message);
            current.failure_retryable = error.retryable;
            current.last_step = None;
        }
    }
    current.provider = Some(provisioner.name().to_owned());
    current.updated_at = now;
    apply(store, current)
}

/// `prepareSubscriptionMigration {}`: builds the same portable file `exportAccount` answers, counts
/// it so every app can show what a hosted computer would receive, and records that it is ready.
async fn prepare(hub: &Arc<Hub>) -> Result<Value> {
    let hub = Arc::clone(hub);
    let archive = {
        let hub = Arc::clone(&hub);
        tokio::task::spawn_blocking(move || crate::account_archive::archive(&hub))
            .await
            .context("reading the account archive")??
    };
    prepare_with(&hub.store, &archive, now_ms())?;
    status_value(&hub, true)
}

/// Records the bundle prepared at `now`; split out so tests need no hub or file system.
pub(crate) fn prepare_with(store: &Store, archive: &Value, now: i64) -> Result<Migration> {
    let count = |key: &str| archive[key].as_array().map_or(0, Vec::len);
    let migration = Migration {
        state: MigrationState::Ready,
        exported_at: Some(now),
        bundle_bytes: u64::try_from(serde_json::to_vec(archive)?.len()).unwrap_or(u64::MAX),
        bots: count("bots"),
        routines: count("routines"),
        memory_notes: count("memory"),
        artifacts: count("artifacts"),
    };
    store.kv_set(MIGRATION, &serde_json::to_string(&migration)?)?;
    record(store, "Prepared a setup bundle to move this computer")?;
    Ok(migration)
}

/// Starts the background sweep with the rest of the host's services.
pub async fn run(hub: Arc<Hub>) {
    let mut tick = tokio::time::interval(SWEEP);
    tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    loop {
        tick.tick().await;
        if let Err(error) = sweep(&hub).await {
            tracing::warn!(error = format!("{error:#}"), "couldn't apply a lapsed cloud plan");
        }
    }
}

/// Stops a machine whose grace period ended, then deletes it after its keep window.
pub async fn sweep(hub: &Hub) -> Result<()> {
    let (current, _) = stored(&hub.store);
    let name = configured_name(&current);
    let provisioner = adapter(Some(&name));
    sweep_with(&hub.store, provisioner.as_ref(), now_ms()).await
}

/// The sweep against one adapter, split out for tests.
pub(crate) async fn sweep_with(store: &Store, provisioner: &dyn Provisioner, now: i64) -> Result<()> {
    let (mut current, _) = stored(store);
    if !current.needs_lapse(now) || !provisioner.available() {
        return Ok(());
    }
    let Some(machine) = current.hosted_computer.clone() else { return Ok(()) };
    match machine.state {
        MachineState::Running | MachineState::Provisioning => match provisioner.stop(&machine.id).await {
            Ok(stopped) => {
                current.hosted_computer = Some(stopped);
                current.status = State::Canceled;
                current.updated_at = now;
                apply(store, current)?;
            }
            Err(error) => tracing::warn!(%error, machine = machine.id, "couldn't stop a lapsed cloud computer"),
        },
        MachineState::Stopped if current.keep_stopped_until().is_some_and(|until| now > until) => {
            match provisioner.destroy(&machine.id).await {
                Ok(()) => {
                    current.hosted_computer = None;
                    current.status = State::Canceled;
                    current.updated_at = now;
                    apply(store, current)?;
                }
                Err(error) => {
                    tracing::warn!(%error, machine = machine.id, "couldn't delete a lapsed cloud computer")
                }
            }
        }
        MachineState::Stopped | MachineState::Failed => {}
    }
    Ok(())
}

#[cfg(test)]
mod tests;
