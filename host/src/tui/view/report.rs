//! The report sheet: what will be sent, a screenshot path, and the reports kept on this computer.

use ratatui::buffer::Buffer;
use ratatui::layout::{Position, Rect};

use crate::tui::l10n::tr;
use crate::tui::manage::{ReportField, ReportSheet};
use crate::tui::md::truncate;

use super::{centered, composer_lines, frame_box, input_line, put, set_cursor, theme, u};

pub(in crate::tui) fn report(buf: &mut Buffer, area: Rect, sheet: &ReportSheet) {
    let t = theme();
    let r = centered(area, 90, 30);
    let title = tr("Report a problem");
    let inner = frame_box(buf, r, t.text, t.panel, Some((title.as_ref(), t.text)));
    let mut y = inner.y;
    let label = |on: bool| if on { t.bold } else { t.secondary }.patch(t.panel);
    put(buf, inner.x, y, inner.width, &tr("What went wrong? What did you expect?"), t.dim.patch(t.panel));
    y += 1;
    let area = Rect::new(inner.x, y, inner.width, 4);
    if sheet.description.text.is_empty() {
        put(buf, area.x, area.y, area.width, &tr("Describe what went wrong."), t.dim.patch(t.panel));
    } else {
        let (lines, cursor) = composer_lines(&sheet.description, usize::from(area.width.saturating_sub(1)).max(1));
        for (i, line) in lines.iter().take(usize::from(area.height)).enumerate() {
            put(buf, area.x, area.y + u(i), area.width, line, t.text.patch(t.panel));
        }
        if sheet.field == ReportField::Description {
            set_cursor(Position::new(area.x + u(cursor.0), area.y + u(cursor.1.min(usize::from(area.height - 1)))));
        }
    }
    y += 6;
    put(
        buf,
        inner.x,
        y,
        inner.width,
        &format!("{} {}", if sheet.include_errors { "[x]" } else { "[ ]" }, tr("Include recent errors")),
        label(sheet.field == ReportField::Errors),
    );
    y += 1;
    put(
        buf,
        inner.x,
        y,
        inner.width,
        &format!("{} {}", if sheet.include_log { "[x]" } else { "[ ]" }, tr("Include the end of the host log")),
        label(sheet.field == ReportField::Log),
    );
    y += 2;
    put(buf, inner.x, y, 14, &tr("Screenshot"), label(sheet.field == ReportField::Screenshot));
    input_line(
        buf,
        Rect::new(inner.x + 14, y, inner.width.saturating_sub(14), 1),
        y,
        &sheet.screenshot,
        &tr("Path to a PNG, JPEG or WebP (optional)"),
        sheet.field == ReportField::Screenshot,
        false,
    );
    y += 2;
    if let Some(preview) = &sheet.preview {
        let versions = &preview["versions"];
        put(
            buf,
            inner.x,
            y,
            inner.width,
            &truncate(
                &format!(
                    "Codync {} · app {} · {}",
                    versions["host"].as_str().unwrap_or("?"),
                    versions["app"].as_str().unwrap_or("?"),
                    preview["platform"].as_str().unwrap_or("?"),
                ),
                usize::from(inner.width),
            ),
            t.secondary.patch(t.panel),
        );
        let errors = preview["errors"].as_array().map_or(0, Vec::len);
        let lines = preview["diagnostics"]["log"].as_array().map_or(0, Vec::len);
        let shot = if sheet.screenshot.text.trim().is_empty() { "" } else { " · one screenshot" };
        put(
            buf,
            inner.x,
            y + 1,
            inner.width,
            &format!("{errors} recent errors · {lines} log lines{shot}"),
            t.dim.patch(t.panel),
        );
        y += 3;
    } else {
        y += 1;
    }
    let preview_on = sheet.field == ReportField::Preview;
    let send_on = sheet.field == ReportField::Send;
    let x = put(buf, inner.x, y, 14, " p Preview ", if preview_on { t.sel } else { t.btn }) + 1;
    let x = put(buf, x, y, 12, " s Send ", if send_on { t.sel } else { t.btn }) + 1;
    put(buf, x, y, inner.right().saturating_sub(x), "r retries a failed report", t.dim.patch(t.panel));
    y += 2;
    if let Some(error) = &sheet.error {
        put(buf, inner.x, y, inner.width, &truncate(error, usize::from(inner.width)), t.red.patch(t.panel));
    } else if let Some(status) = &sheet.status {
        put(buf, inner.x, y, inner.width, &truncate(status, usize::from(inner.width)), t.green.patch(t.panel));
    } else if sheet.busy.is_some() {
        put(buf, inner.x, y, inner.width, &tr("Working…"), t.amber.patch(t.panel));
    }
    y += 2;
    put(buf, inner.x, y, inner.width, &tr("Recent reports"), t.bold.patch(t.panel));
    y += 1;
    match sheet.reports.as_deref() {
        None => put(buf, inner.x, y, inner.width, &tr("Loading…"), t.dim.patch(t.panel)),
        Some([]) => put(buf, inner.x, y, inner.width, &tr("No reports yet."), t.secondary.patch(t.panel)),
        Some(reports) => {
            for report in reports.iter().take(4) {
                let (state, color) = crate::tui::manage::report_state(report);
                let when = report["at"].as_i64().map_or_else(String::new, |at| super::when(at));
                let text = format!("{} · {} · {}", when, report["description"].as_str().unwrap_or(""), tr(state));
                let style = match color {
                    "green" => t.green,
                    "amber" => t.amber,
                    "red" => t.red,
                    _ => t.dim,
                };
                put(buf, inner.x, y, inner.width, &truncate(&text, usize::from(inner.width)), style.patch(t.panel));
                y += 1;
            }
        }
    }
    let by = inner.bottom() - 1;
    put(buf, inner.x, by, inner.width, &tr("tab next field · enter acts · r retry · esc"), t.dim.patch(t.panel));
}
