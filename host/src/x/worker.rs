//! The poller: the one account's mentions, judged once each, handed to its bot, and answered on X.
//!
//! One loop. It renews the token when it is near its expiry, asks for mentions newer than the
//! watermark, and for each one that is a reply naming the account, recent and not yet answered, it
//! keeps the post, hands it to the assigned bot the way a typed message is handed over, waits for
//! that turn's final answer, and posts the answer back as a reply. A rate limit is waited out on the
//! reset X named.
//!
//! One mention is handled at a time: the answer belongs to the post it answers, and posting is the
//! call X limits hardest.

use super::client::{self, Endpoint};
use super::history::{self, Incoming};
use super::message::{self, Post};
use super::{Account, Arc, Hub, SINCE_KEY, STATE_KEY, access, load, poll, set_state};
use anyhow::Result;
use serde_json::Value;
use std::time::Duration;
use tokio::sync::broadcast::error::RecvError;

pub(super) async fn run(hub: Arc<Hub>, ep: Endpoint) {
    loop {
        let wait = match tick(&hub, &ep).await {
            Ok(wait) => wait,
            Err(error) => {
                set_state(&hub.store, &format!("error: {}", one_line(&error)));
                tracing::warn!(error = format!("{error:#}"), "X needs attention");
                ep.retry
            }
        };
        tokio::time::sleep(wait).await;
    }
}

/// One pass. Answers how long to wait before the next one.
async fn tick(hub: &Arc<Hub>, ep: &Endpoint) -> Result<Duration> {
    let Some(account) = load(&hub.store)? else {
        set_state(&hub.store, "notConfigured");
        return Ok(ep.poll_every);
    };
    let token = access(&hub.store, ep, &account).await?;
    let mut since = hub.store.kv_read(SINCE_KEY)?;
    let payload = match client::mentions(ep, &token, &account.user_id, since.as_deref()).await {
        Ok(payload) => payload,
        Err(error) => {
            // X's own window is a wait, not a failure: the next poll goes out when it reopens.
            let Some(limited) = error.downcast_ref::<client::Limited>() else { return Err(error) };
            let wait = rate_limit_wait(limited, ep, crate::store::now_ms());
            set_state(&hub.store, &format!("rate limited for {}s", wait.as_secs()));
            return Ok(wait);
        }
    };
    set_state(&hub.store, "ok");
    let now = crate::store::now_ms();
    for tweet in poll::ordered(&payload) {
        let Some(id) = tweet["id"].as_str().filter(|id| poll::id_ok(id)) else { continue };
        // Judged before: by the watermark, or by the row a previous run kept.
        if poll::already_judged(id, since.as_deref()) {
            continue;
        }
        // A skip is judged too: the watermark moves past it so it is never asked for again.
        let ours = poll::is_ours(tweet, &account.handle, &account.user_id)
            && poll::recent(tweet["created_at"].as_str().unwrap_or_default(), now);
        if ours
            && !history::answered(&hub.store, id)?
            && let Err(error) = answer(hub, ep, &account, &payload, tweet, now).await
        {
            // The mention is judged anyway: a broken post must not become a loop.
            tracing::warn!(error = format!("{error:#}"), post = id, "an X mention was not answered");
        }
        // Written per post, not once at the end: one mention can wait ten minutes for its bot, and
        // a batch that long must not lose everything it already judged if the host stops.
        hub.store.kv_set(SINCE_KEY, id)?;
        since = Some(id.to_owned());
    }
    Ok(ep.poll_every)
}

/// Hands one mention to its bot and posts the answer back as a reply to it.
async fn answer(
    hub: &Arc<Hub>,
    ep: &Endpoint,
    account: &Account,
    payload: &Value,
    tweet: &Value,
    now: i64,
) -> Result<()> {
    let id = tweet["id"].as_str().unwrap_or_default();
    let author = tweet["author_id"].as_str().unwrap_or_default();
    let Some(bot_id) = poll::answering_bot(&account.bot_id, author, &account.user_id) else { return Ok(()) };
    let posts = conversation(payload, tweet, &account.handle);
    let post = posts.first().cloned().unwrap_or_default();
    let sender = if post.handle.is_empty() { "@unknown".to_owned() } else { format!("@{}", post.handle) };
    history::remember(
        &hub.store,
        &Incoming {
            id,
            sender: &sender,
            name: post.author_name.trim(),
            conversation: tweet["conversation_id"].as_str().unwrap_or_default(),
            text: post.body(),
            at: now,
        },
    )?;
    let Some(answer) = deliver(hub, ep, bot_id, &format!("x-{id}"), &post).await? else { return Ok(()) };
    let text = message::reply(&answer, &posts, 0);
    // The token is read again here: a mention that waited on its bot can outlive the one the poll
    // started with.
    let token = access(&hub.store, ep, account).await?;
    client::post_reply(ep, &token, &text, id).await?;
    history::mark_answered(&hub.store, id)?;
    Ok(())
}

/// Hands the mention to the bot the way a typed message is handed over, and answers its final text.
async fn deliver(hub: &Arc<Hub>, ep: &Endpoint, bot_id: &str, nonce: &str, post: &Post) -> Result<Option<String>> {
    let row = hub
        .store
        .bot(bot_id)?
        .filter(|row| !row.deleted && !row.config.hidden && !row.config.is_group())
        .ok_or_else(|| anyhow::anyhow!("The bot assigned to X is gone. Pick another one in Codync."))?;
    // Behind the watermark, a restart can find the mention already handed over: its turn is the
    // one to wait on, so a second prompt never goes out for the same post.
    if let Some(entry) = hub.store.find_by_nonce(bot_id, nonce) {
        if let Some(answer) = final_answer(hub, bot_id, entry.turn) {
            return Ok(Some(answer));
        }
        let mut events = hub.events.subscribe();
        return Ok(wait_for_answer(hub, bot_id, entry.turn, ep, &post.handle, &mut events).await);
    }
    let mut events = hub.events.subscribe();
    let asked = message::prompt(&post.author_name, &post.handle, post.body());
    let asked = crate::chat::memory::messaging::with_facts(&hub.store, "x", &post.handle, asked);
    let asked = crate::channels::with_notes("", &crate::channels::notes(&hub.store, "x", &post.handle), &asked);
    let entry = crate::chat::messages::post(
        hub,
        &row.config,
        serde_json::json!({
            "text": asked, "attachments": [], "clientNonce": nonce,
            "source": "x", "from": format!("@{}", post.handle), "name": post.author_name,
        }),
    )?;
    Ok(wait_for_answer(hub, bot_id, entry.turn, ep, &post.handle, &mut events).await)
}

/// The turn's final answer from what is already stored, if the bot got there first.
fn final_answer(hub: &Hub, bot_id: &str, turn: i64) -> Option<String> {
    let entries = hub.store.history(bot_id, i64::MAX, 50).ok()?;
    entries
        .into_iter()
        .find(|entry| entry.turn == turn && entry.kind == "agent" && entry.data["final"] == true)
        .map(|entry| entry.data["text"].as_str().unwrap_or_default().to_owned())
}

/// Waits for the turn's final answer, as the client's own chat would see it. A turn that ends
/// without one (a stop, an approval nobody answered) answers nothing, and nothing is posted.
async fn wait_for_answer(
    hub: &Hub,
    bot_id: &str,
    turn: i64,
    ep: &Endpoint,
    handle: &str,
    events: &mut tokio::sync::broadcast::Receiver<Value>,
) -> Option<String> {
    if let Some(answer) = final_answer(hub, bot_id, turn) {
        return Some(answer);
    }
    let deadline = tokio::time::Instant::now() + ep.answer_timeout;
    loop {
        let event = match tokio::time::timeout_at(deadline, events.recv()).await {
            Err(_) => {
                tracing::warn!(bot = bot_id, turn, handle, "an X mention waited out its answer");
                return final_answer(hub, bot_id, turn);
            }
            Ok(Err(RecvError::Lagged(_))) => continue,
            Ok(Err(RecvError::Closed)) => return None,
            Ok(Ok(event)) => event,
        };
        let entry = &event["entry"];
        if event["type"] != "entry"
            || entry["botId"] != bot_id
            || entry["turn"].as_i64() != Some(turn)
            || entry.get("threadId").is_some()
        {
            continue;
        }
        if entry["kind"] == "agent" && entry["data"]["final"] == true {
            return Some(entry["data"]["text"].as_str().unwrap_or_default().to_owned());
        }
    }
}

/// The post as the reply shows it, with its author, time, text, a long post's own body, images and
/// link, read off the poll's expansions.
fn conversation(payload: &Value, tweet: &Value, handle: &str) -> Vec<Post> {
    let users = payload["includes"]["users"].as_array().cloned().unwrap_or_default();
    let media = payload["includes"]["media"].as_array().cloned().unwrap_or_default();
    let author = tweet["author_id"].as_str().unwrap_or_default();
    let user = users.iter().find(|user| user["id"].as_str() == Some(author));
    let handle = user
        .and_then(|user| user["username"].as_str())
        .map(str::to_owned)
        .unwrap_or_else(|| handle.trim_start_matches('@').to_owned());
    let name = user.and_then(|user| user["name"].as_str()).unwrap_or_default().to_owned();
    let keys: Vec<&str> =
        tweet["attachments"]["media_keys"].as_array().into_iter().flatten().filter_map(|key| key.as_str()).collect();
    let images: Vec<String> = media
        .iter()
        .filter(|m| keys.iter().any(|key| m["media_key"].as_str() == Some(*key)))
        .filter_map(|m| m["url"].as_str())
        .map(str::to_owned)
        .collect();
    let id = tweet["id"].as_str().unwrap_or_default();
    let url = (!handle.is_empty() && !id.is_empty()).then(|| format!("https://x.com/{handle}/status/{id}"));
    let result = Post {
        media: images,
        author_name: name,
        handle,
        time: tweet["created_at"].as_str().unwrap_or_default().to_owned(),
        url: url.unwrap_or_default(),
        text: tweet["text"].as_str().unwrap_or_default().to_owned(),
        article: article_body(tweet),
    };
    vec![result]
}

/// The body X keeps outside `text`: a long post's own words, or an X Article's, whose `text` holds
/// nothing but a link to the article itself.
pub(super) fn article_body(tweet: &Value) -> String {
    if let Some(text) = tweet["note_tweet"]["text"].as_str().filter(|text| !text.trim().is_empty()) {
        return text.trim().to_owned();
    }
    let article = &tweet["article"];
    let title = article["title"].as_str().unwrap_or_default().trim();
    let body = article["plain_text"].as_str().unwrap_or_default().trim();
    match (title.is_empty(), body.is_empty()) {
        (true, _) => body.to_owned(),
        (false, true) => title.to_owned(),
        (false, false) => format!("{title}\n\n{body}"),
    }
}

/// The wait a rate limit asks for, clamped to what one poll may hold open.
pub(super) fn rate_limit_wait(limited: &client::Limited, ep: &Endpoint, now_ms: i64) -> Duration {
    let Some(reset) = limited.reset else { return ep.retry };
    let wait_ms = reset.saturating_mul(1000).saturating_sub(now_ms).max(1_000);
    Duration::from_millis(u64::try_from(wait_ms).unwrap_or(u64::MAX)).min(ep.max_wait)
}

/// One bounded line about a failure, for the state a client shows.
pub(super) fn one_line(error: &anyhow::Error) -> String {
    format!("{error:#}").chars().take(160).collect()
}

/// The poller's own state as a client shows it, before the first pass.
pub(super) fn starting(store: &crate::store::Store) -> String {
    store.kv_read(STATE_KEY).ok().flatten().unwrap_or_else(|| "starting".into())
}
