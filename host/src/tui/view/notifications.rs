//! The notification rules sheet: the computer's shared document, its pending summary and
//! one selectable row per setting. Values cycle in place; the time zone is typed.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use super::super::app::App;
use super::super::l10n::tr;
use super::super::manage::{NotifyField, NotifyRow, NotifySheet, channel_label, event_label, time_label};
use super::buffer::{centered, frame_box, put, restyle};
use super::overlay::input_line;
use super::style::theme;

pub(super) fn notifications(buf: &mut Buffer, area: Rect, app: &App, sheet: &NotifySheet) {
    let t = theme();
    let r = centered(area, 88, area.height.saturating_sub(4).min(34));
    let title = tr("Notification rules");
    let inner = frame_box(buf, r, t.text, t.panel, Some((title.as_ref(), t.text)));
    if inner.height < 6 {
        return;
    }
    let mut y = inner.y;
    put(
        buf,
        inner.x,
        y,
        inner.width,
        tr("Per bot and event; the most specific rule wins. A daily summary replaces individual notifications.")
            .as_ref(),
        t.secondary.patch(t.panel),
    );
    y += 1;
    if sheet.pending > 0 {
        put(
            buf,
            inner.x,
            y,
            inner.width,
            &format!("{} waiting for the next summary.", sheet.pending),
            t.secondary.patch(t.panel),
        );
        y += 1;
    }
    y += 1;

    let rows = sheet.rows();
    let room = usize::from(inner.height).saturating_sub(5).max(1);
    let off = sheet.cursor.saturating_sub(room.saturating_sub(1));
    let selected = sheet.current();
    for row in rows.iter().skip(off).take(room) {
        if y >= inner.bottom() - 2 {
            break;
        }
        let here = selected == Some(*row);
        if here {
            restyle(buf, Rect::new(inner.x - 1, y, inner.width + 2, 1), t.sel);
        }
        let base = if here { t.sel } else { t.panel };
        let label = row_label(*row);
        put(buf, inner.x, y, 24, tr(&label).as_ref(), t.secondary.patch(base));
        if here && *row == NotifyRow::Timezone && sheet.editing.is_some() {
            let field = Rect::new(inner.x + 24, y, inner.width.saturating_sub(24), 1);
            if let Some(editor) = &sheet.editing {
                input_line(buf, field, y, editor, "This computer's zone", true, false);
            }
        } else {
            let value = row_value(app, sheet, *row);
            put(buf, inner.x + 24, y, inner.width.saturating_sub(24), &value, t.text.patch(base));
        }
        y += 1;
        // One blank line after a rule's last field keeps the rules apart without a header.
        if matches!(row, NotifyRow::Rule(_, NotifyField::Enabled)) {
            y += 1;
        }
    }

    let by = inner.bottom() - 1;
    if let Some(error) = &sheet.error {
        put(buf, inner.x, by.saturating_sub(1), inner.width, tr(error).as_ref(), t.red.patch(t.panel));
    } else if sheet.saving {
        put(buf, inner.x, by.saturating_sub(1), inner.width, tr("Saving…").as_ref(), t.secondary.patch(t.panel));
    } else if sheet.dirty {
        put(
            buf,
            inner.x,
            by.saturating_sub(1),
            inner.width,
            tr("Unsaved changes: s saves them").as_ref(),
            t.secondary.patch(t.panel),
        );
    }
    let keys = if sheet.editing.is_some() {
        "enter keep  esc cancel"
    } else {
        "↑↓ move  ←→ change  enter edit  n add  x remove  s save  esc close"
    };
    put(buf, inner.x, by, inner.width, tr(keys).as_ref(), t.dim.patch(t.panel));
}

fn row_label(row: NotifyRow) -> String {
    match row {
        NotifyRow::Timezone => "Time zone".into(),
        NotifyRow::QuietStart => "Quiet from".into(),
        NotifyRow::QuietEnd => "Quiet until".into(),
        NotifyRow::Digest => "Summary".into(),
        NotifyRow::DigestHour => "Summary at".into(),
        NotifyRow::Rule(index, field) => format!("Rule {} · {}", index + 1, field.label()),
    }
}

fn row_value(app: &App, sheet: &NotifySheet, row: NotifyRow) -> String {
    let settings = &sheet.settings;
    match row {
        NotifyRow::Timezone => {
            if settings.timezone.is_empty() {
                "This computer's zone".into()
            } else {
                settings.timezone.clone()
            }
        }
        NotifyRow::QuietStart => time_label(settings.quiet_start),
        NotifyRow::QuietEnd => time_label(settings.quiet_end),
        NotifyRow::Digest => {
            if settings.digest == "daily" {
                "One daily summary".into()
            } else {
                "Individual notifications".into()
            }
        }
        NotifyRow::DigestHour => format!("{:02}:00", settings.digest_hour),
        NotifyRow::Rule(index, field) => {
            let Some(rule) = settings.rules.get(index) else { return String::new() };
            match field {
                NotifyField::Bot => rule
                    .bot_id
                    .as_deref()
                    .and_then(|id| app.bots.get(id))
                    .map_or_else(|| "All bots".into(), |bot| bot.name.clone()),
                NotifyField::Event => event_label(&rule.event).into(),
                NotifyField::Channel => channel_label(&rule.channel).into(),
                NotifyField::QuietStart => time_label(rule.quiet_start),
                NotifyField::QuietEnd => time_label(rule.quiet_end),
                NotifyField::Enabled => {
                    if rule.enabled {
                        "On".into()
                    } else {
                        "Off".into()
                    }
                }
            }
        }
    }
}
