//! The read-only brand kit page (`brandKits`): each kit's palette, logos, fonts, rules and bots.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use super::super::app::App;
use super::super::manage::BrandKits;
use super::info_page::{InfoPage, info_page};

pub(super) fn brand_kits(buf: &mut Buffer, area: Rect, _app: &App, b: &BrandKits) {
    let rows = b.rows();
    info_page(
        buf,
        area,
        InfoPage {
            title: "Brand kits",
            rows: &rows,
            error: b.error.as_deref(),
            loading: b.kits.is_none(),
            scroll: b.scroll,
            footer: " ↑↓ scroll · r refresh · esc close",
        },
    );
}
