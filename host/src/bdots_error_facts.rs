#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `lib/errors.ts` (Apache 2.0): a failure read by what the apps can do about it.
//!
//! A failure as the apps hold it (its status and code, its words and values, or none at all with no network). The proxy's
//! answers while the server restarts, is down or too slow (Caddy's 502, 503 and 504; Cloudflare's 520 to 527 and 530),
//! whose own errors carry a code of theirs. The category an automatic review hold names, when the apps know it. The
//! "Continuar" refusals that say why. Where an email change's refusal shows. What to keep of a failed send, when sending
//! the same text again can't work, and when the message waits for the connection instead of failing. A recording worth
//! sending again by itself. No answer at all, a session ended, a thing gone. A reply whose agent reads pictures as text
//! only through its connection. The one thing to do about a failed run (another key, model or account) for someone who
//! can, and its screen. A failed run's stored text, when it can stand as its reason and isn't a bare code.
//!
//! Only `botInsights` uses this.

use serde_json::{Value, json};

/// The proxy's answers while the server restarts, is down or too slow.
pub const UNREACHABLE_STATUSES: &[i64] = &[502, 503, 504, 520, 521, 522, 523, 524, 525, 526, 527, 530];

/// "Continuar" refused: these say why (anything else is a plain "couldn't continue").
pub const CONTINUE_ERRORS: &[&str] = &["run.not_continuable", "run.agent_busy", "run.continue_forbidden"];

/// The categories an automatic review hold may name.
pub const REVIEW_FLAGGED: &[&str] = &["phishing_impersonation", "account_takeover", "fraud", "illegal_content"];

/// The reason an automatic review hold carries.
pub const REVIEW_REASON: &str = "review";

/// A reply whose agent reads pictures as text only through its connection.
pub const FILES_TEXT_ONLY: &str = "run.files_text_only";

/// Failures another key fixes: one missing, revoked, unreadable or another provider's, and a provider without credit or access.
pub const KEY_FAILURES: &[&str] = &[
    "run.missing_credential",
    "run.credential_revoked",
    "run.credential_unreadable",
    "run.credential_wrong_provider",
    "run.provider_account",
    "run.provider_no_credit",
    "run.provider_invalid_key",
    "run.provider_no_access",
];

/// Failures another model fixes: one gone, a text-only connection, and a model that wrote no words when asked.
pub const CHANGE_MODEL_FAILURES: &[&str] = &[
    "run.model_unlisted",
    "run.provider_model_unavailable",
    "run.files_text_only",
    "run.empty_reply",
    "run.empty_reply_limit",
];

/// The screen of "Who thinks" a model or account fix opens on.
pub const FIX_BRAIN_SCREEN: &[(&str, &str)] = &[("changeModel", "model"), ("changeAccount", "switch")];

/// A failure, as the apps hold it: its answer or no network at all, its code and words, and its values.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Failure {
    pub status: i64,
    pub code: String,
    pub message: String,
    pub params: Value,
    pub network: bool,
}

/// A failure's code, when it has one.
pub fn error_code(failure: Option<&Failure>) -> Option<&str> {
    failure.map(|failure| failure.code.as_str()).filter(|code| !code.is_empty())
}

/// No answer from the server itself, only from the proxy in front of it: it may be back in a moment.
pub fn server_unreachable(failure: &Failure) -> bool {
    !failure.network
        && UNREACHABLE_STATUSES.contains(&failure.status)
        && failure.code == format!("http_{}", failure.status)
}

/// The category a `review.<category>` reason names, when the apps know it.
pub fn review_flagged_of(reason: &str) -> Option<&'static str> {
    REVIEW_FLAGGED.iter().copied().find(|category| format!("{REVIEW_REASON}.{category}") == reason)
}

/// A "Continuar" refusal that says why.
pub fn continue_error(code: &str) -> bool {
    CONTINUE_ERRORS.contains(&code)
}

/// Where an email change's refusal shows: under the address, under the code, a code just sent (no refusal), or on its own.
pub fn email_change_refusal(failure: Option<&Failure>) -> Option<&'static str> {
    let code = error_code(failure)?;
    if code == "reauth.code_wait" {
        return Some("wait");
    }
    if matches!(code, "email.same" | "email.held" | "email.taken") {
        return Some("address");
    }
    Some(if code.starts_with("reauth.code") { "code" } else { "other" })
}

/// What to keep of a failed send, to say why on its row later: the server's refusal, or nothing for any other failure.
pub fn send_failure_of(failure: &Failure) -> Option<Failure> {
    if failure.network { None } else { Some(failure.clone()) }
}

/// Sending the same text again can't work: it has to change first.
pub fn send_needs_edit(failure: Option<&Failure>) -> bool {
    failure.is_some_and(|failure| failure.code == "message.too_long")
}

/// A message that failed to go out with no answer at all, or only the proxy's while the server restarts: it waits.
pub fn send_waits(failure: Option<&Failure>) -> bool {
    failure.is_some_and(|failure| failure.network || server_unreachable(failure))
}

/// A recording the server failed to take on its side, worth sending again by itself in a moment.
pub fn voice_send_retries(failure: &Failure) -> bool {
    !failure.network && (failure.status == 408 || failure.status >= 500 || failure.code == "rate_limited")
}

/// No answer from the server: none at all, or only the proxy's while it restarts or is down.
pub fn no_answer(failure: &Failure) -> bool {
    failure.network || server_unreachable(failure)
}

/// A session's sign-in ended.
pub fn session_ended(failure: &Failure) -> bool {
    !failure.network && failure.status == 401
}

/// The thing asked for is gone.
pub fn is_gone(failure: &Failure) -> bool {
    !failure.network && (failure.status == 404 || failure.status == 410)
}

/// The code of a reply whose agent opened a picture or PDF its AI reads as text only through its connection.
pub fn files_text_only_of(meta: &Value) -> Option<&'static str> {
    if meta.get("filesTextOnly").and_then(Value::as_bool) == Some(true) { Some(FILES_TEXT_ONLY) } else { None }
}

/// The one thing to do about a failed run, for someone who can; none when nothing fixes it or it's someone else's to do.
pub fn failed_run_fix(code: Option<&str>, keys: bool, admin: bool, owner: bool) -> Option<&'static str> {
    let code = code?;
    if CHANGE_MODEL_FAILURES.contains(&code) {
        return if admin || owner { Some("changeModel") } else { None };
    }
    if code == "run.account_missing" {
        return if admin || owner { Some("changeAccount") } else { None };
    }
    if KEY_FAILURES.contains(&code) && keys { Some("useKey") } else { None }
}

/// The screen of "Who thinks" a model or account fix opens on.
pub fn fix_screen(fix: &str) -> Option<&'static str> {
    FIX_BRAIN_SCREEN.iter().find(|(name, _)| *name == fix).map(|(_, screen)| *screen)
}

/// Whether a text is a bare code (`unsupported`, `not_allowed`), which says nothing to a person.
fn looks_like_code(text: &str) -> bool {
    let text = text.trim();
    let mut chars = text.chars();
    let first = chars.next();
    if !first.is_some_and(|ch| ch.is_ascii_lowercase()) {
        return false;
    }
    let mut after_separator = false;
    for ch in chars {
        if ch.is_ascii_lowercase() || ch.is_ascii_digit() {
            after_separator = false;
        } else if ch == '_' || ch == '.' {
            if after_separator {
                return false;
            }
            after_separator = true;
        } else {
            return false;
        }
    }
    !after_separator
}

/// A failed run's stored text when it can stand as its reason; none for a bare code or nothing.
pub fn run_error_words(error: Option<&str>) -> Option<String> {
    let error = error?.trim();
    if error.is_empty() || looks_like_code(error) { None } else { Some(error.to_owned()) }
}

/// The state the card reads.
pub fn view() -> Value {
    let unreachable = Failure { status: 503, code: "http_503".to_owned(), ..Failure::default() };
    let refused = Failure {
        status: 422,
        code: "message.too_long".to_owned(),
        message: "too long".to_owned(),
        ..Failure::default()
    };
    let offline = Failure { code: "".to_owned(), network: true, ..Failure::default() };
    let ended = Failure { status: 401, code: "auth.expired".to_owned(), ..Failure::default() };
    let gone = Failure { status: 404, code: "http_404".to_owned(), ..Failure::default() };
    json!({
        "headline": format!("{} unreachable · {} key failures", UNREACHABLE_STATUSES.len(), KEY_FAILURES.len()),
        "tone": "accent",
        "icon": "exclamationmark.triangle",
        "unreachable": UNREACHABLE_STATUSES,
        "continueErrors": CONTINUE_ERRORS,
        "fixScreen": FIX_BRAIN_SCREEN.iter().map(|(fix, screen)| json!([fix, screen])).collect::<Vec<_>>(),
        "proxy": { "unreachable": server_unreachable(&unreachable), "refused": server_unreachable(&refused) },
        "code": { "unreachable": error_code(Some(&unreachable)), "none": error_code(None) },
        "flagged": {
            "fraud": review_flagged_of("review.fraud"),
            "other": review_flagged_of("review.other"),
            "ended": review_flagged_of("ended"),
        },
        "canContinue": {
            "busy": continue_error("run.agent_busy"),
            "other": continue_error("run.failed"),
        },
        "email": {
            "address": email_change_refusal(Some(&Failure { code: "email.taken".to_owned(), ..Failure::default() })),
            "code": email_change_refusal(Some(&Failure { code: "reauth.code_invalid".to_owned(), ..Failure::default() })),
            "wait": email_change_refusal(Some(&Failure { code: "reauth.code_wait".to_owned(), ..Failure::default() })),
            "other": email_change_refusal(Some(&Failure { code: "nope".to_owned(), ..Failure::default() })),
            "none": email_change_refusal(None),
        },
        "send": {
            "kept": send_failure_of(&refused).map(|failure| failure.code),
            "offline": send_failure_of(&offline),
            "edit": send_needs_edit(Some(&refused)),
            "waits": send_waits(Some(&offline)),
            "waitsProxy": send_waits(Some(&unreachable)),
            "fails": send_waits(Some(&refused)),
        },
        "voice": { "retry": voice_send_retries(&Failure { status: 503, ..Failure::default() }), "limit": voice_send_retries(&Failure { status: 429, code: "rate_limited".to_owned(), ..Failure::default() }), "refused": voice_send_retries(&refused) },
        "answer": { "offline": no_answer(&offline), "proxy": no_answer(&unreachable), "refused": no_answer(&refused) },
        "session": { "ended": session_ended(&ended), "gone": is_gone(&gone) },
        "textOnly": {
            "yes": files_text_only_of(&json!({ "filesTextOnly": true })),
            "no": files_text_only_of(&json!({})),
        },
        "fix": {
            "model": failed_run_fix(Some("run.empty_reply"), false, true, false),
            "modelOther": failed_run_fix(Some("run.empty_reply"), false, false, false),
            "account": failed_run_fix(Some("run.account_missing"), false, false, true),
            "key": failed_run_fix(Some("run.credential_revoked"), true, false, false),
            "keyOther": failed_run_fix(Some("run.credential_revoked"), false, false, false),
            "none": failed_run_fix(None, true, true, true),
        },
        "words": {
            "reason": run_error_words(Some("The provider refused the request.")),
            "code": run_error_words(Some("unsupported")),
            "dotted": run_error_words(Some("run.stuck")),
            "none": run_error_words(None),
        },
        "line": format!("{} · {}", CONTINUE_ERRORS.len(), KEY_FAILURES.len()),
        "summary": [
            { "key": "unreachable", "value": UNREACHABLE_STATUSES.len().to_string() },
            { "key": "keys", "value": KEY_FAILURES.len().to_string() },
            { "key": "models", "value": CHANGE_MODEL_FAILURES.len().to_string() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_proxy_and_the_codes() {
        // only the proxy's own answer, with its own code, is unreachable
        let proxy = Failure { status: 503, code: "http_503".to_owned(), ..Failure::default() };
        assert!(server_unreachable(&proxy));
        assert!(!server_unreachable(&Failure { status: 503, code: "storage.full".to_owned(), ..Failure::default() }));
        assert!(!server_unreachable(&Failure { status: 500, code: "http_500".to_owned(), ..Failure::default() }));
        assert!(UNREACHABLE_STATUSES.contains(&530));
        assert_eq!(error_code(Some(&proxy)), Some("http_503"));
        assert_eq!(error_code(None), None);
        assert_eq!(error_code(Some(&Failure::default())), None);
        // a review hold's category
        assert_eq!(review_flagged_of("review.fraud"), Some("fraud"));
        assert_eq!(review_flagged_of("review.account_takeover"), Some("account_takeover"));
        assert_eq!(review_flagged_of("review.other"), None);
        assert_eq!(review_flagged_of("ended"), None);
        // the continue refusals that say why
        assert!(continue_error("run.agent_busy"));
        assert!(!continue_error("run.failed"));
        // where an email change's refusal shows
        assert_eq!(
            email_change_refusal(Some(&Failure { code: "email.taken".to_owned(), ..Failure::default() })),
            Some("address")
        );
        assert_eq!(
            email_change_refusal(Some(&Failure { code: "reauth.code_invalid".to_owned(), ..Failure::default() })),
            Some("code")
        );
        assert_eq!(
            email_change_refusal(Some(&Failure { code: "reauth.code_wait".to_owned(), ..Failure::default() })),
            Some("wait")
        );
        assert_eq!(
            email_change_refusal(Some(&Failure { code: "nope".to_owned(), ..Failure::default() })),
            Some("other")
        );
        assert_eq!(email_change_refusal(None), None);
    }

    #[test]
    fn the_sends_and_the_runs() {
        let refused = Failure { status: 422, code: "message.too_long".to_owned(), ..Failure::default() };
        let offline = Failure { network: true, ..Failure::default() };
        let proxy = Failure { status: 503, code: "http_503".to_owned(), ..Failure::default() };
        // what to keep of a failed send
        assert_eq!(send_failure_of(&refused).map(|failure| failure.code), Some("message.too_long".to_owned()));
        assert_eq!(send_failure_of(&offline), None);
        assert!(send_needs_edit(Some(&refused)));
        assert!(!send_needs_edit(None));
        // a message waits for the connection only when no server refused it
        assert!(send_waits(Some(&offline)));
        assert!(send_waits(Some(&proxy)));
        assert!(!send_waits(Some(&refused)));
        assert!(!send_waits(None));
        // a recording worth sending again
        assert!(voice_send_retries(&Failure { status: 503, ..Failure::default() }));
        assert!(voice_send_retries(&Failure { status: 408, ..Failure::default() }));
        assert!(voice_send_retries(&Failure { status: 429, code: "rate_limited".to_owned(), ..Failure::default() }));
        assert!(!voice_send_retries(&refused));
        assert!(!voice_send_retries(&offline));
        // no answer, an ended session, a thing gone
        assert!(no_answer(&offline));
        assert!(no_answer(&proxy));
        assert!(!no_answer(&refused));
        assert!(session_ended(&Failure { status: 401, ..Failure::default() }));
        assert!(!session_ended(&offline));
        assert!(is_gone(&Failure { status: 404, ..Failure::default() }));
        assert!(is_gone(&Failure { status: 410, ..Failure::default() }));
        assert!(!is_gone(&Failure { status: 500, ..Failure::default() }));
        // a text-only connection
        assert_eq!(files_text_only_of(&json!({ "filesTextOnly": true })), Some(FILES_TEXT_ONLY));
        assert_eq!(files_text_only_of(&json!({ "filesTextOnly": false })), None);
        assert_eq!(files_text_only_of(&json!({})), None);
        // the one thing to do about a failed run
        assert_eq!(failed_run_fix(Some("run.empty_reply"), false, true, false), Some("changeModel"));
        assert_eq!(failed_run_fix(Some("run.empty_reply"), false, false, false), None);
        assert_eq!(failed_run_fix(Some("run.account_missing"), false, false, true), Some("changeAccount"));
        assert_eq!(failed_run_fix(Some("run.credential_revoked"), true, false, false), Some("useKey"));
        assert_eq!(failed_run_fix(Some("run.credential_revoked"), false, false, false), None);
        assert_eq!(failed_run_fix(None, true, true, true), None);
        assert_eq!(fix_screen("changeAccount"), Some("switch"));
        // a failed run's stored text
        assert_eq!(
            run_error_words(Some("The provider refused the request.")).as_deref(),
            Some("The provider refused the request.")
        );
        assert_eq!(run_error_words(Some("unsupported")), None);
        assert_eq!(run_error_words(Some("run.stuck")), None);
        assert_eq!(run_error_words(Some(" not_allowed ")), None);
        assert_eq!(run_error_words(Some("")), None);
        assert_eq!(run_error_words(None), None);
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["unreachable"].as_array().unwrap().len(), 12);
        assert_eq!(state["proxy"]["unreachable"], true);
        assert_eq!(state["proxy"]["refused"], false);
        assert_eq!(state["code"]["unreachable"], "http_503");
        assert_eq!(state["code"]["none"], null);
        assert_eq!(state["flagged"]["fraud"], "fraud");
        assert_eq!(state["flagged"]["ended"], null);
        assert_eq!(state["canContinue"]["busy"], true);
        assert_eq!(state["email"]["address"], "address");
        assert_eq!(state["email"]["none"], null);
        assert_eq!(state["send"]["kept"], "message.too_long");
        assert_eq!(state["send"]["offline"], null);
        assert_eq!(state["send"]["waitsProxy"], true);
        assert_eq!(state["voice"]["limit"], true);
        assert_eq!(state["answer"]["proxy"], true);
        assert_eq!(state["session"]["ended"], true);
        assert_eq!(state["textOnly"]["yes"], "run.files_text_only");
        assert_eq!(state["fix"]["model"], "changeModel");
        assert_eq!(state["fix"]["none"], null);
        assert_eq!(state["words"]["code"], null);
        assert_eq!(state["words"]["dotted"], null);
        assert_eq!(state["summary"][2]["key"], "models");
    }
}
