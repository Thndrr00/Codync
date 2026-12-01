//! The team: control room, tasks, handoffs and roles (`teamOverview`); read-only except pausing a
//! bot and asking it for a summary.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use super::super::app::App;
use super::super::manage::Team;
use super::info_page::{InfoPage, info_page};

pub(super) fn team(buf: &mut Buffer, area: Rect, _app: &App, t: &Team) {
    let rows = t.rows();
    info_page(
        buf,
        area,
        InfoPage {
            title: "Team",
            rows: &rows,
            error: t.error.as_deref(),
            loading: t.data.is_none(),
            scroll: t.scroll,
            footer: "up/down scroll · tab pick · p pause · s summary · r refresh · esc close",
        },
    );
}
