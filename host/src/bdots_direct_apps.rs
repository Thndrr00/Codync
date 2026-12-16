#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's
//! `apps/desktop/src/main/core/services/directApps.ts` (Apache 2.0): apps that run their own MCP
//! server instead of signing in through Composio — the tool names a bot calls them by, how a
//! task's words are read, how well a tool fits a task, which app a tool belongs to, and what an
//! answer too large to return becomes.
//!
//! `bdots_mcp_remote` speaks the protocol and `bdots_toolkits` describes the directory; neither has
//! the naming, ranking or answer handling of an app's own server. Only `botInsights` uses this.

use serde_json::{Value, json};

/// The suffix an app's slug carries when it runs its own server.
pub const DIRECT_SUFFIX: &str = "_direct";

/// A browser sign-in may sit open while the person finds their password.
pub const SIGN_IN_TIMEOUT_MS: u64 = 10 * 60_000;

/// Renew an access token this long before it runs out.
pub const REFRESH_EARLY_MS: u64 = 60_000;

/// How long an app's list of tools is kept before it is read again.
pub const TOOLS_TTL_MS: u64 = 6 * 60 * 60_000;

/// Tools named per task in a search.
pub const SEARCH_TOOLS: usize = 6;

/// The room a task's input schemas may take in one answer.
pub const SCHEMAS_CHARS: usize = 30_000;

/// The longest description kept per tool.
pub const DESCRIPTION_CHARS: usize = 300;

/// An answer over this is kept as a file, with a preview here.
pub const INLINE_CHARS: usize = 60_000;

/// The prefix a saved answer's name carries when none is left of the tool's.
pub const ANSWER_NAME_MAX: usize = 60;

/// Words that say nothing about which tool a task needs.
pub const STOP_WORDS: [&str; 23] = [
    "the", "and", "for", "with", "from", "that", "this", "into", "all", "any", "get", "use", "using", "please", "want",
    "need", "about", "user", "users", "their", "what", "which", "when",
];

/// The apps that run their own server, as AppuBot's list keeps them.
pub const DIRECT_APPS: [(&str, &str, &str, &str); 13] = [
    ("paypal", "PayPal", "https://mcp.paypal.com/mcp", "paypal"),
    ("wordpress", "WordPress.com", "https://public-api.wordpress.com/wpcom/v2/mcp/v1", "wordpress_com"),
    ("helpscout", "Help Scout", "https://mcp.helpscout.net/mcp", "help_scout"),
    ("zapier", "Zapier", "https://mcp.zapier.com/api/mcp/mcp", ""),
    ("krisp", "Krisp", "https://mcp.krisp.ai/mcp", ""),
    ("fastmail", "Fastmail", "https://api.fastmail.com/mcp", ""),
    ("axiom", "Axiom", "https://mcp.axiom.co/mcp", ""),
    ("upstash", "Upstash", "https://mcp.upstash.com/mcp", ""),
    ("clerk", "Clerk", "https://mcp.clerk.com/mcp", ""),
    ("dodopayments", "Dodo Payments", "https://mcp.dodopayments.com/mcp", ""),
    ("morningstar", "Morningstar", "https://mcp.morningstar.com/mcp", ""),
    ("microsoftlearn", "Microsoft Learn", "https://learn.microsoft.com/api/mcp", ""),
    ("cloudflaredocs", "Cloudflare Docs", "https://docs.mcp.cloudflare.com/mcp", ""),
];

/// The apps that answer anyone, with no sign-in at all.
pub const OPEN_APPS: [&str; 2] = ["microsoftlearn", "cloudflaredocs"];

/// Whether a slug is an app on its own server.
pub fn is_direct_slug(slug: &str) -> bool {
    slug.ends_with(DIRECT_SUFFIX) && slug.len() > DIRECT_SUFFIX.len()
}

/// An app's slug from its id (`paypal` → `paypal_direct`).
pub fn direct_slug(id: &str) -> String {
    format!("{id}{DIRECT_SUFFIX}")
}

/// The id behind a direct slug (`paypal_direct` → `paypal`).
pub fn app_id(slug: &str) -> &str {
    slug.strip_suffix(DIRECT_SUFFIX).unwrap_or(slug)
}

/// A tool as the bots name it: `PAYPAL_DIRECT__create_invoice`.
pub fn tool_slug(slug: &str, tool: &str) -> String {
    format!("{}__{tool}", slug.to_uppercase())
}

/// The app a tool's name belongs to (`PAYPAL_DIRECT__x` → `paypal_direct`), when one of `slugs` owns it.
pub fn app_of_tool<'a>(tool: &str, slugs: &'a [String]) -> Option<&'a str> {
    slugs
        .iter()
        .filter(|slug| is_direct_slug(slug))
        .find(|slug| tool.get(..slug.len() + 2).is_some_and(|head| head.eq_ignore_ascii_case(&format!("{}__", slug))))
        .map(String::as_str)
}

/// The meaningful words of a task: lowercased, at least three letters, no stop words, each once.
pub fn task_words(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for word in text.to_lowercase().split(|ch: char| !ch.is_ascii_alphanumeric()) {
        if word.len() >= 3 && !STOP_WORDS.contains(&word) && !out.iter().any(|seen| seen == word) {
            out.push(word.to_owned());
        }
    }
    out
}

/// How well a tool fits a task: its name counts three times its description, once per word.
pub fn tool_score(words: &[String], name: &str, about: &str) -> usize {
    let name = name.to_lowercase();
    let about = about.to_lowercase();
    words
        .iter()
        .map(|word| {
            if name.contains(word.as_str()) {
                3
            } else if about.contains(word.as_str()) {
                1
            } else {
                0
            }
        })
        .sum()
}

/// The tools that fit, best first, keeping the order they came in when two score alike.
pub fn rank_tools(rows: &[(String, String, String)], words: &[String], app_words: &[String], max: usize) -> Vec<usize> {
    let bonus = usize::from(app_words.iter().any(|word| words.contains(word)));
    let mut scored: Vec<(usize, usize)> = rows
        .iter()
        .enumerate()
        .map(|(index, (_, name, about))| (tool_score(words, name, about) + bonus, index))
        .filter(|(score, _)| *score > 0)
        .collect();
    scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    scored.into_iter().take(max).map(|(_, index)| index).collect()
}

/// A tool's description on one line, cut at the limit.
pub fn clean_description(text: &str) -> Option<String> {
    let squeezed = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if squeezed.is_empty() {
        return None;
    }
    Some(crate::bdots_agent_input::clip(&squeezed, DESCRIPTION_CHARS))
}

/// A tool as a search answer names it.
pub fn described(slug: &str, name: &str, description: &str) -> Value {
    let mut out = json!({ "tool_slug": tool_slug(slug, name), "app": slug });
    if let Some(description) = clean_description(description) {
        out["description"] = Value::String(description);
    }
    out
}

/// An app's row for the directory: its slug, name and whether it needs nobody to sign in.
pub fn app_row(id: &str, name: &str, url: &str, instead_of: &str) -> Value {
    let mut out = json!({
        "slug": direct_slug(id),
        "name": name,
        "url": crate::bdots_agent_input::clip(url, 300),
        "open": OPEN_APPS.contains(&id),
        "https": url.to_lowercase().starts_with("https://"),
    });
    if !instead_of.is_empty() {
        out["insteadOf"] = Value::String(instead_of.to_owned());
    }
    out
}

/// The app that stands in for a Composio one that can't be connected.
pub fn instead_of(composio_slug: &str) -> Option<String> {
    DIRECT_APPS
        .iter()
        .find(|(_, _, _, stands_in)| !stands_in.is_empty() && *stands_in == composio_slug)
        .map(|(id, _, _, _)| direct_slug(id))
}

/// Whether an app could be used now: it answers anyone, or it has tokens that haven't run out.
pub fn is_usable(open: bool, has_tokens: bool, expired: bool, now: u64, expires_at: Option<u64>) -> bool {
    if open {
        return true;
    }
    has_tokens && !expired && expires_at.is_none_or(|expires| expires > now)
}

/// Whether an access token is close enough to its end to renew it now.
pub fn needs_refresh(expires_at: Option<u64>, now: u64) -> bool {
    expires_at.is_some_and(|expires| expires.saturating_sub(REFRESH_EARLY_MS) <= now)
}

/// Whether a kept tool list is still good.
pub fn tools_fresh(fetched_at: u64, now: u64) -> bool {
    now.saturating_sub(fetched_at) < TOOLS_TTL_MS
}

/// Whether a saved answer's name part is worth keeping.
pub fn answer_name(label: &str) -> String {
    let cleaned: String =
        label.to_lowercase().chars().map(|ch| if ch.is_ascii_alphanumeric() || ch == '_' { ch } else { '_' }).collect();
    let trimmed = cleaned.trim_matches('_');
    if trimmed.is_empty() {
        return "answer".to_owned();
    }
    crate::bdots_agent_input::clip(trimmed, ANSWER_NAME_MAX)
}

/// What an answer becomes: the data itself, or a preview and the note that points at the file.
pub fn answer_shape(chars: usize, saved_path: Option<&str>) -> Value {
    if chars <= INLINE_CHARS {
        return json!({ "inline": true, "path": Value::Null, "note": Value::Null });
    }
    match saved_path {
        Some(path) => json!({
            "inline": false,
            "path": path,
            "note": "The whole answer was too large to return here, so it was saved at `path`; what is shown is only its beginning. Read what you need with your own tools; never print it whole.",
        }),
        None => json!({
            "inline": false,
            "path": Value::Null,
            "note": "The whole answer was too large to return here and could not be saved. Ask again for less: fewer items, or only the fields you need.",
        }),
    }
}

/// Summary rows for the card.
pub fn summary(apps: usize, open: usize, tools: usize) -> Vec<(&'static str, String)> {
    vec![
        ("apps", crate::bdots_desk::compact_count(apps as u64)),
        ("open", crate::bdots_desk::compact_count(open as u64)),
        ("tools", crate::bdots_desk::compact_count(tools as u64)),
        ("perTask", crate::bdots_desk::compact_count(SEARCH_TOOLS as u64)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants() {
        assert_eq!(DIRECT_SUFFIX, "_direct");
        assert_eq!(DIRECT_APPS.len(), 13);
        assert_eq!(OPEN_APPS.len(), 2);
        assert_eq!(STOP_WORDS.len(), 23);
        assert_eq!(SEARCH_TOOLS, 6);
        assert_eq!(SCHEMAS_CHARS, 30_000);
        assert_eq!(INLINE_CHARS, 60_000);
    }

    #[test]
    fn slugs() {
        assert!(is_direct_slug("paypal_direct"));
        assert!(!is_direct_slug("paypal"));
        assert!(!is_direct_slug("_direct"));
        assert_eq!(direct_slug("paypal"), "paypal_direct");
        assert_eq!(app_id("paypal_direct"), "paypal");
        assert_eq!(app_id("paypal"), "paypal");
        assert_eq!(tool_slug("paypal_direct", "create_invoice"), "PAYPAL_DIRECT__create_invoice");
    }

    #[test]
    fn tools_belong_to_apps() {
        let slugs = vec!["paypal_direct".to_owned(), "zapier_direct".to_owned(), "github".to_owned()];
        assert_eq!(app_of_tool("PAYPAL_DIRECT__create_invoice", &slugs), Some("paypal_direct"));
        assert_eq!(app_of_tool("paypal_direct__x", &slugs), Some("paypal_direct"));
        assert_eq!(app_of_tool("ZAPIER_DIRECT__run", &slugs), Some("zapier_direct"));
        assert!(app_of_tool("GITHUB__issue", &slugs).is_none());
        assert!(app_of_tool("PAYPAL_DIRECTX__x", &slugs).is_none());
    }

    #[test]
    fn words() {
        assert_eq!(task_words("Send the invoice for Acme, please"), ["send", "invoice", "acme"]);
        assert_eq!(task_words("get users' data"), ["data"]);
        assert!(task_words("the and for").is_empty());
        assert_eq!(task_words("Invoice invoice INVOICE"), ["invoice"]);
        assert!(task_words("ab cd").is_empty());
        assert_eq!(task_words("a1 b22 c333"), ["b22", "c333"]);
    }

    #[test]
    fn scoring() {
        let words = task_words("create an invoice");
        assert_eq!(tool_score(&words, "create_invoice", "makes one"), 6);
        assert_eq!(tool_score(&words, "list_orders", "an invoice comes with an order"), 2);
        assert_eq!(tool_score(&words, "list_orders", "lists them"), 0);
    }

    #[test]
    fn ranking() {
        let rows = vec![
            ("a".to_owned(), "list_orders".to_owned(), "orders".to_owned()),
            ("b".to_owned(), "create_invoice".to_owned(), "makes one".to_owned()),
            ("c".to_owned(), "send_invoice".to_owned(), "emails it".to_owned()),
            ("d".to_owned(), "unrelated".to_owned(), "nothing".to_owned()),
        ];
        let words = task_words("create invoice");
        let ranked = rank_tools(&rows, &words, &[], 6);
        assert_eq!(ranked.len(), 2);
        assert_eq!(ranked[0], 1);
        assert_eq!(ranked[1], 2);
        // the app being named adds one to everything it holds
        let named = rank_tools(&rows, &task_words("invoice"), &["list_orders".to_owned()], 6);
        assert!(named.contains(&0));
        // the cap holds
        assert_eq!(rank_tools(&rows, &task_words("invoice orders send create"), &[], 2).len(), 2);
        assert!(rank_tools(&rows, &task_words("zzz"), &[], 6).is_empty());
    }

    #[test]
    fn descriptions_and_rows() {
        assert_eq!(clean_description("  a   b "), Some("a b".to_owned()));
        assert!(clean_description("   ").is_none());
        let long = "x".repeat(400);
        assert_eq!(clean_description(&long).unwrap().chars().count(), DESCRIPTION_CHARS);
        let row = described("paypal_direct", "create_invoice", " made  now ");
        assert_eq!(row["tool_slug"], "PAYPAL_DIRECT__create_invoice");
        assert_eq!(row["description"], "made now");
        assert!(described("paypal_direct", "x", "  ").get("description").is_none());

        let app = app_row("microsoftlearn", "Microsoft Learn", "https://learn.microsoft.com/api/mcp", "");
        assert_eq!(app["slug"], "microsoftlearn_direct");
        assert_eq!(app["open"], true);
        assert_eq!(app["https"], true);
        assert!(app.get("insteadOf").is_none());
        let paypal = app_row("paypal", "PayPal", "https://mcp.paypal.com/mcp", "paypal");
        assert_eq!(paypal["insteadOf"], "paypal");
        assert_eq!(paypal["open"], false);
        assert_eq!(instead_of("wordpress_com").as_deref(), Some("wordpress_direct"));
        assert!(instead_of("github").is_none());
    }

    #[test]
    fn usability() {
        assert!(is_usable(true, false, false, 100, None));
        assert!(is_usable(false, true, false, 100, None));
        assert!(is_usable(false, true, false, 100, Some(200)));
        assert!(!is_usable(false, true, false, 100, Some(100)));
        assert!(!is_usable(false, true, true, 100, None));
        assert!(!is_usable(false, false, false, 100, None));
        assert!(needs_refresh(Some(100), 100));
        assert!(needs_refresh(Some(160_000), 100_000));
        assert!(!needs_refresh(Some(10_000_000), 100));
        assert!(!needs_refresh(None, 100));
        assert!(tools_fresh(1_000, 1_000 + TOOLS_TTL_MS - 1));
        assert!(!tools_fresh(1_000, 1_000 + TOOLS_TTL_MS));
    }

    #[test]
    fn answers() {
        assert_eq!(answer_name("PAYPAL_DIRECT__create_invoice"), "paypal_direct__create_invoice");
        assert_eq!(answer_name("  ///  "), "answer");
        assert_eq!(answer_name(""), "answer");
        assert_eq!(answer_shape(10, None)["inline"], true);
        assert!(!answer_shape(INLINE_CHARS + 1, Some("/tmp/a.txt"))["inline"].as_bool().unwrap());
        let big = answer_shape(INLINE_CHARS + 1, Some("/tmp/a.txt"));
        assert_eq!(big["inline"], false);
        assert_eq!(big["path"], "/tmp/a.txt");
        assert!(big["note"].as_str().unwrap().contains("saved at"));
        let lost = answer_shape(INLINE_CHARS + 1, None);
        assert_eq!(lost["inline"], false);
        assert!(lost["path"].is_null());
        assert!(lost["note"].as_str().unwrap().contains("ask again for less"));
        assert_eq!(summary(13, 2, 40).len(), 4);
    }
}
