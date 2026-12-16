#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's `apps/desktop/src/main/core/services/push.ts`
//! (Apache 2.0): which phones hear a notice and what each one says, the retry ladder, the queue's
//! rules and the collapse id. Only `botInsights` calls this.

use serde_json::{Value, json};

/// Waits before the 2nd, 3rd and 4th try.
pub const RETRY_MS: [u64; 3] = [5_000, 20_000, 60_000];

/// A notice is dropped this long after it was queued.
pub const GIVE_UP_MS: u64 = 2 * 60_000;

/// One request's time limit.
pub const REQUEST_TIMEOUT_MS: u64 = 15_000;

/// A relay that refused the computer is left alone this long.
pub const REFUSED_WAIT_MS: u64 = 60 * 60_000;

/// Notices remembered as sent.
pub const SEEN_MAX: usize = 2_000;

/// Most notices waiting at once.
pub const QUEUE_MAX: usize = 200;

/// Longest push title.
pub const TITLE_MAX: usize = 100;

/// Longest push body.
pub const TEXT_MAX: usize = 240;

/// Most messages in one request.
pub const MESSAGES_MAX: usize = 10;

/// Longest collapse id.
pub const COLLAPSE_MAX: usize = 64;

/// The kinds a phone may want.
pub const KINDS: [&str; 4] = ["finished", "needs-you", "failed", "routine"];

/// Whether a kind is one the push service knows.
pub fn kind_ok(kind: &str) -> bool {
    KINDS.contains(&kind)
}

/// What a notice says on a phone: the bot's words with previews on, else only who and what.
pub fn push_text(kind: &str, bot_name: &str, title: &str, text: &str, previews: bool) -> Value {
    let name = if bot_name.trim().is_empty() { "AppuBot" } else { bot_name.trim() };
    if !previews {
        let what = match kind {
            "needs-you" => "needs you",
            "failed" => "couldn't finish",
            _ => "finished",
        };
        return json!({"body": crate::bdots_agent_input::clip(&format!("{name} {what}"), TEXT_MAX)});
    }
    let fallback = if kind == "failed" { "Couldn't finish" } else { "Done" };
    let title = if title.trim().is_empty() { name } else { title.trim() };
    let body = if text.trim().is_empty() { fallback } else { text.trim() };
    json!({
        "title": crate::bdots_agent_input::clip(&squeeze(title), TITLE_MAX),
        "body": crate::bdots_agent_input::clip(&squeeze(body), TEXT_MAX),
    })
}

/// Text with its whitespace squeezed to single spaces.
pub fn squeeze(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// A phone that may hear a notice.
pub fn wants(kinds: &[String], kind: &str, push_off: bool) -> bool {
    !push_off && kinds.iter().any(|wanted| wanted == kind)
}

/// The collapse id of a chat: its safe characters, at most 64.
pub fn collapse_of(thread_id: &str) -> String {
    thread_id.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-').take(COLLAPSE_MAX).collect()
}

/// Whether the computer's "Phone notifications" is on and the phone wants this kind.
pub fn should_push(mobile_on: bool, registered: bool, push_off: bool, kinds: &[String], kind: &str) -> bool {
    mobile_on && registered && wants(kinds, kind, push_off)
}

/// A message for one phone.
pub fn push_message(
    token: &str,
    platform: &str,
    device_id: &str,
    notice: &Value,
    previews: bool,
    thread_id: Option<&str>,
) -> Value {
    let kind = notice["kind"].as_str().unwrap_or("finished");
    let text = push_text(
        kind,
        notice["botName"].as_str().unwrap_or(""),
        notice["title"].as_str().unwrap_or(""),
        notice["text"].as_str().unwrap_or(""),
        previews,
    );
    let mut message = json!({
        "token": token,
        "platform": platform,
        "body": text["body"],
        "data": {
            "nid": notice["nid"].as_str().unwrap_or(""),
            "kind": kind,
            "deviceId": device_id,
        },
    });
    if let Some(title) = text.get("title") {
        message["title"] = title.clone();
    }
    if let Some(thread) = thread_id.filter(|thread| !thread.is_empty()) {
        message["collapse"] = Value::String(collapse_of(thread));
        message["data"]["threadId"] = Value::String(thread.to_owned());
    }
    if let Some(bot) = notice["botId"].as_str().filter(|bot| !bot.is_empty()) {
        message["data"]["botId"] = Value::String(bot.to_owned());
    }
    message
}

/// The queue slot of a notice: one per phone and chat, so a newer word replaces a waiting one.
pub fn slot_of(device_id: &str, thread_id: Option<&str>, nid: &str) -> String {
    format!("{device_id}:{}", thread_id.filter(|thread| !thread.is_empty()).unwrap_or(nid))
}

/// The seen key of a notice for a phone.
pub fn seen_key(nid: &str, device_id: &str) -> String {
    format!("{nid}:{device_id}")
}

/// The wait before a try, once it failed this many times.
pub fn retry_wait(tries: u64) -> Option<u64> {
    let index = usize::try_from(tries.checked_sub(1)?).ok()?;
    RETRY_MS.get(index).copied()
}

/// Whether a failed try may happen again before the notice's deadline.
pub fn may_retry(tries: u64, now: u64, until: u64, after_ms: u64) -> Option<u64> {
    let wait = after_ms.max(retry_wait(tries)?);
    if now.saturating_add(wait) > until { None } else { Some(wait) }
}

/// How many notices a queue keeps after a new one.
pub fn queue_len(len: usize) -> usize {
    len.min(QUEUE_MAX)
}

/// Whether a queue has room.
pub fn queue_has_room(len: usize) -> bool {
    len < QUEUE_MAX
}

/// The seen set's size after remembering one: trimmed to half when it passes the cap.
pub fn seen_len(len: usize) -> usize {
    if len > SEEN_MAX { SEEN_MAX / 2 } else { len }
}

/// The status a relay answer means for the batch.
pub fn answer_action(status: u16, error: Option<&str>) -> &'static str {
    match status {
        200 => "settle",
        429 | 401 => "retry",
        403 => "hold",
        400 | 413 => "fail",
        status if status >= 500 => {
            if matches!(error, Some("push_disabled" | "push_unavailable")) {
                "hold"
            } else {
                "retry"
            }
        }
        _ => "fail",
    }
}

/// How long a refused relay is left alone.
pub fn held_for(retry_after_ms: u64) -> u64 {
    if retry_after_ms > 0 { retry_after_ms } else { REFUSED_WAIT_MS }
}

/// What one phone's result does to its notice.
pub fn result_action(status: Option<&str>) -> &'static str {
    match status {
        Some("sent") => "sent",
        Some("drop") => "drop",
        Some("retry") => "retry",
        _ => "failed",
    }
}

/// Whether a queued notice is still for a live phone.
pub fn is_live(device_id: &str, token: &str, devices: &[(String, String, bool)]) -> bool {
    devices.iter().any(|(id, saved, off)| id == device_id && saved == token && !off)
}

/// Whether a queued notice is past its deadline.
pub fn is_late(until: u64, now: u64) -> bool {
    until <= now
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(devices: usize, queue: usize, held: bool) -> Vec<(&'static str, String)> {
    vec![
        ("devices", count_label(devices)),
        ("queue", count_label(queue)),
        ("max", count_label(QUEUE_MAX)),
        ("state", if held { "held" } else { "sending" }.to_owned()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds_and_text() {
        assert_eq!(RETRY_MS, [5_000, 20_000, 60_000]);
        assert_eq!(GIVE_UP_MS, 120_000);
        assert_eq!(REFUSED_WAIT_MS, 3_600_000);
        assert_eq!(KINDS.len(), 4);
        assert!(kind_ok("needs-you"));
        assert!(!kind_ok("other"));
        let quiet = push_text("needs-you", "Mochi", "x", "y", false);
        assert_eq!(quiet["body"], "Mochi needs you");
        assert!(quiet.get("title").is_none());
        let failed = push_text("failed", "", "", "", false);
        assert_eq!(failed["body"], "AppuBot couldn't finish");
        let preview = push_text("finished", "Mochi", "  Sales  report ", "  All  done ", true);
        assert_eq!(preview["title"], "Sales report");
        assert_eq!(preview["body"], "All done");
        let bland = push_text("failed", "Mochi", "", "", true);
        assert_eq!(bland["title"], "Mochi");
        assert_eq!(bland["body"], "Couldn't finish");
        assert_eq!(push_text("finished", "Mochi", "", "", true)["body"], "Done");
        assert_eq!(squeeze("  a   b "), "a b");
        assert_eq!(
            push_text("finished", "M", &"t".repeat(200), "", true)["title"].as_str().unwrap().chars().count(),
            TITLE_MAX
        );
    }

    #[test]
    fn targets() {
        assert!(should_push(true, true, false, &["finished".to_owned()], "finished"));
        assert!(!should_push(false, true, false, &["finished".to_owned()], "finished"));
        assert!(!should_push(true, false, false, &["finished".to_owned()], "finished"));
        assert!(!should_push(true, true, true, &["finished".to_owned()], "finished"));
        assert!(!should_push(true, true, false, &["failed".to_owned()], "finished"));
        assert!(wants(&[], "finished", false) == false);
        assert_eq!(collapse_of("th_1-abc!!"), "th_1-abc");
        assert_eq!(collapse_of(&"a".repeat(80)).len(), COLLAPSE_MAX);
        let notice = json!({"nid": "ntf_1", "kind": "finished", "botName": "Mochi", "botId": "b1", "title": "Report", "text": "Ready"});
        let message = push_message("tok", "ios", "dev1", &notice, true, Some("th1"));
        assert_eq!(message["title"], "Report");
        assert_eq!(message["collapse"], "th1");
        assert_eq!(message["data"]["threadId"], "th1");
        assert_eq!(message["data"]["botId"], "b1");
        let quiet = push_message("tok", "android", "dev1", &notice, false, None);
        assert!(quiet.get("title").is_none());
        assert!(quiet.get("collapse").is_none());
        assert_eq!(slot_of("dev1", None, "ntf_1"), "dev1:ntf_1");
        assert_eq!(slot_of("dev1", Some("th1"), "ntf_1"), "dev1:th1");
        assert_eq!(seen_key("ntf_1", "dev1"), "ntf_1:dev1");
    }

    #[test]
    fn retries_and_queue() {
        assert_eq!(retry_wait(1), Some(5_000));
        assert_eq!(retry_wait(2), Some(20_000));
        assert_eq!(retry_wait(3), Some(60_000));
        assert_eq!(retry_wait(4), None);
        assert_eq!(retry_wait(0), None);
        assert_eq!(may_retry(1, 0, 120_000, 0), Some(5_000));
        assert_eq!(may_retry(1, 118_000, 120_000, 0), None);
        assert_eq!(may_retry(4, 0, 120_000, 0), None);
        assert_eq!(may_retry(1, 0, 120_000, 30_000), Some(30_000));
        assert_eq!(queue_len(3), 3);
        assert_eq!(queue_len(201), QUEUE_MAX);
        assert!(queue_has_room(199));
        assert!(!queue_has_room(QUEUE_MAX));
        assert_eq!(seen_len(SEEN_MAX), SEEN_MAX);
        assert_eq!(seen_len(SEEN_MAX + 1), SEEN_MAX / 2);
    }

    #[test]
    fn answers() {
        assert_eq!(answer_action(200, None), "settle");
        assert_eq!(answer_action(429, None), "retry");
        assert_eq!(answer_action(401, None), "retry");
        assert_eq!(answer_action(403, None), "hold");
        assert_eq!(answer_action(500, None), "retry");
        assert_eq!(answer_action(503, Some("push_disabled")), "hold");
        assert_eq!(answer_action(503, Some("push_unavailable")), "hold");
        assert_eq!(answer_action(400, None), "fail");
        assert_eq!(answer_action(413, None), "fail");
        assert_eq!(held_for(0), REFUSED_WAIT_MS);
        assert_eq!(held_for(5_000), 5_000);
        assert_eq!(result_action(Some("sent")), "sent");
        assert_eq!(result_action(Some("drop")), "drop");
        assert_eq!(result_action(Some("retry")), "retry");
        assert_eq!(result_action(None), "failed");
        let devices = vec![("d1".to_owned(), "tok".to_owned(), false), ("d2".to_owned(), "tok2".to_owned(), true)];
        assert!(is_live("d1", "tok", &devices));
        assert!(!is_live("d2", "tok2", &devices));
        assert!(!is_live("d1", "other", &devices));
        assert!(is_late(10, 10));
        assert!(!is_late(11, 10));
        assert_eq!(count_label(1_500), "1.5K");
        assert_eq!(summary(1, 0, false).len(), 4);
    }
}
