//! `rosterViews`, `saveRosterView` and `deleteRosterView`: saved roster filters for this device, each with the
//! number of bots it matches right now.

use super::devices::Caller;
use crate::hub::{BotStatus, Hub};
use crate::store::RosterView;
use anyhow::{Context, Result};
use serde_json::{Value, json};

pub(super) const METHODS: &[&str] = &["rosterViews", "saveRosterView", "deleteRosterView"];

pub(super) fn call(hub: &Hub, caller: &Caller, method: &str, body: &Value) -> Result<Value> {
    let device = caller.device_key();
    let views = match method {
        "saveRosterView" => {
            let view: RosterView = serde_json::from_value(body["view"].clone()).context("view is required")?;
            hub.store.save_roster_view(device, view)?
        }
        "deleteRosterView" => {
            let id = body["id"].as_str().context("id is required")?;
            hub.store.delete_roster_view(device, id)?
        }
        _ => hub.store.roster_views(device)?,
    };
    let views: Vec<Value> = views
        .into_iter()
        .map(|view| {
            let count = count(hub, &view);
            let mut value = serde_json::to_value(&view).unwrap_or(Value::Null);
            value["count"] = count.into();
            value
        })
        .collect();
    Ok(json!({"views": views}))
}

/// How many visible bots this computer shows for `view`.
fn count(hub: &Hub, view: &RosterView) -> usize {
    if view.computer_id.as_deref().is_some_and(|id| id != hub.identity.computer_id()) {
        return 0;
    }
    let Ok(rows) = hub.store.bots() else { return 0 };
    rows.into_iter()
        .filter(|row| !row.deleted && !row.config.hidden)
        .filter(|row| {
            view.model.as_deref().is_none_or(|model| row.config.model.as_deref() == Some(model))
                && view.section.as_deref().is_none_or(|section| row.config.section.as_deref() == Some(section))
        })
        .filter(|row| {
            let runtime = hub.runtime(&row.config.id);
            match view.filter {
                crate::store::ViewFilter::All => true,
                crate::store::ViewFilter::Unread => hub.store.unread(&row.config.id, row.read_rev) > 0,
                crate::store::ViewFilter::Attention => {
                    matches!(runtime.status, BotStatus::NeedsInput | BotStatus::Error)
                }
                crate::store::ViewFilter::Working => runtime.status == BotStatus::Working,
                crate::store::ViewFilter::Pinned => row.config.pinned,
            }
        })
        .count()
}
