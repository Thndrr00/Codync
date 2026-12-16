#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `apps/mobile/src/features/members/logic.ts` (Apache 2.0): members and their
//! invitations on the phone — the people by name, what one may do, who may invite, the invitations that still work,
//! the addresses a batch goes to, the workspace's own link, and the agents a search names.
//!
//! An invitation past its date no longer opens, whatever the list says. Only addresses to fix stay after sending
//! (someone already in or invited was just said). A link left for a longer life keeps its own date. Only `botInsights`
//! uses this.
//!
//! `bdots_entity_resolve` folds accents; `bdots_app_links` builds links.

use serde_json::{Value, json};

/// What a suggestion's refusal means, by the server's code.
pub const SUGGEST_REFUSALS: &[(&str, &str)] = &[
    ("join.member", "member"),
    ("join.invited", "invited"),
    ("join.waiting", "waiting"),
    ("join.full", "full"),
    ("join.invalid_email", "invalid"),
];

/// A sent invitation, as the list reads it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Invitation {
    /// `pending`, `expired`, `accepted`…
    pub status: String,
    pub expires_at: i64,
    pub created_at: i64,
    /// `owner` or `member`.
    pub role: String,
    pub role_ids: Vec<String>,
}

/// An address an invite goes to.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Address {
    pub email: String,
    pub valid: bool,
}

/// The workspace's own invite link.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Link {
    /// A link from a server without `plain` counts as one.
    pub plain: bool,
    pub url: String,
    pub expires_at: i64,
}

/// Requests with the focused one first, each keeping its place otherwise.
pub fn focused_first(requests: &[String], focus: Option<&str>) -> Vec<String> {
    let mut out = requests.to_vec();
    out.sort_by_key(|id| i32::from(Some(id.as_str()) != focus));
    out
}

/// The people of the workspace as Membros lists them: by name.
pub fn members_by_name(names: &[String]) -> Vec<String> {
    let mut out = names.to_vec();
    out.sort_by_key(|name| name.to_lowercase());
    out
}

/// What may be done with a person: their roles, and removing them (or leaving).
pub fn member_actions(mine: bool, removable: bool, cargos: bool) -> Vec<&'static str> {
    let mut out = Vec::new();
    if cargos {
        out.push("roles");
    }
    if removable {
        out.push(if mine { "leave" } else { "remove" });
    }
    out
}

/// The people who may invite here: the owners, and whoever holds a role that gives it.
pub fn inviters_of(people: &[(String, String, Vec<String>)], roles: &[(String, Vec<String>)]) -> Vec<String> {
    let grants = |role_ids: &[String]| {
        role_ids.iter().any(|id| {
            roles
                .iter()
                .find(|(role, _)| role == id)
                .is_some_and(|(_, permissions)| permissions.iter().any(|held| held == "invite_people"))
        })
    };
    people
        .iter()
        .filter(|(_, role, role_ids)| role == "owner" || grants(role_ids))
        .map(|(name, _, _)| name.clone())
        .collect()
}

/// The invitations that still work, the newest first.
pub fn pending_invitations(invitations: &[Invitation], now: i64) -> Vec<Invitation> {
    let mut out: Vec<Invitation> = invitations
        .iter()
        .filter(|invitation| invitation.status == "pending" && invitation.expires_at > now)
        .cloned()
        .collect();
    out.sort_by(|left, right| right.created_at.cmp(&left.created_at));
    out
}

/// Whether an invitation no longer opens: past its date, or already marked so.
pub fn invitation_expired(invitation: &Invitation, now: i64) -> bool {
    invitation.status == "expired" || invitation.expires_at <= now
}

/// The invitations as sent, the newest first.
pub fn listed_invitations(invitations: &[Invitation]) -> Vec<Invitation> {
    let mut out = invitations.to_vec();
    out.sort_by(|left, right| right.created_at.cmp(&left.created_at));
    out
}

/// The names of an invitation's roles; an owner is its own.
pub fn invitation_roles(invitation: &Invitation, roles: &[(String, String)]) -> Vec<String> {
    if invitation.role == "owner" {
        return vec!["owner".to_owned()];
    }
    roles
        .iter()
        .filter(|(id, _)| invitation.role_ids.iter().any(|role_id| role_id == id))
        .map(|(_, name)| name.clone())
        .collect()
}

/// The keys of what a sent invitation's actions say: a server that sends no email sends nothing again.
pub fn sent_words(emails: bool) -> (&'static str, &'static str, &'static str) {
    if emails { ("copied", "resent", "newLink") } else { ("copiedNoEmail", "resentNoEmail", "newLinkNoEmail") }
}

/// The addresses in a typed text, split on spaces, commas, semicolons and angle brackets.
pub fn addresses_in(text: &str) -> Vec<Address> {
    text.split(|ch: char| ch.is_whitespace() || matches!(ch, ',' | ';' | '<' | '>' | '"' | '\''))
        .map(|part| part.trim().strip_prefix("mailto:").unwrap_or(part.trim()))
        .filter(|part| !part.is_empty())
        .map(|email| {
            let valid = match email.split_once('@') {
                Some((local, domain)) => {
                    !local.is_empty() && !domain.is_empty() && !domain.starts_with('.') && domain.contains('.')
                }
                None => false,
            };
            Address { email: email.to_owned(), valid }
        })
        .collect()
}

/// The addresses with those a text adds, each once.
pub fn with_addresses(addresses: &[Address], text: &str) -> Vec<Address> {
    let mut out = addresses.to_vec();
    for address in addresses_in(text) {
        if !out.iter().any(|seen| seen.email == address.email) {
            out.push(address);
        }
    }
    out
}

/// The workspace's own link as listed: the one renewing it gives back.
pub fn listed_plain_link(links: &[Link], now: i64) -> Option<Link> {
    links.iter().find(|link| link.plain && !link.url.is_empty() && link.expires_at > now).cloned()
}

/// Whether an agent's name or role has every word of the query, accents aside.
pub fn agent_matches(name: &str, role: &str, query: &str) -> bool {
    let haystack = crate::bdots_entity_resolve::normalise(&format!("{name} {role}"));
    crate::bdots_entity_resolve::normalise(query).split_whitespace().all(|word| haystack.contains(word))
}

/// What a typed field holds as it is typed: a whole address added (pasted, or closed by a separator), else kept.
pub fn read_typed(before: &str, after: &str) -> (String, String) {
    if after.replace([' ', ',', ';'], "").is_empty() {
        return (String::new(), String::new());
    }
    let pasted = after.chars().count() > before.chars().count() + 1
        && after.trim().chars().any(|ch| matches!(ch, ' ' | ',' | ';' | '<'));
    if pasted || after.ends_with([' ', ',', ';']) {
        (after.to_owned(), String::new())
    } else {
        (String::new(), after.to_owned())
    }
}

/// What becomes of an address: goes out, needs fixing, or is left out for being in or invited already.
pub fn address_state(address: &Address, members: &[String], invited: &[String]) -> &'static str {
    if !address.valid {
        return "bad";
    }
    if members.iter().any(|email| email == &address.email) {
        "member"
    } else if invited.iter().any(|email| email == &address.email) {
        "invited"
    } else {
        "ok"
    }
}

/// Who stays after sending: only addresses to fix.
pub fn addresses_left(addresses: &[Address], results: &[(String, String)]) -> Vec<Address> {
    addresses
        .iter()
        .filter(|address| {
            !address.valid || results.iter().any(|(email, status)| email == &address.email && status == "invalid_email")
        })
        .cloned()
        .collect()
}

/// Whether a channel may be offered for an invite: #general, a public one, or one I'm in.
pub fn channel_offered(name: &str, visibility: &str, is_member: bool) -> bool {
    name == "general" || visibility == "public" || is_member
}

/// The channels an invite offers: #general, then the public ones and mine.
pub fn offered_channels(channels: &[(String, String, String, bool)]) -> (Option<String>, Vec<String>) {
    let general = channels.iter().find(|(_, name, _, _)| name == "general").map(|(id, _, _, _)| id.clone());
    let others = channels
        .iter()
        .filter(|(id, name, visibility, is_member)| {
            name != "general" && Some(id) != general.as_ref() && (*visibility == "public" || *is_member)
        })
        .map(|(id, _, _, _)| id.clone())
        .collect();
    (general, others)
}

/// What a suggestion's refusal says, about the person suggested.
pub fn suggest_refusal(code: Option<&str>) -> Option<&'static str> {
    let code = code?;
    SUGGEST_REFUSALS.iter().find(|(key, _)| *key == code).map(|(_, word)| *word)
}

/// The invitations that still work.
pub fn pending_count(invitations: &[Invitation], now: i64) -> usize {
    pending_invitations(invitations, now).len()
}

/// The invitations past their date.
pub fn expired_count(invitations: &[Invitation], now: i64) -> usize {
    invitations.iter().filter(|invitation| invitation_expired(invitation, now)).count()
}

/// The state the card reads.
pub fn view() -> Value {
    let now = 1_766_000_000_000_i64;
    let invitations = vec![
        Invitation {
            status: "pending".to_owned(),
            expires_at: now + 86_400_000,
            created_at: 10,
            role: "member".to_owned(),
            role_ids: vec!["r1".to_owned()],
        },
        Invitation {
            status: "pending".to_owned(),
            expires_at: now - 1,
            created_at: 20,
            role: "owner".to_owned(),
            ..Invitation::default()
        },
        Invitation { status: "accepted".to_owned(), expires_at: now + 1, created_at: 30, ..Invitation::default() },
    ];
    let roles = vec![("r1".to_owned(), "Support".to_owned()), ("r2".to_owned(), "Finance".to_owned())];
    let people = vec![
        ("Ada".to_owned(), "owner".to_owned(), vec![]),
        ("Bo".to_owned(), "member".to_owned(), vec!["r1".to_owned()]),
        ("Cy".to_owned(), "member".to_owned(), vec![]),
    ];
    let role_permissions = vec![("r1".to_owned(), vec!["invite_people".to_owned()]), ("r2".to_owned(), vec![])];
    let addresses = with_addresses(&[], "ada@example.com, bad; <bo@example.com> ada@example.com");
    let link = listed_plain_link(
        &[
            Link { plain: false, url: "/a".to_owned(), expires_at: now + 1 },
            Link { plain: true, url: "/b".to_owned(), expires_at: now + 1 },
        ],
        now,
    );
    let (general, others) = offered_channels(&[
        ("c1".to_owned(), "general".to_owned(), "public".to_owned(), true),
        ("c2".to_owned(), "vendas".to_owned(), "roles".to_owned(), true),
        ("c3".to_owned(), "private".to_owned(), "roles".to_owned(), false),
    ]);
    json!({
        "headline": format!("{} pending · {} expired", pending_count(&invitations, now), expired_count(&invitations, now)),
        "tone": "accent",
        "icon": "person.badge.plus",
        "ordered": members_by_name(&["Cy".to_owned(), "ada".to_owned(), "Bo".to_owned()]),
        "focused": focused_first(&["a".to_owned(), "b".to_owned(), "c".to_owned()], Some("b")),
        "actions": {
            "mine": member_actions(true, true, true),
            "other": member_actions(false, true, false),
            "none": member_actions(false, false, false),
        },
        "inviters": inviters_of(&people, &role_permissions),
        "pending": pending_count(&invitations, now),
        "listed": listed_invitations(&invitations).iter().map(|invitation| invitation.created_at).collect::<Vec<_>>(),
        "roles": invitation_roles(&invitations[0], &roles),
        "ownerRoles": invitation_roles(&invitations[1], &roles),
        "words": sent_words(true),
        "noEmail": sent_words(false),
        "addresses": addresses.iter().map(|address| json!({ "email": address.email, "valid": address.valid })).collect::<Vec<_>>(),
        "states": [
            address_state(&addresses[0], &[], &[]),
            address_state(&addresses[0], &["ada@example.com".to_owned()], &[]),
            address_state(&addresses[0], &[], &["ada@example.com".to_owned()]),
            address_state(&Address { email: "bad".to_owned(), valid: false }, &[], &[]),
        ],
        "left": addresses_left(&addresses, &[("bo@example.com".to_owned(), "invalid_email".to_owned())]).len(),
        "link": link.map(|link| link.url),
        "agent": agent_matches("Atlas", "Lead", "lea at"),
        "typed": read_typed("ada", "ada@example.com "),
        "typedKeep": read_typed("ada@", "ada@example.com"),
        "channels": { "general": general, "others": others },
        "refusal": suggest_refusal(Some("join.full")),
        "refusals": SUGGEST_REFUSALS,
        "line": format!("{} people · {} addresses", people.len(), addresses.len()),
        "summary": [
            { "key": "people", "value": people.len().to_string() },
            { "key": "pending", "value": pending_count(&invitations, now).to_string() },
            { "key": "addresses", "value": addresses.len().to_string() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn invitation(status: &str, expires_at: i64, created_at: i64) -> Invitation {
        Invitation { status: status.to_owned(), expires_at, created_at, ..Invitation::default() }
    }

    #[test]
    fn the_lists() {
        assert_eq!(focused_first(&["a".to_owned(), "b".to_owned(), "c".to_owned()], Some("b")), ["b", "a", "c"]);
        // no focus: as it was
        let same = focused_first(&["a".to_owned(), "b".to_owned()], None);
        assert_eq!(same, ["a", "b"]);
        assert_eq!(members_by_name(&["Cy".to_owned(), "ada".to_owned(), "Bo".to_owned()]), ["ada", "Bo", "Cy"]);
        // what may be done with a person
        assert_eq!(member_actions(true, true, true), ["roles", "leave"]);
        assert_eq!(member_actions(false, true, false), ["remove"]);
        assert_eq!(member_actions(false, false, false), Vec::<&str>::new());
    }

    #[test]
    fn who_may_invite() {
        let people = vec![
            ("Ada".to_owned(), "owner".to_owned(), vec![]),
            ("Bo".to_owned(), "member".to_owned(), vec!["r1".to_owned()]),
            ("Cy".to_owned(), "member".to_owned(), vec!["r2".to_owned()]),
            ("Di".to_owned(), "member".to_owned(), vec!["gone".to_owned()]),
        ];
        let roles = vec![("r1".to_owned(), vec!["invite_people".to_owned()]), ("r2".to_owned(), vec![])];
        assert_eq!(inviters_of(&people, &roles), ["Ada", "Bo"]);
        assert!(inviters_of(&[], &[]).is_empty());
    }

    #[test]
    fn the_invitations() {
        let now = 1_000_000;
        let list = vec![
            invitation("pending", now + 10, 1),
            invitation("pending", now - 1, 2),
            invitation("accepted", now + 10, 3),
            invitation("expired", now + 10, 4),
        ];
        // only pending ones still inside their date
        let pending = pending_invitations(&list, now);
        assert_eq!(pending.len(), 1);
        assert_eq!(pending[0].created_at, 1);
        assert_eq!(pending_count(&list, now), 1);
        assert_eq!(expired_count(&list, now), 2);
        // as sent: newest first
        assert_eq!(listed_invitations(&list).iter().map(|i| i.created_at).collect::<Vec<_>>(), [4, 3, 2, 1]);
        // an owner is its own; others by their roles
        let mut owner = invitation("pending", now, 0);
        owner.role = "owner".to_owned();
        assert_eq!(invitation_roles(&owner, &[]), ["owner"]);
        let mut member = invitation("pending", now, 0);
        member.role_ids = vec!["r1".to_owned(), "r2".to_owned()];
        assert_eq!(
            invitation_roles(&member, &[("r1".to_owned(), "Support".to_owned()), ("r3".to_owned(), "X".to_owned())]),
            ["Support"]
        );
        assert_eq!(sent_words(true), ("copied", "resent", "newLink"));
        assert_eq!(sent_words(false), ("copiedNoEmail", "resentNoEmail", "newLinkNoEmail"));
    }

    #[test]
    fn the_addresses() {
        let parsed = addresses_in("ada@example.com, bad; <bo@example.com> \"cy@example.com\"");
        assert_eq!(parsed.len(), 4);
        assert_eq!(parsed[0].email, "ada@example.com");
        assert!(parsed[0].valid);
        assert!(!parsed[1].valid);
        assert_eq!(parsed[2].email, "bo@example.com");
        assert_eq!(parsed[3].email, "cy@example.com");
        // mailto: goes
        assert_eq!(addresses_in("mailto:ada@example.com")[0].email, "ada@example.com");
        // each once
        let kept = with_addresses(&[], "ada@example.com ada@example.com");
        assert_eq!(kept.len(), 1);
        // what becomes of one
        let ada = Address { email: "ada@example.com".to_owned(), valid: true };
        assert_eq!(address_state(&ada, &[], &[]), "ok");
        assert_eq!(address_state(&ada, &["ada@example.com".to_owned()], &[]), "member");
        assert_eq!(address_state(&ada, &[], &["ada@example.com".to_owned()]), "invited");
        assert_eq!(address_state(&Address { email: "bad".to_owned(), valid: false }, &[], &[]), "bad");
        // only what needs fixing stays
        let left = addresses_left(
            &[ada.clone(), Address { email: "bo@example.com".to_owned(), valid: false }],
            &[("bo@example.com".to_owned(), "invalid_email".to_owned())],
        );
        assert_eq!(left.len(), 1);
        assert_eq!(left[0].email, "bo@example.com");
    }

    #[test]
    fn a_link_an_agent_and_a_typed_field() {
        let now = 1_000;
        let links = vec![
            Link { plain: false, url: "/a".to_owned(), expires_at: now + 1 },
            Link { plain: true, url: "/b".to_owned(), expires_at: now - 1 },
            Link { plain: true, url: "/c".to_owned(), expires_at: now + 1 },
        ];
        assert_eq!(listed_plain_link(&links, now).map(|link| link.url), Some("/c".to_owned()));
        assert_eq!(listed_plain_link(&[], now), None);
        // an agent by its name and role, accents aside
        assert!(agent_matches("Atlas", "Lead", "lea at"));
        assert!(agent_matches("João", "Vendas", "joao"));
        assert!(!agent_matches("Atlas", "Lead", "sales"));
        // a field as it is typed: a closed address is added, an open one kept
        assert_eq!(read_typed("ada", "ada@example.com "), ("ada@example.com ".to_owned(), String::new()));
        assert_eq!(read_typed("ada@", "ada@example.com"), (String::new(), "ada@example.com".to_owned()));
        // a paste adds it whole; only separators is nothing
        assert_eq!(read_typed("", "a@b.com, c@d.com"), ("a@b.com, c@d.com".to_owned(), String::new()));
        assert_eq!(read_typed("a", "a "), ("a ".to_owned(), String::new()));
        assert_eq!(read_typed("a", ", "), (String::new(), String::new()));
    }

    #[test]
    fn the_channels_and_the_refusals() {
        assert!(channel_offered("general", "roles", false));
        assert!(channel_offered("vendas", "public", false));
        assert!(channel_offered("vendas", "roles", true));
        assert!(!channel_offered("vendas", "roles", false));
        let (general, others) = offered_channels(&[
            ("c1".to_owned(), "general".to_owned(), "public".to_owned(), true),
            ("c2".to_owned(), "vendas".to_owned(), "roles".to_owned(), true),
            ("c3".to_owned(), "private".to_owned(), "roles".to_owned(), false),
        ]);
        assert_eq!(general.as_deref(), Some("c1"));
        assert_eq!(others, ["c2"]);
        assert_eq!(suggest_refusal(Some("join.full")), Some("full"));
        assert_eq!(suggest_refusal(Some("join.invalid_email")), Some("invalid"));
        assert_eq!(suggest_refusal(Some("nope")), None);
        assert_eq!(suggest_refusal(None), None);
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["ordered"], json!(["ada", "Bo", "Cy"]));
        assert_eq!(state["focused"], json!(["b", "a", "c"]));
        assert_eq!(state["inviters"], json!(["Ada", "Bo"]));
        assert_eq!(state["pending"], 1);
        assert_eq!(state["roles"], json!(["Support"]));
        assert_eq!(state["ownerRoles"], json!(["owner"]));
        assert_eq!(state["addresses"].as_array().unwrap().len(), 3);
        assert_eq!(state["states"], json!(["ok", "member", "invited", "bad"]));
        assert_eq!(state["link"], "/b");
        assert_eq!(state["agent"], true);
        assert_eq!(state["channels"]["general"], "c1");
        assert_eq!(state["refusal"], "full");
        assert_eq!(state["summary"][0]["key"], "people");
    }
}
