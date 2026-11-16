//! The parts of a plugin recipe that need no bot: how its routines and design system are read.

use super::*;

#[test]
fn a_routine_needs_a_name_an_instruction_and_when_it_runs() {
    let daily = routine(
        &json!({"name": "Morning brief", "instruction": "Summarize the inbox.", "schedule": {"kind": "daily", "time": "08:30"}}),
        "routines.json",
    )
    .expect("a calendar routine");
    assert_eq!(daily["name"], "Morning brief");
    assert_eq!(daily["enabled"], true);
    assert_eq!(daily["triggers"][0]["expression"], "30 8 * * *");

    let manual = routine(&json!({"name": "On ask", "instruction": "Do it.", "triggers": []}), "routines.json")
        .expect("host triggers pass through");
    assert_eq!(manual["triggers"], json!([]));

    for broken in [
        json!({"instruction": "Do it.", "schedule": {"kind": "daily"}}),
        json!({"name": "No instruction", "schedule": {"kind": "daily"}}),
        json!({"name": "No schedule", "instruction": "Do it."}),
        json!({"name": "Hourly", "instruction": "Do it.", "schedule": {"kind": "hourly"}}),
    ] {
        assert!(routine(&broken, "routines.json").is_err(), "accepted {broken}");
    }
}

#[test]
fn a_plugin_can_only_pick_a_design_system_this_host_ships() {
    assert_eq!(design_system(None).expect("none"), None);
    assert_eq!(design_system(Some("neutral")).expect("shipped"), Some("neutral".into()));
    assert!(design_system(Some("acme-brand")).is_err(), "a plugin can't invent one");
}
