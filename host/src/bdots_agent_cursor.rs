#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's `apps/desktop/src/main/core/services/agentCursor.ts`
//! (Apache 2.0): where the agent cursor can be drawn, how long it glides, what each action makes
//! it do and which mood it shows. Only `botInsights` calls this.

/// The overlay window's title.
pub const AGENT_CURSOR_TITLE: &str = "AppuBot agent cursor";

/// No computer action for this long while the turn runs: the bot is thinking.
pub const THINK_MS: u64 = 1_200;

/// The longest glide between the steps of a batch.
pub const QUICK_GLIDE_MS: u64 = 90;

/// Shortest glide.
pub const GLIDE_MIN: f64 = 140.0;

/// Longest glide.
pub const GLIDE_MAX: f64 = 380.0;

/// Glide growth with distance.
pub const GLIDE_FACTOR: f64 = 0.3;

/// First Windows build that keeps an overlay out of captures.
pub const WINDOWS_BUILD_MIN: u64 = 19_041;

/// Linux desktops that always composite on X11.
pub const COMPOSITING_DESKTOPS: [&str; 10] = [
    "gnome",
    "gnome-classic",
    "ubuntu",
    "kde",
    "cinnamon",
    "x-cinnamon",
    "unity",
    "budgie",
    "budgie-desktop",
    "pantheon",
];

/// Actions that need the pointer.
pub const POINTER_ACTIONS: [&str; 6] = ["click", "double_click", "right_click", "move", "drag", "scroll"];

/// The bot looking rather than acting.
pub const LOOK_ACTIONS: [&str; 4] = ["window", "screenshot", "open_app", "focus_window"];

/// Whether the overlay may be drawn, or why not (agentCursorSupport).
pub fn cursor_support(
    os: &str,
    release: Option<&str>,
    session_type: Option<&str>,
    wayland: bool,
    has_display: bool,
    desktop: Option<&str>,
) -> Result<(), &'static str> {
    match os {
        "darwin" => Ok(()),
        "win32" => {
            if windows_build_ok(release.unwrap_or("")) {
                Ok(())
            } else {
                Err("needs Windows 10 version 2004 or later to stay out of screenshots")
            }
        }
        "linux" => {
            if session_type == Some("wayland") || wayland {
                return Err("Wayland lets no app keep an overlay on top");
            }
            if !has_display {
                return Err("no X11 display");
            }
            if desktop_composites(desktop.unwrap_or("")) {
                Ok(())
            } else {
                Err("needs a compositing desktop (GNOME, KDE, Cinnamon…) for a transparent overlay")
            }
        }
        _ => Err("not on this system"),
    }
}

/// Whether a Windows release is new enough to keep the overlay out of captures.
pub fn windows_build_ok(release: &str) -> bool {
    let mut parts = release.split('.').map(|part| part.parse::<u64>().unwrap_or(0));
    let major = parts.next().unwrap_or(0);
    let _minor = parts.next().unwrap_or(0);
    let build = parts.next().unwrap_or(0);
    major > 10 || (major == 10 && build >= WINDOWS_BUILD_MIN)
}

/// Whether one of a `XDG_CURRENT_DESKTOP` list composites.
pub fn desktop_composites(desktop: &str) -> bool {
    desktop.to_lowercase().split(':').map(str::trim).any(|name| COMPOSITING_DESKTOPS.contains(&name))
}

/// Glide time grows with distance, bounded so the agent never waits long.
pub fn glide_ms(dx: f64, dy: f64) -> u64 {
    (GLIDE_MIN + dx.hypot(dy) * GLIDE_FACTOR).min(GLIDE_MAX).round() as u64
}

/// Glide time for one step: a short hop in a batch, the first move fixed, then the distance's.
pub fn glide_time(quick: bool, has_last: bool, dx: f64, dy: f64) -> u64 {
    let glide = if has_last { glide_ms(dx, dy) } else { 240 };
    if quick { QUICK_GLIDE_MS.min(glide) } else { glide }
}

/// Which way a scroll goes (`detail.direction`; down when absent or unreadable).
pub fn scroll_way(detail: Option<&str>) -> &'static str {
    let direction = detail
        .and_then(|detail| serde_json::from_str::<Value>(detail).ok())
        .and_then(|value| value["direction"].as_str().map(str::to_owned));
    match direction.as_deref() {
        Some("up") => "up",
        Some("left") => "left",
        Some("right") => "right",
        _ => "down",
    }
}

/// The one-shot reaction an action makes, if any.
pub fn reaction(action_type: &str, detail: Option<&str>) -> Option<String> {
    match action_type {
        "click" => Some("click".to_owned()),
        "double_click" => Some("double".to_owned()),
        "right_click" => Some("right".to_owned()),
        "drag" => Some("release".to_owned()),
        "scroll" => Some(format!("scroll-{}", scroll_way(detail))),
        "key" | "hotkey" => Some("key".to_owned()),
        _ => None,
    }
}

/// Whether an action glides the pointer.
pub fn is_pointer(action_type: &str) -> bool {
    POINTER_ACTIONS.contains(&action_type)
}

/// Whether an action brings the cursor out.
pub fn is_show(action_type: &str) -> bool {
    is_pointer(action_type) || matches!(action_type, "type" | "key" | "hotkey")
}

/// Whether an action is the bot looking rather than acting.
pub fn is_look(action_type: &str) -> bool {
    LOOK_ACTIONS.contains(&action_type)
}

/// Whether an action starts the typing loop.
pub fn starts_typing(action_type: &str) -> bool {
    action_type == "type"
}

/// Whether a finished action gets its reaction (a drag always lets go).
pub fn reacts(ok: bool, reaction: Option<&str>) -> bool {
    ok || reaction == Some("release")
}

/// The avatar's mood: asks for you, thinks, or rests.
pub fn mood(waiting: usize, thinking: bool) -> &'static str {
    if waiting > 0 {
        "needs-you"
    } else if thinking {
        "tool"
    } else {
        "rest"
    }
}

/// The look a drawn cursor was made for.
pub fn figure_key(bot_id: &str, figure: &str, color: &str) -> String {
    format!("{bot_id} {figure} {color}")
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(waiting: usize, thinking: bool, quick: bool) -> Vec<(&'static str, String)> {
    vec![
        ("mood", mood(waiting, thinking).to_owned()),
        ("waiting", count_label(waiting)),
        ("think", count_label((THINK_MS / 1_000) as usize)),
        ("glide", count_label((if quick { QUICK_GLIDE_MS } else { 240 }) as usize)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn systems() {
        assert_eq!(AGENT_CURSOR_TITLE, "AppuBot agent cursor");
        assert_eq!(THINK_MS, 1_200);
        assert_eq!(QUICK_GLIDE_MS, 90);
        assert_eq!(WINDOWS_BUILD_MIN, 19_041);
        assert_eq!(COMPOSITING_DESKTOPS.len(), 10);
        assert_eq!(cursor_support("darwin", None, None, false, false, None), Ok(()));
        assert_eq!(cursor_support("win32", Some("10.0.19041"), None, false, false, None), Ok(()));
        assert_eq!(
            cursor_support("win32", Some("10.0.19040"), None, false, false, None),
            Err("needs Windows 10 version 2004 or later to stay out of screenshots")
        );
        assert_eq!(cursor_support("win32", Some("11.0.0"), None, false, false, None), Ok(()));
        assert_eq!(cursor_support("freebsd", None, None, false, false, None), Err("not on this system"));
        assert_eq!(
            cursor_support("linux", None, Some("wayland"), false, true, Some("GNOME")),
            Err("Wayland lets no app keep an overlay on top")
        );
        assert_eq!(
            cursor_support("linux", None, None, true, true, Some("GNOME")),
            Err("Wayland lets no app keep an overlay on top")
        );
        assert_eq!(cursor_support("linux", None, None, false, false, Some("GNOME")), Err("no X11 display"));
        assert_eq!(cursor_support("linux", None, None, false, true, Some("GNOME:Unity")), Ok(()));
        assert_eq!(cursor_support("linux", None, None, false, true, Some("ubuntu:GNOME")), Ok(()));
        assert!(cursor_support("linux", None, None, false, true, Some("sway")).is_err());
        assert!(windows_build_ok("10.0.19041"));
        assert!(!windows_build_ok("10.0.19040"));
        assert!(windows_build_ok("11.0.0"));
        assert!(!windows_build_ok("6.1.7601"));
        assert!(desktop_composites("kde"));
        assert!(desktop_composites("GNOME-Classic"));
        assert!(!desktop_composites("sway"));
        assert!(!desktop_composites(""));
    }

    #[test]
    fn glides() {
        assert_eq!(GLIDE_MIN, 140.0);
        assert_eq!(GLIDE_MAX, 380.0);
        assert_eq!(glide_ms(0.0, 0.0), 140);
        assert_eq!(glide_ms(300.0, 400.0), 290);
        assert_eq!(glide_ms(10_000.0, 10_000.0), 380);
        assert_eq!(glide_time(false, false, 0.0, 0.0), 240);
        assert_eq!(glide_time(false, true, 300.0, 400.0), 290);
        assert_eq!(glide_time(true, false, 0.0, 0.0), 90);
        assert_eq!(glide_time(true, true, 10_000.0, 10_000.0), 90);
    }

    #[test]
    fn actions() {
        assert_eq!(scroll_way(Some("{\"direction\":\"up\"}")), "up");
        assert_eq!(scroll_way(Some("{\"direction\":\"left\"}")), "left");
        assert_eq!(scroll_way(Some("{\"direction\":\"right\"}")), "right");
        assert_eq!(scroll_way(Some("{\"direction\":\"down\"}")), "down");
        assert_eq!(scroll_way(Some("not json")), "down");
        assert_eq!(scroll_way(None), "down");
        assert_eq!(reaction("click", None).as_deref(), Some("click"));
        assert_eq!(reaction("double_click", None).as_deref(), Some("double"));
        assert_eq!(reaction("right_click", None).as_deref(), Some("right"));
        assert_eq!(reaction("drag", None).as_deref(), Some("release"));
        assert_eq!(reaction("scroll", Some("{\"direction\":\"up\"}")).as_deref(), Some("scroll-up"));
        assert_eq!(reaction("key", None).as_deref(), Some("key"));
        assert_eq!(reaction("hotkey", None).as_deref(), Some("key"));
        assert!(reaction("move", None).is_none());
        assert!(is_pointer("scroll"));
        assert!(!is_pointer("type"));
        assert!(is_show("click"));
        assert!(is_show("type"));
        assert!(!is_show("screenshot"));
        assert!(is_look("window"));
        assert!(is_look("focus_window"));
        assert!(!is_look("click"));
        assert!(starts_typing("type"));
        assert!(!starts_typing("key"));
        assert!(reacts(true, None));
        assert!(reacts(false, Some("release")));
        assert!(!reacts(false, Some("click")));
    }

    #[test]
    fn moods() {
        assert_eq!(mood(2, false), "needs-you");
        assert_eq!(mood(0, true), "tool");
        assert_eq!(mood(0, false), "rest");
        assert_eq!(figure_key("b1", "round", "red"), "b1 round red");
        assert_eq!(count_label(1_500), "1.5K");
        assert_eq!(summary(1, false, true).len(), 4);
    }
}
