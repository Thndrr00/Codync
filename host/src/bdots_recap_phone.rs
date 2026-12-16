#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from coucou's `windows/src/recap/phone.ts`: the last completed week's recap
//! for the phone. Date, agent and formatting work comes from `bdots_recap`. Only `botInsights`
//! calls this.

use serde_json::{Map, Value, json};

/// Numbers sent to the phone (PhoneLinkRecap).
pub const PHONE_FIELDS: [&str; 9] =
    ["week", "minutes", "sessions", "files", "linesAdded", "linesRemoved", "commands", "allowed", "denied"];

/// Fields sent only when the week has them.
pub const OPTIONAL_FIELDS: [&str; 2] = ["topAgent", "topProject"];

/// Numeric fields summed from the week's turns.
pub const NUMERIC_FIELDS: [&str; 6] =
    ["filesChanged", "linesAdded", "linesRemoved", "commandsRun", "allowed", "denied"];

/// Key of the week the phone is told about (recapWeekKey).
pub fn recap_week_key(now: &str) -> String {
    crate::bdots_recap::day_key(&crate::bdots_recap::previous_week_start(now)).to_owned()
}

/// Turns whose day falls inside the week.
pub fn turns_in_week(history: &Value, start: &str, end: &str) -> Vec<Value> {
    history["turns"]
        .as_array()
        .map(|turns| {
            turns
                .iter()
                .filter(|turn| {
                    let day = turn["day"].as_str().unwrap_or("");
                    day >= start && day < end
                })
                .cloned()
                .collect()
        })
        .unwrap_or_default()
}

/// Sum of a numeric field across turns.
pub fn sum_field(turns: &[Value], field: &str) -> i64 {
    turns.iter().map(|turn| turn[field].as_i64().unwrap_or(0)).sum()
}

/// Most frequent agent of a week, using the shared agent names.
pub fn top_agent(turns: &[Value]) -> Option<String> {
    let mut counts: Vec<(String, usize)> = Vec::new();
    for turn in turns {
        let name = crate::bdots_recap::agent_name(turn["agent"].as_str().unwrap_or(""));
        if let Some(entry) = counts.iter_mut().find(|(candidate, _)| *candidate == name) {
            entry.1 += 1;
        } else {
            counts.push((name, 1));
        }
    }
    counts.into_iter().max_by_key(|(_, count)| *count).map(|(name, _)| name)
}

/// Most frequent non-empty project of a week.
pub fn top_project(turns: &[Value]) -> Option<String> {
    let mut counts: Vec<(String, usize)> = Vec::new();
    for turn in turns {
        let project = turn["project"].as_str().unwrap_or("");
        if project.is_empty() {
            continue;
        }
        if let Some(entry) = counts.iter_mut().find(|(candidate, _)| *candidate == project) {
            entry.1 += 1;
        } else {
            counts.push((project.to_owned(), 1));
        }
    }
    counts.into_iter().max_by_key(|(_, count)| *count).map(|(name, _)| name)
}

/// Last week's numbers for the phone, or `None` when the week had no session (recapForPhone).
pub fn recap_for_phone(history: Option<&Value>, now: &str) -> Option<Value> {
    use crate::bdots_recap as r;

    let history = history?;
    let start = r::previous_week_start(now);
    let end = r::add_days(&start, 7);
    let turns = turns_in_week(history, &start, &end);
    if turns.is_empty() {
        return None;
    }
    let minutes = r::merged_seconds(&turns) / 60;
    let mut recap = Map::new();
    recap.insert("week".to_owned(), Value::String(r::day_key(&start).to_owned()));
    recap.insert("minutes".to_owned(), Value::from(minutes));
    recap.insert("sessions".to_owned(), Value::from(turns.len() as u64));
    recap.insert("files".to_owned(), Value::from(sum_field(&turns, "filesChanged")));
    recap.insert("linesAdded".to_owned(), Value::from(sum_field(&turns, "linesAdded")));
    recap.insert("linesRemoved".to_owned(), Value::from(sum_field(&turns, "linesRemoved")));
    recap.insert("commands".to_owned(), Value::from(sum_field(&turns, "commandsRun")));
    recap.insert("allowed".to_owned(), Value::from(sum_field(&turns, "allowed")));
    recap.insert("denied".to_owned(), Value::from(sum_field(&turns, "denied")));
    if let Some(agent) = top_agent(&turns) {
        recap.insert("topAgent".to_owned(), Value::String(agent));
    }
    let hide_projects = history["prefs"]["hideProjects"].as_bool().unwrap_or(false);
    if !hide_projects {
        if let Some(project) = top_project(&turns) {
            recap.insert("topProject".to_owned(), Value::String(project));
        }
    }
    Some(Value::Object(recap))
}

/// Whether a recap has no sessions.
pub fn is_empty_recap(recap: &Value) -> bool {
    recap["sessions"].as_u64().unwrap_or(0) == 0
}

/// Whether a recap names its busiest agent.
pub fn has_agent(recap: &Value) -> bool {
    let agent = recap["topAgent"].as_str().unwrap_or("");
    !agent.is_empty()
}

/// Whether a recap names its busiest project.
pub fn has_project(recap: &Value) -> bool {
    let project = recap["topProject"].as_str().unwrap_or("");
    !project.is_empty()
}

/// Duration label of a phone recap.
pub fn minutes_label(recap: &Value) -> String {
    crate::bdots_recap::format_duration(recap["minutes"].as_i64().unwrap_or(0))
}

/// Session count label of a phone recap.
pub fn sessions_label(recap: &Value) -> String {
    crate::bdots_recap::format_count(recap["sessions"].as_u64().unwrap_or(0))
}

/// File count label of a phone recap.
pub fn files_label(recap: &Value) -> String {
    crate::bdots_recap::format_count(recap["files"].as_u64().unwrap_or(0))
}

/// Net lines changed in a week.
pub fn lines_changed(recap: &Value) -> i64 {
    recap["linesAdded"].as_i64().unwrap_or(0) - recap["linesRemoved"].as_i64().unwrap_or(0)
}

/// Share of permissions that were approved.
pub fn approval_rate(recap: &Value) -> f64 {
    let allowed = recap["allowed"].as_i64().unwrap_or(0).max(0) as f64;
    let denied = recap["denied"].as_i64().unwrap_or(0).max(0) as f64;
    let total = allowed + denied;
    if total == 0.0 { 0.0 } else { allowed / total }
}

/// Whether most permissions were approved.
pub fn is_approval_healthy(recap: &Value) -> bool {
    approval_rate(recap) >= 0.5
}

/// A recap with the project removed, for a phone without session-detail access.
pub fn without_project(recap: &Value) -> Value {
    let mut out = recap.clone();
    if let Some(object) = out.as_object_mut() {
        object.remove("topProject");
    }
    out
}

/// A recap with a project added.
pub fn with_project(recap: &Value, project: &str) -> Value {
    let mut out = recap.clone();
    if let Some(object) = out.as_object_mut() {
        object.insert("topProject".to_owned(), Value::String(project.to_owned()));
    }
    out
}

/// Whether a value is a phone recap.
pub fn is_phone_recap(value: &Value) -> bool {
    value.is_object() && value["week"].is_string() && value["minutes"].is_number()
}

/// Number of fields in a recap.
pub fn field_count(recap: &Value) -> usize {
    recap.as_object().map_or(0, Map::len)
}

/// One line describing a phone recap (recapLine).
pub fn recap_line(recap: &Value) -> String {
    let week = recap["week"].as_str().unwrap_or("");
    crate::bdots_recap::recap_line(
        week,
        recap["sessions"].as_u64().unwrap_or(0) as usize,
        recap["minutes"].as_i64().unwrap_or(0),
    )
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(recap: &Value) -> Vec<(&'static str, String)> {
    vec![
        ("week", recap["week"].as_str().unwrap_or("").to_owned()),
        ("sessions", sessions_label(recap)),
        ("minutes", minutes_label(recap)),
        ("files", files_label(recap)),
        ("fields", count_label(field_count(recap))),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn history(hide_projects: bool) -> Value {
        json!({
            "prefs": {"hideProjects": hide_projects},
            "turns": [
                {"start":0,"end":60,"day":"2026-11-23","agent":"integration_claude","project":"coucou","filesChanged":2,"linesAdded":10,"linesRemoved":3,"commandsRun":4,"allowed":3,"denied":1},
                {"start":120,"end":180,"day":"2026-11-24","agent":"integration_claude","project":"coucou","linesAdded":5},
                {"start":0,"end":30,"day":"2026-12-01","agent":"agent_codex","project":"codync"}
            ]
        })
    }

    #[test]
    fn week_keys() {
        assert_eq!(PHONE_FIELDS.len(), 9);
        assert_eq!(OPTIONAL_FIELDS.len(), 2);
        assert_eq!(NUMERIC_FIELDS.len(), 6);
        assert_eq!(recap_week_key("2026-11-30"), "2026-11-23");
        assert_eq!(turns_in_week(&history(false), "2026-11-23", "2026-11-30").len(), 2);
        assert_eq!(sum_field(&turns_in_week(&history(false), "2026-11-23", "2026-11-30"), "linesAdded"), 15);
        assert_eq!(
            top_agent(&turns_in_week(&history(false), "2026-11-23", "2026-11-30")).as_deref(),
            Some("Claude Code")
        );
        assert_eq!(top_project(&turns_in_week(&history(false), "2026-11-23", "2026-11-30")).as_deref(), Some("coucou"));
    }

    #[test]
    fn phone_recap() {
        assert!(recap_for_phone(None, "2026-11-30").is_none());
        assert!(recap_for_phone(Some(&json!({"turns":[]})), "2026-11-30").is_none());
        let recap = recap_for_phone(Some(&history(false)), "2026-11-30").unwrap();
        assert_eq!(recap["week"], "2026-11-23");
        assert_eq!(recap["sessions"], 2);
        assert_eq!(recap["files"], 2);
        assert_eq!(recap["linesAdded"], 15);
        assert!(has_agent(&recap));
        assert!(has_project(&recap));
        assert!(!is_empty_recap(&recap));
        assert!(is_phone_recap(&recap));
        let hidden = recap_for_phone(Some(&history(true)), "2026-11-30").unwrap();
        assert!(!has_project(&hidden));
    }

    #[test]
    fn presentation() {
        let recap = recap_for_phone(Some(&history(false)), "2026-11-30").unwrap();
        assert!(!minutes_label(&recap).is_empty());
        assert!(!sessions_label(&recap).is_empty());
        assert!(!files_label(&recap).is_empty());
        assert_eq!(lines_changed(&recap), 12);
        assert!(approval_rate(&recap) > 0.5);
        assert!(is_approval_healthy(&recap));
        assert!(!has_project(&without_project(&recap)));
        assert_eq!(with_project(&recap, "codync")["topProject"], "codync");
        assert!(field_count(&recap) >= PHONE_FIELDS.len());
        assert!(recap_line(&recap).contains("·"));
        assert_eq!(count_label(1500), "1.5K");
        assert_eq!(summary(&recap).len(), 5);
    }
}
