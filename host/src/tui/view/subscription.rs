//! Codync Cloud: the plan, its cloud computer and limits, with retry provisioning and prepare
//! setup offered when the host allows them, each behind a confirmation. The confirmation replaces
//! the footer while it is up, so the keys it explains stay in view.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Modifier;

use super::super::app::App;
use super::super::manage::{Confirm, Subscription};
use super::buffer::{centered, put};
use super::info_page::{InfoPage, info_page};
use super::style::theme;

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
            footer: s.footer(),
        },
    );
    let Some(confirm) = s.confirm else { return };
    let t = theme();
    let r = centered(area, 90, 30);
    let inner = Rect::new(r.x + 2, r.y + 1, r.width.saturating_sub(4), r.height.saturating_sub(2));
    let line = match confirm {
        Confirm::Retry => "Try provisioning again?  y confirms · esc cancels",
        Confirm::Prepare => "Prepare the setup bundle for this computer?  y confirms · esc cancels",
    };
    let y = inner.bottom().saturating_sub(1);
    put(buf, inner.x, y, inner.width, line, t.amber.patch(t.panel).add_modifier(Modifier::BOLD));
}
