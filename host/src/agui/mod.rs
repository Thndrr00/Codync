//! AG-UI (Agent User Interaction Protocol), in both directions.
//!
//! - [`server`]: `POST /agui/{bot}` streams one Codync bot turn as an AG-UI run.
//! - [`shim`]: `codync-host agui-acp` presents a remote AG-UI endpoint to a bot as an ACP agent.
//!
//! The protocol is implemented from its public documentation; no AG-UI package is used. The event mapping is in
//! [`mapping`] (Codync → AG-UI) and [`shim`] (AG-UI → ACP). See `docs/features/agui.md`.

pub mod allowlist;
pub mod endpoint;
pub mod events;
mod input;
mod mapping;
pub mod remote;
pub mod server;
pub mod shim;

pub use events::APPROVAL;
pub use server::{MAX_BODY, serve};

/// The backend id of a bot that runs a remote AG-UI agent.
pub const BACKEND: &str = "agui";

/// Starts the AG-UI adapters again so they read the endpoint rules from their environment: `only`
/// is one bot, every AG-UI bot otherwise. A bot that isn't running starts with the next turn.
pub fn restart_adapters(hub: &crate::hub::Hub, only: Option<&str>) -> anyhow::Result<()> {
    let targets: Vec<String> = match only {
        Some(id) => vec![id.to_owned()],
        None => hub
            .store
            .bots()?
            .into_iter()
            .filter(|row| !row.deleted && !row.config.is_group() && row.config.backend == BACKEND)
            .map(|row| row.config.id)
            .collect(),
    };
    for id in targets {
        let _ = hub.send_cmd(&id, crate::agent::bot::Cmd::RestartAgent);
    }
    Ok(())
}
