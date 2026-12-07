#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's
//! `apps/desktop/src/main/core/services/foreground.ts` (Apache 2.0): reading the window in front on
//! Windows and Linux for teach mode's recording — the `xprop` answer (the active window's id, its
//! class, its title and its pid), the PowerShell answer the host reads a line at a time, and the
//! script itself.
//!
//! `bdots_teach` describes the events a recording produces; this reads which app and window they
//! happened in. Only `botInsights` uses this.

use serde_json::{Value, json};

/// The properties read of the window in front on X11.
pub const XPROP_PROPS: [&str; 4] = ["WM_CLASS", "_NET_WM_NAME", "WM_NAME", "_NET_WM_PID"];

/// The most of a window's title kept.
pub const TITLE_MAX: usize = 300;

/// The app names that mean nobody is in front (a lock screen, a secure desktop).
pub const IDLE_NAMES: [&str; 3] = ["idle", "logonui", "lockapp"];

/// The flags the PowerShell side runs with.
pub const PS_FLAGS: [&str; 5] = ["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-File"];

/// How many process names the script remembers.
pub const PS_NAME_CACHE: usize = 64;

/// The request id a caller answers with, starting at one.
pub const FIRST_ID: u32 = 1;

/// The fields of an answer, in the order a line carries them.
pub const ANSWER_FIELDS: [&str; 4] = ["id", "pid", "app", "title"];

/// `_NET_ACTIVE_WINDOW: window id # 0x3a00007` → `0x3a00007` (nothing, or all zeros, reads `None`).
pub fn parse_active_window_id(out: &str) -> Option<String> {
    let lower = out.to_lowercase();
    let at = lower.find("window id #")?;
    let rest = out[at + "window id #".len()..].trim_start();
    let digits: String = rest.chars().take_while(|ch| ch.is_ascii_hexdigit() || *ch == 'x' || *ch == 'X').collect();
    let hex = digits.strip_prefix("0x").or_else(|| digits.strip_prefix("0X"))?;
    if hex.is_empty() || hex.chars().all(|ch| ch == '0') {
        return None;
    }
    Some(format!("0x{}", hex.to_lowercase()))
}

/// A quoted X11 string, with `\"`, `\\` and octal `\ooo` bytes decoded.
fn unquote(raw: &str) -> String {
    let mut out = String::new();
    let mut chars = raw.chars().peekable();
    let mut bytes: Vec<u8> = Vec::new();
    let flush = |out: &mut String, bytes: &mut Vec<u8>| {
        if !bytes.is_empty() {
            out.push_str(&String::from_utf8_lossy(bytes));
            bytes.clear();
        }
    };
    while let Some(ch) = chars.next() {
        if ch != '\\' {
            flush(&mut out, &mut bytes);
            out.push(ch);
            continue;
        }
        let Some(next) = chars.next() else {
            flush(&mut out, &mut bytes);
            out.push('\\');
            break;
        };
        if !next.is_ascii_digit() {
            flush(&mut out, &mut bytes);
            out.push(next);
            continue;
        }
        // an octal escape: up to three digits, a byte
        let mut octal = String::from(next);
        while octal.len() < 3 {
            match chars.peek() {
                Some(digit) if digit.is_ascii_digit() && *digit < '8' => {
                    octal.push(*digit);
                    chars.next();
                }
                _ => break,
            }
        }
        let byte = u8::try_from(u32::from_str_radix(&octal, 8).unwrap_or(0)).unwrap_or(0);
        if byte.is_ascii() {
            flush(&mut out, &mut bytes);
            out.push(byte as char);
        } else {
            bytes.push(byte);
        }
    }
    flush(&mut out, &mut bytes);
    out
}

/// The quoted strings of a property value: `"a", "b"` → ["a", "b"].
pub fn quoted_strings(value: &str) -> Vec<String> {
    let mut out = Vec::new();
    let chars: Vec<char> = value.chars().collect();
    let mut at = 0;
    while at < chars.len() {
        if chars[at] != '"' {
            at += 1;
            continue;
        }
        at += 1;
        let mut body = String::new();
        while at < chars.len() && chars[at] != '"' {
            if chars[at] == '\\' && at + 1 < chars.len() {
                body.push(chars[at]);
                at += 1;
            }
            body.push(chars[at]);
            at += 1;
        }
        out.push(unquote(&body));
        at += 1;
    }
    out
}

/// The property values of an `xprop -notype` answer, by name (a missing property is skipped).
pub fn parse_properties(out: &str) -> Vec<(String, String)> {
    let mut rows: Vec<(String, String)> = Vec::new();
    for line in out.lines() {
        let trimmed = line.trim();
        let Some(eq) = trimmed.find('=') else {
            continue;
        };
        let name = trimmed[..eq].trim();
        let name = match name.find('(') {
            Some(at) => &name[..at],
            None => name,
        };
        if name.is_empty() || !name.chars().all(|ch| ch.is_ascii_uppercase() || ch == '_') {
            continue;
        }
        let value = trimmed[eq + 1..].trim();
        if value.starts_with("not found") {
            continue;
        }
        if let Some(row) = rows.iter_mut().find(|(key, _)| key == name) {
            row.1 = value.to_owned();
        } else {
            rows.push((name.to_owned(), value.to_owned()));
        }
    }
    rows
}

/// A property's value by name.
pub fn property<'a>(rows: &'a [(String, String)], name: &str) -> Option<&'a str> {
    rows.iter().find(|(key, _)| key == name).map(|(_, value)| value.as_str())
}

/// What was read about the window in front.
pub fn parse_xprop_window(out: &str) -> Value {
    let rows = parse_properties(out);
    let mut info = serde_json::Map::new();
    let classes = quoted_strings(property(&rows, "WM_CLASS").unwrap_or(""));
    // WM_CLASS is `"instance", "Class"`: the class names the app
    let app = classes.get(1).or_else(|| classes.first()).cloned();
    if let Some(app) = app.filter(|text| !text.is_empty()) {
        info.insert("app".into(), Value::String(crate::bdots_agent_input::clip(&app, TITLE_MAX)));
    }
    let title = quoted_strings(property(&rows, "_NET_WM_NAME").unwrap_or(""))
        .first()
        .cloned()
        .or_else(|| quoted_strings(property(&rows, "WM_NAME").unwrap_or("")).first().cloned());
    if let Some(title) = title.filter(|text| !text.is_empty()) {
        info.insert("title".into(), Value::String(crate::bdots_agent_input::clip(&title, TITLE_MAX)));
    }
    let pid = property(&rows, "_NET_WM_PID").and_then(|value| value.trim().parse::<u32>().ok()).filter(|pid| *pid > 0);
    if let Some(pid) = pid {
        info.insert("pid".into(), Value::from(pid));
    }
    Value::Object(info)
}

/// Whether an app name means nobody is in front (the lock screen, the secure desktop).
pub fn is_idle_app(app: &str) -> bool {
    let lower = app.trim().to_lowercase();
    let bare = lower.strip_suffix(".exe").unwrap_or(&lower);
    IDLE_NAMES.contains(&bare)
}

/// One answer line of the PowerShell script → its request id and what it read.
pub fn parse_ps_line(line: &str) -> Option<Value> {
    let line = line.strip_suffix('\r').unwrap_or(line);
    let parts: Vec<&str> = line.split('\t').collect();
    if parts.len() != ANSWER_FIELDS.len() {
        return None;
    }
    let id: u32 = parts[0].trim().parse().ok()?;
    let pid: u32 = parts[1].trim().parse().unwrap_or(0);
    let mut info = serde_json::Map::new();
    if pid > 0 {
        info.insert("pid".into(), Value::from(pid));
    }
    for (index, key) in [(2, "app"), (3, "title")] {
        let text = decode_base64(parts[index]).trim().to_owned();
        if !text.is_empty() {
            info.insert(key.into(), Value::String(crate::bdots_agent_input::clip(&text, TITLE_MAX)));
        }
    }
    Some(json!({ "id": id, "info": Value::Object(info) }))
}

/// A base64 line as text (the console's code page never garbles a title).
pub fn decode_base64(text: &str) -> String {
    crate::bdots_mcp_remote::base64url(text)
        .map_or_else(String::new, |bytes| String::from_utf8_lossy(&bytes).into_owned())
}

/// The request a caller writes: one id a line.
pub fn request_line(id: u32) -> String {
    format!("{id}\n")
}

/// Whether a line is the script saying it is ready.
pub fn is_ready(line: &str) -> bool {
    line.trim() == "ready"
}

/// Whether the window in front is the app's own (the pid tells them apart).
pub fn is_own_window(info: &Value, own_pid: Option<u32>) -> bool {
    match (info["pid"].as_u64(), own_pid) {
        (Some(pid), Some(own)) => pid == u64::from(own),
        _ => false,
    }
}

/// What the recording shows about the window in front: who is in front, and whether it is the app itself.
pub fn describe(info: &Value, own_pid: Option<u32>) -> String {
    if info["pid"].as_u64().is_none() {
        return "Nothing in front".to_owned();
    }
    let app = info["app"].as_str().unwrap_or("");
    if is_idle_app(app) {
        return "The lock screen".to_owned();
    }
    if is_own_window(info, own_pid) {
        return "This app".to_owned();
    }
    let title = info["title"].as_str().unwrap_or("");
    match (app.is_empty(), title.is_empty()) {
        (false, false) => format!("{app} · {}", crate::bdots_agent_input::clip(title, 60)),
        (false, true) => app.to_owned(),
        (true, false) => crate::bdots_agent_input::clip(title, 60),
        (true, true) => "An unnamed window".to_owned(),
    }
}

/// The next request id, wrapping before it runs out.
pub fn next_id(id: u32) -> u32 {
    let next = id.wrapping_add(1);
    if next == 0 { FIRST_ID } else { next }
}

/// The PowerShell side of Windows, as the host runs it: reads a request id per line and answers
/// `<id>\t<pid>\t<base64 app>\t<base64 title>`, base64 so the console's code page never garbles a title.
pub fn ps_script() -> String {
    let mut lines: Vec<String> = [
        "$ErrorActionPreference = 'Stop'",
        "Add-Type -TypeDefinition @\"",
        "using System;",
        "using System.Runtime.InteropServices;",
        "using System.Text;",
        "public static class CodyncForeground {",
        "  [DllImport(\"user32.dll\")] public static extern IntPtr GetForegroundWindow();",
        "  [DllImport(\"user32.dll\", CharSet = CharSet.Unicode)] public static extern int GetWindowTextW(IntPtr hWnd, StringBuilder text, int count);",
        "  [DllImport(\"user32.dll\")] public static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint processId);",
        "}",
        "\"@",
        "$ErrorActionPreference = 'SilentlyContinue'",
        "$utf8 = New-Object System.Text.UTF8Encoding $false",
        "$tab = [string][char]9",
        "$names = @{}",
        "function ToB64([string]$s) { if (-not $s) { return '' }; return [Convert]::ToBase64String($utf8.GetBytes($s)) }",
        "[Console]::Out.WriteLine('ready')",
        "[Console]::Out.Flush()",
        "while ($true) {",
        "  $line = [Console]::In.ReadLine()",
        "  if ($null -eq $line) { break }",
        "  $h = [CodyncForeground]::GetForegroundWindow()",
        "  $sb = New-Object System.Text.StringBuilder 512",
        "  [void][CodyncForeground]::GetWindowTextW($h, $sb, 512)",
        "  [uint32]$fgPid = 0",
        "  [void][CodyncForeground]::GetWindowThreadProcessId($h, [ref]$fgPid)",
        "  $name = $names[$fgPid]",
        "  if ($null -eq $name) {",
        "    $name = ''",
        "    try {",
        "      $p = Get-Process -Id $fgPid",
        "      $name = $p.ProcessName",
        "      $d = $p.MainModule.FileVersionInfo.FileDescription",
        "      if ($d) { $name = $d.Trim() }",
        "    } catch {}",
    ]
    .iter()
    .map(|line| (*line).to_owned())
    .collect();
    lines.push(format!("    if ($names.Count -ge {PS_NAME_CACHE}) {{ $names.Clear() }}"));
    lines.extend(
        [
            "    $names[$fgPid] = $name",
            "  }",
            "  [Console]::Out.WriteLine($line + $tab + $fgPid + $tab + (ToB64 $name) + $tab + (ToB64 $sb.ToString()))",
            "  [Console]::Out.Flush()",
            "}",
        ]
        .iter()
        .map(|line| (*line).to_owned()),
    );
    lines.join("\r\n")
}

/// Summary rows for the card.
pub fn summary(platform: &str, apps: usize, own: bool) -> Vec<(&'static str, String)> {
    vec![
        ("platform", platform.to_owned()),
        ("apps", crate::bdots_desk::compact_count(apps as u64)),
        ("own", if own { "yes" } else { "no" }.to_owned()),
        ("props", crate::bdots_desk::compact_count(XPROP_PROPS.len() as u64)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants() {
        assert_eq!(XPROP_PROPS.len(), 4);
        assert_eq!(TITLE_MAX, 300);
        assert_eq!(IDLE_NAMES.len(), 3);
        assert_eq!(PS_FLAGS.len(), 5);
        assert_eq!(ANSWER_FIELDS.len(), 4);
        assert_eq!(FIRST_ID, 1);
    }

    #[test]
    fn active_window() {
        assert_eq!(parse_active_window_id("_NET_ACTIVE_WINDOW: window id # 0x3a00007"), Some("0x3a00007".to_owned()));
        assert_eq!(parse_active_window_id("_NET_ACTIVE_WINDOW(WINDOW): window id # 0xA1B2"), Some("0xa1b2".to_owned()));
        assert_eq!(parse_active_window_id("window id # 0x0"), None);
        assert_eq!(parse_active_window_id("window id # 0x000"), None);
        assert_eq!(parse_active_window_id("nothing here"), None);
        assert_eq!(parse_active_window_id(""), None);
    }

    #[test]
    fn quoting() {
        assert_eq!(quoted_strings("\"a\", \"b\""), ["a", "b"]);
        assert_eq!(quoted_strings("\"firefox\", \"Firefox\""), ["firefox", "Firefox"]);
        assert_eq!(quoted_strings("none"), Vec::<String>::new());
        assert_eq!(quoted_strings("\"a \\\"b\\\" c\""), ["a \"b\" c"]);
        assert_eq!(quoted_strings("\"tab\\there\""), ["tab\there"]);
        assert_eq!(quoted_strings("\"caf\\303\\251\""), ["café"]);
        assert_eq!(quoted_strings("\"\""), [""]);
    }

    #[test]
    fn properties() {
        let out = "_NET_ACTIVE_WINDOW(WINDOW): window id # 0x1\n\
                   WM_CLASS(STRING) = \"navigator\", \"firefox\"\n\
                   _NET_WM_NAME(UTF8_STRING) = \"Docs — Firefox\"\n\
                   _NET_WM_PID(CARDINAL) = 4321\n\
                   WM_NAME:  not found.\n";
        let rows = parse_properties(out);
        assert_eq!(property(&rows, "WM_CLASS"), Some("\"navigator\", \"firefox\""));
        assert_eq!(property(&rows, "_NET_WM_PID"), Some("4321"));
        assert_eq!(property(&rows, "WM_NAME"), None);
        assert_eq!(property(&rows, "NOPE"), None);
    }

    #[test]
    fn xprop_window() {
        let out = "WM_CLASS(STRING) = \"navigator\", \"firefox\"\n\
                   _NET_WM_NAME(UTF8_STRING) = \"Docs\"\n\
                   _NET_WM_PID(CARDINAL) = 4321\n";
        let info = parse_xprop_window(out);
        assert_eq!(info["app"], "firefox");
        assert_eq!(info["title"], "Docs");
        assert_eq!(info["pid"], 4321);
        // WM_NAME is read when _NET_WM_NAME is missing
        let older = "WM_CLASS(STRING) = \"xterm\", \"XTerm\"\nWM_NAME(STRING) = \"shell\"\n";
        let info = parse_xprop_window(older);
        assert_eq!(info["app"], "XTerm");
        assert_eq!(info["title"], "shell");
        assert!(info.get("pid").is_none());
        assert_eq!(parse_xprop_window(""), json!({}));
        // a pid of zero is no pid
        let zero = "WM_CLASS(STRING) = \"a\", \"A\"\n_NET_WM_PID(CARDINAL) = 0\n";
        assert!(parse_xprop_window(zero).get("pid").is_none());
    }

    #[test]
    fn numbers_and_idle() {
        assert!(is_idle_app("Idle"));
        assert!(is_idle_app("LogonUI.exe"));
        assert!(is_idle_app("lockapp"));
        assert!(!is_idle_app("firefox"));
        assert!(!is_idle_app(""));
    }

    #[test]
    fn ps_answers() {
        // "42\t4321\tZmlyZWZveA==\tRG9jcw=="
        let line = "42\t4321\tZmlyZWZveA==\tRG9jcw==\r";
        let answer = parse_ps_line(line).unwrap();
        assert_eq!(answer["id"], 42);
        assert_eq!(answer["info"]["pid"], 4321);
        assert_eq!(answer["info"]["app"], "firefox");
        assert_eq!(answer["info"]["title"], "Docs");
        let idle = parse_ps_line("7\t0\t\t").unwrap();
        assert_eq!(idle["id"], 7);
        assert!(idle["info"].get("pid").is_none());
        assert!(idle["info"].get("app").is_none());
        assert!(parse_ps_line("not an answer").is_none());
        assert!(parse_ps_line("1\t2\t3").is_none());
        assert!(parse_ps_line("\t\t\t").is_none());
        assert!(parse_ps_line("x\t1\ta\tb").is_none());
        assert_eq!(decode_base64(""), "");
        assert_eq!(decode_base64("aGVsbG8="), "hello");
        assert_eq!(decode_base64("!!!"), "");
        assert!(is_ready("ready\r"));
        assert!(is_ready("ready"));
        assert!(!is_ready("readying"));
        assert_eq!(request_line(3), "3\n");
    }

    #[test]
    fn scripts_and_ids() {
        let script = ps_script();
        assert!(script.contains("GetForegroundWindow"));
        assert!(script.contains("CodyncForeground"));
        assert!(script.contains("Console") && script.contains("ready"));
        assert!(script.contains("\r\n"));
        assert_eq!(next_id(1), 2);
        assert_eq!(next_id(u32::MAX), FIRST_ID);
        assert_eq!(next_id(0), 1);
    }

    #[test]
    fn describing() {
        let info = json!({"pid": 7, "app": "firefox", "title": "Docs"});
        assert_eq!(describe(&info, None), "firefox · Docs");
        assert_eq!(describe(&info, Some(7)), "This app");
        assert_eq!(describe(&json!({"pid": 7, "app": "firefox"}), None), "firefox");
        assert_eq!(describe(&json!({"pid": 7, "title": "Docs"}), None), "Docs");
        assert_eq!(describe(&json!({"pid": 7}), None), "An unnamed window");
        assert_eq!(describe(&json!({"pid": 7, "app": "LogonUI.exe"}), None), "The lock screen");
        assert_eq!(describe(&json!({}), None), "Nothing in front");
        assert!(is_own_window(&info, Some(7)));
        assert!(!is_own_window(&info, Some(8)));
        assert!(!is_own_window(&info, None));
        assert!(!is_own_window(&json!({}), Some(7)));
        assert_eq!(summary("win32", 3, true).len(), 4);
        assert_eq!(summary("linux", 0, false)[2].1, "no");
    }
}
