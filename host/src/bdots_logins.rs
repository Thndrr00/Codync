#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's `apps/desktop/src/main/core/services/logins.ts`
//! (Apache 2.0): whose logins a bot runs on in a team computer set to "each person's own" — the
//! scope strings, the folders they map to and the line a bot shows. Only `botInsights` uses this.

use serde_json::{Value, json};

/// A team bot nobody owns yet.
pub const UNASSIGNED: &str = "member:unassigned";

/// Prefix of a member scope.
pub const MEMBER_PREFIX: &str = "member:";

/// The folder members' scopes live in, under the data folder.
pub const MEMBERS_DIR: &str = "members";

/// The home folder a scope's agents run with.
pub const HOME_DIR: &str = "home";

/// Mode where everyone shares the computer's logins.
pub const MODE_SHARED: &str = "shared";

/// Mode where each person has their own logins.
pub const MODE_OWN: &str = "own";

/// A member's scope.
pub fn member_scope(member_id: &str) -> String {
    format!("{MEMBER_PREFIX}{member_id}")
}

/// Whether a scope is a member's.
pub fn is_member_scope(scope: &str) -> bool {
    scope.starts_with(MEMBER_PREFIX)
}

/// The member a scope belongs to, if any.
pub fn member_of(scope: &str) -> Option<&str> {
    scope.strip_prefix(MEMBER_PREFIX)
}

/// The scope of a bot in a computer with a given mode.
pub fn scope_of_bot(mode: Option<&str>, member_id: Option<&str>) -> String {
    if mode != Some(MODE_OWN) {
        return String::new();
    }
    match member_id {
        Some(id) if !id.is_empty() => member_scope(id),
        _ => UNASSIGNED.to_owned(),
    }
}

/// The scope of a member's device: its own member, or none.
pub fn scope_of_member(mode: Option<&str>, member_id: Option<&str>) -> String {
    if mode != Some(MODE_OWN) {
        return String::new();
    }
    member_id.filter(|id| !id.is_empty()).map(member_scope).unwrap_or_default()
}

/// Whether logins are sorted by person.
pub fn own(mode: Option<&str>) -> bool {
    mode == Some(MODE_OWN)
}

/// A scope's folder name: its member id, with anything risky replaced.
pub fn scope_dir_name(scope: &str) -> Option<String> {
    if scope.is_empty() {
        return None;
    }
    let id = member_of(scope).unwrap_or(scope);
    let clean: String =
        id.chars().map(|c| if c.is_ascii_alphanumeric() || c == '_' || c == '-' { c } else { '_' }).collect();
    Some(if clean.is_empty() { "unnamed".to_owned() } else { clean })
}

/// A scope's folder under the data folder (the data folder itself when shared).
pub fn dir_of(data_dir: &str, scope: &str) -> String {
    match scope_dir_name(scope) {
        None => data_dir.to_owned(),
        Some(name) => format!("{data_dir}/{MEMBERS_DIR}/{name}"),
    }
}

/// The home folder a scope's agents run with (none for the computer's own).
pub fn home_of(data_dir: &str, scope: &str) -> Option<String> {
    if scope.is_empty() {
        return None;
    }
    Some(format!("{}/{HOME_DIR}", dir_of(data_dir, scope)))
}

/// A per-scope file (`agent-keys.json`, `vault.json`, `apps.json`).
pub fn file_of(data_dir: &str, scope: &str, name: &str) -> String {
    format!("{}/{name}", dir_of(data_dir, scope))
}

/// What the runtime gets for a scope.
pub fn login_env(scope: &str, data_dir: &str) -> Value {
    let mut out = json!({});
    if let Some(home) = home_of(data_dir, scope) {
        out["loginHome"] = Value::String(home);
    }
    if !scope.is_empty() {
        out["loginScope"] = Value::String(scope.to_owned());
    }
    out
}

/// The line a bot shows about whose logins it uses.
pub fn bot_logins_line(mode: Option<&str>, member_email: Option<&str>, member_id: Option<&str>) -> Option<String> {
    let mode = mode?;
    if mode == MODE_SHARED {
        return Some("Uses the team's logins".to_owned());
    }
    match (member_email, member_id) {
        (Some(email), _) if !email.is_empty() => Some(format!("Uses {email}'s logins")),
        (_, Some(id)) if !id.is_empty() => Some(format!("Uses {id}'s logins")),
        _ => Some("Uses no one's logins yet".to_owned()),
    }
}

/// The members a bot may be assigned to, as rows.
pub fn member_rows(members: &[(String, String)]) -> Vec<Value> {
    members
        .iter()
        .map(|(id, email)| {
            json!({
                "id": id,
                "email": email,
                "scope": member_scope(id),
                "label": if email.is_empty() { id.clone() } else { email.clone() },
            })
        })
        .collect()
}

/// A member's email by id, for the card.
pub fn email_of<'a>(members: &'a [(String, String)], id: &str) -> Option<&'a str> {
    members.iter().find(|(member, _)| member == id).map(|(_, email)| email.as_str())
}

/// Whether a bot runs in its owner's scope.
pub fn runs_in_own_scope(bot_member: Option<&str>, mode: Option<&str>) -> bool {
    mode == Some(MODE_OWN) && bot_member.is_some_and(|id| !id.is_empty())
}

/// A stable short label for a scope, for the card.
pub fn scope_label(scope: &str) -> String {
    if scope.is_empty() {
        "this computer".to_owned()
    } else if scope == UNASSIGNED {
        "unassigned".to_owned()
    } else {
        member_of(scope).unwrap_or(scope).to_owned()
    }
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(members: usize, mode: Option<&str>, scope: &str) -> Vec<(&'static str, String)> {
    vec![
        ("mode", mode.unwrap_or("personal").to_owned()),
        ("members", count_label(members)),
        ("scope", scope_label(scope)),
        ("own", if own(mode) { "yes" } else { "no" }.to_owned()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scopes() {
        assert_eq!(UNASSIGNED, "member:unassigned");
        assert_eq!(MEMBER_PREFIX, "member:");
        assert_eq!(MEMBERS_DIR, "members");
        assert_eq!(HOME_DIR, "home");
        assert_eq!(member_scope("m1"), "member:m1");
        assert!(is_member_scope("member:m1"));
        assert!(!is_member_scope(""));
        assert_eq!(member_of("member:m1"), Some("m1"));
        assert_eq!(member_of("x"), None);
        assert_eq!(scope_of_bot(Some("own"), Some("m1")), "member:m1");
        assert_eq!(scope_of_bot(Some("own"), None), UNASSIGNED);
        assert_eq!(scope_of_bot(Some("own"), Some("")), UNASSIGNED);
        assert_eq!(scope_of_bot(Some("shared"), Some("m1")), "");
        assert_eq!(scope_of_bot(None, Some("m1")), "");
        assert_eq!(scope_of_member(Some("own"), Some("m1")), "member:m1");
        assert_eq!(scope_of_member(Some("own"), None), "");
        assert_eq!(scope_of_member(Some("shared"), Some("m1")), "");
        assert!(own(Some("own")));
        assert!(!own(Some("shared")));
        assert!(!own(None));
    }

    #[test]
    fn folders() {
        assert_eq!(scope_dir_name(""), None);
        assert_eq!(scope_dir_name("member:m1").as_deref(), Some("m1"));
        assert_eq!(scope_dir_name("member:a/b").as_deref(), Some("a_b"));
        assert_eq!(scope_dir_name("plain").as_deref(), Some("plain"));
        assert_eq!(dir_of("/data", ""), "/data");
        assert_eq!(dir_of("/data", "member:m1"), "/data/members/m1");
        assert_eq!(home_of("/data", ""), None);
        assert_eq!(home_of("/data", "member:m1").as_deref(), Some("/data/members/m1/home"));
        assert_eq!(file_of("/data", "member:m1", "vault.json"), "/data/members/m1/vault.json");
        assert_eq!(file_of("/data", "", "apps.json"), "/data/apps.json");
        let env = login_env("member:m1", "/data");
        assert_eq!(env["loginHome"], "/data/members/m1/home");
        assert_eq!(env["loginScope"], "member:m1");
        let shared = login_env("", "/data");
        assert!(shared.get("loginHome").is_none());
        assert!(shared.get("loginScope").is_none());
    }

    #[test]
    fn lines_and_rows() {
        assert!(bot_logins_line(None, Some("a@b.c"), Some("m1")).is_none());
        assert_eq!(bot_logins_line(Some("shared"), None, None).as_deref(), Some("Uses the team's logins"));
        assert_eq!(bot_logins_line(Some("own"), Some("a@b.c"), Some("m1")).as_deref(), Some("Uses a@b.c's logins"));
        assert_eq!(bot_logins_line(Some("own"), None, Some("m1")).as_deref(), Some("Uses m1's logins"));
        assert_eq!(bot_logins_line(Some("own"), None, None).as_deref(), Some("Uses no one's logins yet"));
        let members = vec![("m1".to_owned(), "ada@acme.com".to_owned()), ("m2".to_owned(), String::new())];
        let rows = member_rows(&members);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0]["scope"], "member:m1");
        assert_eq!(rows[1]["label"], "m2");
        assert_eq!(email_of(&members, "m1"), Some("ada@acme.com"));
        assert_eq!(email_of(&members, "m9"), None);
        assert!(runs_in_own_scope(Some("m1"), Some("own")));
        assert!(!runs_in_own_scope(None, Some("own")));
        assert!(!runs_in_own_scope(Some("m1"), Some("shared")));
        assert_eq!(scope_label(""), "this computer");
        assert_eq!(scope_label(UNASSIGNED), "unassigned");
        assert_eq!(scope_label("member:m1"), "m1");
        assert_eq!(count_label(1_500), "1.5K");
        assert_eq!(summary(2, Some("own"), "member:m1").len(), 4);
    }
}
