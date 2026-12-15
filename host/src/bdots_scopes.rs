#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `lib/scopes.ts` (Apache 2.0): an agent's permissions in two layers (ADR 0016),
//! built-in scopes plus the scopes of each connector the workspace connected.
//!
//! A grant's key (its connection and its scope); an id as its i18n key is written (everything but letters and digits is an
//! underscore); the keys of a scope's words, a built-in tool's and a connector's name and description; a connector's brand,
//! without what a variant is; a scope as a row (its grant, its words and whether it is sensitive); the groups the screens
//! show (built-in first, then one per active connection, then the custom MCP servers an admin reviewed); a custom server's
//! two scopes, its note; and a profile's summary: what is granted per group, and which granted scopes ask for approval.
//!
//! Only `botInsights` uses this.

use serde_json::{Value, json};

/// The built-in group's id.
pub const BUILTIN_ID: &str = "builtin";

/// The two access kinds a custom MCP server has.
pub const CUSTOM_ACCESS: [&str; 2] = ["read", "write"];

/// Who a grant names: a connection, and a scope in it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Grant {
    /// None: a built-in scope.
    pub connection_id: Option<String>,
    pub scope: String,
}

/// A scope as the server's catalog lists it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ScopeInfo {
    pub id: String,
    pub label: String,
    pub description: String,
    /// Asking for it asks the person for approval.
    pub sensitive: bool,
}

/// A scope as a screen shows it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ScopeRow {
    pub key: String,
    pub grant: Grant,
    pub label_key: String,
    pub description_key: String,
    /// The server's words, for a scope the app doesn't translate.
    pub label: String,
    pub description: String,
    pub sensitive: bool,
}

/// One group of the scope screens.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ScopeGroup {
    pub id: String,
    pub name: String,
    pub note: String,
    pub scopes: Vec<ScopeRow>,
}

/// A connector the catalog knows, with its scopes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Connector {
    pub id: String,
    pub label: String,
    pub scopes: Vec<ScopeInfo>,
}

/// A connection to a connector.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Connection {
    pub id: String,
    pub connector: String,
    pub account_label: Option<String>,
    pub label: String,
    pub revoked: bool,
}

/// A custom MCP server: nothing is exposed until an admin reviews its tools.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CustomServer {
    pub id: String,
    pub label: String,
    pub reviewed: bool,
    pub via_composio: bool,
    pub account_label: Option<String>,
    pub server_url: String,
}

/// One group of a profile's summary.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SummaryRow {
    pub id: String,
    pub name: String,
    /// What is granted, in lower case words; "none" when nothing is.
    pub granted: String,
    /// The granted scopes that ask for approval.
    pub gated: Vec<String>,
}

/// A profile's summary.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Summary {
    pub rows: Vec<SummaryRow>,
    pub total: i64,
    pub granted: i64,
    pub connectors: i64,
}

/// A grant's key: its connection and its scope.
pub fn grant_key(grant: &Grant) -> String {
    format!("{}|{}", grant.connection_id.clone().unwrap_or_default(), grant.scope)
}

/// An id as its i18n key is written: everything but letters and digits is an underscore.
pub fn safe_id(id: &str) -> String {
    id.chars().map(|ch| if ch.is_ascii_alphanumeric() { ch } else { '_' }).collect()
}

/// The key of a scope's words.
pub fn scope_text_key(id: &str, part: &str) -> String {
    format!("scopes.{}.{part}", safe_id(id))
}

/// The key of a built-in tool's words.
pub fn builtin_tool_key(name: &str, part: &str) -> String {
    format!("builtinTools.{}.{part}", safe_id(name))
}

/// The key of a connector's name.
pub fn connector_name_key(id: &str) -> String {
    format!("connectors.names.{}", safe_id(id))
}

/// The key of a connector's description.
pub fn connector_description_key(id: &str) -> String {
    format!("connectors.descriptions.{}", safe_id(id))
}

/// A connector's brand, without what a variant is: "Supabase (read-only)" becomes "Supabase".
pub fn connector_brand(label: &str) -> String {
    let trimmed = label.trim();
    if !trimmed.ends_with(')') {
        return trimmed.to_owned();
    }
    let Some(open) = trimmed.rfind('(') else { return trimmed.to_owned() };
    trimmed.get(..open).unwrap_or(trimmed).trim_end().to_owned()
}

/// A scope as a row: its grant, its words and whether it is sensitive.
pub fn scope_row(connection_id: Option<&str>, scope: &ScopeInfo) -> ScopeRow {
    let grant = Grant { connection_id: connection_id.map(str::to_owned), scope: scope.id.clone() };
    ScopeRow {
        key: grant_key(&grant),
        grant,
        label_key: scope_text_key(&scope.id, "label"),
        description_key: scope_text_key(&scope.id, "description"),
        label: scope.label.clone(),
        description: scope.description.clone(),
        sensitive: scope.sensitive,
    }
}

/// The connector a catalog knows by id.
pub fn connector_of<'a>(connectors: &'a [Connector], id: &str) -> Option<&'a Connector> {
    connectors.iter().find(|connector| connector.id == id)
}

/// A custom MCP server's note: its account, or its address.
pub fn custom_note(server: &CustomServer) -> String {
    if server.via_composio { server.account_label.clone().unwrap_or_default() } else { server.server_url.clone() }
}

/// A custom MCP server's two scopes: its read tools, and its write tools.
pub fn custom_scopes(connection_id: &str) -> Vec<ScopeRow> {
    CUSTOM_ACCESS
        .iter()
        .map(|access| {
            let grant = Grant {
                connection_id: Some(connection_id.to_owned()),
                scope: format!("custom:{connection_id}:{access}"),
            };
            ScopeRow {
                key: grant_key(&grant),
                grant,
                label_key: scope_text_key(&format!("custom_{access}"), "label"),
                description_key: scope_text_key(&format!("custom_{access}"), "description"),
                label: if *access == "read" { "Read tools".to_owned() } else { "Write tools".to_owned() },
                description: if *access == "read" {
                    "Look up data with the tools classified as read.".to_owned()
                } else {
                    "Use the write tools. Those marked sensitive always ask for approval.".to_owned()
                },
                sensitive: *access == "write",
            }
        })
        .collect()
}

/// The groups the screens show: built-in first, then one per active connection, then the custom servers an admin reviewed.
pub fn scope_rows(
    builtin_scopes: &[ScopeInfo],
    connectors: &[Connector],
    connections: &[Connection],
    builtin_name: &str,
    builtin_note: &str,
    custom: &[CustomServer],
) -> Vec<ScopeGroup> {
    let mut groups = vec![ScopeGroup {
        id: BUILTIN_ID.to_owned(),
        name: builtin_name.to_owned(),
        note: builtin_note.to_owned(),
        scopes: builtin_scopes.iter().map(|scope| scope_row(None, scope)).collect(),
    }];
    for connection in connections.iter().filter(|connection| !connection.revoked) {
        let Some(connector) = connector_of(connectors, &connection.connector) else { continue };
        groups.push(ScopeGroup {
            id: connection.id.clone(),
            name: connector.label.clone(),
            note: connection.account_label.clone().unwrap_or_else(|| connection.label.clone()),
            scopes: connector.scopes.iter().map(|scope| scope_row(Some(&connection.id), scope)).collect(),
        });
    }
    for server in custom.iter().filter(|server| server.reviewed) {
        groups.push(ScopeGroup {
            id: server.id.clone(),
            name: server.label.clone(),
            note: custom_note(server),
            scopes: custom_scopes(&server.id),
        });
    }
    groups
}

/// The keys of the grants, each once.
pub fn granted_keys(grants: &[Grant]) -> Vec<String> {
    let mut keys: Vec<String> = Vec::new();
    for grant in grants {
        let key = grant_key(grant);
        if !keys.contains(&key) {
            keys.push(key);
        }
    }
    keys
}

/// How many of a group's scopes are granted.
pub fn group_granted(group: &ScopeGroup, grants: &[String]) -> i64 {
    group.scopes.iter().filter(|scope| grants.contains(&scope.key)).count() as i64
}

/// The granted scopes of a group that ask for no approval, in lower case words.
pub fn plain_labels(group: &ScopeGroup, grants: &[String]) -> Vec<String> {
    group
        .scopes
        .iter()
        .filter(|scope| !scope.sensitive && grants.contains(&scope.key))
        .map(|scope| scope.label.to_lowercase())
        .collect()
}

/// The granted scopes of a group that ask for approval, in lower case words.
pub fn gated_labels(group: &ScopeGroup, grants: &[String]) -> Vec<String> {
    group
        .scopes
        .iter()
        .filter(|scope| scope.sensitive && grants.contains(&scope.key))
        .map(|scope| scope.label.to_lowercase())
        .collect()
}

/// How many scopes the groups hold.
pub fn total_scopes(groups: &[ScopeGroup]) -> i64 {
    groups.iter().map(|group| group.scopes.len() as i64).sum()
}

/// A profile's summary: what is granted per group, and which granted scopes ask for approval.
pub fn scope_summary(groups: &[ScopeGroup], grants: &[Grant], none: &str) -> Summary {
    let keys = granted_keys(grants);
    let rows: Vec<SummaryRow> = groups
        .iter()
        .map(|group| {
            let plain = plain_labels(group, &keys);
            SummaryRow {
                id: group.id.clone(),
                name: group.name.clone(),
                granted: if plain.is_empty() { none.to_owned() } else { plain.join(", ") },
                gated: gated_labels(group, &keys),
            }
        })
        .collect();
    Summary {
        rows,
        total: total_scopes(groups),
        granted: groups.iter().map(|group| group_granted(group, &keys)).sum(),
        connectors: groups.len().saturating_sub(1) as i64,
    }
}

/// The state the card reads.
pub fn view() -> Value {
    let builtin = vec![
        ScopeInfo {
            id: "data.read".to_owned(),
            label: "Read data".to_owned(),
            description: "See it".to_owned(),
            sensitive: false,
        },
        ScopeInfo {
            id: "data.delete".to_owned(),
            label: "Delete data".to_owned(),
            description: "Erase it".to_owned(),
            sensitive: true,
        },
    ];
    let connectors = vec![Connector {
        id: "github".to_owned(),
        label: "GitHub (read-only)".to_owned(),
        scopes: vec![
            ScopeInfo {
                id: "pr.list".to_owned(),
                label: "Pull requests".to_owned(),
                description: "List them".to_owned(),
                sensitive: false,
            },
            ScopeInfo {
                id: "pr.merge".to_owned(),
                label: "Merge".to_owned(),
                description: "Merge them".to_owned(),
                sensitive: true,
            },
        ],
    }];
    let connections = vec![
        Connection {
            id: "c1".to_owned(),
            connector: "github".to_owned(),
            account_label: Some("Ana".to_owned()),
            label: "GitHub".to_owned(),
            revoked: false,
        },
        Connection {
            id: "c2".to_owned(),
            connector: "github".to_owned(),
            label: "Vieja".to_owned(),
            revoked: true,
            ..Connection::default()
        },
        Connection {
            id: "c3".to_owned(),
            connector: "nope".to_owned(),
            label: "X".to_owned(),
            revoked: false,
            ..Connection::default()
        },
    ];
    let custom = vec![
        CustomServer {
            id: "s1".to_owned(),
            label: "MCP".to_owned(),
            reviewed: true,
            via_composio: true,
            account_label: Some("Ana".to_owned()),
            server_url: "https://mcp.example".to_owned(),
        },
        CustomServer { id: "s2".to_owned(), label: "Pendiente".to_owned(), reviewed: false, ..CustomServer::default() },
    ];
    let groups = scope_rows(&builtin, &connectors, &connections, "Built-in", "Always", &custom);
    let grants = vec![
        Grant { connection_id: None, scope: "data.read".to_owned() },
        Grant { connection_id: None, scope: "data.delete".to_owned() },
        Grant { connection_id: Some("c1".to_owned()), scope: "pr.list".to_owned() },
    ];
    let summary = scope_summary(&groups, &grants, "none");
    json!({
        "headline": format!("{} scopes · {} groups", summary.total, groups.len()),
        "tone": "accent",
        "icon": "lock.shield",
        "limits": { "builtin": BUILTIN_ID, "access": CUSTOM_ACCESS },
        "keys": {
            "grant": grant_key(&Grant { connection_id: Some("c1".to_owned()), scope: "pr.list".to_owned() }),
            "builtin": grant_key(&Grant { connection_id: None, scope: "x".to_owned() }),
            "safe": safe_id("github:pr.merge"),
            "scope": scope_text_key("github:pr.merge", "label"),
            "tool": builtin_tool_key("github.pr.merge", "description"),
            "name": connector_name_key("meta-ads"),
            "description": connector_description_key("meta-ads"),
        },
        "brands": [connector_brand("Supabase (read-only)"), connector_brand("GitHub"), connector_brand("X (a) (b)")],
        "groups": groups.iter().map(|group| json!({
            "id": group.id,
            "name": group.name,
            "note": group.note,
            "scopes": group.scopes.iter().map(|scope| json!({
                "key": scope.key,
                "label": scope.label_key,
                "sensitive": scope.sensitive,
            })).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
        "custom": { "note": custom_note(&custom[0]), "plain": custom_note(&CustomServer { via_composio: false, server_url: "https://x".to_owned(), ..CustomServer::default() }), "scopes": custom_scopes("s9").iter().map(|scope| scope.key.clone()).collect::<Vec<_>>() },
        "summary": {
            "rows": summary.rows.iter().map(|row| json!({ "id": row.id, "granted": row.granted, "gated": row.gated })).collect::<Vec<_>>(),
            "total": summary.total,
            "granted": summary.granted,
            "connectors": summary.connectors,
        },
        "checks": {
            "keys": granted_keys(&grants),
            "plain": plain_labels(&groups[0], &granted_keys(&grants)),
            "gated": gated_labels(&groups[0], &granted_keys(&grants)),
            "group": group_granted(&groups[0], &granted_keys(&grants)),
            "total": total_scopes(&groups),
            "connector": connector_of(&connectors, "github").map(|connector| connector.id.clone()),
        },
        "line": format!("{} · {}", summary.granted, groups.len()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scope(id: &str, label: &str, sensitive: bool) -> ScopeInfo {
        ScopeInfo { id: id.to_owned(), label: label.to_owned(), description: format!("{label}."), sensitive }
    }

    fn connector(id: &str, label: &str, scopes: Vec<ScopeInfo>) -> Connector {
        Connector { id: id.to_owned(), label: label.to_owned(), scopes }
    }

    fn grant(connection: Option<&str>, scope: &str) -> Grant {
        Grant { connection_id: connection.map(str::to_owned), scope: scope.to_owned() }
    }

    fn groups() -> Vec<ScopeGroup> {
        scope_rows(
            &[scope("a", "Read", false), scope("b", "Delete", true)],
            &[connector(
                "github",
                "GitHub",
                vec![scope("pr.list", "Pull requests", false), scope("pr.merge", "Merge", true)],
            )],
            &[Connection {
                id: "c1".to_owned(),
                connector: "github".to_owned(),
                account_label: Some("Ana".to_owned()),
                label: "GitHub".to_owned(),
                revoked: false,
            }],
            "Built-in",
            "Always",
            &[],
        )
    }

    #[test]
    fn the_keys() {
        assert_eq!(grant_key(&grant(Some("c1"), "pr.list")), "c1|pr.list");
        assert_eq!(grant_key(&grant(None, "data.read")), "|data.read");
        assert_eq!(safe_id("github:pr.merge"), "github_pr_merge");
        assert_eq!(safe_id("meta-ads"), "meta_ads");
        assert_eq!(safe_id("a b/c?"), "a_b_c_");
        assert_eq!(scope_text_key("data.read", "label"), "scopes.data_read.label");
        assert_eq!(builtin_tool_key("github.pr", "description"), "builtinTools.github_pr.description");
        assert_eq!(connector_name_key("meta-ads"), "connectors.names.meta_ads");
        assert_eq!(connector_description_key("meta-ads"), "connectors.descriptions.meta_ads");
        // a connector's brand, without what a variant is
        assert_eq!(connector_brand("Supabase (read-only)"), "Supabase");
        assert_eq!(connector_brand("GitHub"), "GitHub");
        assert_eq!(connector_brand("X (a) (b)"), "X (a)");
        assert_eq!(connector_brand("Solo ( "), "Solo (");
        assert_eq!(connector_brand("  Trim  "), "Trim");
    }

    #[test]
    fn the_groups() {
        // built-in first, then one per active connection, then the custom servers an admin reviewed
        let groups = groups();
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0].id, "builtin");
        assert_eq!(groups[0].name, "Built-in");
        assert_eq!(groups[0].note, "Always");
        assert_eq!(groups[0].scopes[0].key, "|a");
        assert_eq!(groups[0].scopes[0].label_key, "scopes.a.label");
        assert_eq!(groups[0].scopes[1].sensitive, true);
        assert_eq!(groups[1].id, "c1");
        assert_eq!(groups[1].note, "Ana");
        assert_eq!(groups[1].scopes[0].key, "c1|pr.list");
        let connections = vec![
            Connection {
                id: "c1".to_owned(),
                connector: "github".to_owned(),
                account_label: None,
                label: "GitHub".to_owned(),
                revoked: false,
            },
            Connection { id: "c2".to_owned(), connector: "github".to_owned(), revoked: true, ..Connection::default() },
            Connection { id: "c3".to_owned(), connector: "nope".to_owned(), ..Connection::default() },
        ];
        let custom = vec![
            CustomServer {
                id: "s1".to_owned(),
                label: "MCP".to_owned(),
                reviewed: true,
                via_composio: true,
                account_label: Some("Ana".to_owned()),
                ..CustomServer::default()
            },
            CustomServer {
                id: "s2".to_owned(),
                label: "Pendiente".to_owned(),
                reviewed: false,
                ..CustomServer::default()
            },
        ];
        let built = scope_rows(
            &[scope("a", "Read", false)],
            &[connector("github", "GitHub", vec![scope("pr", "PR", false)])],
            &connections,
            "B",
            "N",
            &custom,
        );
        assert_eq!(built.len(), 3);
        assert_eq!(built[1].note, "GitHub");
        assert_eq!(built[2].id, "s1");
        assert_eq!(built[2].scopes.len(), 2);
        assert_eq!(built[2].scopes[0].key, "s1|custom:s1:read");
        assert_eq!(built[2].scopes[1].sensitive, true);
        assert_eq!(
            connector_of(&[connector("github", "G", vec![])], "github").map(|connector| connector.id.as_str()),
            Some("github")
        );
        assert_eq!(connector_of(&[], "github"), None);
        // a custom server's note and its two scopes
        let composio =
            CustomServer { via_composio: true, account_label: Some("Ana".to_owned()), ..CustomServer::default() };
        assert_eq!(custom_note(&composio), "Ana");
        let composio = CustomServer { via_composio: true, ..CustomServer::default() };
        assert_eq!(custom_note(&composio), "");
        let own = CustomServer { server_url: "https://mcp.example".to_owned(), ..CustomServer::default() };
        assert_eq!(custom_note(&own), "https://mcp.example");
        let scopes = custom_scopes("s1");
        assert_eq!(scopes.len(), 2);
        assert_eq!(scopes[0].label, "Read tools");
        assert_eq!(scopes[1].label, "Write tools");
        assert_eq!(scopes[1].label_key, "scopes.custom_write.label");
        assert_eq!(scopes[0].grant.scope, "custom:s1:read");
        assert!(!scopes[0].sensitive);
        assert!(scopes[1].sensitive);
    }

    #[test]
    fn the_summary() {
        let groups = groups();
        let grants = vec![grant(None, "a"), grant(None, "b"), grant(Some("c1"), "pr.list")];
        let keys = granted_keys(&grants);
        assert_eq!(keys, ["|a", "|b", "c1|pr.list"]);
        assert_eq!(granted_keys(&[grant(None, "a"), grant(None, "a")]), ["|a"]);
        assert_eq!(plain_labels(&groups[0], &keys), ["read"]);
        assert_eq!(gated_labels(&groups[0], &keys), ["delete"]);
        assert_eq!(group_granted(&groups[0], &keys), 2);
        assert_eq!(group_granted(&groups[1], &keys), 1);
        assert_eq!(total_scopes(&groups), 4);
        let summary = scope_summary(&groups, &grants, "none");
        assert_eq!(summary.total, 4);
        assert_eq!(summary.granted, 3);
        assert_eq!(summary.connectors, 1);
        assert_eq!(summary.rows[0].granted, "read");
        assert_eq!(summary.rows[0].gated, ["delete"]);
        assert_eq!(summary.rows[1].granted, "pull requests");
        assert!(summary.rows[1].gated.is_empty());
        let empty = scope_summary(&groups, &[], "none");
        assert_eq!(empty.rows[0].granted, "none");
        assert_eq!(empty.granted, 0);
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["limits"]["builtin"], "builtin");
        assert_eq!(state["limits"]["access"], json!(["read", "write"]));
        assert_eq!(state["keys"]["grant"], "c1|pr.list");
        assert_eq!(state["keys"]["builtin"], "|x");
        assert_eq!(state["keys"]["safe"], "github_pr_merge");
        assert_eq!(state["keys"]["scope"], "scopes.github_pr_merge.label");
        assert_eq!(state["keys"]["tool"], "builtinTools.github_pr_merge.description");
        assert_eq!(state["keys"]["name"], "connectors.names.meta_ads");
        assert_eq!(state["brands"], json!(["Supabase", "GitHub", "X (a)"]));
        assert_eq!(state["groups"].as_array().map(Vec::len), Some(3));
        assert_eq!(state["groups"][1]["note"], "Ana");
        assert_eq!(state["groups"][2]["scopes"][1]["sensitive"], true);
        assert_eq!(state["custom"]["note"], "Ana");
        assert_eq!(state["custom"]["plain"], "https://x");
        assert_eq!(state["custom"]["scopes"], json!(["s9|custom:s9:read", "s9|custom:s9:write"]));
        assert_eq!(state["summary"]["total"], 6);
        assert_eq!(state["summary"]["granted"], 3);
        assert_eq!(state["summary"]["connectors"], 2);
        assert_eq!(state["summary"]["rows"][0]["granted"], "read data");
        assert_eq!(state["summary"]["rows"][0]["gated"], json!(["delete data"]));
        assert_eq!(state["summary"]["rows"][2]["granted"], "none");
        assert_eq!(state["checks"]["keys"], json!(["|data.read", "|data.delete", "c1|pr.list"]));
        assert_eq!(state["checks"]["group"], 2);
        assert_eq!(state["checks"]["connector"], "github");
        assert_eq!(state["line"], "3 · 3");
    }
}
