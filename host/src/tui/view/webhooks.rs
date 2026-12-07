//! Event webhooks: each address, the kinds it receives and its last delivery. The list takes keys
//! to add, edit or remove one; the form edits the address, the secret and the kinds, with the text
//! fields drawn in place so the cursor shows while typing.

use ratatui::buffer::Buffer;
use ratatui::layout::{Position, Rect};

use super::super::app::{App, Editor};
use super::super::l10n::tr;
use super::super::manage::{KINDS, WebhookField, WebhookMode, Webhooks, kind_label, subscriptions};
use super::buffer::{centered, frame_box, hline, put, restyle};
use super::md::width as w;
use super::overlay::input_line;
use super::style::theme;
use super::{set_cursor, u};

pub(super) fn webhooks(buf: &mut Buffer, area: Rect, _app: &App, s: &Webhooks) {
    let t = theme();
    let r = centered(area, 92, area.height.saturating_sub(4).min(32));
    let title = tr("Event webhooks");
    let inner = frame_box(buf, r, t.text, t.panel, Some((title.as_ref(), t.text)));
    if inner.height < 6 {
        return;
    }
    let (footer, cursor) = match s.mode {
        WebhookMode::List => (list(buf, inner, s), None),
        WebhookMode::Form => form(buf, inner, s),
    };
    hline(buf, inner.x, inner.bottom() - 2, inner.width, t.dim.patch(t.panel));
    put(buf, inner.x, inner.bottom() - 1, inner.width, footer, t.dim.patch(t.panel));
    if let Some(cursor) = cursor {
        set_cursor(cursor);
    }
}

/// The saved webhooks, one row each, with the selected one highlighted; answers the footer.
fn list(buf: &mut Buffer, inner: Rect, s: &Webhooks) -> &'static str {
    let t = theme();
    let Some(data) = &s.data else {
        put(buf, inner.x, inner.y, inner.width, tr("Reading the saved webhooks…").as_ref(), t.dim.patch(t.panel));
        return " esc closes";
    };
    let saved = subscriptions(data);
    if saved.is_empty() {
        put(
            buf,
            inner.x,
            inner.y,
            inner.width,
            tr("No webhooks yet: n adds one.").as_ref(),
            t.secondary.patch(t.panel),
        );
    }
    let mut y = inner.y;
    let room = usize::from(inner.height).saturating_sub(4).max(1);
    let off = s.scroll.min(saved.len().saturating_sub(room));
    for (index, subscription) in saved.iter().enumerate().skip(off).take(room) {
        if y + 1 >= inner.bottom() - 2 {
            break;
        }
        let here = index == s.selected;
        if here {
            restyle(buf, Rect::new(inner.x - 1, y, inner.width + 2, 2), t.sel);
        }
        let base = if here { t.sel } else { t.panel };
        let url = subscription["url"].as_str().unwrap_or_default();
        put(buf, inner.x, y, 2, if here { "▸" } else { " " }, t.secondary.patch(base));
        put(buf, inner.x + 2, y, inner.width.saturating_sub(2), url, t.text.patch(base));
        put(buf, inner.x + 4, y + 1, inner.width.saturating_sub(4), &detail(subscription), t.secondary.patch(base));
        y += 2;
    }
    if s.confirm.is_some() {
        " remove this webhook? y confirms · any other key keeps it"
    } else {
        " n new · ↑↓ choose · e edit · x remove · r refresh · esc closes"
    }
}

/// One webhook's form: the address and secret fields, a switch per kind, and the footer.
fn form(buf: &mut Buffer, inner: Rect, s: &Webhooks) -> (&'static str, Option<Position>) {
    let t = theme();
    let mut y = inner.y;
    let mut cursor = None;
    let label = |field: WebhookField| if s.field == field { t.bold } else { t.secondary };
    // The address and the signing secret: the focused one shows its cursor and a placeholder.
    for (field, text, placeholder) in [
        (WebhookField::Url, &s.url, "https://example.com/codync"),
        (WebhookField::Secret, &s.secret, "At least 32 characters"),
    ] {
        let here = s.field == field;
        put(buf, inner.x, y, 18, tr(field_label(field)).as_ref(), label(field).patch(t.panel));
        let rect = Rect::new(inner.x + 18, y, inner.width.saturating_sub(18), 1);
        if here {
            cursor = Some(cursor_in(rect, y, text));
        }
        input_line(buf, rect, y, text, placeholder, here, false);
        y += 1;
    }
    y += 1;
    for (index, kind) in KINDS.iter().enumerate() {
        if y + 2 >= inner.bottom() - 2 {
            break;
        }
        let here = s.field == WebhookField::Kind(index);
        if here {
            restyle(buf, Rect::new(inner.x - 1, y, inner.width + 2, 1), t.sel);
        }
        let base = if here { t.sel } else { t.panel };
        let on = s.kinds.get(index).copied().unwrap_or(false);
        put(buf, inner.x, y, 4, if on { " [x]" } else { " [ ]" }, t.text.patch(base));
        put(buf, inner.x + 5, y, inner.width.saturating_sub(5), tr(kind_label(kind)).as_ref(), t.text.patch(base));
        y += 1;
    }
    (" tab field · space toggles a kind · enter saves · esc cancels", cursor)
}

fn field_label(field: WebhookField) -> &'static str {
    match field {
        WebhookField::Url => " Address",
        WebhookField::Secret => " Signing secret",
        WebhookField::Kind(_) => " Kind",
    }
}

/// Where the typed text's cursor sits in a one-line field, matching `input_line`'s drawing.
fn cursor_in(field: Rect, y: u16, editor: &Editor) -> Position {
    let before = w(&editor.text[..editor.cursor]);
    let room = usize::from(field.right().saturating_sub(field.x + 1));
    let skip = before.saturating_sub(room);
    Position::new(field.x + u(before - skip), y)
}

/// A subscription's kinds and its last delivery, for its row.
fn detail(subscription: &serde_json::Value) -> String {
    let kinds = subscription["events"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(serde_json::Value::as_str)
        .map(|kind| tr(kind_label(kind)).into_owned())
        .collect::<Vec<_>>()
        .join(" · ");
    let last = &subscription["lastDelivery"];
    if last.is_object() {
        let state = tr(if last["state"] == "delivered" { "delivered" } else { "failed" });
        return format!("{kinds} · {state}");
    }
    kinds
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_rows_detail_names_every_selected_kind_and_the_last_delivery() {
        let text = detail(&json!({"events": ["routine", "report"], "lastDelivery": {"state": "delivered", "at": 1}}));
        assert!(text.contains("Routine runs") && text.contains("Problem reports"), "{text}");
        assert!(text.contains("delivered"), "{text}");
        assert_eq!(detail(&json!({"events": []})), "");
    }

    #[test]
    fn the_cursor_sits_after_the_typed_text() {
        use ratatui::layout::Rect;
        let field = Rect::new(20, 0, 40, 1);
        assert_eq!(cursor_in(field, 3, &Editor::with("abc")), Position::new(23, 3));
        assert_eq!(cursor_in(field, 3, &Editor::default()), Position::new(20, 3));
    }
}
