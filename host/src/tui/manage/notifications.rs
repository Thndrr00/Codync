//! Notification rules, quiet hours and the daily summary, edited against the computer's
//! shared document. The terminal never keeps its own copy: the settings arrive from
//! `notificationRules` and every key goes back with `setNotificationRules`.

use crossterm::event::{KeyCode, KeyEvent};
use serde_json::json;

use crate::store::sync::{NotificationRule, NotificationSettings};

use super::super::app::{App, Editor, Overlay, cycle};
use super::Reply;
use super::notifications_preview::{DeviceRulesSheet, DigestPreviewView};

const EVENTS: [&str; 5] = ["all", "needsInput", "done", "failed", "paused"];
const CHANNELS: [&str; 3] = ["push", "inApp", "off"];
const RULE_FIELDS: [NotifyField; 6] = [
    NotifyField::Bot,
    NotifyField::Event,
    NotifyField::Channel,
    NotifyField::QuietStart,
    NotifyField::QuietEnd,
    NotifyField::Enabled,
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NotifyField {
    Bot,
    Event,
    Channel,
    QuietStart,
    QuietEnd,
    Enabled,
}

impl NotifyField {
    pub fn label(self) -> &'static str {
        match self {
            Self::Bot => "bot",
            Self::Event => "event",
            Self::Channel => "channel",
            Self::QuietStart => "quiet from",
            Self::QuietEnd => "quiet until",
            Self::Enabled => "enabled",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NotifyRow {
    Timezone,
    QuietStart,
    QuietEnd,
    Digest,
    DigestHour,
    /// Open the daily summary's preview (what it will send).
    PreviewSummary,
    Device(usize),
    Rule(usize, NotifyField),
}

/// A device's own override, edited as its own four fields.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DeviceField {
    Channel,
    Digest,
    QuietStart,
    QuietEnd,
}

impl DeviceField {
    pub fn label(self) -> &'static str {
        match self {
            Self::Channel => "channel",
            Self::Digest => "summary",
            Self::QuietStart => "quiet from",
            Self::QuietEnd => "quiet until",
        }
    }
}

const DEVICE_FIELDS: [DeviceField; 4] =
    [DeviceField::Channel, DeviceField::Digest, DeviceField::QuietStart, DeviceField::QuietEnd];

/// The document being edited, the pending alert count and what the last save said.
pub struct NotifySheet {
    pub settings: NotificationSettings,
    pub pending: usize,
    /// The held alerts, for the summary preview.
    pub pending_items: Vec<crate::store::sync::DigestItem>,
    /// The devices an alert can reach, so each override names its target.
    pub devices: Vec<(String, String)>,
    pub cursor: usize,
    /// The time zone being typed; `None` while the list takes keys.
    pub editing: Option<Editor>,
    pub loading: bool,
    pub saving: bool,
    pub dirty: bool,
    pub error: Option<String>,
}

impl Default for NotifySheet {
    fn default() -> Self {
        Self::new()
    }
}

impl NotifySheet {
    pub fn new() -> Self {
        Self {
            settings: NotificationSettings::default(),
            pending: 0,
            pending_items: Vec::new(),
            devices: Vec::new(),
            cursor: 0,
            editing: None,
            loading: true,
            saving: false,
            dirty: false,
            error: None,
        }
    }

    /// Every selectable row: the global settings, a device per override, then each rule's fields.
    pub fn rows(&self) -> Vec<NotifyRow> {
        let mut rows = vec![NotifyRow::Timezone, NotifyRow::QuietStart, NotifyRow::QuietEnd, NotifyRow::Digest];
        if self.settings.digest == "daily" {
            rows.push(NotifyRow::DigestHour);
        }
        if self.pending > 0 {
            rows.push(NotifyRow::PreviewSummary);
        }
        for index in 0..self.settings.device_rules.len() {
            rows.push(NotifyRow::Device(index));
        }
        for index in 0..self.settings.rules.len() {
            rows.extend(RULE_FIELDS.map(|field| NotifyRow::Rule(index, field)));
        }
        rows
    }

    pub fn current(&self) -> Option<NotifyRow> {
        self.rows().get(self.cursor).copied()
    }

    /// The selected rule's index, for adding and removing while it is in view.
    pub fn selected_rule(&self) -> Option<usize> {
        match self.current() {
            Some(NotifyRow::Rule(index, _)) => Some(index),
            _ => None,
        }
    }

    fn clamp(&mut self) {
        self.cursor = self.cursor.min(self.rows().len().saturating_sub(1));
    }

    /// One step through the selected value: left/h back, right/l forward.
    pub fn cycle(&mut self, app: &App, delta: isize) {
        let Some(row) = self.current() else { return };
        match row {
            NotifyRow::Timezone | NotifyRow::PreviewSummary => {}
            NotifyRow::QuietStart => {
                self.settings.quiet_start = next_time(self.settings.quiet_start, delta);
            }
            NotifyRow::QuietEnd => {
                self.settings.quiet_end = next_time(self.settings.quiet_end, delta);
            }
            NotifyRow::Digest => {
                self.settings.digest = if self.settings.digest == "daily" { "off" } else { "daily" }.into();
                self.clamp();
            }
            NotifyRow::DigestHour => {
                let hour = usize::try_from(self.settings.digest_hour).unwrap_or(9);
                self.settings.digest_hour = u32::try_from(cycle_usize(hour, delta, 24)).unwrap_or(0);
            }
            NotifyRow::Device(index) => self.cycle_device(index, delta),
            NotifyRow::Rule(index, field) => self.cycle_rule(app, index, field, delta),
        }
        if !matches!(row, NotifyRow::Timezone | NotifyRow::PreviewSummary) {
            self.dirty = true;
        }
    }

    /// One device's row shows its channel; left/right cycles Shared, Notification, In app, Off.
    fn cycle_device(&mut self, index: usize, delta: isize) {
        let Some(rule) = self.settings.device_rules.get_mut(index) else { return };
        let choices = ["", "push", "inApp", "off"];
        let at = choices.iter().position(|channel| *channel == rule.channel).unwrap_or(0);
        choices[cycle_usize(at, delta, choices.len())].clone_into(&mut rule.channel);
    }

    /// The selected device's index, for its own sheet.
    pub fn selected_device(&self) -> Option<usize> {
        match self.current() {
            Some(NotifyRow::Device(index)) => Some(index),
            _ => None,
        }
    }

    /// Sets one field of the device at `index` to the next value: the per-device sheet's keys.
    pub fn cycle_device_field(&mut self, index: usize, field: DeviceField, delta: isize) {
        let Some(rule) = self.settings.device_rules.get_mut(index) else { return };
        match field {
            DeviceField::Channel => {
                let choices = ["", "push", "inApp", "off"];
                let at = choices.iter().position(|channel| *channel == rule.channel).unwrap_or(0);
                choices[cycle_usize(at, delta, choices.len())].clone_into(&mut rule.channel);
            }
            DeviceField::Digest => {
                let choices = ["", "off", "daily"];
                let at = choices.iter().position(|digest| *digest == rule.digest).unwrap_or(0);
                choices[cycle_usize(at, delta, choices.len())].clone_into(&mut rule.digest);
            }
            DeviceField::QuietStart => rule.quiet_start = next_time(rule.quiet_start, delta),
            DeviceField::QuietEnd => rule.quiet_end = next_time(rule.quiet_end, delta),
        }
        self.dirty = true;
    }

    /// Adds an override for `device` with empty fields, which keeps the shared rules until
    /// one is chosen.
    pub fn add_device(&mut self, device: &str, name: &str) {
        if self.settings.device_rules.iter().any(|rule| rule.device == device) {
            return;
        }
        self.settings.device_rules.push(crate::store::sync::DeviceRuleOverride {
            device: device.to_owned(),
            name: name.to_owned(),
            ..Default::default()
        });
        self.cursor = self
            .rows()
            .iter()
            .position(|row| matches!(row, NotifyRow::Device(index) if *index + 1 == self.settings.device_rules.len()))
            .unwrap_or(self.cursor);
        self.dirty = true;
    }

    /// Forgets the selected device's override; it follows the shared rules again.
    pub fn delete_device(&mut self) {
        let Some(index) = self.selected_device() else { return };
        if index < self.settings.device_rules.len() {
            self.settings.device_rules.remove(index);
            self.cursor = self.cursor.saturating_sub(1).min(self.rows().len().saturating_sub(1));
            self.dirty = true;
        }
    }

    fn cycle_rule(&mut self, app: &App, index: usize, field: NotifyField, delta: isize) {
        let Some(rule) = self.settings.rules.get_mut(index) else { return };
        match field {
            NotifyField::Bot => {
                let mut ids: Vec<Option<String>> = vec![None];
                let mut bots: Vec<&super::super::app::Bot> = app.bots.values().filter(|bot| !bot.hidden).collect();
                bots.sort_by(|a, b| a.name.cmp(&b.name));
                ids.extend(bots.into_iter().map(|bot| Some(bot.id.clone())));
                let at = ids.iter().position(|id| id == &rule.bot_id).unwrap_or(0);
                rule.bot_id = ids[cycle_usize(at, delta, ids.len())].clone();
            }
            NotifyField::Event => {
                let at = EVENTS.iter().position(|event| *event == rule.event).unwrap_or(0);
                EVENTS[cycle_usize(at, delta, EVENTS.len())].clone_into(&mut rule.event);
            }
            NotifyField::Channel => {
                let at = CHANNELS.iter().position(|channel| *channel == rule.channel).unwrap_or(0);
                CHANNELS[cycle_usize(at, delta, CHANNELS.len())].clone_into(&mut rule.channel);
            }
            NotifyField::QuietStart => rule.quiet_start = next_time(rule.quiet_start, delta),
            NotifyField::QuietEnd => rule.quiet_end = next_time(rule.quiet_end, delta),
            NotifyField::Enabled => rule.enabled = !rule.enabled,
        }
    }

    /// A new rule for the first bot in view, every event, as a notification.
    pub fn add_rule(&mut self, app: &App) {
        let bot = {
            let mut bots: Vec<&super::super::app::Bot> = app.bots.values().filter(|bot| !bot.hidden).collect();
            bots.sort_by(|a, b| a.name.cmp(&b.name));
            bots.first().map(|bot| bot.id.clone())
        };
        self.settings.rules.push(NotificationRule {
            id: uuid::Uuid::new_v4().to_string(),
            bot_id: bot,
            event: "all".into(),
            channel: "push".into(),
            quiet_start: None,
            quiet_end: None,
            enabled: true,
        });
        self.cursor = self
            .rows()
            .iter()
            .position(|row| matches!(row, NotifyRow::Rule(index, NotifyField::Bot) if *index + 1 == self.settings.rules.len()))
            .unwrap_or_else(|| self.rows().len().saturating_sub(1));
        self.dirty = true;
    }

    /// Removes the rule the cursor is on; the global rows stay as they are.
    pub fn delete_rule(&mut self) {
        let Some(index) = self.selected_rule() else { return };
        if index < self.settings.rules.len() {
            self.settings.rules.remove(index);
            self.cursor = self.cursor.saturating_sub(RULE_FIELDS.len()).min(self.rows().len().saturating_sub(1));
            self.dirty = true;
        }
    }

    pub fn start_timezone(&mut self) {
        self.editing = Some(Editor::with(&self.settings.timezone));
    }

    pub fn commit_timezone(&mut self, editor: Editor) {
        self.settings.timezone = editor.text.trim().to_owned();
        self.dirty = true;
    }
}

/// The 30-minute choices plus Off; a value from another client that isn't on the grid
/// stays selectable so opening the sheet never changes it by itself.
fn times(current: Option<u32>) -> Vec<Option<u32>> {
    let mut choices = vec![None];
    choices.extend((0..48).map(|index| Some(index * 30)));
    if let Some(minute) = current
        && !choices.contains(&Some(minute))
    {
        choices.push(Some(minute));
        choices.sort();
        choices.dedup();
    }
    choices
}

fn next_time(current: Option<u32>, delta: isize) -> Option<u32> {
    let choices = times(current);
    let at = choices.iter().position(|choice| *choice == current).unwrap_or(0);
    choices[cycle_usize(at, delta, choices.len())]
}

fn cycle_usize(at: usize, delta: isize, len: usize) -> usize {
    if len == 0 { 0 } else { cycle(at, delta, len) }
}

/// `08:30`, or Off when the window is turned off.
pub fn time_label(minute: Option<u32>) -> String {
    match minute {
        None => "Off".into(),
        Some(minute) => format!("{:02}:{:02}", minute / 60, minute % 60),
    }
}

pub fn event_label(event: &str) -> &'static str {
    match event {
        "needsInput" => "Needs input",
        "done" => "Finished",
        "failed" => "Failed",
        "paused" => "Paused",
        _ => "Every event",
    }
}

pub fn channel_label(channel: &str) -> &'static str {
    match channel {
        "inApp" => "In app only",
        "off" => "Off",
        _ => "Notification",
    }
}

impl App {
    pub(in crate::tui) fn open_notifications(&mut self) {
        self.overlays.push(Overlay::Notifications(Box::new(NotifySheet::new())));
        self.sheet("notificationRules", json!({}), Reply::Notifications);
    }

    pub(in crate::tui) fn notifications_key(&mut self, mut sheet: Box<NotifySheet>, k: KeyEvent) -> Option<Overlay> {
        if let Some(mut editor) = sheet.editing.take() {
            match k.code {
                KeyCode::Esc => {}
                KeyCode::Enter => sheet.commit_timezone(editor),
                _ => {
                    editor.key(k);
                    sheet.editing = Some(editor);
                }
            }
            return Some(Overlay::Notifications(sheet));
        }
        let rows = sheet.rows();
        match k.code {
            KeyCode::Esc | KeyCode::Char('q') => return None,
            KeyCode::Down | KeyCode::Char('j') => sheet.cursor = (sheet.cursor + 1).min(rows.len().saturating_sub(1)),
            KeyCode::Up | KeyCode::Char('k') => sheet.cursor = sheet.cursor.saturating_sub(1),
            KeyCode::Left | KeyCode::Char('h') => sheet.cycle(self, -1),
            KeyCode::Right | KeyCode::Char('l') | KeyCode::Char(' ') => sheet.cycle(self, 1),
            KeyCode::Enter => match sheet.current() {
                Some(NotifyRow::Timezone) => sheet.start_timezone(),
                Some(NotifyRow::PreviewSummary) => {
                    let preview = DigestPreviewView::of(&sheet.pending_items);
                    self.overlays.push(Overlay::Notifications(sheet));
                    self.overlays.push(Overlay::DigestPreview(preview));
                    return None;
                }
                Some(NotifyRow::Device(index)) => {
                    let rule = sheet.settings.device_rules.get(index).cloned();
                    self.overlays.push(Overlay::Notifications(sheet));
                    if let Some(rule) = rule {
                        self.overlays.push(Overlay::DeviceRules(Box::new(DeviceRulesSheet::at(index, rule))));
                    }
                    return None;
                }
                _ => sheet.cycle(self, 1),
            },
            KeyCode::Char('n') => sheet.add_rule(self),
            KeyCode::Char('x') => {
                if sheet.selected_device().is_some() {
                    sheet.delete_device();
                } else {
                    sheet.delete_rule();
                }
            }
            // A device with no override yet gets one that starts on the shared rules.
            KeyCode::Char('d') => {
                let next = sheet
                    .devices
                    .iter()
                    .find(|(key, _)| !sheet.settings.device_rules.iter().any(|rule| &rule.device == key))
                    .cloned();
                if let Some((key, name)) = next {
                    sheet.add_device(&key, &name);
                } else {
                    self.flash("Every device already has its own rule");
                }
            }
            KeyCode::Char('r') => {
                sheet.loading = true;
                sheet.error = None;
                self.sheet("notificationRules", json!({}), Reply::Notifications);
            }
            KeyCode::Char('s') if !sheet.saving => {
                sheet.saving = true;
                sheet.error = None;
                self.sheet("setNotificationRules", json!({"settings": sheet.settings.clone()}), Reply::Notifications);
            }
            _ => {}
        }
        Some(Overlay::Notifications(sheet))
    }

    pub(in crate::tui) fn notifications_loaded(&mut self, value: &serde_json::Value) {
        let Some(Overlay::Notifications(sheet)) =
            self.overlays.iter_mut().rev().find(|overlay| matches!(overlay, Overlay::Notifications(_)))
        else {
            return;
        };
        if let Ok(settings) = serde_json::from_value::<NotificationSettings>(value["settings"].clone()) {
            sheet.settings = settings;
        }
        sheet.pending = value["pending"].as_array().map_or(0, |items| items.len());
        sheet.pending_items = value["pending"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|item| serde_json::from_value(item.clone()).ok())
            .collect();
        // The devices an alert can reach: the host sends each one's key and name.
        sheet.devices = value["devices"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|device| Some((device["key"].as_str()?.to_owned(), device["name"].as_str()?.to_owned())))
            .collect();
        sheet.loading = false;
        sheet.saving = false;
        sheet.dirty = false;
        sheet.error = None;
        sheet.cursor = sheet.cursor.min(sheet.rows().len().saturating_sub(1));
    }
}
