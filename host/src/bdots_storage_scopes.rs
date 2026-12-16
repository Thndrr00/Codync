#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `lib/storage.ts` and `lib/scopes.ts` (Apache 2.0): the workspace's own
//! storage and the scopes agents may be given.
//!
//! Storage: the services "Connect storage" knows and the fields each asks for, Amazon S3's regions, and a pasted
//! address read as an origin and a bucket (R2's bucket page shows it in the path). R2's region is `auto`, B2's comes
//! from its endpoint, Amazon S3's endpoint from its region, and the other services keep what was typed. The fields still
//! blank before a step ("the keys only without saved ones"), the saved settings as the form fills them for editing, and
//! the IAM policy that lists a bucket and reads, writes and deletes in it, nothing else in the account.
//!
//! Scopes: a grant's key, an id keyed for the app's words, a connector's brand without what a variant is, a custom MCP
//! server's two scopes, the groups a profile lists (built-in first, then a group per connection, then the servers), and
//! what is granted per group with which granted scopes ask for approval.
//!
//! Only `botInsights` uses this.

use serde_json::{Value, json};

/// The services "Connect storage" knows, in the order its list shows them.
pub const STORAGE_PROVIDERS: &[&str] = &["r2", "s3", "b2", "other"];

/// Amazon S3's commercial regions, in the console's order of areas.
pub const AWS_REGIONS: &[&str] = &[
    "us-east-1",
    "us-east-2",
    "us-west-1",
    "us-west-2",
    "ca-central-1",
    "ca-west-1",
    "mx-central-1",
    "sa-east-1",
    "eu-central-1",
    "eu-central-2",
    "eu-west-1",
    "eu-west-2",
    "eu-west-3",
    "eu-south-1",
    "eu-south-2",
    "eu-north-1",
    "il-central-1",
    "me-south-1",
    "me-central-1",
    "af-south-1",
    "ap-east-1",
    "ap-south-1",
    "ap-south-2",
    "ap-northeast-1",
    "ap-northeast-2",
    "ap-northeast-3",
    "ap-southeast-1",
    "ap-southeast-2",
    "ap-southeast-3",
    "ap-southeast-4",
    "ap-southeast-5",
    "ap-southeast-7",
];

/// The fields each service's steps ask for; the rest the app fills in.
pub const PROVIDER_FIELDS: &[(&str, &[&str])] = &[
    ("r2", &["bucket", "accessKeyId", "secretAccessKey", "endpoint"]),
    ("s3", &["bucket", "region", "accessKeyId", "secretAccessKey"]),
    ("b2", &["bucket", "endpoint", "accessKeyId", "secretAccessKey"]),
    ("other", &["endpoint", "region", "bucket", "prefix", "accessKeyId", "secretAccessKey", "pathStyle"]),
];

/// What the dialog's fields hold.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StorageForm {
    pub endpoint: String,
    pub region: String,
    pub bucket: String,
    pub prefix: String,
    pub path_style: bool,
    pub access_key_id: String,
    pub secret_access_key: String,
}

/// What the server gets for a service's fields; a blank key keeps the saved one.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct S3Input {
    pub provider: String,
    pub endpoint: String,
    pub region: String,
    pub bucket: String,
    pub prefix: Option<String>,
    pub path_style: bool,
    pub access_key_id: Option<String>,
    pub secret_access_key: Option<String>,
}

struct Addr {
    origin: String,
    host: String,
    path: String,
}

fn address_of(raw: &str) -> Option<Addr> {
    let text = raw.trim();
    if text.is_empty() {
        return None;
    }
    let (scheme, rest) = match text.find("://") {
        Some(at) => {
            let scheme = &text[..at];
            let valid = scheme.chars().next().is_some_and(|ch| ch.is_ascii_alphabetic())
                && scheme.chars().all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '+' | '.' | '-'));
            if !valid {
                return None;
            }
            (scheme.to_lowercase(), &text[at + 3..])
        }
        None => ("https".to_owned(), text),
    };
    if rest.is_empty() || rest.chars().any(char::is_whitespace) {
        return None;
    }
    let host_end = rest.find(|ch: char| matches!(ch, '/' | '?' | '#')).unwrap_or(rest.len());
    let authority = &rest[..host_end];
    let host = authority.rsplit('@').next().unwrap_or(authority).split(':').next().unwrap_or("").to_owned();
    if host.is_empty() {
        return None;
    }
    Some(Addr { origin: format!("{scheme}://{authority}"), host, path: rest[host_end..].to_owned() })
}

/// The bucket named in a pasted address's path.
fn bucket_in_path(addr: Option<&Addr>) -> String {
    addr.map(|addr| addr.path.split('/').find(|segment| !segment.is_empty()).unwrap_or("").to_owned())
        .unwrap_or_default()
}

/// Backblaze's endpoint names its region: `s3.<region>.backblazeb2.com`.
pub fn b2_region_of(endpoint: &str) -> String {
    let Some(addr) = address_of(endpoint) else { return String::new() };
    let host = addr.host.to_lowercase();
    let Some(rest) = host.strip_prefix("s3.") else { return String::new() };
    let Some(region) = rest.strip_suffix(".backblazeb2.com") else { return String::new() };
    if !region.is_empty() && region.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '-') {
        region.to_owned()
    } else {
        String::new()
    }
}

fn trimmed_keys(form: &StorageForm) -> (Option<String>, Option<String>) {
    let access = Some(form.access_key_id.trim().to_owned()).filter(|key| !key.is_empty());
    let secret = Some(form.secret_access_key.trim().to_owned()).filter(|key| !key.is_empty());
    (access, secret)
}

/// What the server gets for a service's fields: R2 and B2 by their endpoint's origin, path-style; Amazon S3's endpoint
/// from its region.
pub fn to_s3_input(provider: &str, form: &StorageForm) -> S3Input {
    let (access_key_id, secret_access_key) = trimmed_keys(form);
    let url = address_of(&form.endpoint);
    let origin = url.as_ref().map(|url| url.origin.clone()).unwrap_or_else(|| form.endpoint.trim().to_owned());
    let bucket = form.bucket.trim();
    match provider {
        "r2" => S3Input {
            provider: "r2".to_owned(),
            endpoint: origin,
            region: "auto".to_owned(),
            bucket: if bucket.is_empty() { bucket_in_path(url.as_ref()) } else { bucket.to_owned() },
            prefix: None,
            path_style: true,
            access_key_id,
            secret_access_key,
        },
        "b2" => S3Input {
            provider: "b2".to_owned(),
            endpoint: origin,
            region: b2_region_of(&form.endpoint),
            bucket: bucket.to_owned(),
            prefix: None,
            path_style: true,
            access_key_id,
            secret_access_key,
        },
        "s3" => {
            let region = form.region.trim();
            S3Input {
                provider: "s3".to_owned(),
                endpoint: format!("https://s3.{region}.amazonaws.com"),
                region: region.to_owned(),
                bucket: bucket.to_owned(),
                prefix: None,
                path_style: false,
                access_key_id,
                secret_access_key,
            }
        }
        other => S3Input {
            provider: other.to_owned(),
            endpoint: form.endpoint.trim().to_owned(),
            region: form.region.trim().to_owned(),
            bucket: bucket.to_owned(),
            prefix: Some(form.prefix.trim().to_owned()).filter(|prefix| !prefix.is_empty()),
            path_style: form.path_style,
            access_key_id,
            secret_access_key,
        },
    }
}

fn field_value(form: &StorageForm, field: &str) -> String {
    match field {
        "endpoint" => form.endpoint.clone(),
        "region" => form.region.clone(),
        "bucket" => form.bucket.clone(),
        "prefix" => form.prefix.clone(),
        "accessKeyId" => form.access_key_id.clone(),
        "secretAccessKey" => form.secret_access_key.clone(),
        _ => String::new(),
    }
}

/// The fields a service needs that are still blank (the keys only without saved ones).
pub fn missing_fields(provider: &str, form: &StorageForm, keys_saved: bool) -> Vec<String> {
    let Some((_, fields)) = PROVIDER_FIELDS.iter().find(|(known, _)| *known == provider) else {
        return Vec::new();
    };
    let bucket = if provider == "r2" {
        let named = form.bucket.trim();
        if named.is_empty() { bucket_in_path(address_of(&form.endpoint).as_ref()) } else { named.to_owned() }
    } else {
        form.bucket.trim().to_owned()
    };
    fields
        .iter()
        .filter(|field| {
            if matches!(*field, "prefix" | "pathStyle") {
                return false;
            }
            if keys_saved && matches!(*field, "accessKeyId" | "secretAccessKey") {
                return false;
            }
            let value = if *field == "bucket" { bucket.clone() } else { field_value(form, field) };
            value.trim().is_empty()
        })
        .map(|field| (*field).to_owned())
        .collect()
}

/// The fields as the saved settings fill them for editing (keys blank: they stay saved until replaced).
pub fn storage_form_of(saved: Option<&S3Input>) -> StorageForm {
    let Some(saved) = saved else { return StorageForm::default() };
    let endpoint = if saved.provider == "b2" {
        saved.endpoint.strip_prefix("https://").unwrap_or(&saved.endpoint).to_owned()
    } else {
        saved.endpoint.clone()
    };
    StorageForm {
        endpoint,
        region: saved.region.clone(),
        bucket: saved.bucket.clone(),
        prefix: saved.prefix.clone().unwrap_or_default(),
        path_style: saved.path_style,
        access_key_id: String::new(),
        secret_access_key: String::new(),
    }
}

/// The IAM policy "Copy the policy" puts on the clipboard: list the bucket, and read, write and delete in it.
pub fn aws_bucket_policy(bucket: &str) -> String {
    let arn = format!("arn:aws:s3:::{}", bucket.trim());
    let policy = json!({
        "Version": "2012-10-17",
        "Statement": [
            { "Effect": "Allow", "Action": ["s3:ListBucket"], "Resource": arn },
            { "Effect": "Allow", "Action": ["s3:GetObject", "s3:PutObject", "s3:DeleteObject"], "Resource": format!("{arn}/*") },
        ],
    });
    serde_json::to_string_pretty(&policy).unwrap_or_default()
}

/// What a scope of a catalog entry says.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ScopeInfo {
    pub id: String,
    pub label: String,
    pub description: String,
    pub sensitive: bool,
}

/// A grant: a scope, on a connection's or the built-in ones'.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ScopeGrant {
    pub connection_id: Option<String>,
    pub scope: String,
}

/// A scope as the profile lists it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ScopeRow {
    pub key: String,
    pub grant: ScopeGrant,
    pub label: String,
    pub description: String,
    pub sensitive: bool,
}

/// Built-in scopes first, then a group per connection.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ScopeGroup {
    pub id: String,
    pub name: String,
    pub note: String,
    pub scopes: Vec<ScopeRow>,
}

/// A connection (its catalog entry's scopes) or a custom MCP server (its two).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ScopeConnection {
    pub id: String,
    pub label: String,
    pub account_label: Option<String>,
    pub revoked: bool,
    pub reviewed: bool,
    pub composio: bool,
    pub server_url: Option<String>,
    pub scopes: Vec<ScopeInfo>,
}

/// What is granted per group, and which granted scopes ask for approval.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ScopeSummaryRow {
    pub id: String,
    pub name: String,
    pub granted: String,
    pub gated: Vec<String>,
}

/// The profile's scope summary.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ScopeSummary {
    pub rows: Vec<ScopeSummaryRow>,
    pub total: i64,
    pub granted: i64,
    pub connectors: i64,
}

/// A grant's key.
pub fn grant_key(grant: &ScopeGrant) -> String {
    format!("{}|{}", grant.connection_id.as_deref().unwrap_or(""), grant.scope)
}

/// An id keyed for the app's words (`github:pr.merge` → `github_pr_merge`).
pub fn scope_key(id: &str) -> String {
    id.chars().map(|ch| if ch.is_ascii_alphanumeric() { ch } else { '_' }).collect()
}

/// The connector's brand, without what a variant is ("Supabase (read-only)" → "Supabase").
pub fn connector_brand(label: &str) -> String {
    if !label.ends_with(')') {
        return label.to_owned();
    }
    match label.rfind('(') {
        Some(at) => label[..at].trim_end().to_owned(),
        None => label.to_owned(),
    }
}

/// A custom MCP server has two scopes: its read tools, and its write tools (those that ask approval included).
pub fn custom_scopes(connection_id: &str) -> Vec<ScopeRow> {
    ["read", "write"]
        .iter()
        .map(|access| {
            let grant = ScopeGrant {
                connection_id: Some(connection_id.to_owned()),
                scope: format!("custom:{connection_id}:{access}"),
            };
            ScopeRow {
                key: grant_key(&grant),
                grant,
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

/// Built-in scopes first, then one group per active connection, then the reviewed MCP servers.
pub fn scope_groups(
    builtin_name: (&str, &str),
    builtin: &[ScopeInfo],
    connections: &[ScopeConnection],
    custom: &[ScopeConnection],
) -> Vec<ScopeGroup> {
    let row = |connection_id: Option<&str>, scope: &ScopeInfo| {
        let grant = ScopeGrant { connection_id: connection_id.map(str::to_owned), scope: scope.id.clone() };
        ScopeRow {
            key: grant_key(&grant),
            grant,
            label: scope.label.clone(),
            description: scope.description.clone(),
            sensitive: scope.sensitive,
        }
    };
    let mut groups = vec![ScopeGroup {
        id: "builtin".to_owned(),
        name: builtin_name.0.to_owned(),
        note: builtin_name.1.to_owned(),
        scopes: builtin.iter().map(|scope| row(None, scope)).collect(),
    }];
    for connection in connections.iter().filter(|connection| !connection.revoked) {
        groups.push(ScopeGroup {
            id: connection.id.clone(),
            name: connection.label.clone(),
            note: connection.account_label.clone().unwrap_or_else(|| connection.label.clone()),
            scopes: connection.scopes.iter().map(|scope| row(Some(&connection.id), scope)).collect(),
        });
    }
    for server in custom.iter().filter(|server| server.reviewed) {
        groups.push(ScopeGroup {
            id: server.id.clone(),
            name: server.label.clone(),
            note: if server.composio {
                server.account_label.clone().unwrap_or_default()
            } else {
                server.server_url.clone().unwrap_or_default()
            },
            scopes: custom_scopes(&server.id),
        });
    }
    groups
}

/// Profile summary: what is granted per group, and which granted scopes ask for approval.
pub fn scope_summary(groups: &[ScopeGroup], grants: &[ScopeGrant], none: &str) -> ScopeSummary {
    let granted: Vec<String> = grants.iter().map(grant_key).collect();
    let mut rows = Vec::new();
    for group in groups {
        let on: Vec<&ScopeRow> = group.scopes.iter().filter(|scope| granted.contains(&scope.key)).collect();
        let plain: Vec<String> =
            on.iter().filter(|scope| !scope.sensitive).map(|scope| scope.label.to_lowercase()).collect();
        rows.push(ScopeSummaryRow {
            id: group.id.clone(),
            name: group.name.clone(),
            granted: if plain.is_empty() { none.to_owned() } else { plain.join(", ") },
            gated: on.iter().filter(|scope| scope.sensitive).map(|scope| scope.label.to_lowercase()).collect(),
        });
    }
    let all: Vec<&ScopeRow> = groups.iter().flat_map(|group| group.scopes.iter()).collect();
    ScopeSummary {
        total: all.len() as i64,
        granted: all.iter().filter(|scope| granted.contains(&scope.key)).count() as i64,
        connectors: groups.len() as i64 - 1,
        rows,
    }
}

fn s3_json(input: &S3Input) -> Value {
    json!({
        "provider": input.provider,
        "endpoint": input.endpoint,
        "region": input.region,
        "bucket": input.bucket,
        "prefix": input.prefix,
        "pathStyle": input.path_style,
        "accessKeyId": input.access_key_id,
        "secretAccessKey": input.secret_access_key,
    })
}

fn group_json(group: &ScopeGroup) -> Value {
    json!({
        "id": group.id,
        "name": group.name,
        "note": group.note,
        "scopes": group.scopes.iter().map(|scope| json!({
            "key": scope.key, "label": scope.label, "sensitive": scope.sensitive,
        })).collect::<Vec<_>>(),
    })
}

/// The state the card reads.
pub fn view() -> Value {
    let form = StorageForm {
        endpoint: "https://abc.r2.cloudflarestorage.com/team-bucket".to_owned(),
        bucket: String::new(),
        access_key_id: "key".to_owned(),
        secret_access_key: String::new(),
        ..StorageForm::default()
    };
    let r2 = to_s3_input("r2", &form);
    let b2 = to_s3_input(
        "b2",
        &StorageForm {
            endpoint: "https://s3.us-west-004.backblazeb2.com".to_owned(),
            bucket: "team".to_owned(),
            ..StorageForm::default()
        },
    );
    let s3 = to_s3_input(
        "s3",
        &StorageForm { region: "eu-west-1".to_owned(), bucket: "team".to_owned(), ..StorageForm::default() },
    );
    let other = to_s3_input(
        "other",
        &StorageForm {
            endpoint: " minio.local ".to_owned(),
            region: "home".to_owned(),
            bucket: "team".to_owned(),
            prefix: " cordeiro ".to_owned(),
            path_style: true,
            ..StorageForm::default()
        },
    );
    let builtin = vec![
        ScopeInfo {
            id: "chat:read".to_owned(),
            label: "Read chats".to_owned(),
            description: "Read the conversations".to_owned(),
            sensitive: false,
        },
        ScopeInfo {
            id: "admin:write".to_owned(),
            label: "Manage".to_owned(),
            description: "Change the workspace".to_owned(),
            sensitive: true,
        },
    ];
    let connections = vec![ScopeConnection {
        id: "c1".to_owned(),
        label: "GitHub".to_owned(),
        account_label: Some("acme".to_owned()),
        scopes: vec![
            ScopeInfo {
                id: "github:pr.read".to_owned(),
                label: "Read pull requests".to_owned(),
                description: "Look".to_owned(),
                sensitive: false,
            },
            ScopeInfo {
                id: "github:pr.merge".to_owned(),
                label: "Merge pull requests".to_owned(),
                description: "Merge".to_owned(),
                sensitive: true,
            },
        ],
        ..ScopeConnection::default()
    }];
    let custom = vec![ScopeConnection {
        id: "srv".to_owned(),
        label: "Internal".to_owned(),
        reviewed: true,
        server_url: Some("https://mcp.acme.dev".to_owned()),
        ..ScopeConnection::default()
    }];
    let groups = scope_groups(("Built-in", "Always available"), &builtin, &connections, &custom);
    let grants = vec![
        ScopeGrant { connection_id: None, scope: "chat:read".to_owned() },
        ScopeGrant { connection_id: Some("c1".to_owned()), scope: "github:pr.merge".to_owned() },
        ScopeGrant { connection_id: Some("srv".to_owned()), scope: "custom:srv:read".to_owned() },
    ];
    let summary = scope_summary(&groups, &grants, "None");
    let saved = S3Input {
        provider: "b2".to_owned(),
        endpoint: "https://s3.us-west-004.backblazeb2.com".to_owned(),
        region: "us-west-004".to_owned(),
        bucket: "team".to_owned(),
        prefix: Some("cordeiro".to_owned()),
        path_style: true,
        ..S3Input::default()
    };
    json!({
        "headline": format!("{} providers · {} groups", STORAGE_PROVIDERS.len(), groups.len()),
        "tone": "accent",
        "icon": "externaldrive",
        "providers": STORAGE_PROVIDERS,
        "regions": AWS_REGIONS.len(),
        "fields": {
            "r2": PROVIDER_FIELDS.iter().find(|(id, _)| *id == "r2").map(|(_, fields)| *fields),
            "other": PROVIDER_FIELDS.iter().find(|(id, _)| *id == "other").map(|(_, fields)| *fields),
        },
        "inputs": { "r2": s3_json(&r2), "b2": s3_json(&b2), "s3": s3_json(&s3), "other": s3_json(&other) },
        "missing": {
            "r2": missing_fields("r2", &form, false),
            "saved": missing_fields("r2", &form, true),
            "s3": missing_fields("s3", &form, false),
        },
        "region": b2_region_of("https://s3.us-west-004.backblazeb2.com"),
        "none": b2_region_of("https://example.com"),
        "form": {
            "endpoint": storage_form_of(Some(&saved)).endpoint,
            "prefix": storage_form_of(Some(&saved)).prefix,
            "keys": storage_form_of(Some(&saved)).access_key_id,
            "empty": storage_form_of(None).endpoint,
        },
        "policy": aws_bucket_policy("team"),
        "brand": connector_brand("Supabase (read-only)"),
        "key": grant_key(&ScopeGrant { connection_id: Some("c1".to_owned()), scope: "github:pr.merge".to_owned() }),
        "scopeKey": scope_key("github:pr.merge"),
        "groups": groups.iter().map(group_json).collect::<Vec<_>>(),
        "summary": {
            "rows": summary.rows.iter().map(|row| json!({
                "id": row.id, "name": row.name, "granted": row.granted, "gated": row.gated,
            })).collect::<Vec<_>>(),
            "total": summary.total,
            "granted": summary.granted,
            "connectors": summary.connectors,
        },
        "custom": custom_scopes("srv").iter().map(|scope| json!({
            "key": scope.key, "label": scope.label, "sensitive": scope.sensitive,
        })).collect::<Vec<_>>(),
        "line": format!("{} · {}", STORAGE_PROVIDERS.len(), AWS_REGIONS.len()),
        "summaryLine": [
            { "key": "providers", "value": STORAGE_PROVIDERS.len().to_string() },
            { "key": "regions", "value": AWS_REGIONS.len().to_string() },
            { "key": "groups", "value": groups.len().to_string() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn form() -> StorageForm {
        StorageForm { ..StorageForm::default() }
    }

    #[test]
    fn the_storage() {
        // a pasted address, its origin and the bucket in its path
        let pasted = StorageForm { endpoint: "abc.r2.cloudflarestorage.com//team-bucket/".to_owned(), ..form() };
        let r2 = to_s3_input("r2", &pasted);
        assert_eq!(r2.endpoint, "https://abc.r2.cloudflarestorage.com");
        assert_eq!(r2.region, "auto");
        assert_eq!(r2.bucket, "team-bucket");
        assert_eq!(r2.prefix, None);
        assert!(r2.path_style);
        // a named bucket wins over the path's
        let named = to_s3_input("r2", &StorageForm { bucket: " named ".to_owned(), ..pasted.clone() });
        assert_eq!(named.bucket, "named");
        // B2: its region from the endpoint
        assert_eq!(b2_region_of("https://s3.us-west-004.backblazeb2.com"), "us-west-004");
        assert_eq!(b2_region_of("S3.EU-CENTRAL-001.backblazeb2.com"), "eu-central-001");
        assert_eq!(b2_region_of("https://example.com"), "");
        assert_eq!(b2_region_of(""), "");
        let b2 = to_s3_input(
            "b2",
            &StorageForm { endpoint: "s3.us-west-004.backblazeb2.com".to_owned(), bucket: "team".to_owned(), ..form() },
        );
        assert_eq!(b2.endpoint, "https://s3.us-west-004.backblazeb2.com");
        assert_eq!(b2.region, "us-west-004");
        // Amazon S3's endpoint from its region
        let s3 =
            to_s3_input("s3", &StorageForm { region: " eu-west-1 ".to_owned(), bucket: "team".to_owned(), ..form() });
        assert_eq!(s3.endpoint, "https://s3.eu-west-1.amazonaws.com");
        assert_eq!(s3.region, "eu-west-1");
        assert!(!s3.path_style);
        // another service keeps what was typed, keys blank meaning "keep the saved ones"
        let other = to_s3_input(
            "other",
            &StorageForm {
                endpoint: " minio.local ".to_owned(),
                region: " home ".to_owned(),
                bucket: " team ".to_owned(),
                prefix: "  ".to_owned(),
                path_style: true,
                access_key_id: " key ".to_owned(),
                secret_access_key: String::new(),
            },
        );
        assert_eq!(other.endpoint, "minio.local");
        assert_eq!(other.prefix, None);
        assert_eq!(other.access_key_id.as_deref(), Some("key"));
        assert_eq!(other.secret_access_key, None);
        // the fields still blank, the keys only without saved ones
        assert_eq!(missing_fields("s3", &form(), false), ["bucket", "region", "accessKeyId", "secretAccessKey"]);
        assert_eq!(missing_fields("s3", &form(), true), ["bucket", "region"]);
        assert_eq!(missing_fields("r2", &pasted, false), ["accessKeyId", "secretAccessKey"]);
        assert!(missing_fields("nope", &form(), false).is_empty());
        // the saved settings as the form fills them
        let saved = S3Input {
            provider: "b2".to_owned(),
            endpoint: "https://s3.us-west-004.backblazeb2.com".to_owned(),
            region: "us-west-004".to_owned(),
            bucket: "team".to_owned(),
            prefix: Some("cordeiro".to_owned()),
            path_style: true,
            ..S3Input::default()
        };
        let editing = storage_form_of(Some(&saved));
        assert_eq!(editing.endpoint, "s3.us-west-004.backblazeb2.com");
        assert_eq!(editing.prefix, "cordeiro");
        assert_eq!(editing.access_key_id, "");
        assert_eq!(storage_form_of(None), StorageForm::default());
        // the policy lists the bucket and reads, writes and deletes in it
        let policy = aws_bucket_policy(" team ");
        assert!(policy.contains("\"Version\": \"2012-10-17\""));
        assert!(policy.contains("arn:aws:s3:::team"));
        assert!(policy.contains("s3:ListBucket"));
        assert!(policy.contains("s3:DeleteObject"));
        assert!(policy.lines().count() > 5);
    }

    #[test]
    fn the_scopes() {
        // a grant's key, an id keyed for the words, a brand
        assert_eq!(
            grant_key(&ScopeGrant { connection_id: Some("c1".to_owned()), scope: "github:pr.merge".to_owned() }),
            "c1|github:pr.merge"
        );
        assert_eq!(grant_key(&ScopeGrant { connection_id: None, scope: "chat:read".to_owned() }), "|chat:read");
        assert_eq!(scope_key("github:pr.merge"), "github_pr_merge");
        assert_eq!(scope_key("meta-ads"), "meta_ads");
        assert_eq!(connector_brand("Supabase (read-only)"), "Supabase");
        assert_eq!(connector_brand("GitHub"), "GitHub");
        assert_eq!(connector_brand("Acme (team) tools"), "Acme (team) tools");
        // a custom server's two scopes
        let custom = custom_scopes("srv");
        assert_eq!(custom.len(), 2);
        assert_eq!(custom[0].label, "Read tools");
        assert!(!custom[0].sensitive);
        assert!(custom[1].sensitive);
        assert_eq!(custom[1].key, "srv|custom:srv:write");
        // the groups: built-in first, then each connection, then the reviewed servers
        let builtin = vec![ScopeInfo {
            id: "chat:read".to_owned(),
            label: "Read chats".to_owned(),
            sensitive: false,
            ..ScopeInfo::default()
        }];
        let connections = vec![
            ScopeConnection {
                id: "c1".to_owned(),
                label: "GitHub".to_owned(),
                account_label: Some("acme".to_owned()),
                scopes: vec![ScopeInfo {
                    id: "github:pr.merge".to_owned(),
                    label: "Merge".to_owned(),
                    sensitive: true,
                    ..ScopeInfo::default()
                }],
                ..ScopeConnection::default()
            },
            ScopeConnection {
                id: "c2".to_owned(),
                label: "Old".to_owned(),
                revoked: true,
                ..ScopeConnection::default()
            },
        ];
        let custom = vec![
            ScopeConnection {
                id: "srv".to_owned(),
                label: "Internal".to_owned(),
                reviewed: true,
                server_url: Some("https://mcp.acme.dev".to_owned()),
                ..ScopeConnection::default()
            },
            ScopeConnection { id: "srv2".to_owned(), label: "Draft".to_owned(), ..ScopeConnection::default() },
        ];
        let groups = scope_groups(("Built-in", "Always available"), &builtin, &connections, &custom);
        assert_eq!(groups.len(), 3);
        assert_eq!(groups[0].id, "builtin");
        assert_eq!(groups[0].note, "Always available");
        assert_eq!(groups[1].id, "c1");
        assert_eq!(groups[1].note, "acme");
        assert_eq!(groups[2].id, "srv");
        assert_eq!(groups[2].note, "https://mcp.acme.dev");
        assert_eq!(groups[2].scopes.len(), 2);
        // what is granted per group, and what asks for approval
        let grants = vec![
            ScopeGrant { connection_id: None, scope: "chat:read".to_owned() },
            ScopeGrant { connection_id: Some("c1".to_owned()), scope: "github:pr.merge".to_owned() },
        ];
        let summary = scope_summary(&groups, &grants, "None");
        assert_eq!(summary.rows.len(), 3);
        assert_eq!(summary.rows[0].granted, "read chats");
        assert!(summary.rows[0].gated.is_empty());
        assert_eq!(summary.rows[1].granted, "None");
        assert_eq!(summary.rows[1].gated, ["merge"]);
        assert_eq!(summary.total, 4);
        assert_eq!(summary.granted, 2);
        assert_eq!(summary.connectors, 2);
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["providers"].as_array().unwrap().len(), 4);
        assert_eq!(state["regions"], 32);
        assert_eq!(state["inputs"]["r2"]["bucket"], "team-bucket");
        assert_eq!(state["inputs"]["b2"]["region"], "us-west-004");
        assert_eq!(state["inputs"]["s3"]["endpoint"], "https://s3.eu-west-1.amazonaws.com");
        assert_eq!(state["inputs"]["other"]["prefix"], "cordeiro");
        assert_eq!(state["missing"]["r2"], json!(["secretAccessKey"]));
        assert_eq!(state["missing"]["saved"], json!([]));
        assert_eq!(state["region"], "us-west-004");
        assert_eq!(state["none"], "");
        assert_eq!(state["form"]["endpoint"], "s3.us-west-004.backblazeb2.com");
        assert_eq!(state["form"]["keys"], "");
        assert!(state["policy"].as_str().unwrap_or("").contains("s3:ListBucket"));
        assert_eq!(state["brand"], "Supabase");
        assert_eq!(state["key"], "c1|github:pr.merge");
        assert_eq!(state["groups"].as_array().unwrap().len(), 3);
        assert_eq!(state["summary"]["connectors"], 2);
        assert_eq!(state["summary"]["granted"], 3);
        assert_eq!(state["custom"][1]["sensitive"], true);
        assert_eq!(state["summaryLine"][1]["key"], "regions");
    }
}
