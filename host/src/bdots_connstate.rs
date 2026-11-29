#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from rakazo v0.14.0's connection context (`selectRunConnections`,
//! `connectedContext`): choosing the connections a run may use and describing their state.
//! Composes helpers already ported into this host. Only `botInsights` calls this.

use serde_json::Value;

/// Maximum retry backoff, in milliseconds.
pub const MAX_BACKOFF_MS: u64 = 60_000;

/// Whether a connection state counts as live.
pub fn is_connected(state: &str) -> bool {
    matches!(state.to_ascii_lowercase().as_str(), "connected" | "online" | "ready" | "active")
}

/// Human label for a connection state.
pub fn state_label(state: &str) -> &'static str {
    match state.to_ascii_lowercase().as_str() {
        "connected" | "online" | "ready" | "active" => "Connected",
        "connecting" | "pending" => "Connecting",
        "disconnected" | "offline" => "Disconnected",
        "error" | "failed" => "Failed",
        _ => "Unknown",
    }
}

/// SF Symbol for a connection state.
pub fn state_icon(state: &str) -> &'static str {
    match state.to_ascii_lowercase().as_str() {
        "connected" | "online" | "ready" | "active" => "wifi",
        "connecting" | "pending" => "arrow.triangle.2.circlepath",
        "error" | "failed" => "exclamationmark.triangle.fill",
        _ => "wifi.slash",
    }
}

/// Semantic tone for a connection state.
pub fn state_tone(state: &str) -> &'static str {
    if is_connected(state) {
        "good"
    } else if matches!(state.to_ascii_lowercase().as_str(), "connecting" | "pending") {
        "accent"
    } else {
        "secondary"
    }
}

/// Whether a stamp is stale against now (a heartbeat older than `within_ms`).
pub fn is_stale(stamp_ms: i64, now_ms: i64, within_ms: i64) -> bool {
    stamp_ms <= 0 || now_ms.saturating_sub(stamp_ms) > within_ms.max(0)
}

/// Exponential retry backoff with a cap, in milliseconds.
pub fn backoff_ms(attempts: u32) -> u64 {
    let shift = attempts.min(6);
    (500u64 << shift).min(MAX_BACKOFF_MS)
}

/// Next retry timestamp after `attempts` failures.
pub fn next_retry_ms(attempts: u32, now_ms: i64) -> i64 {
    now_ms.saturating_add(backoff_ms(attempts) as i64)
}

/// Connections that belong to a bot, in their original order (selectRunConnections).
pub fn select_connections<'a>(connections: &'a [Value], bot: &str) -> Vec<&'a Value> {
    connections
        .iter()
        .filter(|c| {
            let owner = c["bot"].as_str().unwrap_or("");
            owner.is_empty() || owner == bot
        })
        .collect()
}

/// Number of live connections in a set (connectedContext).
pub fn connected_count(connections: &[Value]) -> usize {
    connections.iter().filter(|c| is_connected(c["state"].as_str().unwrap_or(""))).count()
}

/// Number of stale connections in a set.
pub fn stale_count(connections: &[Value], now_ms: i64, within_ms: i64) -> usize {
    connections.iter().filter(|c| is_stale(c["updatedAt"].as_i64().unwrap_or(0), now_ms, within_ms)).count()
}

/// Human label for a channel kind.
pub fn channel_label(kind: &str) -> &'static str {
    match kind.to_ascii_lowercase().as_str() {
        "desktop" => "Desktop",
        "ios" => "iPhone",
        "android" => "Android",
        "web" => "Web",
        "cli" => "Terminal",
        _ => "Other",
    }
}

/// Whether a connection row is enabled for a run.
pub fn is_channel_enabled(row: &Value) -> bool {
    row["enabled"] != false && !matches!(row["state"].as_str().unwrap_or(""), "disabled" | "blocked")
}

/// Summary rows for the card.
pub fn summary(connected: usize, total: usize, stale: usize, backoff: u64) -> Vec<(&'static str, String)> {
    vec![
        ("connected", crate::bdots_desk::compact_count(connected as u64)),
        ("total", crate::bdots_desk::compact_count(total as u64)),
        ("stale", crate::bdots_desk::compact_count(stale as u64)),
        ("backoff", format!("{backoff} ms")),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn connections() -> Vec<Value> {
        vec![
            json!({"bot":"a","state":"connected","updatedAt":900,"enabled":true}),
            json!({"bot":"b","state":"offline","updatedAt":100,"enabled":true}),
            json!({"bot":"a","state":"connected","updatedAt":100,"enabled":false}),
            json!({"bot":"a","state":"connected","updatedAt":950,"enabled":true}),
        ]
    }

    #[test]
    fn states() {
        assert!(is_connected("Connected"));
        assert!(!is_connected("offline"));
        assert_eq!(state_label("connecting"), "Connecting");
        assert_eq!(state_icon("error"), "exclamationmark.triangle.fill");
        assert_eq!(state_tone("ready"), "good");
        assert_eq!(state_label("weird"), "Unknown");
    }

    #[test]
    fn freshness_and_backoff() {
        assert!(!is_stale(900, 1000, 500));
        assert!(is_stale(100, 1000, 500));
        assert!(is_stale(0, 1000, 500));
        assert_eq!(backoff_ms(0), 500);
        assert_eq!(backoff_ms(10), MAX_BACKOFF_MS);
        assert_eq!(next_retry_ms(2, 1000), 3000);
    }

    #[test]
    fn selecting_and_counting() {
        let all = connections();
        let mine = select_connections(&all, "a");
        assert_eq!(mine.len(), 3);
        assert_eq!(connected_count(&all), 3);
        assert_eq!(stale_count(&all, 1000, 500), 2);
        assert!(is_channel_enabled(&all[0]));
        assert!(!is_channel_enabled(&all[2]));
    }

    #[test]
    fn channels_and_summary() {
        assert_eq!(channel_label("ios"), "iPhone");
        assert_eq!(channel_label("x"), "Other");
        assert_eq!(crate::bdots_desk::compact_count(1500), "1.5K");
        assert_eq!(summary(2, 4, 1, 500).len(), 4);
    }
}

// ---------------------------------------------------------------------------
// Rakazo v0.14.0 connection-context port (`selectRunConnections`,
// `connectedContext`): pure, status-based connection recovery and shaping.
// ---------------------------------------------------------------------------

/// Read a string field, defaulting to empty.
fn field<'a>(row: &'a Value, key: &str) -> &'a str {
    row.get(key).and_then(Value::as_str).unwrap_or("")
}

/// Connection `status`, defaulting to empty.
fn status_of(row: &Value) -> &str {
    field(row, "status")
}

/// Connector id (`connectorId`), defaulting to empty.
fn connector_of(row: &Value) -> &str {
    field(row, "connectorId")
}

/// Provider slug (`provider`), defaulting to empty.
fn provider_of(row: &Value) -> &str {
    field(row, "provider")
}

/// Nullable `providerRef`, treating JSON null or a missing key as absent.
fn provider_ref_of(row: &Value) -> Option<Value> {
    match row.get("providerRef") {
        Some(value) if !value.is_null() => Some(value.clone()),
        _ => None,
    }
}

/// Trim and lowercase a provider slug, matching rakazo's key normalization.
pub fn normalize_provider(provider: &str) -> String {
    provider.trim().to_lowercase()
}

/// `connectorId:provider` key with a normalized provider, matching rakazo.
pub fn connection_key(connector_id: &str, provider: &str) -> String {
    format!("{connector_id}:{}", normalize_provider(provider))
}

/// Whether a connector id is Composio-managed (`composio`).
pub fn is_composio(connector_id: &str) -> bool {
    connector_id == "composio"
}

/// Whether a connector id is Pipedream-managed (`pipedream`).
pub fn is_pipedream(connector_id: &str) -> bool {
    connector_id == "pipedream"
}

/// Whether a connection status is `revoked`.
pub fn is_revoked(status: &str) -> bool {
    status == "revoked"
}

/// Whether a status can be recovered to `connected` (`pending` or `error`).
pub fn is_recoverable_status(status: &str) -> bool {
    status == "pending" || status == "error"
}

/// Connections usable by a run, preserving input order (`selectRunConnections`).
///
/// A `connected` row is always kept. A `revoked` row is always dropped. A
/// `pending`/`error` Composio row is recovered only when its normalized
/// provider appears in `connected_composio_providers` (trimmed, lowercased,
/// empty entries removed) and no `connected` sibling already holds
/// `composio:<provider>`. Other connector ids are dropped unless connected.
pub fn select_run_connections<'a>(rows: &'a [Value], connected_composio_providers: &[String]) -> Vec<&'a Value> {
    let live_providers: std::collections::BTreeSet<String> = connected_composio_providers
        .iter()
        .map(|provider| normalize_provider(provider))
        .filter(|provider| !provider.is_empty())
        .collect();
    let connected_keys: std::collections::BTreeSet<String> = rows
        .iter()
        .filter(|row| status_of(row) == "connected")
        .map(|row| connection_key(connector_of(row), provider_of(row)))
        .collect();
    rows.iter()
        .filter(|row| {
            let status = status_of(row);
            if status == "connected" {
                return true;
            }
            if is_revoked(status) {
                return false;
            }
            if !is_composio(connector_of(row)) {
                return false;
            }
            if !is_recoverable_status(status) {
                return false;
            }
            let provider_key = normalize_provider(provider_of(row));
            if !live_providers.contains(&provider_key) {
                return false;
            }
            !connected_keys.contains(&connection_key("composio", provider_of(row)))
        })
        .collect()
}

/// Authorized connector metadata (`connectedConnections` entries).
pub fn connected_connections(rows: &[Value]) -> Vec<Value> {
    rows.iter()
        .map(|row| {
            let mut entry = serde_json::json!({
                "id": field(row, "id"),
                "connectorId": connector_of(row),
                "externalId": provider_of(row),
                "displayName": field(row, "displayName"),
            });
            if let Some(provider_ref) = provider_ref_of(row) {
                entry["providerRef"] = provider_ref;
            }
            entry
        })
        .collect()
}

/// Composio providers among `rows`, exact strings in input order (`connectedProviders`).
pub fn connected_providers(rows: &[Value]) -> Vec<String> {
    rows.iter().filter(|row| is_composio(connector_of(row))).map(|row| provider_of(row).to_owned()).collect()
}

/// Connection context shared by model runs (`connectedContext`).
pub fn connected_context(rows: &[Value]) -> Value {
    serde_json::json!({
        "connectedConnections": connected_connections(rows),
        "connectedProviders": connected_providers(rows),
    })
}

/// Whole percent of live connections (`is_connected` + `percent`), clamped to 100.
pub fn connected_percent(rows: &[Value]) -> u32 {
    crate::bdots_activity::percent(connected_count(rows), rows.len())
}

#[cfg(test)]
mod tests_rakazo_v0140 {
    use super::*;
    use serde_json::json;

    fn conn(id: &str, connector: &str, provider: &str, status: &str, provider_ref: Option<&str>) -> Value {
        let mut row = json!({
            "id": id,
            "connectorId": connector,
            "provider": provider,
            "displayName": provider,
            "status": status,
        });
        row["providerRef"] = match provider_ref {
            Some(value) => json!(value),
            None => Value::Null,
        };
        row
    }

    fn ids(rows: &[&Value]) -> Vec<String> {
        rows.iter().map(|row| row["id"].as_str().unwrap_or("").to_owned()).collect()
    }

    #[test]
    fn normalization_and_keys_match_rakazo() {
        assert_eq!(normalize_provider(" Gmail "), "gmail");
        assert_eq!(normalize_provider("GMAIL"), "gmail");
        assert_eq!(normalize_provider("   "), "");
        assert_eq!(normalize_provider("Slack.Enterprise"), "slack.enterprise");
        assert_eq!(connection_key("composio", " Gmail "), "composio:gmail");
        assert_eq!(connection_key("pipedream", "YouTube"), "pipedream:youtube");
        // Connector id is NOT trimmed or lowercased, matching rakazo.
        assert_eq!(connection_key("Composio", "gmail"), "Composio:gmail");
    }

    #[test]
    fn connector_and_status_classifiers() {
        assert!(is_composio("composio"));
        assert!(!is_composio("Composio"));
        assert!(!is_composio("pipedream"));
        assert!(is_pipedream("pipedream"));
        assert!(!is_pipedream("composio"));
        assert!(is_revoked("revoked"));
        assert!(!is_revoked("connected"));
        assert!(!is_revoked("REVOKED"));
        assert!(is_recoverable_status("pending"));
        assert!(is_recoverable_status("error"));
        assert!(!is_recoverable_status("connected"));
        assert!(!is_recoverable_status("revoked"));
        assert!(!is_recoverable_status(""));
    }

    #[test]
    fn select_run_connections_preserves_connected_and_recovers_pending_error() {
        // Mirrors rakazo's "preserves live connection recovery and connected
        // accounts from other providers".
        let pending = conn("pending", "composio", "youtube", "pending", None);
        let revoked = conn("revoked", "composio", "youtube", "revoked", None);
        let other = conn("other", "pipedream", "youtube", "connected", None);
        let disconnected = conn("disconnected", "pipedream", "youtube", "error", None);
        let live = vec!["youtube".to_owned()];

        let rows = vec![pending.clone(), revoked.clone(), other.clone(), disconnected.clone()];
        assert_eq!(ids(&select_run_connections(&rows, &live)), vec!["pending".to_owned(), "other".to_owned()]);

        // A connected sibling with the same slug suppresses recovery.
        let connected_composio = conn("connected", "composio", "youtube", "connected", None);
        let rows = vec![revoked, connected_composio, other.clone(), disconnected];
        assert_eq!(ids(&select_run_connections(&rows, &live)), vec!["connected".to_owned(), "other".to_owned()]);
    }

    #[test]
    fn select_run_connections_does_not_revive_revoked_sibling_with_dead_provider_ref() {
        // Mirrors rakazo's revoked-sibling + dead providerRef case.
        let old = conn("gmail-old", "composio", "gmail", "revoked", Some("ca_old"));
        let current = conn("gmail-live", "composio", "gmail", "connected", Some("ca_current"));
        let rows = vec![old, current];
        let live = vec!["gmail".to_owned()];
        let selected = select_run_connections(&rows, &live);
        assert_eq!(ids(&selected), vec!["gmail-live".to_owned()]);
        assert_eq!(selected[0]["providerRef"].as_str(), Some("ca_current"));

        // A revoked row is never recovered, even with a live provider listing.
        let revoked_only = vec![conn("slack", "composio", "slack", "revoked", None)];
        assert!(select_run_connections(&revoked_only, &["slack".to_owned()]).is_empty());
    }

    #[test]
    fn select_run_connections_recovers_only_live_composio_pending_or_error() {
        // Non-Composio connectors are dropped unless already connected.
        let pending_pipedream = conn("p", "pipedream", "youtube", "pending", None);
        let live = vec!["youtube".to_owned()];
        assert!(select_run_connections(std::slice::from_ref(&pending_pipedream), &live).is_empty());

        // Pending/error Composio requires a normalized live provider match.
        let pending = conn("p", "composio", " Gmail ", "pending", None);
        assert_eq!(
            ids(&select_run_connections(std::slice::from_ref(&pending), &["GMAIL".to_owned()])),
            vec!["p".to_owned()]
        );
        assert!(select_run_connections(std::slice::from_ref(&pending), &[]).is_empty());
        assert!(select_run_connections(std::slice::from_ref(&pending), &["   ".to_owned()]).is_empty());
        assert!(select_run_connections(std::slice::from_ref(&pending), &["slack".to_owned()]).is_empty());

        // Empty-string providers cannot match (liveProviders filters Boolean).
        let empty_provider = conn("e", "composio", "", "pending", None);
        assert!(select_run_connections(std::slice::from_ref(&empty_provider), &["".to_owned()]).is_empty());

        // Unknown statuses are dropped.
        let unknown = conn("u", "composio", "gmail", "disabled", None);
        assert!(select_run_connections(std::slice::from_ref(&unknown), &["gmail".to_owned()]).is_empty());
    }

    #[test]
    fn select_run_connections_connected_sibling_key_matches_normalized_provider() {
        // A connected sibling shares the slug after trim + lowercase.
        let connected = conn("c", "composio", "gmail", "connected", None);
        let pending = conn("p", "composio", " GMAIL ", "pending", None);
        let rows = vec![connected, pending];
        let ids = ids(&select_run_connections(&rows, &["gmail".to_owned()]));
        assert_eq!(ids, vec!["c".to_owned()]);

        // A connected sibling under a DIFFERENT connector does not suppress recovery.
        let other_connector = conn("o", "pipedream", "gmail", "connected", None);
        let pending_composio = conn("p", "composio", "gmail", "pending", None);
        let rows = vec![other_connector, pending_composio];
        let ids = ids(&select_run_connections(&rows, &["gmail".to_owned()]));
        assert_eq!(ids, vec!["o".to_owned(), "p".to_owned()]);
    }

    #[test]
    fn connected_context_maps_connections_and_composio_providers() {
        let rows = vec![
            conn("gmail", "composio", "gmail", "connected", Some("ca_1")),
            conn("yt", "pipedream", "youtube", "connected", None),
            json!({"id":"x","connectorId":"composio","provider":"slack","displayName":"Slack","status":"connected"}),
            json!({"id":"e","connectorId":"composio","provider":"","displayName":"Empty","status":"connected","providerRef":""}),
        ];
        let context = connected_context(&rows);
        let connections = context["connectedConnections"].as_array().unwrap();
        assert_eq!(connections.len(), 4);

        // externalId is the raw provider; connector fields pass through.
        assert_eq!(connections[0]["id"].as_str(), Some("gmail"));
        assert_eq!(connections[0]["connectorId"].as_str(), Some("composio"));
        assert_eq!(connections[0]["externalId"].as_str(), Some("gmail"));
        assert_eq!(connections[0]["displayName"].as_str(), Some("gmail"));
        assert_eq!(connections[0]["providerRef"].as_str(), Some("ca_1"));

        // providerRef ?? undefined: null / missing keys are omitted; "" is kept.
        assert!(connections[1].get("providerRef").is_none());
        assert!(connections[2].get("providerRef").is_none());
        assert_eq!(connections[3]["providerRef"].as_str(), Some(""));

        // connectedProviders: composio only, exact provider strings, input order.
        let providers: Vec<&str> =
            context["connectedProviders"].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
        assert_eq!(providers, vec!["gmail", "slack", ""]);

        // connected_providers / connected_connections are independently callable.
        assert_eq!(connected_providers(&rows).len(), 3);
        assert_eq!(connected_connections(&rows).len(), 4);
        assert!(connected_context(&[])["connectedConnections"].as_array().unwrap().is_empty());
    }

    #[test]
    fn connected_percent_reuses_connected_count_and_percent() {
        let rows = vec![
            json!({"state":"connected"}),
            json!({"state":"online"}),
            json!({"state":"offline"}),
            json!({"state":"connected"}),
        ];
        assert_eq!(connected_count(&rows), 2);
        assert_eq!(connected_percent(&rows), 50);
        assert_eq!(connected_percent(&[]), 0);
        assert_eq!(connected_percent(&[json!({"state":"connected"})]), 100);
    }
}
