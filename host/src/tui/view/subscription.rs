//! Codync Cloud: the plan, its cloud computer and limits, read-only.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use super::super::app::App;
use super::super::manage::Subscription;
use super::info_page::{InfoPage, info_page};

pub(super) fn subscription(buf: &mut Buffer, area: Rect, _app: &App, s: &Subscription) {
    let rows = s.rows();
    info_page(
        buf,
        area,
        InfoPage {
            title: "Codync Cloud",
            rows: &rows,
            error: s.error.as_deref(),
            loading: s.data.is_none(),
            scroll: s.scroll,
            footer: " up/down scroll | r refresh | esc close",
        },
    );
}
