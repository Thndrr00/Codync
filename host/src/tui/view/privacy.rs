//! The data map this host reports, read-only.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use super::super::app::App;
use super::super::manage::Privacy;
use super::info_page::{InfoPage, info_page};

pub(super) fn privacy(buf: &mut Buffer, area: Rect, _app: &App, s: &Privacy) {
    let rows = s.rows();
    info_page(
        buf,
        area,
        InfoPage {
            title: "Data and privacy",
            rows: &rows,
            error: s.error.as_deref(),
            loading: s.data.is_none(),
            scroll: s.scroll,
            footer: " up/down scroll | r refresh | o manage data | esc close",
        },
    );
}
