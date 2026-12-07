//! The team-related lines from the computer's security log: who changed a role, which work was
//! handed off and which interventions were made. Every client can read these; the full log stays
//! with the computer (`auditLog` is loopback-only).

use crate::hub::Hub;
use serde_json::Value;

const ACTIONS: [&str; 4] =
    ["A bot's role changed", "Work was handed to another bot", "A handoff was closed", "The team was intervened in"];
const LIMIT: usize = 30;

pub fn recent(hub: &Hub) -> Vec<Value> {
    let mut lines: Vec<Value> = crate::audit::lines(hub)
        .into_iter()
        .filter(|line| line["action"].as_str().is_some_and(|action| ACTIONS.contains(&action)))
        .collect();
    lines.reverse();
    lines.truncate(LIMIT);
    lines
}
