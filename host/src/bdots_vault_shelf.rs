#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `apps/mobile/src/features/vault/logic.ts` (Apache 2.0): the Vault on the
//! phone — its tabs and rows, who may use an item, the key name a person types as a variable, a site's https origin,
//! and what keeps a new or edited item from saving.
//!
//! A login's row is its site and username; a key's and a contact's is their description. Search finds an item by every
//! word it carries, never by a value (the app has none). A personal item has no audience: only its owner sees it. A
//! key's name is a variable (`STRIPE_KEY`), and the names that decide where a tool signs in are refused. Only
//! `botInsights` uses this.
//!
//! `bdots_vault` owns one-time codes, cards and login fields; `bdots_entity_resolve` folds accents.

use std::collections::BTreeMap;

use serde_json::{Value, json};

/// The kinds a Vault item has.
pub const VAULT_KINDS: &[&str] = &["login", "key", "contact"];

/// Each kind's icon: a globe for a login, a key, a person for contact details.
pub const KIND_ICONS: &[(&str, &str)] = &[("login", "globe"), ("key", "key"), ("contact", "person")];

/// Who may use what, as the server caps it: roles, people and agents.
pub const ACCESS_CAPS: (usize, usize, usize) = (100, 500, 200);

/// The server's limits, as the fields' maximum lengths.
pub const LIMITS: (usize, usize, usize, usize, usize, usize) = (120, 300, 2048, 200, 300, 64);

/// A Vault item, as the list and the form read it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct VaultItem {
    /// `login`, `key` or `contact`.
    pub kind: String,
    /// `team` or `personal`.
    pub scope: String,
    pub title: String,
    pub website: Option<String>,
    pub username: Option<String>,
    pub key_name: Option<String>,
    pub description: String,
    /// An item kept by a password manager: it changes only its description and a key's name here.
    pub connection_id: Option<String>,
    pub contact: BTreeMap<String, String>,
    pub source_name: Option<String>,
}

/// Who may use an item.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct VaultAccess {
    pub everyone: bool,
    pub role_ids: Vec<String>,
    pub user_ids: Vec<String>,
    pub all_agents: bool,
    pub agent_ids: Vec<String>,
}

/// An item's form, as the screen edits it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct VaultForm {
    pub kind: String,
    pub title: String,
    pub website: String,
    pub username: String,
    /// A new password or key value; empty keeps the saved one.
    pub secret: String,
    pub key_name: String,
    pub description: String,
    pub contact: BTreeMap<String, String>,
}

/// The fields a contact's form shows, in order.
const CONTACT_FIELDS: &[&str] = &[
    "fullName",
    "company",
    "document",
    "email",
    "phone",
    "address",
    "address2",
    "city",
    "region",
    "postalCode",
    "country",
];

/// How many items each tab lists, and the connections the viewer sees.
pub fn vault_counts(items: &[VaultItem], connections: usize) -> (usize, usize, usize) {
    let team = items.iter().filter(|item| item.scope == "team").count();
    let personal = items.iter().filter(|item| item.scope == "personal").count();
    (team, personal, connections)
}

/// The tab a person starts on: the team's when it has items (or they may add one there), else their own.
pub fn first_tab(items: &[VaultItem], connections: usize, can_manage_team: bool) -> &'static str {
    let (team, personal, _) = vault_counts(items, connections);
    if team > 0 || (personal == 0 && can_manage_team) { "team" } else { "personal" }
}

/// `https://github.com` → `github.com` (anything else as it is).
pub fn host_of(website: Option<&str>) -> String {
    crate::bdots_server_places::server_host(website.unwrap_or(""))
}

/// The line under an item's name.
pub fn item_line(item: &VaultItem) -> String {
    if item.kind == "login" {
        let site = host_of(item.website.as_deref());
        return [site, item.username.clone().unwrap_or_default()]
            .into_iter()
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join(" · ");
    }
    item.description.clone()
}

/// Everything a search may find an item by (never a value).
pub fn item_search_text(item: &VaultItem) -> String {
    let parts = [
        item.title.clone(),
        host_of(item.website.as_deref()),
        item.username.clone().unwrap_or_default(),
        item.key_name.clone().unwrap_or_default(),
        item.description.clone(),
        item.source_name.clone().unwrap_or_default(),
    ];
    crate::bdots_entity_resolve::normalise(&parts.join(" "))
}

/// One tab's items of a kind, whose words have the query, by name.
pub fn vault_list(items: &[VaultItem], tab: &str, kind: &str, query: &str) -> Vec<VaultItem> {
    let query = crate::bdots_entity_resolve::normalise(query.trim());
    let mut found: Vec<VaultItem> = items
        .iter()
        .filter(|item| {
            item.scope == tab
                && (kind == "all" || item.kind == kind)
                && (query.is_empty() || item_search_text(item).contains(&query))
        })
        .cloned()
        .collect();
    found.sort_by(|left, right| left.title.to_lowercase().cmp(&right.title.to_lowercase()));
    found
}

/// The kinds a tab holds, in the app's order.
pub fn kinds_in(items: &[VaultItem], tab: &str) -> Vec<&'static str> {
    VAULT_KINDS
        .iter()
        .filter(|kind| items.iter().any(|item| item.scope == tab && item.kind == **kind))
        .copied()
        .collect()
}

/// A new item's access: personal items any of the owner's agents (when asked), team items everyone.
pub fn default_access(scope: &str, asking_agent_id: Option<&str>) -> VaultAccess {
    if let Some(agent) = asking_agent_id {
        return VaultAccess {
            everyone: scope == "team",
            all_agents: false,
            agent_ids: vec![agent.to_owned()],
            ..VaultAccess::default()
        };
    }
    if scope == "personal" {
        VaultAccess { everyone: false, all_agents: true, ..VaultAccess::default() }
    } else {
        VaultAccess { everyone: true, all_agents: false, ..VaultAccess::default() }
    }
}

/// A personal item has no audience: only its owner sees it.
pub fn for_scope(access: &VaultAccess, scope: &str) -> VaultAccess {
    if scope == "personal" {
        VaultAccess { everyone: false, role_ids: Vec::new(), user_ids: Vec::new(), ..access.clone() }
    } else {
        access.clone()
    }
}

/// Turns one agent on or off.
pub fn toggle_agent(access: &VaultAccess, agent_id: &str) -> VaultAccess {
    let mut next = access.clone();
    if let Some(at) = next.agent_ids.iter().position(|id| id == agent_id) {
        next.agent_ids.remove(at);
    } else {
        next.agent_ids.push(agent_id.to_owned());
    }
    next
}

/// Whether an agent may use it, as the switches show.
pub fn agent_on(access: &VaultAccess, agent_id: &str) -> bool {
    access.all_agents || access.agent_ids.iter().any(|id| id == agent_id)
}

/// Whether two accesses say the same.
pub fn same_access(a: &VaultAccess, b: &VaultAccess) -> bool {
    let set = |list: &[String]| {
        let mut list = list.to_vec();
        list.sort();
        list.join(",")
    };
    a.everyone == b.everyone
        && a.all_agents == b.all_agents
        && set(&a.role_ids) == set(&b.role_ids)
        && set(&a.user_ids) == set(&b.user_ids)
        && set(&a.agent_ids) == set(&b.agent_ids)
}

/// What is over the server's caps, as the key that says it, or none.
pub fn access_problem(access: &VaultAccess) -> Option<&'static str> {
    if access.role_ids.len() > ACCESS_CAPS.0 {
        Some("mobile.vault.access.tooManyRoles")
    } else if access.user_ids.len() > ACCESS_CAPS.1 {
        Some("mobile.vault.access.tooManyPeople")
    } else if access.agent_ids.len() > ACCESS_CAPS.2 {
        Some("mobile.vault.access.tooManyAgents")
    } else {
        None
    }
}

/// What a person types as a key's name, as a variable: "stripe key" → `STRIPE_KEY`.
pub fn key_name_from(text: &str) -> String {
    let mut out = String::new();
    let mut last_underscore = false;
    let mut started = false;
    for ch in crate::bdots_entity_resolve::normalise(text).to_uppercase().chars() {
        if !started {
            // A name starts at its first letter (digits before it are dropped).
            if ch.is_ascii_uppercase() {
                started = true;
                out.push(ch);
            }
        } else if ch.is_ascii_uppercase() || ch.is_ascii_digit() {
            out.push(ch);
            last_underscore = false;
        } else if !last_underscore {
            out.push('_');
            last_underscore = true;
        }
    }
    out.chars().take(LIMITS.5).collect()
}

/// Names a key can't have: they decide where an AI tool's sign-in or requests go.
fn reserved_key(name: &str) -> bool {
    const PREFIXES: &[&str] = &[
        "ANTHROPIC_",
        "CLAUDE_",
        "OPENAI_",
        "CODEX_",
        "OPENCODE_",
        "XAI_",
        "GROK_",
        "GEMINI_",
        "AGY_",
        "NODE_",
        "SSL_CERT_",
        "LD_",
        "DYLD_",
    ];
    let upper = name.to_uppercase();
    PREFIXES.iter().any(|prefix| upper.starts_with(prefix))
        || upper.starts_with("GOOGLE_API_KEY")
        || upper.starts_with("GOOGLE_GEMINI_")
        || upper.starts_with("GOOGLE_GENAI_")
        || upper.ends_with("_PROXY")
}

/// A variable name a key may have.
fn valid_key_name(name: &str) -> bool {
    let bytes = name.as_bytes();
    !bytes.is_empty()
        && bytes.len() <= LIMITS.5
        && bytes[0].is_ascii_uppercase()
        && bytes.iter().all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit() || *byte == b'_')
}

/// A website as the Vault keeps it, `https://host[:port]`; none for plain http or anything else.
pub fn website_origin(raw: &str) -> Option<String> {
    let text = raw.trim();
    if text.is_empty() || text.len() > LIMITS.2 {
        return None;
    }
    let candidate = if text.contains("://") { text.to_owned() } else { format!("https://{text}") };
    let origin = crate::bdots_human_check::origin_of(&candidate)?;
    let rest = origin.strip_prefix("https://")?;
    if rest.is_empty() || rest.contains('@') {
        return None;
    }
    Some(origin)
}

/// A new form of a kind.
pub fn empty_form(kind: &str) -> VaultForm {
    VaultForm { kind: kind.to_owned(), ..VaultForm::default() }
}

/// An item's form as it is saved (the value never comes back: blank keeps it).
pub fn form_of(item: &VaultItem) -> VaultForm {
    VaultForm {
        kind: item.kind.clone(),
        title: item.title.clone(),
        website: item.website.clone().unwrap_or_default(),
        username: item.username.clone().unwrap_or_default(),
        secret: String::new(),
        key_name: item.key_name.clone().unwrap_or_default(),
        description: item.description.clone(),
        contact: item.contact.clone(),
    }
}

/// A contact's fields with their words, empty ones left out.
fn trimmed_contact(contact: &BTreeMap<String, String>) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for field in CONTACT_FIELDS {
        if let Some(value) = contact.get(*field) {
            let value = value.trim();
            if !value.is_empty() {
                out.insert((*field).to_owned(), value.to_owned());
            }
        }
    }
    out
}

/// The name it gets when the person leaves it blank: the site, the variable or the contact's name.
pub fn title_of(form: &VaultForm) -> String {
    let typed = form.title.trim();
    if !typed.is_empty() {
        return typed.to_owned();
    }
    match form.kind.as_str() {
        "login" => host_of(website_origin(&form.website).as_deref()),
        "key" => form.key_name.trim().to_owned(),
        _ => form
            .contact
            .get("fullName")
            .map(|name| name.trim().to_owned())
            .filter(|name| !name.is_empty())
            .or_else(|| form.contact.get("company").map(|name| name.trim().to_owned()).filter(|name| !name.is_empty()))
            .unwrap_or_default(),
    }
}

/// What keeps a form from saving, or none.
pub fn form_problem(form: &VaultForm, is_new: bool) -> Option<&'static str> {
    if form.kind == "login" {
        if website_origin(&form.website).is_none() {
            return Some("errors.vault.notHttps");
        }
        if is_new && form.secret.is_empty() {
            return Some("mobile.vault.problem.secret");
        }
    }
    if form.kind == "key" {
        let name = form.key_name.trim();
        if !valid_key_name(name) {
            return Some("errors.vault.keyNameInvalid");
        }
        if reserved_key(name) {
            return Some("errors.vault.keyNameReserved");
        }
        if is_new && form.secret.is_empty() {
            return Some("mobile.vault.problem.secret");
        }
    }
    if form.kind == "contact" && trimmed_contact(&form.contact).is_empty() {
        return Some("errors.vault.contactEmpty");
    }
    if title_of(form).is_empty() {
        return Some("errors.vault.titleRequired");
    }
    None
}

/// What keeps an edit from saving: an item from a password manager changes only a key's name here.
pub fn edit_problem(item: &VaultItem, form: &VaultForm) -> Option<&'static str> {
    if item.connection_id.is_none() {
        return form_problem(form, false);
    }
    let name = form.key_name.trim();
    if item.kind != "key" || name == item.key_name.as_deref().unwrap_or("") {
        return None;
    }
    if !valid_key_name(name) {
        return Some("errors.vault.keyNameInvalid");
    }
    if reserved_key(name) { Some("errors.vault.keyNameReserved") } else { None }
}

/// A code request's boxes: 4 to 12 digits, or none when the request isn't one.
pub fn code_length(code_digits: Option<u64>) -> Option<usize> {
    code_digits.filter(|digits| (4..=12).contains(digits)).map(|digits| digits as usize)
}

/// Whether every box of a code is filled with a digit.
pub fn code_complete(value: &str, length: usize) -> bool {
    value.chars().count() == length && value.chars().all(|ch| ch.is_ascii_digit())
}

/// The state the card reads.
pub fn view() -> Value {
    let items = vec![
        VaultItem {
            kind: "login".to_owned(),
            scope: "team".to_owned(),
            title: "GitHub".to_owned(),
            website: Some("https://github.com/login".to_owned()),
            username: Some("ada".to_owned()),
            description: String::new(),
            ..VaultItem::default()
        },
        VaultItem {
            kind: "key".to_owned(),
            scope: "personal".to_owned(),
            title: "Stripe key".to_owned(),
            key_name: Some("STRIPE_KEY".to_owned()),
            description: "Charges".to_owned(),
            ..VaultItem::default()
        },
    ];
    let counts = vault_counts(&items, 1);
    let listed = vault_list(&items, "team", "all", "git");
    let access = default_access("team", Some("atlas"));
    let personal = for_scope(&access, "personal");
    let toggled = toggle_agent(&access, "bea");
    let mut form = empty_form("key");
    form.key_name = key_name_from("stripe key");
    form.secret = "sk_live".to_owned();
    let mut contact = empty_form("contact");
    contact.contact.insert("fullName".to_owned(), "Ada Lovelace".to_owned());
    let legacy = VaultItem {
        kind: "key".to_owned(),
        connection_id: Some("c1".to_owned()),
        key_name: Some("OLD_KEY".to_owned()),
        ..VaultItem::default()
    };
    let mut edit = form_of(&legacy);
    edit.key_name = "NEW_KEY".to_owned();
    let reserved = {
        let mut reserved_form = empty_form("key");
        reserved_form.key_name = "OPENAI_API_KEY".to_owned();
        reserved_form.secret = "x".to_owned();
        form_problem(&reserved_form, true)
    };
    json!({
        "headline": format!("{} team · {} personal", counts.0, counts.1),
        "tone": if counts.0 > 0 { "accent" } else { "secondary" },
        "icon": "lock",
        "counts": { "team": counts.0, "personal": counts.1, "connections": counts.2 },
        "tab": first_tab(&items, 1, true),
        "line": item_line(&items[0]),
        "search": item_search_text(&items[1]),
        "listed": listed.len(),
        "kinds": kinds_in(&items, "team"),
        "icons": KIND_ICONS.iter().map(|(kind, icon)| json!({ "kind": kind, "icon": icon })).collect::<Vec<_>>(),
        "access": { "everyone": access.everyone, "agents": access.agent_ids, "personalEveryone": personal.everyone },
        "toggled": toggled.agent_ids,
        "on": agent_on(&toggled, "bea"),
        "same": same_access(&access, &for_scope(&access, "team")),
        "problem": access_problem(&VaultAccess { user_ids: vec!["u".to_owned(); ACCESS_CAPS.1 + 1], ..VaultAccess::default() }),
        "keyName": form.key_name,
        "reserved": reserved,
        "title": title_of(&form),
        "website": website_origin("github.com/login"),
        "insecure": website_origin("http://github.com"),
        "contactTitle": title_of(&contact),
        "formProblem": form_problem(&form, true),
        "editProblem": edit_problem(&legacy, &edit),
        "code": { "length": code_length(Some(6)), "complete": code_complete("123456", 6), "short": code_complete("12345", 6) },
        "caps": { "roles": ACCESS_CAPS.0, "people": ACCESS_CAPS.1, "agents": ACCESS_CAPS.2 },
        "limits": { "title": LIMITS.0, "keyName": LIMITS.5 },
        "lineKey": format!("{} · {}", counts.0, counts.1),
        "summary": [
            { "key": "team", "value": counts.0.to_string() },
            { "key": "personal", "value": counts.1.to_string() },
            { "key": "listed", "value": listed.len().to_string() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn login(title: &str, website: &str, username: &str) -> VaultItem {
        VaultItem {
            kind: "login".to_owned(),
            scope: "team".to_owned(),
            title: title.to_owned(),
            website: Some(website.to_owned()),
            username: Some(username.to_owned()),
            ..VaultItem::default()
        }
    }

    #[test]
    fn constants() {
        assert_eq!(VAULT_KINDS, ["login", "key", "contact"]);
        assert_eq!(KIND_ICONS[0], ("login", "globe"));
        assert_eq!(ACCESS_CAPS, (100, 500, 200));
        assert_eq!(LIMITS.5, 64);
    }

    #[test]
    fn the_tabs_and_their_counts() {
        let items = vec![
            login("GitHub", "https://github.com", "ada"),
            VaultItem {
                kind: "key".to_owned(),
                scope: "personal".to_owned(),
                title: "Key".to_owned(),
                ..VaultItem::default()
            },
        ];
        assert_eq!(vault_counts(&items, 3), (1, 1, 3));
        // the team's when it has items
        assert_eq!(first_tab(&items, 0, false), "team");
        // nobody in the team's: the owner's, unless they may add one
        let personal = vec![VaultItem { scope: "personal".to_owned(), ..VaultItem::default() }];
        assert_eq!(first_tab(&personal, 0, false), "personal");
        assert_eq!(first_tab(&personal, 0, true), "personal");
        let empty: Vec<VaultItem> = Vec::new();
        assert_eq!(first_tab(&empty, 0, true), "team");
        assert_eq!(first_tab(&empty, 0, false), "personal");
    }

    #[test]
    fn a_rows_line() {
        let item = login("GitHub", "https://github.com/login", "ada");
        assert_eq!(host_of(item.website.as_deref()), "github.com");
        assert_eq!(item_line(&item), "github.com · ada");
        // no username: the site alone
        let item = login("GitHub", "https://github.com", "");
        assert_eq!(item_line(&item), "github.com");
        // a key and a contact show their description
        let key = VaultItem { kind: "key".to_owned(), description: "Charges".to_owned(), ..VaultItem::default() };
        assert_eq!(item_line(&key), "Charges");
        // anything that isn't an address stays as it is
        assert_eq!(host_of(Some("github.com")), "github.com");
        assert_eq!(host_of(None), "");
    }

    #[test]
    fn the_list_and_its_kinds() {
        let items = vec![
            login("GitHub", "https://github.com", "ada"),
            login("Linear", "https://linear.app", "ada"),
            VaultItem {
                kind: "key".to_owned(),
                scope: "personal".to_owned(),
                title: "Stripe key".to_owned(),
                description: "Charges".to_owned(),
                ..VaultItem::default()
            },
        ];
        // one tab, by name
        let listed = vault_list(&items, "team", "all", "");
        assert_eq!(listed.len(), 2);
        assert_eq!(listed[0].title, "GitHub");
        // a query finds by host, and accents aside
        assert_eq!(vault_list(&items, "team", "all", "linear").len(), 1);
        assert_eq!(vault_list(&items, "team", "all", "nope").len(), 0);
        // by kind
        assert_eq!(vault_list(&items, "personal", "key", "").len(), 1);
        assert_eq!(vault_list(&items, "personal", "login", "").len(), 0);
        assert_eq!(kinds_in(&items, "team"), ["login"]);
        assert_eq!(kinds_in(&items, "personal"), ["key"]);
        // the search text is folded
        assert!(item_search_text(&items[0]).contains("github"));
        assert!(item_search_text(&items[0]).contains("ada"));
    }

    #[test]
    fn the_access() {
        // a new team item: everyone, no agent yet
        let team = default_access("team", None);
        assert!(team.everyone && !team.all_agents && team.agent_ids.is_empty());
        // a personal one: any of the owner's agents
        let personal = default_access("personal", None);
        assert!(!personal.everyone && personal.all_agents);
        // saved from a request: that agent, either way
        let asked = default_access("team", Some("atlas"));
        assert_eq!((asked.everyone, asked.all_agents, asked.agent_ids.as_slice()), (true, false, ["atlas"].as_slice()));
        // personal items have no audience
        let scoped = for_scope(
            &VaultAccess { everyone: true, role_ids: vec!["r".to_owned()], ..VaultAccess::default() },
            "personal",
        );
        assert!(!scoped.everyone && scoped.role_ids.is_empty());
        // a toggle
        let toggled = toggle_agent(&team, "atlas");
        assert_eq!(toggled.agent_ids, ["atlas"]);
        assert!(agent_on(&toggled, "atlas"));
        assert!(agent_on(&VaultAccess { all_agents: true, ..VaultAccess::default() }, "any"));
        assert!(!agent_on(&toggled, "bea"));
        assert!(toggle_agent(&toggled, "atlas").agent_ids.is_empty());
        // the same, in any order
        let a = VaultAccess { role_ids: vec!["r1".to_owned(), "r2".to_owned()], ..VaultAccess::default() };
        let b = VaultAccess { role_ids: vec!["r2".to_owned(), "r1".to_owned()], ..VaultAccess::default() };
        assert!(same_access(&a, &b));
        assert!(!same_access(&a, &VaultAccess::default()));
        // over the caps
        assert_eq!(
            access_problem(&VaultAccess {
                user_ids: vec!["u".to_owned(); ACCESS_CAPS.1 + 1],
                ..VaultAccess::default()
            }),
            Some("mobile.vault.access.tooManyPeople")
        );
        assert_eq!(access_problem(&a), None);
    }

    #[test]
    fn a_keys_name() {
        assert_eq!(key_name_from("stripe key"), "STRIPE_KEY");
        assert_eq!(key_name_from("  stripe   key  "), "STRIPE_KEY");
        assert_eq!(key_name_from("1password key"), "PASSWORD_KEY");
        assert_eq!(key_name_from(""), "");
        // too long: 64 letters at most
        assert_eq!(key_name_from(&"a".repeat(100)).len(), 64);
        // reserved names
        let mut form = empty_form("key");
        form.key_name = "OPENAI_API_KEY".to_owned();
        form.secret = "x".to_owned();
        assert_eq!(form_problem(&form, true), Some("errors.vault.keyNameReserved"));
        form.key_name = "GITHUB_PROXY".to_owned();
        assert_eq!(form_problem(&form, true), Some("errors.vault.keyNameReserved"));
        form.key_name = "MY_KEY".to_owned();
        assert_eq!(form_problem(&form, true), None);
    }

    #[test]
    fn a_sites_origin() {
        assert_eq!(website_origin("github.com/login").as_deref(), Some("https://github.com"));
        assert_eq!(website_origin("https://github.com").as_deref(), Some("https://github.com"));
        assert_eq!(website_origin("HTTPS://GitHub.com/x").as_deref(), Some("https://github.com"));
        // plain http and anything else is refused
        assert_eq!(website_origin("http://github.com"), None);
        assert_eq!(website_origin("ftp://github.com"), None);
        assert_eq!(website_origin(""), None);
        assert_eq!(website_origin("https://user:pass@github.com"), None);
    }

    #[test]
    fn the_form_and_its_problems() {
        let mut form = empty_form("login");
        // a new login needs a site and a value
        assert_eq!(form_problem(&form, true), Some("errors.vault.notHttps"));
        form.website = "github.com".to_owned();
        assert_eq!(form_problem(&form, true), Some("mobile.vault.problem.secret"));
        form.secret = "hunter2".to_owned();
        assert_eq!(form_problem(&form, true), None);
        // an edit keeps the saved value
        assert_eq!(form_problem(&form, false), None);
        // its name comes from the site
        assert_eq!(title_of(&form), "github.com");
        form.title = "Work".to_owned();
        assert_eq!(title_of(&form), "Work");
        // a key's name, then its title
        let mut key = empty_form("key");
        assert_eq!(form_problem(&key, true), Some("errors.vault.keyNameInvalid"));
        key.key_name = "STRIPE_KEY".to_owned();
        key.secret = "sk".to_owned();
        assert_eq!(title_of(&key), "STRIPE_KEY");
        // a contact needs a field, and its name is its own
        let mut contact = empty_form("contact");
        assert_eq!(form_problem(&contact, true), Some("errors.vault.contactEmpty"));
        contact.contact.insert("fullName".to_owned(), " Ada ".to_owned());
        assert_eq!(form_problem(&contact, true), None);
        assert_eq!(title_of(&contact), "Ada");
        contact.contact.clear();
        contact.contact.insert("company".to_owned(), "Analytical".to_owned());
        assert_eq!(title_of(&contact), "Analytical");
        // an item from a password manager: only a key's name changes here
        let item = VaultItem {
            kind: "key".to_owned(),
            connection_id: Some("c1".to_owned()),
            key_name: Some("OLD".to_owned()),
            ..VaultItem::default()
        };
        let mut edit = form_of(&item);
        assert_eq!(edit_problem(&item, &edit), None);
        edit.key_name = "NEW_KEY".to_owned();
        assert_eq!(edit_problem(&item, &edit), None);
        edit.key_name = "OPENAI_KEY".to_owned();
        assert_eq!(edit_problem(&item, &edit), Some("errors.vault.keyNameReserved"));
        edit.key_name = "bad".to_owned();
        assert_eq!(edit_problem(&item, &edit), Some("errors.vault.keyNameInvalid"));
    }

    #[test]
    fn a_code() {
        assert_eq!(code_length(Some(6)), Some(6));
        assert_eq!(code_length(Some(4)), Some(4));
        assert_eq!(code_length(Some(3)), None);
        assert_eq!(code_length(Some(13)), None);
        assert_eq!(code_length(None), None);
        assert!(code_complete("123456", 6));
        assert!(!code_complete("12345", 6));
        assert!(!code_complete("12345a", 6));
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["counts"]["team"], 1);
        assert_eq!(state["counts"]["personal"], 1);
        assert_eq!(state["tab"], "team");
        assert_eq!(state["line"], "github.com · ada");
        assert_eq!(state["listed"], 1);
        assert_eq!(state["keyName"], "STRIPE_KEY");
        assert_eq!(state["reserved"], "errors.vault.keyNameReserved");
        assert_eq!(state["title"], "STRIPE_KEY");
        assert_eq!(state["website"], "https://github.com");
        assert_eq!(state["insecure"], Value::Null);
        assert_eq!(state["contactTitle"], "Ada Lovelace");
        assert_eq!(state["formProblem"], Value::Null);
        assert_eq!(state["editProblem"], Value::Null);
        assert_eq!(state["code"]["length"], 6);
        assert_eq!(state["code"]["complete"], true);
        assert_eq!(state["summary"][0]["key"], "team");
    }
}
