//! Saved roster views: a named filter (unread, attention, working, model, section or computer), kept for one
//! authenticated device. The host stores them so every surface of that device shows the same views and badge.

use super::{OptionalExtension, Store};
use crate::LockExt;
use anyhow::{Result, ensure};
use rusqlite::params;
use serde::{Deserialize, Serialize};

const LIMIT: usize = 20;

/// The status filters the roster already offers (wire values `all`, `unread`, `attention`, `working`, `pinned`).
#[derive(Clone, Copy, Default, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ViewFilter {
    #[default]
    All,
    Unread,
    Attention,
    Working,
    Pinned,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RosterView {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub filter: ViewFilter,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub section: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub computer_id: Option<String>,
}

fn key(device: &str) -> String {
    format!("roster-views.v1:{device}")
}

impl Store {
    pub fn roster_views(&self, device: &str) -> Result<Vec<RosterView>> {
        let value = self.kv_read(&key(device))?;
        match value {
            Some(value) => Ok(serde_json::from_str(&value)?),
            None => Ok(Vec::new()),
        }
    }

    /// Adds or replaces one view by id. One lock covers read, validation and write.
    pub fn save_roster_view(&self, device: &str, mut view: RosterView) -> Result<Vec<RosterView>> {
        let k = key(device);
        let c = self.db.locked();
        let raw: Option<String> = c.query_row("SELECT v FROM kv WHERE k = ?1", [&k], |row| row.get(0)).optional()?;
        let mut views: Vec<RosterView> = match raw {
            Some(raw) => serde_json::from_str(&raw)?,
            None => Vec::new(),
        };
        view.name = view.name.trim().to_owned();
        ensure!(!view.name.is_empty() && view.name.chars().count() <= 40, "name the view in 1–40 characters");
        view.id = if view.id.trim().is_empty() { uuid::Uuid::new_v4().to_string() } else { view.id.trim().to_owned() };
        let position = views.iter().position(|saved| saved.id == view.id);
        if let Some(position) = position {
            views[position] = view;
        } else {
            ensure!(views.len() < LIMIT, "You can save up to {LIMIT} views. Remove one before saving another.");
            views.insert(0, view);
        }
        c.execute(
            "INSERT INTO kv(k,v) VALUES(?1,?2) ON CONFLICT(k) DO UPDATE SET v = excluded.v",
            params![k, serde_json::to_string(&views)?],
        )?;
        Ok(views)
    }

    pub fn delete_roster_view(&self, device: &str, id: &str) -> Result<Vec<RosterView>> {
        let k = key(device);
        let c = self.db.locked();
        let raw: Option<String> = c.query_row("SELECT v FROM kv WHERE k = ?1", [&k], |row| row.get(0)).optional()?;
        let mut views: Vec<RosterView> = match raw {
            Some(raw) => serde_json::from_str(&raw)?,
            None => Vec::new(),
        };
        views.retain(|view| view.id != id);
        c.execute(
            "INSERT INTO kv(k,v) VALUES(?1,?2) ON CONFLICT(k) DO UPDATE SET v = excluded.v",
            params![k, serde_json::to_string(&views)?],
        )?;
        Ok(views)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view(name: &str) -> RosterView {
        RosterView {
            id: String::new(),
            name: name.into(),
            filter: ViewFilter::Attention,
            model: Some("opus".into()),
            section: None,
            computer_id: None,
        }
    }

    #[test]
    fn views_are_private_to_one_device_and_replace_by_id() {
        let store = Store::open(std::path::Path::new(":memory:")).unwrap();
        let saved = store.save_roster_view("phone", view("Needs me")).unwrap();
        assert_eq!(saved.len(), 1);
        assert!(!saved[0].id.is_empty());
        assert!(store.roster_views("desktop").unwrap().is_empty());
        let mut changed = saved[0].clone();
        changed.name = "Needs me now".into();
        assert_eq!(store.save_roster_view("phone", changed).unwrap()[0].name, "Needs me now");
        assert_eq!(store.roster_views("phone").unwrap().len(), 1);
        assert!(store.save_roster_view("phone", view(" ")).is_err());
        assert!(store.delete_roster_view("phone", &saved[0].id).unwrap().is_empty());
    }

    #[test]
    fn corrupt_views_are_not_overwritten() {
        let store = Store::open(std::path::Path::new(":memory:")).unwrap();
        store.kv_set(&key("phone"), "broken").unwrap();
        assert!(store.roster_views("phone").is_err());
        assert!(store.save_roster_view("phone", view("Mine")).is_err());
        assert_eq!(store.kv_read(&key("phone")).unwrap().as_deref(), Some("broken"));
    }

    #[test]
    fn the_same_client_id_saved_on_every_computer_is_one_row_whose_delete_reaches_all() {
        // Two computers, one device (the client sends the same view id to both). Each keeps its own copy, so a
        // merge by id shows one row, and the delete removes the id everywhere.
        let id = "3f2b9e1a-0000-4000-8000-000000000001";
        let mut saved = view("Reviewers");
        saved.id = id.to_owned();
        let mac = Store::open(std::path::Path::new(":memory:")).unwrap();
        let linux = Store::open(std::path::Path::new(":memory:")).unwrap();
        assert_eq!(mac.save_roster_view("phone", saved.clone()).unwrap()[0].id, id);
        assert_eq!(linux.save_roster_view("phone", saved).unwrap()[0].id, id);
        assert_eq!(mac.roster_views("phone").unwrap().len(), 1);
        assert_eq!(linux.roster_views("phone").unwrap().len(), 1);

        // A retry that arrives twice (the id is the same) updates the row instead of adding a second.
        let mut renamed = view("Reviewers now");
        renamed.id = id.to_owned();
        assert_eq!(mac.save_roster_view("phone", renamed).unwrap().len(), 1, "the same id replaces, never adds");
        // The delete takes it from every computer; a computer without it is a harmless no-op.
        assert!(mac.delete_roster_view("phone", id).unwrap().is_empty());
        assert!(linux.delete_roster_view("phone", id).unwrap().is_empty());
        assert!(mac.delete_roster_view("phone", id).unwrap().is_empty(), "already gone: nothing to remove");
        // The other device keeps its own copy: views are per device.
        let mut kept = view("Mine");
        kept.id = "3f2b9e1a-0000-4000-8000-000000000002".into();
        linux.save_roster_view("desktop", kept).unwrap();
        assert_eq!(linux.roster_views("desktop").unwrap().len(), 1);
        assert!(mac.roster_views("desktop").unwrap().is_empty());
    }
}
