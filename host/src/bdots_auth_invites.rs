#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `features/auth/links.ts`, `invite-steps.ts` and `where.ts` (Apache 2.0): an
//! invitation opened before sign-in — its token, how it is remembered, what signing in does with it and where it leads —
//! the request this phone made through a link (three steps and the key that signs in once approved), and where an
//! "own server" pick goes.
//!
//! An email invitation is accepted; a link's page opens again to ask to join. A key means nothing on another server.
//! Only `botInsights` uses this.
//!
//! Nothing here reads storage or the network: the values come in, the answers go out.

use serde_json::{Value, json};

/// The steps of asking through a link, one field each.
pub const ASK_STEPS: &[&str] = &["email", "code", "you"];

/// An invitation token's length: url-safe base64, nothing else.
pub const INVITE_TOKEN_LEN: (usize, usize) = (16, 200);

/// How an invitation was opened.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InviteKind {
    Email,
    Link,
}

impl InviteKind {
    pub fn as_str(self) -> &'static str {
        match self {
            InviteKind::Email => "email",
            InviteKind::Link => "link",
        }
    }
}

/// A remembered invitation read back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoredInvite {
    pub token: String,
    pub kind: InviteKind,
    pub mail: Option<String>,
}

/// What signing in does with a remembered invitation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AfterSignIn {
    /// An email invitation is accepted.
    Accept { token: String, mail: Option<String> },
    /// A link's page opens again, where the account asks to join.
    Open { path: String },
}

/// Where an "own server" pick goes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SignUpTarget {
    /// The app, already signed in.
    Home,
    /// Criar conta, with its address and token.
    SignUp { email: Option<String>, access: Option<String> },
}

/// What a sign-in leads to, said in place of its general line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignInPurpose {
    pub key: &'static str,
    pub org: String,
}

/// A translated sentence's bold part and the rest, in order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoldPart {
    pub text: String,
    pub bold: bool,
}

/// The request this phone made through a link.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Asked {
    pub token: String,
    pub key: String,
    pub name: String,
    pub email: String,
    pub org: String,
    pub server: String,
}

/// A step of asking through a link.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AskStep {
    Email,
    Code,
    You,
}

impl AskStep {
    pub fn as_str(self) -> &'static str {
        match self {
            AskStep::Email => "email",
            AskStep::Code => "code",
            AskStep::You => "you",
        }
    }

    fn of(name: &str) -> Option<AskStep> {
        match name {
            "email" => Some(AskStep::Email),
            "code" => Some(AskStep::Code),
            "you" => Some(AskStep::You),
            _ => None,
        }
    }
}

/// The phone's request, answered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answer {
    In { org_id: String },
    SignIn { org_id: String },
    Denied { reason: Option<String> },
    Ended,
}

/// The invitation the sign-in is for.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Invitation {
    pub org_name: String,
    pub kind: Option<InviteKind>,
    pub closed: bool,
}

/// An invitation token from a link: what the server issues (url-safe base64), nothing else.
pub fn is_invite_token(value: &str) -> bool {
    (INVITE_TOKEN_LEN.0..=INVITE_TOKEN_LEN.1).contains(&value.len())
        && value.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '-')
}

/// Where an early-access email's link goes in the app.
pub fn sign_up_link_target(
    pending: bool,
    signed_in: bool,
    email: Option<&str>,
    access: Option<&str>,
) -> Option<SignUpTarget> {
    if pending {
        return None;
    }
    if signed_in {
        return Some(SignUpTarget::Home);
    }
    Some(SignUpTarget::SignUp {
        email: email.map(str::to_owned),
        access: access.filter(|access| !access.is_empty()).map(str::to_owned),
    })
}

/// How a remembered invitation is stored.
pub fn stored_invite(token: &str, kind: InviteKind, mail: Option<&str>) -> String {
    match (kind, mail.filter(|mail| !mail.is_empty())) {
        (InviteKind::Link, _) => format!("link:{token}"),
        (InviteKind::Email, Some(mail)) => format!("{token}.{mail}"),
        (InviteKind::Email, None) => token.to_owned(),
    }
}

/// What signing in does with a remembered invitation.
pub fn after_sign_in(stored: Option<&str>) -> Option<AfterSignIn> {
    let invite = stored_invite_of(stored)?;
    Some(match invite.kind {
        InviteKind::Link => AfterSignIn::Open { path: format!("/invite/{}", invite.token) },
        InviteKind::Email => AfterSignIn::Accept { token: invite.token, mail: invite.mail },
    })
}

/// A remembered invitation read back; none for nothing, or anything malformed.
pub fn stored_invite_of(stored: Option<&str>) -> Option<StoredInvite> {
    let stored = stored?;
    if let Some(token) = stored.strip_prefix("link:") {
        return is_invite_token(token).then(|| StoredInvite {
            token: token.to_owned(),
            kind: InviteKind::Link,
            mail: None,
        });
    }
    let mut parts = stored.splitn(2, '.');
    let token = parts.next()?;
    let proof = parts.next();
    if !is_invite_token(token) {
        return None;
    }
    Some(StoredInvite {
        token: token.to_owned(),
        kind: InviteKind::Email,
        mail: proof.filter(|proof| !proof.is_empty()).map(str::to_owned),
    })
}

/// Where a sign-in leads, said in place of its general line; none with no invitation waiting, or one closed.
pub fn sign_in_purpose(invitation: Option<&Invitation>) -> Option<SignInPurpose> {
    let invitation = invitation.filter(|invitation| !invitation.closed)?;
    Some(SignInPurpose {
        key: if invitation.kind == Some(InviteKind::Link) { "auth.flow.toAsk" } else { "auth.flow.toJoin" },
        org: invitation.org_name.clone(),
    })
}

/// A translated sentence with its label in `<b>…</b>`, as parts to draw: the bold ones and the rest, in order.
pub fn tag_bold_parts(text: &str) -> Vec<BoldPart> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(open) = rest.find("<b>") {
        let before = &rest[..open];
        if !before.is_empty() {
            out.push(BoldPart { text: before.to_owned(), bold: false });
        }
        let after_open = &rest[open + 3..];
        let Some(close) = after_open.find("</b>") else {
            out.push(BoldPart { text: rest[open..].to_owned(), bold: false });
            return out;
        };
        out.push(BoldPart { text: after_open[..close].to_owned(), bold: true });
        rest = &after_open[close + 4..];
    }
    if !rest.is_empty() {
        out.push(BoldPart { text: rest.to_owned(), bold: false });
    }
    out
}

/// What the sheet's one button does with the option chosen, on the server the phone is on now.
pub fn where_action(pick: &str, on_cloud: bool) -> &'static str {
    if pick == "own" {
        "address"
    } else if on_cloud {
        "close"
    } else {
        "cloud"
    }
}

/// "1 of 3".
pub fn ask_progress(step: AskStep) -> (usize, usize) {
    let index = ASK_STEPS.iter().position(|name| *name == step.as_str()).unwrap_or(0);
    (index + 1, ASK_STEPS.len())
}

/// Only the code's sending is a public form a bot could flood; the ask itself carries the proven code.
pub fn ask_action(step: AskStep) -> Option<&'static str> {
    matches!(step, AskStep::Email | AskStep::Code).then_some("ask-code")
}

/// The request as it is kept.
pub fn stored_asked(asked: &Asked) -> String {
    json!({
        "token": asked.token,
        "key": asked.key,
        "name": asked.name,
        "email": asked.email,
        "org": asked.org,
        "server": asked.server,
    })
    .to_string()
}

/// A stored request read back; none for nothing, or anything malformed.
pub fn asked_of(stored: Option<&str>) -> Option<Asked> {
    let value: Value = serde_json::from_str(stored?).ok()?;
    if !value.is_object() {
        return None;
    }
    let token = value.get("token")?.as_str()?;
    if !is_invite_token(token) {
        return None;
    }
    let key = value.get("key").and_then(Value::as_str).filter(|key| !key.is_empty())?;
    let server = value.get("server").and_then(Value::as_str).filter(|server| !server.is_empty())?;
    Some(Asked {
        token: token.to_owned(),
        key: key.to_owned(),
        name: value.get("name").and_then(Value::as_str).unwrap_or("").to_owned(),
        email: value.get("email").and_then(Value::as_str).unwrap_or("").to_owned(),
        org: value.get("org").and_then(Value::as_str).unwrap_or("").to_owned(),
        server: server.to_owned(),
    })
}

/// What a check says: none while it waits; a key that matches nothing is ended too.
pub fn claim_answer(status: Option<&str>, org_id: Option<&str>, reason: Option<&str>) -> Option<Answer> {
    match status {
        Some("pending") => None,
        Some("in") => Some(Answer::In { org_id: org_id.unwrap_or("").to_owned() }),
        Some("denied") => Some(Answer::Denied { reason: reason.map(str::to_owned) }),
        _ => Some(Answer::Ended),
    }
}

/// Reopening the app returns to the wait only from where a signed-out launch lands.
pub fn resumes_ask(pathname: &str) -> bool {
    pathname == "/sign-in"
}

/// A bold part for the card.
fn bold_json(part: &BoldPart) -> Value {
    json!({ "text": part.text, "bold": part.bold })
}

/// The state the card reads.
pub fn view() -> Value {
    let token = "AbCdEfGhIjKlMnOp1234";
    let email_invite = stored_invite(token, InviteKind::Email, Some("proof"));
    let link_invite = stored_invite(token, InviteKind::Link, None);
    let after_email = after_sign_in(Some(&email_invite));
    let after_link = after_sign_in(Some(&link_invite));
    let asked = Asked {
        token: token.to_owned(),
        key: "k1".to_owned(),
        name: "Ada".to_owned(),
        email: "ada@example.com".to_owned(),
        org: "Acme".to_owned(),
        server: "https://acme.test".to_owned(),
    };
    let stored = stored_asked(&asked);
    let read = asked_of(Some(&stored));
    let purpose = Invitation { org_name: "Acme".to_owned(), kind: Some(InviteKind::Link), closed: false };
    let join = Invitation { org_name: "Acme".to_owned(), kind: Some(InviteKind::Email), closed: false };
    let closed = Invitation { org_name: "Acme".to_owned(), kind: None, closed: true };
    let bold = tag_bold_parts("<b>Their note:</b> “Hola”");
    json!({
        "headline": format!("{} steps · {} parts", ASK_STEPS.len(), bold.len()),
        "tone": "accent",
        "icon": "envelope.badge",
        "steps": ASK_STEPS,
        "tokens": {
            "good": is_invite_token(token),
            "short": is_invite_token("abc"),
            "spaced": is_invite_token("AbCd EfGh IjKl MnOp"),
        },
        "signUp": {
            "pendingSignUp": sign_up_link_target(true, false, Some("a@b.c"), Some("tok")).map(target_json),
            "signedIn": sign_up_link_target(false, true, None, None).map(target_json),
            "signedOut": sign_up_link_target(false, false, Some("a@b.c"), Some("tok")).map(target_json),
            "noAccess": sign_up_link_target(false, false, None, Some("")).map(target_json),
        },
        "invites": {
            "email": stored_invite_of(Some(&email_invite)).map(invite_json),
            "link": stored_invite_of(Some(&link_invite)).map(invite_json),
            "none": stored_invite_of(None).map(invite_json),
            "bad": stored_invite_of(Some("link:abc")).map(invite_json),
            "afterEmail": after_email.as_ref().map(after_json),
            "afterLink": after_link.as_ref().map(after_json),
        },
        "purpose": {
            "link": sign_in_purpose(Some(&purpose)).map(|purpose| json!({ "key": purpose.key, "org": purpose.org })),
            "join": sign_in_purpose(Some(&join)).map(|purpose| json!({ "key": purpose.key, "org": purpose.org })),
            "closed": sign_in_purpose(Some(&closed)).map(|purpose| purpose.key),
            "none": sign_in_purpose(None).map(|purpose| purpose.key),
        },
        "bold": bold.iter().map(bold_json).collect::<Vec<_>>(),
        "whereTo": {
            "own": where_action("own", false),
            "cloud": where_action("cloud", false),
            "already": where_action("cloud", true),
        },
        "ask": {
            "email": ask_progress(AskStep::Email),
            "you": ask_progress(AskStep::You),
            "actionEmail": ask_action(AskStep::Email),
            "actionYou": ask_action(AskStep::You),
        },
        "asked": {
            "stored": stored,
            "read": read.as_ref().map(|asked| json!({
                "token": asked.token, "key": asked.key, "name": asked.name,
                "email": asked.email, "org": asked.org, "server": asked.server,
            })),
            "bad": asked_of(Some("{}")).map(|asked| asked.key),
        },
        "answers": {
            "joined": claim_answer(Some("in"), Some("org1"), None).map(answer_json),
            "pending": claim_answer(Some("pending"), Some("org1"), None).map(answer_json),
            "denied": claim_answer(Some("denied"), None, Some("full")).map(answer_json),
            "ended": claim_answer(None, None, None).map(answer_json),
        },
        "resumes": { "signIn": resumes_ask("/sign-in"), "other": resumes_ask("/invite/x") },
        "line": format!("{} · {}", is_invite_token(token), bold.len()),
        "summary": [
            { "key": "steps", "value": ASK_STEPS.len().to_string() },
            { "key": "bold", "value": bold.len().to_string() },
            { "key": "token", "value": token.to_string() },
        ],
    })
}

/// A sign-up target for the card.
fn target_json(target: SignUpTarget) -> Value {
    match target {
        SignUpTarget::Home => json!({ "kind": "home" }),
        SignUpTarget::SignUp { email, access } => json!({ "kind": "sign-up", "email": email, "access": access }),
    }
}

/// A stored invite for the card.
fn invite_json(invite: StoredInvite) -> Value {
    json!({ "token": invite.token, "kind": invite.kind.as_str(), "mail": invite.mail })
}

/// What signing in does, for the card.
fn after_json(after: &AfterSignIn) -> Value {
    match after {
        AfterSignIn::Accept { token, mail } => json!({ "kind": "accept", "token": token, "mail": mail }),
        AfterSignIn::Open { path } => json!({ "kind": "open", "path": path }),
    }
}

/// An answer for the card.
fn answer_json(answer: Answer) -> Value {
    match answer {
        Answer::In { org_id } => json!({ "state": "in", "orgId": org_id }),
        Answer::SignIn { org_id } => json!({ "state": "signIn", "orgId": org_id }),
        Answer::Denied { reason } => json!({ "state": "denied", "reason": reason }),
        Answer::Ended => json!({ "state": "ended" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TOKEN: &str = "AbCdEfGhIjKlMnOp1234";

    #[test]
    fn the_tokens_and_links() {
        assert_eq!(ASK_STEPS.len(), 3);
        assert!(is_invite_token(TOKEN));
        assert!(!is_invite_token("abc"));
        assert!(!is_invite_token("AbCd EfGh IjKl MnOp"));
        assert!(!is_invite_token(&"a".repeat(201)));
        // the app, once in; while the session is read, nothing
        assert!(matches!(sign_up_link_target(true, false, None, None), None));
        assert_eq!(sign_up_link_target(false, true, None, None), Some(SignUpTarget::Home));
        assert_eq!(
            sign_up_link_target(false, false, Some("a@b.c"), Some("tok")),
            Some(SignUpTarget::SignUp { email: Some("a@b.c".to_owned()), access: Some("tok".to_owned()) })
        );
        assert_eq!(
            sign_up_link_target(false, false, None, Some("")),
            Some(SignUpTarget::SignUp { email: None, access: None })
        );
        // where the pick goes
        assert_eq!(where_action("own", false), "address");
        assert_eq!(where_action("cloud", false), "cloud");
        assert_eq!(where_action("cloud", true), "close");
    }

    #[test]
    fn the_remembered_invites() {
        let email = stored_invite(TOKEN, InviteKind::Email, Some("proof"));
        assert_eq!(email, format!("{TOKEN}.proof"));
        assert_eq!(stored_invite(TOKEN, InviteKind::Email, None), TOKEN);
        assert_eq!(stored_invite(TOKEN, InviteKind::Link, Some("proof")), format!("link:{TOKEN}"));
        assert_eq!(
            stored_invite_of(Some(&email)),
            Some(StoredInvite { token: TOKEN.to_owned(), kind: InviteKind::Email, mail: Some("proof".to_owned()) })
        );
        assert_eq!(
            stored_invite_of(Some(&format!("link:{TOKEN}"))),
            Some(StoredInvite { token: TOKEN.to_owned(), kind: InviteKind::Link, mail: None })
        );
        assert_eq!(stored_invite_of(Some("nope")), None);
        assert_eq!(stored_invite_of(Some("link:abc")), None);
        assert_eq!(stored_invite_of(None), None);
        // signing in: an email invitation is accepted, a link's page opens
        assert_eq!(
            after_sign_in(Some(&email)),
            Some(AfterSignIn::Accept { token: TOKEN.to_owned(), mail: Some("proof".to_owned()) })
        );
        assert_eq!(
            after_sign_in(Some(&format!("link:{TOKEN}"))),
            Some(AfterSignIn::Open { path: format!("/invite/{TOKEN}") })
        );
        assert_eq!(after_sign_in(None), None);
        // the sign-in's line
        let link = Invitation { org_name: "Acme".to_owned(), kind: Some(InviteKind::Link), closed: false };
        let join = Invitation { org_name: "Acme".to_owned(), kind: Some(InviteKind::Email), closed: false };
        let closed = Invitation { org_name: "Acme".to_owned(), kind: None, closed: true };
        assert_eq!(sign_in_purpose(Some(&link)).unwrap().key, "auth.flow.toAsk");
        assert_eq!(sign_in_purpose(Some(&join)).unwrap().key, "auth.flow.toJoin");
        assert_eq!(sign_in_purpose(Some(&closed)), None);
        assert_eq!(sign_in_purpose(None), None);
    }

    #[test]
    fn the_bold_parts() {
        assert_eq!(
            tag_bold_parts("<b>Nota:</b> “Hola”"),
            vec![
                BoldPart { text: "Nota:".to_owned(), bold: true },
                BoldPart { text: " “Hola”".to_owned(), bold: false },
            ]
        );
        // something before, and nothing to make bold
        assert_eq!(
            tag_bold_parts("Di <b>esto</b> ya"),
            vec![
                BoldPart { text: "Di ".to_owned(), bold: false },
                BoldPart { text: "esto".to_owned(), bold: true },
                BoldPart { text: " ya".to_owned(), bold: false },
            ]
        );
        assert_eq!(tag_bold_parts("plano"), vec![BoldPart { text: "plano".to_owned(), bold: false }]);
        assert!(tag_bold_parts("").is_empty());
        // an open tag with no close stays as words
        assert_eq!(
            tag_bold_parts("a <b>b"),
            vec![BoldPart { text: "a ".to_owned(), bold: false }, BoldPart { text: "<b>b".to_owned(), bold: false },]
        );
    }

    #[test]
    fn the_asked_request() {
        let asked = Asked {
            token: TOKEN.to_owned(),
            key: "k1".to_owned(),
            name: "Ada".to_owned(),
            email: "ada@example.com".to_owned(),
            org: "Acme".to_owned(),
            server: "https://acme.test".to_owned(),
        };
        let stored = stored_asked(&asked);
        assert_eq!(asked_of(Some(&stored)), Some(asked.clone()));
        // malformed: no token, a short one, no key, no server, not an object
        assert_eq!(asked_of(Some("{}")), None);
        assert_eq!(asked_of(Some("nope")), None);
        assert_eq!(asked_of(None), None);
        let mut short = asked.clone();
        short.token = "abc".to_owned();
        assert_eq!(asked_of(Some(&stored_asked(&short))), None);
        let mut keyless = asked.clone();
        keyless.key = String::new();
        assert_eq!(asked_of(Some(&stored_asked(&keyless))), None);
        // a check's answer
        assert_eq!(claim_answer(Some("pending"), Some("o"), None), None);
        assert_eq!(claim_answer(Some("in"), Some("org1"), None), Some(Answer::In { org_id: "org1".to_owned() }));
        assert_eq!(
            claim_answer(Some("denied"), None, Some("full")),
            Some(Answer::Denied { reason: Some("full".to_owned()) })
        );
        assert_eq!(claim_answer(None, None, None), Some(Answer::Ended));
        assert_eq!(claim_answer(Some("weird"), None, None), Some(Answer::Ended));
        // the wait resumes only from a signed-out launch
        assert!(resumes_ask("/sign-in"));
        assert!(!resumes_ask("/invite/x"));
        // the steps
        assert_eq!(ask_progress(AskStep::Email), (1, 3));
        assert_eq!(ask_progress(AskStep::Code), (2, 3));
        assert_eq!(ask_progress(AskStep::You), (3, 3));
        assert_eq!(ask_action(AskStep::Email), Some("ask-code"));
        assert_eq!(ask_action(AskStep::Code), Some("ask-code"));
        assert_eq!(ask_action(AskStep::You), None);
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["tokens"]["good"], true);
        assert_eq!(state["tokens"]["short"], false);
        assert_eq!(state["signUp"]["signedIn"]["kind"], "home");
        assert_eq!(state["signUp"]["pendingSignUp"], null);
        assert_eq!(state["invites"]["email"]["kind"], "email");
        assert_eq!(state["invites"]["afterLink"]["kind"], "open");
        assert_eq!(state["invites"]["bad"], null);
        assert_eq!(state["purpose"]["link"]["key"], "auth.flow.toAsk");
        assert_eq!(state["bold"][0]["bold"], true);
        assert_eq!(state["whereTo"]["already"], "close");
        assert_eq!(state["ask"]["you"].as_array().unwrap()[0], 3);
        assert_eq!(state["asked"]["read"]["key"], "k1");
        assert_eq!(state["answers"]["joined"]["state"], "in");
        assert_eq!(state["answers"]["pending"], null);
        assert_eq!(state["resumes"]["signIn"], true);
        assert_eq!(state["summary"][0]["key"], "steps");
    }
}
