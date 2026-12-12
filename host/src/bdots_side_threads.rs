#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's `apps/desktop/src/main/core/services/taskMachine.ts` and
//! `packages/chat-core/src/sideThreads.ts` (Apache 2.0): where a side thread stands, the one table
//! that moves it on, the tree under a chat, the state a row rolls up to and the prompts its agents
//! read. Only `botInsights` uses this.

use serde_json::{Value, json};

/// How long after a turn ends a step of AppuBot's own starts.
pub const STEP_GAP_MS: u64 = 1_500;

/// Turns in a row without a report before AppuBot reports failed.
pub const QUIET_TURNS_MAX: u64 = 3;

/// A wake turn that failed is tried again this much later, each in turn.
pub const WAKE_RETRY_MS: [u64; 3] = [30_000, 120_000, 600_000];

/// Starts a minute in one task's tree.
pub const STARTS_PER_MINUTE: usize = 10;

/// Side threads running at once on a person's computer.
pub const PER_COMPUTER: u64 = 6;

/// Turns a retried or reopened side thread gets when it had used all of its own.
pub const MORE_TURNS: u64 = 10;

/// The states a side thread has, strongest first for a row that holds several.
pub const STATE_ORDER: [&str; 7] = ["waiting", "failed", "blocked", "working", "queued", "stopped", "done"];

/// The states still going (holding a slot or waiting for someone).
pub const LIVE_STATES: [&str; 4] = ["queued", "working", "waiting", "blocked"];

/// Events that move a side thread.
pub const EVENTS: [&str; 14] = [
    "start", "queue", "slot", "busy", "wait", "answered", "turn", "done", "fail", "block", "ask", "unblock", "stop",
    "reopen",
];

/// States that need the person now.
pub const URGENT_REPORTS: [&str; 3] = ["failed", "blocked", "question"];

/// Whether a state is one a side thread has.
pub fn state_ok(state: &str) -> bool {
    STATE_ORDER.contains(&state)
}

/// Whether a side thread in this state is still going.
pub fn is_live(state: &str) -> bool {
    LIVE_STATES.contains(&state)
}

/// Whether a side thread in this state ended.
pub fn is_ended(state: &str) -> bool {
    matches!(state, "done" | "failed" | "stopped")
}

/// Whether a running thread shows on top of the lists (anything but done).
pub fn is_open(state: &str) -> bool {
    state != "done"
}

/// The thread status that goes with a state.
pub fn thread_status(state: &str) -> &'static str {
    match state {
        "working" => "running",
        "waiting" => "waiting",
        "failed" => "error",
        _ => "idle",
    }
}

/// Where a state ranks (lower is stronger).
pub fn rank(state: &str) -> usize {
    STATE_ORDER.iter().position(|name| *name == state).unwrap_or(STATE_ORDER.len())
}

/// The state an event moves a side thread in `state` into, or why the table has no such move.
pub fn next_state(state: &str, event: &str) -> Result<&'static str, String> {
    let next = match event {
        "start" if state == "new" => "working",
        "queue" if state == "new" => "queued",
        "slot" if state == "queued" => "working",
        "busy" if state == "working" => "queued",
        "wait" if state == "working" => "waiting",
        "answered" if state == "waiting" => "working",
        "turn" if state == "working" => "working",
        "done" if state == "working" => "done",
        "fail" if matches!(state, "working" | "queued") => "failed",
        "block" | "ask" if state == "working" => "blocked",
        "unblock" if state == "blocked" => "working",
        "stop" if matches!(state, "queued" | "working" | "waiting" | "blocked") => "stopped",
        "reopen" if is_ended(state) => "working",
        _ => return Err(format!("side thread: no move from {state} on {event}")),
    };
    Ok(next)
}

/// Whether the table has that move.
pub fn can_move(state: &str, event: &str) -> bool {
    next_state(state, event).is_ok()
}

/// A thread's state, with one a later version added reading as `working`.
pub fn task_state(task: Option<&Value>) -> Option<String> {
    let state = task?.get("state")?.as_str()?;
    Some(if state_ok(state) { state.to_owned() } else { "working".to_owned() })
}

/// Whether a thread is a side thread.
pub fn is_side_thread(task: Option<&Value>) -> bool {
    task.is_some_and(Value::is_object)
}

/// The side threads `id` started, in the order given.
pub fn children_of(threads: &[Value], id: &str) -> Vec<Value> {
    threads.iter().filter(|thread| thread["task"]["parentId"].as_str() == Some(id)).cloned().collect()
}

/// Every side thread under `id`, at any depth, parents before their own, each once.
pub fn tree_of(threads: &[Value], id: &str) -> Vec<Value> {
    let mut out: Vec<Value> = Vec::new();
    let mut seen: Vec<String> = vec![id.to_owned()];
    let mut queue: std::collections::VecDeque<String> = std::collections::VecDeque::new();
    queue.push_back(id.to_owned());
    while let Some(at) = queue.pop_front() {
        for thread in threads {
            if thread["task"]["parentId"].as_str() != Some(at.as_str()) {
                continue;
            }
            let child = thread["id"].as_str().unwrap_or("").to_owned();
            if child.is_empty() || seen.contains(&child) {
                continue;
            }
            seen.push(child.clone());
            out.push(thread.clone());
            queue.push_back(child);
        }
    }
    out
}

/// How many side threads under `id` are still going.
pub fn live_under(threads: &[Value], id: &str) -> usize {
    tree_of(threads, id)
        .iter()
        .filter(|thread| task_state(thread.get("task")).is_some_and(|state| is_live(&state)))
        .count()
}

/// The strongest state of a thread and everything under it.
pub fn roll_up_state(thread: &Value, threads: &[Value]) -> Option<String> {
    let best = task_state(thread.get("task"))?;
    let mut best = best;
    for child in tree_of(threads, thread["id"].as_str().unwrap_or("")) {
        if let Some(state) = task_state(child.get("task")) {
            if state != "done" && rank(&state) < rank(&best) {
                best = state;
            }
        }
    }
    Some(best)
}

/// The side threads a chat would be woken by: those that posted a report not yet read.
pub fn unread_reports(reports: &[Value]) -> Vec<&Value> {
    reports
        .iter()
        .filter(|report| report["posted"].as_u64().is_some() && report["consumed"].as_u64().is_none())
        .collect()
}

/// Whether a wake is due now: not before a retry, and not while a non-urgent report waits on all the side threads.
pub fn wake_due(reports: &[Value], urgent: bool, wait_until: Option<&str>, live: usize, now: u64) -> bool {
    let pending = unread_reports(reports);
    if pending.is_empty() {
        return false;
    }
    if pending.iter().any(|report| report["retryAt"].as_u64().is_some_and(|at| at > now)) {
        return false;
    }
    if !urgent && wait_until == Some("all") && live > 0 {
        return false;
    }
    true
}

/// The wait before a wake that failed this many times, or that the person has to hear of it.
pub fn wake_retry(tries: usize) -> Option<u64> {
    WAKE_RETRY_MS.get(tries.checked_sub(1)?).copied()
}

/// Whether a report needs its parent now, whatever it waits for.
pub fn is_urgent(status: &str) -> bool {
    URGENT_REPORTS.contains(&status)
}

/// Whether a side thread may start: a level deeper than the caps allow never does.
pub fn may_start(depth: u64, depth_cap: u64, started: usize, per_task: u64, fresh: bool) -> Result<(), &'static str> {
    if depth > depth_cap {
        return Err("depth_limit");
    }
    if !fresh && u64::try_from(started).unwrap_or(u64::MAX) >= per_task {
        return Err("task_full");
    }
    Ok(())
}

/// Whether a start is too fast: more than ten in a minute in one tree.
pub fn too_fast(starts_in_minute: usize) -> bool {
    starts_in_minute >= STARTS_PER_MINUTE
}

/// A tree's time cap: whether its run has gone past its hours.
pub fn time_up(since: u64, hours: u64, now: u64) -> bool {
    hours > 0 && now.saturating_sub(since) >= hours.saturating_mul(3_600_000)
}

/// Whether a tree has used its token budget (0 means no cap).
pub fn over_budget(tokens: u64, cap: u64, extra: u64) -> bool {
    cap > 0 && tokens >= cap.saturating_add(extra)
}

/// The turns a reopened side thread gets: a little more when it had used them all.
pub fn reopened_turns(turns: u64, max_turns: u64) -> u64 {
    if turns >= max_turns { turns.saturating_add(MORE_TURNS) } else { max_turns }
}

/// What a side thread is told after a quiet turn.
pub fn continue_prompt(turns: u64, max_turns: u64, quiet: u64) -> String {
    let left = max_turns.saturating_sub(turns);
    let mut lines = vec![format!(
        "(Side thread, turn {} of {max_turns}: nobody wrote this, AppuBot sends it while your task is open.)",
        turns + 1
    )];
    if quiet >= 2 {
        lines.push("You have ended turns without a report. If the work is done, call report_to_parent with status \"done\" now; if you can't go on, report \"failed\" or \"blocked\" with why.".to_owned());
    } else {
        lines.push(
            "Carry on with your brief. When it is done, call report_to_parent with status \"done\" and a summary."
                .to_owned(),
        );
    }
    if left <= 2 {
        lines.push(format!("Only {left} turn{} left: wrap up and report.", if left == 1 { "" } else { "s" }));
    }
    lines.join("\n")
}

/// How a side thread's brief opens for its agent.
pub fn brief_preface(title: &str, from: &str, depth_left: u64, max_turns: u64) -> String {
    let tail =
        if depth_left > 0 { String::new() } else { " Do this work yourself: no side threads from here.".to_owned() };
    format!(
        "(A side thread, started by \"{from}\". You have up to {max_turns} turns; finish with report_to_parent.{tail})\n\n# {title}\n\n"
    )
}

/// The prompt that wakes a chat with its side threads' reports.
pub fn render_reports(reports: &[Value], live: usize, again: bool) -> String {
    let head = format!(
        "(Side thread report{}: nobody wrote this, AppuBot sends it when side threads report{})",
        if reports.len() == 1 { "" } else { "s" },
        if again { ", again after a restart: you may have seen some of these already" } else { "" }
    );
    let mut lines = vec![format!("{head}."), String::new()];
    for report in reports {
        let title = report["title"].as_str().unwrap_or("");
        let status = report["status"].as_str().unwrap_or("");
        let summary = report["summary"].as_str().unwrap_or("").trim();
        let took = report["tookMs"].as_u64().map(|ms| format!(" · {}m", (ms / 60_000).max(1))).unwrap_or_default();
        let agent = report["agent"].as_str().unwrap_or("");
        let model = report["model"].as_str().unwrap_or("");
        let on = [agent, model].iter().filter(|part| !part.is_empty()).copied().collect::<Vec<_>>().join(" ");
        let head = if on.is_empty() {
            format!("## {title} [{status}]{took}")
        } else {
            format!("## {title} [{status}] ({on}{took})")
        };
        lines.push(head);
        lines.push(format!("thread_id: {}", report["threadId"].as_str().unwrap_or("")));
        lines.push(summary.to_owned());
        if let Some(files) = report["files"].as_array().filter(|files| !files.is_empty()) {
            let names: Vec<&str> = files.iter().filter_map(Value::as_str).collect();
            lines.push(format!("Files: {}", names.join(", ")));
        }
    }
    lines.push(String::new());
    lines.push(if live > 0 {
        format!("{live} side thread{} still going. Act on these reports (start, steer or stop side threads), then call wait_threads and end your turn.", if live == 1 { " is" } else { "s are" })
    } else {
        "Every side thread has ended. Give the person the result.".to_owned()
    });
    lines.join("\n")
}

/// A side thread's row for the card.
pub fn thread_row(thread: &Value, threads: &[Value]) -> Value {
    let id = thread["id"].as_str().unwrap_or("");
    let state = task_state(thread.get("task")).unwrap_or_default();
    json!({
        "id": id,
        "title": crate::bdots_agent_input::clip(thread["title"].as_str().unwrap_or(""), 80),
        "state": state,
        "live": is_live(&state),
        "status": thread_status(&state),
        "children": children_of(threads, id).len(),
        "liveUnder": live_under(threads, id),
        "rollUp": roll_up_state(thread, threads).unwrap_or_default(),
    })
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(threads: usize, live: usize, depth: u64) -> Vec<(&'static str, String)> {
    vec![
        ("threads", count_label(threads)),
        ("live", count_label(live)),
        ("depth", count_label(usize::try_from(depth).unwrap_or(usize::MAX))),
        ("atOnce", count_label(PER_COMPUTER as usize)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn thread(id: &str, parent: Option<&str>, state: &str) -> Value {
        match parent {
            Some(parent) => json!({"id": id, "title": format!("T {id}"), "task": {"parentId": parent, "state": state}}),
            None => json!({"id": id, "title": format!("T {id}")}),
        }
    }

    #[test]
    fn states() {
        assert_eq!(STEP_GAP_MS, 1_500);
        assert_eq!(QUIET_TURNS_MAX, 3);
        assert_eq!(WAKE_RETRY_MS, [30_000, 120_000, 600_000]);
        assert_eq!(STARTS_PER_MINUTE, 10);
        assert_eq!(PER_COMPUTER, 6);
        assert_eq!(STATE_ORDER.len(), 7);
        assert_eq!(LIVE_STATES.len(), 4);
        assert_eq!(EVENTS.len(), 14);
        assert!(state_ok("blocked"));
        assert!(!state_ok("new"));
        assert!(is_live("queued"));
        assert!(is_live("blocked"));
        assert!(!is_live("done"));
        assert!(is_ended("done"));
        assert!(is_ended("stopped"));
        assert!(!is_ended("working"));
        assert!(is_open("failed"));
        assert!(!is_open("done"));
        assert_eq!(thread_status("working"), "running");
        assert_eq!(thread_status("waiting"), "waiting");
        assert_eq!(thread_status("failed"), "error");
        assert_eq!(thread_status("done"), "idle");
        assert!(rank("waiting") < rank("working"));
        assert!(rank("working") < rank("done"));
    }

    #[test]
    fn moves() {
        assert_eq!(next_state("new", "start"), Ok("working"));
        assert_eq!(next_state("new", "queue"), Ok("queued"));
        assert_eq!(next_state("queued", "slot"), Ok("working"));
        assert_eq!(next_state("working", "busy"), Ok("queued"));
        assert_eq!(next_state("working", "wait"), Ok("waiting"));
        assert_eq!(next_state("waiting", "answered"), Ok("working"));
        assert_eq!(next_state("working", "turn"), Ok("working"));
        assert_eq!(next_state("working", "done"), Ok("done"));
        assert_eq!(next_state("queued", "fail"), Ok("failed"));
        assert_eq!(next_state("working", "fail"), Ok("failed"));
        assert_eq!(next_state("working", "ask"), Ok("blocked"));
        assert_eq!(next_state("blocked", "unblock"), Ok("working"));
        assert_eq!(next_state("waiting", "stop"), Ok("stopped"));
        assert_eq!(next_state("blocked", "stop"), Ok("stopped"));
        assert_eq!(next_state("stopped", "reopen"), Ok("working"));
        assert_eq!(next_state("failed", "reopen"), Ok("working"));
        assert!(next_state("done", "turn").is_err());
        assert!(next_state("queued", "wait").is_err());
        assert!(next_state("done", "stop").is_err());
        assert!(can_move("working", "block"));
        assert!(!can_move("new", "done"));
    }

    #[test]
    fn trees() {
        let threads = vec![
            thread("chat", None, ""),
            thread("a", Some("chat"), "working"),
            thread("b", Some("a"), "waiting"),
            thread("c", Some("chat"), "done"),
        ];
        assert_eq!(task_state(Some(&threads[1]["task"])).as_deref(), Some("working"));
        assert_eq!(task_state(Some(&json!({"state": "weird"}))).as_deref(), Some("working"));
        assert!(task_state(None).is_none());
        assert!(is_side_thread(Some(&json!({}))));
        assert!(!is_side_thread(None));
        assert_eq!(children_of(&threads, "chat").len(), 2);
        assert_eq!(children_of(&threads, "a").len(), 1);
        let tree = tree_of(&threads, "chat");
        assert_eq!(tree.len(), 3);
        assert_eq!(tree[0]["id"], "a");
        assert_eq!(live_under(&threads, "chat"), 2);
        assert_eq!(live_under(&threads, "c"), 0);
        assert_eq!(roll_up_state(&threads[1], &threads).as_deref(), Some("waiting"));
        assert_eq!(roll_up_state(&threads[2], &threads).as_deref(), Some("done"));
        assert_eq!(roll_up_state(&threads[0], &threads), None);
        let row = thread_row(&threads[1], &threads);
        assert_eq!(row["children"], 1);
        assert_eq!(row["liveUnder"], 1);
        assert_eq!(row["rollUp"], "waiting");
    }

    #[test]
    fn wakes() {
        let now = 1_000_000;
        let waiting = json!({"posted": 5, "tries": 0});
        assert_eq!(unread_reports(&[waiting.clone()]).len(), 1);
        assert!(wake_due(&[waiting.clone()], false, None, 0, now));
        assert!(!wake_due(&[json!({"tries": 0})], false, None, 0, now));
        let retrying = json!({"posted": 5, "retryAt": now + 10});
        assert!(!wake_due(&[retrying], false, None, 0, now));
        assert!(!wake_due(&[waiting.clone()], false, Some("all"), 2, now));
        assert!(wake_due(&[waiting.clone()], true, Some("all"), 2, now));
        let consumed = json!({"posted": 5, "consumed": 6});
        assert!(!wake_due(&[consumed], true, None, 0, now));
        assert_eq!(wake_retry(1), Some(30_000));
        assert_eq!(wake_retry(3), Some(600_000));
        assert_eq!(wake_retry(4), None);
        assert!(is_urgent("failed"));
        assert!(is_urgent("question"));
        assert!(!is_urgent("done"));
    }

    #[test]
    fn caps_and_prompts() {
        assert_eq!(may_start(1, 2, 0, 5, true), Ok(()));
        assert_eq!(may_start(3, 2, 0, 5, true), Err("depth_limit"));
        assert_eq!(may_start(1, 2, 5, 5, false), Err("task_full"));
        assert_eq!(may_start(1, 2, 9, 5, true), Ok(()));
        assert!(too_fast(10));
        assert!(!too_fast(9));
        assert!(time_up(0, 2, 2 * 3_600_000));
        assert!(!time_up(0, 2, 3_600_000));
        assert!(!time_up(0, 0, u64::MAX));
        assert!(over_budget(100, 100, 0));
        assert!(!over_budget(150, 100, 60));
        assert!(!over_budget(10, 0, 0));
        assert_eq!(reopened_turns(5, 20), 20);
        assert_eq!(reopened_turns(20, 20), 30);
        let prompt = continue_prompt(4, 10, 0);
        assert!(prompt.contains("turn 5 of 10"));
        assert!(!prompt.contains("Only"));
        assert!(continue_prompt(8, 10, 0).contains("Only 2 turns left"));
        assert!(continue_prompt(9, 10, 0).contains("Only 1 turn left"));
        assert!(continue_prompt(0, 3, 2).contains("without a report"));
        assert!(brief_preface("Report", "Mochi", 1, 8).contains("# Report"));
        assert!(brief_preface("Report", "Mochi", 0, 8).contains("Do this work yourself"));
        let reports = vec![
            json!({"threadId": "a", "title": "Report", "status": "done", "summary": "All in", "agent": "Codex", "model": "gpt", "tookMs": 90_000, "files": ["/o/a.pdf"]}),
        ];
        let text = render_reports(&reports, 0, false);
        assert!(text.contains("## Report [done] (Codex gpt · 1m)"));
        assert!(text.contains("thread_id: a"));
        assert!(text.contains("Files: /o/a.pdf"));
        assert!(text.contains("Every side thread has ended"));
        assert!(render_reports(&reports, 2, true).contains("still going"));
        assert_eq!(count_label(1_500), "1.5K");
        assert_eq!(summary(3, 2, 1).len(), 4);
    }
}
