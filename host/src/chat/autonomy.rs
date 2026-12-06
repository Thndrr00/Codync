//! Settings that decide what an agent may do without asking (agentes.chat ADR 0131).
//! Normalization lives in the host so every client enforces the same bounds.

use serde_json::{Value, json};

pub const COST_KINDS: [&str; 3] = ["pr", "install", "long"];
pub const LONG_STEPS: usize = 40;

/// `callAgents` is one of all/some/none; ids are only meaningful for `some`.
pub fn may_call(mode: &str, listed: &[String], id: &str, same_project: bool, other_projects: bool) -> bool {
    match mode {
        "none" => false,
        "some" => listed.iter().any(|entry| entry == id) && (same_project || other_projects),
        _ => same_project || other_projects,
    }
}

pub fn normalize(raw: &Value) -> Value {
    let costly = match raw["costly"].as_str() {
        Some("ask") => "ask",
        _ => "go",
    };
    let clamp = |v: Option<u64>, low: u64, high: u64, default: u64| v.map(|n| n.clamp(low, high)).unwrap_or(default);
    let mode = match raw["callAgents"].as_str() {
        Some("some") => "some",
        Some("none") => "none",
        _ => "all",
    };
    let ids: Vec<String> = raw["callAgentIds"]
        .as_array()
        .map(|a| {
            let mut seen = Vec::new();
            for value in a.iter().filter_map(|v| v.as_str()) {
                if !seen.iter().any(|s| s == value) && seen.len() < 200 {
                    seen.push(value.to_owned());
                }
            }
            seen
        })
        .unwrap_or_default();
    let project = raw["project"].as_str().unwrap_or("").trim().chars().take(80).collect::<String>();
    json!({
        "costly": costly,
        "maxUnrequested": clamp(raw["maxUnrequested"].as_u64(), 1, 20, 2),
        "maxPrsPerHour": clamp(raw["maxPrsPerHour"].as_u64(), 0, 50, 3),
        "callAgents": mode,
        "callAgentIds": ids,
        "project": project,
        "otherProjects": raw["otherProjects"] == true,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn none_refuses_every_call_and_some_needs_a_listed_id() {
        assert!(!may_call("none", &[], "a", true, true));
        assert!(!may_call("some", &["b".to_owned()], "a", true, false));
        assert!(may_call("some", &["a".to_owned()], "a", true, false));
    }

    #[test]
    fn a_project_boundary_is_closed_unless_opened() {
        assert!(!may_call("all", &[], "a", false, false));
        assert!(may_call("all", &[], "a", false, true));
    }

    #[test]
    fn out_of_range_numbers_are_clamped() {
        let s = normalize(&json!({"maxUnrequested": 99, "maxPrsPerHour": 0, "costly": "other"}));
        assert_eq!(s["maxUnrequested"], 20);
        assert_eq!(s["maxPrsPerHour"], 0);
        assert_eq!(s["costly"], "go");
    }
}
