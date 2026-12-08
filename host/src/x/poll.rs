//! What counts as a mention worth answering, and which post is newer than the last one judged.
//!
//! Everything here is a decision over values already in hand: the watermark compare, the handle
//! check, the reply check, the seven-day window, and which bot answers. No network, no store, so
//! the rules are pinned by unit tests with fixed JSON instead of a live account.

use serde_json::Value;

/// How old a mention may be and still get an answer. Older ones were given up on, often by the
/// person who wrote them, and the watermark moves past them either way.
pub(super) const KEEP_MS: i64 = 7 * 24 * 60 * 60 * 1000;

/// Whether `id` is a post id this host can keep and compare: X's ids are numerals.
pub(super) fn id_ok(id: &str) -> bool {
    (1..=25).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_digit())
}

/// An id without its leading zeros, as a number compares: more digits is a later post, and the same
/// count is a plain text compare. Comparing the numerals as text would put `9` after `10`.
fn rank(id: &str) -> (usize, &str) {
    let trimmed = id.trim_start_matches('0');
    (trimmed.len(), trimmed)
}

/// Whether `a` names a post made after `b`. X's ids grow with time.
pub(super) fn newer(a: &str, b: &str) -> bool {
    match (id_ok(a), id_ok(b)) {
        (true, true) => rank(a) > rank(b),
        // A watermark the account can no longer use is no watermark: every post is new.
        (true, false) => true,
        _ => false,
    }
}

/// Whether `text` names `handle` (`@name`, any case) as a whole name: `@codync` is not
/// `@codync_dev`, and an email's `@codync` is not a mention.
pub(super) fn mentions_handle(text: &str, handle: &str) -> bool {
    let handle = handle.trim().trim_start_matches('@');
    if handle.is_empty() || text.is_empty() {
        return false;
    }
    let needle = format!("@{}", handle.to_ascii_lowercase());
    let text = text.to_ascii_lowercase();
    let mut from = 0;
    while let Some(at) = text[from..].find(&needle) {
        let start = from + at;
        let end = start + needle.len();
        let before = text[..start].chars().next_back();
        let after = text[end..].chars().next();
        let edge = |c: Option<char>| c.is_none_or(|c| !c.is_alphanumeric() && c != '_');
        if edge(before) && edge(after) {
            return true;
        }
        from = end;
    }
    false
}

/// Whether the post answers another one. A mention that is not a reply is someone talking about
/// the account in the open; answering it would be a stranger's thread, not a conversation.
pub(super) fn is_reply(tweet: &Value) -> bool {
    tweet["referenced_tweets"]
        .as_array()
        .into_iter()
        .flatten()
        .any(|reference| reference["type"].as_str() == Some("replied_to"))
}

/// Whether this post is one to answer: the account is named in it, it answers another post, and the
/// account is not the author (its own replies name other people, not itself).
///
/// The mention is not always in `text`: a long post keeps its own words under `note_tweet`, and an
/// X Article's `text` is only a link to the piece, whose body (and mention) lives under `article`.
pub(super) fn is_ours(tweet: &Value, handle: &str, account_id: &str) -> bool {
    let author = tweet["author_id"].as_str().unwrap_or_default();
    !account_id.is_empty()
        && author != account_id
        && is_reply(tweet)
        && mentioned(tweet, handle)
}

/// Whether any part of the post names `handle`.
fn mentioned(tweet: &Value, handle: &str) -> bool {
    [
        tweet["text"].as_str(),
        tweet["note_tweet"]["text"].as_str(),
        tweet["article"]["plain_text"].as_str(),
        tweet["article"]["title"].as_str(),
    ]
    .into_iter()
    .flatten()
    .any(|text| mentions_handle(text, handle))
}

/// Whether a mention made at `created_at` is still worth answering at `now`. An unreadable time is
/// skipped: the host does not answer what it cannot place in time.
pub(super) fn recent(created_at: &str, now: i64) -> bool {
    let Ok(at) = chrono::DateTime::parse_from_rfc3339(created_at) else { return false };
    now.saturating_sub(at.timestamp_millis()) <= KEEP_MS
}

/// Has this post already been judged? The watermark is the newest judged post.
pub(super) fn already_judged(id: &str, since: Option<&str>) -> bool {
    since.is_some_and(|since| !newer(id, since))
}

/// Which bot answers this mention: the account's assigned bot, unless the post is the account's own
/// or no bot is assigned.
pub(super) fn answering_bot<'a>(bot_id: &'a str, author: &str, account_id: &str) -> Option<&'a str> {
    (!bot_id.is_empty() && author != account_id).then_some(bot_id)
}

/// The posts `payload` carries, oldest first: X answers newest first, and an answer to the oldest
/// unread mention is the one people are waiting on.
pub(super) fn ordered<'a>(payload: &'a Value) -> Vec<&'a Value> {
    let mut tweets: Vec<&Value> = payload["data"].as_array().into_iter().flatten().collect();
    tweets.sort_by(|a, b| {
        let (left, right) = (a["id"].as_str().unwrap_or_default(), b["id"].as_str().unwrap_or_default());
        if newer(left, right) {
            std::cmp::Ordering::Greater
        } else if newer(right, left) {
            std::cmp::Ordering::Less
        } else {
            std::cmp::Ordering::Equal
        }
    });
    tweets
}
