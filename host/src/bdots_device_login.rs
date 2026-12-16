#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's `apps/desktop/src/main/core/services/deviceLogin.ts`
//! (Apache 2.0): reading a CLI login's output, its codes and links, token extraction and the
//! pseudo-terminal wrapper. Only `botInsights` calls this.

use serde_json::{Value, json};

/// A login the person hasn't finished in this long is given up.
pub const LOGIN_TIMEOUT_MS: u64 = 20 * 60_000;

/// How often a run's caught links are read.
pub const URLS_POLL_MS: u64 = 300;

/// Output kept from a login.
pub const MAX_OUTPUT: usize = 20_000;

/// Login states the window shows.
pub const STATES: [&str; 4] = ["starting", "waiting", "done", "failed"];

/// Prefix of the long-lived token `claude setup-token` prints.
pub const CLAUDE_TOKEN_PREFIX: &str = "sk-ant-oat";

/// Removes ANSI colour and OSC sequences.
pub fn strip_ansi(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(character) = chars.next() {
        if character != '\u{1b}' {
            out.push(character);
            continue;
        }
        match chars.peek() {
            Some('[') => {
                chars.next();
                for next in chars.by_ref() {
                    if ('@'..='~').contains(&next) {
                        break;
                    }
                }
            }
            Some(']') => {
                chars.next();
                while let Some(next) = chars.next() {
                    if next == '\u{7}' {
                        break;
                    }
                    if next == '\u{1b}' && chars.peek() == Some(&'\\') {
                        chars.next();
                        break;
                    }
                }
            }
            _ => {}
        }
    }
    out
}

/// First https link in cleaned output, without trailing punctuation.
pub fn find_url(text: &str) -> Option<String> {
    let cleaned = strip_ansi(text);
    let start = cleaned.find("https://")?;
    let rest = &cleaned[start..];
    let end = rest
        .char_indices()
        .find(|(_, character)| character.is_whitespace() || matches!(character, '\'' | '"' | '<' | '>' | ')' | ']'))
        .map_or(rest.len(), |(index, _)| index);
    let url = rest[..end].trim_end_matches(['.', ',', ';', ':']);
    (!url.is_empty()).then(|| url.to_owned())
}

/// A device code: `XXXX-XXXXX`, or the token after "code:".
pub fn find_code(text: &str) -> Option<String> {
    let cleaned = strip_ansi(text);
    for line in cleaned.lines() {
        let words: Vec<&str> = line.split_whitespace().collect();
        for word in &words {
            if let Some((left, right)) = word.split_once('-') {
                let ok = (4..=8).contains(&left.len())
                    && (4..=8).contains(&right.len())
                    && left.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
                    && right.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit());
                if ok {
                    return Some((*word).to_owned());
                }
            }
        }
        let lower = line.to_ascii_lowercase();
        if let Some(at) = lower.find("code:") {
            let token = line[at + 5..].trim().split_whitespace().next().unwrap_or("");
            let token = token.trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != '-');
            if (6..=20).contains(&token.len())
                && token.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '-')
            {
                return Some(token.to_owned());
            }
        }
    }
    None
}

/// A line asking to paste a code back into the CLI.
pub fn find_prompt(text: &str) -> Option<String> {
    let cleaned = strip_ansi(text);
    cleaned
        .lines()
        .map(str::trim)
        .find(|line| {
            let lower = line.to_ascii_lowercase();
            (lower.contains("paste") || lower.contains("enter"))
                && (lower.contains("code") || lower.contains("token"))
                && (line.ends_with(':') || line.ends_with('>'))
        })
        .map(str::to_owned)
}

/// Milliseconds until an "expires in N minutes" line, if present.
pub fn parse_expiry(text: &str) -> Option<u64> {
    let cleaned = strip_ansi(text);
    let lower = cleaned.to_ascii_lowercase();
    let at = lower.find("expires in ").or_else(|| lower.find("expire in "))?;
    let rest = &lower[at..];
    let rest = rest.split_once("in ").map_or(rest, |(_, rest)| rest);
    let mut parts = rest.split_whitespace();
    let amount: u64 = parts.next()?.parse().ok()?;
    let unit = parts.next()?.trim_end_matches('s');
    let factor = if unit.starts_with("hour") {
        3_600_000
    } else if unit.starts_with("min") {
        60_000
    } else {
        1_000
    };
    Some(amount * factor)
}

/// Link, code, prompt and expiry a CLI's output shows (readLoginOutput).
pub fn read_login_output(text: &str, started_at: u64) -> Value {
    let mut out = json!({});
    if let Some(url) = find_url(text) {
        out["url"] = Value::String(url);
    }
    if let Some(code) = find_code(text) {
        out["code"] = Value::String(code);
    }
    if let Some(prompt) = find_prompt(text) {
        out["prompt"] = Value::String(prompt);
    }
    if let Some(expiry) = parse_expiry(text) {
        out["expiresAt"] = Value::from(started_at + expiry);
    }
    out
}

/// The long-lived token `claude setup-token` prints.
pub fn read_claude_token(text: &str) -> Option<String> {
    let cleaned = strip_ansi(text);
    let start = cleaned.find(CLAUDE_TOKEN_PREFIX)?;
    let rest = &cleaned[start..];
    let tail: String = rest
        .chars()
        .take_while(|character| character.is_ascii_alphanumeric() || *character == '-' || *character == '_')
        .collect();
    let (_, secret) = tail.split_once('-')?;
    (secret.len() >= 20).then(|| tail.clone())
}

/// Whether a state is one the card knows.
pub fn is_login_state(state: &str) -> bool {
    STATES.contains(&state)
}

/// Whether a login is still running.
pub fn is_live_state(state: &str) -> bool {
    state == "starting" || state == "waiting"
}

/// Whether a link that came back may finish this login.
pub fn can_finish(state: &str, has_relay: bool) -> bool {
    is_live_state(state) && has_relay
}

/// Deadline of a login started at `started_at`.
pub fn timeout_deadline(started_at: u64) -> u64 {
    started_at + LOGIN_TIMEOUT_MS
}

/// Whether a login has outlived its deadline.
pub fn is_timed_out(started_at: u64, now_ms: u64) -> bool {
    now_ms >= timeout_deadline(started_at)
}

/// Last lines of output, cleaned and joined, capped in length (lastLines).
pub fn last_lines(output: &str, count: usize, max_chars: usize) -> String {
    let cleaned = strip_ansi(output);
    let lines: Vec<&str> = cleaned.lines().map(str::trim).filter(|line| !line.is_empty()).collect();
    let start = lines.len().saturating_sub(count);
    lines[start..].join(" ").chars().take(max_chars).collect()
}

/// Output capped to the last MAX_OUTPUT characters.
pub fn capped_output(output: &str) -> String {
    let chars: Vec<char> = output.chars().collect();
    if chars.len() <= MAX_OUTPUT { output.to_owned() } else { chars[chars.len() - MAX_OUTPUT..].iter().collect() }
}

/// A shell argument, quoted only when it has to be.
pub fn shell_quote(argument: &str) -> String {
    if !argument.is_empty()
        && argument.chars().all(|character| character.is_ascii_alphanumeric() || "_./=:-".contains(character))
    {
        argument.to_owned()
    } else {
        format!("'{}'", argument.replace('\'', "'\\''"))
    }
}

/// The command under a pseudo-terminal where `script` exists (withPty).
pub fn with_pty(command: &str, args: &[String], pty: bool, platform: &str) -> Value {
    if !pty || platform == "win32" {
        return json!({"command": command, "args": args});
    }
    let line = std::iter::once(command.to_owned())
        .chain(args.iter().cloned())
        .map(|argument| shell_quote(&argument))
        .collect::<Vec<_>>()
        .join(" ");
    if platform == "linux" {
        json!({"command": "script", "args": ["-qfec", line, "/dev/null"]})
    } else {
        let mut all = vec!["-q".to_owned(), "/dev/null".to_owned(), command.to_owned()];
        all.extend_from_slice(args);
        json!({"command": "script", "args": all})
    }
}

/// Whether this platform catches links through the `BROWSER` script.
pub fn catches_links(platform: &str) -> bool {
    platform != "win32"
}

/// Whether a line is a page link the run's file carries.
pub fn is_link_line(line: &str) -> bool {
    let trimmed = line.trim();
    trimmed.starts_with("https://") && trimmed.len() > "https://".len()
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(state: &str, has_relay: bool) -> Vec<(&'static str, String)> {
    vec![
        ("state", state.to_owned()),
        ("timeout", format!("{} min", LOGIN_TIMEOUT_MS / 60_000)),
        ("relay", if has_relay { "yes" } else { "no" }.to_owned()),
        ("platforms", count_label(2)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ansi_and_links() {
        assert_eq!(strip_ansi("\u{1b}[31mred\u{1b}[0m"), "red");
        assert_eq!(strip_ansi("\u{1b}]8;;https://x\u{7}link"), "link");
        assert_eq!(find_url("open https://example.com/device)."), Some("https://example.com/device".to_owned()));
        assert_eq!(find_url("no link"), None);
        assert!(is_link_line("https://x"));
        assert!(!is_link_line("http://x"));
        assert!(catches_links("linux"));
        assert!(!catches_links("win32"));
    }

    #[test]
    fn codes_and_prompts() {
        assert_eq!(find_code("Enter code: ABCD-EFGHI"), Some("ABCD-EFGHI".to_owned()));
        assert_eq!(find_code("code: X1Y2Z3"), Some("X1Y2Z3".to_owned()));
        assert_eq!(find_code("nothing"), None);
        assert!(find_prompt("Paste the code here:").is_some());
        assert!(find_prompt("enter token >").is_some());
        assert!(find_prompt("hello").is_none());
        assert_eq!(parse_expiry("code expires in 15 minutes"), Some(900_000));
        assert_eq!(parse_expiry("expires in 30 seconds"), Some(30_000));
        assert_eq!(parse_expiry("expires in 2 hours"), Some(7_200_000));
        assert_eq!(parse_expiry("no expiry"), None);
    }

    #[test]
    fn output_reading() {
        let out = read_login_output("open https://x/device code: ABCD-EFGHI\nexpires in 10 minutes", 1_000);
        assert_eq!(out["url"], "https://x/device");
        assert_eq!(out["code"], "ABCD-EFGHI");
        assert_eq!(out["expiresAt"], 601_000);
        let token = read_claude_token("token sk-ant-oat01-abcdefghijklmnopqrstuvwxyz end");
        assert_eq!(token.as_deref(), Some("sk-ant-oat01-abcdefghijklmnopqrstuvwxyz"));
        assert!(read_claude_token("no token").is_none());
    }

    #[test]
    fn states_and_commands() {
        assert_eq!(LOGIN_TIMEOUT_MS, 1_200_000);
        assert_eq!(URLS_POLL_MS, 300);
        assert_eq!(MAX_OUTPUT, 20_000);
        assert_eq!(STATES.len(), 4);
        assert!(is_login_state("waiting"));
        assert!(!is_login_state("other"));
        assert!(is_live_state("starting"));
        assert!(!is_live_state("done"));
        assert!(can_finish("waiting", true));
        assert!(!can_finish("waiting", false));
        assert_eq!(timeout_deadline(100), 1_200_100);
        assert!(is_timed_out(1_200_100, 1_200_100));
        let args = vec!["a b".to_owned()];
        let plain = with_pty("claude", &args, false, "linux");
        assert_eq!(plain["command"], "claude");
        let linux = with_pty("claude", &args, true, "linux");
        assert_eq!(linux["command"], "script");
        let windows = with_pty("claude", &args, true, "win32");
        assert_eq!(windows["command"], "claude");
        assert_eq!(shell_quote("a b"), "'a b'");
        assert_eq!(shell_quote("a/b"), "a/b");
        assert_eq!(last_lines("\u{1b}[31ma\u{1b}[0m\nb\nc", 2, 10), "b c");
        assert_eq!(capped_output("abc"), "abc");
        assert_eq!(count_label(1500), "1.5K");
        assert_eq!(summary("waiting", true).len(), 4);
    }
}
