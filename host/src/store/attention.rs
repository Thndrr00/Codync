//! Attention items one device snoozed: kept per device, so the phone can hide what the desktop still shows.
use super::entries::{ENTRY_COLS, row_entry};
use super::{Entry, OptionalExtension, Store};
use crate::LockExt;
use anyhow::Result;
use rusqlite::params;
use std::collections::BTreeMap;

/// At most this many snoozes per device; the soonest to wake go first.
const LIMIT: usize = 500;

fn key(device: &str) -> String {
    format!("attention-snoozed.v1:{device}")
}

impl Store {
    /// Every card still waiting on the user, newest first: open approvals, unanswered question cards and
    /// takeover requests.
    pub fn attention_cards(&self) -> Result<Vec<Entry>> {
        let c = self.db.locked();
        let mut st = c.prepare(&format!(
            "SELECT {ENTRY_COLS} FROM entries
             WHERE (kind = 'permission' AND json_extract(data, '$.status') = 'pending')
                OR (kind = 'notice' AND json_extract(data, '$.status') = 'waiting'
                    AND json_extract(data, '$.questions') IS NOT NULL)
                OR (kind = 'notice' AND json_extract(data, '$.takeoverRequest.status') = 'waiting')
             ORDER BY rev DESC LIMIT 300"
        ))?;
        Ok(st.query_map([], row_entry)?.collect::<rusqlite::Result<_>>()?)
    }

    /// The items `device` snoozed that are still asleep at `now`, as item key → wake time (ms).
    pub fn attention_snoozed(&self, device: &str, now: i64) -> Result<BTreeMap<String, i64>> {
        let saved: BTreeMap<String, i64> =
            self.kv_read(&key(device))?.map(|s| serde_json::from_str(&s)).transpose()?.unwrap_or_default();
        Ok(saved.into_iter().filter(|(_, until)| *until > now).collect())
    }

    /// Snoozes `keys` until `until`, or wakes them with `None`. One lock covers the read and the write, so two
    /// windows of the same device can't drop each other's snoozes.
    pub fn snooze_attention(&self, device: &str, keys: &[String], until: Option<i64>, now: i64) -> Result<()> {
        let k = key(device);
        let c = self.db.locked();
        let raw: Option<String> = c.query_row("SELECT v FROM kv WHERE k = ?1", [&k], |r| r.get(0)).optional()?;
        let mut saved: BTreeMap<String, i64> = raw.map(|s| serde_json::from_str(&s)).transpose()?.unwrap_or_default();
        saved.retain(|_, wake| *wake > now);
        for item in keys {
            match until {
                Some(until) => saved.insert(item.clone(), until),
                None => saved.remove(item),
            };
        }
        if saved.len() > LIMIT {
            let mut order: Vec<(String, i64)> = saved.into_iter().collect();
            order.sort_by_key(|(_, wake)| std::cmp::Reverse(*wake));
            order.truncate(LIMIT);
            saved = order.into_iter().collect();
        }
        c.execute(
            "INSERT INTO kv(k,v) VALUES(?1,?2) ON CONFLICT(k) DO UPDATE SET v = excluded.v",
            params![k, serde_json::to_string(&saved)?],
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snoozes_belong_to_one_device_and_wake_on_time() {
        let s = Store::open(std::path::Path::new(":memory:")).unwrap();
        s.snooze_attention("phone", &["approval:a".into(), "review:b".into()], Some(2_000), 1_000).unwrap();
        assert_eq!(s.attention_snoozed("phone", 1_500).unwrap().len(), 2);
        assert!(s.attention_snoozed("desktop", 1_500).unwrap().is_empty(), "another device still sees them");
        assert!(s.attention_snoozed("phone", 2_000).unwrap().is_empty(), "awake once the time comes");
        s.snooze_attention("phone", &["approval:a".into()], None, 1_500).unwrap();
        assert_eq!(s.attention_snoozed("phone", 1_500).unwrap().keys().collect::<Vec<_>>(), ["review:b"]);
    }

    #[test]
    fn corrupt_snoozes_are_reported_not_replaced() {
        let s = Store::open(std::path::Path::new(":memory:")).unwrap();
        s.kv_set(&key("phone"), "broken").unwrap();
        assert!(s.attention_snoozed("phone", 0).is_err());
        assert!(s.snooze_attention("phone", &["x".into()], Some(5), 0).is_err());
        assert_eq!(s.kv_read(&key("phone")).unwrap().as_deref(), Some("broken"));
    }
}
