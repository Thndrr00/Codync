//! Restarting an agent whose provider configuration changed.

use crate::agent::bot::Cmd;
use crate::hub::Hub;

/// Whether saving an agent's environment restarts its running process so a provider saved there
/// is read (OpenBot `triage-16776`). OpenCode reads its providers and models when it starts;
/// other harnesses pick saved keys up on their next turn.
pub(super) fn restarts(backend: &str) -> bool {
    backend == "opencode"
}

/// Stops each OpenCode bot's old process; its next message starts one that knows the provider.
/// A bot in a turn keeps it until the turn stops (`Cmd::RestartAgent`).
pub(super) fn restart_bots(hub: &Hub, backend: &str, only: Option<&str>) {
    let bots = match hub.store.bots() {
        Ok(bots) => bots,
        Err(error) => {
            tracing::warn!(backend, error = format!("{error:#}"), "couldn't list the bots to restart");
            return;
        }
    };
    for row in bots.into_iter().filter(|row| {
        !row.deleted && row.config.backend == backend && only.is_none_or(|id| id == row.config.id.as_str())
    }) {
        if let Err(error) = hub.send_cmd(&row.config.id, Cmd::RestartAgent) {
            tracing::warn!(
                bot = %row.config.id,
                error = format!("{error:#}"),
                "couldn't restart the agent for a new provider"
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saving_a_custom_provider_restarts_only_opencode() {
        // OpenBot triage-16776: OpenCode reads providers at start, so the old process must go.
        assert!(restarts("opencode"));
        assert!(!restarts("claude"), "a saved key reaches Claude per turn");
        assert!(!restarts("codex"));
        assert!(!restarts("custom"));
    }
}
