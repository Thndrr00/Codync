#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `lib/deletion.ts` (Apache 2.0): deleting a workspace or an account.
//!
//! The days a deleted workspace stays read-only and restorable, and when it goes for good; whether this person may restore
//! it; the line on top of a workspace being deleted, and who deleted it; the settings sections that stay open while it is
//! being deleted (and which are frozen); a workspace that opens (not suspended, not still being set up) and whether the
//! suspended screen must offer deleting the account; the other workspaces a person can go to, and the ones they could
//! delete instead of their account; what a list says beside a workspace's name (closed, being deleted with its date,
//! suspended, or which of two same-named ones it is); a workspace's name with that note; the waiting screen's line; what
//! proves it is the person (a code, their password, one added first, or a fresh sign-in on this Mac) and what it sends;
//! where a key, a connection, a mailbox or a database is disconnected; the ways out of a workspace that keeps the account;
//! a workspace's state; and what closes with the account in words.
//!
//! Words are translation keys, dates are epoch milliseconds for the client to format, and a name typed to confirm is read
//! as the app reads it (case, extra spaces and width aside; without the Unicode normalisation of the browser). Only
//! `botInsights` uses this.

use serde_json::{Value, json};

/// Days a deleted workspace stays read-only and restorable (the engine's `WORKSPACE_DELETION_DAYS`).
pub const DELETION_DAYS: i64 = 7;

/// The settings sections that stay as ever while the workspace is being deleted: the person's own, what only reads, what
/// is mostly read through rows and tabs, taking its data out and its billing.
pub const SETTINGS_OPEN_WHILE_DELETING: [&str; 13] = [
    "account",
    "notifications",
    "download",
    "approvals",
    "usage",
    "audit",
    "import",
    "billing",
    "about",
    "vault",
    "roles",
    "skills",
    "access",
];

/// Digits in an emailed code (the engine's `CODE_LENGTH`), which deleting takes where the server sends email.
pub const DELETION_CODE_LENGTH: usize = 6;

/// A workspace, as deletion and the lists read it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Workspace {
    pub id: String,
    pub name: String,
    /// `owner`, `admin`, `member` or another.
    pub role: Option<String>,
    /// The person made it and hasn't finished setting it up.
    pub onboarding: bool,
    pub suspended: bool,
    pub deleting: bool,
    /// When it goes for good; none once that passed.
    pub deletion_due: Option<i64>,
    pub created_at: Option<i64>,
}

/// What a list says beside a workspace's name.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WorkspaceNote {
    pub id: String,
    /// The state's key: `deleting.row`, `deleting.rowLate`, `standing.row`, or none.
    pub key: &'static str,
    /// The date the state's key says (when it goes).
    pub date: Option<i64>,
    /// When it was made, for two same-named workspaces that differ by when.
    pub made: Option<i64>,
}

/// What proves it is the person before deleting.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DeletionProof {
    #[default]
    Code,
    Password,
    AddPassword,
    ThisMac,
}

impl DeletionProof {
    /// The word the proof is stored and read by.
    pub fn as_str(self) -> &'static str {
        match self {
            DeletionProof::Code => "code",
            DeletionProof::Password => "password",
            DeletionProof::AddPassword => "addPassword",
            DeletionProof::ThisMac => "thisMac",
        }
    }
}

/// What the person typed as the proof.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProofState {
    /// A code went out.
    pub sent: bool,
    pub code: String,
    pub password: String,
    /// A sign-in on this Mac in the last ten minutes.
    pub fresh: bool,
}

fn setting_up(workspace: &Workspace) -> bool {
    workspace.role.as_deref() == Some("owner") && workspace.onboarding
}

fn typed_form(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

fn names_match(first: &str, second: &str) -> bool {
    typed_form(first) == typed_form(second)
}

fn state_key(workspace: &Workspace, now: i64) -> Option<(&'static str, Option<i64>)> {
    if workspace.deleting {
        return Some(match workspace.deletion_due.filter(|due| *due > now) {
            Some(due) => ("deleting.row", Some(due)),
            None => ("deleting.rowLate", None),
        });
    }
    workspace.suspended.then_some(("standing.row", None))
}

/// When a workspace deleted at `now` goes for good.
pub fn deletion_due_from(now: i64) -> i64 {
    now + DELETION_DAYS * 86_400_000
}

/// Whether this person may restore the workspace now: an owner, before its date.
pub fn restorable(workspace: &Workspace, now: i64) -> bool {
    workspace.role.as_deref() == Some("owner") && workspace.deletion_due.is_some_and(|due| due > now)
}

/// The line on top of a workspace being deleted: when it goes while that's ahead, else only that it's going.
pub fn deleting_key(workspace: &Workspace, now: i64) -> &'static str {
    if workspace.deletion_due.is_some_and(|due| due > now) { "deleting.banner" } else { "deleting.title" }
}

/// Who deleted it: this person, someone else, or none when it wasn't recorded.
pub fn deleted_by_key(requested_at: Option<i64>, by_me: bool) -> Option<&'static str> {
    requested_at?;
    Some(if by_me { "deleting.byYou" } else { "deleting.by" })
}

/// A settings section stays as ever while the workspace is being deleted.
pub fn deletion_open_section(section: &str) -> bool {
    SETTINGS_OPEN_WHILE_DELETING.contains(&section)
}

/// A settings section greyed out: the workspace is being deleted and the section would change it.
pub fn settings_frozen(deleting: bool, section: &str) -> bool {
    deleting && !deletion_open_section(section)
}

/// A workspace that opens: not suspended and not still being set up. One being deleted opens too, read-only.
pub fn workspace_opens(workspace: &Workspace) -> bool {
    !workspace.suspended && !setting_up(workspace)
}

/// Whether the suspended screen or the onboarding must offer deleting the account: no workspace opens.
pub fn account_out_of_reach(orgs: &[Workspace]) -> bool {
    !orgs.iter().any(workspace_opens)
}

/// Where the suspended screen sends the person: their other workspaces, those that open first.
pub fn other_workspaces(orgs: &[Workspace], org_id: &str) -> Vec<Workspace> {
    let others: Vec<Workspace> = orgs.iter().filter(|org| org.id != org_id && !org.suspended).cloned().collect();
    let (mut opens, closed): (Vec<Workspace>, Vec<Workspace>) =
        others.into_iter().partition(|org| workspace_opens(org));
    opens.extend(closed);
    opens
}

/// The workspaces a person could delete instead of their account: theirs to delete, and not closed.
pub fn deletable_workspaces(orgs: &[Workspace]) -> Vec<Workspace> {
    orgs.iter().filter(|org| org.role.as_deref() == Some("owner") && !org.deleting && !org.suspended).cloned().collect()
}

/// What a list says beside each workspace's name, by id.
pub fn workspace_notes(orgs: &[Workspace], now: i64) -> Vec<WorkspaceNote> {
    let mut noted: Vec<WorkspaceNote> = Vec::new();
    for org in orgs {
        let said = state_key(org, now);
        let twins: Vec<&Workspace> =
            orgs.iter().filter(|other| other.id != org.id && names_match(&other.name, &org.name)).collect();
        let made = org.created_at.filter(|_| {
            twins.iter().any(|other| state_key(other, now).map(|state| state.0) == said.map(|state| state.0))
        });
        let (key, date) = match said {
            Some((key, date)) => (key, date),
            None => ("", None),
        };
        if key.is_empty() && made.is_none() {
            continue;
        }
        noted.push(WorkspaceNote { id: org.id.clone(), key, date, made });
    }
    noted
}

/// A workspace's name in a flat list, with its note.
pub fn workspace_label(name: &str, note: Option<&str>) -> String {
    match note.filter(|note| !note.is_empty()) {
        Some(note) => format!("{name} ({note})"),
        None => name.to_owned(),
    }
}

/// The waiting screen's line: when the account goes for good, while that's still ahead.
pub fn account_deleting_key(due_at: Option<i64>, now: i64) -> &'static str {
    if due_at.is_some_and(|due| due > now) { "accountDeleting.text" } else { "accountDeleting.textLate" }
}

/// The proof deleting takes: a code where the server sends email, a password (added first if there is none), or a fresh
/// sign-in on this Mac.
pub fn deletion_proof(sends_email: bool, has_password: Option<bool>, on_this_mac: bool) -> DeletionProof {
    if sends_email {
        DeletionProof::Code
    } else if on_this_mac {
        DeletionProof::ThisMac
    } else if has_password == Some(false) {
        DeletionProof::AddPassword
    } else {
        DeletionProof::Password
    }
}

/// What the deletion sends as its proof, and whether it can yet.
pub fn proof_to_send(kind: DeletionProof, typed: &ProofState) -> (Value, bool) {
    let input = match kind {
        DeletionProof::Code => json!({ "code": typed.code }),
        DeletionProof::Password => json!({ "password": typed.password }),
        DeletionProof::AddPassword | DeletionProof::ThisMac => json!({}),
    };
    let ready = match kind {
        DeletionProof::Code => typed.sent && typed.code.len() == DELETION_CODE_LENGTH,
        DeletionProof::Password => !typed.password.is_empty(),
        DeletionProof::ThisMac => typed.fresh,
        DeletionProof::AddPassword => false,
    };
    (input, ready)
}

/// Where a key, a connection, a mailbox or a database someone added is disconnected: its workspace's settings.
pub fn stays_behind_section(kind: &str) -> &'static str {
    if kind == "key" { "usage" } else { "connectors" }
}

/// The ways out of a workspace that keeps the account, as the web app's paths.
pub fn sole_owner_ways_out(org_id: &str, setting_up: bool) -> Value {
    if setting_up {
        json!({ "people": "/onboarding", "delete": "/onboarding?delete=1" })
    } else {
        json!({
            "people": format!("/org/{org_id}/settings/members"),
            "delete": format!("/org/{org_id}/settings/general?delete=1"),
        })
    }
}

/// A workspace's state: suspended, being deleted, or open.
pub fn workspace_state(workspace: &Workspace) -> &'static str {
    if workspace.suspended {
        "suspended"
    } else if workspace.deleting {
        "deleting"
    } else {
        "open"
    }
}

/// What a workspace that closes with the account says it holds, by its counts; none from an older server.
pub fn closes_key(agents: Option<i64>, messages: Option<i64>) -> &'static str {
    let (Some(agents), Some(messages)) = (agents, messages) else { return "deleteAccount.closes" };
    if agents > 0 || messages > 0 { "deleteAccount.closesWith" } else { "deleteAccount.closesEmpty" }
}

fn note_json(note: &WorkspaceNote) -> Value {
    json!({ "id": note.id, "key": note.key, "date": note.date, "made": note.made })
}

/// The state the card reads.
pub fn view() -> Value {
    let now = 1_700_000_000_000;
    let acme = Workspace {
        id: "w1".to_owned(),
        name: "Acme".to_owned(),
        role: Some("owner".to_owned()),
        created_at: Some(now - 90 * 86_400_000),
        ..Workspace::default()
    };
    let client = Workspace {
        id: "w2".to_owned(),
        name: "Client".to_owned(),
        role: Some("member".to_owned()),
        created_at: Some(now - 30 * 86_400_000),
        ..Workspace::default()
    };
    let suspended = Workspace { id: "w3".to_owned(), name: "Old".to_owned(), suspended: true, ..Workspace::default() };
    let deleting = Workspace {
        id: "w4".to_owned(),
        name: "Closing".to_owned(),
        role: Some("owner".to_owned()),
        deleting: true,
        deletion_due: Some(now + 3 * 86_400_000),
        created_at: Some(now - 10 * 86_400_000),
        ..Workspace::default()
    };
    let late = Workspace { deletion_due: Some(now - 1_000), ..deleting.clone() };
    let onboarding = Workspace {
        id: "w5".to_owned(),
        name: "New".to_owned(),
        role: Some("owner".to_owned()),
        onboarding: true,
        ..Workspace::default()
    };
    let twin_a = Workspace {
        id: "w6".to_owned(),
        name: "Studio".to_owned(),
        created_at: Some(now - 5 * 86_400_000),
        ..Workspace::default()
    };
    let twin_b = Workspace {
        id: "w7".to_owned(),
        name: "studio".to_owned(),
        created_at: Some(now - 2 * 86_400_000),
        ..Workspace::default()
    };
    let orgs = vec![acme.clone(), client.clone(), suspended.clone(), deleting.clone(), onboarding.clone()];
    let notes = workspace_notes(&[acme.clone(), deleting.clone(), suspended.clone(), twin_a, twin_b], now);
    let note = notes.iter().find(|note| note.id == "w4").map(|note| note.key).unwrap_or_default();
    let labelled = workspace_label("Acme", Some("closing"));
    let others = other_workspaces(&orgs, "w1");
    let deletable = deletable_workspaces(&orgs);
    let (code_input, code_ready) = proof_to_send(
        DeletionProof::Code,
        &ProofState { sent: true, code: "123456".to_owned(), ..ProofState::default() },
    );
    let (_, code_short) = proof_to_send(
        DeletionProof::Code,
        &ProofState { sent: true, code: "12345".to_owned(), ..ProofState::default() },
    );
    let (password_input, password_ready) =
        proof_to_send(DeletionProof::Password, &ProofState { password: "hunter2".to_owned(), ..ProofState::default() });
    let (_, fresh_ready) = proof_to_send(DeletionProof::ThisMac, &ProofState { fresh: true, ..ProofState::default() });
    let (_, add_ready) =
        proof_to_send(DeletionProof::AddPassword, &ProofState { fresh: true, ..ProofState::default() });
    json!({
        "headline": format!("{} days · {} open sections", DELETION_DAYS, SETTINGS_OPEN_WHILE_DELETING.len()),
        "tone": "accent",
        "icon": "trash",
        "days": DELETION_DAYS,
        "codeLength": DELETION_CODE_LENGTH,
        "openSections": SETTINGS_OPEN_WHILE_DELETING,
        "workspaces": {
            "opens": [workspace_opens(&acme), workspace_opens(&suspended), workspace_opens(&onboarding)],
            "outOfReach": {
                "none": account_out_of_reach(&[suspended.clone(), onboarding.clone()]),
                "one": account_out_of_reach(&[acme.clone()]),
            },
            "other": {
                "count": others.len(),
                "order": others.iter().map(|org| org.id.clone()).collect::<Vec<_>>(),
            },
            "deletable": {
                "count": deletable.len(),
                "ids": deletable.iter().map(|org| org.id.clone()).collect::<Vec<_>>(),
            },
            "states": {
                "open": workspace_state(&acme),
                "suspended": workspace_state(&suspended),
                "deleting": workspace_state(&deleting),
            },
        },
        "deletion": {
            "due": deletion_due_from(now),
            "restorable": [restorable(&deleting, now), restorable(&late, now), restorable(&client, now)],
            "banner": deleting_key(&deleting, now),
            "late": deleting_key(&late, now),
            "byYou": deleted_by_key(Some(now), true),
            "by": deleted_by_key(Some(now), false),
            "none": deleted_by_key(None, true),
        },
        "settings": {
            "open": deletion_open_section("vault"),
            "closed": deletion_open_section("general"),
            "frozen": settings_frozen(true, "general"),
            "kept": settings_frozen(true, "billing"),
            "active": settings_frozen(false, "general"),
        },
        "account": {
            "text": account_deleting_key(Some(now + 100_000), now),
            "late": account_deleting_key(Some(now - 1_000), now),
            "none": account_deleting_key(None, now),
        },
        "proof": {
            "email": deletion_proof(true, Some(false), true).as_str(),
            "mac": deletion_proof(false, Some(false), true).as_str(),
            "add": deletion_proof(false, Some(false), false).as_str(),
            "password": deletion_proof(false, Some(true), false).as_str(),
            "unknown": deletion_proof(false, None, false).as_str(),
            "code": { "input": code_input, "ready": code_ready, "short": code_short },
            "passwordSend": { "input": password_input, "ready": password_ready },
            "macSend": { "ready": fresh_ready },
            "addSend": { "ready": add_ready },
        },
        "stays": { "key": stays_behind_section("key"), "other": stays_behind_section("connection") },
        "ways": {
            "onboarding": sole_owner_ways_out("w5", true),
            "org": sole_owner_ways_out("w1", false),
        },
        "notes": notes.iter().map(note_json).collect::<Vec<_>>(),
        "note": { "deleting": note, "label": labelled },
        "closes": {
            "with": closes_key(Some(3), Some(40)),
            "empty": closes_key(Some(0), Some(0)),
            "unknown": closes_key(None, Some(4)),
        },
        "line": format!("deleting.banner · {labelled}"),
        "summary": [
            { "key": "days", "value": DELETION_DAYS.to_string() },
            { "key": "openSections", "value": SETTINGS_OPEN_WHILE_DELETING.len().to_string() },
            { "key": "notes", "value": notes.len().to_string() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn workspace(id: &str, role: &str) -> Workspace {
        Workspace { id: id.to_owned(), name: id.to_owned(), role: Some(role.to_owned()), ..Workspace::default() }
    }

    #[test]
    fn the_dates_and_the_lines() {
        // seven days, then it goes
        assert_eq!(deletion_due_from(1_000), 1_000 + 7 * 86_400_000);
        let now = 1_000;
        let deleting = Workspace { deleting: true, deletion_due: Some(2_000), ..workspace("w1", "owner") };
        let late = Workspace { deletion_due: Some(500), ..deleting.clone() };
        assert!(restorable(&deleting, now));
        assert!(!restorable(&late, now));
        assert!(!restorable(&workspace("w2", "member"), now));
        assert_eq!(deleting_key(&deleting, now), "deleting.banner");
        assert_eq!(deleting_key(&late, now), "deleting.title");
        // who deleted it
        assert_eq!(deleted_by_key(Some(10), true), Some("deleting.byYou"));
        assert_eq!(deleted_by_key(Some(10), false), Some("deleting.by"));
        assert_eq!(deleted_by_key(None, true), None);
        // the waiting screen
        assert_eq!(account_deleting_key(Some(2_000), now), "accountDeleting.text");
        assert_eq!(account_deleting_key(Some(500), now), "accountDeleting.textLate");
        assert_eq!(account_deleting_key(None, now), "accountDeleting.textLate");
        // the sections that stay open while it goes
        assert_eq!(SETTINGS_OPEN_WHILE_DELETING.len(), 13);
        assert!(deletion_open_section("vault"));
        assert!(!deletion_open_section("general"));
        assert!(settings_frozen(true, "general"));
        assert!(!settings_frozen(true, "billing"));
        assert!(!settings_frozen(false, "general"));
        // what closes with the account
        assert_eq!(closes_key(Some(3), Some(40)), "deleteAccount.closesWith");
        assert_eq!(closes_key(Some(0), Some(0)), "deleteAccount.closesEmpty");
        assert_eq!(closes_key(None, Some(4)), "deleteAccount.closes");
    }

    #[test]
    fn the_workspaces() {
        let acme = workspace("acme", "owner");
        let member = workspace("client", "member");
        let suspended = Workspace { suspended: true, ..workspace("old", "owner") };
        let onboarding = Workspace { onboarding: true, ..workspace("new", "owner") };
        // a workspace that opens: not suspended, not still being set up; one being deleted opens too
        assert!(workspace_opens(&acme));
        assert!(!workspace_opens(&suspended));
        assert!(!workspace_opens(&onboarding));
        assert!(workspace_opens(&Workspace { deleting: true, ..acme.clone() }));
        let invited = Workspace { onboarding: true, ..member.clone() };
        assert!(workspace_opens(&invited));
        // the suspended screen's offer, and where it sends them
        assert!(account_out_of_reach(&[suspended.clone(), onboarding.clone()]));
        assert!(!account_out_of_reach(&[acme.clone()]));
        let orgs = vec![acme.clone(), member.clone(), suspended.clone(), onboarding.clone()];
        let others = other_workspaces(&orgs, "acme");
        assert_eq!(others.iter().map(|org| org.id.as_str()).collect::<Vec<_>>(), ["client", "new"]);
        assert!(other_workspaces(&[acme.clone()], "acme").is_empty());
        // the ones they could delete instead of the account
        let deletable =
            deletable_workspaces(&[acme.clone(), member, suspended, Workspace { deleting: true, ..acme.clone() }]);
        assert_eq!(deletable.iter().map(|org| org.id.as_str()).collect::<Vec<_>>(), ["acme"]);
        // a workspace's state
        assert_eq!(workspace_state(&acme), "open");
        assert_eq!(workspace_state(&Workspace { suspended: true, ..acme.clone() }), "suspended");
        assert_eq!(workspace_state(&Workspace { deleting: true, ..acme.clone() }), "deleting");
        // a name in a flat list
        assert_eq!(workspace_label("Acme", Some("closing")), "Acme (closing)");
        assert_eq!(workspace_label("Acme", None), "Acme");
        assert_eq!(workspace_label("Acme", Some("")), "Acme");
    }

    #[test]
    fn the_notes() {
        let now = 1_700_000_000_000;
        let acme =
            Workspace { name: "Acme".to_owned(), created_at: Some(now - 10 * 86_400_000), ..workspace("w1", "owner") };
        let deleting = Workspace {
            name: "Closing".to_owned(),
            deleting: true,
            deletion_due: Some(now + 3 * 86_400_000),
            ..workspace("w2", "owner")
        };
        let late = Workspace { id: "w3".to_owned(), name: "Late".to_owned(), deletion_due: None, ..deleting.clone() };
        let suspended = Workspace { name: "Old".to_owned(), suspended: true, ..workspace("w4", "owner") };
        let notes = workspace_notes(&[acme.clone(), deleting.clone(), late.clone(), suspended.clone()], now);
        assert_eq!(notes.iter().map(|note| note.id.as_str()).collect::<Vec<_>>(), ["w2", "w3", "w4"]);
        assert_eq!(notes[0].key, "deleting.row");
        assert_eq!(notes[0].date, Some(now + 3 * 86_400_000));
        assert_eq!(notes[1].key, "deleting.rowLate");
        assert_eq!(notes[1].date, None);
        assert_eq!(notes[2].key, "standing.row");
        // two same-named workspaces differ by when each was made
        let twin_a =
            Workspace { name: "Studio".to_owned(), created_at: Some(now - 5 * 86_400_000), ..workspace("w5", "owner") };
        let twin_b =
            Workspace { name: "studio".to_owned(), created_at: Some(now - 2 * 86_400_000), ..workspace("w6", "owner") };
        let notes = workspace_notes(&[twin_a, twin_b], now);
        assert_eq!(notes.len(), 2);
        assert_eq!(notes[0].key, "");
        assert_eq!(notes[0].made, Some(now - 5 * 86_400_000));
        assert_eq!(notes[1].made, Some(now - 2 * 86_400_000));
        // alone, a workspace has no note
        let alone = Workspace { name: "Alone".to_owned(), created_at: Some(now), ..workspace("w7", "owner") };
        assert!(workspace_notes(&[alone], now).is_empty());
    }

    #[test]
    fn the_proof_and_the_ways() {
        // the proof deleting takes
        assert_eq!(deletion_proof(true, Some(false), true), DeletionProof::Code);
        assert_eq!(deletion_proof(false, Some(false), true), DeletionProof::ThisMac);
        assert_eq!(deletion_proof(false, Some(false), false), DeletionProof::AddPassword);
        assert_eq!(deletion_proof(false, Some(true), false), DeletionProof::Password);
        assert_eq!(deletion_proof(false, None, false), DeletionProof::Password);
        assert_eq!(DeletionProof::AddPassword.as_str(), "addPassword");
        // what it sends, and whether it can yet
        let (input, ready) = proof_to_send(
            DeletionProof::Code,
            &ProofState { sent: true, code: "123456".to_owned(), ..ProofState::default() },
        );
        assert_eq!(input, json!({ "code": "123456" }));
        assert!(ready);
        let (_, short) = proof_to_send(
            DeletionProof::Code,
            &ProofState { sent: true, code: "12345".to_owned(), ..ProofState::default() },
        );
        assert!(!short);
        let (_, unsent) =
            proof_to_send(DeletionProof::Code, &ProofState { code: "123456".to_owned(), ..ProofState::default() });
        assert!(!unsent);
        let (input, ready) = proof_to_send(
            DeletionProof::Password,
            &ProofState { password: "hunter2".to_owned(), ..ProofState::default() },
        );
        assert_eq!(input, json!({ "password": "hunter2" }));
        assert!(ready);
        let (_, empty) = proof_to_send(DeletionProof::Password, &ProofState::default());
        assert!(!empty);
        let (input, ready) =
            proof_to_send(DeletionProof::ThisMac, &ProofState { fresh: true, ..ProofState::default() });
        assert_eq!(input, json!({}));
        assert!(ready);
        let (_, add) = proof_to_send(DeletionProof::AddPassword, &ProofState { fresh: true, ..ProofState::default() });
        assert!(!add);
        // where a key or a connection is disconnected
        assert_eq!(stays_behind_section("key"), "usage");
        assert_eq!(stays_behind_section("connection"), "connectors");
        // the ways out of a workspace that keeps the account
        assert_eq!(
            sole_owner_ways_out("w5", true),
            json!({ "people": "/onboarding", "delete": "/onboarding?delete=1" })
        );
        assert_eq!(
            sole_owner_ways_out("w1", false),
            json!({ "people": "/org/w1/settings/members", "delete": "/org/w1/settings/general?delete=1" })
        );
    }

    #[test]
    fn the_state_view() {
        let state = view();
        assert_eq!(state["days"], 7);
        assert_eq!(state["codeLength"], 6);
        assert_eq!(state["openSections"].as_array().unwrap().len(), 13);
        assert_eq!(state["workspaces"]["opens"], json!([true, false, false]));
        assert_eq!(state["workspaces"]["outOfReach"]["none"], true);
        assert_eq!(state["workspaces"]["outOfReach"]["one"], false);
        assert_eq!(state["workspaces"]["other"]["order"], json!(["w2", "w4", "w5"]));
        assert_eq!(state["workspaces"]["deletable"]["ids"], json!(["w1", "w5"]));
        assert_eq!(state["workspaces"]["states"]["deleting"], "deleting");
        assert_eq!(state["deletion"]["due"], 1_700_604_800_000_i64);
        assert_eq!(state["deletion"]["restorable"], json!([true, false, false]));
        assert_eq!(state["deletion"]["banner"], "deleting.banner");
        assert_eq!(state["deletion"]["late"], "deleting.title");
        assert_eq!(state["deletion"]["byYou"], "deleting.byYou");
        assert_eq!(state["deletion"]["none"], null);
        assert_eq!(state["settings"]["open"], true);
        assert_eq!(state["settings"]["frozen"], true);
        assert_eq!(state["settings"]["active"], false);
        assert_eq!(state["account"]["text"], "accountDeleting.text");
        assert_eq!(state["account"]["none"], "accountDeleting.textLate");
        assert_eq!(state["proof"]["email"], "code");
        assert_eq!(state["proof"]["add"], "addPassword");
        assert_eq!(state["proof"]["code"]["ready"], true);
        assert_eq!(state["proof"]["code"]["short"], false);
        assert_eq!(state["proof"]["code"]["input"]["code"], "123456");
        assert_eq!(state["proof"]["passwordSend"]["input"]["password"], "hunter2");
        assert_eq!(state["proof"]["macSend"]["ready"], true);
        assert_eq!(state["proof"]["addSend"]["ready"], false);
        assert_eq!(state["stays"]["key"], "usage");
        assert_eq!(state["ways"]["onboarding"]["people"], "/onboarding");
        assert_eq!(state["ways"]["org"]["delete"], "/org/w1/settings/general?delete=1");
        assert_eq!(state["note"]["deleting"], "deleting.row");
        assert_eq!(state["note"]["label"], "Acme (closing)");
        assert_eq!(state["notes"].as_array().unwrap().len(), 4);
        assert_eq!(state["closes"]["with"], "deleteAccount.closesWith");
        assert_eq!(state["closes"]["empty"], "deleteAccount.closesEmpty");
        assert_eq!(state["summary"][0]["key"], "days");
    }
}
