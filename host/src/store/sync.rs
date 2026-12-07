//! State shared by every device of the same person: the composer draft, the reading
//! position, the receipts of operations replayed after being offline, and the
//! notification rules. One row per chat (or one document for the rules) in `kv`, so a
//! client that connects after another device wrote sees the same JSON.

use super::{Store, now_ms};
use crate::LockExt;
use anyhow::{Result, ensure};
use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// The most receipts kept per device; the oldest a reconnecting client could still ask
/// about are the first to go.
const MAX_RECEIPTS: usize = 50;
/// The most alerts a digest holds before it is sent early.
pub const MAX_DIGEST_ITEMS: usize = 50;

/// A chat's state as every device sees it. `draft_rev` is optimistic concurrency for
/// the draft only: reading positions are last-writer-wins because scrolling is not
/// destructive.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SyncedChat {
    pub bot_id: String,
    #[serde(default)]
    pub draft: String,
    #[serde(default)]
    pub draft_rev: i64,
    #[serde(default)]
    pub draft_at: i64,
    #[serde(default)]
    pub draft_device: String,
    #[serde(default)]
    pub last_read_seq: i64,
    /// `{"entryId": "...", "offset": 0.0}` or null. Clients own the shape; the host
    /// only keeps it, so a scroll anchor added by a newer client round-trips.
    #[serde(default)]
    pub scroll_anchor: Value,
    #[serde(default)]
    pub read_at: i64,
}

/// The result of a draft write: `saved` is false when another device wrote a newer
/// draft than the caller had based its edit on.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DraftSave {
    pub saved: bool,
    pub chat: SyncedChat,
}

/// One operation a client replayed after reconnecting, and what the host found.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct OfflineReceipt {
    pub id: String,
    pub kind: String,
    pub bot_id: String,
    /// `applied`, `pending` or `conflict`.
    pub status: String,
    #[serde(default)]
    pub detail: String,
    #[serde(default)]
    pub result: Value,
    pub at: i64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct NotificationRule {
    pub id: String,
    /// null applies the rule to every bot.
    #[serde(default)]
    pub bot_id: Option<String>,
    /// `done`, `needsInput`, `failed`, `paused` or `all`.
    #[serde(default)]
    pub event: String,
    /// `push`, `inApp` or `off`.
    #[serde(default)]
    pub channel: String,
    /// Minutes from midnight in the settings' time zone. Both null use the global
    /// quiet hours; equal values mean no window.
    #[serde(default)]
    pub quiet_start: Option<u32>,
    #[serde(default)]
    pub quiet_end: Option<u32>,
    #[serde(default = "enabled_default")]
    pub enabled: bool,
}

fn enabled_default() -> bool {
    true
}

/// One device's own adjustment of the shared rules. It lives in the same document the
/// computer owns, so a phone that goes quiet keeps doing so after a relaunch, every
/// client shows the same choice, and the host applies it before sealing a push.
///
/// Empty `channel` and `digest` keep the shared value; both quiet ends null use the
/// shared window. `off` silences that device; `inApp` keeps its alerts out of the
/// system notification but still in its own app.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DeviceRuleOverride {
    /// The device key push tickets are bound to (`local` for this computer).
    pub device: String,
    /// What the person last called it, so a phone that is gone still lists a name.
    #[serde(default)]
    pub name: String,
    /// `push`, `inApp`, `off`, or empty to keep the shared rules' channel.
    #[serde(default)]
    pub channel: String,
    /// Minutes from midnight in the shared time zone. Both null use the shared window.
    #[serde(default)]
    pub quiet_start: Option<u32>,
    #[serde(default)]
    pub quiet_end: Option<u32>,
    /// `off`, `daily`, or empty to keep the shared digest.
    #[serde(default)]
    pub digest: String,
}

/// The most devices with their own override; a computer has far fewer phones.
pub const MAX_DEVICE_RULES: usize = 16;

/// What the person chose for every alert: a daily digest replaces individual pushes
/// while quiet hours are on.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct NotificationSettings {
    /// IANA name, such as `Europe/Madrid`. Empty uses the computer's own zone.
    #[serde(default)]
    pub timezone: String,
    /// Minutes from midnight; null turns quiet hours off.
    #[serde(default)]
    pub quiet_start: Option<u32>,
    #[serde(default)]
    pub quiet_end: Option<u32>,
    /// `off` or `daily`.
    #[serde(default = "digest_default")]
    pub digest: String,
    /// The local hour the daily digest is sent, when one is due.
    #[serde(default = "digest_hour_default")]
    pub digest_hour: u32,
    #[serde(default)]
    pub rules: Vec<NotificationRule>,
    /// A device's own channel, window and digest, which win over the shared ones for
    /// that device's alerts only.
    #[serde(default)]
    pub device_rules: Vec<DeviceRuleOverride>,
}

fn digest_default() -> String {
    "off".into()
}

fn digest_hour_default() -> u32 {
    9
}

impl Default for NotificationSettings {
    fn default() -> Self {
        Self {
            timezone: String::new(),
            quiet_start: None,
            quiet_end: None,
            digest: digest_default(),
            digest_hour: digest_hour_default(),
            rules: Vec::new(),
            device_rules: Vec::new(),
        }
    }
}

impl NotificationSettings {
    /// This device's override, if it has one.
    pub fn device_rule(&self, device: &str) -> Option<&DeviceRuleOverride> {
        self.device_rules.iter().find(|rule| rule.device == device)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DigestItem {
    pub bot_id: String,
    pub bot_name: String,
    pub kind: String,
    pub title: String,
    pub body: String,
    #[serde(default)]
    pub from: Option<String>,
    pub at: i64,
}

fn chat_key(bot: &str) -> String {
    format!("sync.chat.v1:{bot}")
}

fn rules_key() -> &'static str {
    "sync.notifications.v1"
}

fn receipts_key(device: &str) -> String {
    format!("offline.receipts.v1:{device}")
}

impl Store {
    pub fn synced_chat(&self, bot: &str) -> Result<Option<SyncedChat>> {
        let Some(value) = self.kv_read(&chat_key(bot))? else { return Ok(None) };
        Ok(Some(serde_json::from_str(&value)?))
    }

    /// Every chat with a draft, a reading position or both, newest change first.
    pub fn synced_chats(&self) -> Result<Vec<SyncedChat>> {
        let mut chats = Vec::new();
        for key in self.kv_prefix("sync.chat.v1:") {
            if let Some(value) = self.kv_read(&key)? {
                let mut chat: SyncedChat = serde_json::from_str(&value)?;
                if chat.bot_id.is_empty() {
                    chat.bot_id = key.trim_start_matches("sync.chat.v1:").to_owned();
                }
                chats.push(chat);
            }
        }
        chats.sort_by_key(|chat| std::cmp::Reverse(chat.draft_at.max(chat.read_at)));
        Ok(chats)
    }

    /// Saves a draft if `base_rev` is still the saved draft's revision. Sending with
    /// `base_rev: None` forces the write (choosing "keep mine" after a conflict).
    pub fn save_synced_draft(&self, device: &str, bot: &str, draft: &str, base_rev: Option<i64>) -> Result<DraftSave> {
        ensure!(!bot.is_empty(), "botId is required");
        ensure!(draft.chars().count() <= 32_000, "a draft is at most 32,000 characters");
        let key = chat_key(bot);
        let c = self.db.locked();
        let existing: Option<String> =
            c.query_row("SELECT v FROM kv WHERE k = ?1", [&key], |row| row.get(0)).optional()?;
        let mut chat = match existing {
            Some(value) => serde_json::from_str::<SyncedChat>(&value)?,
            None => SyncedChat { bot_id: bot.to_owned(), ..SyncedChat::default() },
        };
        if chat.draft == draft && (chat.draft_at > 0 || draft.is_empty()) {
            // A repeated save from a retry: answer success without moving the revision.
            return Ok(DraftSave { saved: true, chat });
        }
        if let Some(base_rev) = base_rev
            && base_rev != chat.draft_rev
        {
            return Ok(DraftSave { saved: false, chat });
        }
        chat.bot_id = bot.to_owned();
        chat.draft = draft.to_owned();
        chat.draft_rev += 1;
        chat.draft_at = now_ms();
        chat.draft_device = device.to_owned();
        c.execute(
            "INSERT INTO kv(k,v) VALUES(?1,?2) ON CONFLICT(k) DO UPDATE SET v = excluded.v",
            params![key, serde_json::to_string(&chat)?],
        )?;
        Ok(DraftSave { saved: true, chat })
    }

    /// Keeps the newest reading position. The last-read message only moves forward (an
    /// older device must not make the chat unread again), while the scroll anchor follows
    /// the device that read most recently.
    pub fn save_reading_position(&self, bot: &str, seq: i64, anchor: &Value) -> Result<SyncedChat> {
        ensure!(!bot.is_empty(), "botId is required");
        ensure!(seq >= 0, "seq must be a message sequence");
        let key = chat_key(bot);
        let c = self.db.locked();
        let existing: Option<String> =
            c.query_row("SELECT v FROM kv WHERE k = ?1", [&key], |row| row.get(0)).optional()?;
        let mut chat = match existing {
            Some(value) => serde_json::from_str::<SyncedChat>(&value)?,
            None => SyncedChat { bot_id: bot.to_owned(), ..SyncedChat::default() },
        };
        chat.bot_id = bot.to_owned();
        chat.last_read_seq = chat.last_read_seq.max(seq);
        if anchor.is_object() || anchor.is_null() {
            chat.scroll_anchor = anchor.clone();
        }
        chat.read_at = now_ms();
        c.execute(
            "INSERT INTO kv(k,v) VALUES(?1,?2) ON CONFLICT(k) DO UPDATE SET v = excluded.v",
            params![key, serde_json::to_string(&chat)?],
        )?;
        Ok(chat)
    }

    /// A chat deleted on this computer has nothing left to sync.
    pub fn forget_synced_chat(&self, bot: &str) -> Result<()> {
        let c = self.db.locked();
        c.execute("DELETE FROM kv WHERE k = ?1", [chat_key(bot)])?;
        Ok(())
    }

    pub fn offline_receipts(&self, device: &str) -> Result<Vec<OfflineReceipt>> {
        let Some(value) = self.kv_read(&receipts_key(device))? else { return Ok(Vec::new()) };
        Ok(serde_json::from_str(&value)?)
    }

    /// Appends receipts, newest first, replacing a receipt with the same operation id so
    /// a retried reconcile reports its latest outcome. A device only sees its own.
    pub fn record_offline_receipts(&self, device: &str, mut receipts: Vec<OfflineReceipt>) -> Result<()> {
        if receipts.is_empty() {
            return Ok(());
        }
        let key = receipts_key(device);
        let c = self.db.locked();
        let existing: Option<String> =
            c.query_row("SELECT v FROM kv WHERE k = ?1", [&key], |row| row.get(0)).optional()?;
        let mut all: Vec<OfflineReceipt> = match existing {
            Some(value) => serde_json::from_str(&value)?,
            None => Vec::new(),
        };
        for receipt in receipts.drain(..) {
            all.retain(|saved| saved.id != receipt.id);
            all.insert(0, receipt);
        }
        all.truncate(MAX_RECEIPTS);
        c.execute(
            "INSERT INTO kv(k,v) VALUES(?1,?2) ON CONFLICT(k) DO UPDATE SET v = excluded.v",
            params![key, serde_json::to_string(&all)?],
        )?;
        Ok(())
    }

    pub fn clear_offline_receipts(&self, device: &str) -> Result<()> {
        let c = self.db.locked();
        c.execute("DELETE FROM kv WHERE k = ?1", [receipts_key(device)])?;
        Ok(())
    }

    pub fn notification_settings(&self) -> Result<NotificationSettings> {
        let Some(value) = self.kv_read(rules_key())? else { return Ok(NotificationSettings::default()) };
        Ok(serde_json::from_str(&value)?)
    }

    /// Whole-document replacement: the settings sheet edits and saves them together, so
    /// one revision cannot overlap another.
    pub fn save_notification_settings(&self, settings: &NotificationSettings) -> Result<()> {
        ensure!(settings.rules.len() <= 100, "at most 100 notification rules");
        ensure!(matches!(settings.digest.as_str(), "off" | "daily"), "digest must be off or daily");
        ensure!(settings.digest_hour < 24, "digestHour must be an hour");
        for rule in &settings.rules {
            ensure!(!rule.id.is_empty(), "every notification rule needs an id");
            ensure!(
                matches!(rule.event.as_str(), "done" | "needsInput" | "failed" | "paused" | "all"),
                "unknown notification event"
            );
            ensure!(matches!(rule.channel.as_str(), "push" | "inApp" | "off"), "unknown notification channel");
            for minute in [rule.quiet_start, rule.quiet_end].into_iter().flatten() {
                ensure!(minute < 24 * 60, "quiet hours are minutes from midnight");
            }
        }
        for minute in [settings.quiet_start, settings.quiet_end].into_iter().flatten() {
            ensure!(minute < 24 * 60, "quiet hours are minutes from midnight");
        }
        ensure!(settings.device_rules.len() <= MAX_DEVICE_RULES, "at most {MAX_DEVICE_RULES} device overrides");
        for rule in &settings.device_rules {
            ensure!(!rule.device.is_empty(), "every device override names a device");
            ensure!(
                matches!(rule.channel.as_str(), "" | "push" | "inApp" | "off"),
                "unknown device notification channel"
            );
            ensure!(
                matches!(rule.digest.as_str(), "" | "off" | "daily"),
                "a device's digest must be off, daily or empty"
            );
            for minute in [rule.quiet_start, rule.quiet_end].into_iter().flatten() {
                ensure!(minute < 24 * 60, "quiet hours are minutes from midnight");
            }
        }
        self.kv_set(rules_key(), &serde_json::to_string(settings)?)
    }

    pub fn digest_items(&self) -> Result<Vec<DigestItem>> {
        let Some(value) = self.kv_read("sync.digest.v1")? else { return Ok(Vec::new()) };
        Ok(serde_json::from_str(&value)?)
    }

    /// Adds to the daily digest. At the cap the oldest are dropped: a summary is a
    /// summary, and one bot's long turn must not grow it without bound.
    pub fn queue_digest(&self, item: DigestItem) -> Result<usize> {
        let c = self.db.locked();
        let existing: Option<String> =
            c.query_row("SELECT v FROM kv WHERE k = 'sync.digest.v1'", [], |row| row.get(0)).optional()?;
        let mut items: Vec<DigestItem> = match existing {
            Some(value) => serde_json::from_str(&value)?,
            None => Vec::new(),
        };
        items.push(item);
        if items.len() > MAX_DIGEST_ITEMS {
            let drop = items.len() - MAX_DIGEST_ITEMS;
            items.drain(..drop);
        }
        c.execute(
            "INSERT INTO kv(k,v) VALUES('sync.digest.v1',?1) ON CONFLICT(k) DO UPDATE SET v = excluded.v",
            [serde_json::to_string(&items)?],
        )?;
        Ok(items.len())
    }

    pub fn take_digest(&self) -> Result<Vec<DigestItem>> {
        let c = self.db.locked();
        let existing: Option<String> =
            c.query_row("SELECT v FROM kv WHERE k = 'sync.digest.v1'", [], |row| row.get(0)).optional()?;
        c.execute("DELETE FROM kv WHERE k = 'sync.digest.v1'", [])?;
        Ok(existing.map_or_else(Vec::new, |value| serde_json::from_str(&value).unwrap_or_default()))
    }

    pub fn peek_digest(&self) -> Result<Vec<DigestItem>> {
        self.digest_items()
    }

    /// What the search palette shows for an empty query in Settings: the same ids on
    /// every client, so a result opens the right page.
    pub fn searchable_settings() -> Vec<Value> {
        vec![
            json!({"id": "notifications", "label": "Notifications", "detail": "Per-bot rules and quiet hours"}),
            json!({"id": "approval", "label": "Approvals", "detail": "Ask me or approve automatically"}),
            json!({"id": "access", "label": "Computer access", "detail": "Phones and people allowed on this computer"}),
            json!({"id": "appearance", "label": "Appearance", "detail": "Theme, motion and language"}),
            json!({"id": "voice", "label": "Voice", "detail": "Speech to text and text to speech"}),
            json!({"id": "usage", "label": "Usage", "detail": "Limits and this week's activity"}),
            json!({"id": "updates", "label": "Updates", "detail": "Host and app versions"}),
            json!({"id": "analytics", "label": "Analytics", "detail": "What this computer shares"}),
            json!({"id": "privacy", "label": "Data and privacy", "detail": "Where data lives and what leaves"}),
            json!({"id": "report", "label": "Report a problem", "detail": "What will be sent, and the reports kept here"}),
            json!({"id": "subscription", "label": "Codync Cloud", "detail": "The plan, its hosted computer and the setup bundle"}),
            json!({"id": "brand", "label": "Brand kits", "detail": "The design tokens, fonts and logos applied to bots"}),
            json!({"id": "team", "label": "Team", "detail": "The control room, tasks, handoffs and roles"}),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn store() -> Store {
        Store::open(std::path::Path::new(":memory:")).unwrap()
    }

    #[test]
    fn a_draft_round_trips_and_a_stale_revision_is_refused() {
        let s = store();
        let first = s.save_synced_draft("phone", "b1", "hello", Some(0)).unwrap();
        assert!(first.saved);
        assert_eq!(first.chat.draft_rev, 1);
        let stale = s.save_synced_draft("desktop", "b1", "other", Some(0)).unwrap();
        assert!(!stale.saved, "another device moved the draft");
        assert_eq!(stale.chat.draft, "hello");
        let forced = s.save_synced_draft("desktop", "b1", "other", None).unwrap();
        assert!(forced.saved);
        assert_eq!(forced.chat.draft, "other");
        assert_eq!(s.synced_chat("b1").unwrap().unwrap().draft, "other");
    }

    #[test]
    fn a_repeated_draft_save_is_idempotent() {
        let s = store();
        let first = s.save_synced_draft("phone", "b1", "hello", None).unwrap();
        let again = s.save_synced_draft("phone", "b1", "hello", Some(first.chat.draft_rev)).unwrap();
        assert!(again.saved);
        assert_eq!(again.chat.draft_rev, first.chat.draft_rev);
    }

    #[test]
    fn reading_never_regresses_but_scroll_follows_the_latest_device() {
        let s = store();
        s.save_reading_position("b1", 10, &json!({"entryId": "a", "offset": 0.5})).unwrap();
        let older = s.save_reading_position("b1", 4, &json!({"entryId": "b", "offset": 0.1})).unwrap();
        assert_eq!(older.last_read_seq, 10);
        assert_eq!(older.scroll_anchor["entryId"], "b");
    }

    #[test]
    fn receipts_are_per_device_deduplicated_and_bounded() {
        let s = store();
        let receipt = |id: &str| OfflineReceipt {
            id: id.into(),
            kind: "message".into(),
            bot_id: "b1".into(),
            status: "applied".into(),
            detail: String::new(),
            result: json!({}),
            at: 1,
        };
        s.record_offline_receipts("phone", vec![receipt("a")]).unwrap();
        assert_eq!(s.offline_receipts("desktop").unwrap().len(), 0);
        s.record_offline_receipts("phone", vec![receipt("a")]).unwrap();
        assert_eq!(s.offline_receipts("phone").unwrap().len(), 1);
        let many = (0..80).map(|i| receipt(&format!("r{i}"))).collect();
        s.record_offline_receipts("phone", many).unwrap();
        let saved = s.offline_receipts("phone").unwrap();
        assert_eq!(saved.len(), MAX_RECEIPTS);
        assert_eq!(saved[0].id, "r79");
    }

    #[test]
    fn notification_settings_are_validated_and_persisted() {
        let s = store();
        assert_eq!(s.notification_settings().unwrap(), NotificationSettings::default());
        let settings = NotificationSettings {
            quiet_start: Some(22 * 60),
            quiet_end: Some(8 * 60),
            digest: "daily".into(),
            rules: vec![NotificationRule {
                id: "r1".into(),
                bot_id: Some("b1".into()),
                event: "done".into(),
                channel: "off".into(),
                quiet_start: None,
                quiet_end: None,
                enabled: true,
            }],
            device_rules: vec![DeviceRuleOverride {
                device: "phone".into(),
                name: "iPhone".into(),
                channel: "off".into(),
                quiet_start: None,
                quiet_end: None,
                digest: String::new(),
            }],
            ..NotificationSettings::default()
        };
        s.save_notification_settings(&settings).unwrap();
        assert_eq!(s.notification_settings().unwrap(), settings);
        let bad = NotificationSettings { digest: "weekly".into(), ..NotificationSettings::default() };
        assert!(s.save_notification_settings(&bad).is_err());
        let too_many = NotificationSettings {
            device_rules: (0..=MAX_DEVICE_RULES)
                .map(|index| DeviceRuleOverride { device: format!("d{index}"), ..DeviceRuleOverride::default() })
                .collect(),
            ..NotificationSettings::default()
        };
        assert!(s.save_notification_settings(&too_many).is_err(), "a dozen phones is plenty");
        let bad_digest = NotificationSettings {
            device_rules: vec![DeviceRuleOverride {
                device: "phone".into(),
                digest: "weekly".into(),
                ..DeviceRuleOverride::default()
            }],
            ..NotificationSettings::default()
        };
        assert!(s.save_notification_settings(&bad_digest).is_err());
    }

    #[test]
    fn digest_items_are_taken_once() {
        let s = store();
        let item = DigestItem {
            bot_id: "b1".into(),
            bot_name: "Bot".into(),
            kind: "done".into(),
            title: "Done".into(),
            body: "Finished".into(),
            from: None,
            at: 1,
        };
        s.queue_digest(item.clone()).unwrap();
        assert_eq!(s.peek_digest().unwrap(), vec![item]);
        assert_eq!(s.take_digest().unwrap().len(), 1);
        assert!(s.peek_digest().unwrap().is_empty());
    }
}
