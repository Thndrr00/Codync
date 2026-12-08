//! What the bot is asked when a mention arrives, and what goes back to X when it answers.
//!
//! The reply keeps the shape the browser extension used: the answer first, then the posts around it
//! under headings, every post line quoted, the images as links, and the answered post's own link
//! last. The whole thing is clipped to one post's worth of text, and the link is added after the
//! clip so it is never the part that gets cut.

use super::client::MAX_TEXT;

/// One post of a conversation, as the reply shows it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Post {
    pub author_name: String,
    /// Without the `@`.
    pub handle: String,
    /// RFC 3339, as X sends it.
    pub time: String,
    pub url: String,
    pub text: String,
    /// The body X keeps outside `text`: a long post's own words, or an X Article's title and body.
    pub article: String,
    /// Links to the post's images.
    pub media: Vec<String>,
}

impl Post {
    /// What the post says in full: a long post's own body when X sent one, else its text. The bot is
    /// asked with this, so a long post is not cut to the preview X shows.
    pub(super) fn body(&self) -> &str {
        if self.article.trim().is_empty() { &self.text } else { &self.article }
    }
}

/// The question handed to the bot: who asked, what they wrote, and the rule that the answer posted
/// here is the answer the person gets.
pub(super) fn prompt(author: &str, handle: &str, text: &str) -> String {
    let author = author.trim();
    let handle = handle.trim().trim_start_matches('@');
    let who = match (author.is_empty(), handle.is_empty()) {
        (false, false) => format!("{author} (@{handle})"),
        (false, true) => author.to_owned(),
        (true, false) => format!("@{handle}"),
        (true, true) => "Someone".to_owned(),
    };
    let said = text.trim();
    let said = if said.is_empty() { "(the post has no text of its own: answer what it shows)" } else { said };
    format!("{who} mentioned you on X:\n{said}\n\n{}", crate::chat::team::channel_returns::external_reply_rule("X"))
}

/// `text` with every line quoted. A blank line stays blank, so the post's own paragraphs survive.
fn quote(text: &str) -> String {
    text.trim()
        .lines()
        .map(|line| if line.trim().is_empty() { String::new() } else { format!("> {line}") })
        .collect::<Vec<_>>()
        .join("\n")
}

/// A post's time as `08 Dec 2026, 10:00 UTC`, or nothing when X sent nothing readable.
fn when(time: &str) -> String {
    let Ok(at) = chrono::DateTime::parse_from_rfc3339(time) else { return String::new() };
    at.naive_utc().format("%d %b %Y, %H:%M UTC").to_string()
}

/// One post as a block: who and when, its link (unless it is the one being answered), its body
/// quoted (under `Article:` when X put it there), and its images.
fn block(post: &Post, with_link: bool) -> String {
    let author = match (post.author_name.trim().is_empty(), post.handle.trim().is_empty()) {
        (false, false) => format!("{} (@{})", post.author_name.trim(), post.handle.trim()),
        (false, true) => post.author_name.trim().to_owned(),
        (true, false) => format!("@{}", post.handle.trim()),
        (true, true) => "Someone on X".to_owned(),
    };
    let head = [author, when(&post.time)].into_iter().filter(|part| !part.is_empty()).collect::<Vec<_>>().join(" · ");
    let mut lines = vec![head];
    if with_link && !post.url.trim().is_empty() {
        lines.push(post.url.trim().to_owned());
    }
    // The body once: `text` is only the shortened preview of a long post, or a link to an Article.
    if !post.article.trim().is_empty() {
        lines.push(format!("Article:\n{}", quote(&post.article)));
    } else if !post.text.trim().is_empty() {
        lines.push(quote(&post.text));
    }
    if !post.media.is_empty() {
        lines.push(format!("Pictures: {}", post.media.join(" ")));
    }
    lines.join("\n")
}

/// `text` cut to at most `room` characters, its tail marked when anything was dropped.
fn clip(text: &str, room: usize) -> String {
    if text.chars().count() <= room {
        return text.to_owned();
    }
    let kept: String = text.chars().take(room.saturating_sub(1)).collect();
    format!("{}…", kept.trim_end())
}

/// The post to publish: the bot's answer, the conversation around the post it answers, and the
/// post's link, all of it inside one post's allowance.
pub(super) fn reply(answer: &str, posts: &[Post], target: usize) -> String {
    let target = target.min(posts.len().saturating_sub(1));
    let answer = answer.trim();
    let answer = if answer.is_empty() { "Read this post from X." } else { answer };
    let mut parts = vec![answer.to_owned()];
    let chosen = posts.get(target);
    if target > 0 {
        parts.push(format!(
            "Earlier in the conversation:\n\n{}",
            posts[..target].iter().map(|post| block(post, true)).collect::<Vec<_>>().join("\n\n")
        ));
    }
    if let Some(chosen) = chosen {
        parts.push(format!("The post I answer on X:\n\n{}", block(chosen, false)));
    }
    if let Some(rest) = posts.get(target.saturating_add(1)..).filter(|rest| !rest.is_empty()) {
        parts.push(format!(
            "The author continues:\n\n{}",
            rest.iter().map(|post| block(post, true)).collect::<Vec<_>>().join("\n\n")
        ));
    }
    let text = parts.join("\n\n");
    let link =
        chosen.filter(|post| !post.url.trim().is_empty()).map(|post| format!("Link to the post: {}", post.url.trim()));
    match link {
        Some(link) => format!("{}\n\n{link}", clip(&text, MAX_TEXT.saturating_sub(link.chars().count() + 2))),
        None => clip(&text, MAX_TEXT),
    }
}
