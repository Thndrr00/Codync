#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `apps/mobile/src/features/auth/human-check.ts` and
//! `packages/client/src/lib/human-check.ts` (Apache 2.0): the bot check before public forms — the page the
//! phone's WebView loads, where its messages may come from, the widget's box, and the page's own state.
//!
//! Only the server's page and Cloudflare's frame may load, and only its exact documents and origins: a
//! lookalike host (`app.agentes.chat.evil.example`) or one hidden in an address's user part must not pass.
//! A message is read only from the server's origin, and only one of the check's events; an error without a
//! code means Turnstile's script did not load, so the next call loads the page again. Only `botInsights` uses
//! this.
//!
//! `bdots_app_links` routes addresses; this guards the check's page.

use serde_json::{Value, json};

/// The header a guarded call carries its token in.
pub const HEADER: &str = "x-captcha-response";

/// What a page says when it could not make a token.
pub const UNAVAILABLE: &str = "unavailable";

/// The server's refusals: no token or a refused one, and a page that could not reach Cloudflare.
pub const REFUSED: &str = "human_check";
pub const BLOCKED: &str = "human_check_blocked";

/// How long a guarded call waits for a token before going without one.
pub const WAIT_MS: u64 = 30_000;

/// What a token is made for; Cloudflare's answer must name the same action.
pub const ACTIONS: [&str; 6] = ["email-lookup", "sign-in", "sign-up", "password-reset", "ask-code", "waitlist"];

/// Where Turnstile's script and frame come from.
pub const TURNSTILE_ORIGIN: &str = "https://challenges.cloudflare.com";

/// The blank documents frames start as.
pub const BLANK_ORIGINS: [&str; 2] = ["about:blank", "about:srcdoc"];

/// Turnstile's checkbox: its height, and its least width at the flexible size.
pub const WIDGET: (f64, f64) = (65.0, 300.0);

/// The sheet's gap to the window's sides, and its padding.
pub const SHEET: (f64, f64) = (8.0, 18.0);

/// The widget's themes.
pub const THEMES: [&str; 2] = ["light", "dark"];

/// The events the check's page sends.
pub const EVENT_TYPES: [&str; 5] = ["token", "expired", "error", "interactive", "done"];

/// One message from the check's page.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Event {
    /// One of `EVENT_TYPES`.
    pub kind: String,
    pub token: Option<String>,
    /// Turnstile's error code, when it gave one.
    pub code: Option<String>,
}

/// Where the check's page stands.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Page {
    /// Cloudflare waits for the person's click.
    pub asking: bool,
    /// The page or Turnstile's script did not load.
    pub broken: bool,
}

/// The widget's box in a window.
#[derive(Clone, Debug, PartialEq)]
pub struct WidgetBox {
    /// The sheet's padding would cut the checkbox, so it spans the sheet.
    pub narrow: bool,
    pub width: f64,
    pub height: f64,
}

/// Whether a name is one of the actions.
pub fn is_action(action: &str) -> bool {
    ACTIONS.contains(&action)
}

/// Whether a code is one of the check's refusals.
pub fn is_check_refusal(code: &str) -> bool {
    code == REFUSED || code == BLOCKED
}

/// The header a guarded call carries a token in, when there is one.
pub fn header(token: Option<&str>) -> Option<(String, String)> {
    token.filter(|token| !token.is_empty()).map(|token| (HEADER.to_owned(), token.to_owned()))
}

/// The origin of an address, lowercased.
pub fn origin_of(url: &str) -> Option<String> {
    let trimmed = url.trim();
    let (scheme, rest) = trimmed.split_once("://")?;
    let authority = rest.split(|ch: char| ch == '/' || ch == '?' || ch == '#').next().unwrap_or("");
    if authority.is_empty() { None } else { Some(format!("{}://{}", scheme.to_lowercase(), authority.to_lowercase())) }
}

/// The addresses the check's WebView may load: the blank documents, the server's own and Cloudflare's.
pub fn origins(server: &str) -> Vec<String> {
    let mut out: Vec<String> = BLANK_ORIGINS.iter().map(|origin| (*origin).to_owned()).collect();
    if let Some(origin) = origin_of(server) {
        out.push(origin);
    }
    out.push(TURNSTILE_ORIGIN.to_owned());
    out
}

/// Whether an address the whitelist let through may actually load: only its exact documents and origins.
pub fn stays(server: &str, url: &str) -> bool {
    let allowed = origins(server);
    allowed.iter().any(|known| known == url)
        || origin_of(url).is_some_and(|origin| allowed.iter().any(|known| *known == origin))
}

/// The server's check page for one action, in the app's theme and language.
pub fn check_url(server: &str, key: &str, action: &str, theme: &str, language: &str) -> String {
    let action = if is_action(action) { action } else { ACTIONS[0] };
    let theme = if THEMES.contains(&theme) { theme } else { "light" };
    let encode = crate::bdots_app_links::encode_component;
    format!(
        "{}/human-check.html?k={}&a={}&t={}&l={}",
        server.trim_end_matches('/'),
        encode(key),
        encode(action),
        encode(theme),
        encode(language)
    )
}

/// The widget's box in a window this wide, the same hidden or open.
pub fn widget_box(window_width: f64) -> WidgetBox {
    let narrow = window_width - 2.0 * (SHEET.0 + SHEET.1) < WIDGET.1;
    let side = if narrow { SHEET.0 } else { SHEET.0 + SHEET.1 };
    WidgetBox { narrow, width: (window_width - 2.0 * side).max(0.0), height: WIDGET.0 }
}

/// One message from the server's page, or nothing for anything else.
pub fn parse_event(server: &str, from_url: &str, data: &str) -> Option<Event> {
    let allowed = origin_of(server)?;
    if origin_of(from_url).as_deref() != Some(allowed.as_str()) {
        return None;
    }
    let value: Value = serde_json::from_str(data).ok()?;
    let kind = value.get("type").and_then(Value::as_str)?;
    match kind {
        "token" => {
            let token = value.get("token").and_then(Value::as_str).filter(|token| !token.is_empty())?;
            Some(Event { kind: "token".to_owned(), token: Some(token.to_owned()), code: None })
        }
        "error" => {
            let code = value.get("code").and_then(|code| match code {
                Value::Number(number) => Some(number.to_string()),
                Value::String(text) if !text.is_empty() => Some(text.clone()),
                _ => None,
            });
            Some(Event { kind: "error".to_owned(), token: None, code })
        }
        "expired" | "interactive" | "done" => Some(Event { kind: kind.to_owned(), ..Event::default() }),
        _ => None,
    }
}

/// One event of the page, and the page's state after it (the widget's own tokens are told apart).
pub fn check_event(page: &Page, event: &Event) -> Page {
    match event.kind.as_str() {
        "token" => Page { asking: false, broken: false },
        "expired" => page.clone(),
        // a page that failed without a code did not load its script: the next call loads it again
        "error" => Page { asking: false, broken: page.broken || event.code.is_none() },
        "interactive" => Page { asking: true, broken: page.broken },
        "done" => Page { asking: false, broken: page.broken },
        _ => page.clone(),
    }
}

/// Whether a page that did not load must load again before the next call.
pub fn loads_again(page: &Page) -> bool {
    page.broken
}

/// How an event reads: its kind, the error's code, and the token's start.
pub fn event_line(event: &Event) -> String {
    match (event.kind.as_str(), &event.code, &event.token) {
        ("error", Some(code), _) => format!("error {code}"),
        ("error", None, _) => "error (no code)".to_owned(),
        ("token", _, Some(token)) => {
            let start: String = token.chars().take(6).collect();
            format!("token {start}…")
        }
        (kind, _, _) => kind.to_owned(),
    }
}

/// How the page stands.
pub fn page_line(page: &Page) -> String {
    match (page.broken, page.asking) {
        (true, _) => "Broken".to_owned(),
        (false, true) => "Waiting for a click".to_owned(),
        (false, false) => "Ready".to_owned(),
    }
}

/// Summary rows for the card.
pub fn summary(page: &Page, server: &str) -> Vec<(&'static str, String)> {
    vec![
        ("page", page_line(page)),
        ("origins", origins(server).len().to_string()),
        ("actions", ACTIONS.len().to_string()),
        ("wait", format!("{WAIT_MS} ms")),
    ]
}

/// The state the card reads.
pub fn view(server: &str, from_url: &str, data: &str) -> Value {
    let event = parse_event(server, from_url, data);
    let page = event.as_ref().map_or_else(Page::default, |event| check_event(&Page::default(), event));
    json!({
        "event": event.as_ref().map(|event| event.kind.clone()),
        "token": event.as_ref().and_then(|event| event.token.clone()),
        "code": event.as_ref().and_then(|event| event.code.clone()),
        "asking": page.asking,
        "broken": page.broken,
        "stays": stays(server, from_url),
        "line": event.as_ref().map(event_line).unwrap_or_default(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SERVER: &str = "https://app.agentes.chat";

    #[test]
    fn constants() {
        assert_eq!(HEADER, "x-captcha-response");
        assert_eq!((REFUSED, BLOCKED), ("human_check", "human_check_blocked"));
        assert_eq!(WAIT_MS, 30_000);
        assert_eq!(ACTIONS.len(), 6);
        assert_eq!(BLANK_ORIGINS.len(), 2);
        assert_eq!(WIDGET, (65.0, 300.0));
        assert_eq!(SHEET, (8.0, 18.0));
        assert_eq!(THEMES, ["light", "dark"]);
        assert_eq!(EVENT_TYPES.len(), 5);
    }

    #[test]
    fn the_refusals_and_the_header() {
        assert!(is_check_refusal("human_check"));
        assert!(is_check_refusal("human_check_blocked"));
        assert!(!is_check_refusal("other"));
        assert_eq!(header(Some("abc")), Some(("x-captcha-response".to_owned(), "abc".to_owned())));
        assert_eq!(header(None), None);
        assert_eq!(header(Some("")), None);
        assert!(is_action("sign-up"));
        assert!(!is_action("checkout"));
    }

    #[test]
    fn the_origins() {
        assert_eq!(origin_of("https://App.Agentes.Chat/x?y=1"), Some("https://app.agentes.chat".to_owned()));
        assert_eq!(origin_of("about:blank"), None);
        let allowed = origins(SERVER);
        assert!(allowed.contains(&"about:blank".to_owned()));
        assert!(allowed.contains(&"about:srcdoc".to_owned()));
        assert!(allowed.contains(&"https://app.agentes.chat".to_owned()));
        assert!(allowed.contains(&TURNSTILE_ORIGIN.to_owned()));
    }

    #[test]
    fn only_the_right_documents_load() {
        // the server's own page and Cloudflare's frame
        assert!(stays(SERVER, "https://app.agentes.chat/human-check.html?k=1"));
        assert!(stays(SERVER, "https://challenges.cloudflare.com/turnstile/v0/api.js"));
        assert!(stays(SERVER, "about:blank"));
        // a lookalike host, or the right host hidden in the address's user part
        assert!(!stays(SERVER, "https://app.agentes.chat.evil.example/human-check.html"));
        assert!(!stays(SERVER, "https://app.agentes.chat@evil.example/human-check.html"));
        // another origin entirely
        assert!(!stays(SERVER, "https://evil.example/x"));
        assert!(!stays(SERVER, "not a url"));
    }

    #[test]
    fn the_check_page() {
        let url = check_url(SERVER, "site-key", "sign-in", "dark", "pt-BR");
        assert_eq!(url, "https://app.agentes.chat/human-check.html?k=site-key&a=sign-in&t=dark&l=pt-BR");
        // an action or theme we do not know falls back
        let url = check_url(SERVER, "k", "nope", "neon", "en");
        assert!(url.contains("a=email-lookup"));
        assert!(url.contains("t=light"));
        // a trailing slash does not double
        assert!(
            check_url("https://app.agentes.chat/", "k", "sign-in", "light", "en")
                .starts_with("https://app.agentes.chat/human-check.html?")
        );
    }

    #[test]
    fn the_widget_box() {
        // a phone leaves the sheet's padding: 390 - 52
        let box_ = widget_box(390.0);
        assert!(!box_.narrow);
        assert_eq!(box_.width, 390.0 - 2.0 * (SHEET.0 + SHEET.1));
        assert_eq!(box_.height, 65.0);
        // a narrow window spans the sheet: 320 - 16, past the checkbox's least width
        let narrow = widget_box(320.0);
        assert!(narrow.narrow);
        assert_eq!(narrow.width, 320.0 - 2.0 * SHEET.0);
        assert!(narrow.width >= WIDGET.1);
        // never negative
        assert_eq!(widget_box(10.0).width, 0.0);
    }

    #[test]
    fn the_events() {
        let token =
            parse_event(SERVER, "https://app.agentes.chat/human-check.html", r#"{"type":"token","token":"abc"}"#)
                .unwrap();
        assert_eq!(token.kind, "token");
        assert_eq!(token.token.as_deref(), Some("abc"));
        // an empty token, or another page, is nothing
        assert!(parse_event(SERVER, "https://app.agentes.chat/x", r#"{"type":"token","token":""}"#).is_none());
        assert!(parse_event(SERVER, "https://evil.example/x", r#"{"type":"token","token":"abc"}"#).is_none());
        // an error's code may be a number or a word
        let error = parse_event(SERVER, "https://app.agentes.chat/x", r#"{"type":"error","code":110200}"#).unwrap();
        assert_eq!(error.code.as_deref(), Some("110200"));
        let error = parse_event(SERVER, "https://app.agentes.chat/x", r#"{"type":"error","code":"bad"}"#).unwrap();
        assert_eq!(error.code.as_deref(), Some("bad"));
        let error = parse_event(SERVER, "https://app.agentes.chat/x", r#"{"type":"error"}"#).unwrap();
        assert!(error.code.is_none());
        // the plain events
        for kind in ["expired", "interactive", "done"] {
            let event = parse_event(SERVER, "https://app.agentes.chat/x", &format!(r#"{{"type":"{kind}"}}"#)).unwrap();
            assert_eq!(event.kind, kind);
        }
        // anything else
        assert!(parse_event(SERVER, "https://app.agentes.chat/x", r#"{"type":"unknown"}"#).is_none());
        assert!(parse_event(SERVER, "https://app.agentes.chat/x", "not json").is_none());
        assert!(parse_event(SERVER, "https://app.agentes.chat/x", "[]").is_none());
    }

    #[test]
    fn the_pages_state() {
        let fresh = Page::default();
        assert_eq!(page_line(&fresh), "Ready");
        // a token clears everything
        let page =
            check_event(&Page { asking: true, broken: false }, &Event { kind: "token".to_owned(), ..Event::default() });
        assert_eq!(page, Page::default());
        // asking holds until the person clicks
        let page = check_event(&fresh, &Event { kind: "interactive".to_owned(), ..Event::default() });
        assert!(page.asking);
        assert_eq!(page_line(&page), "Waiting for a click");
        let page = check_event(&page, &Event { kind: "done".to_owned(), ..Event::default() });
        assert!(!page.asking);
        // an error without a code means the page did not load
        let broken = check_event(&fresh, &Event { kind: "error".to_owned(), ..Event::default() });
        assert!(broken.broken);
        assert!(loads_again(&broken));
        assert_eq!(page_line(&broken), "Broken");
        // an error with a code is Cloudflare's own: the page still loaded
        let coded =
            check_event(&fresh, &Event { kind: "error".to_owned(), code: Some("1".to_owned()), ..Event::default() });
        assert!(!coded.broken);
        assert!(!loads_again(&coded));
        // an expiry changes nothing
        let page = check_event(
            &Page { asking: true, broken: false },
            &Event { kind: "expired".to_owned(), ..Event::default() },
        );
        assert!(page.asking);
    }

    #[test]
    fn the_lines_and_the_state() {
        let token = Event { kind: "token".to_owned(), token: Some("abcdef123".to_owned()), ..Event::default() };
        assert_eq!(event_line(&token), "token abcdef…");
        assert_eq!(
            event_line(&Event { kind: "error".to_owned(), code: Some("1".to_owned()), ..Event::default() }),
            "error 1"
        );
        assert_eq!(event_line(&Event { kind: "error".to_owned(), ..Event::default() }), "error (no code)");
        assert_eq!(event_line(&Event { kind: "done".to_owned(), ..Event::default() }), "done");

        let state = view(SERVER, "https://app.agentes.chat/human-check.html", r#"{"type":"token","token":"abc"}"#);
        assert_eq!(state["event"], "token");
        assert_eq!(state["token"], "abc");
        assert_eq!(state["stays"], true);
        assert_eq!(state["line"], "token abc…");
        let refused = view(SERVER, "https://evil.example/x", r#"{"type":"token","token":"abc"}"#);
        assert!(refused["event"].is_null());
        assert_eq!(refused["stays"], false);
        assert_eq!(summary(&Page::default(), SERVER).len(), 4);
    }
}
