use super::{Buffer, Rect, centered, footer, frame_box, input_line, put, row, s, theme, window};
use crate::tui::manage::computer::{ComputerMode, ComputerSheet};
use crate::tui::view::style::Theme;
use base64::Engine as _;
use image::GenericImageView as _;
use ratatui::layout::Position;
use ratatui::style::Color;
use ratatui::widgets::{Paragraph, Widget, Wrap};
use serde_json::Value;
use std::fmt::Write as _;

const TABS: [&str; 7] = ["Status", "Files", "Snapshots", "Git", "Terminal", "Health", "Activity"];

pub fn draw(buf: &mut Buffer, area: Rect, sheet: &ComputerSheet) {
    let palette = theme();
    let inner = frame_box(buf, centered(area, 110, 36), palette.text, palette.panel, Some(("Computer", palette.text)));
    if inner.height < 8 {
        return;
    }
    let mut tabs = String::new();
    for (index, name) in TABS.iter().enumerate() {
        if index == sheet.tab {
            let _ = write!(tabs, "[{name}] ");
        } else {
            let _ = write!(tabs, "{name} ");
        }
    }
    put(buf, inner.x, inner.y, inner.width, tabs.trim_end(), palette.text);
    let body = Rect::new(inner.x, inner.y + 2, inner.width, inner.height.saturating_sub(5));
    let mode = sheet.mode;
    if matches!(mode, ComputerMode::Path | ComputerMode::Site) {
        input_line(
            buf,
            body,
            body.y,
            if mode == ComputerMode::Path { &sheet.path } else { &sheet.site },
            if mode == ComputerMode::Path { "Relative workspace folder" } else { "HTTPS website (never the secret)" },
            true,
            true,
        );
    } else if mode == ComputerMode::SnapshotLabel {
        input_line(buf, body, body.y, &sheet.label, "Snapshot label", true, true);
    } else if mode == ComputerMode::SnapshotRetention {
        input_line(buf, body, body.y, &sheet.retention, "Snapshots to keep, then an optional age in days", true, true);
    } else if mode == ComputerMode::Commit {
        input_line(buf, body, body.y, &sheet.message, "Commit message", true, true);
    } else if mode == ComputerMode::Branch {
        input_line(buf, body, body.y, &sheet.branch, "New branch", true, true);
    } else if mode == ComputerMode::Switch {
        input_line(buf, body, body.y, &sheet.branch, "Branch to switch to", true, true);
    } else if mode == ComputerMode::PullRequest {
        input_line(buf, body, body.y, &sheet.pr_title, "Pull request title (base in the branch field)", true, true);
    } else if mode == ComputerMode::PullRequestBody {
        input_line(buf, body, body.y, &sheet.pr_body, "Pull request description", true, true);
    } else if mode == ComputerMode::UploadPath {
        input_line(buf, body, body.y, &sheet.upload_path, "Local file to upload", true, true);
    } else if mode == ComputerMode::Search {
        input_line(buf, body, body.y, &sheet.search, "Find in this terminal", true, true);
    } else if mode == ComputerMode::Rename {
        input_line(buf, body, body.y, &sheet.rename, "New file name", true, true);
    } else if let Some(approval) = &sheet.approval {
        let text = format!(
            "Approve this change?\n\n{}\n\n{}\n\nEnter approves; Esc cancels. Nothing changes until you approve.",
            s(approval, "summary"),
            approval["details"]
        );
        Paragraph::new(text).wrap(Wrap { trim: false }).style(palette.panel).render(body, buf);
    } else if sheet.tab == 0 {
        let permissions = &sheet.state["permissions"];
        let text = format!(
            "Workspace: {}\n\n0 Master computer access: {}\n1 Desktop and browser: {}\n2 Workspace files: {}\n3 Shell commands: {}\n\nThese gate Codync tools on the real host, not independent harness tools.\nRevocation cancels pending work and owned commands; completed effects remain.\n\nManual entry: {}\np: pause Codync tools, stop current bot work and type a secret yourself on the host.\nb: open the private browser; l: fill a saved login; c: fill a code; f: finish; h: keep the sign-in in a blank window.\nVerify the website yourself. Never paste secrets in chat.\nResearch: {} · Slack: {}",
            s(&sheet.state, "workspace"),
            sheet.state["enabled"],
            permissions["browser"],
            permissions["files"],
            permissions["shell"],
            sheet.state["screen"]["protectedEntry"],
            service_label(sheet.state["services"]["research"].as_str()),
            service_label(sheet.state["services"]["slack"].as_str())
        );
        Paragraph::new(text).wrap(Wrap { trim: false }).style(palette.panel).render(body, buf);
    } else if sheet.tab == 1 {
        draw_files(buf, body, sheet, &palette);
    } else if sheet.tab == 2 {
        draw_snapshots(buf, body, sheet, &palette);
    } else if sheet.tab == 3 {
        draw_git(buf, body, sheet, &palette);
    } else if sheet.tab == 4 {
        draw_terminal(buf, body, sheet, &palette);
    } else if sheet.tab == 5 {
        draw_health(buf, body, sheet, &palette);
    } else {
        let text = sheet.state["activity"].as_array().into_iter().flatten().fold(String::new(), |mut text, entry| {
            let _ = writeln!(text, "{} · {} · {}", s(entry, "action"), s(entry, "result"), entry["createdAt"]);
            text
        });
        Paragraph::new(if text.is_empty() { "No computer activity recorded." } else { &text })
            .wrap(Wrap { trim: false })
            .scroll((sheet.scroll, 0))
            .style(palette.panel)
            .render(body, buf);
    }
    let keys = match sheet.tab {
        1 => {
            if sheet.history.is_some() {
                "Tab page · ↑↓ scroll · m older changes · Esc back"
            } else {
                "Tab page · Ctrl+R refresh · / path · u upload · U retry · n rename · d delete · h history · s download · Enter open"
            }
        }
        2 => {
            "Tab page · c snapshot · Enter compare · Space select · r restore · d delete snapshot · k retention · C clean"
        }
        3 => "Tab page · c commit · b branch · s switch · B PR body · p push · P PR · d diff · Enter file diff",
        4 => {
            "Tab page · n new · N new after snapshot · Enter attach · R reconnect · i type · c copy · r refresh · / search · x close"
        }
        5 => "Tab page · Space select · c clean selected · Ctrl+R refresh",
        _ => "Tab page · Ctrl+R refresh · ↑↓ select · Enter open/run/confirm · Esc back/close",
    };
    footer(
        buf,
        inner,
        sheet.error.as_deref().or(sheet.busy.then_some("Waiting for host.")).or(sheet.notice.as_deref()),
        keys,
    );
}

fn draw_files(buf: &mut Buffer, body: Rect, sheet: &ComputerSheet, palette: &Theme) {
    if let Some(image) = &sheet.preview_image {
        draw_image(buf, body, image);
        return;
    }
    if let Some(text) = &sheet.preview {
        Paragraph::new(text.as_str())
            .wrap(Wrap { trim: false })
            .scroll((sheet.scroll, 0))
            .style(palette.panel)
            .render(body, buf);
        return;
    }
    if let Some(history) = &sheet.history {
        let mut text = String::new();
        for event in history["events"].as_array().into_iter().flatten() {
            let _ = writeln!(
                text,
                "{} · {} · {} bytes · {}",
                s(event, "action"),
                if event["from"].is_string() { s(event, "from") } else { s(event, "path") },
                event["size"],
                event["at"]
            );
        }
        let shown = history["events"].as_array().map_or(0, Vec::len);
        let total = history["total"].as_u64().unwrap_or(shown as u64);
        let tail = if history["next"].is_null() {
            format!("\n{shown} of {total} change(s); this is the oldest page.")
        } else {
            format!("\n{shown} of {total} change(s); m loads older changes.")
        };
        if !text.is_empty() {
            text.push_str(&tail);
        }
        Paragraph::new(if text.is_empty() { "No changes recorded for this file yet." } else { &text })
            .wrap(Wrap { trim: false })
            .scroll((sheet.scroll, 0))
            .style(palette.panel)
            .render(body, buf);
        return;
    }
    let upload =
        sheet.upload_progress().map(|(name, percent)| format!(" · uploading {name} {percent}%")).unwrap_or_default();
    put(
        buf,
        body.x,
        body.y,
        body.width,
        &format!("Folder: {} (press / to open; UTF-8 previews up to 128 KiB){upload}", sheet.folder),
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
                "{}{} {}{}",
                if entry["directory"] == true { "Folder: " } else { "" },
                s(entry, "name"),
                if entry["directory"] == true { String::new() } else { format!("{} B", entry["size"]) },
                if entry["link"] == true { " (link; unavailable)" } else { "" }
            ),
            palette.text.patch(style),
        );
    }
}

/// The terminal's half-block image: upper pixel as the foreground, lower pixel as the background.
fn draw_image(buf: &mut Buffer, body: Rect, value: &Value) {
    let Some(data) = value["data"].as_str() else { return };
    let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(data) else { return };
    let Ok(image) = image::load_from_memory(&bytes) else { return };
    let width = body.width.min(96);
    let height = body.height.saturating_sub(1).saturating_mul(2).min(120);
    let thumb = image.thumbnail(u32::from(width), u32::from(height)).to_rgba8();
    for y in 0..thumb.height() / 2 {
        for x in 0..thumb.width() {
            let top = thumb.get_pixel(x, y * 2).0;
            let bottom = thumb.get_pixel(x, y * 2 + 1).0;
            if let Some(cell) = buf
                .cell_mut(Position::new(body.x + u16::try_from(x).unwrap_or(0), body.y + u16::try_from(y).unwrap_or(0)))
            {
                cell.set_symbol("▀");
                cell.set_fg(Color::Rgb(top[0], top[1], top[2]));
                cell.set_bg(Color::Rgb(bottom[0], bottom[1], bottom[2]));
            }
        }
    }
    put(
        buf,
        body.x,
        body.y + body.height.saturating_sub(1),
        body.width,
        &format!("{} · {}×{} · Esc closes", s(value, "name"), value["width"], value["height"]),
        crate::tui::view::style::theme().secondary,
    );
}

fn draw_snapshots(buf: &mut Buffer, body: Rect, sheet: &ComputerSheet, palette: &Theme) {
    if sheet.diff.is_some() {
        put(
            buf,
            body.x,
            body.y,
            body.width,
            "Changes since this snapshot (Space selects, r restores)",
            palette.secondary,
        );
        let offset = window(sheet.cursor, usize::from(body.height.saturating_sub(1)));
        for (line, index) in (offset..sheet.rows.len()).take(usize::from(body.height.saturating_sub(1))).enumerate() {
            let entry = &sheet.rows[index];
            let y = body.y + 1 + u16::try_from(line).unwrap_or(0);
            let style = row(buf, body, y, index == sheet.cursor);
            let mark = if sheet.chosen.contains(s(entry, "path")) { "[x]" } else { "[ ]" };
            put(
                buf,
                body.x,
                y,
                body.width,
                &format!("{mark} {} · {} · {} B", s(entry, "kind"), s(entry, "path"), entry["size"]),
                palette.text.patch(style),
            );
        }
        return;
    }
    put(
        buf,
        body.x,
        body.y,
        body.width,
        "Snapshots (c takes one; Enter compares; k retention; C cleans past it)",
        palette.secondary,
    );
    let list_height = usize::from(body.height.saturating_sub(2));
    let offset = window(sheet.cursor, list_height);
    for (line, index) in (offset..sheet.snapshots.len()).take(list_height).enumerate() {
        let snapshot = &sheet.snapshots[index];
        let y = body.y + 1 + u16::try_from(line).unwrap_or(0);
        let style = row(buf, body, y, index == sheet.cursor);
        put(
            buf,
            body.x,
            y,
            body.width,
            &format!(
                "{} · {} files · {} B · {}",
                s(snapshot, "label"),
                snapshot["files"],
                snapshot["bytes"],
                s(snapshot, "createdAt")
            ),
            palette.text.patch(style),
        );
    }
    if sheet.snapshots.is_empty() {
        put(buf, body.x, body.y + 1, body.width, "No snapshots yet.", palette.tertiary);
    }
    if let Some(retention) = sheet.snapshot_retention.as_object() {
        let days = match retention.get("days").and_then(Value::as_u64) {
            Some(days) => format!(", and nothing older than {days} day(s)"),
            None => String::new(),
        };
        put(
            buf,
            body.x,
            body.y + body.height.saturating_sub(1),
            body.width,
            &format!(
                "Retention: keeps the newest {}{days} · {} archive(s) on disk",
                retention.get("keep").and_then(Value::as_u64).unwrap_or(60),
                sheet.snapshots.len()
            ),
            palette.tertiary,
        );
    }
}

fn draw_git(buf: &mut Buffer, body: Rect, sheet: &ComputerSheet, palette: &Theme) {
    let Some(git) = &sheet.git else { return };
    if git["repository"] != true {
        Paragraph::new(s(git, "message")).wrap(Wrap { trim: false }).style(palette.panel).render(body, buf);
        return;
    }
    let mut text = format!(
        "{} · {} · {} ahead · {} behind\n",
        s(git, "branch"),
        s(git, "repositoryName"),
        git["ahead"],
        git["behind"]
    );
    for row in sheet.rows.iter().take(10) {
        let _ = writeln!(text, "{} {}", s(row, "status"), s(row, "path"));
    }
    if let Some(diff) = &sheet.git_diff {
        let _ = writeln!(text, "\n{}", s(diff, "diff"));
    }
    if let Some(branches) = git["branches"].as_array().filter(|rows| !rows.is_empty()) {
        let _ = writeln!(text, "\nBranches:");
        for branch in branches.iter().take(8) {
            let _ =
                writeln!(text, "  {}{}", s(branch, "name"), if branch["current"] == true { " (current)" } else { "" });
        }
    }
    if let Some(remote) = git["remoteBranches"].as_array().filter(|rows| !rows.is_empty()) {
        let names: Vec<&str> = remote.iter().take(6).filter_map(Value::as_str).collect();
        let _ = writeln!(text, "On origin: {}", names.join(", "));
    }
    if git["defaultBranch"].is_string() {
        let _ = writeln!(text, "Default branch: {}", s(git, "defaultBranch"));
    }
    if let Some(last) = git.get("lastCommit").filter(|value| value.is_object()) {
        let _ = writeln!(text, "\nLast: {} {}", s(last, "short"), s(last, "subject"));
    }
    if !sheet.git_log.is_empty() {
        let _ = writeln!(text, "\nHistory:");
        for commit in sheet.git_log.iter().take(5) {
            let _ = writeln!(text, "{} {}", s(commit, "short"), s(commit, "subject"));
        }
    }
    Paragraph::new(text).wrap(Wrap { trim: false }).scroll((sheet.scroll, 0)).style(palette.panel).render(body, buf);
}

fn draw_terminal(buf: &mut Buffer, body: Rect, sheet: &ComputerSheet, palette: &Theme) {
    let mut text = String::new();
    for (index, tab) in sheet.tabs.iter().enumerate() {
        let marker = if sheet.terminal_tab.as_deref() == Some(s(tab, "id")) { ">" } else { " " };
        let _ = writeln!(
            text,
            "{marker} {}{}",
            s(tab, "title"),
            if tab["alive"] == true { " · running" } else { " · ended" }
        );
        if index > 6 {
            break;
        }
    }
    if sheet.terminal_tab.is_some() {
        let _ = writeln!(text, "\n[{}]", if sheet.terminal_alive { "running" } else { "ended" });
        let _ = writeln!(text, "{}", sheet.terminal_output);
        if !sheet.terminal_matches.is_empty() {
            let _ = writeln!(text, "\nMatches:");
            for hit in sheet.terminal_matches.iter().take(10) {
                let _ = writeln!(text, "L{}: {}", hit["line"], s(hit, "text"));
            }
        }
    } else {
        let _ = writeln!(text, "\nNo terminal selected. n opens one.");
    }
    Paragraph::new(text).wrap(Wrap { trim: false }).scroll((sheet.scroll, 0)).style(palette.panel).render(body, buf);
}

fn draw_health(buf: &mut Buffer, body: Rect, sheet: &ComputerSheet, palette: &Theme) {
    let Some(health) = &sheet.health else { return };
    let reading = &health["health"];
    let mut text = format!(
        "Memory {}% · CPU {}% · {} · disk {}/{} free\n\nServices:\n",
        reading["ramUsedPercent"], reading["cpu"], reading["level"], health["diskFree"], health["diskTotal"]
    );
    for service in health["services"].as_array().into_iter().flatten() {
        let _ = writeln!(text, "  {} · {} · {} bytes", s(service, "name"), s(service, "state"), service["rss"]);
    }
    let _ = writeln!(text, "\nPorts:");
    for port in health["ports"]["ports"].as_array().into_iter().flatten().take(12) {
        let _ = writeln!(text, "  {}:{} · {}", s(port, "address"), port["port"], s(port, "process"));
    }
    let _ = writeln!(text, "\nLargest workspace files:");
    for file in health["largeFiles"].as_array().into_iter().flatten().take(10) {
        let _ = writeln!(text, "  {} · {} bytes", s(file, "path"), file["size"]);
    }
    let _ = writeln!(text, "\nCleanup candidates (Space selects, c cleans):");
    for candidate in sheet.rows.iter().take(12) {
        let mark = if sheet.chosen.contains(s(candidate, "id")) { "[x]" } else { "[ ]" };
        let _ = writeln!(
            text,
            "  {mark} {} · {} bytes · {}",
            s(candidate, "label"),
            candidate["size"],
            s(candidate, "path")
        );
    }
    Paragraph::new(text).wrap(Wrap { trim: false }).scroll((sheet.scroll, 0)).style(palette.panel).render(body, buf);
}

fn service_label(value: Option<&str>) -> &'static str {
    match value {
        Some("configured") => "configured",
        Some("notConfigured") => "not configured",
        _ => "unavailable; unlock host credentials to check",
    }
}
