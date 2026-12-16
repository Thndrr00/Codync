#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from coucou's `windows/src/mochi/minibots.ts`: mini Mochi sizing, the
//! device-pixel-ratio cap and state synchronization. Only `botInsights` calls this.

use serde_json::{Value, json};

/// Fraction of the canvas a mini Mochi's body occupies (0.6).
pub const BODY_SCALE: f64 = 0.6;

/// Highest device pixel ratio a mini canvas uses.
pub const MAX_DPR: f64 = 2.0;

/// Device pixel ratio when the browser reports none.
pub const DEFAULT_DPR: f64 = 1.0;

/// Fallback colour for a task without one.
pub const DEFAULT_COLOR: &str = "#F5F6F8";

/// Canvas size for a body of `body_size` CSS points (engineSize).
pub fn engine_size(body_size: f64) -> f64 {
    body_size / BODY_SCALE
}

/// Slot size for a body: the body itself (the canvas overflows it).
pub fn slot_size(body_size: f64) -> f64 {
    body_size
}

/// Device pixel ratio, capped at MAX_DPR and never below one.
pub fn effective_dpr(device_dpr: f64) -> f64 {
    if !device_dpr.is_finite() || device_dpr <= 0.0 { DEFAULT_DPR } else { device_dpr.min(MAX_DPR) }
}

/// Pixel size of a CSS-size canvas at a device pixel ratio.
pub fn pixel_size(css_size: f64, dpr: f64) -> i64 {
    (css_size * effective_dpr(dpr)).round() as i64
}

/// Whether a canvas must be resized after a monitor change.
pub fn needs_resize(canvas_px: i64, css_size: f64, dpr: f64) -> bool {
    canvas_px != pixel_size(css_size, dpr)
}

/// CSS pixel label of a size.
pub fn css_label(size: f64) -> String {
    format!("{size}px")
}

/// Canvas dimensions (CSS and backing pixels) for a body size.
pub fn canvas_dimensions(body_size: f64, dpr: f64) -> Value {
    let css = engine_size(body_size);
    json!({"css": css, "px": pixel_size(css, dpr), "slot": slot_size(body_size)})
}

/// Number of live mini Mochis (miniBotCount).
pub fn mini_bot_count(entries: &[Value]) -> usize {
    entries.len()
}

/// Live ids whose task is no longer present (pruneMiniBots).
pub fn pruned_ids(entries: &[Value], present: &[String]) -> Vec<String> {
    entries
        .iter()
        .filter_map(|entry| entry["taskId"].as_str())
        .filter(|id| !present.iter().any(|task_id| task_id == id))
        .map(str::to_owned)
        .collect()
}

/// A task with a given id.
pub fn task_by_id<'a>(tasks: &'a [Value], id: &str) -> Option<&'a Value> {
    tasks.iter().find(|task| task["id"].as_str() == Some(id))
}

/// Mini entries with state and colour synchronized from their tasks (syncMiniBotStates).
pub fn sync_states(entries: &[Value], tasks: &[Value]) -> Vec<Value> {
    entries
        .iter()
        .map(|entry| {
            let mut out = entry.clone();
            if let Some(task) = task_by_id(tasks, entry["taskId"].as_str().unwrap_or("")) {
                if let Some(object) = out.as_object_mut() {
                    object.insert("state".to_owned(), Value::String(state_for(task).to_owned()));
                    object.insert("color".to_owned(), Value::String(color_for(task).to_owned()));
                }
            }
            out
        })
        .collect()
}

/// Mini entries after a dance tick (tickMiniBots).
pub fn sync_dancing(entries: &[Value], dancing_ids: &[String]) -> Vec<Value> {
    entries
        .iter()
        .map(|entry| {
            let mut out = entry.clone();
            let id = entry["taskId"].as_str().unwrap_or("");
            let dancing = dancing_ids.iter().any(|dancing| dancing == id);
            if let Some(object) = out.as_object_mut() {
                object.insert("dancing".to_owned(), Value::Bool(dancing));
            }
            out
        })
        .collect()
}

/// State of a task, with a fallback.
pub fn state_for(task: &Value) -> &str {
    let state = task["state"].as_str().unwrap_or("");
    if state.is_empty() { "idle" } else { state }
}

/// Colour of a task, with a fallback.
pub fn color_for(task: &Value) -> &str {
    let color = task["color"].as_str().unwrap_or("");
    if color.is_empty() { DEFAULT_COLOR } else { color }
}

/// Permanent emote of a task, if any.
pub fn emote_for(task: &Value) -> Option<&str> {
    task["emote"].as_str().filter(|emote| !emote.is_empty())
}

/// Permanent eye of a task, if any.
pub fn eye_for(task: &Value) -> Option<&str> {
    let eye = task["miniEye"].as_str().unwrap_or("");
    if eye.is_empty() { task["eye"].as_str().filter(|eye| !eye.is_empty()) } else { Some(eye) }
}

/// Whether a task has a mini representation.
pub fn is_mini(task: &Value) -> bool {
    task["id"].as_str().is_some_and(|id| !id.is_empty())
}

/// Time step for a frame, capped to a sane range.
pub fn tick_delta(dt: f64) -> f64 {
    if !dt.is_finite() || dt <= 0.0 { 0.0 } else { dt.min(0.1) }
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(entries: &[Value], dpr: f64, body: f64) -> Vec<(&'static str, String)> {
    vec![
        ("minis", count_label(mini_bot_count(entries))),
        ("dpr", format!("{:.0}", effective_dpr(dpr))),
        ("canvas", css_label(engine_size(body))),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizing() {
        assert_eq!(BODY_SCALE, 0.6);
        assert_eq!(MAX_DPR, 2.0);
        assert_eq!(engine_size(22.0), 22.0 / 0.6);
        assert_eq!(slot_size(22.0), 22.0);
        assert_eq!(effective_dpr(3.0), 2.0);
        assert_eq!(effective_dpr(0.0), 1.0);
        assert_eq!(effective_dpr(f64::NAN), 1.0);
        assert_eq!(pixel_size(10.0, 2.0), 20);
        assert!(!needs_resize(20, 10.0, 2.0));
        assert!(needs_resize(10, 10.0, 2.0));
        assert_eq!(css_label(22.0), "22px");
        let dims = canvas_dimensions(22.0, 2.0);
        assert_eq!(dims["css"], 22.0 / 0.6);
        assert_eq!(dims["slot"], 22.0);
    }

    #[test]
    fn live_entries() {
        let entries = [
            json!({"taskId":"a","state":"idle","color":"#000000"}),
            json!({"taskId":"b","state":"idle","color":"#111111"}),
        ];
        assert_eq!(mini_bot_count(&entries), 2);
        assert_eq!(pruned_ids(&entries, &["a".to_owned()]), ["b"]);
        assert!(pruned_ids(&entries, &["a".to_owned(), "b".to_owned()]).is_empty());
        let tasks = [
            json!({"id":"a","state":"working","color":"#FFFFFF","emote":"happy","miniEye":"love"}),
            json!({"id":"b","state":"idle","color":"","eye":"wide"}),
        ];
        assert!(task_by_id(&tasks, "a").is_some());
        let synced = sync_states(&entries, &tasks);
        assert_eq!(synced[0]["state"], "working");
        assert_eq!(synced[0]["color"], "#FFFFFF");
        assert_eq!(synced[1]["color"], DEFAULT_COLOR);
        let dancing = sync_dancing(&entries, &["a".to_owned()]);
        assert_eq!(dancing[0]["dancing"], true);
        assert_eq!(dancing[1]["dancing"], false);
    }

    #[test]
    fn task_fields() {
        let task = json!({"id":"a","state":"working","color":"#123456","emote":"proud","miniEye":"wink"});
        assert_eq!(state_for(&task), "working");
        assert_eq!(state_for(&json!({})), "idle");
        assert_eq!(color_for(&task), "#123456");
        assert_eq!(color_for(&json!({})), DEFAULT_COLOR);
        assert_eq!(emote_for(&task), Some("proud"));
        assert_eq!(eye_for(&task), Some("wink"));
        assert_eq!(eye_for(&json!({"eye":"love"})), Some("love"));
        assert!(is_mini(&task));
        assert!(!is_mini(&json!({"state":"idle"})));
        assert_eq!(tick_delta(-1.0), 0.0);
        assert_eq!(tick_delta(0.5), 0.1);
        assert_eq!(count_label(1500), "1.5K");
        assert_eq!(summary(&[], 2.0, 22.0).len(), 3);
    }
}
