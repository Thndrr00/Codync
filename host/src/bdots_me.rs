#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `apps/mobile/src/features/me/logic.ts` (Apache 2.0): "Você" — the account
//! form (what changed, what is wrong with it, the server's error as our text), the photo upload's type, the open issues
//! with me, the last conversation of each workspace, and what the app opens when it starts.
//!
//! A handle is 2 to 32 characters, the first a lowercase letter or digit, the rest those plus `-` and `_`; a photo's
//! bytes decide its type first, then the reported type and the name. A server from before account deletion had a
//! preflight answers 404 and falls back to its fixed lines. Only `botInsights` uses this.
//!
//! `bdots_app_links` decodes the route's escapes; the start choice is the shared home's rule, kept here.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};

/// The shortest handle the server takes.
pub const HANDLE_MIN: usize = 2;

/// The longest handle the server takes.
pub const HANDLE_MAX: usize = 32;

/// The photo upload's limit in base64 characters (2 MB of image).
pub const PHOTO_MAX_BASE64: usize = 2_796_000;

/// The account form as the screen edits it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AccountDraft {
    pub name: String,
    pub handle: String,
    /// An IANA zone; none means the workspace's.
    pub zone: Option<String>,
}

/// What is wrong with the form.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccountProblem {
    NameEmpty,
    HandleInvalid,
}

impl AccountProblem {
    pub fn as_str(self) -> &'static str {
        match self {
            AccountProblem::NameEmpty => "nameEmpty",
            AccountProblem::HandleInvalid => "handleInvalid",
        }
    }
}

/// The profile's changed fields: the @ and the zone, only when they changed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProfileChanges {
    pub handle: Option<String>,
    /// `Some(None)` clears the zone back to the workspace's.
    pub timezone: Option<Option<String>>,
}

/// The calls the form's OK makes: the account's name and the workspace's profile, only if changed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AccountChanges {
    pub name: Option<String>,
    pub profile: Option<ProfileChanges>,
}

/// A person a task is assigned to, or a role.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Assignee {
    /// `person` or a role's own kind.
    pub kind: String,
    pub id: String,
}

/// An issue as the count reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IssueRef {
    pub status: String,
    pub assignees: Vec<Assignee>,
}

/// One of my channels.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChannelRef {
    pub id: String,
    pub is_member: bool,
}

/// One of my direct messages.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DmRef {
    pub channel_id: String,
}

/// What the app was told to open first.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StartChoice {
    /// `channel`, `last` or a page of its own.
    pub page: String,
    pub channel_id: Option<String>,
}

/// A workspace group across the signed-in servers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkspaceGroup {
    pub current: bool,
    pub org_ids: Vec<String>,
    pub failed: bool,
}

/// The workspaces beyond the one open.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WorkspacesBeyond {
    pub others: usize,
    pub servers: usize,
}

/// A person's @ as the server stores it: trimmed, its leading @ gone, lowercase.
pub fn normalize_handle(value: &str) -> String {
    let trimmed = value.trim();
    trimmed.strip_prefix('@').unwrap_or(trimmed).to_lowercase()
}

/// Whether a handle is one the server takes (2 to 32, lowercase, no spaces).
pub fn valid_handle(value: &str) -> bool {
    let handle = normalize_handle(value);
    let bytes = handle.as_bytes();
    (HANDLE_MIN..=HANDLE_MAX).contains(&bytes.len())
        && bytes[0].is_ascii_lowercase()
        && bytes[1..]
            .iter()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || *byte == b'-' || *byte == b'_')
}

/// What is wrong with the form (shown under it; OK stays off).
pub fn account_problem(draft: &AccountDraft) -> Option<AccountProblem> {
    if draft.name.trim().is_empty() {
        return Some(AccountProblem::NameEmpty);
    }
    if !valid_handle(&draft.handle) {
        return Some(AccountProblem::HandleInvalid);
    }
    None
}

/// The calls the form's OK makes: the name (the account) and the @ and zone (this workspace), only if changed.
pub fn account_changes(initial: &AccountDraft, draft: &AccountDraft) -> AccountChanges {
    let mut out = AccountChanges::default();
    let name = draft.name.trim();
    if name != initial.name.trim() {
        out.name = Some(name.to_owned());
    }
    let mut profile = ProfileChanges::default();
    let handle = normalize_handle(&draft.handle);
    if handle != normalize_handle(&initial.handle) {
        profile.handle = Some(handle);
    }
    if draft.zone != initial.zone {
        profile.timezone = Some(draft.zone.clone());
    }
    if profile.handle.is_some() || profile.timezone.is_some() {
        out.profile = Some(profile);
    }
    out
}

/// The server's error code for a handle as our text's key; none means the generic one.
pub fn handle_error_key(code: Option<&str>) -> Option<&'static str> {
    match code {
        Some("handle.invalid") => Some("handleInvalid"),
        Some("handle.taken") => Some("handleTaken"),
        Some("handle.taken_by_agent") => Some("handleAgent"),
        _ => None,
    }
}

/// The type the photo upload accepts: JPEG, PNG or WebP, the bytes deciding first.
pub fn photo_content_type(mime_type: Option<&str>, file_name: Option<&str>, base64: Option<&str>) -> &'static str {
    let raw = base64.unwrap_or("");
    let data = match raw.strip_prefix("data:") {
        Some(rest) => {
            rest.split_once(";base64,").map_or(raw, |(meta, body)| if meta.contains(';') { raw } else { body })
        }
        None => raw,
    };
    let head: String = data.chars().take(16).collect();
    if head.starts_with("/9j/") {
        return "image/jpeg";
    }
    if head.starts_with("iVBORw0KGgo") {
        return "image/png";
    }
    if head.starts_with("UklGR") {
        return "image/webp";
    }
    let mime = mime_type.unwrap_or("").to_lowercase();
    let extension = file_name.unwrap_or("").to_lowercase().rsplit('.').next().unwrap_or("").to_owned();
    if mime == "image/png" || (mime.is_empty() && extension == "png") {
        return "image/png";
    }
    if mime == "image/webp" || (mime.is_empty() && extension == "webp") {
        return "image/webp";
    }
    "image/jpeg"
}

/// "N with me" in the workspace: open issues (not done or canceled) I am one of the assignees of.
pub fn open_issues_with_me(issues: Option<&[IssueRef]>, me_id: Option<&str>) -> usize {
    let Some(me_id) = me_id else {
        return 0;
    };
    let Some(issues) = issues else {
        return 0;
    };
    issues
        .iter()
        .filter(|issue| {
            issue.status != "done"
                && issue.status != "canceled"
                && issue.assignees.iter().any(|assignee| assignee.kind == "person" && assignee.id == me_id)
        })
        .count()
}

/// The last conversation opened in each workspace on this phone, from what storage holds.
pub fn places_of(raw: Option<&str>) -> BTreeMap<String, String> {
    let Some(raw) = raw else {
        return BTreeMap::new();
    };
    let Ok(Value::Object(by_workspace)) = serde_json::from_str::<Value>(raw) else {
        return BTreeMap::new();
    };
    by_workspace
        .into_iter()
        .filter_map(|(workspace, place)| place.as_str().map(|place| (workspace, place.to_owned())))
        .collect()
}

/// The places with this workspace's set to a conversation's link.
pub fn with_place(raw: Option<&str>, workspace: &str, href: &str) -> String {
    let mut places = places_of(raw);
    places.insert(workspace.to_owned(), href.to_owned());
    serde_json::to_string(&places).unwrap_or_default()
}

/// The conversation a link opens (`/chat/<channelId>?thread=…`), if it is one.
pub fn chat_channel_of(href: &str) -> Option<String> {
    let rest = href.strip_prefix("/chat/")?;
    let channel = rest.split(['/', '?', '#']).next().unwrap_or("");
    (!channel.is_empty()).then(|| channel.to_owned())
}

/// The conversations I'm in: my channels and my DMs (`/channels` lists no DM).
pub fn conversation_ids(channels: &[ChannelRef], dms: &[DmRef]) -> BTreeSet<String> {
    let mut out: BTreeSet<String> =
        channels.iter().filter(|channel| channel.is_member).map(|channel| channel.id.clone()).collect();
    out.extend(dms.iter().map(|dm| dm.channel_id.clone()));
    out
}

/// What the app opens over Conversas: the chosen channel, or where the person was last, else nothing (Conversas).
pub fn start_href(
    choice: Option<&StartChoice>,
    places: Option<&str>,
    workspace: &str,
    in_channel: &BTreeSet<String>,
    newest: Option<&str>,
) -> Option<String> {
    let last = places_of(places).get(workspace).cloned();
    let last_channel = last.as_deref().and_then(chat_channel_of);
    let here = last_channel.filter(|channel| in_channel.contains(channel)).and_then(|_| last.clone());
    if let Some(choice) = choice {
        if choice.page == "channel" {
            if let Some(channel) = choice.channel_id.as_ref().filter(|channel| in_channel.contains(*channel)) {
                return Some(format!("/chat/{channel}"));
            }
        }
        if choice.page == "last" {
            if let Some(place) = newest.map(str::to_owned).or(here) {
                return Some(place);
            }
        }
    }
    None
}

/// The workspaces beyond the one open: how many more, and on how many other servers they sit.
pub fn workspaces_beyond(groups: &[WorkspaceGroup], open_org: Option<&str>) -> WorkspacesBeyond {
    let mut out = WorkspacesBeyond::default();
    for group in groups {
        let here = group.org_ids.iter().filter(|id| !(group.current && Some(id.as_str()) == open_org)).count();
        out.others += here;
        if !group.current && (here > 0 || group.failed) {
            out.servers += 1;
        }
    }
    out
}

/// Whether the server has a referral service, so Affiliates shows.
pub fn offers_referrals(referrals_url: Option<&str>) -> bool {
    referrals_url.is_some_and(|url| !url.is_empty())
}

/// The state the card reads.
pub fn view() -> Value {
    let initial = AccountDraft { name: "Ada Lovelace".to_owned(), handle: "ada".to_owned(), zone: None };
    let draft = AccountDraft {
        name: " Bo Lovelace ".to_owned(),
        handle: "@Bo_L".to_owned(),
        zone: Some("Europe/Lisbon".to_owned()),
    };
    let changes = account_changes(&initial, &draft);
    let profile = changes.profile.as_ref();
    let places = r#"{"org1":"/chat/c1?thread=t1","org2":"/drive"}"#;
    let channels =
        vec![ChannelRef { id: "c1".to_owned(), is_member: true }, ChannelRef { id: "c2".to_owned(), is_member: false }];
    let dms = vec![DmRef { channel_id: "d1".to_owned() }];
    let in_channel = conversation_ids(&channels, &dms);
    let issues = vec![
        IssueRef {
            status: "open".to_owned(),
            assignees: vec![
                Assignee { kind: "person".to_owned(), id: "u1".to_owned() },
                Assignee { kind: "person".to_owned(), id: "u2".to_owned() },
            ],
        },
        IssueRef {
            status: "done".to_owned(),
            assignees: vec![Assignee { kind: "person".to_owned(), id: "u1".to_owned() }],
        },
        IssueRef {
            status: "in_progress".to_owned(),
            assignees: vec![Assignee { kind: "role".to_owned(), id: "u1".to_owned() }],
        },
    ];
    let groups = vec![
        WorkspaceGroup { current: true, org_ids: vec!["org1".to_owned(), "org2".to_owned()], failed: false },
        WorkspaceGroup { current: false, org_ids: vec!["org3".to_owned()], failed: true },
    ];
    let beyond = workspaces_beyond(&groups, Some("org1"));
    json!({
        "headline": format!("@{} · {} open issues", normalize_handle(&draft.handle), open_issues_with_me(Some(&issues), Some("u1"))),
        "tone": "accent",
        "icon": "person.crop.circle",
        "handles": {
            "normalized": normalize_handle("  @Ana_L "),
            "valid": valid_handle("an"),
            "short": valid_handle("a"),
            "long": valid_handle(&"a".repeat(HANDLE_MAX + 1)),
            "spaced": valid_handle("a b"),
        },
        "problems": {
            "ok": account_problem(&AccountDraft { name: "Ada".to_owned(), handle: "ada".to_owned(), zone: None }),
            "empty": account_problem(&AccountDraft { name: " ".to_owned(), handle: "ada".to_owned(), zone: None }).map(AccountProblem::as_str),
            "bad": account_problem(&AccountDraft { name: "Ada".to_owned(), handle: "a".to_owned(), zone: None }).map(AccountProblem::as_str),
        },
        "changes": {
            "name": changes.name,
            "handle": profile.and_then(|profile| profile.handle.clone()),
            "timezone": profile.and_then(|profile| profile.timezone.clone()).flatten(),
            "timezoneChanged": profile.is_some_and(|profile| profile.timezone.is_some()),
        },
        "errors": {
            "invalid": handle_error_key(Some("handle.invalid")),
            "taken": handle_error_key(Some("handle.taken")),
            "agent": handle_error_key(Some("handle.taken_by_agent")),
            "other": handle_error_key(Some("nope")),
        },
        "photos": {
            "jpeg": photo_content_type(None, None, Some("/9j/4AAQ")),
            "png": photo_content_type(None, None, Some("iVBORw0KGgoAAAA")),
            "webp": photo_content_type(None, None, Some("UklGRgAAAA")),
            "typed": photo_content_type(Some("image/png"), None, None),
            "fallback": photo_content_type(None, Some("logo.jpeg"), None),
            "max": PHOTO_MAX_BASE64,
        },
        "issues": open_issues_with_me(Some(&issues), Some("u1")),
        "places": places_of(Some(places)),
        "withPlace": with_place(Some(places), "org1", "/chat/c9"),
        "channel": chat_channel_of("/chat/c1?thread=t1"),
        "start": {
            "channel": start_href(Some(&StartChoice { page: "channel".to_owned(), channel_id: Some("c1".to_owned()) }), Some(places), "org1", &in_channel, None),
            "last": start_href(Some(&StartChoice { page: "last".to_owned(), channel_id: None }), Some(places), "org2", &in_channel, None),
            "newest": start_href(Some(&StartChoice { page: "last".to_owned(), channel_id: None }), Some(places), "org2", &in_channel, Some("/chat/c7")),
            "home": start_href(Some(&StartChoice { page: "channel".to_owned(), channel_id: Some("c2".to_owned()) }), Some(places), "org1", &in_channel, None),
        },
        "conversations": in_channel,
        "workspaces": { "others": beyond.others, "servers": beyond.servers },
        "referrals": {
            "yes": offers_referrals(Some("https://example.com/r")),
            "empty": offers_referrals(Some("")),
            "none": offers_referrals(None),
        },
        "line": format!("@{} · {} conversations", normalize_handle(&draft.handle), in_channel.len()),
        "summary": [
            { "key": "issues", "value": open_issues_with_me(Some(&issues), Some("u1")).to_string() },
            { "key": "workspaces", "value": beyond.others.to_string() },
            { "key": "conversations", "value": in_channel.len().to_string() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_handles() {
        assert_eq!(normalize_handle("  @Ana_L "), "ana_l");
        assert_eq!(normalize_handle("ADA"), "ada");
        // 2 to 32, lowercase, no spaces
        assert!(valid_handle("an"));
        assert!(valid_handle("a1"));
        assert!(valid_handle("a-b_c"));
        assert!(valid_handle(&"a".repeat(HANDLE_MAX)));
        assert!(!valid_handle("a"));
        assert!(!valid_handle(&"a".repeat(HANDLE_MAX + 1)));
        assert!(!valid_handle("a b"));
        assert!(!valid_handle("-ab"));
        assert!(!valid_handle(""));
        // the form's checks
        let draft = AccountDraft { name: "Ada".to_owned(), handle: "ada".to_owned(), zone: None };
        assert_eq!(account_problem(&draft), None);
        assert_eq!(
            account_problem(&AccountDraft { name: "  ".to_owned(), ..draft.clone() }),
            Some(AccountProblem::NameEmpty)
        );
        assert_eq!(
            account_problem(&AccountDraft { name: "Ada".to_owned(), handle: "a".to_owned(), zone: None }),
            Some(AccountProblem::HandleInvalid)
        );
        // the server's error codes, as our words
        assert_eq!(handle_error_key(Some("handle.invalid")), Some("handleInvalid"));
        assert_eq!(handle_error_key(Some("handle.taken")), Some("handleTaken"));
        assert_eq!(handle_error_key(Some("handle.taken_by_agent")), Some("handleAgent"));
        assert_eq!(handle_error_key(Some("nope")), None);
        assert_eq!(handle_error_key(None), None);
        // the calls OK makes: only what changed
        let initial = AccountDraft { name: "Ada".to_owned(), handle: "ada".to_owned(), zone: None };
        let same = account_changes(
            &initial,
            &AccountDraft { name: " Ada ".to_owned(), handle: "@ADA".to_owned(), zone: None },
        );
        assert_eq!(same, AccountChanges::default());
        let changed = account_changes(
            &initial,
            &AccountDraft { name: "Bo".to_owned(), handle: "bo".to_owned(), zone: Some("Europe/Lisbon".to_owned()) },
        );
        assert_eq!(changed.name.as_deref(), Some("Bo"));
        let profile = changed.profile.unwrap();
        assert_eq!(profile.handle.as_deref(), Some("bo"));
        assert_eq!(profile.timezone, Some(Some("Europe/Lisbon".to_owned())));
        // clearing the zone goes through as null
        let cleared = account_changes(
            &AccountDraft { name: "Ada".to_owned(), handle: "ada".to_owned(), zone: Some("Europe/Lisbon".to_owned()) },
            &initial,
        );
        assert_eq!(cleared.profile.unwrap().timezone, Some(None));
    }

    #[test]
    fn the_photo_type() {
        // the bytes decide first
        assert_eq!(photo_content_type(Some("image/png"), Some("a.png"), Some("/9j/4AAQ")), "image/jpeg");
        assert_eq!(photo_content_type(None, None, Some("iVBORw0KGgoAAAA")), "image/png");
        assert_eq!(photo_content_type(None, None, Some("UklGRgAAAA")), "image/webp");
        // a data URI's prefix is skipped
        assert_eq!(photo_content_type(None, None, Some("data:image/png;base64,iVBORw0KGgo")), "image/png");
        // the reported type, then the name
        assert_eq!(photo_content_type(Some("image/webp"), Some("a.jpg"), None), "image/webp");
        assert_eq!(photo_content_type(None, Some("A.PNG"), None), "image/png");
        assert_eq!(photo_content_type(None, Some("a.webp"), None), "image/webp");
        assert_eq!(photo_content_type(None, Some("a.jpeg"), None), "image/jpeg");
        assert_eq!(photo_content_type(None, None, None), "image/jpeg");
    }

    #[test]
    fn the_issues_with_me() {
        let issues = vec![
            IssueRef {
                status: "open".to_owned(),
                assignees: vec![Assignee { kind: "person".to_owned(), id: "u1".to_owned() }],
            },
            IssueRef {
                status: "done".to_owned(),
                assignees: vec![Assignee { kind: "person".to_owned(), id: "u1".to_owned() }],
            },
            IssueRef {
                status: "canceled".to_owned(),
                assignees: vec![Assignee { kind: "person".to_owned(), id: "u1".to_owned() }],
            },
            IssueRef {
                status: "open".to_owned(),
                assignees: vec![Assignee { kind: "role".to_owned(), id: "u1".to_owned() }],
            },
            IssueRef {
                status: "open".to_owned(),
                assignees: vec![Assignee { kind: "person".to_owned(), id: "u2".to_owned() }],
            },
        ];
        assert_eq!(open_issues_with_me(Some(&issues), Some("u1")), 1);
        assert_eq!(open_issues_with_me(Some(&issues), None), 0);
        assert_eq!(open_issues_with_me(None, Some("u1")), 0);
    }

    #[test]
    fn the_places_and_the_start() {
        let raw = r#"{"org1":"/chat/c1?thread=t1","org2":"/drive","org3":2}"#;
        let places = places_of(Some(raw));
        assert_eq!(places["org1"], "/chat/c1?thread=t1");
        assert!(places.get("org3").is_none());
        assert!(places_of(None).is_empty());
        assert!(places_of(Some("nope")).is_empty());
        // set one, keeping the others
        let updated = with_place(Some(raw), "org1", "/chat/c9");
        assert!(updated.contains("/chat/c9"));
        assert!(updated.contains("/drive"));
        // the conversation a link opens
        assert_eq!(chat_channel_of("/chat/c1?thread=t1").as_deref(), Some("c1"));
        assert_eq!(chat_channel_of("/chat/c1#m").as_deref(), Some("c1"));
        assert_eq!(chat_channel_of("/chat/"), None);
        assert_eq!(chat_channel_of("/drive"), None);
        // the conversations I'm in: my channels and my DMs
        let in_channel = conversation_ids(
            &[
                ChannelRef { id: "c1".to_owned(), is_member: true },
                ChannelRef { id: "c2".to_owned(), is_member: false },
            ],
            &[DmRef { channel_id: "d1".to_owned() }],
        );
        assert!(in_channel.contains("c1"));
        assert!(in_channel.contains("d1"));
        assert!(!in_channel.contains("c2"));
        assert_eq!(in_channel.len(), 2);
        // what opens: the chosen channel while in it
        let channel = StartChoice { page: "channel".to_owned(), channel_id: Some("c1".to_owned()) };
        assert_eq!(start_href(Some(&channel), Some(raw), "org1", &in_channel, None).as_deref(), Some("/chat/c1"));
        // not in it: nothing (the home)
        let not_mine = StartChoice { page: "channel".to_owned(), channel_id: Some("c2".to_owned()) };
        assert_eq!(start_href(Some(&not_mine), Some(raw), "org1", &in_channel, None), None);
        // where they were last, checked, or the newest from any device
        let last = StartChoice { page: "last".to_owned(), channel_id: None };
        assert_eq!(
            start_href(Some(&last), Some(raw), "org1", &in_channel, None).as_deref(),
            Some("/chat/c1?thread=t1")
        );
        assert_eq!(start_href(Some(&last), Some(raw), "org2", &in_channel, None), None);
        assert_eq!(
            start_href(Some(&last), Some(raw), "org2", &in_channel, Some("/chat/c7")).as_deref(),
            Some("/chat/c7")
        );
        assert_eq!(start_href(None, Some(raw), "org1", &in_channel, None), None);
    }

    #[test]
    fn the_workspaces_and_the_referrals() {
        let groups = vec![
            WorkspaceGroup { current: true, org_ids: vec!["org1".to_owned(), "org2".to_owned()], failed: false },
            WorkspaceGroup { current: false, org_ids: vec!["org3".to_owned()], failed: false },
            WorkspaceGroup { current: false, org_ids: Vec::new(), failed: true },
            WorkspaceGroup { current: false, org_ids: Vec::new(), failed: false },
        ];
        // one more here, two other servers (one unknown)
        assert_eq!(workspaces_beyond(&groups, Some("org1")), WorkspacesBeyond { others: 2, servers: 2 });
        assert_eq!(workspaces_beyond(&groups, None), WorkspacesBeyond { others: 3, servers: 2 });
        assert!(offers_referrals(Some("https://example.com/r")));
        assert!(!offers_referrals(Some("")));
        assert!(!offers_referrals(None));
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["handles"]["normalized"], "ana_l");
        assert_eq!(state["handles"]["short"], false);
        assert_eq!(state["handles"]["spaced"], false);
        assert_eq!(state["problems"]["ok"], null);
        assert_eq!(state["problems"]["empty"], "nameEmpty");
        assert_eq!(state["problems"]["bad"], "handleInvalid");
        assert_eq!(state["changes"]["name"], "Bo Lovelace");
        assert_eq!(state["changes"]["handle"], "bo");
        assert_eq!(state["changes"]["timezone"], "Europe/Lisbon");
        assert_eq!(state["changes"]["timezoneChanged"], true);
        assert_eq!(state["errors"]["taken"], "handleTaken");
        assert_eq!(state["photos"]["png"], "image/png");
        assert_eq!(state["issues"], 1);
        assert_eq!(state["places"]["org2"], "/drive");
        assert_eq!(state["channel"], "c1");
        assert_eq!(state["start"]["channel"], "/chat/c1");
        assert_eq!(state["start"]["newest"], "/chat/c7");
        assert_eq!(state["start"]["home"], null);
        assert_eq!(state["workspaces"]["others"], 2);
        assert_eq!(state["referrals"]["empty"], false);
        assert_eq!(state["summary"][0]["key"], "issues");
    }
}
