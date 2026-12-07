//! The attention inbox (`W`): what waits on the user across this computer's bots, with batch actions, and the
//! roster badge that counts it.

use super::{After, App, Editor, Focus, Overlay};
use chrono::{Local, NaiveDate, NaiveTime, TimeZone};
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
    /// The date and time a snooze ends, while the picker is open (`z`).
    pub snooze: Option<Editor>,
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

    /// The day and time a snooze ends, pre-filled for the picker: tomorrow at 09:00 local.
    fn snooze_default(now: i64) -> String {
        local_time(now).map_or_else(String::new, |at| {
            let tomorrow = at.date_naive() + chrono::Days::new(1);
            let time = NaiveTime::from_hms_opt(9, 0, 0).unwrap_or_default();
            format!("{} {}", tomorrow.format("%Y-%m-%d"), time.format("%H:%M"))
        })
    }

    /// The items a batch acts on: the picked ones, or the one under the cursor.
    fn targets(&self) -> Vec<Value> {
        let items = self.items.as_deref().unwrap_or_default();
        let picked: Vec<Value> =
            items.iter().filter(|i| i["key"].as_str().is_some_and(|k| self.picked.contains(k))).cloned().collect();
        if picked.is_empty() { items.get(self.cursor).cloned().into_iter().collect() } else { picked }
    }
}

/// `now` (ms) as this computer's local wall-clock time.
fn local_time(now: i64) -> Option<chrono::DateTime<Local>> {
    Local.timestamp_millis_opt(now).single()
}

/// The moment a snooze typed as `YYYY-MM-DD HH:MM` (this computer's local time) ends, in ms; a bare `HH:MM` means
/// today, or tomorrow when that has already passed. Refused when it is not after `now` or does not parse.
pub fn snooze_until(text: &str, now: i64) -> Result<i64, String> {
    let local = local_time(now).ok_or_else(|| "The time on this computer is unavailable.".to_owned())?;
    let at =
        parse_local(text.trim(), local).ok_or_else(|| "Use YYYY-MM-DD HH:MM, the computer's local time.".to_owned())?;
    let millis = at.timestamp_millis();
    if millis <= now {
        return Err("Pick a time in the future.".into());
    }
    Ok(millis)
}

/// Parses a snooze date and time against `now`: a date and a time, a date alone (09:00), or a time alone (next
/// occurrence today or tomorrow).
fn parse_local(text: &str, now: chrono::DateTime<Local>) -> Option<chrono::DateTime<Local>> {
    let (date_part, time_part) = text.split_once(' ').map_or((text, None), |(d, t)| (d, Some(t)));
    let time = match time_part {
        Some(time) => NaiveTime::parse_from_str(time.trim(), "%H:%M").ok()?,
        None if date_part.contains(':') => NaiveTime::parse_from_str(date_part, "%H:%M").ok()?,
        None => NaiveTime::from_hms_opt(9, 0, 0)?,
    };
    if date_part.contains(':') {
        // A time alone: today, or tomorrow once it has passed.
        let today = now.date_naive();
        let at = Local.from_local_datetime(&today.and_time(time)).single()?;
        return if at <= now {
            Local.from_local_datetime(&(today + chrono::Days::new(1)).and_time(time)).single()
        } else {
            Some(at)
        };
    }
    let date = NaiveDate::parse_from_str(date_part, "%Y-%m-%d").ok()?;
    Local.from_local_datetime(&date.and_time(time)).single()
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
            if s.snooze.take().is_some() {
                return Some(Overlay::Attention(s));
            }
            return None;
        }
        if s.busy {
            return Some(Overlay::Attention(s));
        }
        if let Some(mut editor) = s.snooze.take() {
            match key.code {
                KeyCode::Enter => {
                    let text = editor.text.clone();
                    let now = crate::store::now_ms();
                    self.snooze_targets(&mut s, &text, now);
                }
                _ => {
                    editor.key(key);
                    s.snooze = Some(editor);
                }
            }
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
                // A picker for any date and time, pre-filled with tomorrow at 09:00.
                if offers(&s.targets(), "snooze", s.snoozed) {
                    s.snooze = Some(Editor::with(&Inbox::snooze_default(crate::store::now_ms())));
                } else {
                    self.flash("Not every selected item takes that action");
                }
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

    /// The snooze picker's Enter: parses its `YYYY-MM-DD HH:MM` and snoozes the batch, or keeps the picker open with why
    /// the time was refused.
    fn snooze_targets(&mut self, s: &mut Inbox, text: &str, now: i64) {
        match snooze_until(text, now) {
            Ok(until) => self.attention_batch(s, "snooze", Some(until)),
            Err(why) => {
                s.error = Some(why);
                s.snooze = Some(Editor::with(text));
            }
        }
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

    #[test]
    fn a_typed_snooze_lands_on_a_chosen_date_and_time() {
        // A fixed local wall time, built so the test does not depend on the machine's time zone offset.
        let now = Local
            .from_local_datetime(
                &NaiveDate::from_ymd_opt(2026, 12, 7).unwrap().and_time(NaiveTime::from_hms_opt(10, 0, 0).unwrap()),
            )
            .single()
            .expect("a local clock");
        let now_ms = now.timestamp_millis();
        let tomorrow = now.date_naive() + chrono::Days::new(1);
        let want =
            Local.from_local_datetime(&tomorrow.and_time(NaiveTime::from_hms_opt(9, 0, 0).unwrap())).single().unwrap();
        assert_eq!(
            snooze_until(&format!("{} 09:00", tomorrow.format("%Y-%m-%d")), now_ms),
            Ok(want.timestamp_millis())
        );
        assert_eq!(
            snooze_until(&tomorrow.format("%Y-%m-%d").to_string(), now_ms),
            Ok(want.timestamp_millis()),
            "a date alone is 09:00"
        );
        assert!(snooze_until("11:30", now_ms).is_ok_and(|until| until > now_ms && until - now_ms <= 86_400_000));
        assert!(snooze_until("not a date", now_ms).is_err());
        assert!(snooze_until(&now.format("%Y-%m-%d %H:%M").to_string(), now_ms).is_err(), "not the past");
        assert_eq!(Inbox::snooze_default(now_ms), format!("{} 09:00", tomorrow.format("%Y-%m-%d")));
    }
}
