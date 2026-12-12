#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's
//! `apps/desktop/src/main/core/services/macFiles.ts` (Apache 2.0): the other computer's files, read
//! from this one — whether a computer is linked, why it can't be reached, which folder a path
//! falls in, whether a folder takes changes, what a bot may bring over, and how the person's Allow
//! in the chat is read.
//!
//! `bdots_files` already answers "is this path under this root" and "what free name does this
//! take"; this module reuses both rather than repeating them. Only `botInsights` uses this.

use serde_json::{Value, json};

/// How long the other computer gets to answer a listing.
pub const ASK_TIMEOUT_MS: u64 = 30_000;

/// How long a file may go silent while it arrives.
pub const FILE_SILENCE_MS: u64 = 60_000;

/// How long a step in a window may wait for the screen.
pub const STEP_TIMEOUT_MS: u64 = 120_000;

/// The most a bot may bring over in one file (100 MiB).
pub const MAC_FILE_MAX_BYTES: u64 = 100 * 1024 * 1024;

/// The link, with its token, lives here (owner only, out of the bots' reach).
pub const LINK_FILE: &str = "mac-files.json";

/// The mode that file is written with.
pub const LINK_FILE_MODE: u32 = 0o600;

/// What an "Allow in this chat" covers.
pub const CONTROL_KINDS: [&str; 3] = ["run", "open", "screen"];

/// The answers the person may give to the Allow question.
pub const ALLOW_OPTIONS: [&str; 3] = ["Allow once", "Allow in this chat", "Don't allow"];

/// The folder a bot's incoming file lands in, inside its own.
pub const INBOX_DIR: &str = "inbox/mac";

/// Whether a computer is linked (the link carries a token and both ids).
pub fn is_linked(link: Option<&Value>) -> bool {
    link.is_some_and(|link| {
        link["token"].as_str().is_some_and(|token| !token.is_empty())
            && link["connectId"].as_str().is_some_and(|id| !id.is_empty())
            && link["connectKey"].as_str().is_some_and(|key| !key.is_empty())
    })
}

/// The link as a card shows it: the computer's name and since when.
pub fn link_status(link: Option<&Value>) -> Value {
    if !is_linked(link) {
        return json!({ "linked": false });
    }
    let link = link.expect("a linked computer");
    json!({
        "linked": true,
        "name": crate::bdots_agent_input::clip(link["name"].as_str().unwrap_or(""), 120),
        "linkId": link["linkId"].as_str().unwrap_or(""),
        "since": link["since"].as_u64().unwrap_or(0),
    })
}

/// Where a bot's incoming file lands, from its own folder.
pub fn inbox_dir(bot_folder: &str) -> String {
    format!("{}/{INBOX_DIR}", bot_folder.trim_end_matches('/'))
}

/// The file the link is kept in, beside the system folder.
pub fn link_file(system_dir: &str) -> String {
    format!("{}/{LINK_FILE}", system_dir.trim_end_matches('/'))
}

/// A name the lending computer sent in a header, decoded (`%20` and the like).
pub fn decode_name(value: Option<&str>) -> String {
    let Some(value) = value.filter(|text| !text.is_empty()) else {
        return String::new();
    };
    let bytes = value.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        if bytes[at] == b'%' && at + 2 < bytes.len() {
            let hex = &value[at + 1..at + 3];
            if let Ok(byte) = u8::from_str_radix(hex, 16) {
                out.push(byte);
                at += 3;
                continue;
            }
        }
        out.push(bytes[at]);
        at += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// The name a brought-over file takes: the header's, else the path's last part, made safe.
pub fn incoming_name(header: Option<&str>, path: &str) -> String {
    let decoded = decode_name(header);
    if !decoded.is_empty() {
        return crate::bdots_files::safe_name(&decoded);
    }
    let last = path.rsplit(['/', '\\']).next().unwrap_or(path);
    if last.is_empty() { "file".to_owned() } else { crate::bdots_files::safe_name(last) }
}

/// Whether a path is the folder or inside it, as the lending computer reads its own paths (a
/// Windows one takes either slash and any case, whichever computer this is).
pub fn in_folder(path: &str, folder: &str) -> bool {
    let windows = folder.len() > 2
        && ((folder.as_bytes()[1] == b':' && matches!(folder.as_bytes()[2], b'\\' | b'/'))
            || folder.starts_with("\\\\"));
    crate::bdots_files::is_under(path, folder, windows)
}

/// Why the other computer couldn't be reached, for a bot to pass on.
pub fn unreachable_text(name: &str, code: &str, detail: &str) -> String {
    if code == "busy" {
        return format!("Codync Connect is busy right now, so {name} couldn't be reached. Try again in a minute.");
    }
    let detail = crate::bdots_agent_input::clip(detail, 200);
    if detail.is_empty() {
        format!("{name} isn't reachable right now: it may be asleep, offline, or Codync isn't open on it.")
    } else {
        format!("{name} isn't reachable right now: it may be asleep, offline, or Codync isn't open on it. ({detail})")
    }
}

/// A refusal the other computer sent, as the kind and words a bot passes on (`too_old` is what to
/// say when it answered 404 with no code of the link's own).
pub fn refusal_kind(status: u16, code: &str) -> &'static str {
    if status == 401 {
        return "forbidden";
    }
    if status == 404 && code.is_empty() {
        return "unavailable";
    }
    match status {
        403 => "forbidden",
        404 => "not_found",
        413 => "too_large",
        _ => "unavailable",
    }
}

/// The words for a refusal: the other computer's own, else the link's, else the status.
pub fn refusal_text(status: u16, said: &str, name: &str, too_old: &str) -> String {
    if status == 401 {
        return format!(
            "{name} no longer lends its files to this computer. The user can link it again in Settings › Transfer, from that computer."
        );
    }
    if status == 404 {
        return too_old.to_owned();
    }
    let said = said.trim();
    if said.is_empty() { format!("{name} answered {status}.") } else { crate::bdots_agent_input::clip(said, 300) }
}

/// What to say when the other computer is too old for what was asked.
pub fn too_old_text(name: &str, what: &str) -> String {
    match what {
        "save" => format!(
            "Codync on {name} is too old to take changes from bots. The user can update it there, then switch on “Bots can save changes here” for the folder in Settings › Transfer."
        ),
        "control" => format!("Codync on {name} is too old for bots to use it. The user can update it there."),
        _ => format!("Codync on {name} is too old to lend files. The user can update it there."),
    }
}

/// Why a file may not be brought over, or nothing when it may.
pub fn size_refusal(bytes: u64) -> Option<String> {
    if bytes <= MAC_FILE_MAX_BYTES {
        return None;
    }
    Some(format!(
        "That file is {}, larger than the {} a bot may bring over at once.",
        crate::bdots_storage::human_bytes(bytes),
        crate::bdots_storage::human_bytes(MAC_FILE_MAX_BYTES)
    ))
}

/// Why a folder takes no changes from bots, or nothing when it does.
pub fn save_refusal(roots_saves: bool, folder: Option<&str>, writable: bool) -> Option<String> {
    if !roots_saves {
        return Some("That computer doesn't take changes from bots yet.".to_owned());
    }
    match folder {
        Some(name) if !writable => Some(format!("{name} is read-only: the user hasn't let bots save changes there.")),
        _ => None,
    }
}

/// What a bot's control call covers.
pub fn control_kind(op: &str) -> &'static str {
    match op {
        "run" => "run",
        "open" => "open",
        _ => "screen",
    }
}

/// The answers the Allow question offers for a kind (the screen has no "once": it is not a single act).
pub fn allow_options(kind: &str) -> Vec<&'static str> {
    if kind == "screen" { vec![ALLOW_OPTIONS[1], ALLOW_OPTIONS[2]] } else { ALLOW_OPTIONS.to_vec() }
}

/// How the person's answer is read.
pub fn read_allow(answer: Option<&str>, kind: &str) -> &'static str {
    let Some(answer) = answer.map(|text| text.trim().to_lowercase()) else {
        return "none";
    };
    if answer == ALLOW_OPTIONS[1].to_lowercase() {
        return "chat";
    }
    if kind != "screen" && answer == ALLOW_OPTIONS[0].to_lowercase() {
        return "once";
    }
    "no"
}

/// What a bot is told when the person didn't allow it.
pub fn denied_text(answer: Option<&str>, name: &str) -> String {
    if answer.is_none() {
        return format!("The user didn't answer, so nothing was done on {name}.");
    }
    format!("The user didn't allow it, so nothing was done on {name}. Don't try it another way.")
}

/// Whether a kind is already allowed for the rest of this chat.
pub fn allowed_for_chat(allowed: &[String], kind: &str) -> bool {
    allowed.iter().any(|seen| seen == kind)
}

/// The kinds a chat has allowed, with one more when the person said so.
pub fn remember_allow(allowed: &[String], kind: &str, decision: &str) -> Vec<String> {
    let mut next: Vec<String> = allowed.iter().filter(|seen| seen.as_str() != kind).cloned().collect();
    if decision == "chat" {
        next.push(kind.to_owned());
    }
    next
}

/// The question a bot's control step asks, in the chat, when the other computer's level is `ask`.
pub fn allow_question(bot: &str, name: &str, kind: &str, what: &str) -> String {
    match kind {
        "run" => format!("{bot} wants to run a command on {name}: {what}"),
        "open" => format!("{bot} wants to open something on {name}: {what}"),
        _ => format!("{bot} wants to look at the screen of {name}."),
    }
}

/// Summary rows for the card.
pub fn summary(linked: bool, kinds: usize, saves: bool) -> Vec<(&'static str, String)> {
    vec![
        ("linked", if linked { "yes" } else { "no" }.to_owned()),
        ("kinds", crate::bdots_desk::compact_count(kinds as u64)),
        ("saves", if saves { "on" } else { "off" }.to_owned()),
        ("max", crate::bdots_storage::human_bytes(MAC_FILE_MAX_BYTES)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn link() -> Value {
        json!({"linkId": "l1", "name": "Ana's iMac", "connectId": "c1", "connectKey": "k1", "token": "t1", "since": 1_000})
    }

    #[test]
    fn constants() {
        assert_eq!(ASK_TIMEOUT_MS, 30_000);
        assert_eq!(FILE_SILENCE_MS, 60_000);
        assert_eq!(STEP_TIMEOUT_MS, 120_000);
        assert_eq!(CONTROL_KINDS.len(), 3);
        assert_eq!(ALLOW_OPTIONS.len(), 3);
        assert_eq!(INBOX_DIR, "inbox/mac");
        assert_eq!(LINK_FILE_MODE, 0o600);
        assert_eq!(MAC_FILE_MAX_BYTES, 104_857_600);
    }

    #[test]
    fn linking() {
        assert!(is_linked(Some(&link())));
        assert!(!is_linked(None));
        assert!(!is_linked(Some(&json!({"token": "t"}))));
        assert!(!is_linked(Some(&json!({"token": "", "connectId": "c", "connectKey": "k"}))));
        let status = link_status(Some(&link()));
        assert_eq!(status["linked"], true);
        assert_eq!(status["name"], "Ana's iMac");
        assert_eq!(status["since"], 1_000);
        assert_eq!(link_status(None)["linked"], false);
    }

    #[test]
    fn names() {
        assert_eq!(decode_name(Some("my%20file.txt")), "my file.txt");
        assert_eq!(decode_name(Some("plain.txt")), "plain.txt");
        assert_eq!(decode_name(Some("bad%zz")), "bad%zz");
        assert_eq!(decode_name(None), "");
        assert_eq!(decode_name(Some("")), "");
        assert_eq!(incoming_name(Some("a%20b.txt"), "/x/y.txt"), "a b.txt");
        assert_eq!(incoming_name(None, "/Users/ana/report.pdf"), "report.pdf");
        assert_eq!(incoming_name(None, "C:\\Users\\ana\\report.pdf"), "report.pdf");
        assert_eq!(incoming_name(None, ""), "file");
        assert_eq!(incoming_name(Some("../evil"), "/x"), "evil");
    }

    #[test]
    fn folders() {
        assert!(in_folder("/Users/ana/docs/a.txt", "/Users/ana/docs"));
        assert!(in_folder("/Users/ana/docs", "/Users/ana/docs"));
        assert!(!in_folder("/Users/ana/docsx/a", "/Users/ana/docs"));
        assert!(!in_folder("/etc/passwd", "/Users/ana"));
        // a Windows folder takes either slash and any case
        assert!(in_folder("C:\\Users\\Ana\\Docs\\a.txt", "c:/users/ana/docs"));
        assert!(in_folder("C:/Users/ana/Docs/a.txt", "c:\\Users\\Ana\\Docs"));
        assert!(!in_folder("C:\\Users\\ana\\Docsx\\a", "C:\\Users\\ana\\Docs"));
    }

    #[test]
    fn unreachable() {
        assert!(unreachable_text("iMac", "busy", "").contains("busy"));
        let plain = unreachable_text("iMac", "", "");
        assert!(plain.contains("isn't reachable") && !plain.contains('('));
        assert!(unreachable_text("iMac", "", "timeout").contains("(timeout)"));
    }

    #[test]
    fn refusals() {
        assert_eq!(refusal_kind(401, ""), "forbidden");
        assert_eq!(refusal_kind(404, ""), "unavailable");
        assert_eq!(refusal_kind(404, "NOT_FOUND_X"), "not_found");
        assert_eq!(refusal_kind(403, ""), "forbidden");
        assert_eq!(refusal_kind(413, ""), "too_large");
        assert_eq!(refusal_kind(500, ""), "unavailable");
        assert!(refusal_text(401, "", "iMac", "old").contains("no longer lends"));
        assert_eq!(refusal_text(404, "", "iMac", "too old here"), "too old here");
        assert_eq!(refusal_text(500, "", "iMac", "old"), "iMac answered 500.");
        assert_eq!(refusal_text(500, "boom", "iMac", "old"), "boom");
        assert!(too_old_text("iMac", "save").contains("save changes"));
        assert!(too_old_text("iMac", "control").contains("use it"));
        assert!(too_old_text("iMac", "").contains("lend files"));
    }

    #[test]
    fn sizes_and_saves() {
        assert!(size_refusal(10).is_none());
        assert!(size_refusal(MAC_FILE_MAX_BYTES).is_none());
        let big = size_refusal(MAC_FILE_MAX_BYTES + 1).unwrap();
        assert!(big.contains("MB") && big.contains("larger"));
        assert!(save_refusal(false, None, true).unwrap().contains("doesn't take changes"));
        assert!(save_refusal(true, Some("Docs"), false).unwrap().contains("read-only"));
        assert!(save_refusal(true, Some("Docs"), true).is_none());
        assert!(save_refusal(true, None, true).is_none());
    }

    #[test]
    fn allowing() {
        assert_eq!(control_kind("run"), "run");
        assert_eq!(control_kind("open"), "open");
        assert_eq!(control_kind("anything"), "screen");
        assert_eq!(allow_options("run").len(), 3);
        assert_eq!(allow_options("screen").len(), 2);
        assert_eq!(read_allow(Some("Allow in this chat"), "run"), "chat");
        assert_eq!(read_allow(Some("allow once"), "run"), "once");
        assert_eq!(read_allow(Some("Allow once"), "screen"), "no");
        assert_eq!(read_allow(Some("Don't allow"), "run"), "no");
        assert_eq!(read_allow(None, "run"), "none");
        assert!(denied_text(None, "iMac").contains("didn't answer"));
        assert!(denied_text(Some("x"), "iMac").contains("Don't try it another way"));

        let allowed = vec!["run".to_owned()];
        assert!(allowed_for_chat(&allowed, "run"));
        assert!(!allowed_for_chat(&allowed, "open"));
        assert_eq!(remember_allow(&allowed, "open", "chat"), ["run", "open"]);
        assert_eq!(remember_allow(&allowed, "run", "once"), Vec::<String>::new());
        assert_eq!(remember_allow(&allowed, "run", "chat"), ["run"]);
        assert!(allow_question("Ada", "iMac", "run", "ls").contains("wants to run a command"));
        assert!(allow_question("Ada", "iMac", "open", "Notes").contains("wants to open"));
        assert!(allow_question("Ada", "iMac", "screen", "").contains("look at the screen"));
        assert_eq!(summary(true, 3, false).len(), 4);
        assert_eq!(summary(false, 0, true)[0].1, "no");
    }
}
