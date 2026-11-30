//! `securityCenter` / `revokeSecurityDevice`: the devices that can reach this computer, their
//! keys, scopes and last access, and the recorded security activity. Every client may read it; a
//! phone may revoke only itself, and only this computer revokes another device.
use super::devices::{Caller, Forbidden};
use crate::{
    LockExt,
    hub::Hub,
    store::{DeviceSource, now_ms},
};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::sync::Arc;

/// The inventory for one caller: `canRevoke` and `isCurrent` are worked out for that caller.
pub(super) fn overview(hub: &Hub, caller: &Caller) -> Result<Value> {
    let now = now_ms();
    // Copy the connected keys so the lock is not held across the database reads below.
    let connected: std::collections::HashSet<String> = hub.connected.locked().keys().cloned().collect();
    let local = matches!(caller, Caller::Local);
    let devices = hub
        .store
        .devices()?
        .into_iter()
        .map(|device| {
            let mut alerts = Vec::new();
            if device.created_at > now - 24 * 60 * 60 * 1000 {
                alerts.push("New access in the last 24 hours; check that you recognize this device.");
            }
            if device.source == DeviceSource::Account && device.lease_until.is_none_or(|until| until <= now) {
                alerts.push("Account access has expired; the cloud must renew it before this device can connect.");
            }
            if device.last_seen_at.unwrap_or(device.created_at) < now - 90 * 24 * 60 * 60 * 1000 {
                alerts.push("Not seen for 90 days; revoke access if this device is no longer yours.");
            }
            json!({"key": device.key, "name": device.name, "platform": device.platform,
            "source": device.source, "scopes": device.scopes, "createdAt": device.created_at,
            "lastSeenAt": device.last_seen_at, "leaseUntil": device.lease_until,
            "connected": connected.contains(&device.key), "isCurrent": device.key == caller.device_key(),
            "canRevoke": local || device.key == caller.device_key(), "alerts": alerts})
        })
        .collect::<Vec<_>>();
    let activity = crate::audit::list(hub)["lines"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|line| json!({"at": line["at"], "action": line["action"]}))
        .collect::<Vec<_>>();
    Ok(json!({"signKey": hub.identity.sign_pub_b64(), "boxKey": hub.identity.box_pub_b64(),
        "devices": devices, "activity": activity,
        "revocationNotice": "Revoking disconnects the device immediately. Only this computer can revoke another device.",
        "activityNotice": "Recorded security decisions only; this is not a complete login history or intrusion detector."}))
}

/// Revokes a device (and its cloud grant), after checking the caller may.
pub(super) fn revoke(hub: &Arc<Hub>, caller: &Caller, body: &Value) -> Result<Value> {
    let key = body["key"].as_str().context("Choose a device to revoke.")?;
    if !matches!(caller, Caller::Local) && key != caller.device_key() {
        return Err(Forbidden.into());
    }
    ensure!(hub.store.device(key).is_some(), "This device no longer has access.");
    super::remote::revoke(hub, key)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        remote::identity::Identity,
        store::{Device, Scope, Store},
    };
    fn fixture() -> (std::path::PathBuf, Arc<Hub>, Caller) {
        let dir = std::env::temp_dir().join(format!("codync-security-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let hub = Hub::new(
            Store::open(&dir.join("test.db")).unwrap(),
            "test".into(),
            Identity::load_or_create(&dir).unwrap(),
            "token".into(),
            0,
        );
        let device = Device {
            key: "phone".into(),
            name: "Phone".into(),
            platform: "ios".into(),
            source: DeviceSource::Local,
            grant_id: None,
            scopes: vec![Scope::Control],
            lease_until: None,
            created_at: now_ms(),
            last_seen_at: None,
            account: Some("private-account".into()),
        };
        hub.store.put_device(&device).unwrap();
        hub.store.put_device(&Device { key: "peer".into(), ..device }).unwrap();
        (dir, hub, Caller::Device { key: "phone".into(), scopes: vec![Scope::Control] })
    }
    #[test]
    fn a_phone_sees_public_keys_and_only_its_own_revoke_action() {
        let (dir, hub, caller) = fixture();
        let report = overview(&hub, &caller).unwrap();
        let rows = report["devices"].as_array().unwrap();
        let row = |key: &str| rows.iter().find(|row| row["key"] == key).unwrap();
        assert_eq!(row("phone")["canRevoke"], true);
        assert_eq!(row("phone")["isCurrent"], true);
        assert_eq!(row("peer")["canRevoke"], false);
        assert_eq!(row("phone")["alerts"].as_array().unwrap().len(), 1);
        assert!(!report.to_string().contains("private-account"));
        assert_eq!(report["signKey"], hub.identity.sign_pub_b64());
        assert!(revoke(&hub, &caller, &json!({"key": "peer"})).is_err());
        assert!(hub.store.device("peer").is_some());
        drop(hub);
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn local_revocation_removes_device_and_notification_tickets() {
        let (dir, hub, _) = fixture();
        hub.store.add_push_ticket("ticket", "peer", None, None, "Peer").unwrap();
        hub.store.add_activity_ticket("activity", "bot", "peer").unwrap();
        revoke(&hub, &Caller::Local, &json!({"key": "peer"})).unwrap();
        assert!(hub.store.device("peer").is_none());
        assert!(hub.store.push_tickets().is_empty());
        assert!(hub.store.activity_tickets("bot").is_empty());
        drop(hub);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
