//! The X connector's decisions, pinned without a network: what counts as a mention worth answering,
//! what the reply looks like, what the sign-in params say, and what the vault and the kept rows
//! remember.

use super::*;
use crate::LockExt as _;
use crate::store::Store;
use serde_json::{Value, json};

const HANDLE: &str = "codync";
const ME: &str = "7";
const ASKER: &str = "42";

fn at_ms(text: &str) -> i64 {
    chrono::DateTime::parse_from_rfc3339(text).expect("a time").timestamp_millis()
}

/// A mention of the account that answers another post, which is the shape that gets answered.
fn mention(id: &str) -> Value {
    json!({
        "id": id,
        "author_id": ASKER,
        "text": format!("@{HANDLE} how does the queue work?"),
        "created_at": "2026-12-08T09:00:00.000Z",
        "conversation_id": "90",
        "referenced_tweets": [{"type": "replied_to", "id": "90"}],
    })
}

fn post(text: &str) -> message::Post {
    message::Post {
        author_name: "Ada Lovelace".into(),
        handle: "ada".into(),
        time: "2026-12-08T09:00:00.000Z".into(),
        url: "https://x.com/ada/status/100".into(),
        text: text.into(),
        article: String::new(),
        media: Vec::new(),
    }
}

// MARK: the watermark

#[test]
fn only_numerals_are_post_ids() {
    assert!(poll::id_ok("18446744073709551615"));
    assert!(!poll::id_ok(""), "an empty id is no id");
    assert!(!poll::id_ok("12a"), "X's ids are numerals");
    assert!(!poll::id_ok("12345678901234567890123456"), "beyond any id X sends");
}

#[test]
fn a_longer_numeral_is_a_later_post() {
    assert!(poll::newer("10", "9"), "text order would put 9 last");
    assert!(poll::newer("1000000000000000001", "1000000000000000000"));
    assert!(!poll::newer("9", "10"));
    assert!(!poll::newer("100", "100"), "the same post is not newer");
    assert!(poll::newer("100", "not-an-id"), "an unusable watermark lets everything through");
    assert!(!poll::newer("not-an-id", "100"), "an unusable id is never newer");
}

#[test]
fn a_judged_post_is_not_judged_again() {
    assert!(poll::already_judged("100", Some("110")));
    assert!(poll::already_judged("110", Some("110")));
    assert!(!poll::already_judged("111", Some("110")));
    assert!(!poll::already_judged("100", None), "nothing judged yet");
}

// MARK: what counts as a mention

#[test]
fn a_handle_is_a_whole_name() {
    assert!(poll::mentions_handle("hey @codync, look", HANDLE));
    assert!(poll::mentions_handle("@CoDync look", HANDLE));
    assert!(poll::mentions_handle("@codync", "@codync"));
    assert!(poll::mentions_handle("(@codync)", HANDLE), "punctuation closes a name");
    assert!(!poll::mentions_handle("@codync_dev look", HANDLE), "a longer handle is another account");
    assert!(!poll::mentions_handle("me@codync.example", HANDLE), "an email is not a mention");
    assert!(!poll::mentions_handle("nothing here", HANDLE));
    assert!(!poll::mentions_handle("@codync hi", ""), "an account with no handle answers nothing");
}

#[test]
fn a_post_is_a_reply_when_it_names_the_post_it_answers() {
    assert!(poll::is_reply(&mention("100")));
    let mut quoted = mention("100");
    quoted["referenced_tweets"] = json!([{"type": "quoted", "id": "90"}]);
    assert!(!poll::is_reply(&quoted), "quoting is not answering");
    assert!(!poll::is_reply(&json!({"id": "100"})), "a post with no references is not a reply");
}

#[test]
fn only_a_reply_that_names_the_account_is_answered() {
    assert!(poll::is_ours(&mention("100"), HANDLE, ME));
    let mut own = mention("100");
    own["author_id"] = ME.into();
    assert!(!poll::is_ours(&own, HANDLE, ME), "the account's own post is not a mention of itself");
    let mut open = mention("100");
    open["referenced_tweets"] = json!([]);
    assert!(!poll::is_ours(&open, HANDLE, ME), "a post in the open is a thread, not a conversation");
    let mut other = mention("100");
    other["text"] = "hello there".into();
    assert!(!poll::is_ours(&other, HANDLE, ME), "a reply that does not name the account is not ours");
}

#[test]
fn a_long_post_is_judged_by_its_whole_body() {
    // A long post's mention is often in its body, not in the shortened text X sends beside it.
    let mut long = mention("100");
    long["text"] = "A long thought about the queue and how it retries, cut here…".into();
    long["note_tweet"] = json!({"text": "A long thought about the queue, asking @codync for the retry policy."});
    assert!(poll::is_ours(&long, HANDLE, ME));
}

#[test]
fn the_bot_is_asked_with_a_long_posts_own_body() {
    let mut long = post("cut here…");
    long.article = "the whole thought, with the question at the end".into();
    assert_eq!(long.body(), "the whole thought, with the question at the end");
    let mut plain = post("short");
    plain.article = "   ".into();
    assert_eq!(plain.body(), "short");
}

#[test]
fn a_mention_older_than_a_week_is_not_answered() {
    let now = at_ms("2026-12-08T09:00:00Z");
    assert!(poll::recent("2026-12-08T08:59:00Z", now));
    assert!(poll::recent("2026-12-01T09:00:00Z", now), "exactly seven days is still inside the window");
    assert!(!poll::recent("2026-12-01T08:59:59Z", now));
    assert!(!poll::recent("whenever", now), "a time the host cannot read is not answered");
}

#[test]
fn the_assigned_bot_answers_and_nothing_answers_for_the_account_itself() {
    assert_eq!(poll::answering_bot("bot-1", ASKER, ME), Some("bot-1"));
    assert_eq!(poll::answering_bot("bot-1", ME, ME), None, "the account does not answer itself");
    assert_eq!(poll::answering_bot("", ASKER, ME), None, "no bot assigned, no answer");
}

#[test]
fn mentions_are_answered_oldest_first() {
    let payload = json!({"data": [{"id": "103"}, {"id": "101"}, {"id": "102"}]});
    let ids: Vec<&str> = poll::ordered(&payload).iter().map(|tweet| tweet["id"].as_str().unwrap()).collect();
    assert_eq!(ids, ["101", "102", "103"]);
    assert!(poll::ordered(&json!({})).is_empty());
}

// MARK: the reply

#[test]
fn the_bot_is_asked_with_the_person_and_what_they_wrote() {
    let asked = message::prompt("Ada Lovelace", "@ada", "how does the queue work?");
    assert!(asked.contains("Ada Lovelace (@ada) mentioned you on X:"));
    assert!(asked.contains("how does the queue work?"));
    assert!(asked.contains("X reply rule"), "the answer posted here is the answer the person gets");
    assert!(message::prompt("", "@ada", "").contains("@ada mentioned you on X:"));
    assert!(message::prompt("", "", "").starts_with("Someone mentioned you on X:"));
    assert!(message::prompt("Ada", "@ada", "  ").contains("the post has no text of its own"));
}

#[test]
fn the_answer_comes_first_and_every_post_line_is_quoted() {
    let replied = message::reply("It works in rounds.", &[post("line one\nline two")], 0);
    assert!(replied.starts_with("It works in rounds."));
    assert!(replied.contains("The post I answer on X:"));
    assert!(replied.contains("> line one\n> line two"));
    assert!(replied.contains("Ada Lovelace (@ada) · 08 Dec 2026, 09:00 UTC"));
}

#[test]
fn the_posts_before_and_after_keep_their_headings() {
    // Short on purpose: the whole reply must fit one post, or the clip would cut a heading.
    let mut first = post("first");
    first.author_name = "A".into();
    first.handle = "a".into();
    first.time = String::new();
    first.url = String::new();
    let mut next = post("last");
    next.author_name = "A".into();
    next.handle = "a".into();
    next.time = String::new();
    next.url = String::new();
    let replied = message::reply("Done.", &[first, post("the answer's own"), next], 1);
    assert!(replied.contains("Earlier in the conversation:"));
    assert!(replied.contains("> first"));
    assert!(replied.contains("The post I answer on X:"));
    assert!(replied.contains("> the answer's own"));
    assert!(replied.contains("The author continues:"));
    assert!(replied.contains("> last"));
    // The answered post is the one the reader already has: its link appears once, at the end.
    assert!(replied.ends_with("Link to the post: https://x.com/ada/status/100"));
}

#[test]
fn the_posts_around_the_answer_keep_their_own_links() {
    let mut earlier = post("before");
    earlier.handle = "a".into();
    earlier.author_name = "A".into();
    earlier.time = String::new();
    earlier.url = "https://x.com/ada/status/99".into();
    let replied = message::reply("Yes.", &[earlier, post("now")], 1);
    assert!(replied.contains("> before"));
    assert!(replied.contains("https://x.com/ada/status/99"), "an earlier post keeps its link");
    assert!(replied.chars().count() <= client::MAX_TEXT);
}

#[test]
fn an_empty_answer_still_says_something() {
    assert!(message::reply("   ", &[post("hi")], 0).starts_with("Read this post from X."));
}

#[test]
fn the_post_link_is_last_and_never_cut() {
    let long = "x".repeat(2000);
    let mut chosen = post(&long);
    chosen.time = String::new();
    let replied = message::reply("An answer.", &[chosen], 0);
    assert!(replied.chars().count() <= client::MAX_TEXT, "one post's allowance");
    assert!(replied.ends_with("Link to the post: https://x.com/ada/status/100"));
    assert!(replied.contains('…'), "the cut is marked");
}

#[test]
fn a_post_with_no_link_leaves_no_link_line() {
    let mut plain = post("hello");
    plain.url = String::new();
    let replied = message::reply("An answer.", &[plain], 0);
    assert!(!replied.contains("Link to the post:"));
    assert!(replied.chars().count() <= client::MAX_TEXT);
}

#[test]
fn an_article_and_its_images_are_shown_under_their_own_lines() {
    let mut long_form = post("short preview");
    long_form.article = "the whole body".into();
    long_form.media = vec!["https://pbs.twimg.com/media/b.jpg".into()];
    let replied = message::reply("An answer.", &[long_form], 0);
    assert!(replied.contains("Article:\n> the whole body"));
    assert!(!replied.contains("> short preview"), "the truncated preview is not shown beside the body");
    assert!(replied.contains("Pictures: https://pbs.twimg.com/media/b.jpg"));
}

#[test]
fn an_x_article_is_read_off_its_own_fields() {
    // A long post keeps its body under `note_tweet`, which wins over everything else.
    let noted = json!({"text": "cut here…", "note_tweet": {"text": "the whole thought"}});
    assert_eq!(worker::article_body(&noted), "the whole thought");
    // An X Article's `text` is a link to it; the body is elsewhere.
    let article = json!({"text": "https://t.co/abc", "article": {"title": "On queues", "plain_text": "A long read."}});
    assert_eq!(worker::article_body(&article), "On queues\n\nA long read.");
    assert_eq!(worker::article_body(&json!({"article": {"plain_text": "A long read."}})), "A long read.");
    assert_eq!(worker::article_body(&json!({"text": "just words"})), "");
    assert_eq!(worker::article_body(&json!({"note_tweet": {"text": "  "}})), "");
}

// MARK: what X said went wrong

#[test]
fn a_refusal_is_one_bounded_line() {
    assert_eq!(client::detail(&json!({"detail": "Unauthorized"})), "Unauthorized");
    assert_eq!(client::detail(&json!({"title": "Not Found"})), "Not Found");
    assert_eq!(client::detail(&json!({"error": "bad token"})), "bad token");
    assert_eq!(client::detail(&json!({})), "refused");
    assert_eq!(client::detail(&json!({"detail": "y".repeat(400)})).chars().count(), 200);
}

// MARK: the sign-in

#[test]
fn the_verifier_and_challenge_are_a_pair() {
    let first = oauth::pkce().expect("a pair");
    let second = oauth::pkce().expect("a pair");
    assert_eq!(first.verifier.len(), 43, "32 bytes, base64 without padding");
    assert_ne!(first.verifier, second.verifier);
    assert_ne!(first.challenge, second.challenge);
    assert_eq!(first.challenge.len(), 43);
}

#[test]
fn the_authorize_page_asks_for_the_four_scopes() {
    let ep = client::Endpoint::x();
    let url = oauth::authorize_url(&ep, "the-client", "http://127.0.0.1:8080/callback", "st ate", "ch/allenge");
    assert!(url.starts_with("https://x.com/i/oauth2/authorize?response_type=code"));
    assert!(url.contains("client_id=the-client"));
    assert!(url.contains("redirect_uri=http%3A%2F%2F127.0.0.1%3A8080%2Fcallback"));
    assert!(url.contains("tweet.read%20tweet.write%20users.read%20offline.access"));
    assert!(url.contains("state=st%20ate"), "a state with a space stays one value");
    assert!(url.contains("code_challenge=ch%2Fallenge&code_challenge_method=S256"));
}

#[test]
fn the_callback_is_read_only_from_the_callback_path() {
    assert_eq!(oauth::callback_query("GET /callback?code=abc&state=xyz HTTP/1.1"), "code=abc&state=xyz");
    assert_eq!(oauth::callback_query("GET /callback HTTP/1.1"), "");
    assert_eq!(oauth::callback_query("GET /other?code=abc HTTP/1.1"), "", "another page is not the callback");
    assert_eq!(oauth::callback_query("garbage"), "");
}

#[test]
fn the_query_is_decoded() {
    let pairs = oauth::params("code=a%20b&state=x+y&empty=&flag");
    assert_eq!(pairs[0], (String::from("code"), String::from("a b")));
    assert_eq!(pairs[1], (String::from("state"), String::from("x y")));
    assert_eq!(pairs[2], (String::from("empty"), String::new()));
    assert_eq!(pairs[3], (String::from("flag"), String::new()));
}

#[test]
fn a_code_from_another_request_is_refused() {
    let pairs = oauth::params("code=abc&state=the-one");
    assert!(oauth::ensure_state(&pairs, "the-one").is_ok());
    assert!(oauth::ensure_state(&pairs, "another").is_err());
    assert!(oauth::ensure_state(&oauth::params("code=abc"), "the-one").is_err(), "no state at all");
}

// MARK: the account in the vault

fn vault_store() -> Store {
    let store = Store::open(std::path::Path::new(":memory:")).expect("store");
    *store.secret_key.locked() = Some(zeroize::Zeroizing::new(vec![7; 32]));
    store
}

fn account() -> Account {
    Account {
        generation: "g1".into(),
        user_id: "18446744073709551615".into(),
        handle: HANDLE.into(),
        client_id: "the-client".into(),
        access_token: "access".into(),
        refresh_token: "refresh".into(),
        expires_at: 1_900_000_000_000,
        bot_id: "bot-1".into(),
    }
}

#[test]
fn the_account_round_trips_through_the_vault_and_leaves_no_plain_token_behind() {
    let store = vault_store();
    save(&store, &account()).expect("saved");
    let raw = store.kv_read(SLOT).expect("read").expect("a record");
    assert!(!raw.contains("\"refresh_token\":"), "the account is sealed, not stored as JSON");
    let loaded = load(&store).expect("load").expect("an account");
    assert_eq!(loaded.user_id, "18446744073709551615");
    assert_eq!(loaded.handle, HANDLE);
    assert_eq!(loaded.bot_id, "bot-1");
    assert_eq!(loaded.refresh_token, "refresh");
    assert_eq!(configuration_state(&store), "configured");
}

#[test]
fn disconnecting_forgets_the_account_and_its_watermark() {
    let store = vault_store();
    save(&store, &account()).expect("saved");
    store.kv_set(SINCE_KEY, "110").expect("watermark");
    store.kv_set(STATE_KEY, "ok").expect("state");
    clear(&store).expect("cleared");
    assert!(load(&store).expect("load").is_none());
    assert_eq!(store.kv_read(SINCE_KEY).expect("read"), None);
    assert_eq!(store.kv_read(STATE_KEY).expect("read"), None);
    assert_eq!(configuration_state(&store), "notConfigured");
}

// MARK: the kept mentions

fn mention_row<'a>(id: &'a str, text: &'a str, at: i64) -> history::Incoming<'a> {
    history::Incoming { id, sender: "@ada", name: "Ada Lovelace", conversation: "90", text, at }
}

#[test]
fn a_post_seen_twice_is_kept_once() {
    let store = crate::store::tests::temp_store();
    assert!(history::remember(&store, &mention_row("100", "first", 1_000)).expect("remembered"));
    assert!(!history::remember(&store, &mention_row("100", "first", 1_000)).expect("remembered"));
    let rows = history::search(&store, &[], 0, i64::MAX, 10).expect("search");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["chat"], "x:90");
    assert_eq!(rows[0]["from"], "@ada");
}

#[test]
fn an_answered_post_is_not_answered_again() {
    let store = crate::store::tests::temp_store();
    history::remember(&store, &mention_row("100", "hello", 1_000)).expect("remembered");
    assert!(!history::answered(&store, "100").expect("answered"));
    history::mark_answered(&store, "100").expect("answered");
    assert!(history::answered(&store, "100").expect("answered"));
    assert!(!history::answered(&store, "101").expect("answered"), "another post is its own post");
    assert!(!history::answered(&store, "").expect("answered"));
}

#[test]
fn the_kept_mentions_are_searched_by_word_and_window() {
    let store = crate::store::tests::temp_store();
    history::remember(&store, &mention_row("100", "the queue is FIFO", 1_000)).expect("remembered");
    history::remember(&store, &mention_row("101", "the queue retries", 2_000)).expect("remembered");
    history::remember(&store, &mention_row("102", "something else", 3_000)).expect("remembered");
    let queue = history::search(&store, &["queue".into()], 0, i64::MAX, 10).expect("search");
    assert_eq!(queue.len(), 2);
    assert_eq!(queue[0]["text"], "the queue retries", "newest first");
    let window = history::search(&store, &["queue".into()], 1_500, i64::MAX, 10).expect("search");
    assert_eq!(window.len(), 1);
    // A word's own `%` is stripped, not turned into a wildcard of its own.
    let written = history::search(&store, &["que%ue".into()], 0, i64::MAX, 10).expect("search");
    assert_eq!(written.len(), 2, "the word is matched as text");
    assert!(history::search(&store, &["nothing".into()], 0, i64::MAX, 10).expect("search").is_empty());
    assert_eq!(history::search(&store, &[], 0, i64::MAX, 1).expect("search").len(), 1, "the limit holds");
}

#[test]
fn disconnecting_deletes_the_kept_mentions() {
    let store = crate::store::tests::temp_store();
    history::remember(&store, &mention_row("100", "hello", 1_000)).expect("remembered");
    history::forget(&store).expect("forgotten");
    assert!(history::search(&store, &[], 0, i64::MAX, 10).expect("search").is_empty());
}

// MARK: the poller's own state

#[test]
fn the_poller_reports_its_state_before_and_after_a_pass() {
    let store = crate::store::tests::temp_store();
    assert_eq!(worker::starting(&store), "starting");
    set_state(&store, "ok");
    assert_eq!(worker::starting(&store), "ok");
    set_state(&store, "error: X refused");
    assert_eq!(worker::starting(&store), "error: X refused");
}

#[test]
fn the_status_names_the_account_without_its_tokens() {
    let dir = std::env::temp_dir().join(format!("codync-x-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    let store = Store::open(std::path::Path::new(":memory:")).expect("store");
    let identity = crate::remote::identity::Identity::load_or_create(&dir).expect("identity");
    let hub = crate::hub::Hub::new(store, "x-test".into(), identity, "t".into(), 0);
    *hub.store.secret_key.locked() = Some(zeroize::Zeroizing::new(vec![7; 32]));
    let empty = status(&hub, &hub.store);
    assert_eq!(empty["configured"], false);
    assert_eq!(empty["handle"], Value::Null);
    save(&hub.store, &account()).expect("saved");
    hub.store.kv_set(SINCE_KEY, "110").expect("watermark");
    let shown = status(&hub, &hub.store);
    assert_eq!(shown["configured"], true);
    assert_eq!(shown["handle"], format!("@{HANDLE}"));
    assert_eq!(shown["accountId"], "18446744073709551615");
    assert_eq!(shown["sinceId"], "110");
    assert!(!shown.to_string().contains("refresh"), "no token reaches a client");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_rate_limit_waits_for_its_reset_but_never_past_the_cap() {
    let ep = client::Endpoint::x();
    let now = 1_800_000_000_000;
    let limited = client::Limited { reset: Some(1_800_000_060) };
    assert_eq!(worker::rate_limit_wait(&limited, &ep, now), std::time::Duration::from_secs(60));
    let later = client::Limited { reset: Some(1_800_000_060) };
    assert_eq!(worker::rate_limit_wait(&later, &ep, now + 59_000), std::time::Duration::from_secs(1));
    let far = client::Limited { reset: Some(1_800_009_000) };
    assert_eq!(worker::rate_limit_wait(&far, &ep, now), ep.max_wait, "one pass holds the line at most 15 min");
    assert_eq!(worker::rate_limit_wait(&client::Limited { reset: None }, &ep, now), ep.retry);
}

// MARK: posting an answer

/// The token is read again right before the reply is posted, because a mention that waited on its
/// bot can outlive the account the poll started with. A sign-in or a new agent assignment replaces
/// the account in that window, and the batch's unexpired token belongs to the old one.
#[tokio::test]
async fn a_token_for_an_account_that_was_replaced_is_not_used() {
    let store = vault_store();
    let started_with = account();
    save(&store, &started_with).expect("saved");
    // Same account, still unexpired: the token it already holds is the right one.
    assert_eq!(access(&store, &client::Endpoint::x(), &started_with).await.expect("access"), "access");

    let mut replaced = started_with.clone();
    replaced.generation = "g2".into();
    save(&store, &replaced).expect("replaced");
    let error = access(&store, &client::Endpoint::x(), &started_with).await.expect_err("the old account is gone");
    assert!(
        error.to_string().contains("changed before this answer was posted"),
        "the reply is refused, not posted from the old account: {error}"
    );

    // Signed out altogether: there is no token to post with.
    clear(&store).expect("cleared");
    let error = access(&store, &client::Endpoint::x(), &replaced).await.expect_err("nothing is connected");
    assert!(error.to_string().contains("no longer connected"), "{error}");
}
