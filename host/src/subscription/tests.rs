//! The subscription's tests, kept out of the lifecycle file.

#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::status::status_with;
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
    let links =
        Links { plans: Some("https://codync.dev/cloud".into()), billing: Some("https://billing.example/me".into()) };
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
        hosted_computer: Some(Machine { id: "machine-1".into(), state: MachineState::Running, ..Machine::default() }),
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
        hosted_computer: Some(Machine { id: "machine-1".into(), state: MachineState::Running, ..Machine::default() }),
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
