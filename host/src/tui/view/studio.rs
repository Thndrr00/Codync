//! The read-only OpenDesign studio page (`studioOverview`): state, catalog, projects, render queue,
//! backups and update status in one scrolling list.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use super::super::app::App;
use super::super::manage::Studio;
use super::info_page::{InfoPage, info_page};

pub(super) fn studio(buf: &mut Buffer, area: Rect, _app: &App, s: &Studio) {
    let rows = s.rows();
    info_page(
        buf,
        area,
        InfoPage {
            title: "OpenDesign",
            rows: &rows,
            error: s.error.as_deref(),
            loading: s.overview.is_none(),
            scroll: s.scroll,
            footer: " ↑↓ select/scroll · b browse · ↵ open · backspace back · r refresh · esc close",
        },
    );
}
