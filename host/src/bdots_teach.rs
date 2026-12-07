#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's `apps/desktop/src/main/core/services/teach.ts`
//! (Apache 2.0): a recording turned into words — each click, drag, typing, key and scroll described
//! as the bot reads it, a sample of screenshots, and where the demo was given. Only `botInsights` uses this.

use serde_json::{Value, json};

/// Events one recording keeps.
pub const MAX_EVENTS: usize = 400;

/// Screenshots kept from a recording.
pub const MAX_SHOTS: usize = 12;

/// Apps whose own input is never recorded (the app recording it).
pub const SELF_APPS: [&str; 2] = ["appubot", "electron"];

/// Typing within this of the last typed text is the same text.
pub const TYPE_JOIN_MS: u64 = 1_500;

/// A press-and-release shorter than this, in pixels, is a click.
pub const DRAG_MIN_PX: f64 = 4.0;

/// The screenshot taken at each click is the screen at half size.
pub const SHOT_SCALE: f64 = 0.5;

/// And at this JPEG quality.
pub const SHOT_QUALITY: f64 = 0.5;

/// Longest window title a step names.
pub const TITLE_MAX: usize = 60;

/// Longest typed text a step quotes.
pub const TEXT_MAX: usize = 200;

/// Longest target label a step names.
pub const LABEL_MAX: usize = 60;

/// The event kinds a recording has.
pub const KINDS: [&str; 7] = ["click", "right_click", "drag_end", "typed", "key", "scroll", "look"];

/// Whether an event's app says it is the app recording it (and is skipped).
pub fn is_self_app(app: &str) -> bool {
    SELF_APPS.iter().any(|self_app| self_app.eq_ignore_ascii_case(app))
}

/// How many events a recording keeps.
pub fn keep_events(len: usize) -> usize {
    len.min(MAX_EVENTS)
}

/// The text a judge sees where a step would keep the app's own name.
pub fn truncate(text: &str, max: usize) -> String {
    crate::bdots_agent_input::clip(text, max)
}

/// One event as a step's words (none for a kind with no words).
pub fn describe_event(event: &Value) -> Option<String> {
    let round = |value: Option<f64>| value.unwrap_or(0.0).round() as i64;
    let app = event["app"].as_str().filter(|app| !app.is_empty());
    let title = event["window_title"].as_str().filter(|title| !title.is_empty());
    let where_ = match (app, title) {
        (Some(app), Some(title)) => format!(" in {app} (\"{}\")", truncate(title, TITLE_MAX)),
        (Some(app), None) => format!(" in {app}"),
        _ => String::new(),
    };
    let at = event["x"]
        .as_f64()
        .map(|x| format!(" at ({},{})", round(Some(x)), round(event["y"].as_f64())))
        .unwrap_or_default();
    let modifiers = event["modifiers"]
        .as_array()
        .map_or_else(Vec::new, |list| list.iter().filter_map(Value::as_str).map(str::to_owned).collect::<Vec<_>>());
    match event["kind"].as_str().unwrap_or("") {
        "click" | "right_click" => {
            let axis = &event["ax"];
            let label = axis["title"].as_str().or_else(|| axis["label"].as_str()).or_else(|| axis["value"].as_str());
            let target = match (label, axis["role"].as_str()) {
                (Some(label), Some(role)) => format!(" '{}' ({role})", truncate(label, LABEL_MAX)),
                (Some(label), None) => format!(" '{}'", truncate(label, LABEL_MAX)),
                (None, Some(role)) => format!(" a {role}"),
                _ => String::new(),
            };
            let verb = match event["kind"].as_str().unwrap_or("") {
                "right_click" => "Right-clicked",
                _ => match event["count"].as_u64().unwrap_or(1) {
                    n if n >= 3 => "Triple-clicked",
                    2 => "Double-clicked",
                    _ => "Clicked",
                },
            };
            let mods = if modifiers.is_empty() { String::new() } else { format!(" with {}", modifiers.join("+")) };
            Some(format!("{verb}{target}{where_}{at}{mods}"))
        }
        "drag_end" => Some(format!(
            "Dragged from ({},{}) to ({},{}){where_}",
            round(event["from"]["x"].as_f64()),
            round(event["from"]["y"].as_f64()),
            round(event["x"].as_f64()),
            round(event["y"].as_f64())
        )),
        "typed" => Some(format!("Typed '{}'{where_}", truncate(event["text"].as_str().unwrap_or(""), TEXT_MAX))),
        "key" => {
            let key = event["key"].as_str().or_else(|| event["chars"].as_str()).unwrap_or("?");
            let mut parts = modifiers;
            parts.push(key.to_owned());
            Some(format!("Pressed {}{where_}", parts.join("+")))
        }
        "scroll" => {
            let dy = event["dy"].as_f64().unwrap_or(0.0);
            let dx = event["dx"].as_f64().unwrap_or(0.0);
            let way = if dy > 0.0 {
                "down"
            } else if dy < 0.0 {
                "up"
            } else if dx > 0.0 {
                "right"
            } else {
                "left"
            };
            Some(format!("Scrolled {way}{where_}{at}"))
        }
        _ => None,
    }
}

/// At most `n` items, evenly spaced through the list (both ends kept).
pub fn evenly_spaced<T: Clone>(items: &[T], n: usize) -> Vec<T> {
    if items.len() <= n {
        return items.to_vec();
    }
    if n == 0 {
        return Vec::new();
    }
    if n == 1 {
        return items.first().cloned().into_iter().collect();
    }
    (0..n).filter_map(|index| items.get((index * (items.len() - 1)) / (n - 1)).cloned()).collect()
}

/// Where a recording was made, as the bot is told.
pub fn taught_on(own_server: bool, headless: bool, machine: &str) -> String {
    if own_server {
        "server (my own server, through its screen)".to_owned()
    } else if headless {
        "computer (my AppuBot computer, through its screen)".to_owned()
    } else {
        machine.to_owned()
    }
}

/// Whether a press and release is a click rather than a drag.
pub fn is_click(from: (f64, f64), to: (f64, f64)) -> bool {
    ((to.0 - from.0).powi(2) + (to.1 - from.1).powi(2)).sqrt() < DRAG_MIN_PX
}

/// Whether a piece of typing joins the last one.
pub fn joins_typing(last_at: u64, now: u64) -> bool {
    now.saturating_sub(last_at) <= TYPE_JOIN_MS
}

/// The steps of a recording, in order.
pub fn steps_of(events: &[Value]) -> Vec<String> {
    events.iter().filter_map(describe_event).collect()
}

/// The numbered steps a summary lists.
pub fn numbered(steps: &[String]) -> String {
    steps.iter().enumerate().map(|(index, step)| format!("{}. {step}", index + 1)).collect::<Vec<_>>().join("\n")
}

/// The screenshots a summary attaches, in order.
pub fn shots_of(events: &[Value], max: usize) -> Vec<String> {
    let shots: Vec<String> = events
        .iter()
        .filter_map(|event| event["screenshot_base64"].as_str().filter(|shot| !shot.is_empty()).map(str::to_owned))
        .collect();
    evenly_spaced(&shots, max)
}

/// A step row for the card.
pub fn step_row(index: usize, step: &str) -> Value {
    json!({
        "index": index + 1,
        "step": crate::bdots_agent_input::clip(step, 120),
    })
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(steps: usize, shots: usize, kept: usize) -> Vec<(&'static str, String)> {
    vec![
        ("steps", count_label(steps)),
        ("shots", count_label(shots)),
        ("kept", count_label(kept)),
        ("max", count_label(MAX_EVENTS)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn click(x: f64, y: f64, count: u64) -> Value {
        json!({"kind": "click", "x": x, "y": y, "count": count, "app": "Safari", "window_title": "Inbox"})
    }

    #[test]
    fn limits() {
        assert_eq!(MAX_EVENTS, 400);
        assert_eq!(MAX_SHOTS, 12);
        assert_eq!(SELF_APPS.len(), 2);
        assert_eq!(TYPE_JOIN_MS, 1_500);
        assert_eq!(DRAG_MIN_PX, 4.0);
        assert_eq!(SHOT_SCALE, 0.5);
        assert_eq!(KINDS.len(), 7);
        assert!(is_self_app("AppuBot"));
        assert!(is_self_app("electron"));
        assert!(!is_self_app("Safari"));
        assert_eq!(keep_events(10), 10);
        assert_eq!(keep_events(500), MAX_EVENTS);
        assert_eq!(truncate("abcdef", 4), "abc…");
    }

    #[test]
    fn clicks() {
        let one = describe_event(&click(10.4, 20.6, 1)).unwrap();
        assert_eq!(one, "Clicked in Safari (\"Inbox\") at (10,21)");
        assert!(describe_event(&click(0.0, 0.0, 2)).unwrap().starts_with("Double-clicked"));
        assert!(describe_event(&click(0.0, 0.0, 3)).unwrap().starts_with("Triple-clicked"));
        let labeled = json!({"kind": "click", "ax": {"title": "Send", "role": "button"}});
        assert_eq!(describe_event(&labeled).unwrap(), "Clicked 'Send' (button)");
        let role_only = json!({"kind": "click", "ax": {"role": "link"}});
        assert_eq!(describe_event(&role_only).unwrap(), "Clicked a link");
        let right = json!({"kind": "right_click", "modifiers": ["cmd", "shift"]});
        assert_eq!(describe_event(&right).unwrap(), "Right-clicked with cmd+shift");
        assert!(describe_event(&json!({"kind": "look"})).is_none());
        assert!(describe_event(&json!({})).is_none());
    }

    #[test]
    fn others() {
        let drag = json!({"kind": "drag_end", "from": {"x": 1.2, "y": 2.8}, "x": 30.0, "y": 40.0});
        assert_eq!(describe_event(&drag).unwrap(), "Dragged from (1,3) to (30,40)");
        let typed = json!({"kind": "typed", "text": "hello", "app": "Notes"});
        assert_eq!(describe_event(&typed).unwrap(), "Typed 'hello' in Notes");
        let key = json!({"kind": "key", "key": "s", "modifiers": ["cmd"]});
        assert_eq!(describe_event(&key).unwrap(), "Pressed cmd+s");
        let chars = json!({"kind": "key", "chars": "?"});
        assert_eq!(describe_event(&chars).unwrap(), "Pressed ?");
        let down = json!({"kind": "scroll", "dy": 40.0, "x": 5.0, "y": 6.0});
        assert_eq!(describe_event(&down).unwrap(), "Scrolled down at (5,6)");
        assert_eq!(describe_event(&json!({"kind": "scroll", "dy": -1.0})).unwrap(), "Scrolled up");
        assert_eq!(describe_event(&json!({"kind": "scroll", "dx": 1.0})).unwrap(), "Scrolled right");
        assert_eq!(describe_event(&json!({"kind": "scroll"})).unwrap(), "Scrolled left");
        assert!(describe_event(&json!({"kind": "typed", "text": &"x".repeat(400)})).unwrap().chars().count() < 220);
    }

    #[test]
    fn sampling_and_places() {
        let items: Vec<u32> = (0..10).collect();
        assert_eq!(evenly_spaced(&items, 20), items);
        assert_eq!(evenly_spaced(&items, 0), Vec::<u32>::new());
        assert_eq!(evenly_spaced(&items, 1), vec![0]);
        let sampled = evenly_spaced(&items, 3);
        assert_eq!(sampled, vec![0, 4, 9]);
        assert_eq!(evenly_spaced(&items, 5), vec![0, 2, 4, 6, 9]);
        assert_eq!(taught_on(true, true, "Mac"), "server (my own server, through its screen)");
        assert_eq!(taught_on(false, true, "Mac"), "computer (my AppuBot computer, through its screen)");
        assert_eq!(taught_on(false, false, "Mac"), "Mac");
        assert!(is_click((0.0, 0.0), (1.0, 1.0)));
        assert!(!is_click((0.0, 0.0), (10.0, 0.0)));
        assert!(joins_typing(1_000, 2_500));
        assert!(!joins_typing(1_000, 2_501));
        assert!(joins_typing(2_000, 1_000));
    }

    #[test]
    fn steps() {
        let events = vec![click(1.0, 2.0, 1), json!({"kind": "typed", "text": "hi"}), json!({"kind": "look"})];
        let steps = steps_of(&events);
        assert_eq!(steps.len(), 2);
        assert!(numbered(&steps).starts_with("1. Clicked"));
        assert!(numbered(&steps).contains("\n2. Typed 'hi'"));
        assert_eq!(numbered(&[]), "");
        let shots = vec![
            json!({"screenshot_base64": "a"}),
            json!({"screenshot_base64": ""}),
            json!({"screenshot_base64": "b"}),
            json!({}),
        ];
        assert_eq!(shots_of(&shots, 12), ["a", "b"]);
        assert_eq!(shots_of(&shots, 1), ["a"]);
        let row = step_row(0, "Clicked 'Send'");
        assert_eq!(row["index"], 1);
        assert_eq!(count_label(1_500), "1.5K");
        assert_eq!(summary(2, 1, 2).len(), 4);
    }
}
