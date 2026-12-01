//! Extension health: connectors, vault references, plugin review and ACP adapters.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use super::super::app::App;
use super::super::manage::Health;
use super::info_page::{InfoPage, info_page};

pub(super) fn health(buf: &mut Buffer, area: Rect, _app: &App, health: &Health) {
    let rows = health.lines();
    let footer = health.footer();
    info_page(
        buf,
        area,
        InfoPage {
            title: "Extension health",
            rows: &rows,
            error: health.error.as_deref(),
            loading: health.data.is_none(),
            scroll: health.scroll,
            footer: &footer,
        },
    );
}
