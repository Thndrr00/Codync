//! Whether each harness is signed in, as its own CLI tells it.

use super::{HARNESSES, Harness, on_path, which};
use crate::LockExt;
use serde_json::Value;
use std::sync::Mutex;
use std::time::Duration;

/// `CODYNC_AGENT_CHECKS=off`, the tests' disposable hosts: nothing runs the computer's agent CLIs to check on their
/// sign-in or usage, so a test never starts one on the user's own login.
pub fn agent_checks_off() -> bool {
    std::env::var("CODYNC_AGENT_CHECKS").is_ok_and(|value| value == "off")
}

/// How long to wait before asking a Google-backed agent again when the host opened without a
/// connection to Google (OpenBot `triage-18655`). Its saved sign-in can still work once the
/// connection is ready, and a first check must not leave Gemini at "Sign in with Google".
const SIGN_IN_RECHECK_DELAYS: [Duration; 3] =
    [Duration::from_secs(5), Duration::from_secs(10), Duration::from_secs(20)];

/// The wait before `attempt`'s recheck of `backend`'s saved sign-in, or `None` when the agent
/// should keep its current state. Only Google-backed agents that answered "signed out" recheck.
pub(crate) fn sign_in_recheck(backend: &str, attempt: usize, signed_in: Option<bool>) -> Option<Duration> {
    if !matches!(backend, "gemini" | "antigravity") || signed_in != Some(false) {
        return None;
    }
    SIGN_IN_RECHECK_DELAYS.get(attempt).copied()
}

/// Backends whose one delayed recheck of this host run was already used.
static RECHECKED: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// Whether this host run's first check of `backend` should schedule its delayed recheck. Only
/// once per process, so a person who is really signed out waits for it once, not on every look.
pub(crate) fn take_first_sign_in_recheck(backend: &str) -> bool {
    if !matches!(backend, "gemini" | "antigravity") {
        return false;
    }
    let mut checked = RECHECKED.locked();
    if checked.iter().any(|known| known == backend) {
        return false;
    }
    checked.push(backend.to_owned());
    true
}

/// `<bin> <args>`, judged by exit code and stdout.
#[derive(Clone, Copy)]
pub struct SignInCheck {
    pub args: &'static str,
    pub ok: fn(bool, &str) -> bool,
}

pub(super) fn exit_ok(success: bool, _: &str) -> bool {
    success
}

pub(super) fn claude_signed_in(_: bool, out: &str) -> bool {
    serde_json::from_str::<Value>(out).is_ok_and(|v| v["loggedIn"] == true)
}

pub(super) fn qoder_signed_in(_: bool, out: &str) -> bool {
    serde_json::from_str::<Value>(out).is_ok_and(|v| v["logged_in"] == true)
}

pub(super) fn says_logged_in(_: bool, out: &str) -> bool {
    let out = out.to_lowercase();
    out.contains("logged in") && !out.contains("not logged in")
}

/// ChatGPT refused the workspace selected for a Codex account (OpenBot `triage-16817`). The
/// person signs in again and picks their personal account or another workspace.
pub const WORKSPACE_NOT_ACCEPTED: &str = "ChatGPT did not accept the workspace that you selected. Sign in again and select your personal account or a different workspace.";

/// Whether `message` is ChatGPT's routing refusal for the selected workspace. Pure, tested.
pub fn workspace_not_accepted(message: &str) -> bool {
    let lower = message.to_ascii_lowercase();
    lower.contains("selected workspace missing from routing discovery")
        || (lower.contains("workspace") && lower.contains("not accept"))
}

/// Claude Code bills an `ANTHROPIC_API_KEY` from the environment or an apiKeyHelper in its settings
/// in place of the Claude plan; when that key is not valid it fails with the raw CLI text "Invalid
/// API key · Fix external API key", which does not say where the key is (OpenBot triage-17475).
/// The message names both places to remove it. Codync's own saved key is told to be replaced in
/// Settings elsewhere (`Reason::RefusedKey`), so this is only for a key Codync did not set.
pub const CLAUDE_EXTERNAL_API_KEY: &str = "Claude Code uses an Anthropic API key that is not valid, in place of your Claude plan. Remove the key from the Claude Code settings or the environment variables, then restart Codync.";

/// Whether `message` is Claude's "invalid api key · fix external api key" refusal. Pure, tested so
/// only that exact wording counts (a key Codync sets keeps its own "refused the saved API key" path).
pub fn claude_external_key_refused(message: &str) -> bool {
    let lower = message.to_ascii_lowercase();
    match lower.split_once('·') {
        Some((before, after)) => before.contains("invalid api key") && after.contains("fix external api key"),
        None => false,
    }
}

/// What the chat says for a Claude turn that failed on a key Codync did not set: which key it is and
/// where to remove it (triage-17475). `own_key` says Codync itself sets `ANTHROPIC_API_KEY` (a saved
/// key, a key account or a custom endpoint), whose refusal keeps its own text. Pure, tested.
pub fn claude_external_key_message(backend: &str, message: &str, own_key: bool) -> Option<&'static str> {
    (backend == "claude" && !own_key && claude_external_key_refused(message)).then_some(CLAUDE_EXTERNAL_API_KEY)
}

/// The sign-in page a CLI printed, when it is a plain https link on the provider's own domain.
/// OpenBot nightly `triage-15344`: on a Mac Claude's CLI can fail to open its page and then
/// only print the link, so the host opens it from the app, the way Codex's page is opened.
/// A link carrying a code, token or secret is never opened: this is not an OAuth client.
pub fn sign_in_page_available(backend: &str, output: &str) -> Option<String> {
    let domains: &[&str] = match backend {
        "claude" => &["claude.ai", "anthropic.com"],
        "codex" => &["chatgpt.com", "openai.com"],
        _ => return None,
    };
    output
        .split_whitespace()
        .filter_map(|word| {
            reqwest::Url::parse(word.trim_end_matches(|c: char| matches!(c, '.' | ',' | ')' | ']'))).ok()
        })
        .find(|url| {
            url.scheme() == "https"
                && domains.iter().any(|domain| on_domain(url.host_str(), domain))
                && !carries_secret(url)
        })
        .map(|url| url.into())
}

fn on_domain(host: Option<&str>, domain: &str) -> bool {
    host.is_some_and(|host| {
        host.eq_ignore_ascii_case(domain) || host.to_ascii_lowercase().ends_with(&format!(".{domain}"))
    })
}

fn carries_secret(url: &reqwest::Url) -> bool {
    url.query_pairs().any(|(name, _)| secret_name(&name)) || url.fragment().is_some_and(secret_name)
}

fn secret_name(name: &str) -> bool {
    const SECRET: &[&str] = &["token", "code", "secret", "key", "sig", "signature", "password", "session"];
    let name = name.to_ascii_lowercase().replace('_', "");
    SECRET.iter().any(|word| name.contains(word))
}

/// Last sign-in check per harness id; missing = can't tell.
static SIGNED_IN: Mutex<Vec<(String, bool)>> = Mutex::new(Vec::new());

pub fn signed_in(id: &str) -> Option<bool> {
    SIGNED_IN.locked().iter().find(|(h, _)| h == id).map(|(_, ok)| *ok)
}

/// A prompt was refused because the agent asked for auth. Only an agent whose new session does
/// not prove sign-in (`WorkBuddy`) can still report an account after that. Other agents' own
/// checks stand, so a setup terminal or saved keys can sign them in.
static PROMPT_REFUSED: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// The latest prompt for `id` was refused for auth. Stands until a prompt succeeds or the user signs in again.
/// An agent whose session proves sign-in is not recorded: its next check is the proof.
pub fn note_prompt_refused(id: &str) {
    if super::workbuddy::session_proves_sign_in(id) {
        return;
    }
    let mut refused = PROMPT_REFUSED.locked();
    if !refused.iter().any(|known| known == id) {
        refused.push(id.to_owned());
    }
}

pub fn clear_prompt_refused(id: &str) {
    PROMPT_REFUSED.locked().retain(|known| known != id);
}

/// An account check that says signed in loses to a prompt that was just refused for auth.
/// Other agents are unchanged: their check is what a finished terminal or saved keys report.
pub fn apply_prompt_refusal(id: &str, probe: Option<bool>) -> Option<bool> {
    if super::workbuddy::session_proves_sign_in(id) {
        return probe;
    }
    if probe == Some(true) && PROMPT_REFUSED.locked().iter().any(|known| known == id) { Some(false) } else { probe }
}

/// Records what a check found (`None`: can't tell).
pub fn set_signed_in(id: &str, state: Option<bool>) {
    let mut map = SIGNED_IN.locked();
    map.retain(|(h, _)| h != id);
    if let Some(ok) = state {
        map.push((id.to_owned(), ok));
    }
}

/// What the list shows when the agent's own CLI check applies: the live evidence (its report,
/// a session or a CLI check, all re-run on the last refresh) first, else its credential files —
/// recorded so the rest of the host agrees.
pub fn merged(id: &str, from_files: Option<bool>) -> Option<bool> {
    match signed_in(id) {
        Some(live) => Some(live),
        None => from_files.inspect(|&files| set_signed_in(id, Some(files))),
    }
}

/// What the list shows when the agent has no CLI check of its own: its credential files, read
/// just now, outrank a probe that is only as fresh as the last refresh; a probe result stands
/// when the files say nothing.
pub fn from_files_first(id: &str, from_files: Option<bool>) -> Option<bool> {
    match from_files {
        Some(files) => {
            set_signed_in(id, Some(files));
            Some(files)
        }
        None => signed_in(id),
    }
}

/// Re-checks every installed harness that can report its sign-in state.
pub async fn refresh_sign_in() {
    let installed = HARNESSES.iter().filter(|h| h.signed_in.is_some() && h.bins.iter().any(|b| on_path(b)));
    let results =
        futures::future::join_all(installed.map(|h| async move { (h.id, cli_signed_in(h, &[]).await) })).await;
    for (id, ok) in results {
        // A Mistral chat that was signed out when it opened cannot see a GitHub connection made
        // since; reopen it once rather than failing every message (OpenBot 0.70).
        if id == "vibe" && ok == Some(true) && signed_in(id) == Some(false) {
            super::mistral::note(super::mistral::ChatState { backend: id, connected: true, chat_open: true });
        }
        set_signed_in(id, ok);
    }
}

/// What `h`'s own CLI says about its sign-in, run with `env` (the keys its agent gets, so both
/// judge the same login). `None`: it has no such check, isn't installed or didn't answer.
pub async fn cli_signed_in(h: &Harness, env: &[(String, String)]) -> Option<bool> {
    if agent_checks_off() {
        return None;
    }
    let check = h.signed_in?;
    let bin = h.bins.iter().find_map(|b| which(b))?;
    let started = std::time::Instant::now();
    let run = tokio::process::Command::new(bin)
        .args(check.args.split_whitespace())
        .envs(env.iter().map(|(k, v)| (k, v)))
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .kill_on_drop(true)
        .output();
    let budget = if h.id == "claude" { super::claude::FALLBACK_AFTER } else { Duration::from_secs(15) };
    let (judged, answered) = match tokio::time::timeout(budget, run).await {
        Ok(Ok(out)) => {
            let text = String::from_utf8_lossy(&out.stdout);
            let answered = out.status.success() && !text.trim().is_empty();
            (Some((check.ok)(out.status.success(), &text)), answered)
        }
        Ok(Err(e)) => {
            tracing::info!(backend = h.id, error = %e, "sign-in check failed");
            (None, false)
        }
        Err(_) => (None, false),
    };
    let elapsed = started.elapsed();
    // A silent user copy is not a signed-out account: Claude's bundled copy answers within 20 s.
    if h.id == "claude"
        && super::claude::copy_fallback(elapsed, answered)
        && let Some(bundled) = super::claude::bundled()
    {
        if let Some(ok) = check_with(&bundled, &check, env, super::claude::BUNDLED_BUDGET).await {
            return Some(ok);
        }
    }
    judged
}

/// One bounded sign-in check against `bin`, used for the bundled copy when the user's was silent.
async fn check_with(
    bin: &std::path::Path,
    check: &SignInCheck,
    env: &[(String, String)],
    timeout: Duration,
) -> Option<bool> {
    let run = tokio::process::Command::new(bin)
        .args(check.args.split_whitespace())
        .envs(env.iter().map(|(k, v)| (k, v)))
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .kill_on_drop(true)
        .output();
    match tokio::time::timeout(timeout, run).await {
        Ok(Ok(out)) => Some((check.ok)(out.status.success(), &String::from_utf8_lossy(&out.stdout))),
        Ok(Err(e)) => {
            tracing::info!(error = %e, "bundled sign-in check failed");
            None
        }
        Err(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chatgpt_that_refuses_a_workspace_asks_for_a_new_sign_in_choice() {
        // OpenBot triage-16817: the raw routing text says nothing a person can do.
        for text in
            ["selected workspace missing from routing discovery", "ChatGPT: the workspace is not accepted for Codex"]
        {
            assert!(workspace_not_accepted(text), "{text}");
        }
        assert!(!workspace_not_accepted("workspace files are fine"));
        assert!(!workspace_not_accepted("selected model missing"));
        assert!(WORKSPACE_NOT_ACCEPTED.contains("Sign in again"));
        assert!(WORKSPACE_NOT_ACCEPTED.contains("personal account"));
        assert!(!WORKSPACE_NOT_ACCEPTED.contains("routing discovery"));
    }

    #[test]
    fn a_refused_external_claude_key_says_where_to_remove_it() {
        // triage-17475: the raw CLI text says nothing about where the key is.
        assert!(claude_external_key_refused("Invalid API key · Fix external API key"));
        assert!(claude_external_key_refused("api error: Invalid API key · Please Fix external API key"));
        assert!(!claude_external_key_refused("Invalid API key · Please run /login"), "a plain sign-out");
        assert!(!claude_external_key_refused("Fix external API key"), "no refusal before the dot");
        assert!(!claude_external_key_refused("credit balance too low"));
        assert!(CLAUDE_EXTERNAL_API_KEY.contains("Claude Code settings"));
        assert!(CLAUDE_EXTERNAL_API_KEY.contains("environment variables"));
        assert!(CLAUDE_EXTERNAL_API_KEY.contains("restart"));
    }

    #[test]
    fn a_google_agent_that_looks_signed_out_is_checked_again_after_a_short_wait() {
        // OpenBot triage-18655: the saved Google sign-in may work once the connection is ready.
        assert_eq!(sign_in_recheck("gemini", 0, Some(false)), Some(Duration::from_secs(5)));
        assert_eq!(sign_in_recheck("antigravity", 1, Some(false)), Some(Duration::from_secs(10)));
        assert_eq!(sign_in_recheck("gemini", 2, Some(false)), Some(Duration::from_secs(20)));
        assert_eq!(sign_in_recheck("gemini", 3, Some(false)), None, "three looks are enough");
        assert_eq!(sign_in_recheck("gemini", 0, Some(true)), None, "a working sign-in needs no recheck");
        assert_eq!(sign_in_recheck("gemini", 0, None), None, "a check that can't tell stays as it is");
        assert_eq!(sign_in_recheck("claude", 0, Some(false)), None, "only Google's sign-in rechecks");
    }

    #[test]
    fn a_refused_prompt_outranks_an_account_that_still_looks_signed_in() {
        let id = "workbuddy";
        clear_prompt_refused(id);
        assert_eq!(apply_prompt_refusal(id, Some(true)), Some(true));
        note_prompt_refused(id);
        assert_eq!(apply_prompt_refusal(id, Some(true)), Some(false), "an account object is not a working login");
        assert_eq!(apply_prompt_refusal(id, Some(false)), Some(false));
        assert_eq!(apply_prompt_refusal(id, None), None);
        clear_prompt_refused(id);
        assert_eq!(apply_prompt_refusal(id, Some(true)), Some(true));
    }

    #[test]
    fn only_a_plain_sign_in_page_from_the_provider_is_opened() {
        let out = "Opening https://claude.ai/login?state=abc in your browser. Try https://evil.test/signin";
        assert_eq!(sign_in_page_available("claude", out).as_deref(), Some("https://claude.ai/login?state=abc"));
        assert_eq!(
            sign_in_page_available("claude", "Open https://console.anthropic.com/oauth/authorize, then continue")
                .as_deref(),
            Some("https://console.anthropic.com/oauth/authorize")
        );
        assert_eq!(
            sign_in_page_available("codex", "Visit https://chatgpt.com/codex/login").as_deref(),
            Some("https://chatgpt.com/codex/login")
        );
        for refused in [
            "Open http://claude.ai/login",
            "Open https://claude.ai/login#token=one-time",
            "Open https://claude.ai/login?access_token=secret",
            "Open https://evil.test/login",
            "Open file:///etc/passwd",
            "nothing here",
        ] {
            assert_eq!(sign_in_page_available("claude", refused), None, "{refused}");
        }
        assert_eq!(sign_in_page_available("gemini", "Open https://claude.ai/login"), None);
    }

    #[test]
    fn another_agents_sign_in_check_is_not_held_back() {
        let id = "qwen";
        clear_prompt_refused(id);
        note_prompt_refused(id);
        assert_eq!(apply_prompt_refusal(id, Some(true)), Some(true), "a setup terminal or saved keys can sign it in");
        assert_eq!(apply_prompt_refusal(id, None), None);
    }
}
