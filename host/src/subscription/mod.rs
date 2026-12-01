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

pub use model::{
    Activity, DAY_MS, Entitlement, Limits, Machine, MachineState, Migration, MigrationState, Plan, State, Usage,
};
pub use provisioner::{ProvisionError, ProvisionRequest, ProvisionResult, Provisioner, adapter, configured_name};

use crate::api::devices::{Caller, Forbidden};
use crate::hub::Hub;
use crate::store::{Store, now_ms};
use anyhow::{Context, Result, bail, ensure};
use serde::Serialize;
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

/// Where a person chooses a plan and manages billing, when the owner configured either.
#[derive(Clone, Debug, Default)]
pub struct Links {
    pub plans: Option<String>,
    pub billing: Option<String>,
}

/// The adapter and whether it can act here.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderView {
    pub name: String,
    pub label: String,
    pub available: bool,
    pub notice: String,
}

/// What the apps may offer; the host enforces the call the same way.
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
#[allow(clippy::struct_excessive_bools, reason = "four independent actions the apps show, sent as JSON")]
pub struct Actions {
    pub can_retry: bool,
    pub can_prepare_migration: bool,
    pub can_choose_plan: bool,
    pub can_manage_billing: bool,
}

/// `subscriptionStatus`, and the answer every action returns.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    pub plan: Plan,
    pub status: State,
    pub provider: ProviderView,
    pub hosted_computer: Option<Machine>,
    pub limits: Limits,
    pub usage: Option<Usage>,
    pub period_end: Option<i64>,
    pub grace_ends_at: Option<i64>,
    pub keep_stopped_until: Option<i64>,
    pub plans_url: Option<String>,
    pub manage_url: Option<String>,
    pub actions: Actions,
    pub migration: Migration,
    pub notice: String,
    pub next_step: String,
    pub activity: Vec<Activity>,
    /// The free default's promise, shown beside every state.
    pub local_notice: String,
    pub billing_notice: String,
    pub limits_notice: String,
    /// Set when the saved plan couldn't be read; the computer is on the free plan, not broken.
    pub warning: Option<String>,
}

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

/// The status every client renders; `local` is false for a paired phone, which doesn't prepare a
/// migration bundle from here.
pub fn status(store: &Store, local: bool) -> Status {
    status_for(store, &links(store), local, now_ms())
}

fn status_value(hub: &Hub, local: bool) -> Result<Value> {
    Ok(serde_json::to_value(status(&hub.store, local))?)
}

/// The status worked out for one moment, with links supplied: the same path tests use.
pub fn status_for(store: &Store, links: &Links, local: bool, now: i64) -> Status {
    let name = configured_name(&stored(store).0);
    let provisioner = adapter(Some(&name));
    status_with(store, links, local, now, provisioner.as_ref())
}

/// The status with one adapter, so a test can supply a fake without a cloud account.
fn status_with(store: &Store, links: &Links, local: bool, now: i64, provisioner: &dyn Provisioner) -> Status {
    let (entitlement, warning) = stored(store);
    let state = entitlement.state_at(now);
    let name = provisioner.name().to_owned();
    let available = provisioner.available();
    let provider = ProviderView {
        name: name.clone(),
        label: if name == "local" { "This computer".into() } else { name },
        available,
        notice: provisioner.notice(),
    };
    let plans_url = links.plans.clone();
    let manage_url = links.billing.clone();
    let migration = migration(store);
    let (notice, next_step) = copy(&entitlement, state, &plans_url);
    let proper_plan = entitlement.plan == Plan::Managed;
    let can_choose_plan = plans_url.is_some() && state != State::Provisioning;
    let can_manage_billing = manage_url.is_some() && proper_plan;
    Status {
        plan: entitlement.plan,
        status: state,
        provider,
        hosted_computer: entitlement.hosted_computer.clone(),
        limits: entitlement.limits.clone(),
        usage: entitlement.usage.clone(),
        period_end: entitlement.period_end,
        grace_ends_at: entitlement.grace_ends_at(),
        keep_stopped_until: entitlement.keep_stopped_until(),
        plans_url,
        manage_url,
        actions: Actions {
            can_retry: proper_plan
                && available
                && matches!(state, State::Provisioning | State::Failed)
                && (state != State::Failed || entitlement.failure_retryable),
            can_prepare_migration: local,
            can_choose_plan,
            can_manage_billing,
        },
        migration,
        notice,
        next_step,
        activity: activity(store),
        local_notice: "This computer keeps working with or without a subscription.".into(),
        billing_notice: if proper_plan {
            "Billing is handled by your plan's provider; no card details reach Codync.".into()
        } else {
            "The app is free. You pay only the provider of the AI agents you use.".into()
        },
        limits_notice: if proper_plan {
            "These limits apply to the hosted computer. They never cap this computer's bots or routines.".into()
        } else {
            "There is no subscription and no hosted allowance; nothing on this computer is capped by a plan.".into()
        },
        warning,
    }
}

/// The one-sentence state and next step every app shows.
fn copy(entitlement: &Entitlement, state: State, plans: &Option<String>) -> (String, String) {
    match state {
        State::LocalOnly => (
            "This computer works on its own. Codync Cloud adds a computer that stays on, without changing what runs here.".into(),
            if plans.is_some() {
                "See plans when you want a hosted computer; nothing here changes until then.".into()
            } else {
                "There's no plan page configured on this computer yet; everything keeps working as it is.".into()
            },
        ),
        State::Provisioning => (
            "Codync is setting up your cloud computer.".into(),
            entitlement
                .last_step
                .clone()
                .unwrap_or_else(|| "It usually takes a few minutes; you can close this screen.".into()),
        ),
        State::Active => (
            "Your Codync Cloud computer is ready.".into(),
            "It appears in your computer list like any other; pair your phone with it as usual.".into(),
        ),
        State::PastDue => (
            "A payment didn't go through. Your cloud computer keeps running during the grace period.".into(),
            "Update billing before the grace period ends to keep it running.".into(),
        ),
        State::Canceled => (
            "Your Codync Cloud plan ended.".into(),
            "This computer and its bots keep working. Choose a plan to start a cloud computer again.".into(),
        ),
        State::Failed => (
            entitlement
                .failure
                .clone()
                .unwrap_or_else(|| "Codync couldn't set up your cloud computer.".into()),
            "Try again. If it keeps failing, contact support with this message.".into(),
        ),
    }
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

/// A configured link: HTTPS, or plain HTTP only on this computer.
fn checked_url(value: &str) -> Option<String> {
    let value = value.trim();
    if value.is_empty() {
        return None;
    }
    let url = url::Url::parse(value).ok()?;
    let local = matches!(url.host_str(), Some("127.0.0.1" | "localhost" | "[::1]"));
    matches!(url.scheme(), "https" | "http" if url.scheme() == "https" || local).then(|| value.to_owned())
}

/// The plan and billing pages the owner configured, in the environment or this computer's kv.
pub fn links(store: &Store) -> Links {
    let link = |env: &str, key: &str| {
        std::env::var(env)
            .ok()
            .and_then(|value| checked_url(&value))
            .or_else(|| store.kv_get(key).and_then(|value| checked_url(&value)))
    };
    Links {
        plans: link("CODYNC_CLOUD_PLANS_URL", "subscription.plansUrl"),
        billing: link("CODYNC_CLOUD_BILLING_URL", "subscription.billingUrl"),
    }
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
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;
    use crate::subscription::provisioner::ProvisionError;
    use futures::future::BoxFuture;
    use serde_json::json;
    use std::sync::Mutex;

    struct Fake {
        name: &'static str,
        available: bool,
        fail: bool,
        frozen: bool,
        calls: Mutex<Vec<String>>,
    }

    impl Fake {
        fn new(fail: bool) -> Self {
            Self { name: "fake", available: true, fail, frozen: false, calls: Mutex::new(Vec::new()) }
        }

        fn provisioning() -> Self {
            Self { frozen: true, ..Self::new(false) }
        }

        fn called(&self, call: &str) -> bool {
            self.calls.lock().unwrap().iter().any(|entry| entry == call)
        }

        fn record(&self, call: &str) {
            self.calls.lock().unwrap().push(call.into());
        }

        fn machine(&self, state: MachineState) -> Machine {
            Machine {
                id: "machine-1".into(),
                name: "Desk".into(),
                state,
                provider: self.name.into(),
                address: Some("10.0.0.4".into()),
                region: None,
                created_at: Some(1),
            }
        }
    }

    impl Provisioner for Fake {
        fn name(&self) -> &str {
            self.name
        }

        fn available(&self) -> bool {
            self.available
        }

        fn notice(&self) -> String {
            "The fake provider is ready.".into()
        }

        fn provision<'a>(&'a self, _request: ProvisionRequest) -> BoxFuture<'a, ProvisionResult<Machine>> {
            self.record("provision");
            Box::pin(async move {
                if self.fail {
                    Err(ProvisionError::failed("The provider ran out of room."))
                } else {
                    Ok(self.machine(if self.frozen { MachineState::Provisioning } else { MachineState::Running }))
                }
            })
        }

        fn describe<'a>(&'a self, _machine: &'a str) -> BoxFuture<'a, ProvisionResult<Machine>> {
            Box::pin(async { Ok(self.machine(MachineState::Running)) })
        }

        fn stop<'a>(&'a self, _machine: &'a str) -> BoxFuture<'a, ProvisionResult<Machine>> {
            self.record("stop");
            Box::pin(async { Ok(self.machine(MachineState::Stopped)) })
        }

        fn destroy<'a>(&'a self, _machine: &'a str) -> BoxFuture<'a, ProvisionResult<()>> {
            self.record("destroy");
            Box::pin(async { Ok(()) })
        }
    }

    fn managed(store: &Store) -> Entitlement {
        let document = Entitlement {
            plan: Plan::Managed,
            status: State::Provisioning,
            provider: Some("fake".into()),
            limits: Limits {
                hosted_computers: 1,
                vcpus: 2,
                memory_gb: 4,
                disk_gb: 40,
                grace_days: 14,
                keep_stopped_days: 30,
                ..Limits::default()
            },
            ..Entitlement::local()
        };
        apply(store, document).unwrap()
    }

    #[test]
    fn the_free_default_is_the_whole_status_without_a_plan() {
        let store = crate::store::tests::temp_store();
        let status = status_for(&store, &Links::default(), true, 10);
        assert_eq!(status.plan, Plan::Local);
        assert_eq!(status.status, State::LocalOnly);
        assert_eq!(status.limits.hosted_computers, 0);
        assert_eq!(status.provider.name, "local");
        assert!(!status.provider.available);
        assert!(status.actions.can_prepare_migration);
        assert!(!status.actions.can_retry);
        assert!(!status.actions.can_manage_billing);
        assert!(status.notice.contains("works on its own"));
        assert!(status.warning.is_none());
        assert!(status.activity.is_empty());
    }

    #[test]
    fn a_phone_may_read_the_status_but_not_prepare_a_migration_here() {
        let store = crate::store::tests::temp_store();
        let status = status_for(&store, &Links::default(), false, 10);
        assert!(!status.actions.can_prepare_migration);
    }

    #[test]
    fn configuring_links_offers_plans_and_billing_without_changing_the_plan() {
        let store = crate::store::tests::temp_store();
        let links = Links {
            plans: Some("https://codync.dev/cloud".into()),
            billing: Some("https://billing.example/me".into()),
        };
        let status = status_for(&store, &links, true, 10);
        assert!(status.actions.can_choose_plan);
        assert!(!status.actions.can_manage_billing, "there is no plan to manage yet");
        assert_eq!(status.plans_url.as_deref(), Some("https://codync.dev/cloud"));
        assert_eq!(status.plan, Plan::Local);
    }

    #[tokio::test]
    async fn a_managed_plan_offers_the_billing_link() {
        let store = crate::store::tests::temp_store();
        managed(&store);
        let links = Links { plans: None, billing: Some("https://billing.example/me".into()) };
        let fake = Fake::new(false);
        let status = status_with(&store, &links, true, 10, &fake);
        assert!(status.actions.can_manage_billing);
        assert_eq!(status.provider.name, "fake");
        assert!(status.provider.available);
        assert!(status.actions.can_retry, "the adapter is available and the plan is provisioning");
    }

    #[test]
    fn a_corrupt_document_falls_back_to_the_free_plan_with_a_warning() {
        let store = crate::store::tests::temp_store();
        store.kv_set(ENTITLEMENT, r#"{"plan":"managed","status":"localOnly"}"#).unwrap();
        let status = status_for(&store, &Links::default(), true, 10);
        assert_eq!(status.status, State::LocalOnly);
        assert!(status.warning.is_some());
    }

    #[tokio::test]
    async fn retrying_without_an_adapter_records_why_and_keeps_the_computer() {
        let store = crate::store::tests::temp_store();
        let local = adapter(None);
        let error = provision_with(&store, local.as_ref(), "Desk", 20).await.unwrap_err();
        assert!(error.to_string().contains("no Codync Cloud plan"), "the free plan has nothing to set up");
        managed(&store);
        store
            .kv_set(
                ENTITLEMENT,
                &serde_json::to_string(&Entitlement { provider: Some("local".into()), ..stored(&store).0 }).unwrap(),
            )
            .unwrap();
        let local = adapter(Some("local"));
        let saved = provision_with(&store, local.as_ref(), "Desk", 21).await.unwrap();
        assert_eq!(saved.status, State::Failed);
        assert!(saved.failure.as_deref().unwrap().contains("no provider configured"));
        assert_eq!(saved.hosted_computer, None);
        assert!(activity(&store).iter().any(|entry| entry.action.contains("failed")));
    }

    #[tokio::test]
    async fn a_successful_provisioning_run_becomes_active_and_records_the_machine() {
        let store = crate::store::tests::temp_store();
        managed(&store);
        let fake = Fake::new(false);
        let saved = provision_with(&store, &fake, "Desk", 30).await.unwrap();
        assert_eq!(saved.status, State::Active);
        assert_eq!(saved.hosted_computer.as_ref().unwrap().id, "machine-1");
        assert!(fake.called("provision"));
        let status = status_for(&store, &Links::default(), true, 31);
        assert_eq!(status.status, State::Active);
        assert!(status.notice.contains("ready"));
        assert!(activity(&store).iter().any(|entry| entry.action.contains("ready")));
    }

    #[tokio::test]
    async fn a_machine_still_starting_stays_provisioning_and_can_be_retried() {
        let store = crate::store::tests::temp_store();
        managed(&store);
        let fake = Fake::provisioning();
        let saved = provision_with(&store, &fake, "Desk", 35).await.unwrap();
        assert_eq!(saved.status, State::Provisioning);
        assert_eq!(saved.hosted_computer.as_ref().unwrap().state, MachineState::Provisioning);
        assert_eq!(saved.last_step.as_deref(), Some("Waiting for the computer to come online"));
        assert!(status_with(&store, &Links::default(), true, 36, &fake).actions.can_retry);
    }

    #[tokio::test]
    async fn refreshing_a_machine_uses_describe_and_never_creates_a_second() {
        let store = crate::store::tests::temp_store();
        let fake = Fake::new(false);
        let mut document = managed(&store);
        document.hosted_computer = Some(fake.machine(MachineState::Provisioning));
        document.status = State::Provisioning;
        apply(&store, document).unwrap();
        let saved = describe_with(&store, &fake, 70).await.unwrap();
        assert_eq!(saved.status, State::Active);
        assert_eq!(saved.hosted_computer.as_ref().unwrap().state, MachineState::Running);
        assert!(!fake.called("provision"), "an existing machine is described, not created again");
    }

    #[tokio::test]
    async fn a_provider_failure_is_kept_as_the_failed_state_and_retry_can_try_again() {
        let store = crate::store::tests::temp_store();
        managed(&store);
        let fake = Fake::new(true);
        let saved = provision_with(&store, &fake, "Desk", 40).await.unwrap();
        assert_eq!(saved.status, State::Failed);
        assert_eq!(saved.failure.as_deref(), Some("The provider ran out of room."));
        let status = status_with(&store, &Links::default(), true, 41, &fake);
        assert!(status.notice.contains("ran out of room"));
        assert!(status.provider.available, "the adapter is configured; only the call failed");
        assert!(status.actions.can_retry);
    }

    #[tokio::test]
    async fn a_lapsed_plan_stops_the_machine_then_destroys_it_after_the_keep_window() {
        let store = crate::store::tests::temp_store();
        let document = Entitlement {
            status: State::Active,
            hosted_computer: Some(Machine {
                id: "machine-1".into(),
                state: MachineState::Running,
                ..Machine::default()
            }),
            period_end: Some(1_000),
            ..managed(&store)
        };
        apply(&store, document).unwrap();
        let fake = Fake::new(false);
        let grace = 1_000 + 14 * DAY_MS;
        let keep = grace + 30 * DAY_MS;
        assert!(!stored(&store).0.needs_lapse(grace), "still inside the grace period");
        sweep_with(&store, &fake, grace + 1).await.unwrap();
        assert!(fake.called("stop"));
        assert_eq!(stored(&store).0.status, State::Canceled);
        assert_eq!(stored(&store).0.hosted_computer.as_ref().unwrap().state, MachineState::Stopped);
        sweep_with(&store, &fake, keep - 1).await.unwrap();
        assert!(!fake.called("destroy"), "the disk is kept until its window ends");
        sweep_with(&store, &fake, keep + 1).await.unwrap();
        assert!(fake.called("destroy"));
        assert_eq!(stored(&store).0.hosted_computer, None);
    }

    #[tokio::test]
    async fn an_unavailable_adapter_leaves_a_lapse_alone() {
        let store = crate::store::tests::temp_store();
        let document = Entitlement {
            status: State::Active,
            hosted_computer: Some(Machine {
                id: "machine-1".into(),
                state: MachineState::Running,
                ..Machine::default()
            }),
            period_end: Some(1_000),
            ..managed(&store)
        };
        apply(&store, document).unwrap();
        let local = adapter(Some("local"));
        sweep_with(&store, local.as_ref(), 1_000 + 100 * DAY_MS).await.unwrap();
        assert_eq!(stored(&store).0.hosted_computer.as_ref().unwrap().state, MachineState::Running);
    }

    #[test]
    fn preparing_a_bundle_records_its_counts_and_never_holds_the_file() {
        let store = crate::store::tests::temp_store();
        let archive = json!({"format": "codync-account", "version": 1,
            "bots": [{"ref": "b1"}, {"ref": "b2"}], "routines": [{"name": "r"}],
            "memory": [{"name": "note"}], "artifacts": []});
        let saved = prepare_with(&store, &archive, 50).unwrap();
        assert_eq!(saved.state, MigrationState::Ready);
        assert_eq!((saved.bots, saved.routines, saved.memory_notes, saved.artifacts), (2, 1, 1, 0));
        assert!(saved.bundle_bytes > 0);
        assert_eq!(migration(&store), saved);
        assert!(activity(&store)[0].action.contains("setup bundle"));
        assert!(store.kv_get("subscription.bundle").is_none(), "the archive itself is never saved");
    }

    #[test]
    fn only_https_or_this_computers_http_counts_as_a_link() {
        assert_eq!(checked_url("https://codync.dev/cloud").as_deref(), Some("https://codync.dev/cloud"));
        assert_eq!(checked_url("http://127.0.0.1:3000/cloud").as_deref(), Some("http://127.0.0.1:3000/cloud"));
        assert_eq!(checked_url("http://codync.dev/cloud"), None);
        assert_eq!(checked_url("javascript:alert(1)"), None);
        assert_eq!(checked_url(""), None);
    }

    #[test]
    fn status_is_json_with_the_names_every_client_reads() {
        let store = crate::store::tests::temp_store();
        let value = serde_json::to_value(status_for(&store, &Links::default(), true, 60)).unwrap();
        assert_eq!(value["plan"], "local");
        assert_eq!(value["status"], "localOnly");
        assert_eq!(value["provider"]["name"], "local");
        assert_eq!(value["limits"]["hostedComputers"], 0);
        assert_eq!(value["actions"]["canPrepareMigration"], true);
        assert_eq!(value["migration"]["state"], "none");
        assert!(value["hostedComputer"].is_null());
    }
}
