#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `apps/mobile/src/lib/server-choice.ts` and
//! `packages/client/src/lib/server.ts` (Apache 2.0): the servers a phone is signed in to, the places those sign-ins
//! are kept under, and what follows a server that moves.
//!
//! A place is one account's sign-in on a server: the server's address for the first account there, `address#id` for
//! each other one. It names what the phone keeps (sessions, prefixes, accounts) and is never an address to fetch —
//! `server_of` strips the id. A server that answers at another port moves every saved place with it, so nobody is
//! signed out; each server's session keeps its own prefix, and a prefix has one owner, so two servers made to share
//! one are separated. A tapped push opens on the place it names, or switches to it. Only `botInsights` uses this.
//!
//! `bdots_human_check` owns `origin_of`; `bdots_app_accounts` lists accounts of this host, not of remote servers.

use std::collections::BTreeMap;

use serde_json::{Value, json};

/// The longest id of another account's place.
pub const PLACE_ID_MAX: usize = 64;

/// The longest account id kept.
pub const MAX_ACCOUNT_ID: usize = 200;

/// The longest name or email kept.
pub const MAX_TEXT: usize = 320;

/// Who is signed in at a place, as the phone last saw them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlaceAccount {
    pub id: String,
    pub name: String,
    pub email: String,
}

/// What the phone keeps per place.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Saved {
    pub place: String,
    pub signed_in: Vec<String>,
    pub prefixes: BTreeMap<String, String>,
    pub accounts: BTreeMap<String, PlaceAccount>,
}

/// Choosing a server or following a connect link.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConnectPlan {
    pub moves: bool,
    pub sign_out: bool,
    pub token: Option<String>,
}

/// Where a tapped push opens.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PushPlace {
    Here,
    Switch(String),
    Gone,
}

/// The server a place is on.
pub fn server_of(place: &str) -> &str {
    place.split_once('#').map_or(place, |(server, _)| server)
}

/// Whether an id is one a place may carry.
fn place_id_ok(id: &str) -> bool {
    (1..=PLACE_ID_MAX).contains(&id.len()) && id.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '-')
}

/// Whether a scheme is one an address may name.
fn is_scheme(scheme: &str) -> bool {
    let mut chars = scheme.chars();
    match chars.next() {
        Some(first) if first.is_ascii_alphabetic() => {}
        _ => return false,
    }
    chars.all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '+' | '.' | '-'))
}

/// An authority split into its host and its port.
fn split_authority(authority: &str) -> Option<(String, Option<u16>)> {
    if authority.starts_with('[') {
        let close = authority.find(']')?;
        let host = authority[..=close].to_owned();
        let rest = &authority[close + 1..];
        if rest.is_empty() {
            return Some((host, None));
        }
        let port = rest.strip_prefix(':')?;
        if port.is_empty() {
            return Some((host, None));
        }
        return Some((host, Some(port.parse().ok()?)));
    }
    match authority.rsplit_once(':') {
        Some((host, port)) => {
            if port.is_empty() {
                Some((host.to_owned(), None))
            } else {
                Some((host.to_owned(), Some(port.parse().ok()?)))
            }
        }
        None => Some((authority.to_owned(), None)),
    }
}

/// Whether a host is this computer's loopback.
fn loopback_host(host: &str) -> bool {
    if host == "localhost" || host == "::1" {
        return true;
    }
    let octets: Vec<u8> = host.split('.').filter_map(|part| part.parse().ok()).collect();
    octets.len() == 4 && octets[0] == 127
}

/// Whether a host is the local network, which a development build may reach over plain http.
fn local_host(host: &str) -> bool {
    if host == "localhost" || host.ends_with(".local") {
        return true;
    }
    let octets: Vec<u8> = host.split('.').filter_map(|part| part.parse().ok()).collect();
    if octets.len() != 4 {
        return false;
    }
    matches!(octets.as_slice(), [127, ..] | [10, ..] | [192, 168, ..] | [172, 16..=31, ..])
}

/// An origin, without its default port.
fn origin(scheme: &str, host: &str, port: Option<u16>, default: u16) -> String {
    let host = host.to_ascii_lowercase();
    match port {
        Some(port) if port != default => format!("{scheme}://{host}:{port}"),
        _ => format!("{scheme}://{host}"),
    }
}

/// `agentes.tail1234.ts.net` or `https://chat.example.com/login` → the server's origin; null when it can't be one.
pub fn normalize_server(input: &str, allow_http: bool) -> Option<String> {
    let raw = input.trim();
    if raw.is_empty() || raw.chars().any(char::is_whitespace) {
        return None;
    }
    let (scheme, rest, schemed) = match raw.split_once("://") {
        Some((scheme, rest)) if is_scheme(scheme) => (scheme.to_ascii_lowercase(), rest, true),
        Some(_) => return None,
        None => ("https".to_owned(), raw, false),
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    if authority.is_empty() || authority.contains('@') {
        return None;
    }
    let (host, port) = split_authority(authority)?;
    if host.is_empty() {
        return None;
    }
    let name = host.trim_start_matches('[').trim_end_matches(']').to_ascii_lowercase();
    if !schemed && allow_http && loopback_host(&name) {
        return Some(origin("http", &host, port, 80));
    }
    if scheme == "https" {
        return Some(origin("https", &host, port, 443));
    }
    if scheme != "http" || !(allow_http && local_host(&name)) {
        return None;
    }
    Some(origin("http", &host, port, 80))
}

/// `https://box.tail1234.ts.net` → `box.tail1234.ts.net`, with the port when it isn't the default.
pub fn server_host(server: &str) -> String {
    let rest = server.trim().split_once("://").map_or(server.trim(), |(_, rest)| rest);
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    let lowercase = server.trim().to_ascii_lowercase();
    match split_authority(authority) {
        Some((host, Some(port)))
            if !(lowercase.starts_with("https://") && port == 443)
                && !(lowercase.starts_with("http://") && port == 80) =>
        {
            format!("{}:{}", host.to_ascii_lowercase(), port)
        }
        Some((host, _)) => host.to_ascii_lowercase(),
        None => server.trim().to_owned(),
    }
}

/// Another account's place on a server.
pub fn place_for(server: &str, id: &str) -> String {
    format!("{server}#{id}")
}

/// A saved place as the app takes it: its server normalized, its id kept when it is one; null for anything else.
pub fn place_from(raw: &str) -> Option<String> {
    let (address, id) = match raw.split_once('#') {
        Some((address, id)) => (address, Some(id)),
        None => (raw, None),
    };
    let server = normalize_server(address, true)?;
    match id {
        None => Some(server),
        Some(id) if place_id_ok(id) => Some(place_for(&server, id)),
        Some(_) => None,
    }
}

/// The place the app is on: the one the person chose, else the build's.
pub fn current_server(saved: Option<&str>, build: &str) -> String {
    saved.and_then(place_from).unwrap_or_else(|| build.to_owned())
}

/// What the phone keeps per place, with every place on `old` moved to `next`.
pub fn moved_saved(saved: &Saved, old: &str, next: &str) -> Saved {
    let moved = |target: &str| -> String {
        if server_of(target) == old { format!("{next}{}", &target[old.len()..]) } else { target.to_owned() }
    };
    let mut signed_in: Vec<String> = Vec::new();
    for place in &saved.signed_in {
        let place = moved(place);
        if !signed_in.contains(&place) {
            signed_in.push(place);
        }
    }
    Saved {
        place: moved(&saved.place),
        signed_in,
        prefixes: saved.prefixes.iter().map(|(key, value)| (moved(key), value.clone())).collect(),
        accounts: saved.accounts.iter().map(|(key, value)| (moved(key), value.clone())).collect(),
    }
}

/// FNV-1a of a server's address, in hex: only for the prefixes installs already use.
pub fn server_slug(server: &str) -> String {
    let mut hash: u32 = 0x811c_9dc5;
    for unit in server.encode_utf16() {
        hash ^= u32::from(unit);
        hash = hash.wrapping_mul(0x0100_0193);
    }
    format!("{hash:08x}")
}

/// The prefix each server's session is stored under, read from storage or made on the first launch.
pub fn prefixes_from(raw: Option<&str>, current: &str, base: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let parsed = raw.and_then(|text| serde_json::from_str::<Value>(text).ok());
    if let Some(object) = parsed.as_ref().and_then(Value::as_object) {
        let mut owned: Vec<String> = Vec::new();
        for (server, prefix) in object {
            let Some(prefix) = prefix.as_str() else { continue };
            if prefix.is_empty() || owned.iter().any(|seen| seen == prefix) {
                continue;
            }
            if !prefix.chars().all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '-')) {
                continue;
            }
            owned.push(prefix.to_owned());
            out.insert(server.clone(), prefix.to_owned());
        }
        return out;
    }
    out.insert(current.to_owned(), base.to_owned());
    out
}

/// The servers signed in to keep the prefix made from their address, so nobody signs in again.
pub fn claimed_prefixes(
    prefixes: &BTreeMap<String, String>,
    signed_in: &[String],
    base: &str,
) -> BTreeMap<String, String> {
    let mut out = prefixes.clone();
    let mut owned: Vec<String> = out.values().cloned().collect();
    for server in signed_in {
        let prefix = format!("{base}_{}", server_slug(server));
        if out.contains_key(server) || owned.contains(&prefix) {
            continue;
        }
        owned.push(prefix.clone());
        out.insert(server.clone(), prefix);
    }
    out
}

/// The prefixes with one for `target`, made from `random_id` rather than its address.
pub fn with_prefix(
    prefixes: &BTreeMap<String, String>,
    target: &str,
    base: &str,
    random_id: &str,
) -> BTreeMap<String, String> {
    let mut out = prefixes.clone();
    if !out.contains_key(target) {
        out.insert(target.to_owned(), format!("{base}_{random_id}"));
    }
    out
}

/// The name a per-server value or file is kept under: the plain name for the app's original server.
pub fn per_server_name(name: &str, prefix: &str, base: &str) -> String {
    if prefix == base {
        return name.to_owned();
    }
    match prefix.strip_prefix(base).and_then(|rest| rest.strip_prefix('_')) {
        Some(tail) if !tail.is_empty() => format!("{name}.{tail}"),
        _ => name.to_owned(),
    }
}

/// A server's session cookie for a request to `url`: nothing when the address is on another origin.
pub fn cookie_to(url: &str, server: &str, cookie: &str) -> String {
    let here = crate::bdots_human_check::origin_of(url);
    let there = crate::bdots_human_check::origin_of(server);
    match (here, there) {
        (Some(here), Some(there)) if here == there => cookie.to_owned(),
        _ => String::new(),
    }
}

/// The places this phone is signed in to, in the order they were added, from storage.
pub fn server_list_from(raw: Option<&str>) -> Vec<String> {
    let parsed = raw.and_then(|text| serde_json::from_str::<Value>(text).ok());
    let Some(items) = parsed.as_ref().and_then(Value::as_array) else { return Vec::new() };
    let mut out: Vec<String> = Vec::new();
    for item in items {
        if let Some(place) = item.as_str().and_then(place_from) {
            if !out.contains(&place) {
                out.push(place);
            }
        }
    }
    out
}

/// The list without a place.
pub fn without_server(list: &[String], server: &str) -> Vec<String> {
    list.iter().filter(|place| place.as_str() != server).cloned().collect()
}

/// Choosing a server or following a connect link: the app moves to it, every other server stays signed in.
pub fn connect_plan(current: &str, server: &str, token: Option<&str>, signed_in_there: bool) -> ConnectPlan {
    ConnectPlan {
        moves: server != current,
        sign_out: signed_in_there && token.is_some(),
        token: token.map(str::to_owned),
    }
}

/// A text field kept to its longest.
fn text_field(value: Option<&Value>, max: usize) -> String {
    value.and_then(Value::as_str).map(|text| text.chars().take(max).collect()).unwrap_or_default()
}

/// The accounts by place, from storage: anything else dropped.
pub fn accounts_from(raw: Option<&str>) -> BTreeMap<String, PlaceAccount> {
    let mut out = BTreeMap::new();
    let parsed = raw.and_then(|text| serde_json::from_str::<Value>(text).ok());
    let Some(object) = parsed.as_ref().and_then(Value::as_object) else { return out };
    for (saved, value) in object {
        let Some(place) = place_from(saved) else { continue };
        let id = value.get("id").and_then(Value::as_str).unwrap_or("");
        if id.is_empty() || id.len() > MAX_ACCOUNT_ID {
            continue;
        }
        out.insert(
            place,
            PlaceAccount {
                id: id.to_owned(),
                name: text_field(value.get("name"), 200),
                email: text_field(value.get("email"), MAX_TEXT),
            },
        );
    }
    out
}

/// The place where `user_id` is already signed in on the server of `place`, when it is another one.
pub fn twin_place(
    place: &str,
    user_id: &str,
    signed_in: &[String],
    accounts: &BTreeMap<String, PlaceAccount>,
) -> Option<String> {
    let server = server_of(place);
    signed_in
        .iter()
        .find(|other| {
            other.as_str() != place
                && server_of(other) == server
                && accounts.get(*other).is_some_and(|account| account.id == user_id)
        })
        .cloned()
}

/// The other accounts this phone is signed in to on the server of `place`, by id.
pub fn shared_accounts(place: &str, signed_in: &[String], accounts: &BTreeMap<String, PlaceAccount>) -> Vec<String> {
    let server = server_of(place);
    let mut out: Vec<String> = Vec::new();
    for other in signed_in {
        if other == place || server_of(other) != server {
            continue;
        }
        if let Some(account) = accounts.get(other) {
            if !out.contains(&account.id) {
                out.push(account.id.clone());
            }
        }
    }
    out
}

/// Where a tapped push opens: here, on another place, or gone.
pub fn push_place(
    push_server: Option<&str>,
    current: &str,
    signed_in: &[String],
    who_user: Option<&str>,
    accounts: &BTreeMap<String, PlaceAccount>,
) -> PushPlace {
    let here = server_of(current);
    let server = push_server.and_then(|server| normalize_server(server, true)).unwrap_or_else(|| here.to_owned());
    let there: Vec<String> = signed_in.iter().filter(|place| server_of(place) == server).cloned().collect();
    let places: Vec<String> = if server == here && !there.iter().any(|place| place == current) {
        std::iter::once(current.to_owned()).chain(there.iter().cloned()).collect()
    } else {
        there.clone()
    };
    if let Some(user) = who_user {
        if !places.is_empty() && places.iter().all(|place| accounts.contains_key(place)) {
            return match places.iter().find(|place| accounts.get(*place).is_some_and(|account| account.id == user)) {
                Some(theirs) if theirs == current => PushPlace::Here,
                Some(theirs) => PushPlace::Switch(theirs.clone()),
                None => PushPlace::Gone,
            };
        }
    }
    if server == here {
        return PushPlace::Here;
    }
    match there.first() {
        Some(first) => PushPlace::Switch(first.clone()),
        None => PushPlace::Gone,
    }
}

/// The server to open after leaving one: the next still signed in, or none.
pub fn server_after(signed_in: &[String], leaving: &str) -> Option<String> {
    signed_in.iter().find(|place| place.as_str() != leaving).cloned()
}

/// Where "back" goes from the sign-in of a server added while signed in elsewhere.
pub fn server_to_return(signed_in: &[String], current: &str, came: Option<&str>) -> Option<String> {
    match came {
        Some(came) if came != current && signed_in.iter().any(|place| place == came) => Some(came.to_owned()),
        _ => server_after(signed_in, current),
    }
}

/// The state the card reads, from what the phone has saved.
pub fn view(saved: &Saved, current: &str) -> Value {
    let slug = server_slug(current);
    let prefix = saved.prefixes.get(current).cloned().unwrap_or_default();
    let plan = connect_plan(current, "https://beta.example", None, saved.signed_in.len() > 1);
    let pushed = push_place(Some("alpha.example"), current, &saved.signed_in, Some("a2"), &saved.accounts);
    let slot = current.split_once('#').map(|(_, id)| id.to_owned());
    let twins = twin_place(current, "a1", &saved.signed_in, &saved.accounts);
    let shared = shared_accounts(current, &saved.signed_in, &saved.accounts);
    json!({
        "headline": format!("{} · {} place{}", server_host(current), saved.signed_in.len(), if saved.signed_in.len() == 1 { "" } else { "s" }),
        "tone": if saved.signed_in.is_empty() { "secondary" } else { "accent" },
        "icon": "server.rack",
        "place": saved.place,
        "server": server_of(current),
        "host": server_host(current),
        "slug": slug,
        "prefix": prefix,
        "signedIn": saved.signed_in,
        "accounts": saved.accounts.iter().map(|(place, account)| json!({
            "place": place,
            "id": account.id,
            "name": account.name,
            "email": account.email,
        })).collect::<Vec<_>>(),
        "name": per_server_name("session", &prefix, "codync"),
        "cookie": cookie_to("https://alpha.example/api/x", current, "__Host-session=1"),
        "otherCookie": cookie_to("https://alpha.example.evil.example/api/x", current, "__Host-session=1"),
        "plan": { "moves": plan.moves, "signOut": plan.sign_out, "token": plan.token },
        "pushed": match &pushed {
            PushPlace::Here => json!({"kind": "here", "place": null}),
            PushPlace::Switch(place) => json!({"kind": "switch", "place": place}),
            PushPlace::Gone => json!({"kind": "gone", "place": null}),
        },
        "twin": twins,
        "shared": shared,
        "after": server_after(&saved.signed_in, current),
        "returnTo": server_to_return(&saved.signed_in, current, None),
        "slot": slot,
        "line": format!("{} · {}", server_host(current), slug),
        "summary": [
            { "key": "places", "value": saved.signed_in.len().to_string() },
            { "key": "prefixes", "value": saved.prefixes.len().to_string() },
            { "key": "accounts", "value": saved.accounts.len().to_string() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn account(id: &str, name: &str) -> PlaceAccount {
        PlaceAccount { id: id.to_owned(), name: name.to_owned(), email: String::new() }
    }

    fn signed_in() -> Vec<String> {
        vec![
            "https://alpha.example".to_owned(),
            "https://alpha.example#a1".to_owned(),
            "https://beta.example".to_owned(),
        ]
    }

    fn accounts() -> BTreeMap<String, PlaceAccount> {
        BTreeMap::from([
            ("https://alpha.example".to_owned(), account("a1", "Ada")),
            ("https://alpha.example#a1".to_owned(), account("a2", "Bea")),
        ])
    }

    #[test]
    fn constants() {
        assert_eq!(PLACE_ID_MAX, 64);
        assert_eq!(MAX_ACCOUNT_ID, 200);
        assert_eq!(MAX_TEXT, 320);
    }

    #[test]
    fn an_address_becomes_an_origin() {
        assert_eq!(normalize_server("example.com", true).as_deref(), Some("https://example.com"));
        assert_eq!(normalize_server("https://Example.com/login?x", true).as_deref(), Some("https://example.com"));
        assert_eq!(normalize_server("https://example.com:8443/x", true).as_deref(), Some("https://example.com:8443"));
        // a default port goes
        assert_eq!(normalize_server("https://example.com:443", true).as_deref(), Some("https://example.com"));
        // http only where a development build allows it
        assert_eq!(normalize_server("http://example.com", false), None);
        assert_eq!(normalize_server("http://example.com", true), None);
        assert_eq!(normalize_server("http://127.0.0.1:4310", true).as_deref(), Some("http://127.0.0.1:4310"));
        assert_eq!(normalize_server("localhost:3000", true).as_deref(), Some("http://localhost:3000"));
        assert_eq!(normalize_server("http://192.168.1.4:8080", true).as_deref(), Some("http://192.168.1.4:8080"));
        // nothing that can't be an address
        assert_eq!(normalize_server("has space.example", true), None);
        assert_eq!(normalize_server("ftp://example.com", true), None);
        assert_eq!(normalize_server("https://user:pass@example.com", true), None);
        assert_eq!(normalize_server("", true), None);
    }

    #[test]
    fn the_host_with_its_port() {
        assert_eq!(server_host("https://Box.example.com/x"), "box.example.com");
        assert_eq!(server_host("https://box.example.com:8443"), "box.example.com:8443");
        assert_eq!(server_host("https://box.example.com:443"), "box.example.com");
        assert_eq!(server_host("not an address"), "not an address");
    }

    #[test]
    fn a_place_and_its_server() {
        assert_eq!(server_of("https://alpha.example#a1"), "https://alpha.example");
        assert_eq!(server_of("https://alpha.example"), "https://alpha.example");
        assert_eq!(place_for("https://alpha.example", "a1"), "https://alpha.example#a1");
        // a saved place is normalized, its id kept
        assert_eq!(place_from("Alpha.example#a1").as_deref(), Some("https://alpha.example#a1"));
        assert_eq!(place_from("alpha.example").as_deref(), Some("https://alpha.example"));
        // an id that isn't one drops the place
        assert_eq!(place_from("https://alpha.example#bad id"), None);
        assert_eq!(place_from("https://alpha.example#"), None);
        // the current place falls back to the build's
        assert_eq!(current_server(Some("alpha.example#a1"), "https://build.example"), "https://alpha.example#a1");
        assert_eq!(current_server(Some("bad id"), "https://build.example"), "https://build.example");
    }

    #[test]
    fn a_server_that_moves() {
        let saved = Saved {
            place: "https://alpha.example#a1".to_owned(),
            signed_in: vec!["https://alpha.example".to_owned(), "https://alpha.example#a1".to_owned()],
            prefixes: BTreeMap::from([("https://alpha.example#a1".to_owned(), "codync_old".to_owned())]),
            accounts: BTreeMap::from([("https://alpha.example#a1".to_owned(), account("a1", "Ada"))]),
        };
        let moved = moved_saved(&saved, "https://alpha.example", "https://alpha.example:8443");
        assert_eq!(moved.place, "https://alpha.example:8443#a1");
        assert_eq!(
            moved.signed_in,
            ["https://alpha.example:8443".to_owned(), "https://alpha.example:8443#a1".to_owned(),]
        );
        assert_eq!(moved.prefixes["https://alpha.example:8443#a1"], "codync_old");
        assert_eq!(moved.accounts["https://alpha.example:8443#a1"].name, "Ada");
        // a place on another server stays
        let untouched = moved_saved(&saved, "https://other.example", "https://third.example");
        assert_eq!(untouched.place, saved.place);
        // the same, twice, leaves one
        let twice = moved_saved(
            &moved_saved(&saved, "https://alpha.example", "https://alpha.example"),
            "https://alpha.example",
            "https://alpha.example",
        );
        assert_eq!(twice.signed_in.len(), 2);
    }

    #[test]
    fn the_server_slug() {
        assert_eq!(server_slug("").len(), 8);
        assert_eq!(server_slug("https://alpha.example"), server_slug("https://alpha.example"));
        assert_ne!(server_slug("https://alpha.example"), server_slug("https://beta.example"));
        // FNV-1a of nothing is the offset basis
        assert_eq!(server_slug(""), "811c9dc5");
    }

    #[test]
    fn the_prefixes_and_their_owners() {
        let fresh = prefixes_from(None, "https://alpha.example", "codync");
        assert_eq!(fresh["https://alpha.example"], "codync");
        // a stored map keeps only well-made, unique prefixes
        let raw = r#"{"https://a.example":"one","https://b.example":"one","https://c.example":"bad prefix","https://d.example":"four"}"#;
        let kept = prefixes_from(Some(raw), "https://alpha.example", "codync");
        assert_eq!(kept.len(), 2);
        assert!(kept.contains_key("https://a.example"));
        assert!(kept.contains_key("https://d.example"));
        // an unreadable map is a first launch
        assert_eq!(prefixes_from(Some("not json"), "https://alpha.example", "codync").len(), 1);
        assert_eq!(prefixes_from(Some("[]"), "https://alpha.example", "codync").len(), 1);

        let claimed = claimed_prefixes(&fresh, &signed_in(), "codync");
        assert!(claimed["https://alpha.example#a1"].starts_with("codync_"));
        assert_eq!(claimed["https://alpha.example#a1"].len(), "codync_".len() + 8);
        assert_eq!(claimed["https://alpha.example"], "codync");
        // one already owned by another server is not taken again
        let owned = BTreeMap::from([(
            "https://other.example".to_owned(),
            format!("codync_{}", server_slug("https://beta.example")),
        )]);
        let claimed = claimed_prefixes(&owned, &["https://beta.example".to_owned()], "codync");
        assert!(!claimed.contains_key("https://beta.example"));
    }

    #[test]
    fn a_prefix_for_a_new_server_and_its_names() {
        let empty = BTreeMap::new();
        let with = with_prefix(&empty, "https://alpha.example", "codync", "r1");
        assert_eq!(with["https://alpha.example"], "codync_r1");
        // an existing prefix stays
        let same = with_prefix(&with, "https://alpha.example", "codync", "r2");
        assert_eq!(same["https://alpha.example"], "codync_r1");
        // the original server keeps the plain name, another gets its own
        assert_eq!(per_server_name("history.json", "codync", "codync"), "history.json");
        assert_eq!(per_server_name("history.json", "codync_r1", "codync"), "history.json.r1");
        assert_eq!(per_server_name("history.json", "other", "codync"), "history.json");
    }

    #[test]
    fn a_cookie_only_goes_to_its_origin() {
        assert_eq!(cookie_to("https://alpha.example/api", "https://alpha.example", "c=1"), "c=1");
        assert_eq!(cookie_to("https://alpha.example.evil.example/api", "https://alpha.example", "c=1"), "");
        assert_eq!(cookie_to("https://beta.example/api", "https://alpha.example", "c=1"), "");
        assert_eq!(cookie_to("not an address", "https://alpha.example", "c=1"), "");
    }

    #[test]
    fn the_stored_places() {
        let raw = r#"["alpha.example","https://alpha.example","beta.example#a1","bad id","1.2.3.4#"]"#;
        let list = server_list_from(Some(raw));
        assert_eq!(list, ["https://alpha.example", "https://beta.example#a1"]);
        assert!(server_list_from(None).is_empty());
        assert!(server_list_from(Some("{}")).is_empty());
        let without = without_server(&list, "https://alpha.example");
        assert_eq!(without, ["https://beta.example#a1"]);
    }

    #[test]
    fn choosing_and_connecting() {
        let plan = connect_plan("https://alpha.example", "https://beta.example", Some("t"), true);
        assert!(plan.moves);
        assert!(plan.sign_out);
        assert_eq!(plan.token.as_deref(), Some("t"));
        let plan = connect_plan("https://alpha.example", "https://alpha.example", None, true);
        assert!(!plan.moves);
        assert!(!plan.sign_out);
        assert_eq!(plan.token, None);
    }

    #[test]
    fn the_accounts_by_place() {
        let raw = r#"{
            "alpha.example": {"id": "a1", "name": "Ada", "email": "ada@example.com"},
            "alpha.example#a1": {"id": "a2", "name": 5},
            "beta.example": {"name": "no id"},
            "gamma.example": {"id": ""}
        }"#;
        let accounts = accounts_from(Some(raw));
        assert_eq!(accounts.len(), 2);
        assert_eq!(accounts["https://alpha.example"].id, "a1");
        assert_eq!(accounts["https://alpha.example#a1"].name, "");
        assert!(accounts_from(Some("[]")).is_empty());
    }

    #[test]
    fn twins_and_shared_accounts() {
        let signed = signed_in();
        let accounts = accounts();
        // the first place already has a1
        assert_eq!(
            twin_place("https://alpha.example#a1", "a1", &signed, &accounts).as_deref(),
            Some("https://alpha.example")
        );
        assert_eq!(
            twin_place("https://alpha.example", "a2", &signed, &accounts).as_deref(),
            Some("https://alpha.example#a1")
        );
        // nobody else is signed in as this one
        assert_eq!(twin_place("https://alpha.example", "a9", &signed, &accounts), None);
        assert_eq!(shared_accounts("https://alpha.example", &signed, &accounts), ["a2"]);
    }

    #[test]
    fn where_a_push_opens() {
        let signed = signed_in();
        let accounts = accounts();
        // a push with no server is the current one
        assert_eq!(push_place(None, "https://alpha.example", &signed, None, &accounts), PushPlace::Here);
        // another server switches to its first place
        assert_eq!(
            push_place(Some("beta.example"), "https://alpha.example", &signed, None, &accounts),
            PushPlace::Switch("https://beta.example".to_owned())
        );
        // it names whose: that account's place
        assert_eq!(
            push_place(Some("alpha.example"), "https://alpha.example", &signed, Some("a2"), &accounts),
            PushPlace::Switch("https://alpha.example#a1".to_owned())
        );
        // the account signed in here, here
        assert_eq!(
            push_place(Some("alpha.example"), "https://alpha.example", &signed, Some("a1"), &accounts),
            PushPlace::Here
        );
        // an account this phone doesn't know there is gone
        assert_eq!(
            push_place(Some("alpha.example"), "https://alpha.example#a1", &signed, Some("a9"), &accounts),
            PushPlace::Gone
        );
        // a server it isn't signed in to is gone
        assert_eq!(
            push_place(Some("gamma.example"), "https://alpha.example", &signed, None, &accounts),
            PushPlace::Gone
        );
    }

    #[test]
    fn leaving_and_going_back() {
        let signed = signed_in();
        assert_eq!(server_after(&signed, "https://alpha.example").as_deref(), Some("https://alpha.example#a1"));
        assert_eq!(server_after(&["https://alpha.example".to_owned()], "https://alpha.example"), None);
        // back goes to where it came from when still signed in there
        assert_eq!(
            server_to_return(&signed, "https://beta.example", Some("https://alpha.example")).as_deref(),
            Some("https://alpha.example")
        );
        // otherwise any other
        assert_eq!(
            server_to_return(&signed, "https://beta.example", Some("https://gone.example")).as_deref(),
            Some("https://alpha.example")
        );
        // a first sign-in has nowhere to go back to
        assert_eq!(server_to_return(&["https://beta.example".to_owned()], "https://beta.example", None), None);
    }

    #[test]
    fn the_state() {
        let saved = Saved {
            place: "https://alpha.example#a1".to_owned(),
            signed_in: signed_in(),
            prefixes: BTreeMap::from([
                ("https://alpha.example".to_owned(), "codync".to_owned()),
                ("https://alpha.example#a1".to_owned(), "codync_r1".to_owned()),
            ]),
            accounts: accounts(),
        };
        let state = view(&saved, "https://alpha.example#a1");
        assert_eq!(state["host"], "alpha.example");
        assert_eq!(state["place"], "https://alpha.example#a1");
        assert_eq!(state["signedIn"].as_array().unwrap().len(), 3);
        assert_eq!(state["slot"], "a1");
        assert_eq!(state["prefix"], "codync_r1");
        assert_eq!(state["name"], "session.r1");
        assert_eq!(state["cookie"], "__Host-session=1");
        assert_eq!(state["otherCookie"], "");
        assert_eq!(state["pushed"]["kind"], "here");
        assert_eq!(state["shared"][0], "a1");
        assert_eq!(state["summary"][0]["key"], "places");
        assert!(state["line"].as_str().unwrap().starts_with("alpha.example · "));
        assert_eq!(state["plan"]["signOut"], false);
    }
}
