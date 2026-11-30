//! The next seven days of a bot's routines (`routineCalendar`), read-only.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use super::super::app::App;
use super::super::manage::RoutineCalendar;
use super::info_page::{InfoPage, info_page};

pub(super) fn routine_calendar(buf: &mut Buffer, area: Rect, _app: &App, c: &RoutineCalendar) {
    let rows = c.rows();
    info_page(
        buf,
        area,
        InfoPage {
            title: "Routine calendar",
            rows: &rows,
            error: c.error.as_deref(),
            loading: c.data.is_none(),
            scroll: c.scroll,
            footer: " ↑↓ scroll · r refresh · esc back",
        },
    );
}
