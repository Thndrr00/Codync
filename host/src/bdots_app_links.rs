#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `apps/mobile/src/features/links/app-links.ts` and `links/logic.ts`
//! (Apache 2.0): where a web address opens in the app — a workspace's home, a conversation, a thread, an
//! agent, the drive, the wiki, settings — or in the browser when the app has no screen for it.
//!
//! Only the web's addresses change: the app's own scheme and paths stay as they are. A screen of the
//! workspace on screen opens straight away; anything else goes through `/link`, which switches workspace or
//! asks the server first. An address naming another site, or a page the app has no screen for, opens as a web
//! page. Settings addresses that carry a sign-in's result are the website's, never the app's. Only
//! `botInsights` uses this.

use serde_json::{Value, json};

/// The settings sections the app has, by the web's section id.
pub const SETTINGS_SCREENS: &[(&str, &str)] = &[
    ("account", "/me/account"),
    ("notifications", "/me/notifications"),
    ("apps", "/settings/apps"),
    ("general", "/settings/general"),
    ("members", "/me/members"),
    ("invites", "/settings/invites"),
    ("audit", "/settings/audit"),
    ("access", "/settings/access"),
    ("connectors", "/connectors"),
    ("skills", "/settings/skills"),
    ("keys", "/usage"),
    ("storage", "/settings/storage"),
    ("computers", "/settings/devices"),
    ("devices", "/settings/devices"),
    ("usage", "/usage"),
    ("import", "/settings/import"),
    ("media", "/settings/media"),
    ("approvals", "/me/approvals"),
    ("right_hand", "/settings/right-hand"),
    ("roles", "/settings/roles"),
    ("vault", "/settings/vault"),
    ("about", "/me/about"),
];

/// A settings address with a sign-in's result or an action only the website runs.
pub const WEB_ONLY_QUERIES: [&str; 6] = ["mail", "connected", "outcome", "review", "install", "delete"];

/// Where a workspace's page opens, when it needs nothing looked up first.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Screen {
    /// The app's path for it.
    pub to: Option<String>,
    /// The thread to open, which the app looks up.
    pub thread: Option<String>,
    /// The agent whose DM it is.
    pub agent: Option<String>,
    /// The person whose DM it is.
    pub person: Option<String>,
    /// The notification to open, which the app reads.
    pub notification: Option<String>,
}

/// Where an address opens: an app path, or the web page.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Link {
    pub href: Option<String>,
    pub web: Option<String>,
}

/// Whether an id is one the app may put in a path.
pub fn is_safe_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 80 && id.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '-')
}

/// Whether an address is one the web would serve.
pub fn is_http(url: &str) -> bool {
    let lower = url.trim().to_lowercase();
    lower.starts_with("http://") || lower.starts_with("https://")
}

/// A percent-encoded value, decoded; nothing when the encoding is broken.
pub fn decode_component(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'%' if index + 2 < bytes.len() => {
                let high = (bytes[index + 1] as char).to_digit(16);
                let low = (bytes[index + 2] as char).to_digit(16);
                match (high, low) {
                    (Some(high), Some(low)) => {
                        out.push((high * 16 + low) as u8);
                        index += 3;
                    }
                    _ => return String::new(),
                }
            }
            b'+' => {
                out.push(b' ');
                index += 1;
            }
            byte => {
                out.push(byte);
                index += 1;
            }
        }
    }
    String::from_utf8(out).unwrap_or_default()
}

/// A value as a URL carries it.
pub fn encode_component(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(byte as char),
            b' ' => out.push_str("%20"),
            other => out.push_str(&format!("%{other:02X}")),
        }
    }
    out
}

/// A query's values, decoded.
pub fn query_of(query: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for pair in query.split('&') {
        let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
        if key.is_empty() {
            continue;
        }
        out.push((decode_component(key), decode_component(&value.replace('+', " "))));
    }
    out
}

/// A value of the query, when it is there and not blank.
fn query_value<'a>(query: &'a [(String, String)], key: &str) -> Option<&'a str> {
    query.iter().find(|(known, _)| known == key).map(|(_, value)| value.as_str()).filter(|value| !value.is_empty())
}

/// A value of the query, when it is one the app may put in a path.
fn query_id<'a>(query: &'a [(String, String)], key: &str) -> Option<&'a str> {
    query_value(query, key).filter(|value| is_safe_id(value))
}

/// The `/link` address that carries a screen, encoded, leaving out what is empty.
pub fn link_href(params: &[(String, String)]) -> String {
    let pairs: Vec<String> = params
        .iter()
        .filter(|(_, value)| !value.is_empty())
        .map(|(key, value)| format!("{}={}", encode_component(key), encode_component(value)))
        .collect();
    if pairs.is_empty() { "/link".to_owned() } else { format!("/link?{}", pairs.join("&")) }
}

/// Whether a query carries an action only the website runs.
pub fn is_web_only_query(query: &[(String, String)]) -> bool {
    query.iter().any(|(key, _)| WEB_ONLY_QUERIES.contains(&key.as_str()))
}

/// The app's screen for a settings section.
pub fn settings_screen(section: &str) -> Option<&'static str> {
    SETTINGS_SCREENS.iter().find(|(known, _)| *known == section).map(|(_, screen)| *screen)
}

/// Whether a path is one of the app's own screens outside a workspace.
pub fn is_own_path(path: &str) -> bool {
    let inside = path.trim_matches('/');
    if inside == "reset-password" || inside == "signup" {
        return true;
    }
    let parts: Vec<&str> = inside.split('/').collect();
    parts.len() == 2 && parts[0] == "invite" && !parts[1].is_empty()
}

/// The decoded segments of a path.
pub fn path_parts(path: &str) -> Vec<String> {
    path.split('/').filter(|part| !part.is_empty()).map(decode_component).collect()
}

/// Whether a text is a small number an issue or a version may be.
fn is_number(text: &str) -> bool {
    !text.is_empty() && text.len() <= 9 && text.chars().all(|ch| ch.is_ascii_digit())
}

/// Where a workspace's page opens, when the app has a screen for it.
pub fn workspace_screen(rest: &[String], query: &[(String, String)]) -> Option<Screen> {
    let page = rest.first().map(String::as_str).unwrap_or("");
    let id = rest.get(1).map(String::as_str);
    let sub = rest.get(2).map(String::as_str);
    let message = query_id(query, "m");
    let open = query_id(query, "open");
    let widget = query_id(query, "widget");

    // A thread open in a conversation's panel.
    if (page == "c" || page == "dm") && query_id(query, "thread").is_some() {
        return Some(Screen { thread: query_id(query, "thread").map(str::to_owned), ..Screen::default() });
    }

    let path = match page {
        "" | "home" => match widget {
            Some(widget) => format!("/widget/{widget}"),
            None => "/".to_owned(),
        },
        "dashboards" => match widget {
            Some(widget) => format!("/widget/{widget}"),
            None => match id {
                None => "/dashboards".to_owned(),
                Some(id) if is_safe_id(id) => format!("/board/{id}"),
                Some(_) => return None,
            },
        },
        "c" => match id {
            Some(id) if is_safe_id(id) => match message {
                Some(message) => format!("/chat/{id}?m={message}"),
                None => format!("/chat/{id}"),
            },
            _ => return None,
        },
        "dm" => {
            let sub = sub.filter(|sub| is_safe_id(sub))?;
            return match id {
                Some("agent") => Some(Screen { agent: Some(sub.to_owned()), ..Screen::default() }),
                Some("person") => Some(Screen { person: Some(sub.to_owned()), ..Screen::default() }),
                _ => None,
            };
        }
        "threads" => match id {
            None => match open {
                Some(open) => return Some(Screen { thread: Some(open.to_owned()), ..Screen::default() }),
                None => "/conversations/threads".to_owned(),
            },
            Some(id) if is_safe_id(id) => return Some(Screen { thread: Some(id.to_owned()), ..Screen::default() }),
            Some(_) => return None,
        },
        "agents" => match id {
            Some("new") => "/new-agent".to_owned(),
            Some(id) if is_safe_id(id) => match sub {
                Some("memory") => format!("/memory?agent={id}"),
                _ => format!("/agent/{id}"),
            },
            _ => return None,
        },
        "approvals" => match open {
            Some(open) => format!("/approval/{open}"),
            None => "/activity".to_owned(),
        },
        "notifications" => match open {
            Some(open) => return Some(Screen { notification: Some(open.to_owned()), ..Screen::default() }),
            None => "/activity".to_owned(),
        },
        "issues" => match id.or(open) {
            None => "/issues".to_owned(),
            Some(number) if is_number(number) => format!("/issues/{number}"),
            Some(_) => return None,
        },
        "proposals" => "/proposals".to_owned(),
        "task-manager" => match query_id(query, "task") {
            Some(task) => format!("/task-manager/{task}"),
            None => "/task-manager".to_owned(),
        },
        "routines" => match open {
            Some(open) => format!("/routines/{open}"),
            None => "/routines".to_owned(),
        },
        "search" => "/search".to_owned(),
        "drive" => match query_id(query, "artifact") {
            Some(artifact) => match query_value(query, "v") {
                Some(version) if is_number(version) => format!("/file/{artifact}?v={version}"),
                _ => format!("/file/{artifact}"),
            },
            None => match id {
                None => "/drive".to_owned(),
                Some(id) if is_safe_id(id) => match message {
                    Some(message) => format!("/file/{id}?m={message}"),
                    None => format!("/file/{id}"),
                },
                Some(_) => return None,
            },
        },
        "wiki" => match id {
            None => "/wiki".to_owned(),
            Some(id) if !id.is_empty() && id.len() <= 200 => format!("/wiki/{}", encode_component(id)),
            Some(_) => return None,
        },
        "members" => "/me/members".to_owned(),
        "settings" => {
            let id = id?;
            if is_web_only_query(query) {
                return None;
            }
            if (id == "members" || id == "invites") && query_id(query, "request").is_some() {
                return Some(Screen {
                    to: Some(format!("/join-requests?request={}", query_id(query, "request").unwrap_or_default())),
                    ..Screen::default()
                });
            }
            if (id == "computers" || id == "devices") && sub.is_some() {
                let sub = sub.unwrap_or_default();
                if sub == "android-setup" || sub == "iphone-setup" {
                    let machine = query_id(query, "machine").or_else(|| query_id(query, "computer"));
                    return Some(Screen {
                        to: Some(match machine {
                            Some(machine) => format!("/settings/devices/{sub}?machine={machine}"),
                            None => format!("/settings/devices/{sub}"),
                        }),
                        ..Screen::default()
                    });
                }
                return if is_safe_id(sub) {
                    Some(Screen { to: Some(format!("/settings/devices/{sub}")), ..Screen::default() })
                } else {
                    None
                };
            }
            return settings_screen(id).map(|screen| Screen { to: Some(screen.to_owned()), ..Screen::default() });
        }
        _ => return None,
    };
    Some(Screen { to: Some(path), ..Screen::default() })
}

/// The app's path a screen opens straight away, when it has one.
pub fn screen_to(screen: &Screen) -> Option<String> {
    screen.to.clone()
}

/// The address a `/link` carries for a screen.
pub fn screen_params(org: &str, web: &str, screen: &Screen) -> Vec<(String, String)> {
    let mut params: Vec<(String, String)> =
        vec![("org".to_owned(), org.to_owned()), ("web".to_owned(), web.to_owned())];
    for (key, value) in [
        ("to", screen.to.as_deref()),
        ("thread", screen.thread.as_deref()),
        ("agent", screen.agent.as_deref()),
        ("person", screen.person.as_deref()),
        ("notification", screen.notification.as_deref()),
    ] {
        if let Some(value) = value {
            params.push((key.to_owned(), value.to_owned()));
        }
    }
    params
}

/// Where a web address opens: the app's path, or the web page.
pub fn app_link(url: &str, current: Option<&str>) -> Option<Link> {
    if !is_http(url) {
        return None;
    }
    let rest = url.trim().split_once("://").map(|(_, rest)| rest).unwrap_or("");
    let (rest, query) = rest.split_once('?').map_or((rest, ""), |(rest, query)| (rest, query));
    let (authority, tail) = rest.split_once('/').map_or((rest, ""), |(authority, tail)| (authority, tail));
    if authority.is_empty() {
        return None;
    }
    let path = format!("/{tail}");
    if is_own_path(&path) {
        let href = if query.is_empty() { path } else { format!("{path}?{query}") };
        return Some(Link { href: Some(href), web: None });
    }
    let web = if query.is_empty() { path.clone() } else { format!("{path}?{query}") };
    let parts = path_parts(&path);
    if parts.first().map(String::as_str) != Some("org") || !parts.get(1).is_some_and(|org| is_safe_id(org)) {
        return Some(Link { web: Some(web), href: None });
    }
    let org = parts[1].clone();
    let Some(screen) = workspace_screen(&parts[2..], &query_of(query)) else {
        return Some(Link { web: Some(web), href: None });
    };
    if let (Some(to), Some(current)) = (screen_to(&screen), current) {
        if org == current {
            return Some(Link { href: Some(to), web: None });
        }
    }
    Some(Link { href: Some(link_href(&screen_params(&org, &web, &screen))), web: None })
}

/// The origin of an address, lowercased.
fn origin(url: &str) -> Option<String> {
    let trimmed = url.trim();
    let rest = trimmed.split_once("://").map(|(scheme, rest)| (scheme.to_lowercase(), rest))?;
    let authority = rest.1.split(['/', '?', '#']).next().unwrap_or("");
    if authority.is_empty() { None } else { Some(format!("{}://{}", rest.0, authority.to_lowercase())) }
}

/// A link in a message to this server's own page: the app's screen for it, or nothing for another site.
pub fn own_link(url: &str, server: &str, current: Option<&str>) -> Option<String> {
    let here = origin(server)?;
    if origin(url)? != here {
        return None;
    }
    app_link(url, current).and_then(|link| link.href)
}

/// The workspace a `/link` opens in: its own when the person is in it, else theirs, else its web page.
pub fn link_workspace(org: Option<&str>, web: Option<&str>, org_ids: &[String], current: &str) -> String {
    match org.filter(|org| is_safe_id(org)) {
        None => current.to_owned(),
        Some(org) if org_ids.iter().any(|id| id == org) => org.to_owned(),
        Some(_) => safe_web(web),
    }
}

/// A path that may be opened: one starting at the root, never a protocol-relative address.
pub fn safe_web(path: Option<&str>) -> String {
    match path {
        Some(path) if path.starts_with('/') && !path.starts_with("//") => path.to_owned(),
        _ => "/".to_owned(),
    }
}

/// The address of a conversation at a message, with its thread when it is not the channel itself.
pub fn chat_href(channel: &str, thread: Option<&str>, message: Option<&str>) -> String {
    let mut params: Vec<String> = Vec::new();
    if let Some(thread) = thread.filter(|thread| !thread.is_empty() && *thread != channel) {
        params.push(format!("thread={thread}"));
    }
    if let Some(message) = message.filter(|message| !message.is_empty()) {
        params.push(format!("m={message}"));
    }
    if params.is_empty() { format!("/chat/{channel}") } else { format!("/chat/{channel}?{}", params.join("&")) }
}

/// Summary rows for the card.
pub fn summary(link: &Link) -> Vec<(&'static str, String)> {
    vec![
        ("href", link.href.clone().unwrap_or_default()),
        ("web", link.web.clone().unwrap_or_default()),
        ("app", link.href.is_some().to_string()),
        ("sections", SETTINGS_SCREENS.len().to_string()),
    ]
}

/// The state the card reads.
pub fn view(url: &str, current: Option<&str>) -> Value {
    let link = app_link(url, current);
    json!({
        "url": url,
        "href": link.as_ref().and_then(|link| link.href.clone()),
        "web": link.as_ref().and_then(|link| link.web.clone()),
        "app": link.as_ref().is_some_and(|link| link.href.is_some()),
        "line": link.as_ref().and_then(|link| link.href.clone().or_else(|| link.web.clone())),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn query(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
        pairs.iter().map(|(key, value)| ((*key).to_owned(), (*value).to_owned())).collect()
    }

    #[test]
    fn the_settings_sections() {
        assert_eq!(SETTINGS_SCREENS.len(), 22);
        assert_eq!(settings_screen("general"), Some("/settings/general"));
        assert_eq!(settings_screen("keys"), Some("/usage"));
        assert_eq!(settings_screen("devices"), Some("/settings/devices"));
        assert_eq!(settings_screen("nowhere"), None);
        assert_eq!(WEB_ONLY_QUERIES.len(), 6);
    }

    #[test]
    fn the_ids_and_the_addresses() {
        assert!(is_safe_id("abc-123_X"));
        assert!(!is_safe_id(""));
        assert!(!is_safe_id("a/b"));
        assert!(!is_safe_id(&"a".repeat(81)));
        assert!(is_http("https://agentes.chat/x"));
        assert!(is_http("HTTP://x"));
        assert!(!is_http("agenteschat://chat/1"));
        assert_eq!(origin("https://Agentes.Chat:443/a?b=1"), Some("https://agentes.chat:443".to_owned()));
        assert_eq!(origin("nonsense"), None);
    }

    #[test]
    fn the_query() {
        let query = query_of("m=abc&x=a%20b&plus=a+b&&blank=");
        assert_eq!(query[0], ("m".to_owned(), "abc".to_owned()));
        assert_eq!(query[1].1, "a b");
        assert_eq!(query[2].1, "a b");
        assert_eq!(query.len(), 4);
        assert_eq!(query[3].1, "");
        assert!(query_of("").is_empty());
        assert_eq!(encode_component("a b/c"), "a%20b%2Fc");
        assert_eq!(decode_component("a%20b%2Fc"), "a b/c");
        // a broken encoding gives nothing rather than a guess
        assert_eq!(decode_component("%zz"), "");
    }

    #[test]
    fn the_link_address() {
        assert_eq!(link_href(&[]), "/link");
        assert_eq!(link_href(&query(&[("org", "o1"), ("web", "/org/o1/c/x")])), "/link?org=o1&web=%2Forg%2Fo1%2Fc%2Fx");
        // empty values are left out
        assert_eq!(link_href(&query(&[("org", "o1"), ("m", "")])), "/link?org=o1");
        assert!(is_web_only_query(&query(&[("mail", "1")])));
        assert!(!is_web_only_query(&query(&[("m", "1")])));
    }

    #[test]
    fn the_paths() {
        assert!(is_own_path("/invite/abc"));
        assert!(is_own_path("/reset-password"));
        assert!(is_own_path("/signup/"));
        assert!(!is_own_path("/invite"));
        assert!(!is_own_path("/invite/a/b"));
        assert_eq!(path_parts("/org/o1/c/x"), ["org", "o1", "c", "x"]);
        assert_eq!(path_parts("/"), Vec::<String>::new());
    }

    #[test]
    fn a_workspaces_home_and_chats() {
        let home = workspace_screen(&[], &[]).unwrap();
        assert_eq!(home.to.as_deref(), Some("/"));
        let chat = workspace_screen(&["c".to_owned(), "chan".to_owned()], &query(&[("m", "msg")])).unwrap();
        assert_eq!(chat.to.as_deref(), Some("/chat/chan?m=msg"));
        // a thread open in the panel needs a lookup, not a path
        let panel = workspace_screen(&["c".to_owned(), "chan".to_owned()], &query(&[("thread", "t1")])).unwrap();
        assert_eq!(panel.thread.as_deref(), Some("t1"));
        assert!(panel.to.is_none());
        // an unsafe id has no screen
        assert!(workspace_screen(&["c".to_owned(), "a/b".to_owned()], &[]).is_none());
    }

    #[test]
    fn the_agents_the_drive_and_the_wiki() {
        assert_eq!(workspace_screen(&["agents".to_owned()], &[]).unwrap().to.as_deref(), Some("/new-agent"));
        assert_eq!(
            workspace_screen(&["agents".to_owned(), "a1".to_owned(), "memory".to_owned()], &[]).unwrap().to.as_deref(),
            Some("/memory?agent=a1")
        );
        let dm = workspace_screen(&["dm".to_owned(), "agent".to_owned(), "a1".to_owned()], &[]).unwrap();
        assert_eq!(dm.agent.as_deref(), Some("a1"));
        let person = workspace_screen(&["dm".to_owned(), "person".to_owned(), "u1".to_owned()], &[]).unwrap();
        assert_eq!(person.person.as_deref(), Some("u1"));
        assert_eq!(workspace_screen(&["drive".to_owned()], &[]).unwrap().to.as_deref(), Some("/drive"));
        assert_eq!(
            workspace_screen(&["drive".to_owned()], &query(&[("artifact", "a1"), ("v", "3")])).unwrap().to.as_deref(),
            Some("/file/a1?v=3")
        );
        assert_eq!(
            workspace_screen(&["wiki".to_owned(), "A B".to_owned()], &[]).unwrap().to.as_deref(),
            Some("/wiki/A%20B")
        );
    }

    #[test]
    fn the_settings_addresses() {
        assert_eq!(
            workspace_screen(&["settings".to_owned(), "general".to_owned()], &[]).unwrap().to.as_deref(),
            Some("/settings/general")
        );
        // a sign-in's result is the website's
        assert!(workspace_screen(&["settings".to_owned(), "general".to_owned()], &query(&[("mail", "1")])).is_none());
        // a join request opens on top of the requests
        let request =
            workspace_screen(&["settings".to_owned(), "members".to_owned()], &query(&[("request", "r1")])).unwrap();
        assert_eq!(request.to.as_deref(), Some("/join-requests?request=r1"));
        // a phone's setup names the computer it plugs into
        let setup = workspace_screen(
            &["settings".to_owned(), "devices".to_owned(), "iphone-setup".to_owned()],
            &query(&[("machine", "m1")]),
        )
        .unwrap();
        assert_eq!(setup.to.as_deref(), Some("/settings/devices/iphone-setup?machine=m1"));
        assert!(workspace_screen(&["settings".to_owned(), "nowhere".to_owned()], &[]).is_none());
    }

    #[test]
    fn an_address_that_opens_the_app() {
        let link = app_link("https://agentes.chat/org/o1/c/chan?m=msg", Some("o1")).unwrap();
        assert_eq!(link.href.as_deref(), Some("/chat/chan?m=msg"));
        assert!(link.web.is_none());
        // another workspace goes through /link
        let link = app_link("https://agentes.chat/org/o2/c/chan", Some("o1")).unwrap();
        assert!(link.href.as_deref().unwrap().starts_with("/link?"));
        assert!(link.href.as_deref().unwrap().contains("org=o2"));
        // a page the app has no screen for opens on the web
        let link = app_link("https://agentes.chat/org/o1/nowhere", Some("o1")).unwrap();
        assert_eq!(link.web.as_deref(), Some("/org/o1/nowhere"));
        assert!(link.href.is_none());
        // another site, or something that is not the web at all
        assert_eq!(app_link("https://evil.test/x", None).unwrap().web.as_deref(), Some("/x"));
        assert!(app_link("agenteschat://chat/1", None).is_none());
    }

    #[test]
    fn the_apps_own_pages() {
        let link = app_link("https://agentes.chat/invite/abc?x=1").unwrap();
        assert_eq!(link.href.as_deref(), Some("/invite/abc?x=1"));
        assert_eq!(app_link("https://agentes.chat/reset-password").unwrap().href.as_deref(), Some("/reset-password"));
    }

    #[test]
    fn a_link_of_this_server() {
        let server = "https://agentes.chat";
        assert_eq!(own_link("https://agentes.chat/org/o1/c/chan", server, Some("o1")).as_deref(), Some("/chat/chan"));
        // another site is not ours, and a screen with nothing to open has no href
        assert_eq!(own_link("https://evil.test/org/o1", server, None), None);
        assert_eq!(own_link("https://agentes.chat/org/o1/nowhere", server, None), None);
    }

    #[test]
    fn which_workspace_a_link_opens() {
        let ids = vec!["o1".to_owned(), "o2".to_owned()];
        assert_eq!(link_workspace(Some("o2"), None, &ids, "o1"), "o2");
        assert_eq!(link_workspace(Some("o9"), Some("/x"), &ids, "o1"), "/x");
        assert_eq!(link_workspace(Some("o9"), Some("//evil"), &ids, "o1"), "/");
        assert_eq!(link_workspace(None, None, &ids, "o1"), "o1");
        assert_eq!(safe_web(Some("/a?b=1")), "/a?b=1");
        assert_eq!(safe_web(Some("a")), "/");
        assert_eq!(safe_web(None), "/");
    }

    #[test]
    fn a_conversations_address() {
        assert_eq!(chat_href("c1", None, None), "/chat/c1");
        assert_eq!(chat_href("c1", Some("c1"), Some("m1")), "/chat/c1?m=m1");
        assert_eq!(chat_href("c1", Some("t1"), Some("m1")), "/chat/c1?thread=t1&m=m1");
        assert_eq!(chat_href("c1", Some("t1"), None), "/chat/c1?thread=t1");
    }

    #[test]
    fn the_state() {
        let state = view("https://agentes.chat/org/o1/c/chan", Some("o1"));
        assert_eq!(state["href"], "/chat/chan");
        assert_eq!(state["app"], true);
        assert_eq!(state["line"], "/chat/chan");
        let web = view("https://agentes.chat/org/o1/nowhere", None);
        assert_eq!(web["app"], false);
        assert_eq!(web["line"], "/org/o1/nowhere");
        assert_eq!(summary(&Link { href: Some("/x".to_owned()), web: None }).len(), 4);
    }
}
