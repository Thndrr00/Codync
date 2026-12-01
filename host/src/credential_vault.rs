//! The credential vault's owner-facing view: references only, never values.
//!
//! `credentialVault` lists every encrypted record this computer holds and every connector field,
//! with the service it belongs to. `credentialRotate` replaces a value (or generates a new host
//! secret where Codync owns it), `credentialTest` decrypts and, for the providers this host knows,
//! asks the provider, and `credentialAudit` reads the security log's credential lines.
//!
//! Values never enter an answer. Connector values are references (`op://…` or the saved string) and
//! stay in the encrypted connector record; the vault metadata keeps only an update time and a short
//! fingerprint.

use crate::hub::Hub;
use crate::market;
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::sync::Arc;

const CONNECTORS: &str = "connectors";
const ONE_PASSWORD: &str = "credential.1password";
const OPEN_DESIGN_TOKEN: &str = "opendesign.token";
const WEBHOOK_SECRET: &str = "design.webhook.secret";

/// One reference a client can act on without receiving a value.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Target {
    Vault(String),
    Connector { id: String, field: String },
}

impl Target {
    fn parse(raw: &str) -> Result<Self> {
        if let Some(slot) = raw.strip_prefix("vault:") {
            ensure!(!slot.is_empty(), "a credential id is required");
            return Ok(Self::Vault(slot.to_owned()));
        }
        if let Some(rest) = raw.strip_prefix("connector:") {
            let (id, field) = rest.split_once(':').context("a connector credential names its connector and field")?;
            ensure!(!id.is_empty() && !field.is_empty(), "a connector credential names its connector and field");
            return Ok(Self::Connector { id: id.to_owned(), field: field.to_owned() });
        }
        bail!("unknown credential id")
    }

    fn id(&self) -> String {
        match self {
            Self::Vault(slot) => format!("vault:{slot}"),
            Self::Connector { id, field } => format!("connector:{id}:{field}"),
        }
    }
}

/// `credentialVault {}`: every reference; no value, path or ciphertext leaves the host.
pub fn list(store: &crate::store::Store) -> Result<Value> {
    let mut items = Vec::new();
    for slot in store.kv_prefix("") {
        if slot.starts_with("vault.") {
            continue;
        }
        let Some(raw) = store.kv_read(&slot)? else { continue };
        if !raw.starts_with("vault:v1:") {
            continue;
        }
        // Decrypting here is what proves the record is usable; its plaintext is dropped at once.
        let Some(value) = market::vault::read(store, &slot)? else { continue };
        if value.is_empty() {
            continue;
        }
        let (service, name) = service_of(&slot);
        let meta = meta(store, &slot);
        items.push(json!({
            "id": Target::Vault(slot.clone()).id(),
            "label": label_of(&slot),
            "service": service,
            "serviceName": name,
            "kind": "secret",
            "slot": slot,
            "updatedAt": meta["updatedAt"],
            "fingerprint": meta["fingerprint"],
            "rotatable": slot != CONNECTORS,
            "requiresValue": !host_generated(&slot),
            "testable": true,
        }));
    }
    for connector in market::connectors(store)? {
        let fields: Vec<String> = if connector.command.is_some() {
            connector.env.keys().cloned().collect()
        } else {
            connector.headers.keys().cloned().collect()
        };
        let meta = meta(store, CONNECTORS);
        for field in fields {
            items.push(json!({
                "id": Target::Connector { id: connector.id.clone(), field: field.clone() }.id(),
                "label": field,
                "service": "connectors",
                "serviceName": connector.name,
                "kind": "connector",
                "slot": CONNECTORS,
                "connectorId": connector.id,
                "field": field,
                "updatedAt": meta["updatedAt"],
                "fingerprint": Value::Null,
                "rotatable": true,
                "requiresValue": true,
                "testable": true,
            }));
        }
    }
    items.sort_by(|a, b| {
        (a["serviceName"].as_str(), a["label"].as_str()).cmp(&(b["serviceName"].as_str(), b["label"].as_str()))
    });
    Ok(json!({"items": items, "count": items.len()}))
}

/// `credentialRotate {id, value?}`: a new provider value, or a fresh secret for a slot Codync owns.
pub async fn rotate(hub: &Arc<Hub>, id: &str, value: Option<&str>) -> Result<Value> {
    let target = Target::parse(id)?;
    match target {
        Target::Connector { id: connector, field } => {
            let value = value
                .map(str::trim)
                .filter(|value| !value.is_empty() && value.len() <= 64 * 1024)
                .context("Paste the connector's new credential value.")?;
            market::update_connectors(&hub.store, |all| {
                let found = all.iter_mut().find(|item| item.id == connector).context("Unknown connector")?;
                let values = if found.command.is_some() { &mut found.env } else { &mut found.headers };
                ensure!(values.contains_key(&field), "Unknown credential field");
                values.insert(field.clone(), value.to_owned());
                Ok(())
            })?;
            refresh_bots(hub, &connector)?;
        }
        Target::Vault(slot) => {
            ensure!(slot != CONNECTORS, "Rotate a connector's field instead of its settings record.");
            ensure!(
                host_generated(&slot) || market::vault::read(&hub.store, &slot)?.is_some(),
                "That credential isn't saved on this computer."
            );
            let given = value.map(str::trim).filter(|value| !value.is_empty() && value.len() <= 64 * 1024);
            let next = match (given, host_generated(&slot)) {
                (Some(value), _) => value.to_owned(),
                (None, true) => random_secret(),
                (None, false) => bail!("Paste the provider's new value to rotate {}.", label_of(&slot)),
            };
            market::vault::write(&hub.store, &slot, &next)?;
            if slot == OPEN_DESIGN_TOKEN {
                // The daemon reads its bearer token at launch; a rotated token applies on the next start.
                let running = hub.opendesign.state()["state"] == "running";
                if running {
                    hub.opendesign.stop(&hub.store).await;
                    if hub.opendesign.enabled() {
                        hub.opendesign.start(hub);
                    }
                }
            }
        }
    }
    list(&hub.store)
}

/// `credentialTest {id}`: decrypts the record and asks the service when this host knows how.
pub async fn test(hub: &Arc<Hub>, id: &str) -> Result<Value> {
    let target = Target::parse(id)?;
    let (message, tool_count) = match &target {
        Target::Connector { id: connector, .. } => {
            let answer = market::verify::verify(&hub.store, connector, hub.port).await?;
            ("The connector answered.", answer["toolCount"].as_u64())
        }
        Target::Vault(slot) => {
            let value = market::vault::read(&hub.store, slot)?
                .filter(|value| !value.is_empty())
                .context("This credential is empty; replace it first.")?;
            (probe(hub, slot, &value).await?, None)
        }
    };
    Ok(json!({"ok": true, "message": message, "toolCount": tool_count, "testedAt": crate::store::now_ms()}))
}

/// `credentialAudit {}`: the credential lines of the local security log, newest first.
pub fn audit(hub: &Hub) -> Value {
    let lines: Vec<Value> = crate::audit::list(hub)["lines"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .filter(|line| line["action"].as_str().is_some_and(|action| action.to_ascii_lowercase().contains("credential")))
        .collect();
    json!({"lines": lines})
}

fn refresh_bots(hub: &Hub, connector: &str) -> Result<()> {
    for row in hub.store.bots()? {
        if !row.deleted && !row.config.is_group() && row.config.connectors.iter().any(|id| id == connector) {
            hub.send_cmd(&row.config.id, crate::agent::bot::Cmd::RefreshTools)?;
        }
    }
    Ok(())
}

/// The provider check for slots this host knows; every other record only has to decrypt.
async fn probe(hub: &Hub, slot: &str, value: &str) -> Result<String> {
    match slot {
        OPEN_DESIGN_TOKEN => {
            let state = hub.opendesign.state();
            let Some(base) = state["url"].as_str() else {
                bail!("OpenDesign isn't running, so its token can't be checked right now.");
            };
            let response = crate::http()
                .get(format!("{base}/api/health"))
                .bearer_auth(value)
                .timeout(std::time::Duration::from_secs(8))
                .send()
                .await
                .context("asking OpenDesign")?;
            ensure!(response.status().is_success(), "OpenDesign rejected the token.");
            Ok("OpenDesign accepted the token.")
        }
        "linear.key" => {
            let response = crate::http()
                .post("https://api.linear.app/graphql")
                .header("authorization", value)
                .json(&json!({"query": "{ viewer { name } }"}))
                .timeout(std::time::Duration::from_secs(15))
                .send()
                .await
                .context("asking Linear")?;
            ensure!(response.status().is_success(), "Linear rejected the key.");
            Ok("Linear accepted the key.")
        }
        "notion.key" => {
            let response = crate::http()
                .get("https://api.notion.com/v1/users/me")
                .bearer_auth(value)
                .header("notion-version", "2022-06-28")
                .timeout(std::time::Duration::from_secs(15))
                .send()
                .await
                .context("asking Notion")?;
            ensure!(response.status().is_success(), "Notion rejected the key.");
            Ok("Notion accepted the key.")
        }
        "figma.key" => {
            let response = crate::http()
                .get("https://api.figma.com/v1/me")
                .header("x-figma-token", value)
                .timeout(std::time::Duration::from_secs(15))
                .send()
                .await
                .context("asking Figma")?;
            ensure!(response.status().is_success(), "Figma rejected the key.");
            Ok("Figma accepted the key.")
        }
        _ => Ok("The encrypted record opens."),
    }
}

fn meta(store: &crate::store::Store, slot: &str) -> Value {
    store
        .kv_get(&format!("vault.meta.{slot}"))
        .and_then(|raw| serde_json::from_str::<Value>(&raw).ok())
        .unwrap_or_else(|| json!({"updatedAt": null, "fingerprint": null}))
}

/// Codync keeps these itself, so it can make a new one without asking the person for a value.
fn host_generated(slot: &str) -> bool {
    matches!(slot, OPEN_DESIGN_TOKEN | WEBHOOK_SECRET | "enterprise.scim.token")
}

fn random_secret() -> String {
    format!("{}{}", uuid::Uuid::new_v4().simple(), uuid::Uuid::new_v4().simple())
}

fn service_of(slot: &str) -> (&'static str, &'static str) {
    if slot == CONNECTORS {
        ("connectors", "Connectors")
    } else if slot == ONE_PASSWORD {
        ("onePassword", "1Password")
    } else if slot.starts_with("n8n.") {
        ("n8n", "n8n")
    } else if slot.starts_with("opendesign.") {
        ("opendesign", "OpenDesign")
    } else if slot.starts_with("comfyui.") {
        ("comfyui", "ComfyUI")
    } else if slot.starts_with("design.webhook.") {
        ("designWebhooks", "Design webhooks")
    } else if slot.starts_with("linear.") {
        ("linear", "Linear")
    } else if slot.starts_with("notion.") {
        ("notion", "Notion")
    } else if slot.starts_with("figma.") {
        ("figma", "Figma")
    } else if slot.starts_with("github.") {
        ("github", "GitHub")
    } else if slot.starts_with("discord.") {
        ("discord", "Discord")
    } else if slot.starts_with("slack.") {
        ("slack", "Slack")
    } else if slot.starts_with("telegram.") {
        ("telegram", "Telegram")
    } else if slot.starts_with("voice.") {
        ("voice", "Voice chat")
    } else if slot.starts_with("image.") {
        ("image", "Image generation")
    } else if slot.starts_with("audio.") {
        ("audio", "Audio generation")
    } else if slot.starts_with("research.") {
        ("research", "Research")
    } else if slot.starts_with("composio.") {
        ("composio", "Composio")
    } else if slot.starts_with("enterprise.") {
        ("enterprise", "Company sign-in")
    } else {
        ("other", "Other credentials")
    }
}

fn label_of(slot: &str) -> String {
    match slot {
        CONNECTORS => "Connector settings".into(),
        OPEN_DESIGN_TOKEN => "Daemon token".into(),
        WEBHOOK_SECRET => "Webhook signing secret".into(),
        ONE_PASSWORD => "Service account token".into(),
        "n8n.owner.password" => "Owner password".into(),
        "n8n.mcpApiKey" => "MCP API key".into(),
        "linear.key" | "notion.key" | "figma.key" => "API key".into(),
        other => {
            let last = other.rsplit('.').next().unwrap_or(other).replace(['_', '-'], " ");
            let mut chars = last.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => "Credential".into(),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::Store;

    fn store() -> Store {
        let dir = std::env::temp_dir().join(format!("codync-vault-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).expect("dir");
        let store = Store::open(&dir.join("codync.db")).expect("store");
        market::vault::write(&store, "linear.key", "lin_api_secret").expect("write");
        store
    }

    #[test]
    fn a_reference_is_listed_without_its_value() {
        let store = store();
        let answer = list(&store).expect("list");
        let text = answer.to_string();
        assert!(!text.contains("lin_api_secret"), "a value never leaves the vault");
        let item = answer["items"]
            .as_array()
            .expect("items")
            .iter()
            .find(|item| item["slot"] == "linear.key")
            .expect("reference");
        assert_eq!(item["service"], "linear");
        assert_eq!(item["serviceName"], "Linear");
        assert_eq!(item["requiresValue"], true);
        assert_eq!(item["rotatable"], true);
    }

    #[test]
    fn a_connector_field_is_a_reference_to_its_connector() {
        let store = store();
        let connector: market::Connector =
            serde_json::from_value(json!({"id": "gh", "name": "GitHub", "command": "npx", "env": {"TOKEN": "secret"}}))
                .expect("connector");
        market::save_connectors(&store, &[connector]).expect("save");
        let answer = list(&store).expect("list");
        let item = answer["items"]
            .as_array()
            .expect("items")
            .iter()
            .find(|item| item["id"] == "connector:gh:TOKEN")
            .expect("field");
        assert_eq!(item["serviceName"], "GitHub");
        assert_eq!(item["field"], "TOKEN");
        assert!(!answer.to_string().contains("\"secret\""));
    }

    #[test]
    fn targets_round_trip_and_refuse_unknown_shapes() {
        assert_eq!(Target::parse("vault:linear.key").expect("vault"), Target::Vault("linear.key".into()));
        assert_eq!(
            Target::parse("connector:gh:TOKEN").expect("connector"),
            Target::Connector { id: "gh".into(), field: "TOKEN".into() }
        );
        assert!(Target::parse("gh").is_err());
        assert!(Target::parse("connector:gh").is_err());
    }

    #[test]
    fn codync_owned_secrets_rotate_without_a_value() {
        assert!(host_generated(OPEN_DESIGN_TOKEN));
        assert!(host_generated(WEBHOOK_SECRET));
        assert!(!host_generated("linear.key"));
    }

    #[test]
    fn labels_and_services_are_readable() {
        assert_eq!(label_of("linear.key"), "API key");
        assert_eq!(label_of("image.provider.key"), "Key");
        assert_eq!(service_of("design.webhook.secret"), ("designWebhooks", "Design webhooks"));
    }
}
