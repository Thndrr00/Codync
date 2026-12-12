#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's
//! `apps/desktop/src/main/core/services/computerHelpers.ts` (Apache 2.0): computer use's rules
//! that need no backend — which actions need a window, how a modifier and an app are named on
//! each OS, which role is web content or a text field, how long the app gets to draw, and what an
//! action reads as in the feed.
//!
//! `bdots_input_recorder` builds recorded events and `bdots_desk` covers the desktop app's own
//! bits; neither has these rules. Only `botInsights` uses this.

use serde_json::{Value, json};

/// Pointer actions a bot may only aim at an app window (background delivery keeps the user's mouse free).
pub const NEEDS_WINDOW: [&str; 6] = ["click", "double_click", "right_click", "drag", "scroll", "move"];

/// Keyboard input: it goes to the window given, else to the app in front.
pub const KEYBOARD: [&str; 3] = ["type", "key", "hotkey"];

/// The longest edge of the screenshots the bot works from.
pub const AGENT_DIM: u32 = 2_048;

/// How long a wait for something to show lasts unless the bot says.
pub const WAIT_FOR_MS: u64 = 5_000;

/// The most a wait may last.
pub const WAIT_FOR_MAX_MS: u64 = 15_000;

/// How long the app gets to draw before the picture the bot gets back (ms).
pub const SETTLE: [(&str, u64); 9] = [
    ("click", 250),
    ("double_click", 250),
    ("right_click", 250),
    ("drag", 250),
    ("scroll", 180),
    ("type", 150),
    ("key", 180),
    ("hotkey", 200),
    ("focus_window", 250),
];

/// Between the steps of a batch (ms), with no picture to wait for.
pub const STEP_GAP: [(&str, u64); 10] = [
    ("click", 60),
    ("double_click", 60),
    ("right_click", 120),
    ("drag", 120),
    ("scroll", 60),
    ("type", 40),
    ("key", 40),
    ("hotkey", 80),
    ("focus_window", 150),
    ("open_app", 150),
];

/// Browsers named by the app itself (macOS).
pub const BROWSERS: [&str; 20] = [
    "safari",
    "safari technology preview",
    "google chrome",
    "google chrome canary",
    "chromium",
    "arc",
    "brave browser",
    "microsoft edge",
    "firefox",
    "firefox developer edition",
    "opera",
    "vivaldi",
    "orion",
    "helium",
    "zen",
    "zen browser",
    "dia",
    "comet",
    "sigmaos",
    "duckduckgo",
];

/// Browsers named by their process or window class (Windows and Linux).
pub const OTHER_BROWSERS: [&str; 24] = [
    "msedge",
    "microsoft-edge",
    "microsoft-edge-stable",
    "microsoft-edge-beta",
    "microsoft-edge-dev",
    "chrome",
    "google-chrome",
    "google-chrome-stable",
    "google-chrome-beta",
    "google-chrome-unstable",
    "chromium-browser",
    "firefox-esr",
    "mozilla firefox",
    "firefox-developer-edition",
    "librewolf",
    "waterfox",
    "floorp",
    "brave-browser",
    "brave-browser-stable",
    "vivaldi-stable",
    "zen-browser",
    "yandex",
    "epiphany",
    "brave",
];

/// The hint a bot gets when it aimed a pointer action outside a window.
pub fn needs_window_hint() -> &'static str {
    "Pointer actions run in the background on an app window, so the user's own mouse keeps working. Get the window's pid and window_id (computer_open_app or computer_list_windows), call computer_window, then target an element_token or x/y pixels of that window image."
}

/// Whether an action may only aim at a window.
pub fn needs_window(kind: &str) -> bool {
    NEEDS_WINDOW.contains(&kind)
}

/// Whether an action is keyboard input.
pub fn is_keyboard(kind: &str) -> bool {
    KEYBOARD.contains(&kind)
}

/// The settle time for an action, when it has one.
pub fn settle_ms(kind: &str) -> Option<u64> {
    SETTLE.iter().find(|(key, _)| *key == kind).map(|(_, ms)| *ms)
}

/// The gap before the next step of a batch.
pub fn step_gap_ms(kind: &str) -> Option<u64> {
    STEP_GAP.iter().find(|(key, _)| *key == kind).map(|(_, ms)| *ms)
}

/// A wait's length, kept within the bot's own limit and the hard one.
pub fn wait_ms(asked: Option<u64>) -> u64 {
    asked.filter(|ms| *ms > 0).map_or(WAIT_FOR_MS, |ms| ms.min(WAIT_FOR_MAX_MS))
}

/// A modifier in the vocabulary shared by every OS: cmd, option, ctrl, shift.
pub fn norm_modifier(key: &str) -> String {
    let lower = key.to_lowercase();
    match lower.as_str() {
        "command" | "meta" | "super" | "cmd" => "cmd".to_owned(),
        "option" | "opt" | "alt" => "option".to_owned(),
        "control" | "ctrl" => "ctrl".to_owned(),
        _ => lower,
    }
}

/// A modifier as the backend takes it on this OS. On Windows and Linux a Mac's Cmd shortcut is the Ctrl one.
pub fn cua_modifier(key: &str, os: &str) -> String {
    if os == "darwin" {
        return norm_modifier(key);
    }
    let lower = key.to_lowercase();
    match lower.as_str() {
        "command" | "cmd" | "control" | "ctrl" => "ctrl".to_owned(),
        "option" | "opt" | "alt" => "alt".to_owned(),
        "meta" | "super" | "win" | "windows" => {
            if os == "win32" {
                "win".to_owned()
            } else {
                "super".to_owned()
            }
        }
        _ => lower,
    }
}

/// The action's `detail`, as an object (JSON that isn't one is kept under `value`).
pub fn parse_detail(detail: Option<&str>) -> Value {
    let Some(detail) = detail.filter(|text| !text.is_empty()) else {
        return json!({});
    };
    match serde_json::from_str::<Value>(detail) {
        Ok(value) if value.is_object() => value,
        Ok(value) => json!({ "value": value }),
        Err(_) => json!({ "value": detail }),
    }
}

/// A picture's size scaled down to fit `max` on its long edge, without stretching it.
pub fn fit_dimension(width: u32, height: u32, max: u32) -> (u32, u32) {
    let long = width.max(height);
    if long <= max || long == 0 {
        return (width, height);
    }
    let scale = f64::from(max) / f64::from(long);
    (((f64::from(width) * scale).round() as u32).max(1), ((f64::from(height) * scale).round() as u32).max(1))
}

/// Whether an app (as the OS names it) is a web browser.
pub fn is_browser_app(name: &str, os: &str) -> bool {
    let lower = name.to_lowercase();
    let bare = lower.strip_suffix(".exe").unwrap_or(&lower).trim();
    if os == "darwin" {
        return BROWSERS.contains(&lower.as_str());
    }
    OTHER_BROWSERS.contains(&bare) || BROWSERS.contains(&bare)
}

/// Whether a role is the root of web content (a browser page, an Electron app's view).
pub fn is_web_area(os: &str, role: &str, in_web_content: bool) -> bool {
    match os {
        "darwin" => role == "AXWebArea",
        "linux" => role == "document web",
        _ => role == "Document" && in_web_content,
    }
}

/// Whether the role is a field that takes typed text.
pub fn is_text_field(os: &str, role: &str) -> bool {
    os == "linux" && matches!(role, "text" | "entry" | "password text" | "editbar")
}

/// Whether the role is something a label most likely means when several elements carry it.
pub fn is_pressable(os: &str, role: &str) -> bool {
    let lower = role.to_lowercase();
    if os == "darwin" {
        return [
            "button",
            "menuitem",
            "checkbox",
            "radio",
            "tab",
            "link",
            "popup",
            "cell",
            "textfield",
            "searchfield",
            "combobox",
            "textarea",
        ]
        .iter()
        .any(|part| lower.contains(part));
    }
    let squeezed: String = lower.chars().filter(|ch| !matches!(ch, ' ' | '_' | '-')).collect();
    [
        "button", "menuitem", "checkbox", "radio", "tab", "link", "cell", "combobox", "edit", "entry", "listitem",
        "treeitem", "dataitem", "spin",
    ]
    .iter()
    .any(|part| squeezed.contains(part))
}

/// What a launch call gets to open an app, with a URL to open in it.
pub fn launch_args(os: &str, app: Option<&str>, bundle_id: Option<&str>, url: Option<&str>) -> Value {
    let mut out = serde_json::Map::new();
    if os == "darwin" {
        if let Some(app) = app.filter(|_| bundle_id.is_none()) {
            out.insert("name".into(), Value::String(app.to_owned()));
        }
        if let Some(bundle) = bundle_id {
            out.insert("bundle_id".into(), Value::String(bundle.to_owned()));
        }
        if let Some(url) = url {
            out.insert("urls".into(), json!([url]));
        }
        return Value::Object(out);
    }
    if let Some(bundle) = bundle_id {
        let key = if os == "win32" { "bundle_id" } else { "name" };
        out.insert(key.into(), Value::String(bundle.to_owned()));
    } else if let Some(app) = app {
        let is_path = app.contains('\\') || app.contains('/') || app.to_lowercase().ends_with(".exe");
        let key = if os == "win32" && is_path { "path" } else { "name" };
        out.insert(key.into(), Value::String(app.to_owned()));
    }
    if let Some(url) = url {
        if out.contains_key("name") || out.contains_key("path") || out.contains_key("bundle_id") {
            out.insert("additional_arguments".into(), json!([url]));
        } else {
            out.insert("urls".into(), json!([url]));
        }
    }
    Value::Object(out)
}

/// The running app a name means: its name or bundle id, else one whose name contains it.
pub fn find_running_app(apps: &[Value], name: &str, os: &str) -> Option<Value> {
    let bare = |text: &str| {
        let lower = text.to_lowercase();
        if os == "win32" { lower.strip_suffix(".exe").unwrap_or(&lower).to_owned() } else { lower }
    };
    let wanted = bare(name);
    if wanted.is_empty() {
        return None;
    }
    let running = |app: &Value| app["running"].as_bool().unwrap_or(false);
    let exact = apps.iter().find(|app| {
        running(app)
            && (bare(app["name"].as_str().unwrap_or("")) == wanted
                || bare(app["bundle_id"].as_str().unwrap_or("")) == wanted)
    });
    exact
        .or_else(|| {
            apps.iter().find(|app| running(app) && app["name"].as_str().unwrap_or("").to_lowercase().contains(&wanted))
        })
        .cloned()
}

/// An action whose text is a secret reads with its text hidden.
pub fn masked(action: &Value) -> Value {
    if action["secret"].as_bool().unwrap_or(false) {
        let mut out = action.clone();
        out["text"] = Value::String("••••••".to_owned());
        return out;
    }
    action.clone()
}

/// An action in words for the feed a person reads.
pub fn summarize_action(action: &Value) -> String {
    let kind = action["type"].as_str().unwrap_or("");
    let at = |words: String| match (action["x"].as_f64(), action["y"].as_f64()) {
        (Some(x), Some(y)) => format!("{words} at {},{}", x.round() as i64, y.round() as i64),
        _ => words,
    };
    let app = |with: &str, without: &str| match action["app"].as_str().filter(|text| !text.is_empty()) {
        Some(name) => format!("{with} {name}"),
        None => without.to_owned(),
    };
    match kind {
        "screenshot" => "Took a screenshot".to_owned(),
        "click" => at("Clicked".to_owned()),
        "double_click" => at("Double-clicked".to_owned()),
        "right_click" => at("Right-clicked".to_owned()),
        "move" => at("Moved the pointer".to_owned()),
        "drag" => {
            let to = format!(
                "{},{}",
                action["toX"].as_f64().unwrap_or(0.0).round() as i64,
                action["toY"].as_f64().unwrap_or(0.0).round() as i64
            );
            match (action["x"].as_f64(), action["y"].as_f64()) {
                (Some(x), Some(y)) => format!("Dragged from {},{} to {to}", x.round() as i64, y.round() as i64),
                _ => format!("Dragged to {to}"),
            }
        }
        "type" => {
            if action["secret"].as_bool().unwrap_or(false) {
                "Typed a secret".to_owned()
            } else {
                let text = action["text"].as_str().unwrap_or("");
                let kept = crate::bdots_agent_input::clip(text, 40);
                format!("Typed \"{kept}\"")
            }
        }
        "key" | "hotkey" => format!("Pressed {}", action["key"].as_str().unwrap_or("")),
        "scroll" => {
            let detail = parse_detail(action["detail"].as_str());
            let word = match detail["direction"].as_str().unwrap_or("down") {
                "up" => "up",
                "left" => "left",
                "right" => "right",
                _ => "down",
            };
            at(format!("Scrolled {word}"))
        }
        "open_app" => app("Opened", "Opened the app"),
        "focus_window" => app("Focused", "Focused the window"),
        "wait" => "Waited".to_owned(),
        "accessibility" => "Read the accessibility tree".to_owned(),
        "window" => app("Looked at", "Looked at the window"),
        "clipboard" => {
            let detail = parse_detail(action["detail"].as_str());
            if detail["op"].as_str() == Some("write") {
                "Copied to the clipboard".to_owned()
            } else {
                "Read the clipboard".to_owned()
            }
        }
        _ => {
            let detail = parse_detail(action["detail"].as_str());
            format!("Ran {}", detail["cmd"].as_str().unwrap_or(kind))
        }
    }
}

/// Summary rows for the card.
pub fn summary(actions: usize, browsers: usize, wait: u64) -> Vec<(&'static str, String)> {
    vec![
        ("actions", crate::bdots_desk::compact_count(actions as u64)),
        ("browsers", crate::bdots_desk::compact_count(browsers as u64)),
        ("wait", crate::bdots_desk::compact_count(wait)),
        ("dim", crate::bdots_desk::compact_count(u64::from(AGENT_DIM))),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants() {
        assert_eq!(NEEDS_WINDOW.len(), 6);
        assert_eq!(KEYBOARD.len(), 3);
        assert_eq!(AGENT_DIM, 2_048);
        assert_eq!(WAIT_FOR_MS, 5_000);
        assert_eq!(WAIT_FOR_MAX_MS, 15_000);
        assert_eq!(SETTLE.len(), 9);
        assert_eq!(STEP_GAP.len(), 10);
        assert_eq!(BROWSERS.len(), 20);
        assert_eq!(OTHER_BROWSERS.len(), 24);
        assert!(needs_window_hint().contains("computer_window"));
    }

    #[test]
    fn action_kinds() {
        assert!(needs_window("click"));
        assert!(needs_window("scroll"));
        assert!(!needs_window("type"));
        assert!(is_keyboard("hotkey"));
        assert!(!is_keyboard("click"));
        assert_eq!(settle_ms("click"), Some(250));
        assert_eq!(settle_ms("scroll"), Some(180));
        assert_eq!(settle_ms("screenshot"), None);
        assert_eq!(step_gap_ms("type"), Some(40));
        assert_eq!(step_gap_ms("open_app"), Some(150));
        assert_eq!(step_gap_ms("wait"), None);
        assert_eq!(wait_ms(None), WAIT_FOR_MS);
        assert_eq!(wait_ms(Some(0)), WAIT_FOR_MS);
        assert_eq!(wait_ms(Some(1_000)), 1_000);
        assert_eq!(wait_ms(Some(99_000)), WAIT_FOR_MAX_MS);
    }

    #[test]
    fn modifiers() {
        assert_eq!(norm_modifier("Command"), "cmd");
        assert_eq!(norm_modifier("meta"), "cmd");
        assert_eq!(norm_modifier("Alt"), "option");
        assert_eq!(norm_modifier("Control"), "ctrl");
        assert_eq!(norm_modifier("Shift"), "shift");
        assert_eq!(cua_modifier("cmd", "darwin"), "cmd");
        assert_eq!(cua_modifier("command", "win32"), "ctrl");
        assert_eq!(cua_modifier("option", "linux"), "alt");
        assert_eq!(cua_modifier("meta", "win32"), "win");
        assert_eq!(cua_modifier("super", "linux"), "super");
        assert_eq!(cua_modifier("shift", "linux"), "shift");
    }

    #[test]
    fn details() {
        let parsed = parse_detail(Some("{\"direction\":\"up\"}"));
        assert_eq!(parsed["direction"], "up");
        assert_eq!(parse_detail(Some("[1]")), json!({ "value": [1] }));
        assert_eq!(parse_detail(Some("words")), json!({ "value": "words" }));
        assert_eq!(parse_detail(None), json!({}));
        assert_eq!(parse_detail(Some("")), json!({}));
    }

    #[test]
    fn pictures() {
        assert_eq!(fit_dimension(4_000, 2_000, 2_048), (2_048, 1_024));
        assert_eq!(fit_dimension(1_000, 800, 2_048), (1_000, 800));
        assert_eq!(fit_dimension(2_000, 4_000, 2_048), (1_024, 2_048));
        assert_eq!(fit_dimension(0, 0, 2_048), (0, 0));
    }

    #[test]
    fn apps_and_roles() {
        assert!(is_browser_app("Safari", "darwin"));
        assert!(is_browser_app("Google Chrome", "darwin"));
        assert!(!is_browser_app("Notes", "darwin"));
        assert!(is_browser_app("msedge.exe", "win32"));
        assert!(is_browser_app("google-chrome-stable", "linux"));
        assert!(is_browser_app("Firefox", "win32"));
        assert!(!is_browser_app("", "linux"));
        assert!(is_web_area("darwin", "AXWebArea", false));
        assert!(!is_web_area("darwin", "AXGroup", true));
        assert!(is_web_area("linux", "document web", false));
        assert!(is_web_area("win32", "Document", true));
        assert!(!is_web_area("win32", "Document", false));
        assert!(is_text_field("linux", "entry"));
        assert!(is_text_field("linux", "password text"));
        assert!(!is_text_field("darwin", "entry"));
        assert!(is_pressable("darwin", "AXButton"));
        assert!(is_pressable("darwin", "AXMenuItem"));
        assert!(!is_pressable("darwin", "AXStaticText"));
        assert!(is_pressable("linux", "push button"));
        assert!(is_pressable("win32", "DataItem"));
        assert!(!is_pressable("linux", "label"));
    }

    #[test]
    fn launching() {
        let mac = launch_args("darwin", Some("Safari"), None, Some("https://x"));
        assert_eq!(mac["name"], "Safari");
        assert_eq!(mac["urls"][0], "https://x");
        let mac_bundle = launch_args("darwin", Some("Safari"), Some("com.apple.Safari"), None);
        assert_eq!(mac_bundle["bundle_id"], "com.apple.Safari");
        assert!(mac_bundle.get("name").is_none());
        let win_path = launch_args("win32", Some("C:\\Apps\\thing.exe"), None, None);
        assert_eq!(win_path["path"], "C:\\Apps\\thing.exe");
        let win_name = launch_args("win32", Some("Notepad"), None, None);
        assert_eq!(win_name["name"], "Notepad");
        let win_url = launch_args("win32", Some("msedge"), None, Some("https://x"));
        assert_eq!(win_url["additional_arguments"][0], "https://x");
        let win_only_url = launch_args("win32", None, None, Some("https://x"));
        assert_eq!(win_only_url["urls"][0], "https://x");
        let linux_bundle = launch_args("linux", None, Some("firefox.desktop"), None);
        assert_eq!(linux_bundle["name"], "firefox.desktop");
        assert_eq!(launch_args("linux", None, None, None), json!({}));
    }

    #[test]
    fn running_apps() {
        let apps = vec![
            json!({ "name": "notepad.exe", "running": true, "pid": 1 }),
            json!({ "name": "Safari", "bundle_id": "com.apple.Safari", "running": true }),
            json!({ "name": "Chrome Helper", "running": false }),
        ];
        assert_eq!(find_running_app(&apps, "Notepad", "win32").unwrap()["pid"], 1);
        assert_eq!(find_running_app(&apps, "com.apple.safari", "darwin").unwrap()["name"], "Safari");
        assert!(find_running_app(&apps, "chrome", "darwin").is_none());
        assert_eq!(find_running_app(&apps, "saf", "darwin").unwrap()["name"], "Safari");
        assert!(find_running_app(&apps, "", "darwin").is_none());
        assert!(find_running_app(&[], "Safari", "darwin").is_none());
    }

    #[test]
    fn actions_in_words() {
        assert_eq!(summarize_action(&json!({"type":"screenshot"})), "Took a screenshot");
        assert_eq!(summarize_action(&json!({"type":"click","x":10.4,"y":20.6})), "Clicked at 10,21");
        assert_eq!(summarize_action(&json!({"type":"click"})), "Clicked");
        assert_eq!(summarize_action(&json!({"type":"type","text":"hola"})), "Typed \"hola\"");
        assert_eq!(summarize_action(&json!({"type":"type","secret":true,"text":"pw"})), "Typed a secret");
        assert_eq!(summarize_action(&json!({"type":"hotkey","key":"cmd+s"})), "Pressed cmd+s");
        assert_eq!(summarize_action(&json!({"type":"scroll","detail":"{\"direction\":\"up\"}"})), "Scrolled up");
        assert_eq!(
            summarize_action(&json!({"type":"scroll","detail":"{\"direction\":\"sideways\"}"})),
            "Scrolled down"
        );
        assert_eq!(summarize_action(&json!({"type":"open_app","app":"Notes"})), "Opened Notes");
        assert_eq!(summarize_action(&json!({"type":"wait"})), "Waited");
        assert_eq!(
            summarize_action(&json!({"type":"clipboard","detail":"{\"op\":\"write\"}"})),
            "Copied to the clipboard"
        );
        assert_eq!(summarize_action(&json!({"type":"clipboard"})), "Read the clipboard");
        assert_eq!(summarize_action(&json!({"type":"shell","detail":"{\"cmd\":\"ls\"}"})), "Ran ls");
        assert_eq!(summarize_action(&json!({"type":"drag","x":1,"y":2,"toX":3,"toY":4})), "Dragged from 1,2 to 3,4");
        let secret = masked(&json!({"type":"type","secret":true,"text":"pw"}));
        assert_eq!(secret["text"], "••••••");
        assert_eq!(masked(&json!({"type":"type","text":"hi"}))["text"], "hi");
        assert_eq!(summary(4, 36, 5_000).len(), 4);
    }
}
