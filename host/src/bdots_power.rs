#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's `apps/desktop/src/main/core/services/power.ts`
//! (Apache 2.0): the power state's words and rules — when lid mode applies, the sudoers rule that
//! switches sleep, the boot/battery/sleep readings, the watchdog and login-time recovery scripts, the
//! LaunchAgent plist, and which markers a run must undo. Only `botInsights` uses this.

use serde_json::{Value, json};

/// Below this battery percentage on battery, keeping awake pauses.
pub const LOW_BATTERY_PCT: u64 = 15;

/// It resumes on power or at this percentage.
pub const RESUME_BATTERY_PCT: u64 = 20;

/// How often the battery is looked at while lid mode is on.
pub const BATTERY_POLL_MS: u64 = 60_000;

/// The single, Mac-wide rule file of earlier builds.
pub const LEGACY_LID_RULE_PATH: &str = "/etc/sudoers.d/appubot_pmset";

/// The login item's label.
pub const RECOVERY_LABEL: &str = "ai.appubot.desktop.power-recovery";

/// The prefix of a run's marker file.
pub const MARKER_PREFIX: &str = "power-lid-";

/// Where the rule files live.
pub const RULE_DIR: &str = "/etc/sudoers.d";

/// The two commands the rule allows.
pub const RULE_COMMAND: &str = "/usr/bin/pmset -a disablesleep";

/// The states lid mode shows.
pub const LID_STATES: [&str; 8] =
    ["off", "setup", "on", "error", "paused-battery", "paused-heat", "starting", "unknown"];

/// The thermal states a Mac reports.
pub const THERMAL: [&str; 5] = ["unknown", "nominal", "fair", "serious", "critical"];

/// Whether lid mode is wanted: the blocker on and the lid setting on.
pub fn wants_lid(keep_awake: bool, lid_closed: bool) -> bool {
    keep_awake && lid_closed
}

/// A run's marker file name.
pub fn marker_name(pid: u64) -> String {
    format!("{MARKER_PREFIX}{pid}.json")
}

/// Whether a file name is a run's marker (or the single one of earlier builds).
pub fn is_marker(name: &str) -> bool {
    if !name.starts_with(MARKER_PREFIX) || !name.ends_with(".json") {
        return false;
    }
    let middle = &name[MARKER_PREFIX.len()..name.len() - 5];
    middle.is_empty() || middle.bytes().all(|byte| byte.is_ascii_digit())
}

/// One rule file per user, so one user's install or removal never touches another's.
pub fn lid_rule_path(user: &str) -> String {
    let safe: String =
        user.chars().map(|c| if c.is_ascii_alphanumeric() || c == '_' || c == '-' { c } else { '_' }).collect();
    format!("{RULE_DIR}/appubot_pmset_{safe}")
}

/// Whether a user name can go into a sudoers rule.
pub fn user_ok(user: &str) -> bool {
    let mut chars = user.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    (first.is_ascii_alphanumeric() || first == '_')
        && user.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-'))
}

/// The sudoers rule: exactly these two commands, for this user only.
pub fn lid_rule_lines(user: &str) -> Result<Vec<String>, String> {
    if !user_ok(user) {
        return Err(format!("Can't write a sleep rule for the user name \"{user}\"."));
    }
    Ok(vec![format!("{user} ALL=(root) NOPASSWD: {RULE_COMMAND} 1, {RULE_COMMAND} 0")])
}

/// `sysctl -n kern.boottime` → its seconds.
pub fn parse_boot_time(out: &str) -> Option<u64> {
    let marker = "sec = ";
    let at = out.find(marker)? + marker.len();
    let digits: String = out[at..].chars().take_while(char::is_ascii_digit).collect();
    digits.parse().ok()
}

/// `pmset -g batt` → the battery percentage (a Mac with none has no such line).
pub fn parse_battery_pct(out: &str) -> Option<u64> {
    let at = out.find("%;")?;
    let before: String =
        out[..at].chars().rev().take_while(char::is_ascii_digit).collect::<String>().chars().rev().collect();
    before.parse::<u64>().ok().map(|pct| pct.min(100))
}

/// `ioreg -rn IOPMrootDomain -d1` → whether sleep is switched off.
pub fn parse_sleep_disabled(out: &str) -> bool {
    out.contains("\"SleepDisabled\" = Yes") || out.contains("\"SleepDisabled\"=Yes")
}

/// Whether the battery pause applies at a level (pauses below 15, resumes at 20 or more).
pub fn battery_pauses(pct: u64) -> bool {
    pct < LOW_BATTERY_PCT
}

/// Whether the battery pause is over at a level.
pub fn battery_resumes(pct: u64) -> bool {
    pct >= RESUME_BATTERY_PCT
}

/// Whether a thermal state pauses lid mode, or ends that pause.
pub fn heat_pauses(state: &str) -> Option<bool> {
    match state {
        "serious" | "critical" => Some(true),
        "nominal" | "fair" => Some(false),
        _ => None,
    }
}

/// The lid state a pause leaves, or none.
pub fn paused_state(heat: bool, battery: bool) -> Option<&'static str> {
    if heat {
        Some("paused-heat")
    } else if battery {
        Some("paused-battery")
    } else {
        None
    }
}

/// A short label for a lid state.
pub fn lid_label(state: &str) -> &'static str {
    match state {
        "off" => "Off",
        "setup" => "Needs setup",
        "on" => "Awake with the lid closed",
        "error" => "Couldn't change it",
        "paused-battery" => "Paused: low battery",
        "paused-heat" => "Paused: running hot",
        "starting" => "Starting",
        _ => "Unknown",
    }
}

/// The watchdog script: wait while the app lives, then restore only if the marker still names that pid.
pub fn watchdog_script(restore: &str) -> String {
    format!(
        "while kill -0 \"$1\" 2>/dev/null; do /bin/sleep 5; done\n/usr/bin/grep -q \"\\\"pid\\\":$1[,}}]\" \"$2\" 2>/dev/null || exit 0\n{restore} && /bin/rm -f \"$2\""
    )
}

/// The login-time recovery script, for a marker folder.
pub fn recovery_script(restore: &str, sleep_off: &str) -> String {
    format!(
        "boot=$(/usr/sbin/sysctl -n kern.boottime 2>/dev/null | /usr/bin/sed -n 's/^{{ sec = \\([0-9]*\\),.*/\\1/p')\n[ -n \"$boot\" ] || exit 0\nold() {{ s=$(/usr/bin/sed -n 's/.*\"since\":\\([0-9]*\\).*/\\1/p' \"$1\" 2>/dev/null); [ -z \"$s\" ] || [ $((s / 1000)) -lt \"$boot\" ]; }}\nstale=0; live=0\nfor m in \"$1\"/power-lid*.json; do [ -f \"$m\" ] || continue; if old \"$m\"; then stale=1; else live=1; fi; done\nif [ \"$stale\" = 1 ]; then\n  if {sleep_off}; then {restore} || exit 1; fi\n  for m in \"$1\"/power-lid*.json; do [ -f \"$m\" ] && old \"$m\" && /bin/rm -f \"$m\"; done\nfi\n[ \"$live\" = 1 ] || /bin/rm -f \"$2\""
    )
}

/// Text escaped for an XML plist.
pub fn xml(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// The LaunchAgent that runs the recovery once at login.
pub fn recovery_plist(
    label: &str,
    script: &str,
    marker_dir: &str,
    plist_path: &str,
    bundle_id: Option<&str>,
) -> String {
    let args = ["/bin/sh", "-c", script, label, marker_dir, plist_path];
    let mut lines = vec![
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>".to_owned(),
        "<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">"
            .to_owned(),
        "<plist version=\"1.0\">".to_owned(),
        "<dict>".to_owned(),
        format!("  <key>Label</key><string>{}</string>", xml(label)),
    ];
    if let Some(bundle) = bundle_id {
        lines.push("  <key>AssociatedBundleIdentifiers</key>".to_owned());
        lines.push("  <array>".to_owned());
        lines.push(format!("    <string>{}</string>", xml(bundle)));
        lines.push("  </array>".to_owned());
    }
    lines.push("  <key>ProgramArguments</key>".to_owned());
    lines.push("  <array>".to_owned());
    for arg in args {
        lines.push(format!("    <string>{}</string>", xml(arg)));
    }
    lines.push("  </array>".to_owned());
    lines.push("  <key>RunAtLoad</key><true/>".to_owned());
    lines.push("</dict>".to_owned());
    lines.push("</plist>".to_owned());
    lines.join("\n")
}

/// Whether a marker is stale: written before this boot, unreadable, or by a pid that no longer runs.
pub fn marker_stale(pid: Option<u64>, since: Option<u64>, boot: Option<u64>, alive: bool) -> bool {
    match (pid, since) {
        (Some(_), Some(since)) => {
            if boot.is_some_and(|boot| since < boot) {
                return true;
            }
            !alive
        }
        _ => true,
    }
}

/// The status payload a host would publish.
pub fn status(
    keeping_awake: bool,
    lid: &str,
    rule: bool,
    battery: Option<u64>,
    on_battery: bool,
    error: Option<&str>,
) -> Value {
    let mut out = json!({
        "keepingAwake": keeping_awake,
        "lidClosed": lid,
        "lidRule": rule,
        "onBattery": on_battery,
    });
    if let Some(pct) = battery {
        out["batteryPct"] = Value::from(pct);
    }
    if let Some(error) = error.filter(|error| !error.is_empty()) {
        out["error"] = Value::String(crate::bdots_agent_input::clip(error, 200));
    }
    out
}

/// A lid row for the card.
pub fn lid_row(state: &str, battery: Option<u64>) -> Value {
    let mut row = json!({"state": state, "label": lid_label(state), "known": LID_STATES.contains(&state)});
    if let Some(pct) = battery {
        row["batteryPct"] = Value::from(pct);
    }
    row
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(state: &str, pct: Option<u64>, rule: bool) -> Vec<(&'static str, String)> {
    vec![
        ("state", lid_label(state).to_owned()),
        ("battery", pct.map(|pct| format!("{pct}%")).unwrap_or_else(|| "—".to_owned())),
        ("rule", if rule { "installed" } else { "none" }.to_owned()),
        ("low", count_label(LOW_BATTERY_PCT as usize)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants() {
        assert_eq!(LOW_BATTERY_PCT, 15);
        assert_eq!(RESUME_BATTERY_PCT, 20);
        assert_eq!(BATTERY_POLL_MS, 60_000);
        assert_eq!(RECOVERY_LABEL, "ai.appubot.desktop.power-recovery");
        assert_eq!(MARKER_PREFIX, "power-lid-");
        assert_eq!(LID_STATES.len(), 8);
        assert_eq!(THERMAL.len(), 5);
        assert!(LEGACY_LID_RULE_PATH.starts_with(RULE_DIR));
        assert!(wants_lid(true, true));
        assert!(!wants_lid(true, false));
        assert!(!wants_lid(false, true));
        assert_eq!(marker_name(42), "power-lid-42.json");
        assert!(is_marker("power-lid-42.json"));
        assert!(is_marker("power-lid.json"));
        assert!(!is_marker("power-lid-x.json"));
        assert!(!is_marker("other.json"));
        assert_eq!(lid_label("on"), "Awake with the lid closed");
        assert_eq!(lid_label("paused-battery"), "Paused: low battery");
        assert_eq!(lid_label("weird"), "Unknown");
        assert_eq!(lid_rule_path("ada"), "/etc/sudoers.d/appubot_pmset_ada");
        assert_eq!(lid_rule_path("a/b c"), "/etc/sudoers.d/appubot_pmset_a_b_c");
        assert!(user_ok("ada"));
        assert!(user_ok("_svc"));
        assert!(!user_ok(""));
        assert!(!user_ok("a b"));
        assert!(!user_ok("-x"));
        let lines = lid_rule_lines("ada").unwrap();
        assert!(lines[0].starts_with("ada ALL=(root) NOPASSWD: "));
        assert!(lines[0].contains("disablesleep 1"));
        assert!(lid_rule_lines("bad name").is_err());
    }

    #[test]
    fn readings() {
        assert_eq!(parse_boot_time("{ sec = 1791952593, usec = 668016 } Wed"), Some(1_791_952_593));
        assert_eq!(parse_boot_time("nothing"), None);
        assert_eq!(parse_battery_pct("-InternalBattery-0\t63%; charging; 1:00"), Some(63));
        assert_eq!(parse_battery_pct("100%; charged"), Some(100));
        assert_eq!(parse_battery_pct("no battery"), None);
        assert!(parse_sleep_disabled("\"SleepDisabled\" = Yes"));
        assert!(!parse_sleep_disabled("\"SleepDisabled\" = No"));
        assert!(battery_pauses(14));
        assert!(!battery_pauses(15));
        assert!(battery_resumes(20));
        assert!(!battery_resumes(19));
        assert_eq!(heat_pauses("serious"), Some(true));
        assert_eq!(heat_pauses("critical"), Some(true));
        assert_eq!(heat_pauses("fair"), Some(false));
        assert_eq!(heat_pauses("unknown"), None);
        assert_eq!(paused_state(true, true), Some("paused-heat"));
        assert_eq!(paused_state(false, true), Some("paused-battery"));
        assert_eq!(paused_state(false, false), None);
    }

    #[test]
    fn scripts_and_plist() {
        let watchdog = watchdog_script("/usr/bin/sudo -n pmset -a disablesleep 0");
        assert!(watchdog.contains("kill -0"));
        assert!(watchdog.contains("disablesleep 0"));
        assert!(watchdog.contains("/bin/rm -f"));
        let recovery = recovery_script("restore", "sleep_off");
        assert!(recovery.contains("kern.boottime"));
        assert!(recovery.contains("power-lid*.json"));
        assert!(recovery.contains("stale=0; live=0"));
        assert_eq!(xml("a & b <c> \"d\""), "a &amp; b &lt;c&gt; &quot;d&quot;");
        let plist = recovery_plist("lbl", "echo hi", "/data", "/l/L.plist", Some("ai.appubot.desktop"));
        assert!(plist.starts_with("<?xml"));
        assert!(plist.contains("<string>lbl</string>"));
        assert!(plist.contains("<key>AssociatedBundleIdentifiers</key>"));
        assert!(plist.contains("<key>RunAtLoad</key><true/>"));
        assert!(plist.contains("<string>echo hi</string>"));
        let bare = recovery_plist("lbl", "x", "/d", "/p", None);
        assert!(!bare.contains("AssociatedBundleIdentifiers"));
        assert!(bare.ends_with("</plist>"));
    }

    #[test]
    fn markers_and_status() {
        assert!(marker_stale(Some(1), Some(10), Some(20), true));
        assert!(marker_stale(Some(1), Some(30), Some(20), false));
        assert!(!marker_stale(Some(1), Some(30), Some(20), true));
        assert!(marker_stale(None, Some(30), Some(20), true));
        assert!(marker_stale(Some(1), None, None, true));
        assert!(marker_stale(Some(1), Some(30), None, false));
        let status = status(true, "on", true, Some(42), true, Some("boom"));
        assert_eq!(status["keepingAwake"], true);
        assert_eq!(status["batteryPct"], 42);
        assert_eq!(status["error"], "boom");
        let bare = status(false, "off", false, None, false, None);
        assert!(bare.get("batteryPct").is_none());
        assert!(bare.get("error").is_none());
        let row = lid_row("on", Some(50));
        assert_eq!(row["label"], "Awake with the lid closed");
        assert_eq!(row["known"], true);
        assert!(lid_row("weird", None).get("batteryPct").is_none());
        assert_eq!(count_label(1_500), "1.5K");
        assert_eq!(summary("on", Some(50), true).len(), 4);
    }
}
