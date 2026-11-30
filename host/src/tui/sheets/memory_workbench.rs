use super::{App, Buffer, Rect, centered, composer_lines, footer, frame_box, input_line, put, s, theme};
use crate::tui::manage::MemoryWorkbench;
use ratatui::widgets::{Paragraph, Widget, Wrap};

pub fn draw(buf: &mut Buffer, area: Rect, _app: &App, sheet: &MemoryWorkbench) {
    let palette = theme();
    let inner =
        frame_box(buf, centered(area, 110, 36), palette.text, palette.panel, Some(("Memory tools", palette.text)));
    if inner.height < 7 {
        return;
    }
    let body = Rect::new(inner.x, inner.y + 2, inner.width, inner.height.saturating_sub(5));
    let section = sheet.section();
    put(buf, inner.x, inner.y, inner.width, &s(&section, "title"), palette.text.patch(palette.panel));
    let keys = if sheet.confirming {
        let text = sheet.action.as_ref().map(|a| s(a, "confirmation")).unwrap_or_default();
        Paragraph::new(text).wrap(Wrap { trim: false }).style(palette.text.patch(palette.panel)).render(body, buf);
        "y confirm change · n/Esc keep editing"
    } else if let Some(action) = &sheet.action {
        let fields = action["fields"].as_array().cloned().unwrap_or_default();
        if let Some(field) = fields.get(sheet.field) {
            put(
                buf,
                body.x,
                body.y,
                body.width,
                &format!("{} · {} ({}/{})", s(action, "label"), s(field, "label"), sheet.field + 1, fields.len()),
                palette.text.patch(palette.panel),
            );
            if field["options"].as_array().is_some_and(|v| !v.is_empty()) {
                let label = field["options"]
                    .as_array()
                    .and_then(|v| v.iter().find(|v| s(v, "id") == sheet.fields[sheet.field].text))
                    .map(|v| s(v, "label"))
                    .unwrap_or_default();
                put(buf, body.x, body.y + 2, body.width, &label, palette.secondary.patch(palette.panel));
            } else {
                let editor = &sheet.fields[sheet.field];
                let (_, (_, y)) = composer_lines(editor, usize::from(body.width.max(1)));
                let offset = y.saturating_sub(usize::from(body.height.saturating_sub(4)));
                Paragraph::new(editor.text.as_str())
                    .wrap(Wrap { trim: false })
                    .scroll((u16::try_from(offset).unwrap_or(u16::MAX), 0))
                    .style(palette.text.patch(palette.panel))
                    .render(Rect::new(body.x, body.y + 2, body.width, body.height.saturating_sub(2)), buf);
                // Single-line inputs use the same cursor rendering as the other settings forms.
                if field["multiline"] != true {
                    input_line(buf, body, body.y + 2, editor, &s(field, "label"), true, true);
                }
            }
        } else {
            put(buf, body.x, body.y, body.width, &s(action, "label"), palette.text.patch(palette.panel));
        }
        "Tab field · ←→ choose · Enter new line · Ctrl+S apply · Esc cancel"
    } else if let Some(at) = sheet.picking {
        let choices = sheet.choices();
        let offset = at.saturating_sub(usize::from(body.height.saturating_sub(1)));
        for (i, choice) in choices.iter().enumerate().skip(offset).take(usize::from(body.height)) {
            let style = if i == at { palette.sel } else { palette.panel };
            put(
                buf,
                body.x,
                body.y + u16::try_from(i - offset).unwrap_or(0),
                body.width,
                &s(choice, "label"),
                palette.text.patch(style),
            );
        }
        if choices.is_empty() {
            put(buf, body.x, body.y, body.width, "No actions or links here.", palette.dim.patch(palette.panel));
        }
        "↑↓ pick action or linked note · Enter open · Esc back"
    } else {
        let node = sheet.node();
        let text = if sheet.busy {
            "Loading memory tools…".to_owned()
        } else if sheet.view.is_none() {
            "Refresh to load memory tools.".to_owned()
        } else if node.is_null() {
            format!("{}\n\nNothing here yet. Press a for available actions.", s(&section, "detail"))
        } else {
            format!(
                "{}\n\n{} · {}/{}\n{}\n\n{}",
                s(&section, "detail"),
                s(&node, "title"),
                sheet.node + 1,
                section["items"].as_array().map_or(0, Vec::len),
                s(&node, "detail"),
                s(&node, "text")
            )
        };
        Paragraph::new(text)
            .wrap(Wrap { trim: false })
            .scroll((u16::try_from(sheet.scroll).unwrap_or(u16::MAX), 0))
            .style(palette.text.patch(palette.panel))
            .render(body, buf);
        "←→ section · ↑↓ note · PgUp/PgDn scroll · a actions/links · r refresh · Esc close"
    };
    footer(buf, inner, sheet.error.as_deref(), if sheet.busy { "Waiting for host…" } else { keys });
}
