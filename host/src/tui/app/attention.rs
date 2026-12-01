//! The attention inbox (`W`): what waits on the user across this computer's bots, with batch actions, and the
//! roster badge that counts it.

use super::{After, App, Focus, Overlay};
use crossterm::event::{KeyCode, KeyEvent};
use serde_json::{Value, json};
use std::collections::HashSet;
use std::time::{Duration, Instant};

/// How often the roster badge asks the host again.
const REFRESH: Duration = Duration::from_secs(15);
/// The type filter's steps, `None` first (every type).
const KINDS: [Option<&str>; 6] =
    [None, Some("approval"), Some("question"), Some("failure"), Some("routine"), Some("review")];
/// The age filter's steps: any, a day, an hour.
const AGES: [i64; 3] = [0, 86_400_000, 3_600_000];

/// The badge: awake items on this computer, whatever the inbox's filter.
#[derive(Default)]
pub struct Badge {
    pub total: usize,
    asked: Option<Instant>,
}

#[derive(Default)]
pub struct Inbox {
    pub items: Option<Vec<Value>>,
    pub snoozed_count: usize,
    pub error: Option<String>,
    pub busy: bool,
    pub cursor: usize,
    pub picked: HashSet<String>,
    pub kind: usize,
    pub bot: usize,
    pub age: usize,
    pub snoozed: bool,
    /// What the last batch couldn't do.
    pub failures: Vec<String>,
}

impl Inbox {
    pub fn kind_title(&self) -> &'static str {
        match KINDS[self.kind] {
            None => "All",
            Some("approval") => "Approvals",
            Some("question") => "Questions",
            Some("failure") => "Failures",
            Some("routine") => "Routines",
            Some(_) => "Reviews",
        }
    }

    pub fn age_title(&self) -> &'static str {
        match AGES[self.age] {
            86_400_000 => "Over 1 day",
            3_600_000 => "Over 1 hour",
            _ => "Any age",
        }
    }

    fn filter(&self, bot_id: Option<&str>) -> Value {
        let mut body = json!({"snoozed": self.snoozed});
        if let Some(kind) = KINDS[self.kind] {
            body["kinds"] = json!([kind]);
        }
        if let Some(bot) = bot_id {
            body["botIds"] = json!([bot]);
        }
        if AGES[self.age] > 0 {
            body["minAgeMs"] = AGES[self.age].into();
        }
        body
    }

    /// The items a batch acts on: the picked ones, or the one under the cursor.
    fn targets(&self) -> Vec<Value> {
        let items = self.items.as_deref().unwrap_or_default();
        let picked: Vec<Value> =
            items.iter().filter(|i| i["key"].as_str().is_some_and(|k| self.picked.contains(k))).cloned().collect();
        if picked.is_empty() { items.get(self.cursor).cloned().into_iter().collect() } else { picked }
    }
}

/// Whether every item in `items` offers `action` (a snoozed item only wakes).
pub fn offers(items: &[Value], action: &str, snoozed: bool) -> bool {
    !items.is_empty()
        && items.iter().all(|item| {
            if snoozed {
                action == "wake"
            } else {
                item["actions"].as_array().is_some_and(|a| a.iter().any(|x| x == action))
            }
        })
}

impl App {
    /// Keeps the roster badge current while online.
    pub(super) fn attention_tick(&mut self) {
        if self.online && self.attention.asked.is_none_or(|at| at.elapsed() >= REFRESH) {
            self.attention.asked = Some(Instant::now());
            self.call("attentionInbox", json!({}), After::AttentionBadge);
        }
    }

    pub(super) fn open_attention(&mut self) {
        let inbox = Inbox { busy: true, ..Inbox::default() };
        self.call("attentionInbox", inbox.filter(None), After::Attention);
        self.overlays.push(Overlay::Attention(Box::new(inbox)));
    }

    /// The bot the inbox's bot filter names, if any.
    fn attention_bot(&self, s: &Inbox) -> Option<String> {
        s.bot.checked_sub(1).and_then(|index| self.roster().get(index).map(|bot| bot.id.clone()))
    }

    pub(super) fn attention_key(&mut self, mut s: Box<Inbox>, key: KeyEvent) -> Option<Overlay> {
        if key.code == KeyCode::Esc {
            return None;
        }
        if s.busy {
            return Some(Overlay::Attention(s));
        }
        let len = s.items.as_ref().map_or(0, Vec::len);
        match key.code {
            KeyCode::Down | KeyCode::Char('j') => s.cursor = (s.cursor + 1).min(len.saturating_sub(1)),
            KeyCode::Up | KeyCode::Char('k') => s.cursor = s.cursor.saturating_sub(1),
            KeyCode::Char(' ') => {
                if let Some(key) = s.items.as_ref().and_then(|i| i.get(s.cursor)).and_then(|i| i["key"].as_str()) {
                    let key = key.to_owned();
                    if !s.picked.remove(&key) {
                        s.picked.insert(key);
                    }
                }
            }
            KeyCode::Char('f') => {
                s.kind = (s.kind + 1) % KINDS.len();
                self.reload_attention(&mut s);
            }
            KeyCode::Char('b') => {
                s.bot = (s.bot + 1) % (self.roster().len() + 1);
                self.reload_attention(&mut s);
            }
            KeyCode::Char('a') => {
                s.age = (s.age + 1) % AGES.len();
                self.reload_attention(&mut s);
            }
            KeyCode::Char('s') => {
                s.snoozed = !s.snoozed;
                self.reload_attention(&mut s);
            }
            KeyCode::Char('r') => self.reload_attention(&mut s),
            KeyCode::Char('y') => self.attention_batch(&mut s, "approve", None),
            KeyCode::Char('n') => self.attention_batch(&mut s, "reject", None),
            KeyCode::Char('t') => self.attention_batch(&mut s, "retry", None),
            KeyCode::Char('w') => self.attention_batch(&mut s, "wake", None),
            KeyCode::Char('z') => {
                let until = crate::store::now_ms() + 3_600_000;
                self.attention_batch(&mut s, "snooze", Some(until));
            }
            KeyCode::Char('Z') => {
                let until = crate::store::now_ms() + 86_400_000;
                self.attention_batch(&mut s, "snooze", Some(until));
            }
            KeyCode::Enter => {
                let bot = s.items.as_ref().and_then(|i| i.get(s.cursor)).and_then(|i| i["botId"].as_str());
                if let Some(bot) = bot.map(str::to_owned) {
                    self.select(&bot);
                    self.chat_page = true;
                    self.focus = Focus::Chat;
                    return None;
                }
            }
            _ => {}
        }
        Some(Overlay::Attention(s))
    }

    fn reload_attention(&self, s: &mut Inbox) {
        s.busy = true;
        s.picked.clear();
        s.cursor = 0;
        let bot = self.attention_bot(s);
        self.call("attentionInbox", s.filter(bot.as_deref()), After::Attention);
    }

    fn attention_batch(&mut self, s: &mut Inbox, action: &'static str, until: Option<i64>) {
        let targets = s.targets();
        if !offers(&targets, action, s.snoozed) {
            self.flash("Not every selected item takes that action");
            return;
        }
        let keys: Vec<&str> = targets.iter().filter_map(|i| i["key"].as_str()).collect();
        let mut body = json!({"action": action, "keys": keys});
        if let Some(until) = until {
            body["until"] = until.into();
        }
        s.busy = true;
        self.call("attentionAction", body, After::AttentionDone);
    }

    /// A reply to the inbox's list or a batch: a batch reloads the list with the same filter.
    pub(super) fn attention_reply(&mut self, after: &After, r: Result<Value, String>) {
        if matches!(after, After::AttentionBadge) {
            if let Ok(page) = r {
                self.attention.total = usize::try_from(page["total"].as_u64().unwrap_or_default()).unwrap_or_default();
            }
            return;
        }
        let mut reload = None;
        let bot = self
            .overlays
            .iter()
            .find_map(|overlay| if let Overlay::Attention(s) = overlay { self.attention_bot(s) } else { None });
        for overlay in &mut self.overlays {
            let Overlay::Attention(s) = overlay else { continue };
            s.busy = false;
            match (after, &r) {
                (After::AttentionDone, Ok(answer)) => {
                    s.failures = answer["results"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter(|r| r["ok"] != true)
                        .filter_map(|r| r["error"].as_str().map(str::to_owned))
                        .collect();
                    s.picked.clear();
                    reload = Some(s.filter(bot.as_deref()));
                    s.busy = true;
                }
                (_, Ok(page)) => {
                    s.items = page["items"].as_array().cloned();
                    s.snoozed_count = usize::try_from(page["snoozed"].as_u64().unwrap_or_default()).unwrap_or_default();
                    self.attention.total =
                        usize::try_from(page["total"].as_u64().unwrap_or_default()).unwrap_or_default();
                    s.error = None;
                    s.cursor = s.cursor.min(s.items.as_ref().map_or(0, Vec::len).saturating_sub(1));
                }
                (_, Err(error)) => s.error = Some(error.clone()),
            }
        }
        if let Some(filter) = reload {
            self.call("attentionInbox", filter, After::Attention);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn batches_need_every_item_to_take_the_action() {
        let approval = json!({"key": "approval:a", "actions": ["approve", "reject", "snooze"]});
        let review = json!({"key": "review:r", "actions": ["snooze"]});
        assert!(offers(&[approval.clone()], "approve", false));
        assert!(!offers(&[approval.clone(), review.clone()], "approve", false));
        assert!(offers(&[approval.clone(), review], "snooze", false));
        assert!(offers(&[approval.clone()], "wake", true), "snoozed items only wake");
        assert!(!offers(&[approval], "approve", true));
        assert!(!offers(&[], "snooze", false));
    }

    #[test]
    fn the_cursor_item_is_the_target_until_items_are_picked() {
        let mut inbox =
            Inbox { items: Some(vec![json!({"key": "a"}), json!({"key": "b"})]), cursor: 1, ..Inbox::default() };
        assert_eq!(inbox.targets(), [json!({"key": "b"})]);
        inbox.picked.insert("a".into());
        assert_eq!(inbox.targets(), [json!({"key": "a"})]);
        inbox.kind = 5;
        assert_eq!(inbox.filter(), json!({"snoozed": false, "kinds": ["review"]}));
    }
}
