#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's `apps/desktop/src/main/core/services/inputRecorder.ts`
//! (Apache 2.0): raw mouse and keyboard events turned into steps — a click with its count, a drag, typed
//! text that grows until a pause, wheel turns added into one scroll, and the key names in the helper's
//! words. Only `botInsights` uses this.

use serde_json::{Value, json};

/// A release this far from its press is a drag, in points.
pub const DRAG_MIN: f64 = 5.0;

/// Typed text is one step until the keys pause this long.
pub const TYPED_PAUSE_MS: u64 = 600;

/// Wheel turns are one scroll until they pause this long.
pub const SCROLL_PAUSE_MS: u64 = 300;

/// Presses of one button this close in time are a double (triple…) click.
pub const MULTI_CLICK_MS: u64 = 500;

/// And this close in space.
pub const MULTI_CLICK_DIST: f64 = 5.0;

/// A mouse event's window is looked up this long after it.
pub const SETTLE_MS: u64 = 120;

/// Key names the recorder uses for the keys that type nothing.
pub const KEY_NAMES: [(&str, u32); 14] = [
    ("escape", 0x0001),
    ("backspace", 0x000e),
    ("tab", 0x000f),
    ("enter", 0x001c),
    ("space", 0x0039),
    ("delete", 0x0e53),
    ("home", 0x0e47),
    ("end", 0x0e4f),
    ("pageup", 0x0e49),
    ("pagedown", 0x0e51),
    ("up", 0xe048),
    ("left", 0xe04b),
    ("right", 0xe04d),
    ("down", 0xe050),
];

/// The modifier and lock keys: never steps of their own.
pub const MODIFIERS: [u32; 10] = [0x002a, 0x0036, 0x001d, 0x0e1d, 0x0038, 0x0e38, 0x0e5b, 0x0e5c, 0x003a, 0x0045];

/// The Windows/Super/Meta keys.
pub const META_KEYS: [u32; 2] = [0x0e5b, 0x0e5c];

/// Caps Lock's code.
pub const CAPS_LOCK: u32 = 0x003a;

/// Backspace's code.
pub const BACKSPACE: u32 = 0x000e;

/// Space's code.
pub const SPACE: u32 = 0x0039;

/// Rounds to two decimals, as the helper did.
pub fn round2(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

/// The distance between two points.
pub fn distance(from: (f64, f64), to: (f64, f64)) -> f64 {
    ((to.0 - from.0).powi(2) + (to.1 - from.1).powi(2)).sqrt()
}

/// Whether a press and release far enough apart are a drag.
pub fn is_drag(from: (f64, f64), to: (f64, f64)) -> bool {
    distance(from, to) > DRAG_MIN
}

/// The count a press adds to: another of the same button, soon enough and close enough, counts up.
pub fn next_click_count(previous: Option<&Value>, button: u64, x: f64, y: f64, ts: u64) -> u64 {
    let Some(previous) = previous else {
        return 1;
    };
    let same = previous["button"].as_u64() == Some(button)
        && ts.saturating_sub(previous["ts"].as_u64().unwrap_or(0)) <= MULTI_CLICK_MS
        && distance((previous["x"].as_f64().unwrap_or(0.0), previous["y"].as_f64().unwrap_or(0.0)), (x, y))
            <= MULTI_CLICK_DIST;
    if same { previous["count"].as_u64().unwrap_or(1) + 1 } else { 1 }
}

/// Whether a key writes a character on a US layout (letters follow Caps Lock, the rest Shift).
pub fn char_for(keycode: u32, shift: bool, caps: bool) -> Option<String> {
    let unshifted = unshifted_for(keycode)?;
    let is_letter = unshifted.len() == 1 && unshifted.as_bytes()[0].is_ascii_lowercase();
    let upper = if is_letter { shift != caps } else { shift };
    if upper { shifted_for(keycode).or(Some(unshifted)) } else { Some(unshifted) }
}

/// The character a key types without Shift.
fn unshifted_for(keycode: u32) -> Option<String> {
    let letter = match keycode {
        0x001e => 'a',
        0x0030 => 'b',
        0x002e => 'c',
        0x0020 => 'd',
        0x0012 => 'e',
        0x0021 => 'f',
        0x0022 => 'g',
        0x0023 => 'h',
        0x0017 => 'i',
        0x0024 => 'j',
        0x0025 => 'k',
        0x0026 => 'l',
        0x0032 => 'm',
        0x0031 => 'n',
        0x0018 => 'o',
        0x0019 => 'p',
        0x0010 => 'q',
        0x0013 => 'r',
        0x001f => 's',
        0x0014 => 't',
        0x0016 => 'u',
        0x002f => 'v',
        0x0011 => 'w',
        0x002d => 'x',
        0x0015 => 'y',
        0x002c => 'z',
        _ => '\0',
    };
    if letter != '\0' {
        return Some(letter.to_string());
    }
    let text = match keycode {
        0x0002 => "1",
        0x0003 => "2",
        0x0004 => "3",
        0x0005 => "4",
        0x0006 => "5",
        0x0007 => "6",
        0x0008 => "7",
        0x0009 => "8",
        0x000a => "9",
        0x000b => "0",
        0x000c => "-",
        0x000d => "=",
        0x001a => "[",
        0x001b => "]",
        0x002b => "\\",
        0x0027 => ";",
        0x0028 => "'",
        0x0033 => ",",
        0x0034 => ".",
        0x0035 => "/",
        0x0029 => "`",
        SPACE => " ",
        _ => return None,
    };
    Some(text.to_owned())
}

/// The character a key types with Shift.
fn shifted_for(keycode: u32) -> Option<String> {
    let text = match keycode {
        0x0002 => "!",
        0x0003 => "@",
        0x0004 => "#",
        0x0005 => "$",
        0x0006 => "%",
        0x0007 => "^",
        0x0008 => "&",
        0x0009 => "*",
        0x000a => "(",
        0x000b => ")",
        0x000c => "_",
        0x000d => "+",
        0x001a => "{",
        0x001b => "}",
        0x002b => "|",
        0x0027 => ":",
        0x0028 => "\"",
        0x0033 => "<",
        0x0034 => ">",
        0x0035 => "?",
        0x0029 => "~",
        _ => return None,
    };
    Some(text.to_owned())
}

/// A key's name: its character for character keys, else `enter`, `f5`, `space`, …
pub fn key_name(keycode: u32) -> String {
    if let Some(name) = KEY_NAMES.iter().find(|(_, code)| *code == keycode).map(|(name, _)| *name) {
        return name.to_owned();
    }
    if (0x003b..=0x0044).contains(&keycode) {
        return format!("f{}", keycode - 0x003b + 1);
    }
    if [0x0057, 0x0058, 0x005b, 0x005c, 0x005d].contains(&keycode) {
        let index = [0x0057, 0x0058, 0x005b, 0x005c, 0x005d].iter().position(|code| *code == keycode).unwrap_or(0);
        return format!("f{}", index + 11);
    }
    match unshifted_for(keycode) {
        Some(text) if text != " " => text,
        _ => format!("keycode_{keycode}"),
    }
}

/// Whether a key is a modifier or a lock.
pub fn is_modifier(keycode: u32) -> bool {
    MODIFIERS.contains(&keycode)
}

/// Whether a key is the Windows/Super key.
pub fn is_meta(keycode: u32) -> bool {
    META_KEYS.contains(&keycode)
}

/// The Windows key is `win`, Linux's Super key `super`, the Mac's `cmd`.
pub fn meta_name(platform: &str) -> &'static str {
    match platform {
        "win32" => "win",
        "darwin" => "cmd",
        _ => "super",
    }
}

/// Modifier names in the order Windows writes shortcuts: Win+Ctrl+Alt+Shift.
pub fn modifier_names(ctrl: bool, alt: bool, shift: bool, meta: bool, platform: &str) -> Vec<&'static str> {
    let mut out = Vec::new();
    if meta {
        out.push(meta_name(platform));
    }
    if ctrl {
        out.push("ctrl");
    }
    if alt {
        out.push("alt");
    }
    if shift {
        out.push("shift");
    }
    out
}

/// Whether Ctrl, Alt or Windows makes a chord a shortcut rather than typing.
pub fn is_shortcut(ctrl: bool, alt: bool, meta: bool) -> bool {
    ctrl || alt || meta
}

/// Whether typing joins the text being built (a pause longer than this starts a new one).
pub fn typing_joins(last_at: u64, now: u64) -> bool {
    now.saturating_sub(last_at) <= TYPED_PAUSE_MS
}

/// Whether a wheel turn joins the scroll being added up.
pub fn scroll_joins(last_at: u64, now: u64) -> bool {
    now.saturating_sub(last_at) <= SCROLL_PAUSE_MS
}

/// Which way a scroll goes (`dy` > 0 is down).
pub fn scroll_way(dx: f64, dy: f64) -> &'static str {
    if dy > 0.0 {
        "down"
    } else if dy < 0.0 {
        "up"
    } else if dx > 0.0 {
        "right"
    } else {
        "left"
    }
}

/// Whether a Backspace edits the pending text rather than being a step.
pub fn backspace_edits(typed: &str, shortcut: bool, keycode: u32) -> bool {
    keycode == BACKSPACE && !shortcut && !typed.is_empty()
}

/// The pending text after a Backspace (its last character goes).
pub fn edited_text(typed: &str) -> String {
    let mut chars: Vec<char> = typed.chars().collect();
    chars.pop();
    chars.into_iter().collect()
}

/// Why recording can't run in a Linux session (none when it can): the hooks read X11's XRecord.
pub fn linux_session_problem(
    session_type: Option<&str>,
    wayland_display: bool,
    display: Option<&str>,
) -> Option<&'static str> {
    let kind = session_type.unwrap_or("").to_lowercase();
    if kind == "wayland" || (kind != "x11" && wayland_display) {
        return Some("Recording can't see native Wayland windows");
    }
    if display.filter(|value| !value.is_empty()).is_none() {
        return Some("No X11 display to record");
    }
    None
}

/// A step's base: its kind, its point and the modifiers as they are written.
pub fn event_base(kind: &str, x: f64, y: f64, modifiers: &str, ts: u64) -> Value {
    json!({
        "kind": kind,
        "x": round2(x),
        "y": round2(y),
        "modifiers": modifiers,
        "ts": ts,
    })
}

/// A time row for the card.
pub fn step_row(index: usize, kind: &str, at: u64) -> Value {
    json!({
        "index": index + 1,
        "kind": kind,
        "at": at,
    })
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(clicks: usize, typed: usize, scrolls: usize) -> Vec<(&'static str, String)> {
    vec![
        ("clicks", count_label(clicks)),
        ("typed", count_label(typed)),
        ("scrolls", count_label(scrolls)),
        ("max", count_label(MULTI_CLICK_MS as usize)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants() {
        assert_eq!(DRAG_MIN, 5.0);
        assert_eq!(TYPED_PAUSE_MS, 600);
        assert_eq!(SCROLL_PAUSE_MS, 300);
        assert_eq!(MULTI_CLICK_MS, 500);
        assert_eq!(MULTI_CLICK_DIST, 5.0);
        assert_eq!(SETTLE_MS, 120);
        assert_eq!(KEY_NAMES.len(), 14);
        assert_eq!(MODIFIERS.len(), 10);
        assert_eq!(META_KEYS.len(), 2);
        assert!(is_modifier(0x002a));
        assert!(is_modifier(CAPS_LOCK));
        assert!(!is_modifier(0x001e));
        assert!(is_meta(0x0e5b));
        assert!(!is_meta(0x001e));
        assert_eq!(meta_name("win32"), "win");
        assert_eq!(meta_name("darwin"), "cmd");
        assert_eq!(meta_name("linux"), "super");
    }

    #[test]
    fn geometry() {
        assert_eq!(round2(1.2345), 1.23);
        assert_eq!(round2(-1.005), -1.0);
        assert!((distance((0.0, 0.0), (3.0, 4.0)) - 5.0).abs() < 1e-9);
        assert!(is_drag((0.0, 0.0), (10.0, 0.0)));
        assert!(!is_drag((0.0, 0.0), (2.0, 2.0)));
        let first = next_click_count(None, 1, 10.0, 20.0, 1_000);
        assert_eq!(first, 1);
        let previous = json!({"button": 1, "x": 10.0, "y": 20.0, "ts": 1_000, "count": 1});
        assert_eq!(next_click_count(Some(&previous), 1, 10.0, 20.0, 1_400), 2);
        assert_eq!(next_click_count(Some(&previous), 1, 10.0, 20.0, 1_600), 1);
        assert_eq!(next_click_count(Some(&previous), 2, 10.0, 20.0, 1_100), 1);
        assert_eq!(next_click_count(Some(&previous), 1, 30.0, 20.0, 1_100), 1);
    }

    #[test]
    fn keys() {
        assert_eq!(char_for(0x001e, false, false).as_deref(), Some("a"));
        assert_eq!(char_for(0x001e, true, false).as_deref(), Some("A"));
        assert_eq!(char_for(0x001e, false, true).as_deref(), Some("A"));
        assert_eq!(char_for(0x001e, true, true).as_deref(), Some("a"));
        assert_eq!(char_for(0x0002, false, false).as_deref(), Some("1"));
        assert_eq!(char_for(0x0002, true, false).as_deref(), Some("!"));
        assert_eq!(char_for(SPACE, true, false).as_deref(), Some(" "));
        assert_eq!(char_for(0x003b, false, false), None);
        assert_eq!(key_name(0x001e), "a");
        assert_eq!(key_name(SPACE), "space");
        assert_eq!(key_name(0x001c), "enter");
        assert_eq!(key_name(0x0e53), "delete");
        assert_eq!(key_name(0x003b), "f1");
        assert_eq!(key_name(0x0044), "f10");
        assert_eq!(key_name(0x0057), "f11");
        assert_eq!(key_name(0x005d), "f12");
        assert_eq!(key_name(0x0e5b), "keycode_3675");
        assert_eq!(key_name(0x0002), "1");
    }

    #[test]
    fn typing_and_scrolls() {
        assert_eq!(modifier_names(true, false, false, false, "linux"), ["ctrl"]);
        assert_eq!(modifier_names(true, true, true, true, "win32"), ["win", "ctrl", "alt", "shift"]);
        assert!(modifier_names(false, false, false, false, "linux").is_empty());
        assert!(is_shortcut(true, false, false));
        assert!(is_shortcut(false, true, false));
        assert!(is_shortcut(false, false, true));
        assert!(!is_shortcut(false, false, false));
        assert!(typing_joins(1_000, 1_600));
        assert!(!typing_joins(1_000, 1_601));
        assert!(typing_joins(2_000, 1_000));
        assert!(scroll_joins(1_000, 1_300));
        assert!(!scroll_joins(1_000, 1_301));
        assert_eq!(scroll_way(0.0, 3.0), "down");
        assert_eq!(scroll_way(0.0, -3.0), "up");
        assert_eq!(scroll_way(2.0, 0.0), "right");
        assert_eq!(scroll_way(-2.0, 0.0), "left");
        assert!(backspace_edits("abc", false, BACKSPACE));
        assert!(!backspace_edits("", false, BACKSPACE));
        assert!(!backspace_edits("abc", true, BACKSPACE));
        assert_eq!(edited_text("abc"), "ab");
        assert_eq!(edited_text("ñ"), "");
    }

    #[test]
    fn sessions_and_rows() {
        assert!(linux_session_problem(Some("wayland"), false, Some(":0")).is_some());
        assert!(linux_session_problem(None, true, Some(":0")).is_some());
        assert!(linux_session_problem(None, false, None).is_some());
        assert!(linux_session_problem(Some("x11"), false, Some(":0")).is_none());
        let base = event_base("click", 10.456, 20.0, "ctrl", 1_000);
        assert_eq!(base["x"], 10.46);
        assert_eq!(base["modifiers"], "ctrl");
        let row = step_row(0, "click", 1_000);
        assert_eq!(row["index"], 1);
        assert_eq!(count_label(1_500), "1.5K");
        assert_eq!(summary(2, 1, 3).len(), 4);
    }
}
