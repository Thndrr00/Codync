//! Work the terminal wrote while the computer was unreachable, and what happened to it on
//! reconnect. The queue lives on this device (across launches); the computer decides what it
//! already saw. A routine created offline keeps one id, and a draft that two devices changed
//! opens the same **Keep mine** / **Use theirs** choice the apps show.
//!
//! Only the kinds the terminal can write are kept: a routine save and a draft. Messages and
//! approvals already survive a relaunch in the composer and its own queue.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// The most operations kept; the oldest are the first to go.
pub const MAX_OPERATIONS: usize = 100;

/// One operation the terminal wrote while the computer was away.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct QueuedOperation {
    pub id: String,
    /// `routine` or `draft`.
    pub kind: String,
    pub bot_id: String,
    #[serde(default)]
    pub client_nonce: Option<String>,
    #[serde(default)]
    pub routine_name: Option<String>,
    /// A routine's whole request, replayed as it was written.
    #[serde(default)]
    pub routine: Option<Value>,
    #[serde(default)]
    pub base_rev: Option<i64>,
    #[serde(default)]
    pub draft: Option<String>,
    pub at: i64,
}

impl QueuedOperation {
    /// A routine created offline: the whole save request travels with it.
    pub fn routine(bot: &str, nonce: &str, name: &str, body: Value) -> Self {
        Self {
            id: format!("routine:{nonce}"),
            kind: "routine".into(),
            bot_id: bot.to_owned(),
            client_nonce: Some(nonce.to_owned()),
            routine_name: Some(name.to_owned()),
            routine: Some(body),
            base_rev: None,
            draft: None,
            at: crate::store::now_ms(),
        }
    }

    /// A draft typed offline; a newer edit for the same chat replaces it.
    pub fn draft(bot: &str, base_rev: i64, text: &str) -> Self {
        Self {
            id: format!("draft:{bot}"),
            kind: "draft".into(),
            bot_id: bot.to_owned(),
            client_nonce: None,
            routine_name: None,
            routine: None,
            base_rev: Some(base_rev),
            draft: Some(text.to_owned()),
            at: crate::store::now_ms(),
        }
    }

    /// The request the host's `offlineReconcile` reads for this operation.
    pub fn to_reconcile(&self) -> Value {
        let mut body = json!({"id": self.id, "kind": self.kind, "botId": self.bot_id});
        if let Some(nonce) = &self.client_nonce {
            body["clientNonce"] = nonce.clone().into();
        }
        if let Some(name) = &self.routine_name {
            body["routineName"] = name.clone().into();
        }
        if let Some(rev) = self.base_rev {
            body["baseRev"] = rev.into();
        }
        if let Some(draft) = &self.draft {
            body["draft"] = draft.clone().into();
        }
        body
    }
}

/// What the computer said about one operation.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ReconcileResult {
    pub id: String,
    pub kind: String,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub result: Value,
}

impl ReconcileResult {
    /// The conflict the host reported, with the computer's side: what the sheet shows.
    pub fn conflict(&self) -> Option<String> {
        (self.status == "conflict").then(|| {
            self.result["reason"].as_str().map_or_else(|| "Another device changed this.".to_owned(), str::to_owned)
        })
    }
}

/// Keeps the terminal's offline queue in order and bounded.
#[derive(Default)]
pub struct Queue {
    items: Vec<QueuedOperation>,
}

impl Queue {
    pub fn all(&self) -> &[QueuedOperation] {
        &self.items
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Adds an operation, replacing one with the same id (a draft keeps only its newest text).
    pub fn put(&mut self, operation: QueuedOperation) {
        self.items.retain(|saved| saved.id != operation.id);
        self.items.push(operation);
        let excess = self.items.len().saturating_sub(MAX_OPERATIONS);
        if excess > 0 {
            self.items.drain(..excess);
        }
    }

    pub fn remove(&mut self, id: &str) {
        self.items.retain(|saved| saved.id != id);
    }

    /// The `operations` body for `offlineReconcile`, all of them in order.
    pub fn reconcile_body(&self) -> Value {
        json!({"operations": self.items.iter().map(QueuedOperation::to_reconcile).collect::<Vec<_>>()})
    }
}

/// The queue on this device, persisted beside the drafts so a relaunch doesn't lose a
/// routine written offline.
pub struct OfflineStore {
    path: std::path::PathBuf,
    queue: Queue,
}

impl OfflineStore {
    /// An empty queue, its file already named by `url` (the loader fills it from disk).
    pub fn empty(url: &str) -> Self {
        Self { path: Self::path_for(url), queue: Queue::default() }
    }
    /// The file for this computer, keyed like the drafts so two hosts never share one.
    pub fn path_for(url: &str) -> std::path::PathBuf {
        use sha2::{Digest, Sha256};
        use std::fmt::Write as _;
        let digest = Sha256::digest(url.as_bytes()).iter().fold(String::with_capacity(64), |mut out, byte| {
            let _ = write!(out, "{byte:02x}");
            out
        });
        crate::service::data_dir().join(format!("tui-offline-{digest}.json"))
    }

    pub async fn load(url: &str) -> Self {
        let path = Self::path_for(url);
        let queue = match std::fs::read(&path) {
            Ok(bytes) => {
                serde_json::from_slice::<Vec<QueuedOperation>>(&bytes).map(|items| Queue { items }).unwrap_or_default()
            }
            Err(_) => Queue::default(),
        };
        Self { path, queue }
    }

    pub fn queue(&self) -> &Queue {
        &self.queue
    }

    pub fn queue_mut(&mut self) -> &mut Queue {
        &mut self.queue
    }

    /// Writes the queue through a temporary file, so a crash never leaves half a queue.
    pub fn save(&self) -> anyhow::Result<()> {
        use std::io::Write as _;
        let bytes = serde_json::to_vec(self.queue.all())?;
        let path = self.path.clone();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let temporary = path.with_extension(format!("{}.tmp", uuid::Uuid::new_v4()));
        let result = (|| -> anyhow::Result<()> {
            let mut options = std::fs::OpenOptions::new();
            options.write(true).create_new(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                options.mode(0o600);
            }
            let mut file = options.open(&temporary)?;
            file.write_all(&bytes)?;
            file.sync_all()?;
            std::fs::rename(&temporary, &path)?;
            Ok(())
        })();
        if result.is_err() {
            let _ = std::fs::remove_file(temporary);
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_draft_keeps_only_its_newest_text_and_the_queue_stays_bounded() {
        let mut queue = Queue::default();
        queue.put(QueuedOperation::draft("b1", 0, "first"));
        queue.put(QueuedOperation::draft("b1", 0, "second"));
        assert_eq!(queue.len(), 1);
        assert_eq!(queue.all()[0].draft.as_deref(), Some("second"));
        for index in 0..MAX_OPERATIONS + 20 {
            queue.put(QueuedOperation::routine("b1", &format!("n{index}"), "Routine", json!({})));
        }
        assert_eq!(queue.len(), MAX_OPERATIONS, "the oldest go first");
    }

    #[test]
    fn a_routine_carries_its_request_and_a_nonce_the_host_maps_to_one_id() {
        let operation = QueuedOperation::routine("b1", "abc", "Nightly", json!({"name": "Nightly"}));
        assert_eq!(operation.id, "routine:abc");
        let reconcile = operation.to_reconcile();
        assert_eq!(reconcile["kind"], "routine");
        assert_eq!(reconcile["clientNonce"], "abc");
        assert_eq!(reconcile["routineName"], "Nightly");
    }

    #[test]
    fn a_conflict_names_the_hosts_reason() {
        let result = ReconcileResult {
            id: "draft:b1".into(),
            kind: "draft".into(),
            status: "conflict".into(),
            result: json!({"reason": "Another device edited this draft."}),
        };
        assert_eq!(result.conflict().as_deref(), Some("Another device edited this draft."));
        let applied = ReconcileResult { status: "applied".into(), ..result };
        assert!(applied.conflict().is_none());
    }
}
