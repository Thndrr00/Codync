//! The read-only shared design projects page (`designProjectsShared`): each folder, its readers and
//! what they published.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use super::super::app::App;
use super::super::manage::DesignProjects;
use super::info_page::{InfoPage, info_page};

pub(super) fn design_projects(buf: &mut Buffer, area: Rect, _app: &App, p: &DesignProjects) {
    let rows = p.rows();
    info_page(
        buf,
        area,
        InfoPage {
            title: "Design projects",
            rows: &rows,
            error: p.error.as_deref(),
            loading: p.projects.is_none(),
            scroll: p.scroll,
            footer: " ↑↓ scroll · r refresh · esc close",
        },
    );
}
