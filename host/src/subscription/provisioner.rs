//! The provider seam. The host describes a computer to create; an adapter does it. Nothing here
//! knows a cloud vendor: the first adapter is the local one (the free computer a person runs),
//! and a chosen provider implements the same four calls behind [`adapter`].

use super::model::Machine;
use futures::future::BoxFuture;
use std::fmt;

/// What a managed plan asks the provider to create.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProvisionRequest {
    /// The name shown in every app, usually the account's or computer's name.
    pub name: String,
    pub vcpus: u32,
    pub memory_gb: u32,
    pub disk_gb: u32,
    pub region: Option<String>,
}

/// Why an adapter refused or failed. The message is the sentence every app shows: no stack
/// traces, no provider payloads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProvisionError {
    pub message: String,
    /// Whether asking again could work: a missing configuration never does until it is fixed.
    pub retryable: bool,
}

impl ProvisionError {
    pub fn unavailable(provider: &str) -> Self {
        Self {
            message: format!(
                "The {provider} provider isn't configured on this computer, so it can't create a hosted computer. This computer keeps working on its own."
            ),
            retryable: false,
        }
    }

    pub fn refused(message: impl Into<String>) -> Self {
        Self { message: message.into(), retryable: false }
    }

    pub fn failed(message: impl Into<String>) -> Self {
        Self { message: message.into(), retryable: true }
    }
}

impl fmt::Display for ProvisionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for ProvisionError {}

pub type ProvisionResult<T> = Result<T, ProvisionError>;

/// A provider-agnostic machine lifecycle. `provision` creates, `describe` reads the provider's
/// current truth, `stop` cuts the cost during a lapsed plan and `destroy` deletes the disk once
/// its keep window ends. Adapters make their own network calls; the host only awaits them.
pub trait Provisioner: Send + Sync {
    /// The name stored in the entitlement (`local`, or the chosen provider's identifier).
    fn name(&self) -> &str;
    /// Whether this adapter can be used on this computer right now.
    fn available(&self) -> bool;
    /// The one sentence every app shows when the adapter is missing or disabled.
    fn notice(&self) -> String;
    fn provision<'a>(&'a self, request: ProvisionRequest) -> BoxFuture<'a, ProvisionResult<Machine>>;
    fn describe<'a>(&'a self, machine: &'a str) -> BoxFuture<'a, ProvisionResult<Machine>>;
    fn stop<'a>(&'a self, machine: &'a str) -> BoxFuture<'a, ProvisionResult<Machine>>;
    fn destroy<'a>(&'a self, machine: &'a str) -> BoxFuture<'a, ProvisionResult<()>>;
}

/// The adapter for the computer a person already runs: it never creates, stops or deletes a
/// cloud computer, because there is nothing to create. It is the honest default until the owner
/// chooses a provider and adds its adapter.
pub struct LocalProvisioner;

impl Provisioner for LocalProvisioner {
    fn name(&self) -> &str {
        "local"
    }

    fn available(&self) -> bool {
        false
    }

    fn notice(&self) -> String {
        "Codync Cloud has no provider configured on this computer, so it can't create a hosted computer. This computer keeps working on its own."
            .into()
    }

    fn provision<'a>(&'a self, _request: ProvisionRequest) -> BoxFuture<'a, ProvisionResult<Machine>> {
        Box::pin(async { Err(ProvisionError { message: self.notice(), retryable: false }) })
    }

    fn describe<'a>(&'a self, machine: &'a str) -> BoxFuture<'a, ProvisionResult<Machine>> {
        Box::pin(async move {
            Err(ProvisionError::refused(format!("This computer keeps no cloud computer called {machine}.")))
        })
    }

    fn stop<'a>(&'a self, _machine: &'a str) -> BoxFuture<'a, ProvisionResult<Machine>> {
        Box::pin(async {
            Err(ProvisionError::refused(
                "This computer is never stopped by Codync Cloud; only a hosted computer can be.",
            ))
        })
    }

    fn destroy<'a>(&'a self, _machine: &'a str) -> BoxFuture<'a, ProvisionResult<()>> {
        Box::pin(async {
            Err(ProvisionError::refused(
                "This computer is never deleted by Codync Cloud; only a hosted computer can be.",
            ))
        })
    }
}

/// An adapter named by a plan but absent from this build. It refuses with the provider's name,
/// so a stale entitlement explains itself instead of looking like a bug.
pub struct Unconfigured {
    name: String,
}

impl Unconfigured {
    fn new(name: &str) -> Self {
        Self { name: name.to_owned() }
    }
}

impl Provisioner for Unconfigured {
    fn name(&self) -> &str {
        &self.name
    }

    fn available(&self) -> bool {
        false
    }

    fn notice(&self) -> String {
        ProvisionError::unavailable(&self.name).message
    }

    fn provision<'a>(&'a self, _request: ProvisionRequest) -> BoxFuture<'a, ProvisionResult<Machine>> {
        Box::pin(async move { Err(ProvisionError::unavailable(&self.name)) })
    }

    fn describe<'a>(&'a self, machine: &'a str) -> BoxFuture<'a, ProvisionResult<Machine>> {
        let name = self.name.clone();
        Box::pin(async move {
            Err(ProvisionError::refused(format!(
                "The {name} provider isn't configured, so it can't describe {machine}."
            )))
        })
    }

    fn stop<'a>(&'a self, _machine: &'a str) -> BoxFuture<'a, ProvisionResult<Machine>> {
        Box::pin(async move { Err(ProvisionError::unavailable(&self.name)) })
    }

    fn destroy<'a>(&'a self, _machine: &'a str) -> BoxFuture<'a, ProvisionResult<()>> {
        Box::pin(async move { Err(ProvisionError::unavailable(&self.name)) })
    }
}

/// The adapter for `name`. Only `local` ships today; a chosen provider adds its variant here and
/// in [`Unconfigured`]'s place once its credentials and API are configured.
pub fn adapter(name: Option<&str>) -> Box<dyn Provisioner> {
    match name.unwrap_or("local") {
        "local" => Box::new(LocalProvisioner),
        other => Box::new(Unconfigured::new(other)),
    }
}

/// The adapter's name when the plan doesn't name one. An owner can point the host at an adapter
/// compiled into the build without changing an entitlement the cloud wrote.
pub fn configured_name(entitlement: &super::model::Entitlement) -> String {
    configured_name_with(entitlement, std::env::var("CODYNC_CLOUD_PROVIDER").ok())
}

fn configured_name_with(entitlement: &super::model::Entitlement, from_env: Option<String>) -> String {
    entitlement
        .provider
        .clone()
        .or(from_env)
        .map(|name| name.trim().chars().filter(|character| !character.is_control()).take(64).collect::<String>())
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| "local".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request() -> ProvisionRequest {
        ProvisionRequest { name: "Desk".into(), vcpus: 2, memory_gb: 4, disk_gb: 40, region: None }
    }

    #[tokio::test]
    async fn the_local_adapter_never_creates_or_deletes_a_cloud_computer() {
        let local = LocalProvisioner;
        assert_eq!(local.name(), "local");
        assert!(!local.available());
        assert!(local.notice().contains("no provider configured"));
        let error = local.provision(request()).await.unwrap_err();
        assert!(!error.retryable);
        assert!(error.message.contains("This computer keeps working"));
        assert!(local.stop("m1").await.is_err());
        assert!(local.destroy("m1").await.is_err());
        assert!(local.describe("m1").await.is_err());
    }

    #[tokio::test]
    async fn an_unknown_provider_explains_itself_by_name() {
        let missing = adapter(Some("boat"));
        assert_eq!(missing.name(), "boat");
        assert!(!missing.available());
        assert!(missing.notice().contains("boat provider isn't configured"));
        let error = missing.provision(request()).await.unwrap_err();
        assert!(!error.retryable);
    }

    #[test]
    fn the_local_adapter_is_the_default() {
        assert_eq!(adapter(None).name(), "local");
        assert_eq!(adapter(Some("local")).name(), "local");
    }

    #[test]
    fn a_plan_provider_wins_over_the_environment() {
        let mut entitlement = super::super::model::Entitlement::local();
        assert_eq!(configured_name_with(&entitlement, None), "local");
        assert_eq!(configured_name_with(&entitlement, Some(" boat ".into())), "boat");
        entitlement.provider = Some("boat".into());
        assert_eq!(configured_name_with(&entitlement, Some("other".into())), "boat");
    }
}
