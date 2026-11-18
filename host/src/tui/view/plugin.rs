//! A plugin's details sheet: what its manifest says, its capabilities, and the owner's verdict.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};

use super::super::app::App;
use super::super::manage::PluginSheet;
use super::super::md;
use super::buffer::{centered, frame_box, hline, put, put_line, u};
use super::style::theme;

pub(super) fn plugin(buf: &mut Buffer, area: Rect, _app: &App, p: &PluginSheet) {
    let t = theme();
    let v = &p.plugin;
    let title = v["title"].as_str().filter(|t| !t.is_empty()).unwrap_or_else(|| v["id"].as_str().unwrap_or("Plugin"));
    let r = centered(area, 84, area.height.saturating_sub(4));
    let inner = frame_box(buf, r, t.text, t.panel, Some((title, t.text)));
    if inner.height < 6 {
        return;
    }
    let keys = if App::plugin_approvable(p) {
        " a approve · i install · n new · ↑↓ scroll · esc close"
    } else if v["approved"] == true && v["revoked"] != true {
        " x revoke · i install · n new · ↑↓ scroll · esc close"
    } else {
        " i install · n new · ↑↓ scroll · esc close"
    };
    hline(buf, inner.x, inner.bottom() - 2, inner.width, t.dim.patch(t.panel));
    put(buf, inner.x, inner.bottom() - 1, inner.width, keys, t.dim.patch(t.panel));

    let body = Rect::new(inner.x, inner.y, inner.width, inner.height - 2);
    let width = usize::from(body.width);
    let mut lines: Vec<Line> = Vec::new();
    let s = |k: &str| v[k].as_str().unwrap_or_default();
    let state = match (v["revoked"].as_bool(), v["approved"].as_bool(), v["installed"].as_bool()) {
        (Some(true), _, _) => "Revoked",
        (_, Some(true), _) => "Approved",
        (_, _, Some(true)) => "Quarantined",
        _ => "Not installed",
    };
    lines.push(Line::from(vec![
        Span::styled(" State  ", t.dim),
        Span::styled(state.to_owned(), if v["approved"] == true && v["revoked"] != true { t.green } else { t.amber }),
    ]));
    lines.push(Line::from(Span::styled(format!(" {} · {} · {}", s("id"), s("version"), s("kind")), t.bold)));
    let quarantine = if v["revoked"] == true {
        "Approval was taken back: this version is never used or installed again."
    } else if v["approved"] == true {
        "The owner approved these files. What it carries is installed and in use."
    } else if v["installed"] == true {
        "Quarantined: the files are here, but nothing runs them and nothing was installed."
    } else {
        "Nothing is installed from this entry. Install it again to review the files."
    };
    lines.extend(md::wrap(
        &[Span::styled(quarantine.to_owned(), t.secondary)],
        width,
        &[Span::raw(" ")],
        &[Span::raw(" ")],
    ));
    if !s("description").is_empty() {
        lines.push(Line::default());
        lines.extend(md::wrap(
            &[Span::styled(s("description").to_owned(), t.secondary)],
            width,
            &[Span::raw(" ")],
            &[Span::raw(" ")],
        ));
    }
    let list = |label: &str, values: Vec<String>| -> Vec<Line> {
        let mut out = vec![Line::from(Span::styled(format!(" {label}"), t.bold))];
        if values.is_empty() {
            out.push(Line::from(Span::styled("  none", t.dim)));
        }
        out.extend(values.into_iter().map(|value| Line::from(Span::styled(format!("  {value}"), t.secondary))));
        out
    };
    lines.push(Line::default());
    let capabilities: Vec<String> =
        v["capabilities"].as_array().into_iter().flatten().filter_map(|c| c.as_str().map(str::to_owned)).collect();
    lines.extend(list("Capabilities", capabilities));
    let inputs: Vec<String> = v["inputs"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|i| {
            format!(
                "{} ({}){}",
                i["label"].as_str().or(i["id"].as_str()).unwrap_or_default(),
                i["type"].as_str().unwrap_or("text"),
                if i["required"] == true { " · required" } else { "" }
            )
        })
        .collect();
    lines.extend(list("Inputs", inputs));
    if !s("path").is_empty() {
        lines.push(Line::from(Span::styled(format!(" Folder  {}", s("path")), t.dim)));
    }
    if !s("sha256").is_empty() {
        lines.push(Line::from(Span::styled(format!(" SHA-256  {}", s("sha256")), t.dim)));
    }
    let h = usize::from(body.height);
    let max = lines.len().saturating_sub(h);
    p.max_scroll.set(max);
    p.page.set(h);
    for (i, l) in lines.iter().skip(p.scroll.min(max)).take(h).enumerate() {
        put_line(buf, body.x, body.y + u(i), body.width, l);
    }
}
