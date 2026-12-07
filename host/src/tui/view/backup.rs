//! Encrypted cloud backups: the schedule, the cloud's list, the restore preview and the recovery code.
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use super::super::app::App;
use super::super::manage::Backup;
use super::info_page::{InfoPage, info_page};

pub(super) fn backup(buf: &mut Buffer, area: Rect, _app: &App, s: &Backup) {
    let rows = s.rows();
    info_page(
        buf,
        area,
        InfoPage {
            title: "Cloud backup",
            rows: &rows,
            error: s.error.as_deref(),
            loading: s.busy && s.status.is_none(),
            scroll: s.scroll,
            footer: " e on/off | c daily/weekly | h hour | w weekday | F4 delete | F5 back up | F6 list | tab backup | F7 preview | F8 restore | F9 code | F10 use code | esc close",
        },
    );
}
