//! The security center: devices, keys, alerts and activity, with local revocation.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use super::super::app::App;
use super::super::manage::SecurityCenter;
use super::info_page::{InfoPage, info_page};

pub(super) fn security_center(buf: &mut Buffer, area: Rect, _app: &App, s: &SecurityCenter) {
    let rows = s.rows();
    info_page(
        buf,
        area,
        InfoPage {
            title: "Security center",
            rows: &rows,
            error: s.error.as_deref(),
            loading: s.data.is_none(),
            scroll: s.scroll,
            footer: " up/down scroll | tab device | x revoke | y confirm | r refresh | esc close",
        },
    );
}
