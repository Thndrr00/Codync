//! Two small sheets over the notification rules: the daily summary's preview (what the
//! next push will say) and one device's own override. Both read the same document the
//! rules sheet edits and save through `setNotificationRules`, so the terminal never keeps
//! a copy of its own.

use crossterm::event::{KeyCode, KeyEvent};

use crate::store::sync::DigestItem;

use super::super::app::{App, Overlay};
use super::{DeviceField, NotifySheet, Reply};

/// The lines a summary will carry, built the same way the host's `digest_summary` is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DigestPreviewView {
    pub title: String,
    pub lines: Vec<String>,
}

impl DigestPreviewView {
    /// `items` are the held alerts, oldest first; the preview keeps the newest lines.
    pub fn of(items: &[DigestItem]) -> Self {
        if items.is_empty() {
            return Self { title: String::new(), lines: Vec::new() };
        }
        let mut bots: Vec<&str> = Vec::new();
        for item in items {
            if !bots.contains(&item.bot_name.as_str()) {
                bots.push(item.bot_name.as_str());
            }
        }
        bots.truncate(3);
        let count = items.len();
        let plural = if count == 1 { "update" } else { "updates" };
        let title = if bots.len() == 1 {
            format!("{} · {count} {plural}", bots[0])
        } else {
            format!("{count} {plural} from your bots")
        };
        let lines =
            items
                .iter()
                .rev()
                .take(3)
                .map(|item| {
                    if item.body.is_empty() { format!("{}: {}", item.bot_name, item.title) } else { item.body.clone() }
                })
                .collect();
        Self { title, lines }
    }
}

/// One device's channel, summary and window, edited as its own list.
pub struct DeviceRulesSheet {
    /// The device's position in the rules sheet's `device_rules`.
    pub index: usize,
    /// A copy of the rule being edited, so the sheet draws on its own and every change is
    /// written back to the rules sheet below it.
    pub rule: crate::store::sync::DeviceRuleOverride,
    pub cursor: usize,
    pub error: Option<String>,
}

impl DeviceRulesSheet {
    pub fn at(index: usize, rule: crate::store::sync::DeviceRuleOverride) -> Self {
        Self { index, rule, cursor: 0, error: None }
    }
}

impl App {
    pub(in crate::tui) fn digest_preview_key(&mut self, preview: DigestPreviewView, k: KeyEvent) -> Option<Overlay> {
        // Nothing to edit here: only Esc closes it, in the overlay dispatch.
        if matches!(k.code, KeyCode::Esc | KeyCode::Char('q')) { None } else { Some(Overlay::DigestPreview(preview)) }
    }

    pub(in crate::tui) fn device_rules_key(
        &mut self,
        mut sheet: Box<DeviceRulesSheet>,
        k: KeyEvent,
    ) -> Option<Overlay> {
        let fields = [DeviceField::Channel, DeviceField::Digest, DeviceField::QuietStart, DeviceField::QuietEnd];
        match k.code {
            KeyCode::Esc | KeyCode::Char('q') => {
                // Back to the rules sheet, saving what changed for the device.
                self.save_notification_overrides();
                None
            }
            KeyCode::Down | KeyCode::Char('j') => sheet.cursor = (sheet.cursor + 1).min(fields.len() - 1),
            KeyCode::Up | KeyCode::Char('k') => sheet.cursor = sheet.cursor.saturating_sub(1),
            KeyCode::Left | KeyCode::Char('h') => self.cycle_device_field(&mut sheet, fields[sheet.cursor], -1),
            KeyCode::Right | KeyCode::Char('l') | KeyCode::Char(' ') | KeyCode::Enter => {
                self.cycle_device_field(&mut sheet, fields[sheet.cursor], 1)
            }
            _ => {}
        }
        Some(Overlay::DeviceRules(sheet))
    }

    /// One step through a field: the rules sheet's document below takes the value, and the
    /// device sheet's copy mirrors it for its own draw.
    fn cycle_device_field(&mut self, sheet: &mut Box<DeviceRulesSheet>, field: DeviceField, delta: isize) {
        let index = sheet.index;
        if let Some(Overlay::Notifications(rules)) =
            self.overlays.iter_mut().find(|overlay| matches!(overlay, Overlay::Notifications(_)))
        {
            rules.cycle_device_field(index, field, delta);
            if let Some(saved) = rules.settings.device_rules.get(index) {
                sheet.rule = saved.clone();
                rules.dirty = true;
            }
        }
    }

    /// Sends the open rules sheet's document, keeping the person on the device sheet.
    fn save_notification_overrides(&mut self) {
        let settings = self.overlays.iter().rev().find_map(|overlay| match overlay {
            Overlay::Notifications(sheet) => Some(sheet.settings.clone()),
            _ => None,
        });
        if let Some(settings) = settings {
            self.sheet("setNotificationRules", serde_json::json!({"settings": settings}), Reply::Notifications);
        }
    }
}

/// The labels a row shows: `Now`, `Shared`, and the chosen value.
pub fn device_value(rule: Option<&crate::store::sync::DeviceRuleOverride>, field: DeviceField) -> String {
    let Some(rule) = rule else { return "Shared".into() };
    match field {
        DeviceField::Channel => match rule.channel.as_str() {
            "push" => "Notification".into(),
            "inApp" => "In app only".into(),
            "off" => "Off".into(),
            _ => "Shared".into(),
        },
        DeviceField::Digest => match rule.digest.as_str() {
            "daily" => "One daily summary".into(),
            "off" => "No summary".into(),
            _ => "Shared".into(),
        },
        DeviceField::QuietStart => super::time_label(rule.quiet_start),
        DeviceField::QuietEnd => super::time_label(rule.quiet_end),
    }
}

/// The device's name from the sheet's list, or its key.
pub fn device_name(sheet: &NotifySheet, index: usize) -> String {
    let Some(rule) = sheet.settings.device_rules.get(index) else { return String::new() };
    if rule.name.is_empty() { rule.device.clone() } else { rule.name.clone() }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(bot: &str, body: &str, title: &str) -> DigestItem {
        DigestItem {
            bot_id: bot.to_lowercase(),
            bot_name: bot.into(),
            kind: "done".into(),
            title: title.into(),
            body: body.into(),
            from: None,
            at: 1,
        }
    }

    #[test]
    fn the_summary_preview_names_the_bots_and_keeps_the_newest_three_lines() {
        let preview = DigestPreviewView::of(&[
            item("Builder", "first", "Finished"),
            item("Reviewer", "second", "Tests"),
            item("Builder", "third", "More"),
            item("Docs", "fourth", "Docs"),
        ]);
        assert_eq!(preview.title, "4 updates from your bots");
        assert_eq!(preview.lines, ["fourth", "third", "second"]);
        let one = DigestPreviewView::of(&[item("Builder", "done", "Finished")]);
        assert_eq!(one.title, "Builder · 1 updates");
        assert_eq!(one.lines, ["done"]);
        assert_eq!(DigestPreviewView::of(&[]), DigestPreviewView { title: String::new(), lines: Vec::new() });
    }

    #[test]
    fn a_line_without_a_body_names_the_bot_and_notice() {
        let preview = DigestPreviewView::of(&[item("Builder", "", "Finished")]);
        assert_eq!(preview.lines, ["Builder: Finished"]);
    }
}
