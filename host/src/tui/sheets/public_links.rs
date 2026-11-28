//! An artifact's public links ("Anyone with the link"), newest first: each row names its state and, only while the
//! link still works, the HTTPS URL. `n` makes a 7-day link and copies it, `y` copies the selected active link, `r`
//! revokes the selected link after asking.

use super::{App, Buffer, Rect, centered, footer, frame_box, put, restyle, theme, window};
use crate::tui::l10n::tr;
use crate::tui::manage::{LinkState, PublicLink, PublicLinks};
use crate::tui::md::truncate;
use crate::tui::view::when;

pub fn draw(buf: &mut Buffer, area: Rect, _app: &App, l: &PublicLinks) {
    let t = theme();
    let r = centered(area, 90, 24);
    let title = format!("{} · {}", tr("Public links"), l.title);
    let inner = frame_box(buf, r, t.text, t.panel, Some((&title, t.text)));
    match l.items.as_deref() {
        None => {
            put(buf, inner.x, inner.y, inner.width, &tr("Loading…"), t.dim.patch(t.panel));
        }
        Some([]) => {
            put(buf, inner.x, inner.y, inner.width, &tr("No public links yet"), t.bold.patch(t.panel));
            let note = tr("n makes a 7-day link anyone can open and copies it to the clipboard.");
            put(buf, inner.x, inner.y + 1, inner.width, &note, t.secondary.patch(t.panel));
        }
        Some(items) => {
            // Two lines each: the state and when it ends, then the URL while it works.
            let h = usize::from(inner.height.saturating_sub(3)) / 2;
            let start = window(l.cursor, h);
            let mut y = inner.y;
            for (i, link) in items.iter().enumerate().skip(start).take(h) {
                let selected = i == l.cursor;
                if selected {
                    restyle(buf, Rect::new(inner.x - 1, y, inner.width + 2, 2), t.sel);
                }
                let base = if selected { t.sel } else { t.panel };
                let (line, url) = link_lines(link);
                let style = match link.state {
                    LinkState::Active => t.green,
                    LinkState::Expired => t.secondary,
                    LinkState::Revoked => t.red,
                };
                put(buf, inner.x, y, inner.width, &truncate(&line, usize::from(inner.width)), style.patch(base));
                let detail = url.map_or_else(|| tr("This link no longer works").into_owned(), |url| format!("  {url}"));
                put(buf, inner.x, y + 1, inner.width, &truncate(&detail, usize::from(inner.width)), t.dim.patch(base));
                y += 2;
            }
        }
    }
    if l.creating {
        let line = tr("Creating and copying a 7-day link…");
        put(buf, inner.x, inner.bottom() - 2, inner.width, &line, t.amber.patch(t.panel));
    }
    footer(buf, inner, None, "n new 7-day link · y copy · r revoke · esc");
}

/// A link's state line and, only while active, its URL: an expired or revoked link stays as history without one.
fn link_lines(link: &PublicLink) -> (String, Option<String>) {
    let state = tr(link.state.label());
    let line = match link.state {
        LinkState::Active => format!("● {state} · {} {}", tr("expires"), when(link.expires_at)),
        LinkState::Expired => format!("○ {state} · {}", when(link.expires_at)),
        LinkState::Revoked => format!("✕ {state}"),
    };
    (line, link.url.clone().filter(|url| link.state.is_active() && !url.is_empty()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn link(state: LinkState, url: Option<&str>) -> PublicLink {
        PublicLink { id: "l".into(), created_at: 1, expires_at: 2, state, url: url.map(str::to_owned) }
    }

    #[test]
    fn only_an_active_link_shows_a_url() {
        let (line, url) = link_lines(&link(LinkState::Active, Some("https://api.example.test/v1/share/live?t=secret")));
        assert!(line.starts_with('●'));
        assert_eq!(url.as_deref(), Some("https://api.example.test/v1/share/live?t=secret"));
        for (state, glyph) in [(LinkState::Expired, '○'), (LinkState::Revoked, '✕')] {
            let (line, url) = link_lines(&link(state, Some("https://api.example.test/v1/share/old?t=secret")));
            assert!(line.starts_with(glyph));
            assert_eq!(url, None, "{} links show no URL", state.label());
        }
    }
}
