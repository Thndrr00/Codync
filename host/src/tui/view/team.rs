//! The team: control room, task board, handoffs, roles and the audit trail (`teamOverview`), with
//! the same safe actions the apps offer, plus role assignment, card editing and closing a handoff
//! by hand.

use ratatui::buffer::Buffer;
use ratatui::layout::{Position, Rect};
use ratatui::style::{Modifier, Style};

use super::super::app::App;
use super::super::manage::{ROLES, Team};
use super::buffer::{centered, put, restyle};
use super::info_page::{InfoPage, page_with_styles};
use super::style::{Theme, theme};

pub(super) fn team(buf: &mut Buffer, area: Rect, _app: &App, t: &Team) {
    let t2 = theme();
    let typed = t.rows();
    let rows: Vec<(String, String)> = typed.iter().map(|(row, _)| row.clone()).collect();
    let mut styles = vec![None; rows.len()];
    if let Some(index) = t.focus.and_then(|focus| t.row_index(focus)) {
        styles[index] = Some(t2.sel.add_modifier(Modifier::BOLD));
    }
    page_with_styles(
        buf,
        area,
        InfoPage {
            title: "Team",
            rows: &rows,
            error: t.error.as_deref(),
            loading: t.data.is_none(),
            scroll: t.scroll,
            footer: t.footer(),
        },
        &styles,
    );
    // The role picker and the close confirmation sit on the page's last inner row, over its footer.
    let r = centered(area, 90, 30);
    let inner = Rect::new(r.x + 2, r.y + 1, r.width.saturating_sub(4), r.height.saturating_sub(2));
    let y = inner.bottom().saturating_sub(1);
    if let Some((_, _, name, at)) = &t.role {
        restyle(buf, Rect::new(inner.x - 3, y, inner.width + 6, 1), t2.sel);
        let line = format!("Role for {name}: {} · ←→ choose · enter save · esc cancel", ROLES[*at]);
        put(buf, inner.x, y, inner.width, &line, t2.bold.patch(t2.sel));
        super::set_cursor(Position::new(inner.x, y));
    } else if let Some((_, title)) = &t.confirm_close {
        let line = format!("Close \"{title}\" by hand? y closes it · esc cancels");
        put(buf, inner.x, y, inner.width, &line, danger_style(t2));
    }
}

fn danger_style(theme: &Theme) -> Style {
    theme.red.patch(theme.panel).add_modifier(Modifier::BOLD)
}

#[cfg(test)]
mod tests {
    use crate::tui::app::test_app;
    use crate::tui::manage::Team;
    use ratatui::{Terminal, backend::TestBackend};
    use serde_json::json;

    #[test]
    fn the_team_screen_draws_its_rows_and_the_close_confirmation() {
        let mut app = test_app();
        let mut team = Team::idle();
        team.data = Some(json!({
            "summary": {"working": 1, "needsInput": 0, "blocked": 0, "tasksOpen": 1, "handoffsActive": 1},
            "nodes": [{"botId": "b", "name": "Builder", "lead": true, "status": "working",
                       "tasks": 0, "budget": {"used": 0, "limit": null}}],
            "blockers": [], "tasks": [{"id": "t", "title": "Ship", "state": "doing", "botId": "b",
                "evidence": []}],
            "handoffs": [{"id": "h", "title": "Docs", "fromBotId": "b", "toBotId": "c", "status": "queued"}],
            "roleMatrix": [], "roles": [], "audit": [],
        }));
        team.confirm_close = Some(("h".into(), "Docs".into()));
        app.overlays.push(crate::tui::app::Overlay::Team(team));
        let mut terminal = Terminal::new(TestBackend::new(110, 40)).expect("terminal");
        terminal.draw(|frame| crate::tui::view::draw(frame, &mut app)).expect("the team draws");
        let text: String = terminal.backend().buffer().content().iter().map(ratatui::buffer::Cell::symbol).collect();
        assert!(text.contains("Builder") && text.contains("Ship") && text.contains("Docs"), "{text}");
        assert!(text.contains("Close"), "{text}");
    }
}
