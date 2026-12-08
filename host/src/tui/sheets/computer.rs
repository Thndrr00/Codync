use super::{Buffer, Rect, centered, footer, frame_box, input_line, put, row, s, theme, window};
use crate::tui::manage::computer::{ComputerMode, ComputerSheet};
use ratatui::widgets::{Paragraph, Widget, Wrap};
use std::fmt::Write as _;
pub fn draw(buf: &mut Buffer, area: Rect, sheet: &ComputerSheet) {
    let palette = theme();
    let inner = frame_box(buf, centered(area, 105, 34), palette.text, palette.panel, Some(("Computer", palette.text)));
    if inner.height < 8 {
        return;
    }
    put(
        buf,
        inner.x,
        inner.y,
        inner.width,
        [
            "[Status] Files Terminal Activity",
            "Status [Files] Terminal Activity",
            "Status Files [Terminal] Activity",
            "Status Files Terminal [Activity]",
        ][sheet.tab],
        palette.text,
    );
    let body = Rect::new(inner.x, inner.y + 2, inner.width, inner.height.saturating_sub(5));
    if sheet.mode == ComputerMode::Path || sheet.mode == ComputerMode::Site {
        input_line(
            buf,
            body,
            body.y,
            if sheet.mode == ComputerMode::Path { &sheet.path } else { &sheet.site },
            if sheet.mode == ComputerMode::Path {
                "Relative workspace folder"
            } else {
                "HTTPS website (never the secret)"
            },
            true,
            true,
        );
    } else if sheet.mode == ComputerMode::ConfirmCommand {
        Paragraph::new(format!(
            "Run on the REAL HOST?\n\n{}\n\nEnter confirms; Esc cancels. Limit: 30 seconds, 64 KiB per stream.",
            sheet.command.text
        ))
        .wrap(Wrap { trim: false })
        .style(palette.panel)
        .render(body, buf);
    } else if sheet.tab == 0 {
        let permissions = &sheet.state["permissions"];
        let text = format!(
            "Workspace: {}\n\n0 Master computer access: {}\n1 Desktop and browser: {}\n2 Workspace files: {}\n3 Shell commands: {}\n\nWho drives: {}\n\nThese gate Codync tools on the real host or in the bot's container, not independent harness tools.\nRevocation cancels pending work and owned commands; completed effects remain.\n\nRuns: {} · {} · w changes local/container.\n\nManual entry: {}\np: pause Codync tools, stop current bot work and type a secret yourself on the host.\nf: finish manual entry; a fresh bot snapshot is then required.\nVerify the website yourself. Never paste secrets in chat.",
            s(&sheet.state, "workspace"),
            sheet.state["enabled"],
            permissions["browser"],
            permissions["files"],
            permissions["shell"],
            driving(&sheet.state["screen"]["help"]),
            sheet.state["runtime"]["detail"].as_str().unwrap_or("on this computer"),
            if sheet.state["runtime"]["gvisorActive"] == true { "gVisor" } else { "" },
            sheet.state["screen"]["protectedEntry"]
        );
        let text = format!(
            "{text}\n\nResearch: {} · Slack: {}\nResearch keys: Windows Settings; Slack setup: local host.\nLocal Windows entry: b opens private browser; l fills saved login; c fills code.\nf closes it; h requests keeping sign-in in a blank window after closing all private pages. Unknown targets force whole-browser closure.",
            service_label(sheet.state["services"]["research"].as_str()),
            service_label(sheet.state["services"]["slack"].as_str())
        );
        let text = format!(
            "{text}\n\nLocal scripts: {} requests an hour; , and . change it. Over it, the local webhook address answers 429.",
            sheet.state["scriptLimit"]["perHour"].as_u64().unwrap_or_default()
        );
        let text = format!(
            "{text}\nLocal apps: {}/{} registered; a local safeguard on this computer, not a plan. < and > change it; past it a new app is refused, and an app a bot already has still updates.",
            sheet.state["localApps"]["count"].as_u64().unwrap_or_default(),
            sheet.state["localApps"]["limit"].as_u64().unwrap_or_default()
        );
        let text = format!(
            "{text}\nPlan cards: start by themselves {}; [ and ] change it.",
            plan_start_label(&sheet.state["planStart"])
        );
        Paragraph::new(text).wrap(Wrap { trim: false }).style(palette.panel).render(body, buf);
    } else if let Some(text) = &sheet.preview {
        Paragraph::new(text.as_str())
            .wrap(Wrap { trim: false })
            .scroll((sheet.scroll, 0))
            .style(palette.panel)
            .render(body, buf);
    } else if sheet.tab == 1 {
        put(
            buf,
            body.x,
            body.y,
            body.width,
            &format!("Folder: {} (press / to open; UTF-8 previews up to 128 KiB)", sheet.folder),
            palette.secondary,
        );
        let offset = window(sheet.cursor, usize::from(body.height.saturating_sub(1)));
        for (line, index) in (offset..sheet.rows.len()).take(usize::from(body.height.saturating_sub(1))).enumerate() {
            let entry = &sheet.rows[index];
            let y = body.y + 1 + u16::try_from(line).unwrap_or(0);
            let style = row(buf, body, y, index == sheet.cursor);
            put(
                buf,
                body.x,
                y,
                body.width,
                &format!(
                    "{}{}{}",
                    if entry["directory"] == true { "Folder: " } else { "" },
                    s(entry, "name"),
                    if entry["link"] == true { " (link; unavailable)" } else { "" }
                ),
                palette.text.patch(style),
            );
        }
    } else if sheet.tab == 2 {
        input_line(buf, body, body.y, &sheet.command, "Command on real host", true, true);
        if let Some(output) = &sheet.output {
            let text = format!("Exit: {}\n{}\n{}", output["exitCode"], s(output, "stdout"), s(output, "stderr"));
            Paragraph::new(text)
                .wrap(Wrap { trim: false })
                .render(Rect::new(body.x, body.y + 2, body.width, body.height.saturating_sub(2)), buf);
        }
    } else {
        let text = sheet.state["activity"].as_array().into_iter().flatten().fold(String::new(), |mut text, entry| {
            let _ = writeln!(
                text,
                "{} · {} · {} · {}{}",
                s(entry, "action"),
                s(entry, "result"),
                entry["createdAt"],
                s(entry, "detail"),
                if s(entry, "requestId").is_empty() { "" } else { " (takeover)" }
            );
            text
        });
        Paragraph::new(if text.is_empty() { "No computer activity recorded." } else { &text })
            .wrap(Wrap { trim: false })
            .scroll((sheet.scroll, 0))
            .style(palette.panel)
            .render(body, buf);
    }
    footer(
        buf,
        inner,
        sheet
            .error
            .as_deref()
            .or(sheet.busy.then_some("Waiting for host…"))
            .or(sheet.running.then_some("Command running; Status → 3 revokes shell and stops owned processes.")),
        "Tab page · Ctrl+R refresh · ↑↓ select/scroll · Enter open/run/confirm · t take control · g hand back · w local/container · , . local scripts · < > local apps · [ ] plan cards · Esc back/close",
    );
}

/// Who has the computer, in the same words every client uses.
fn driving(help: &Value) -> &'static str {
    if help["holder"] == "person" {
        "You are driving the computer."
    } else if help["requested"] == true {
        "The bot asked for help. Press t to take control."
    } else {
        "The bot is driving the computer."
    }
}
fn plan_start_label(state: &Value) -> String {
    match state["afterMs"].as_i64() {
        None => "when I press Start".to_owned(),
        Some(ms) if ms < 60_000 => format!("after {} s", ms / 1_000),
        Some(ms) => format!("after {} min", ms / 60_000),
    }
}
fn service_label(value: Option<&str>) -> &'static str {
    match value {
        Some("configured") => "configured",
        Some("notConfigured") => "not configured",
        _ => "unavailable; unlock host credentials to check",
    }
}
