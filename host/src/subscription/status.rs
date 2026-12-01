//! The status document every app renders: plan, state, provider, limits, dates, actions, migration
//! and the sentences beside them. Kept apart from the lifecycle in `mod.rs` so each file stays small.

use super::{Entitlement, Plan, Provisioner, State, activity, adapter, configured_name, migration, stored};
use crate::store::Store;
use serde::Serialize;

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
    pub hosted_computer: Option<super::Machine>,
    pub limits: super::Limits,
    pub usage: Option<super::Usage>,
    pub period_end: Option<i64>,
    pub grace_ends_at: Option<i64>,
    pub keep_stopped_until: Option<i64>,
    pub plans_url: Option<String>,
    pub manage_url: Option<String>,
    pub actions: Actions,
    pub migration: super::Migration,
    pub notice: String,
    pub next_step: String,
    pub activity: Vec<super::Activity>,
    /// The free default's promise, shown beside every state.
    pub local_notice: String,
    pub billing_notice: String,
    pub limits_notice: String,
    /// Set when the saved plan couldn't be read; the computer is on the free plan, not broken.
    pub warning: Option<String>,
}

/// The status every client renders; `local` is false for a paired phone, which doesn't prepare a
/// migration bundle from here.
pub fn status(store: &Store, local: bool) -> Status {
    status_for(store, &links(store), local, crate::store::now_ms())
}

/// The status worked out for one moment, with links supplied: the same path tests use.
pub fn status_for(store: &Store, links: &Links, local: bool, now: i64) -> Status {
    let name = configured_name(&stored(store).0);
    let provisioner = adapter(Some(&name));
    status_with(store, links, local, now, provisioner.as_ref())
}

/// The status with one adapter, so a test can supply a fake without a cloud account.
pub(super) fn status_with(
    store: &Store,
    links: &Links,
    local: bool,
    now: i64,
    provisioner: &dyn Provisioner,
) -> Status {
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

/// A configured link: HTTPS, or plain HTTP only on this computer.
pub(super) fn checked_url(value: &str) -> Option<String> {
    let value = value.trim();
    if value.is_empty() {
        return None;
    }
    let url = url::Url::parse(value).ok()?;
    let local = matches!(url.host_str(), Some("127.0.0.1" | "localhost" | "[::1]"));
    matches!(url.scheme(), "https" | "http" if url.scheme() == "https" || local).then(|| value.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_https_or_this_computers_http_counts_as_a_link() {
        assert_eq!(checked_url("https://codync.dev/cloud").as_deref(), Some("https://codync.dev/cloud"));
        assert_eq!(checked_url("http://127.0.0.1:3000/cloud").as_deref(), Some("http://127.0.0.1:3000/cloud"));
        assert_eq!(checked_url("http://codync.dev/cloud"), None);
        assert_eq!(checked_url("javascript:alert(1)"), None);
        assert_eq!(checked_url(""), None);
    }
}
