//! The services this computer runs (`servicesOverview`), read-only.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use super::super::app::App;
use super::super::manage::Services;
use super::info_page::{InfoPage, info_page};

pub(super) fn services(buf: &mut Buffer, area: Rect, _app: &App, s: &Services) {
    let rows = s.rows();
    info_page(
        buf,
        area,
        InfoPage {
            title: "Services",
            rows: &rows,
            error: s.error.as_deref(),
            loading: s.data.is_none(),
            scroll: s.scroll,
            footer: " ↑↓ scroll · r refresh · esc close",
        },
    );
}
