use super::*;
pub(super) fn routine() -> Routine {
    Routine {
        id: "routine".into(),
        bot_id: "bot".into(),
        name: "Check".into(),
        instruction: "Check status".into(),
        triggers: vec![Trigger::Interval { seconds: 60 }],
        enabled: true,
        created_at: 0,
        updated_at: 0,
        next_runs: vec![Some(60_000)],
        webhook_key: "secret".into(),
        deleted: false,
        timeout_seconds: default_timeout(),
        last_error: None,
        watch: vec![],
        idle_runs: 0,
        missed_policy: "skip".into(),
        limit_policy: "wait".into(),
        outputs: vec![],
        thread: false,
        model: None,
        pipeline: vec![],
    }
}
#[test]
fn a_channel_mention_queues_only_the_event_routines_that_match() {
    let store = Store::open(std::path::Path::new(":memory:")).unwrap();
    let routines = Routines::default();
    let mut mentioned = routine();
    mentioned.triggers = vec![Trigger::Event {
        source: "slack".into(),
        event: "app_mention".into(),
        filters: [("channel".into(), "C1".into())].into(),
    }];
    let mut other = routine();
    other.id = "other".into();
    other.triggers = vec![Trigger::Event {
        source: "telegram".into(),
        event: "mention".into(),
        filters: std::collections::BTreeMap::default(),
    }];
    routines
        .change(&store, |s| {
            s.routines.extend([mentioned, other]);
            Ok(())
        })
        .unwrap();
    let queued = routines.receive_event(
        &store,
        &json!({"source": "slack", "event": "app_mention", "channel": "C1", "text": "build this"}),
        Some("slack-1".into()),
    );
    assert_eq!(queued, ["routine"]);
    let state = routines.state.locked();
    assert_eq!(state.runs.len(), 1, "only the matching routine ran");
    assert_eq!(state.runs[0].bot_id, "bot");
}

#[test]
fn pending_runs_survive_restart_but_running_runs_are_not_duplicated() {
    let store = Store::open(std::path::Path::new(":memory:")).unwrap();
    let routines = Routines::default();
    let r = routine();
    let pending = new_run(&r, Value::Null, None);
    let mut running = new_run(&r, Value::Null, None);
    running.status = Status::Running;
    routines
        .change(&store, |s| {
            s.routines.push(r);
            s.runs.extend([pending, running]);
            Ok(())
        })
        .unwrap();
    let restored = Routines::default();
    restored.restore(&store).unwrap();
    let state = restored.state.locked();
    assert_eq!(state.runs[0].status, Status::Pending);
    assert_eq!(state.runs[1].status, Status::Recovering);
}
#[test]
fn pause_cancels_pending_and_resume_recalculates_schedule() {
    let store = Store::open(std::path::Path::new(":memory:")).unwrap();
    let routines = Routines::default();
    let r = routine();
    routines
        .change(&store, |s| {
            s.runs.push(new_run(&r, Value::Null, None));
            s.routines.push(r);
            Ok(())
        })
        .unwrap();
    routines.set_enabled(&store, "bot", "routine", false).unwrap();
    assert_eq!(routines.state.locked().runs[0].status, Status::Cancelled);
    routines.set_enabled(&store, "bot", "routine", true).unwrap();
    assert!(routines.state.locked().routines[0].next_runs[0].unwrap() > now_ms());
}
#[test]
fn duplicate_delivery_is_idempotent_and_cross_bot_edits_fail() {
    let store = Store::open(std::path::Path::new(":memory:")).unwrap();
    let routines = Routines::default();
    routines
        .change(&store, |s| {
            s.routines.push(routine());
            Ok(())
        })
        .unwrap();
    let first = routines.enqueue(&store, "bot", "routine", Value::Null, Some("same".into()), false).unwrap();
    let second = routines.enqueue(&store, "bot", "routine", Value::Null, Some("same".into()), false).unwrap();
    assert_eq!(first["run"]["id"], second["run"]["id"]);
    assert!(routines.set_enabled(&store, "other", "routine", false).is_err());
    assert!(routines.enqueue(&store, "other", "routine", Value::Null, None, true).is_err());
    assert!(routines.owns("bot", "routine") && !routines.owns("other", "routine"));
    assert!(routines.enqueue(&store, "bot", "routine", Value::Null, None, false).is_err());
}
#[test]
fn a_delivery_while_a_retry_waits_is_queued() {
    let store = Store::open(std::path::Path::new(":memory:")).unwrap();
    let routines = Routines::default();
    let r = routine();
    let mut waiting = new_run(&r, json!({"text": "first"}), None);
    waiting.not_before = Some(now_ms() + 60_000);
    routines
        .change(&store, |s| {
            s.routines.push(r);
            s.runs.push(waiting);
            Ok(())
        })
        .unwrap();
    routines.enqueue(&store, "bot", "routine", json!({"text": "second"}), None, false).unwrap();
    let third = routines.enqueue(&store, "bot", "routine", json!({"text": "third"}), None, false);
    assert_eq!(third.unwrap_err().downcast::<Refused>().unwrap(), Refused::Busy, "the queued delivery is");
    assert_eq!(routines.state.locked().runs.len(), 2);
}

#[test]
fn two_routines_at_the_same_minute_are_marked_as_a_conflict() {
    let mut runs = vec![json!({"routineId": "a", "createdAt": 60_000, "scheduledFor": 60_000})];
    let mut scheduled = vec![
        json!({"routineId": "a", "at": 60_000}),
        json!({"routineId": "b", "at": 60_000}),
        json!({"routineId": "c", "at": 120_000}),
    ];
    super::calendar::mark_conflicts(&mut runs, &mut scheduled);
    assert_eq!(runs[0]["conflict"], 2);
    assert_eq!(scheduled[0]["conflict"], 2);
    assert_eq!(scheduled[1]["conflict"], 2);
    assert_eq!(scheduled[2]["conflict"], 1);
}

#[test]
fn a_runs_step_moves_the_bar_and_fills_by_the_known_total() {
    // Before any tool: no steps counted, the bar barely moves.
    let start = RunStep::after_steps(0, "");
    assert!(start.progress() > 0.0 && start.progress() < 0.2);
    // Each tool approaches 0.9 but never claims completion while the total is unknown.
    let more = RunStep::after_steps(6, "Run the tests");
    assert!(more.progress() > start.progress() && more.progress() < 0.95);
    assert_eq!(more.label, "Run the tests");
    // With a known total the bar is exactly the finished steps over it.
    let measured = RunStep { index: 2, total: 4, label: String::new() };
    assert_eq!(measured.progress(), 0.5);
    let done = RunStep { index: 4, total: 4, label: String::new() };
    assert_eq!(done.progress(), 1.0);
    let over = RunStep { index: 5, total: 4, label: String::new() };
    assert_eq!(over.progress(), 1.0, "past the total, it stays full");
}

#[test]
fn a_cancelled_run_is_kept_as_the_persons_choice() {
    let mut run = new_run(&routine(), Value::Null, None);
    run.cancelled = true;
    super::cancel_run(&mut run);
    assert_eq!(run.status, Status::Cancelled);
    assert!(run.cancelled, "the mark survives so no retry follows");
}
