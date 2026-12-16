#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `lib/guards.ts` (Apache 2.0): safe inputs, invitations and sign-in.
//!
//! Only same-site relative redirects (no open redirect to another host); only http(s) addresses, the only links the apps
//! open from what agents or people wrote; the shape of an invitation's mail proof and of an early-access token (43
//! base64url characters); the headers an early-access link's token rides on, and the value a provider sign-in keeps in
//! its state; the sign-in page that comes back to a place, with the address already known; where a sign-in leads (an
//! invitation, connecting an AI, creating an agent, authorizing an app); a workspace made and not yet set up; the
//! invitation a person with no workspace set up opens instead of making one; where `/` sends a signed-in person; and the
//! membership for an org route.
//!
//! Reuses `bdots_auth_return::percent_decode`, `bdots_auth_return::is_https`, `bdots_auth_return::is_http` and
//! `bdots_auth_return::query_param`. Only `botInsights` uses this.

use serde_json::{Value, json};

use crate::bdots_auth_return::{is_http, is_https, percent_decode, query_param};

/// The password sign-up's header with an early-access link's token.
pub const EARLY_ACCESS_HEADER: &str = "x-early-access";

/// The password sign-up's header with an email invitation's token.
pub const INVITATION_TOKEN_HEADER: &str = "x-invitation-token";

/// The password sign-up's header with the proof on an invitation's own email.
pub const INVITATION_MAIL_HEADER: &str = "x-invitation-mail";

/// The query parameter an invitation's own email puts its proof in.
pub const INVITATION_MAIL_PARAM: &str = "mail";

/// The characters of a proof or a token, as the server makes them.
pub const PROOF_CHARS: usize = 43;

/// Where a sign-in leads, read from its redirect alone.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SignIn {
    /// `invite`, `connect`, `create` or `authorize`.
    pub kind: &'static str,
    pub value: String,
}

/// One of a person's workspaces, as the guards read it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Org {
    pub id: String,
    /// `owner`, `member` or another.
    pub role: String,
    /// It carries an onboarding still to finish.
    pub onboarding: bool,
}

/// A person, as the guards read them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Me {
    pub organizations: Vec<Org>,
    /// The tokens of invitations waiting for their address, newest first.
    pub invitations: Vec<String>,
}

/// Where `/` sends a signed-in person.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Landing {
    Onboarding,
    Invitation(String),
    Org(String),
}

/// Whether a text holds what browsers drop or read as more than it is: control characters or a backslash.
pub fn has_unsafe_chars(text: &str) -> bool {
    text.chars().any(|ch| (ch as u32) < 0x20 || ch as u32 == 0x7f || ch == '\\')
}

/// Only same-site relative redirects: a path, refused when it starts with `//`, also decoded, or has control characters
/// or a backslash.
pub fn safe_redirect(value: Option<&str>) -> Option<String> {
    let value = value?;
    if !value.starts_with('/') || has_unsafe_chars(value) {
        return None;
    }
    let end = value.find(['?', '#']).unwrap_or(value.len());
    let path = value.get(..end)?;
    if path.starts_with("//") {
        return None;
    }
    let decoded = percent_decode(path);
    if decoded.starts_with("//") || has_unsafe_chars(&decoded) {
        return None;
    }
    Some(value.to_owned())
}

/// A value when it is an http(s) address, the only links the apps open from what agents or people wrote.
pub fn web_url(value: Option<&str>) -> Option<String> {
    let value = value?;
    (is_https(value) || is_http(value)).then(|| value.to_owned())
}

/// Whether a value has the shape of a proof or a token the server makes: 43 base64url characters.
pub fn is_proof(value: Option<&str>) -> Option<String> {
    let value = value?;
    (value.len() == PROOF_CHARS && value.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '-'))
        .then(|| value.to_owned())
}

/// The proof from an invitation link's `?mail=`, only in the shape the server makes.
pub fn invitation_mail_proof(value: Option<&str>) -> Option<String> {
    is_proof(value)
}

/// An early-access link's token (`/signup?access=`), only in the shape the server makes.
pub fn early_access_token(value: Option<&str>) -> Option<String> {
    is_proof(value)
}

/// The token on a request that signs up in place: the password form's, the phone's native Apple sign-in.
pub fn early_access_headers(token: Option<&str>) -> Vec<(&'static str, String)> {
    match token {
        Some(token) if !token.is_empty() => vec![(EARLY_ACCESS_HEADER, token.to_owned())],
        _ => Vec::new(),
    }
}

/// The token on a provider sign-in through the browser, kept in its state and read back on the callback.
pub fn state_value(token: Option<&str>) -> Option<String> {
    token.filter(|token| !token.is_empty()).map(str::to_owned)
}

/// A value as a query form carries it: letters, digits, `-`, `_`, `.` and `*` stay, a space is a `+`, the rest escaped.
pub fn form_encode(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b' ' => out.push('+'),
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'*' => out.push(char::from(byte)),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

/// The sign-in page that comes back to `redirect`, with the address the page before already knew filled in.
pub fn sign_in_path(redirect: &str, email: Option<&str>) -> String {
    let mut path = format!("/login?redirect={}", form_encode(redirect));
    if let Some(email) = email {
        path.push_str(&format!("&email={}", form_encode(email)));
    }
    path
}

/// Where a sign-in leads, read from its `redirect` alone: an invitation, connecting an AI, creating an agent, authorizing
/// an app. None for anywhere else.
pub fn sign_in_for(redirect: Option<&str>) -> Option<SignIn> {
    let redirect = redirect?;
    let end = redirect.find(['?', '#']).unwrap_or(redirect.len());
    let path = redirect.get(..end)?;
    if let Some(token) = path.strip_prefix("/invite/") {
        if !token.is_empty() && !token.contains('/') {
            return Some(SignIn { kind: "invite", value: token.to_owned() });
        }
    }
    if path == "/autorizar" {
        return Some(SignIn { kind: "authorize", value: "app".to_owned() });
    }
    let parts: Vec<&str> = path.trim_start_matches('/').trim_end_matches('/').split('/').collect();
    if parts.len() == 4 && parts[0] == "org" && !parts[1].is_empty() && parts[2] == "agents" && parts[3] == "new" {
        return Some(SignIn { kind: "create", value: "agent".to_owned() });
    }
    if query_param(redirect, "connect").as_deref() == Some("ai") {
        return Some(SignIn { kind: "connect", value: "ai".to_owned() });
    }
    None
}

/// A workspace this person made and hasn't finished setting up: never one they were invited into.
pub fn setting_up(org: &Org) -> bool {
    org.role == "owner" && org.onboarding
}

/// The invitation a person with no workspace set up opens instead of making one: the newest waiting for their address.
pub fn join_instead(me: &Me) -> Option<String> {
    if me.organizations.iter().any(|org| !setting_up(org)) {
        return None;
    }
    me.invitations.first().cloned()
}

/// The workspaces set up, in the order given.
pub fn ready_orgs(me: &Me) -> Vec<&Org> {
    me.organizations.iter().filter(|org| !setting_up(org)).collect()
}

/// The workspace `/` opens: the last one, or the first one, of those set up.
pub fn first_ready<'a>(me: &'a Me, last_org_id: Option<&str>) -> Option<&'a Org> {
    let ready = ready_orgs(me);
    ready.iter().find(|org| Some(org.id.as_str()) == last_org_id).copied().or_else(|| ready.first().copied())
}

/// Where `/` sends a signed-in person: a workspace set up, else an invitation waiting, else the onboarding.
pub fn landing_for(me: &Me, last_org_id: Option<&str>) -> Landing {
    if let Some(org) = first_ready(me, last_org_id) {
        return Landing::Org(org.id.clone());
    }
    match join_instead(me) {
        Some(token) => Landing::Invitation(token),
        None => Landing::Onboarding,
    }
}

/// The membership for an org route, or none when the person isn't a member.
pub fn membership_in<'a>(me: &'a Me, org_id: &str) -> Option<&'a Org> {
    me.organizations.iter().find(|org| org.id == org_id)
}

/// The state the card reads.
pub fn view() -> Value {
    let me = Me {
        organizations: vec![
            Org { id: "o1".to_owned(), role: "owner".to_owned(), onboarding: true },
            Org { id: "o2".to_owned(), role: "member".to_owned(), onboarding: false },
        ],
        invitations: vec!["tok-nuevo".to_owned()],
    };
    let studying = Me {
        organizations: vec![Org { id: "o1".to_owned(), role: "owner".to_owned(), onboarding: true }],
        invitations: vec!["tok-nuevo".to_owned()],
    };
    let alone = Me {
        organizations: vec![Org { id: "o1".to_owned(), role: "owner".to_owned(), onboarding: true }],
        ..Me::default()
    };
    let proof = "a".repeat(PROOF_CHARS);
    let landing = landing_for(&me, Some("o1"));
    let studying_landing = landing_for(&studying, None);
    let alone_landing = landing_for(&alone, None);
    let token = early_access_token(Some(&proof));
    json!({
        "headline": format!("{} chars · {} orgs", PROOF_CHARS, me.organizations.len()),
        "tone": "accent",
        "icon": "shield.lefthalf.filled",
        "limits": {
            "proofChars": PROOF_CHARS,
            "access": EARLY_ACCESS_HEADER,
            "invitation": INVITATION_TOKEN_HEADER,
            "mail": INVITATION_MAIL_HEADER,
            "mailParam": INVITATION_MAIL_PARAM,
        },
        "redirects": {
            "ok": safe_redirect(Some("/org/o1?tab=2#top")),
            "plain": safe_redirect(Some("/hola")),
            "open": safe_redirect(Some("//evil.example")),
            "decoded": safe_redirect(Some("/%2F%2Fevil.example")),
            "control": safe_redirect(Some("/a\tb")),
            "backslash": safe_redirect(Some("/a\\b")),
            "none": safe_redirect(None),
            "web": web_url(Some("https://codync.app/x")),
            "http": web_url(Some("http://localhost:8787")),
            "bad": web_url(Some("javascript:alert(1)")),
            "empty": web_url(None),
        },
        "proofs": {
            "mail": invitation_mail_proof(Some(&proof)),
            "token": token,
            "short": early_access_token(Some("abc")),
            "bad": early_access_token(Some(&"a".repeat(PROOF_CHARS - 1))),
            "none": invitation_mail_proof(None),
        },
        "headers": {
            "early": early_access_headers(Some(&proof)),
            "none": early_access_headers(None),
            "state": state_value(Some("t1")),
            "stateNone": state_value(Some("")),
        },
        "signin": {
            "path": sign_in_path("/org/o1", None),
            "email": sign_in_path("/org/o1", Some("ana@x.com")),
            "invite": sign_in_for(Some("/invite/tok1")),
            "connect": sign_in_for(Some("/hola?connect=ai")),
            "create": sign_in_for(Some("/org/o1/agents/new")),
            "authorize": sign_in_for(Some("/autorizar")),
            "none": sign_in_for(Some("/otra")),
            "empty": sign_in_for(None),
            "encoded": form_encode("a b~c"),
        },
        "workspaces": {
            "joining": join_instead(&studying),
            "setUp": join_instead(&me),
            "landing": match &landing { Landing::Org(id) => json!({ "kind": "org", "orgId": id }), _ => json!({ "kind": "?" }) },
            "studying": match &studying_landing { Landing::Invitation(token) => json!({ "kind": "invitation", "token": token }), _ => json!({ "kind": "?" }) },
            "alone": match &alone_landing { Landing::Onboarding => json!({ "kind": "onboarding" }), _ => json!({ "kind": "?" }) },
            "first": first_ready(&me, None).map(|org| org.id.clone()),
            "member": membership_in(&me, "o2").map(|org| org.role.clone()),
            "none": membership_in(&me, "o9").is_some(),
        },
        "checks": {
            "settingUp": me.organizations.iter().map(setting_up).collect::<Vec<_>>(),
            "ready": ready_orgs(&me).iter().map(|org| org.id.clone()).collect::<Vec<_>>(),
            "unsafe": [has_unsafe_chars("/ok"), has_unsafe_chars("/a\\b")],
        },
        "line": format!("{} · {}", PROOF_CHARS, me.organizations.len()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn proof() -> String {
        "b".repeat(PROOF_CHARS)
    }

    fn org(id: &str, role: &str, onboarding: bool) -> Org {
        Org { id: id.to_owned(), role: role.to_owned(), onboarding }
    }

    #[test]
    fn the_redirects() {
        // only same-site relative redirects, with no dropped characters or backslash
        assert_eq!(safe_redirect(Some("/org/o1?tab=2#top")).as_deref(), Some("/org/o1?tab=2#top"));
        assert_eq!(safe_redirect(Some("/")).as_deref(), Some("/"));
        assert_eq!(safe_redirect(Some("//evil.example")), None);
        assert_eq!(safe_redirect(Some("/%2F%2Fevil.example")), None);
        assert_eq!(safe_redirect(Some("/%2f%2fevil")), None);
        assert_eq!(safe_redirect(Some("/a\tb")), None);
        assert_eq!(safe_redirect(Some("/a\nb")), None);
        assert_eq!(safe_redirect(Some("/a\\b")), None);
        assert_eq!(safe_redirect(Some("/a%09b")), None);
        assert_eq!(safe_redirect(Some("https://x.dev")), None);
        assert_eq!(safe_redirect(Some("")), None);
        assert_eq!(safe_redirect(None), None);
        assert!(has_unsafe_chars("/a\u{7f}"));
        assert!(!has_unsafe_chars("/ok"));
        // only http(s) addresses open
        assert_eq!(web_url(Some("https://x.dev/a")).as_deref(), Some("https://x.dev/a"));
        assert_eq!(web_url(Some("http://localhost:1")).as_deref(), Some("http://localhost:1"));
        assert_eq!(web_url(Some("javascript:alert(1)")), None);
        assert_eq!(web_url(Some("ftp://x")), None);
        assert_eq!(web_url(Some("x")), None);
        assert_eq!(web_url(None), None);
    }

    #[test]
    fn the_proofs() {
        // 43 base64url characters, as the server makes them
        let good = proof();
        assert_eq!(invitation_mail_proof(Some(&good)).as_deref(), Some(good.as_str()));
        assert_eq!(early_access_token(Some(&good)).as_deref(), Some(good.as_str()));
        assert_eq!(is_proof(Some(&"a".repeat(PROOF_CHARS - 1))), None);
        assert_eq!(is_proof(Some(&"a".repeat(PROOF_CHARS + 1))), None);
        assert_eq!(is_proof(Some(&"é".repeat(PROOF_CHARS))), None);
        assert_eq!(is_proof(Some(&format!("{}{}", "a".repeat(PROOF_CHARS - 1), "+"))), None);
        assert_eq!(is_proof(None), None);
        let mixed = format!("{}{}{}", "a".repeat(40), "_", "b-");
        assert!(is_proof(Some(&mixed)).is_some());
        // the headers an early-access token rides on, and the state's value
        assert_eq!(early_access_headers(Some("t1")), [("x-early-access", "t1".to_owned())]);
        assert!(early_access_headers(None).is_empty());
        assert!(early_access_headers(Some("")).is_empty());
        assert_eq!(state_value(Some("t1")), Some("t1".to_owned()));
        assert_eq!(state_value(Some("")), None);
        assert_eq!(state_value(None), None);
    }

    #[test]
    fn the_signin() {
        // a value as a query form carries it
        assert_eq!(form_encode("a b"), "a+b");
        assert_eq!(form_encode("ana@x.com"), "ana%40x.com");
        assert_eq!(form_encode("a~b"), "a%7Eb");
        assert_eq!(form_encode("a-b_c.d*"), "a-b_c.d*");
        assert_eq!(form_encode("/org/o1"), "%2Forg%2Fo1");
        // the sign-in page that comes back to a place
        assert_eq!(sign_in_path("/org/o1", None), "/login?redirect=%2Forg%2Fo1");
        assert_eq!(sign_in_path("/org/o1", Some("ana@x.com")), "/login?redirect=%2Forg%2Fo1&email=ana%40x.com");
        // where a sign-in leads
        assert_eq!(sign_in_for(Some("/invite/tok1")), Some(SignIn { kind: "invite", value: "tok1".to_owned() }));
        assert_eq!(sign_in_for(Some("/invite/")), None);
        assert_eq!(sign_in_for(Some("/invite/a/b")), None);
        assert_eq!(sign_in_for(Some("/autorizar")), Some(SignIn { kind: "authorize", value: "app".to_owned() }));
        assert_eq!(sign_in_for(Some("/org/o1/agents/new")), Some(SignIn { kind: "create", value: "agent".to_owned() }));
        assert_eq!(sign_in_for(Some("/hola?connect=ai")), Some(SignIn { kind: "connect", value: "ai".to_owned() }));
        assert_eq!(sign_in_for(Some("/hola?connect=mail")), None);
        assert_eq!(sign_in_for(Some("/otra")), None);
        assert_eq!(sign_in_for(None), None);
        assert_eq!(sign_in_for(Some("/org/agents/new")), None);
    }

    #[test]
    fn the_workspaces() {
        // a workspace made and not yet set up
        assert!(setting_up(&org("o1", "owner", true)));
        assert!(!setting_up(&org("o1", "owner", false)));
        assert!(!setting_up(&org("o1", "member", true)));
        // where `/` lands, with an invitation waiting or the onboarding
        let me = Me {
            organizations: vec![org("o1", "owner", true), org("o2", "member", false)],
            invitations: vec!["tok".to_owned()],
        };
        assert_eq!(join_instead(&me), None);
        assert_eq!(landing_for(&me, Some("o1")), Landing::Org("o2".to_owned()));
        assert_eq!(landing_for(&me, Some("o2")), Landing::Org("o2".to_owned()));
        assert_eq!(landing_for(&me, None), Landing::Org("o2".to_owned()));
        let studying = Me {
            organizations: vec![org("o1", "owner", true)],
            invitations: vec!["tok".to_owned(), "older".to_owned()],
        };
        assert_eq!(join_instead(&studying).as_deref(), Some("tok"));
        assert_eq!(landing_for(&studying, None), Landing::Invitation("tok".to_owned()));
        let alone = Me { organizations: vec![org("o1", "owner", true)], invitations: vec![] };
        assert_eq!(join_instead(&alone), None);
        assert_eq!(landing_for(&alone, None), Landing::Onboarding);
        assert_eq!(landing_for(&Me::default(), None), Landing::Onboarding);
        // the workspaces set up, and the membership of an org route
        assert_eq!(ready_orgs(&me).iter().map(|org| org.id.as_str()).collect::<Vec<_>>(), ["o2"]);
        assert_eq!(first_ready(&me, Some("o9")).map(|org| org.id.as_str()), Some("o2"));
        assert_eq!(first_ready(&studying, None), None);
        assert_eq!(membership_in(&me, "o1").map(|org| org.role.as_str()), Some("owner"));
        assert_eq!(membership_in(&me, "o9"), None);
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["limits"]["proofChars"], 43);
        assert_eq!(state["limits"]["access"], "x-early-access");
        assert_eq!(state["limits"]["invitation"], "x-invitation-token");
        assert_eq!(state["limits"]["mail"], "x-invitation-mail");
        assert_eq!(state["limits"]["mailParam"], "mail");
        assert_eq!(state["redirects"]["ok"], "/org/o1?tab=2#top");
        assert_eq!(state["redirects"]["plain"], "/hola");
        assert_eq!(state["redirects"]["open"], null);
        assert_eq!(state["redirects"]["decoded"], null);
        assert_eq!(state["redirects"]["control"], null);
        assert_eq!(state["redirects"]["backslash"], null);
        assert_eq!(state["redirects"]["web"], "https://codync.app/x");
        assert_eq!(state["redirects"]["bad"], null);
        assert_eq!(state["proofs"]["short"], null);
        assert_eq!(state["proofs"]["bad"], null);
        assert_eq!(state["proofs"]["none"], null);
        assert_eq!(state["headers"]["early"], json!([["x-early-access", "a".repeat(43)]]));
        assert_eq!(state["headers"]["none"], json!([]));
        assert_eq!(state["headers"]["state"], "t1");
        assert_eq!(state["headers"]["stateNone"], null);
        assert_eq!(state["signin"]["path"], "/login?redirect=%2Forg%2Fo1");
        assert_eq!(state["signin"]["email"], "/login?redirect=%2Forg%2Fo1&email=ana%40x.com");
        assert_eq!(state["signin"]["invite"]["kind"], "invite");
        assert_eq!(state["signin"]["invite"]["value"], "tok1");
        assert_eq!(state["signin"]["connect"]["value"], "ai");
        assert_eq!(state["signin"]["create"]["value"], "agent");
        assert_eq!(state["signin"]["authorize"]["value"], "app");
        assert_eq!(state["signin"]["none"], null);
        assert_eq!(state["signin"]["empty"], null);
        assert_eq!(state["signin"]["encoded"], "a+b%7Ec");
        assert_eq!(state["workspaces"]["joining"], "tok-nuevo");
        assert_eq!(state["workspaces"]["setUp"], null);
        assert_eq!(state["workspaces"]["landing"], json!({ "kind": "org", "orgId": "o2" }));
        assert_eq!(state["workspaces"]["studying"], json!({ "kind": "invitation", "token": "tok-nuevo" }));
        assert_eq!(state["workspaces"]["alone"], json!({ "kind": "onboarding" }));
        assert_eq!(state["workspaces"]["first"], "o2");
        assert_eq!(state["workspaces"]["member"], "member");
        assert_eq!(state["workspaces"]["none"], false);
        assert_eq!(state["checks"]["settingUp"], json!([true, false]));
        assert_eq!(state["checks"]["ready"], json!(["o2"]));
        assert_eq!(state["checks"]["unsafe"], json!([false, true]));
        assert_eq!(state["line"], "43 · 2");
    }
}
