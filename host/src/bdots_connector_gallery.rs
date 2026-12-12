#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `apps/mobile/src/features/connectors/logic.ts` (Apache 2.0): the connectors
//! gallery on the phone — its suggestions, the catalog's shelves, how a service connects, the marks it draws, and the
//! answer the browser brings back from a sign-in.
//!
//! Suggestions are the everyday tools, the first ready here and not connected yet featured. The catalog is drawn as
//! shelves, one per category, in the web's order. A vendor's server signs in; our catalog's connectors take a sign-in,
//! a key, or either. An authorize URL carries a `state`, and the browser's return carries a code or an error. Only
//! `botInsights` uses this.
//!
//! `bdots_connectors` owns the web's category icons and connector names; `bdots_auth_return` owns query strings.

use serde_json::{Value, json};

/// Suggestions, in order: the tools a team reaches for every day.
pub const SUGGESTED: &[&str] =
    &["instagram", "sentry", "notion", "linear", "github", "figma", "canva", "slack", "hubspot", "drive", "stripe"];

/// Categories in the order their shelves stand.
pub const CATEGORIES: &[&str] =
    &["dev", "product", "docs", "data", "payments", "sales", "support", "marketing", "automation", "social"];

/// Where the browser brings the answer back.
pub const APP_RETURN_URL: &str = "agenteschat://connectors/oauth";

/// A tool a connector brings.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tool {
    pub sensitive: bool,
}

/// A catalog service, or a vendor's server, as the gallery reads it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Connector {
    pub id: String,
    pub label: String,
    pub description: String,
    pub category: String,
    /// `catalog` or `remote_mcp`.
    pub kind: String,
    pub tools: Vec<Tool>,
    /// `oauth`, `api_key`…
    pub auth: Vec<String>,
    pub oauth_configured: bool,
    pub server_url: Option<String>,
    pub icon_url: Option<String>,
    pub available: bool,
    pub soon: bool,
    /// Reaches the service only through Composio.
    pub composio_only: bool,
}

/// The organization's live connection to a catalog service.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Connected {
    pub def_id: Option<String>,
    /// A server connected by its address.
    pub custom: bool,
    /// GitHub through the app's own installations.
    pub via_github_app: bool,
}

/// What the browser brought back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AuthAnswer {
    Code { state: String, code: String, installation_id: Option<u64> },
    Error(String),
}

/// Whether a path is a one-color brand mark the server serves.
fn is_connector_mark(path: &str) -> bool {
    mark_named(path, "/connectors/")
}

/// Whether a path is a mark in its maker's colors the server serves.
fn is_own_mark(path: &str) -> bool {
    mark_named(path, "/brands/")
}

/// A `/prefix/name.svg` path whose name is letters, digits and hyphens.
fn mark_named(path: &str, prefix: &str) -> bool {
    let Some(rest) = path.strip_prefix(prefix) else { return false };
    let Some(name) = rest.strip_suffix(".svg") else { return false };
    !name.is_empty() && name.chars().all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '-')
}

/// Whether a path is a server's own icon, as the backend serves it.
fn is_server_icon(path: &str) -> bool {
    let Some(rest) = path.strip_prefix("/api/app/connector-icons/") else { return false };
    let Some((stem, ext)) = rest.rsplit_once('.') else { return false };
    if !matches!(ext, "jpg" | "png" | "webp") {
        return false;
    }
    let parts: Vec<&str> = stem.split('/').collect();
    let hex_or_dash = |part: &&str| !part.is_empty() && part.chars().all(|ch| ch.is_ascii_hexdigit() || ch == '-');
    parts.len() == 3
        && hex_or_dash(&parts[0])
        && hex_or_dash(&parts[1])
        && parts[2].len() == 16
        && parts[2].chars().all(|ch| ch.is_ascii_hexdigit())
}

/// The organization's live connection to a catalog service.
pub fn connection_of<'a>(def: &Connector, items: &'a [Connected]) -> Option<&'a Connected> {
    items.iter().find(|item| item.def_id.as_deref() == Some(def.id.as_str()))
}

/// What an admin does with a connected account: rename it, sign it in again, add another.
pub fn account_actions(item: &Connected) -> Vec<&'static str> {
    if item.via_github_app {
        return vec!["rename"];
    }
    if item.custom { vec!["rename", "reconnect", "add"] } else { vec!["rename", "reconnect"] }
}

/// The catalog as shelves: each category in its order with the services offered in it.
pub fn catalog_shelves(offered: &[Connector]) -> Vec<(String, Vec<Connector>)> {
    CATEGORIES
        .iter()
        .filter_map(|category| {
            let defs: Vec<Connector> = offered.iter().filter(|def| def.category == *category).cloned().collect();
            if defs.is_empty() { None } else { Some(((*category).to_owned(), defs)) }
        })
        .collect()
}

/// The suggestions that can be connected here and aren't yet, in `SUGGESTED`'s order.
pub fn suggestions_of(catalog: &[Connector], items: &[Connected], count: usize) -> Vec<Connector> {
    let mut out = Vec::new();
    for id in SUGGESTED {
        let Some(def) = catalog.iter().find(|def| def.id == *id) else { continue };
        if def.available && connection_of(def, items).is_none() {
            out.push(def.clone());
        }
        if out.len() == count {
            break;
        }
    }
    out
}

/// Search over the name, id and description (and the text shown in the app's language).
pub fn search_connectors(list: &[Connector], query: &str, shown: &dyn Fn(&Connector) -> String) -> Vec<Connector> {
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return list.to_vec();
    }
    list.iter()
        .filter(|def| {
            let haystack = format!("{} {} {} {}", def.label, def.id, def.description, shown(def)).to_lowercase();
            haystack.contains(&query)
        })
        .cloned()
        .collect()
}

/// The icon of a catalog service's category, on the phone's set.
pub fn service_icon(category: &str) -> &'static str {
    match category {
        "dev" => "code",
        "product" => "issue",
        "docs" => "doc",
        "data" => "chart",
        "payments" => "wallet",
        "sales" => "target",
        "support" => "help",
        "marketing" => "sparkle",
        "automation" => "bolt",
        "social" => "members",
        _ => "plug",
    }
}

/// The gallery's tiles: the ones that open first, "Soon" last.
pub fn gallery_tiles(list: &[Connector], items: &[Connected], composio: bool) -> Vec<(Connector, bool, bool, bool)> {
    let mut tiles: Vec<(Connector, bool, bool, bool)> = list
        .iter()
        .filter(|def| !def.composio_only || composio || connection_of(def, items).is_some())
        .map(|def| {
            let connected = connection_of(def, items).is_some();
            (def.clone(), connected, (def.available && !def.soon) || connected, def.soon && !connected)
        })
        .collect();
    tiles.sort_by_key(|(_, _, opens, _)| !*opens);
    tiles
}

/// How a service connects on the phone: signing in in the browser, a key, or either.
pub fn connect_how(def: &Connector) -> &'static str {
    if def.kind == "remote_mcp" {
        return "signIn";
    }
    let sign_in = def.oauth_configured && def.auth.iter().any(|kind| kind == "oauth");
    let key = def.auth.iter().any(|kind| kind == "api_key");
    if sign_in && key {
        "either"
    } else if sign_in {
        "signIn"
    } else {
        "key"
    }
}

/// The state an authorize URL carries, to recognize the answer the browser brings back.
pub fn state_of(authorize_url: &str) -> Option<String> {
    if !authorize_url.contains("://") {
        return None;
    }
    crate::bdots_auth_return::query_param(authorize_url, "state")
}

/// What the browser brought back to the app.
pub fn auth_answer_of(url: &str) -> Option<AuthAnswer> {
    if !url.contains("://") {
        return None;
    }
    if let Some(error) = crate::bdots_auth_return::query_param(url, "error") {
        if !error.is_empty() {
            return Some(AuthAnswer::Error(error));
        }
    }
    let state = crate::bdots_auth_return::query_param(url, "state")?;
    let code = crate::bdots_auth_return::query_param(url, "code")?;
    let installation_id = installation_id_of(crate::bdots_auth_return::query_param(url, "installation_id").as_deref());
    Some(AuthAnswer::Code { state, code, installation_id })
}

/// The GitHub app's installation an answer carries, when it is one.
pub fn installation_id_of(value: Option<&str>) -> Option<u64> {
    value?.trim().parse::<u64>().ok().filter(|id| *id > 0 && *id <= 9_007_199_254_740_991)
}

/// A one-color brand icon's address on the server, or none.
pub fn icon_uri(base: &str, icon_url: Option<&str>) -> Option<String> {
    icon_url.filter(|path| is_connector_mark(path)).map(|path| format!("{base}{path}"))
}

/// A mark's address on the server when it keeps its maker's colors, or none.
pub fn own_mark_uri(base: &str, icon_url: Option<&str>) -> Option<String> {
    icon_url.filter(|path| is_own_mark(path)).map(|path| format!("{base}{path}"))
}

/// A server's own icon's address on the server, or none.
pub fn server_icon_uri(base: &str, image: Option<&str>) -> Option<String> {
    image.filter(|path| is_server_icon(path)).map(|path| format!("{base}{path}"))
}

/// Whether a service has a mark of its own to draw.
pub fn has_own_mark(def: Option<&Connector>, image: Option<&str>) -> bool {
    let icon = def.and_then(|def| def.icon_url.as_deref()).unwrap_or("");
    is_connector_mark(icon) || is_own_mark(icon) || image.is_some_and(is_server_icon)
}

/// A brand color we can trust ("#rrggbb"), else none.
pub fn brand_of(color: Option<&str>) -> Option<String> {
    let color = color?;
    let bytes = color.as_bytes();
    if bytes.len() == 7 && bytes[0] == b'#' && bytes[1..].iter().all(|byte| byte.is_ascii_hexdigit()) {
        Some(color.to_owned())
    } else {
        None
    }
}

/// The RGB channels of a hex color ("#rrggbb" or "#rgb").
fn channels(hex: &str) -> Option<(f64, f64, f64)> {
    let body = hex.trim_start_matches('#');
    let full = if body.len() == 3 { body.chars().flat_map(|ch| [ch, ch]).collect::<String>() } else { body.to_owned() };
    if full.len() != 6 || !full.chars().all(|ch| ch.is_ascii_hexdigit()) {
        return None;
    }
    let value = u32::from_str_radix(&full, 16).ok()?;
    Some((f64::from((value >> 16) & 255), f64::from((value >> 8) & 255), f64::from(value & 255)))
}

/// Two hex colors mixed, `k` of the way from `a` to `b`.
pub fn mix_hex(a: &str, b: &str, k: f64) -> String {
    let (Some(a), Some(b)) = (channels(a), channels(b)) else { return a.to_owned() };
    let mix = |from: f64, to: f64| (from + (to - from) * k).round().clamp(0.0, 255.0) as u32;
    format!("#{:02x}{:02x}{:02x}", mix(a.0, b.0), mix(a.1, b.1), mix(a.2, b.2))
}

/// The suggestion card's strip: tones from the surface into the brand's color, deep last.
pub fn brand_tones(surface: &str, brand: &str) -> Vec<String> {
    [0.0, 0.1, 0.2, 0.34, 0.5].into_iter().map(|k| mix_hex(surface, brand, k)).collect()
}

/// "GitHub" → "G", "Google Drive" → "GD": the monogram of a service without an icon.
pub fn monogram(label: &str) -> String {
    let words: Vec<&str> = label.split_whitespace().collect();
    let letters = if words.len() > 1 {
        format!("{}{}", words[0].chars().next().unwrap_or(' '), words[1].chars().next().unwrap_or(' '))
    } else {
        words.first().and_then(|word| word.chars().next()).unwrap_or('?').to_string()
    };
    letters.to_uppercase()
}

/// A plausible MCP server address: https only.
pub fn is_https_url(value: &str) -> bool {
    crate::bdots_human_check::origin_of(value.trim())
        .is_some_and(|origin| origin.starts_with("https://") && origin.len() > "https://".len())
}

/// What a service's page says of it before it is connected.
pub fn service_facts(def: &Connector) -> (Option<usize>, usize, &'static str, Option<String>) {
    let known = def.kind == "catalog" && !def.tools.is_empty();
    let host = if def.kind == "remote_mcp" {
        def.server_url.as_deref().and_then(|url| {
            let origin = crate::bdots_human_check::origin_of(url)?;
            let rest = origin.split_once("://").map_or(origin.as_str(), |(_, rest)| rest);
            if rest.is_empty() { None } else { Some(rest.to_owned()) }
        })
    } else {
        None
    };
    let tools = if known { Some(def.tools.len()) } else { None };
    let asks = if known { def.tools.iter().filter(|tool| tool.sensitive).count() } else { 0 };
    (tools, asks, connect_how(def), host)
}

/// "More in <category>": the others of its category it could connect, in the catalog's order.
pub fn related_services(def: &Connector, offered: &[Connector], max: usize) -> Vec<Connector> {
    offered.iter().filter(|other| other.category == def.category && other.id != def.id).take(max).cloned().collect()
}

/// The state the card reads.
pub fn view() -> Value {
    let catalog = vec![
        Connector {
            id: "slack".to_owned(),
            label: "Slack".to_owned(),
            description: "Channels".to_owned(),
            category: "dev".to_owned(),
            kind: "catalog".to_owned(),
            tools: vec![Tool { sensitive: false }, Tool { sensitive: true }],
            auth: vec!["oauth".to_owned()],
            oauth_configured: true,
            icon_url: Some("/connectors/slack.svg".to_owned()),
            available: true,
            ..Connector::default()
        },
        Connector {
            id: "sentry".to_owned(),
            label: "Sentry".to_owned(),
            description: "Errors".to_owned(),
            category: "dev".to_owned(),
            kind: "remote_mcp".to_owned(),
            auth: vec!["api_key".to_owned()],
            server_url: Some("https://mcp.sentry.dev/sse".to_owned()),
            icon_url: Some("/brands/sentry.svg".to_owned()),
            available: false,
            soon: true,
            ..Connector::default()
        },
        Connector {
            id: "notion".to_owned(),
            label: "Notion".to_owned(),
            description: "Docs".to_owned(),
            category: "docs".to_owned(),
            kind: "catalog".to_owned(),
            auth: vec!["api_key".to_owned()],
            available: true,
            composio_only: true,
            ..Connector::default()
        },
    ];
    let items = vec![Connected { def_id: Some("slack".to_owned()), ..Connected::default() }];
    let connected = connection_of(&catalog[0], &items);
    let tiles = gallery_tiles(&catalog, &items, false);
    let suggestions = suggestions_of(&catalog, &items, 3);
    let shelves = catalog_shelves(&catalog);
    let found = search_connectors(&catalog, " errors ", &|def: &Connector| def.label.clone());
    let facts = service_facts(&catalog[1]);
    let answer = auth_answer_of(&format!("{APP_RETURN_URL}?state=s1&code=c1&installation_id=42"));
    let brand = brand_of(Some("#4a154b")).unwrap_or_default();
    json!({
        "headline": format!("{} services · {} shelves", catalog.len(), shelves.len()),
        "tone": if connected.is_some() { "accent" } else { "secondary" },
        "icon": "plug",
        "shelves": shelves.iter().map(|(key, defs)| json!({ "key": key, "count": defs.len() })).collect::<Vec<_>>(),
        "suggestions": suggestions.iter().map(|def| def.id.clone()).collect::<Vec<_>>(),
        "tiles": tiles.iter().map(|(def, connected, opens, locked)| json!({
            "id": def.id, "connected": connected, "opens": opens, "locked": locked,
        })).collect::<Vec<_>>(),
        "found": found.first().map(|def| def.id.clone()),
        "actions": account_actions(&Connected { custom: true, ..Connected::default() }),
        "how": { "slack": connect_how(&catalog[0]), "githubApp": connect_how(&Connector { kind: "remote_mcp".to_owned(), ..Connector::default() }) },
        "state": state_of("https://box.example/oauth?state=s1"),
        "answer": match &answer {
            Some(AuthAnswer::Code { state, code, installation_id }) => json!({ "kind": "code", "state": state, "code": code, "installation": installation_id }),
            Some(AuthAnswer::Error(error)) => json!({ "kind": "error", "problem": error }),
            None => json!({ "kind": null }),
        },
        "installation": installation_id_of(Some("42")),
        "marks": {
            "icon": icon_uri("https://box.example", Some("/connectors/slack.svg")),
            "own": own_mark_uri("https://box.example", Some("/brands/slack.svg")),
            "server": server_icon_uri("https://box.example", Some("/api/app/connector-icons/ab/cd/0123456789abcdef.png")),
            "none": icon_uri("https://box.example", Some("/brands/slack.svg")),
        },
        "hasMark": has_own_mark(Some(&catalog[0]), None),
        "brand": brand,
        "tones": brand_tones("#ffffff", &brand),
        "monogram": monogram("Google Drive"),
        "https": is_https_url("https://mcp.sentry.dev/sse"),
        "facts": { "tools": facts.0, "asks": facts.1, "how": facts.2, "host": facts.3 },
        "related": related_services(&catalog[0], &catalog, 6).len(),
        "category": service_icon("docs"),
        "line": format!("{} shelves · {} tiles", shelves.len(), tiles.len()),
        "summary": [
            { "key": "services", "value": catalog.len().to_string() },
            { "key": "shelves", "value": shelves.len().to_string() },
            { "key": "connected", "value": items.len().to_string() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn connector(id: &str, category: &str) -> Connector {
        Connector {
            id: id.to_owned(),
            label: id.to_owned(),
            category: category.to_owned(),
            available: true,
            ..Connector::default()
        }
    }

    #[test]
    fn constants() {
        assert_eq!(SUGGESTED.len(), 11);
        assert_eq!(CATEGORIES.len(), 10);
        assert!(APP_RETURN_URL.starts_with("agenteschat://"));
    }

    #[test]
    fn a_connection_and_its_actions() {
        let def = connector("slack", "dev");
        let items = vec![
            Connected { def_id: Some("other".to_owned()), ..Connected::default() },
            Connected { def_id: Some("slack".to_owned()), custom: true, ..Connected::default() },
        ];
        assert!(connection_of(&def, &items).is_some());
        assert!(connection_of(&def, &items[..1]).is_none());
        assert_eq!(account_actions(&items[1]), ["rename", "reconnect", "add"]);
        assert_eq!(account_actions(&Connected::default()), ["rename", "reconnect"]);
        // through the app alone there is no sign-in to renew
        assert_eq!(
            account_actions(&Connected { via_github_app: true, custom: true, ..Connected::default() }),
            ["rename"]
        );
    }

    #[test]
    fn the_shelves_and_the_suggestions() {
        let catalog = vec![connector("slack", "dev"), connector("stripe", "payments"), connector("sentry", "dev")];
        let shelves = catalog_shelves(&catalog);
        assert_eq!(shelves.len(), 2);
        assert_eq!(shelves[0].0, "dev");
        assert_eq!(shelves[0].1.len(), 2);
        assert_eq!(shelves[1].0, "payments");
        // one already connected is no suggestion, and an unavailable one neither
        let mut catalog = catalog;
        catalog[2].available = false;
        let items = vec![Connected { def_id: Some("slack".to_owned()), ..Connected::default() }];
        let suggestions = suggestions_of(&catalog, &items, 3);
        assert_eq!(suggestions.len(), 1);
        assert_eq!(suggestions[0].id, "stripe");
        assert!(suggestions_of(&catalog, &items, 0).is_empty());
    }

    #[test]
    fn search_and_mailboxes() {
        let catalog = vec![connector("slack", "dev"), connector("stripe", "payments")];
        // whitespace and case don't matter
        assert_eq!(search_connectors(&catalog, "  STRIPE ", &|def| def.label.clone()).len(), 1);
        // the shown words count too
        let found = search_connectors(&catalog, "payments", &|def| def.category.clone());
        assert_eq!(found.len(), 1);
        assert_eq!(search_connectors(&catalog, "   ", &|_| String::new()).len(), 2);
    }

    #[test]
    fn the_tiles() {
        let mut soon = connector("sentry", "dev");
        soon.soon = true;
        soon.available = false;
        let mut composio = connector("notion", "docs");
        composio.composio_only = true;
        let catalog = vec![connector("slack", "dev"), soon, composio];
        let items = vec![Connected { def_id: Some("slack".to_owned()), ..Connected::default() }];
        let tiles = gallery_tiles(&catalog, &items, false);
        // Composio isn't here: that service isn't shown
        assert_eq!(tiles.len(), 2);
        // what opens first
        assert_eq!(tiles[0].0.id, "slack");
        assert!(tiles[0].1 && tiles[0].2 && !tiles[0].3);
        assert!(!tiles[1].2 && tiles[1].3);
        // connected by its address, even "soon", it opens
        let items = vec![
            Connected { def_id: Some("slack".to_owned()), ..Connected::default() },
            Connected { def_id: Some("sentry".to_owned()), custom: true, ..Connected::default() },
        ];
        let tiles = gallery_tiles(&catalog, &items, false);
        assert!(tiles.iter().find(|(def, _, _, _)| def.id == "sentry").unwrap().2);
    }

    #[test]
    fn how_it_connects() {
        let remote = Connector { kind: "remote_mcp".to_owned(), ..Connector::default() };
        assert_eq!(connect_how(&remote), "signIn");
        let either = Connector {
            auth: vec!["oauth".to_owned(), "api_key".to_owned()],
            oauth_configured: true,
            ..Connector::default()
        };
        assert_eq!(connect_how(&either), "either");
        let sign_in = Connector { auth: vec!["oauth".to_owned()], oauth_configured: true, ..Connector::default() };
        assert_eq!(connect_how(&sign_in), "signIn");
        // OAuth configured but not offered: a key
        let key = Connector { auth: vec!["api_key".to_owned()], oauth_configured: true, ..Connector::default() };
        assert_eq!(connect_how(&key), "key");
    }

    #[test]
    fn the_answer_from_the_browser() {
        assert_eq!(state_of("https://box.example/oauth?state=s1").as_deref(), Some("s1"));
        assert_eq!(state_of("not an address"), None);
        assert_eq!(state_of("https://box.example/oauth"), None);
        let answer = auth_answer_of("agenteschat://connectors/oauth?state=s1&code=c1").unwrap();
        assert_eq!(answer, AuthAnswer::Code { state: "s1".to_owned(), code: "c1".to_owned(), installation_id: None });
        let answer = auth_answer_of("agenteschat://connectors/oauth?state=s1&code=c1&installation_id=42").unwrap();
        assert_eq!(
            answer,
            AuthAnswer::Code { state: "s1".to_owned(), code: "c1".to_owned(), installation_id: Some(42) }
        );
        assert_eq!(
            auth_answer_of("agenteschat://connectors/oauth?error=denied").unwrap(),
            AuthAnswer::Error("denied".to_owned())
        );
        // nothing without a state and a code
        assert_eq!(auth_answer_of("agenteschat://connectors/oauth?state=s1"), None);
        assert_eq!(auth_answer_of("nope"), None);
        assert_eq!(installation_id_of(Some("42")), Some(42));
        assert_eq!(installation_id_of(Some("0")), None);
        assert_eq!(installation_id_of(Some("-1")), None);
        assert_eq!(installation_id_of(Some("abc")), None);
        assert_eq!(installation_id_of(None), None);
        // past what a number holds exactly
        assert_eq!(installation_id_of(Some("9007199254740992")), None);
    }

    #[test]
    fn the_marks() {
        let base = "https://box.example";
        assert_eq!(
            icon_uri(base, Some("/connectors/slack.svg")),
            Some("https://box.example/connectors/slack.svg".to_owned())
        );
        assert_eq!(icon_uri(base, Some("/brands/slack.svg")), None);
        assert_eq!(
            own_mark_uri(base, Some("/brands/slack.svg")),
            Some("https://box.example/brands/slack.svg".to_owned())
        );
        let server = "/api/app/connector-icons/ab/cd/0123456789abcdef.png";
        assert_eq!(server_icon_uri(base, Some(server)), Some(format!("{base}{server}")));
        assert_eq!(server_icon_uri(base, Some("/api/app/connector-icons/ab/cd/short.png")), None);
        assert_eq!(server_icon_uri(base, Some("/api/app/connector-icons/AB/cd/0123456789abcdef.png")), None);
        assert!(has_own_mark(
            Some(&Connector { icon_url: Some("/connectors/x.svg".to_owned()), ..Connector::default() }),
            None
        ));
        assert!(has_own_mark(None, Some(server)));
        assert!(!has_own_mark(None, None));
    }

    #[test]
    fn the_brand() {
        assert_eq!(brand_of(Some("#4A154B")).as_deref(), Some("#4A154B"));
        assert_eq!(brand_of(Some("#12345")), None);
        assert_eq!(brand_of(Some("4a154b")), None);
        assert_eq!(brand_of(None), None);
        assert_eq!(mix_hex("#ffffff", "#000000", 0.5), "#808080");
        assert_eq!(mix_hex("#000000", "#ffffff", 0.0), "#000000");
        assert_eq!(mix_hex("#000000", "#ffffff", 1.0), "#ffffff");
        // a color that isn't one comes back as it was
        assert_eq!(mix_hex("nope", "#ffffff", 0.5), "nope");
        let tones = brand_tones("#ffffff", "#4a154b");
        assert_eq!(tones.len(), 5);
        assert_eq!(tones[0], "#ffffff");
        assert_eq!(tones[4], mix_hex("#ffffff", "#4a154b", 0.5));
        assert_eq!(monogram("Google Drive"), "GD");
        assert_eq!(monogram("GitHub"), "G");
        assert_eq!(monogram("  slack "), "S");
        assert_eq!(monogram(""), "?");
    }

    #[test]
    fn an_https_address() {
        assert!(is_https_url("https://mcp.sentry.dev/sse"));
        assert!(is_https_url(" https://mcp.sentry.dev "));
        assert!(!is_https_url("http://mcp.sentry.dev"));
        assert!(!is_https_url("https://"));
        assert!(!is_https_url("mcp.sentry.dev"));
    }

    #[test]
    fn a_services_facts() {
        let catalog = Connector {
            kind: "catalog".to_owned(),
            tools: vec![Tool { sensitive: false }, Tool { sensitive: true }, Tool { sensitive: true }],
            auth: vec!["oauth".to_owned()],
            oauth_configured: true,
            ..Connector::default()
        };
        let facts = service_facts(&catalog);
        assert_eq!((facts.0, facts.1, facts.2, facts.3), (Some(3), 2, "signIn", None));
        // a vendor's server shows no tools until connected, and its host
        let remote = Connector {
            kind: "remote_mcp".to_owned(),
            server_url: Some("https://mcp.sentry.dev:8443/sse".to_owned()),
            ..Connector::default()
        };
        let facts = service_facts(&remote);
        assert_eq!((facts.0, facts.1, facts.2), (None, 0, "signIn"));
        assert_eq!(facts.3.as_deref(), Some("mcp.sentry.dev:8443"));
        // a server address that isn't one has no host
        let broken = Connector {
            kind: "remote_mcp".to_owned(),
            server_url: Some("not an address".to_owned()),
            ..Connector::default()
        };
        assert_eq!(service_facts(&broken).3, None);
        // related services stay in their category
        let offered = vec![connector("a", "dev"), connector("b", "dev"), connector("c", "docs"), connector("d", "dev")];
        let related = related_services(&offered[0], &offered, 1);
        assert_eq!(related.len(), 1);
        assert_eq!(related[0].id, "b");
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["shelves"].as_array().unwrap().len(), 2);
        assert_eq!(state["suggestions"].as_array().unwrap().len(), 1);
        assert_eq!(state["found"], "sentry");
        assert_eq!(state["answer"]["kind"], "code");
        assert_eq!(state["answer"]["installation"], 42);
        assert_eq!(state["marks"]["icon"], "https://box.example/connectors/slack.svg");
        assert_eq!(state["marks"]["none"], Value::Null);
        assert_eq!(state["hasMark"], true);
        assert_eq!(state["monogram"], "GD");
        assert_eq!(state["facts"]["host"], "mcp.sentry.dev");
        assert_eq!(state["category"], "doc");
        assert_eq!(state["summary"][0]["key"], "services");
    }
}
