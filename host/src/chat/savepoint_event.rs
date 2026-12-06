//! A non-critical event must never fail the change it describes (agentes.chat, HASH c498dca6fb).
//!
//! The event's reads and its outbox jobs run on a savepoint of the caller's executor. A failing
//! statement rolls back only that savepoint: the event is dropped and the caller's transaction stays
//! usable and commits. Codync models the guarantee over its own queue; the caller's work is copied
//! before the event and restored unchanged on any error.

use serde_json::{Value, json};

pub const JOB: &str = "product_analytics.track";
pub const MAX_ATTEMPTS: u64 = 5;

pub fn job_key(event: &str, once: Option<&str>) -> String {
    format!("{JOB}:{event}:{}", once.unwrap_or(""))
}

pub fn first_key(event: &str, org: &str) -> String {
    format!("{JOB}:{event}:{org}")
}

/// Runs `work` on a copy of the queue. On success the new jobs are committed; on any failure nothing
/// from the event reaches the caller. Returns what happened so a client can show a dropped event.
pub fn savepoint(outer: &mut Vec<String>, work: impl FnOnce(&mut Vec<String>) -> Result<(), String>) -> Value {
    let mut inner = outer.clone();
    match work(&mut inner) {
        Ok(()) => {
            *outer = inner;
            json!({"committed": true, "jobs": outer.len()})
        }
        Err(error) => json!({"committed": false, "dropped": true, "jobs": outer.len(), "error": error}),
    }
}

fn strings(v: &Value) -> Vec<String> {
    v.as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_owned)).collect()).unwrap_or_default()
}

/// Host entry point. `jobs` is what the caller already queued; `fails` stands in for a statement that
/// fails inside the savepoint so the guarantee is observable without a database in the tests.
pub fn event(body: &Value) -> Value {
    if body["enabled"] == false || body["userId"].as_str().is_none() {
        return json!({"skipped": true, "jobs": strings(&body["jobs"])});
    }
    let event = body["event"].as_str().unwrap_or("");
    let once = body["once"].as_str();
    let first = body["first"].as_str();
    let org = body["orgId"].as_str();
    let first_is = body["firstIs"] == true;
    let fails = body["fails"] == true;
    let mut jobs = strings(&body["jobs"]);

    savepoint(&mut jobs, |queue| {
        if fails {
            return Err("a statement inside the savepoint failed".to_owned());
        }
        queue.push(job_key(event, once));
        if let (Some(first), Some(org)) = (first, org) {
            if first_is {
                queue.push(first_key(first, org));
            }
        }
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_failing_event_leaves_the_callers_queue_untouched() {
        let mut jobs = vec!["the-change".to_owned()];
        let out = savepoint(&mut jobs, |q| {
            q.push("event".to_owned());
            Err("boom".to_owned())
        });
        assert_eq!(out["committed"], false);
        assert_eq!(jobs, ["the-change"]);
    }

    #[test]
    fn a_good_event_commits_its_jobs_and_a_first_only_once() {
        let body = json!({
            "enabled": true, "userId": "p1", "event": "workspace_created",
            "once": "k", "first": "workspace_created", "orgId": "org1", "firstIs": true,
            "jobs": ["the-change"]
        });
        let out = event(&body);
        assert_eq!(out["committed"], true);
        let jobs = out["jobs"].as_u64().unwrap();
        assert_eq!(jobs, 3);
    }

    #[test]
    fn an_event_without_a_person_is_skipped() {
        let out = event(&json!({"event": "viewed", "jobs": ["the-change"]}));
        assert_eq!(out["skipped"], true);
        assert_eq!(out["jobs"][0], "the-change");
    }

    #[test]
    fn failing_inside_the_event_drops_it_but_not_the_change() {
        let out = event(&json!({
            "enabled": true, "userId": "p1", "event": "viewed", "fails": true,
            "jobs": ["the-change"]
        }));
        assert_eq!(out["dropped"], true);
        assert_eq!(out["jobs"], 1);
    }
}
