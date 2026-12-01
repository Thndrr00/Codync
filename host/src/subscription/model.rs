//! The subscription's plan, state, limits, usage, hosted computer and migration note.
//!
//! A computer with no plan is the free default: `plan: local`, `status: localOnly`, every hosted
//! limit at zero. Nothing else in the host reads this module, so the app, its bots, routines and
//! approvals keep working exactly as before without a subscription. A provider adapter (or the
//! cloud relay's state pull) replaces the document through [`super::apply`]; a hand-edited store
//! is normalized so it can't claim more than the model allows.

use anyhow::{Result, bail, ensure};
use serde::{Deserialize, Serialize};

/// The account's plan. `Local` is the free computer the person runs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Plan {
    #[default]
    Local,
    Managed,
}

/// Where the subscription stands. `LocalOnly` is the free default, not an error.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum State {
    #[default]
    LocalOnly,
    Provisioning,
    Active,
    PastDue,
    Canceled,
    Failed,
}

/// The provider's view of the hosted machine.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MachineState {
    #[default]
    Provisioning,
    Running,
    Stopped,
    Failed,
}

/// What a managed plan includes. Zero means "not included or not reported", never "unlimited".
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Limits {
    pub hosted_computers: u32,
    pub vcpus: u32,
    pub memory_gb: u32,
    pub disk_gb: u32,
    /// Fair-use CPU hours in the billing period; `0` when the plan doesn't publish one.
    pub cpu_hours_per_month: f64,
    /// Fair-use storage in GiB; `0` when the plan doesn't publish one.
    pub storage_gb: f64,
    pub backup_days: u32,
    /// Read-only days after the period ends before the computer stops.
    pub grace_days: u32,
    /// Days a stopped computer's disk is kept before it is destroyed.
    pub keep_stopped_days: u32,
}

impl Limits {
    /// The free plan's limits: nothing hosted, nothing metered.
    #[must_use]
    pub fn local() -> Self {
        Self::default()
    }

    /// Clamps what a provider sent into ranges the apps and the adapter can handle.
    #[must_use]
    pub fn sane(self) -> Self {
        Self {
            hosted_computers: self.hosted_computers.min(8),
            vcpus: self.vcpus.min(64),
            memory_gb: self.memory_gb.min(512),
            disk_gb: self.disk_gb.min(4096),
            cpu_hours_per_month: finite(self.cpu_hours_per_month).min(100_000.0),
            storage_gb: finite(self.storage_gb).min(100_000.0),
            backup_days: self.backup_days.min(3650),
            grace_days: self.grace_days.min(180),
            keep_stopped_days: self.keep_stopped_days.min(3650),
        }
    }
}

/// What the provider reports for the billing period.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Usage {
    pub cpu_hours: f64,
    pub storage_gb: f64,
    pub hosted_computers: u32,
    pub period_start: Option<i64>,
    pub period_end: Option<i64>,
}

impl Usage {
    fn sane(self) -> Self {
        Self {
            cpu_hours: finite(self.cpu_hours),
            storage_gb: finite(self.storage_gb),
            hosted_computers: self.hosted_computers.min(8),
            period_start: self.period_start.filter(|at| *at > 0),
            period_end: self.period_end.filter(|at| *at > 0),
        }
    }
}

/// A computer the provider created for this account.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Machine {
    pub id: String,
    pub name: String,
    pub state: MachineState,
    pub provider: String,
    pub address: Option<String>,
    pub region: Option<String>,
    pub created_at: Option<i64>,
}

impl Default for Machine {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            state: MachineState::default(),
            provider: String::new(),
            address: None,
            region: None,
            created_at: None,
        }
    }
}

impl Machine {
    fn sane(mut self) -> Result<Self> {
        self.id = clean(&self.id, "a hosted computer id", 128)?;
        ensure!(!self.id.is_empty(), "The plan names a hosted computer without an id");
        self.name = clean(&self.name, "a hosted computer name", 120)?;
        if self.name.is_empty() {
            self.name = "Codync Cloud".into();
        }
        self.provider = clean(&self.provider, "a provider name", 64)?;
        self.address = self
            .address
            .map(|value| clean(&value, "a hosted computer address", 255))
            .transpose()?
            .filter(|v| !v.is_empty());
        self.region = self.region.map(|value| clean(&value, "a region", 64)).transpose()?.filter(|v| !v.is_empty());
        self.created_at = self.created_at.filter(|at| *at > 0);
        Ok(self)
    }
}

/// Whether a bundle of this account is ready to import on a hosted computer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MigrationState {
    #[default]
    None,
    Ready,
}

/// The last migration bundle this computer prepared. The file itself comes from `exportAccount`
/// and is never kept here: it holds bot instructions and memory, but no credentials.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Migration {
    pub state: MigrationState,
    pub exported_at: Option<i64>,
    pub bundle_bytes: u64,
    pub bots: usize,
    pub routines: usize,
    pub memory_notes: usize,
    pub artifacts: usize,
}

/// The saved subscription document. Everything is defaulted so an older or partial document is
/// still readable; [`Entitlement::sane`] then makes it consistent.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Entitlement {
    pub plan: Plan,
    pub status: State,
    /// The adapter that creates and manages the machine, such as `local`. The free plan has none.
    pub provider: Option<String>,
    pub hosted_computer: Option<Machine>,
    pub limits: Limits,
    pub usage: Option<Usage>,
    /// When the paid period ends, in milliseconds since the Unix epoch.
    pub period_end: Option<i64>,
    /// The provider's one-sentence reason while `status` is `failed`.
    pub failure: Option<String>,
    /// Whether asking the provider again could work; `false` hides the retry action.
    #[serde(default = "retryable_default")]
    pub failure_retryable: bool,
    /// What the provider is doing while `status` is `provisioning`.
    pub last_step: Option<String>,
    pub updated_at: i64,
}

impl Default for Entitlement {
    fn default() -> Self {
        Self::local()
    }
}

impl Entitlement {
    /// The free default: this computer works on its own, with no hosted allowance.
    #[must_use]
    pub fn local() -> Self {
        Self {
            plan: Plan::Local,
            status: State::LocalOnly,
            provider: None,
            hosted_computer: None,
            limits: Limits::local(),
            usage: None,
            period_end: None,
            failure: None,
            failure_retryable: true,
            last_step: None,
            updated_at: 0,
        }
    }

    /// A document from the cloud or a provider adapter. It must name both its plan and its state:
    /// a partial document must not silently downgrade a paid plan to the free one.
    pub fn from_provider(value: &serde_json::Value) -> Result<Self> {
        ensure!(value.get("plan").is_some(), "An entitlement must name its plan");
        ensure!(value.get("status").is_some(), "An entitlement must name its status");
        let document: Self = serde_json::from_value(value.clone())
            .map_err(|error| anyhow::anyhow!("The entitlement is unreadable: {error}"))?;
        document.sane()
    }

    /// Makes a provider document consistent: the free plan can't carry a machine, a managed plan
    /// must name a state other than `localOnly`, and every field stays within the model.
    pub fn sane(mut self) -> Result<Self> {
        if self.plan == Plan::Local {
            return Ok(Self::local());
        }
        ensure!(self.status != State::LocalOnly, "A managed plan needs a status other than localOnly");
        self.provider =
            self.provider.map(|name| clean(&name, "a provider name", 64)).transpose()?.filter(|name| !name.is_empty());
        self.limits = self.limits.sane();
        // A managed plan with no hosted allowance is a malformed document, not a zero-computer plan.
        if self.limits.hosted_computers == 0 {
            self.limits.hosted_computers = 1;
        }
        self.hosted_computer = self.hosted_computer.map(Machine::sane).transpose()?;
        self.usage = self.usage.map(Usage::sane);
        self.period_end = self.period_end.filter(|at| *at > 0);
        self.failure =
            self.failure.map(|text| clean(&text, "a failure reason", 500)).transpose()?.filter(|v| !v.is_empty());
        if self.status != State::Failed {
            self.failure = None;
            self.failure_retryable = true;
        }
        self.last_step =
            self.last_step.map(|text| clean(&text, "a provisioning step", 200)).transpose()?.filter(|v| !v.is_empty());
        if self.status != State::Provisioning {
            self.last_step = None;
        }
        Ok(self)
    }

    /// When the read-only grace period ends: the period end plus the plan's grace days.
    pub fn grace_ends_at(&self) -> Option<i64> {
        self.period_end.map(|end| end + i64::from(self.limits.grace_days) * DAY_MS)
    }

    /// When a stopped computer's disk is deleted, after the grace period.
    pub fn keep_stopped_until(&self) -> Option<i64> {
        self.grace_ends_at().map(|end| end + i64::from(self.limits.keep_stopped_days) * DAY_MS)
    }

    /// The status as of `now`: a plan whose grace period passed is canceled even before the
    /// background sweep has told the provider.
    pub fn state_at(&self, now: i64) -> State {
        match self.status {
            State::Active | State::PastDue if self.grace_ends_at().is_some_and(|end| now > end) => State::Canceled,
            other => other,
        }
    }

    /// Whether the provider may still report a machine that needs stopping or deleting.
    pub fn needs_lapse(&self, now: i64) -> bool {
        self.plan == Plan::Managed
            && self.state_at(now) == State::Canceled
            && self.hosted_computer.as_ref().is_some_and(|m| m.state != MachineState::Failed)
    }
}

/// One recorded subscription decision, newest first in the status.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Activity {
    pub at: i64,
    pub action: String,
}

/// Milliseconds in a day.
pub const DAY_MS: i64 = 24 * 60 * 60 * 1000;

/// A finite, non-negative number: JSON has no NaN, and a negative usage is meaningless.
fn finite(value: f64) -> f64 {
    if value.is_finite() { value.max(0.0) } else { 0.0 }
}

/// A plan that has never reported a failure may be retried once it fails.
fn retryable_default() -> bool {
    true
}

/// A trimmed string without control characters, refused past its limit.
fn clean(value: &str, what: &str, max: usize) -> Result<String> {
    let value = value.trim();
    ensure!(value.chars().count() <= max, "{what} is at most {max} characters");
    if value.chars().any(char::is_control) {
        bail!("{what} can't hold control characters");
    }
    Ok(value.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_free_default_has_no_hosted_allowance() {
        let local = Entitlement::local();
        assert_eq!(local.plan, Plan::Local);
        assert_eq!(local.status, State::LocalOnly);
        assert_eq!(local.limits.hosted_computers, 0);
        assert_eq!(local.hosted_computer, None);
        assert_eq!(local.state_at(9_999_999_999_999), State::LocalOnly);
        assert!(!local.needs_lapse(9_999_999_999_999));
    }

    #[test]
    fn a_provider_document_must_name_its_plan_and_state() {
        let missing = serde_json::json!({"hostedComputer": {"id": "m1"}});
        assert!(Entitlement::from_provider(&missing).is_err());
        let partial = serde_json::json!({"plan": "managed"});
        assert!(Entitlement::from_provider(&partial).is_err());
        let complete = serde_json::json!({"plan": "managed", "status": "active",
            "provider": "fake", "limits": {"hostedComputers": 1}});
        let document = Entitlement::from_provider(&complete).unwrap();
        assert_eq!(document.plan, Plan::Managed);
        assert_eq!(document.status, State::Active);
        assert_eq!(document.limits.hosted_computers, 1);
    }

    #[test]
    fn a_local_document_can_not_smuggle_in_a_machine() {
        let document = Entitlement {
            plan: Plan::Local,
            status: State::Active,
            provider: Some("boat".into()),
            hosted_computer: Some(Machine { id: "m1".into(), ..Machine::default() }),
            limits: Limits { hosted_computers: 4, ..Limits::default() },
            ..Entitlement::local()
        };
        assert_eq!(document.sane().unwrap(), Entitlement::local());
    }

    #[test]
    fn a_managed_plan_is_normalized_and_keeps_its_machine() {
        let document = Entitlement {
            plan: Plan::Managed,
            status: State::Active,
            provider: Some(" boat ".into()),
            hosted_computer: Some(Machine {
                id: " m1 ".into(),
                name: " ".into(),
                state: MachineState::Running,
                provider: " boat ".into(),
                ..Machine::default()
            }),
            limits: Limits { hosted_computers: 0, cpu_hours_per_month: f64::NAN, grace_days: 400, ..Limits::default() },
            usage: Some(Usage { cpu_hours: -3.0, ..Usage::default() }),
            period_end: Some(1_000),
            last_step: Some(" old step ".into()),
            ..Entitlement::local()
        }
        .sane()
        .unwrap();
        assert_eq!(document.plan, Plan::Managed);
        assert_eq!(document.provider.as_deref(), Some("boat"));
        assert_eq!(document.hosted_computer.as_ref().unwrap().id, "m1");
        assert_eq!(document.hosted_computer.as_ref().unwrap().name, "Codync Cloud");
        assert_eq!(document.limits.hosted_computers, 1);
        assert!(document.limits.cpu_hours_per_month.abs() < f64::EPSILON);
        assert_eq!(document.limits.grace_days, 180);
        assert!(document.usage.unwrap().cpu_hours.abs() < f64::EPSILON);
        assert_eq!(document.last_step, None, "a step belongs to provisioning only");
    }

    #[test]
    fn a_managed_plan_without_a_state_is_refused() {
        let document = Entitlement { plan: Plan::Managed, status: State::LocalOnly, ..Entitlement::local() };
        assert!(document.sane().is_err());
    }

    #[test]
    fn a_period_past_its_grace_is_canceled_and_asks_for_a_lapse() {
        let document = Entitlement {
            plan: Plan::Managed,
            status: State::Active,
            provider: Some("local".into()),
            hosted_computer: Some(Machine { id: "m1".into(), state: MachineState::Running, ..Machine::default() }),
            limits: Limits { hosted_computers: 1, grace_days: 14, keep_stopped_days: 30, ..Limits::default() },
            period_end: Some(1_000),
            ..Entitlement::local()
        };
        let grace = 1_000 + 14 * DAY_MS;
        assert_eq!(document.state_at(grace), State::Active, "the last grace millisecond still runs");
        assert_eq!(document.state_at(grace + 1), State::Canceled);
        assert!(document.needs_lapse(grace + 1));
        assert_eq!(document.keep_stopped_until(), Some(grace + 30 * DAY_MS));
    }

    #[test]
    fn a_failure_reason_only_belongs_to_a_failed_state() {
        let mut document = Entitlement {
            plan: Plan::Managed,
            status: State::Failed,
            provider: Some("local".into()),
            failure: Some("No provider configured".into()),
            ..Entitlement::local()
        };
        assert_eq!(document.sane().unwrap().failure.as_deref(), Some("No provider configured"));
        document.status = State::Active;
        assert_eq!(document.sane().unwrap().failure, None);
    }
}
