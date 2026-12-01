//! One portable account file: its path, what an import would do, and the last report.
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use super::super::app::App;
use super::super::manage::AccountArchive;
use super::info_page::{InfoPage, info_page};

pub(super) fn account_archive(buf: &mut Buffer, area: Rect, _app: &App, s: &AccountArchive) {
    let rows = s.rows();
    info_page(
        buf,
        area,
        InfoPage {
            title: "Account archive",
            rows: &rows,
            error: s.error.as_deref(),
            loading: s.busy && s.preview.is_none() && s.report.is_none(),
            scroll: s.scroll,
            footer: " F5 export | F6 preview | F7 import | tab keep both | up/down scroll | esc close",
        },
    );
}
