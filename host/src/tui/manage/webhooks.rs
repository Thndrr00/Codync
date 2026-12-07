//! Event webhooks from the terminal: one address and set of kinds per subscription, each with its
//! own signing secret and last delivery. The host keeps the secrets; the terminal only names them.

use crossterm::event::{KeyCode, KeyEvent};
use serde_json::{Value, json};

use super::super::app::{After, App, Editor, Overlay};
use super::Reply;

/// What the sheet is doing: browsing the saved list, or editing one webhook's form.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WebhookMode {
    List,
    Form,
}

/// What the sheet edits: the address, the signing secret, or the kinds to send.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WebhookField {
    Url,
    Secret,
    Kind(usize),
}

/// The kinds a person can select, in the order the host lists them.
pub const KINDS: [&str; 6] = ["bot", "entry", "artifact", "routine", "approval", "report"];

pub fn kind_label(kind: &str) -> &'static str {
    match kind {
        "bot" => "Bot changes",
        "entry" => "Chat messages",
        "artifact" => "Artifacts",
        "routine" => "Routine runs",
        "approval" => "Approvals",
        "report" => "Problem reports",
        _ => "Kind",
    }
}

pub struct Webhooks {
    /// The host's answer; `None` while it loads.
    pub data: Option<Value>,
    pub error: Option<String>,
    pub scroll: usize,
    /// Browsing the saved list, or editing one webhook's form.
    pub mode: WebhookMode,
    /// The subscription being edited; `None` while adding a new one.
    pub editing: Option<String>,
    pub url: Editor,
    pub secret: Editor,
    pub kinds: Vec<bool>,
    pub field: WebhookField,
    pub busy: bool,
    /// The subscription `x` asks to remove; the next `y` confirms.
    pub confirm: Option<String>,
    /// The row the list has selected (`↑↓` moves it, `e` edits it, `x` removes it).
    pub selected: usize,
    /// A save in flight creates a new subscription: its row is selected when the host answers.
    pub expect_new: bool,
}

impl Default for Webhooks {
    fn default() -> Self {
        Self {
            data: None,
            error: None,
            scroll: 0,
            mode: WebhookMode::List,
            editing: None,
            url: Editor::default(),
            secret: Editor::default(),
            kinds: default_kinds(),
            field: WebhookField::Url,
            busy: false,
            confirm: None,
            selected: 0,
            expect_new: false,
        }
    }
}

fn default_kinds() -> Vec<bool> {
    KINDS.iter().map(|kind| *kind == "entry").collect()
}

/// Every subscription the host reports, as `{id, url, events, secret, lastDelivery}`.
pub fn subscriptions(data: &Value) -> &[Value] {
    data["subscriptions"].as_array().map_or(&[], Vec::as_slice)
}

impl Webhooks {
    /// The address and kinds the form would save.
    fn body(&self) -> Value {
        let events: Vec<&str> = KINDS.iter().zip(&self.kinds).filter(|(_, on)| **on).map(|(kind, _)| *kind).collect();
        let mut body = json!({"url": self.url.text.trim(), "events": events});
        // An edit names its subscription; a new one asks for a create, since a body with no id
        // edits the first (what an older client expects).
        match &self.editing {
            Some(id) => body["id"] = id.clone().into(),
            None => body["create"] = true.into(),
        }
        let secret = self.secret.text.trim();
        if !secret.is_empty() {
            body["secret"] = secret.into();
        }
        body
    }

    pub(in crate::tui) fn can_save(&self) -> bool {
        let saved = self.editing.as_ref().is_some_and(|id| {
            self.data.as_ref().is_some_and(|d| {
                subscriptions(d).iter().any(|s| s["id"].as_str() == Some(id.as_str()) && s["secret"] == true)
            })
        });
        !self.busy
            && !self.url.text.trim().is_empty()
            && self.kinds.iter().any(|on| *on)
            && (!self.secret.text.trim().is_empty() || saved)
    }

    /// Loads subscription `index` into the form.
    fn edit(&mut self, index: usize) {
        let Some(subscription) = self.data.as_ref().and_then(|d| subscriptions(d).get(index)).cloned() else {
            return;
        };
        self.mode = WebhookMode::Form;
        self.editing = subscription["id"].as_str().map(str::to_owned);
        self.url = Editor::with(subscription["url"].as_str().unwrap_or_default());
        self.secret.clear();
        let saved: Vec<&str> =
            subscription["events"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
        self.kinds = KINDS.iter().map(|kind| saved.contains(kind)).collect();
        self.field = WebhookField::Url;
        self.error = None;
    }

    /// After the host answers, returns to the list and selects the row the change touched: the
    /// newest one after an add, the same row after an edit. The list shows the saved address and
    /// its kinds, which is the feedback.
    pub(in crate::tui) fn settle(&mut self, added: bool) {
        self.mode = WebhookMode::List;
        self.editing = None;
        self.busy = false;
        self.secret.clear();
        self.url.clear();
        self.error = None;
        let count = self.data.as_ref().map_or(0, |d| subscriptions(d).len());
        if added {
            self.selected = count.saturating_sub(1);
        } else {
            self.selected = self.selected.min(count.saturating_sub(1));
        }
    }

    /// Moves the list's selection by `step`.
    fn select_row(&mut self, step: isize) {
        let count = self.data.as_ref().map_or(0, |d| subscriptions(d).len());
        if count == 0 {
            return;
        }
        self.selected = self.selected.saturating_add_signed(step).min(count - 1);
    }

    /// Starts a new subscription with the form cleared.
    fn add(&mut self) {
        self.mode = WebhookMode::Form;
        self.editing = None;
        self.url.clear();
        self.secret.clear();
        self.kinds = default_kinds();
        self.field = WebhookField::Url;
        self.error = None;
    }

    /// Leaves the form for the list, dropping unsaved edits.
    fn cancel(&mut self) {
        self.mode = WebhookMode::List;
        self.editing = None;
        self.secret.clear();
        self.url.clear();
        self.error = None;
    }
}

impl App {
    pub fn open_webhooks(&mut self) {
        self.sheet("eventWebhooks", json!({}), Reply::Webhooks);
        self.overlays.push(Overlay::Webhooks(Webhooks::default()));
    }

    pub(in crate::tui) fn webhooks_key(&mut self, mut s: Webhooks, k: KeyEvent) -> Option<Overlay> {
        if s.busy {
            return Some(Overlay::Webhooks(s));
        }
        if let Some(id) = s.confirm.clone() {
            s.confirm = None;
            if k.code == KeyCode::Char('y') {
                s.busy = true;
                self.call("deleteEventWebhook", json!({"id": id}), After::Sheet(Reply::Webhooks));
            }
            return Some(Overlay::Webhooks(s));
        }
        match s.mode {
            WebhookMode::List => return self.webhooks_list_key(s, k),
            WebhookMode::Form => self.webhooks_form_key(&mut s, k),
        }
        Some(Overlay::Webhooks(s))
    }

    /// The saved list: pick a webhook, edit or remove it, or start a new one.
    fn webhooks_list_key(&mut self, mut s: Webhooks, k: KeyEvent) -> Option<Overlay> {
        match k.code {
            KeyCode::Esc | KeyCode::Char('q') => return None,
            KeyCode::Char('n') => s.add(),
            KeyCode::Char('e') | KeyCode::Enter => s.edit(s.selected),
            KeyCode::Char('r') => {
                s.data = None;
                s.error = None;
                s.busy = true;
                self.call("eventWebhooks", json!({}), After::Sheet(Reply::Webhooks));
            }
            KeyCode::Char('x') => {
                if let Some(id) =
                    s.data.as_ref().and_then(|d| subscriptions(d).get(s.selected)).and_then(|s| s["id"].as_str())
                {
                    s.confirm = Some(id.to_owned());
                }
            }
            KeyCode::Down | KeyCode::Char('j') => s.select_row(1),
            KeyCode::Up | KeyCode::Char('k') => s.select_row(-1),
            KeyCode::PageDown => s.scroll = (s.scroll + 10).min(s.rows().len().saturating_sub(1)),
            KeyCode::PageUp => s.scroll = s.scroll.saturating_sub(10),
            _ => {}
        }
        Some(Overlay::Webhooks(s))
    }

    /// One webhook's form: type the address and secret, toggle kinds, save or cancel.
    fn webhooks_form_key(&mut self, s: &mut Webhooks, k: KeyEvent) {
        match k.code {
            KeyCode::Esc => s.cancel(),
            KeyCode::Tab => s.field = next_field(s.field),
            KeyCode::BackTab => s.field = previous_field(s.field),
            KeyCode::Enter if s.can_save() => {
                s.busy = true;
                s.expect_new = s.editing.is_none();
                s.error = None;
                self.call("setEventWebhook", s.body(), After::Sheet(Reply::Webhooks));
            }
            KeyCode::Enter => s.error = Some(save_hint(s)),
            _ => match s.field {
                WebhookField::Url => {
                    s.url.key(k);
                }
                WebhookField::Secret => {
                    s.secret.key(k);
                }
                WebhookField::Kind(index) if matches!(k.code, KeyCode::Char(' ') | KeyCode::Enter) => {
                    if let Some(on) = s.kinds.get_mut(index) {
                        *on = !*on;
                    }
                }
                WebhookField::Kind(_) => {}
            },
        }
    }
}

/// Why a save is refused, in one sentence the footer can show.
fn save_hint(s: &Webhooks) -> String {
    if s.url.text.trim().is_empty() {
        "Type the webhook address first.".into()
    } else if !s.kinds.iter().any(|on| *on) {
        "Select at least one event kind.".into()
    } else {
        "Type a signing secret of at least 32 characters.".into()
    }
}

fn next_field(field: WebhookField) -> WebhookField {
    match field {
        WebhookField::Url => WebhookField::Secret,
        WebhookField::Secret => WebhookField::Kind(0),
        WebhookField::Kind(index) if index + 1 < KINDS.len() => WebhookField::Kind(index + 1),
        WebhookField::Kind(_) => WebhookField::Url,
    }
}

fn previous_field(field: WebhookField) -> WebhookField {
    match field {
        WebhookField::Url => WebhookField::Kind(KINDS.len() - 1),
        WebhookField::Secret => WebhookField::Url,
        WebhookField::Kind(0) => WebhookField::Secret,
        WebhookField::Kind(index) => WebhookField::Kind(index - 1),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_form_round_trips_one_subscription_and_adds_a_new_one_without_its_id() {
        let saved = json!({"subscriptions": [
            {"id": "one", "url": "https://example.com/one", "events": ["entry", "approval"], "secret": true, "lastDelivery": null}
        ], "kinds": KINDS});
        let mut s = Webhooks { data: Some(saved), ..Webhooks::default() };
        assert_eq!(s.mode, WebhookMode::List, "a sheet opens on the saved list");
        s.edit(0);
        assert_eq!(s.mode, WebhookMode::Form);
        assert_eq!(s.editing.as_deref(), Some("one"));
        assert_eq!(s.url.text, "https://example.com/one");
        assert!(s.can_save(), "a saved secret does not have to be retyped");
        let body = s.body();
        assert_eq!(body["id"], "one");
        assert!(body.get("create").is_none(), "an edit names its id, not a create");
        assert_eq!(body["events"], json!(["entry", "approval"]));
        assert!(body.get("secret").is_none(), "the saved secret is kept when the field is empty");
        s.cancel();
        assert_eq!(s.mode, WebhookMode::List);
        s.add();
        assert_eq!(s.mode, WebhookMode::Form);
        assert!(s.editing.is_none());
        assert!(s.url.text.is_empty());
        s.url = Editor::with("https://example.com/two");
        s.secret = Editor::with("s".repeat(32));
        assert_eq!(s.body()["create"], true, "a new webhook asks the host to create one");
        s.add();
        assert!(!s.can_save(), "a new webhook needs an address and a secret");
        assert_eq!(save_hint(&s), "Type the webhook address first.");
    }

    #[test]
    fn the_list_names_each_webhook_by_its_address() {
        let saved = json!({"subscriptions": [
            {"id": "one", "url": "https://example.com/one", "events": ["routine", "report"], "secret": true,
             "lastDelivery": {"state": "delivered", "at": 1}},
        ]});
        let s = Webhooks { data: Some(saved), ..Webhooks::default() };
        let listed = subscriptions(s.data.as_ref().unwrap());
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0]["url"], "https://example.com/one");
        assert_eq!(listed[0]["events"], json!(["routine", "report"]));
    }

    #[test]
    fn the_fields_cycle_through_every_kind_and_back() {
        let mut field = WebhookField::Url;
        let mut seen = vec![];
        for _ in 0..KINDS.len() + 2 {
            field = next_field(field);
            seen.push(field);
        }
        assert_eq!(seen[0], WebhookField::Secret);
        assert_eq!(seen[KINDS.len() + 1], WebhookField::Url, "the fields wrap around");
        assert_eq!(previous_field(WebhookField::Url), WebhookField::Kind(KINDS.len() - 1));
        for kind in KINDS {
            assert_ne!(kind_label(kind), "Kind", "{kind} is named");
        }
    }
}
