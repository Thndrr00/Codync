#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `apps/mobile/src/features/dashboards/logic.ts` (Apache 2.0): dashboards and
//! widgets on the phone — the dither the widgets are drawn with, the 2-column board, its thumbnails, a widget's
//! numbers, Organize's order, what a board's menu offers, and New widget's test.
//!
//! A 2-wide widget takes a row of its own; 1-wide ones pair up. Chart numbers read with as many decimals as their size
//! needs. Organize trades a widget with the widget next to it, its tiles staying where they are. A test covers the ask,
//! the agent and the format; changing any makes it stale. Only `botInsights` uses this.
//!
//! `bdots_aurora_field` owns the Bayer thresholds; `bdots_connector_gallery::mix_hex` mixes colors.

use serde_json::{Value, json};

/// The inbox kinds dashboards produce.
pub const DASHBOARD_NOTICES: &[&str] = &["widget_alert", "widget_failed", "dashboard_proposal"];

/// The board the phone opens as its home.
pub const HOME: &str = "home";

/// Past this many agents the picker gets its search.
pub const AGENT_SEARCH_FROM: usize = 7;

/// Where New widget's test stands.
pub const TEST_PHASES: &[&str] = &["untested", "testing", "ok", "failed", "stale"];

/// A board's widget, as the board and Organize read it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WidgetItem {
    pub id: String,
    /// `widget` or `tile` (a home board's fixed tiles).
    pub kind: String,
    /// 1 or 2 columns wide.
    pub w: u8,
    pub h: u8,
    pub position: i64,
    pub agent_id: String,
}

/// Where New widget's test stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TestPhase {
    Untested,
    Testing,
    Ok,
    Failed,
    Stale,
}

impl TestPhase {
    /// The phase's key.
    pub fn as_str(self) -> &'static str {
        match self {
            TestPhase::Untested => "untested",
            TestPhase::Testing => "testing",
            TestPhase::Ok => "ok",
            TestPhase::Failed => "failed",
            TestPhase::Stale => "stale",
        }
    }
}

/// Whether a notice kind is one dashboards produce.
pub fn is_dashboard_notice(kind: &str) -> bool {
    DASHBOARD_NOTICES.contains(&kind)
}

/// The 4×4 Bayer threshold at a cell.
fn bayer_at(x: usize, y: usize) -> f64 {
    crate::bdots_aurora_field::bayer_threshold(y.rem_euclid(4), x.rem_euclid(4))
}

/// A `cols`×`rows` field of dither cells: 1 where the Bayer threshold is under `density`, else 0.
pub fn dither_cells(cols: usize, rows: usize, density: f64) -> Vec<u8> {
    let mut out = vec![0u8; cols * rows];
    for y in 0..rows {
        for x in 0..cols {
            if bayer_at(x, y) < density {
                out[y * cols + x] = 1;
            }
        }
    }
    out
}

/// The RGB of a hex color.
fn parse_hex(color: &str) -> Option<(u8, u8, u8)> {
    let body = color.trim_start_matches('#');
    let full = if body.len() == 3 { body.chars().flat_map(|ch| [ch, ch]).collect::<String>() } else { body.to_owned() };
    if full.len() != 6 || !full.chars().all(|ch| ch.is_ascii_hexdigit()) {
        return None;
    }
    let value = u32::from_str_radix(&full, 16).ok()?;
    Some((((value >> 16) & 255) as u8, ((value >> 8) & 255) as u8, (value & 255) as u8))
}

/// A field of cells as RGBA bytes, one pixel per cell: a cell in `tones[value]`, clear where that is missing.
pub fn cell_pixels(cells: &[i32], cols: usize, rows: usize, tones: &[Option<&str>]) -> Vec<u8> {
    let count = cols * rows;
    let mut out = vec![0u8; count * 4];
    let colors: Vec<Option<(u8, u8, u8)>> = tones.iter().map(|tone| tone.and_then(parse_hex)).collect();
    for index in 0..count {
        let value = cells.get(index).copied().unwrap_or(-1);
        if value < 0 {
            continue;
        }
        let Some(Some((r, g, b))) = colors.get(value as usize) else { continue };
        out[index * 4] = *r;
        out[index * 4 + 1] = *g;
        out[index * 4 + 2] = *b;
        out[index * 4 + 3] = 255;
    }
    out
}

/// A number in hundredths, without trailing zeros, as SVG path data writes it.
fn n2(value: f64) -> String {
    let text = format!("{value:.2}");
    let text = text.trim_end_matches('0').trim_end_matches('.').to_owned();
    if text == "-0" { "0".to_owned() } else { text }
}

/// A rectangle with its top corners rounded, as SVG path data (a bar).
pub fn top_rounded_path(x: f64, y: f64, w: f64, h: f64, r: f64, closed: bool) -> String {
    let k = r.min(w / 2.0).min(h).max(0.0);
    let path = format!(
        "M{} {}V{}Q{} {} {} {}H{}Q{} {} {} {}V{}",
        n2(x),
        n2(y + h),
        n2(y + k),
        n2(x),
        n2(y),
        n2(x + k),
        n2(y),
        n2(x + w - k),
        n2(x + w),
        n2(y),
        n2(x + w),
        n2(y + k),
        n2(y + h)
    );
    if closed { format!("{path}Z") } else { path }
}

/// A rectangle with every corner rounded, as SVG path data.
pub fn round_rect_path(x: f64, y: f64, w: f64, h: f64, r: f64) -> String {
    let k = r.min(w / 2.0).min(h / 2.0).max(0.0);
    format!(
        "M{} {}H{}Q{} {} {} {}V{}Q{} {} {} {}H{}Q{} {} {} {}V{}Q{} {} {} {}Z",
        n2(x + k),
        n2(y),
        n2(x + w - k),
        n2(x + w),
        n2(y),
        n2(x + w),
        n2(y + k),
        n2(y + h - k),
        n2(x + w),
        n2(y + h),
        n2(x + w - k),
        n2(y + h),
        n2(x + k),
        n2(x),
        n2(y + h),
        n2(x),
        n2(y + h - k),
        n2(y + k),
        n2(x),
        n2(y),
        n2(x + k),
        n2(y)
    )
}

/// How many columns a widget takes on the phone: two, or one.
fn phone_span(w: u8) -> u8 {
    if w >= 2 { 2 } else { 1 }
}

/// The 2-column board: a 2-wide widget takes a row, 1-wide ones pair up.
pub fn phone_rows(items: &[WidgetItem]) -> Vec<Vec<WidgetItem>> {
    let mut rows: Vec<Vec<WidgetItem>> = Vec::new();
    let mut open: Option<usize> = None;
    for item in items {
        if phone_span(item.w) == 2 {
            open = None;
            rows.push(vec![item.clone()]);
        } else if open.is_some_and(|row| rows[row].len() == 1) {
            let row = open.unwrap_or(0);
            rows[row].push(item.clone());
            open = None;
        } else {
            rows.push(vec![item.clone()]);
            open = Some(rows.len() - 1);
        }
    }
    rows
}

/// The widgets of a board in their order.
pub fn widgets_in_order(widgets: &[WidgetItem]) -> Vec<WidgetItem> {
    let mut out = widgets.to_vec();
    out.sort_by_key(|widget| widget.position);
    out
}

/// A board's thumbnail: its first widgets as small tiles on a 2-column grid.
pub fn thumb_rects(
    thumbs: &[(String, u8)],
    width: f64,
    height: f64,
    pad: f64,
    gap: f64,
    row_h: f64,
) -> Vec<(f64, f64, f64, f64, String)> {
    let col = (width - pad * 2.0 - gap) / 2.0;
    let mut out = Vec::new();
    let mut row = 0i32;
    let mut at = 0i32;
    for (agent, w) in thumbs {
        let span = i32::from(phone_span(*w));
        if at + span > 2 {
            row += 1;
            at = 0;
        }
        let y = pad + f64::from(row) * (row_h + gap);
        if y >= height - pad {
            break;
        }
        out.push((
            pad + f64::from(at) * (col + gap),
            y,
            if span == 2 { col * 2.0 + gap } else { col },
            row_h.min(height - pad - y),
            agent.clone(),
        ));
        at += span;
    }
    out
}

/// A widget's number as people read it: more decimals the smaller it is.
pub fn widget_number(value: f64) -> String {
    let abs = value.abs();
    let digits = if abs < 10.0 {
        2
    } else if abs < 1000.0 {
        1
    } else {
        0
    };
    let negative = value < 0.0;
    let rounded = (abs * 10f64.powi(digits as i32)).round() / 10f64.powi(digits as i32);
    let whole = rounded.floor() as u64;
    let fraction = rounded - whole as f64;
    let mut text = String::new();
    let digits_text = whole.to_string();
    for (index, ch) in digits_text.chars().enumerate() {
        if index > 0 && (digits_text.len() - index) % 3 == 0 {
            text.push(',');
        }
        text.push(ch);
    }
    if digits > 0 {
        let scaled = (fraction * 10f64.powi(digits as i32)).round() as u64;
        let mut frac = format!("{scaled:0width$}", width = digits);
        while frac.ends_with('0') {
            frac.pop();
        }
        if !frac.is_empty() {
            text.push('.');
            text.push_str(&frac);
        }
    }
    if negative { format!("-{text}") } else { text }
}

/// A value with its unit, as a chat chart writes it.
pub fn format_with_unit(value: f64, unit: Option<&str>) -> String {
    let number = widget_number(value);
    let Some(unit) = unit.filter(|unit| !unit.is_empty()) else { return number };
    if unit == "%" {
        return format!("{number}%");
    }
    if ["R$", "US$", "$", "€", "£"].contains(&unit) {
        format!("{unit} {number}")
    } else {
        format!("{number} {unit}")
    }
}

/// What point `i` of a series says when tapped: its label and the value, or the value alone.
pub fn point_tip(labels: &[String], values: &[f64], index: usize, text: &dyn Fn(f64) -> String) -> String {
    let value = text(values.get(index).copied().unwrap_or(0.0));
    match labels.get(index).filter(|label| !label.is_empty()) {
        Some(label) => format!("{label} · {value}"),
        None => value,
    }
}

/// Which bars keep their words in a box `width` wide: every label, or every nth.
pub fn bar_words(count: usize, width: f64, min_width: f64) -> (usize, bool) {
    if count == 0 || width <= 0.0 {
        return (1, false);
    }
    let per = width / count as f64;
    let every = if per >= min_width { 1 } else { (min_width / per).ceil() as usize };
    (every, per >= 22.0)
}

/// A goal's fill: 0 to 1.
pub fn goal_share(pct: f64) -> f64 {
    (pct / 100.0).clamp(0.0, 1.0)
}

/// A widget moved one place up (-1) or down (1) among the board's widgets.
pub fn move_widget_item(items: &[WidgetItem], id: &str, step: i64) -> Vec<WidgetItem> {
    let slots: Vec<usize> = (0..items.len()).filter(|index| items[*index].kind == "widget").collect();
    let Some(at) = slots.iter().position(|index| items[*index].id == id) else { return items.to_vec() };
    let to = at as i64 + step;
    let Some(to) = usize::try_from(to).ok().filter(|to| *to < slots.len()) else { return items.to_vec() };
    let mut next = items.to_vec();
    next.swap(slots[at], slots[to]);
    next
}

/// Where a widget stands among the board's widgets (1-based), and how many there are.
pub fn widget_place(items: &[WidgetItem], id: &str) -> (usize, usize) {
    let widgets: Vec<&WidgetItem> = items.iter().filter(|item| item.kind == "widget").collect();
    (widgets.iter().position(|item| item.id == id).map_or(0, |at| at + 1), widgets.len())
}

/// Whether Organize changed anything: the order, or a size.
pub fn layout_changed(before: &[(String, u8, u8)], after: &[(String, u8, u8)]) -> bool {
    let key = |items: &[(String, u8, u8)]| {
        items.iter().map(|(id, w, h)| format!("{id}:{w}x{h}")).collect::<Vec<_>>().join(",")
    };
    key(before) != key(after)
}

/// What a board's menu offers, only what the viewer may do.
pub fn board_menu_keys(
    kind: &str,
    can_edit: bool,
    can_manage: bool,
    audience: &str,
    pinned: bool,
    on_home: bool,
) -> Vec<&'static str> {
    let mut keys = Vec::new();
    if kind == "home" {
        if !on_home {
            keys.push("home");
        }
        if can_edit {
            keys.push("organize");
        }
        return keys;
    }
    keys.push(if on_home { "unhome" } else { "home" });
    if can_edit {
        keys.push("organize");
    }
    if can_manage {
        keys.push("share");
    }
    if can_edit {
        keys.push("edit");
    }
    if can_manage && audience == "workspace" {
        keys.push(if pinned { "unpin" } else { "pin" });
    }
    if can_manage {
        keys.push("delete");
    }
    keys
}

/// The real board id: Home's own when the id is "home".
pub fn real_board_id(id: &str, home_id: Option<&str>) -> Option<String> {
    if id == HOME { home_id.map(str::to_owned) } else { Some(id.to_owned()) }
}

/// What a test covers: the ask, the agent and the format.
pub fn test_key_of(prompt: &str, agent_id: Option<&str>, format: &str) -> String {
    serde_json::to_string(&[prompt.trim(), agent_id.unwrap_or(""), format]).unwrap_or_default()
}

/// Where New widget's test stands.
pub fn test_phase(pending: bool, draft_status: Option<&str>, tested_key: Option<&str>, current_key: &str) -> TestPhase {
    if pending {
        return TestPhase::Testing;
    }
    let Some(tested_key) = tested_key else { return TestPhase::Untested };
    if draft_status.is_none() {
        return TestPhase::Untested;
    }
    if tested_key != current_key {
        return TestPhase::Stale;
    }
    match draft_status {
        Some("ok") => TestPhase::Ok,
        Some("failed") => TestPhase::Failed,
        _ => TestPhase::Testing,
    }
}

/// The primary word of New widget: Create after a successful test, else Test.
pub fn new_widget_action(phase: TestPhase) -> &'static str {
    if phase == TestPhase::Ok { "create" } else { "test" }
}

/// The title Confirm sends, when the person renamed the widget.
pub fn confirm_title(edited: Option<&str>, tested: &str) -> Option<String> {
    let next = edited.unwrap_or("").trim();
    if !next.is_empty() && next != tested.trim() { Some(next.to_owned()) } else { None }
}

/// The agents whose name or role has the query, accents aside.
pub fn agents_matching(agents: &[(String, Option<String>)], query: &str) -> Vec<(String, Option<String>)> {
    let query = crate::bdots_entity_resolve::normalise(query);
    if query.is_empty() {
        return agents.to_vec();
    }
    agents
        .iter()
        .filter(|(name, role)| {
            crate::bdots_entity_resolve::normalise(name).contains(&query)
                || role.as_deref().is_some_and(|role| crate::bdots_entity_resolve::normalise(role).contains(&query))
        })
        .cloned()
        .collect()
}

/// The state the card reads.
pub fn view() -> Value {
    let items = vec![
        WidgetItem {
            id: "a".to_owned(),
            kind: "widget".to_owned(),
            w: 1,
            h: 1,
            position: 0,
            agent_id: "atlas".to_owned(),
        },
        WidgetItem {
            id: "b".to_owned(),
            kind: "widget".to_owned(),
            w: 1,
            h: 1,
            position: 1,
            agent_id: "atlas".to_owned(),
        },
        WidgetItem {
            id: "c".to_owned(),
            kind: "widget".to_owned(),
            w: 2,
            h: 2,
            position: 2,
            agent_id: "bea".to_owned(),
        },
        WidgetItem {
            id: "d".to_owned(),
            kind: "widget".to_owned(),
            w: 1,
            h: 1,
            position: 3,
            agent_id: "bea".to_owned(),
        },
    ];
    let rows = phone_rows(&items);
    let moved = move_widget_item(&items, "b", -1);
    let thumbs = thumb_rects(
        &[("atlas".to_owned(), 1), ("atlas".to_owned(), 1), ("bea".to_owned(), 2)],
        100.0,
        50.0,
        5.0,
        3.0,
        12.0,
    );
    let cells = dither_cells(4, 4, 0.5);
    let pixels = cell_pixels(&[0, 1, -1], 3, 1, &[Some("#ff0000"), None]);
    let phase = test_phase(false, Some("ok"), Some("k1"), "k1");
    let narrow = bar_words(10, 100.0, 26.0);
    let agents = vec![("Atlas".to_owned(), Some("Lead".to_owned())), ("Bea".to_owned(), Some("Sales".to_owned()))];
    json!({
        "headline": format!("{} rows · {} widgets", rows.len(), items.len()),
        "tone": "accent",
        "icon": "rectangle.grid.2x2",
        "notices": DASHBOARD_NOTICES,
        "rowSizes": rows.iter().map(|row| row.len()).collect::<Vec<_>>(),
        "order": widgets_in_order(&[items[2].clone(), items[0].clone(), items[1].clone()]).iter().map(|w| w.id.clone()).collect::<Vec<_>>(),
        "moved": moved.iter().map(|w| w.id.clone()).collect::<Vec<_>>(),
        "place": { "at": widget_place(&items, "c").0, "count": widget_place(&items, "c").1 },
        "changed": layout_changed(&[("a".to_owned(), 1, 1)], &[("a".to_owned(), 2, 1)]),
        "menu": board_menu_keys("board", true, true, "workspace", false, false),
        "thumb": thumbs.first().map(|(x, y, w, h, agent)| json!({ "x": x, "y": y, "w": w, "h": h, "agent": agent })),
        "dither": cells.iter().map(|cell| u32::from(*cell)).sum::<u32>(),
        "pixels": pixels,
        "numbers": [widget_number(18_420.0), widget_number(4.5), widget_number(0.25), widget_number(1234.5)],
        "units": [format_with_unit(9200.0, Some("$")), format_with_unit(42.0, Some("%")), format_with_unit(6.0, Some("min"))],
        "tip": point_tip(&["Nov 12".to_owned()], &[18_420.0], 0, &|value| widget_number(value)),
        "bars": { "every": bar_words(10, 260.0, 26.0).0, "values": bar_words(10, 260.0, 26.0).1 },
        "narrow": { "every": narrow.0, "values": narrow.1 },
        "goal": goal_share(150.0),
        "home": real_board_id(HOME, Some("h1")),
        "key": test_key_of(" Sum the day ", Some("atlas"), "line"),
        "phase": phase.as_str(),
        "action": new_widget_action(phase),
        "title": confirm_title(Some(" New "), "Old"),
        "agents": agents_matching(&agents, " sales ").len(),
        "searchFrom": AGENT_SEARCH_FROM,
        "phases": TEST_PHASES,
        "line": format!("{} rows · {} cells", rows.len(), cells.len()),
        "summary": [
            { "key": "rows", "value": rows.len().to_string() },
            { "key": "widgets", "value": items.len().to_string() },
            { "key": "phase", "value": phase.as_str() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn widget(id: &str, kind: &str, w: u8) -> WidgetItem {
        WidgetItem { id: id.to_owned(), kind: kind.to_owned(), w, h: 1, position: 0, agent_id: "a".to_owned() }
    }

    #[test]
    fn constants() {
        assert_eq!(DASHBOARD_NOTICES.len(), 3);
        assert_eq!(AGENT_SEARCH_FROM, 7);
        assert_eq!(HOME, "home");
        assert_eq!(TEST_PHASES.len(), 5);
        assert!(is_dashboard_notice("widget_failed"));
        assert!(!is_dashboard_notice("approval"));
    }

    #[test]
    fn the_dither_and_its_pixels() {
        // half the 4×4 thresholds are under a half
        let cells = dither_cells(4, 4, 0.5);
        assert_eq!(cells.len(), 16);
        assert_eq!(cells.iter().filter(|cell| **cell == 1).count(), 8);
        // none at nothing, all at one
        assert!(dither_cells(4, 4, 0.0).iter().all(|cell| *cell == 0));
        assert!(dither_cells(4, 4, 1.0).iter().all(|cell| *cell == 1));
        // the empty field is empty
        assert!(dither_cells(0, 5, 0.5).is_empty());
        // a cell in its tone, clear where there is none
        let pixels = cell_pixels(&[0, 1, -1], 3, 1, &[Some("#ff0000"), None]);
        assert_eq!(&pixels[0..4], [255, 0, 0, 255]);
        assert_eq!(&pixels[4..8], [0, 0, 0, 0]);
        assert_eq!(&pixels[8..12], [0, 0, 0, 0]);
        // short hex reads too, and a bad one is clear
        let pixels = cell_pixels(&[0], 1, 1, &[Some("#0f0")]);
        assert_eq!(&pixels[0..4], [0, 255, 0, 255]);
        assert_eq!(cell_pixels(&[0], 1, 1, &[Some("nope")]), [0, 0, 0, 0]);
    }

    #[test]
    fn the_paths() {
        let bar = top_rounded_path(0.0, 0.0, 10.0, 10.0, 2.0, true);
        assert!(bar.starts_with("M0 10V2Q0 0 2 0H8Q10 0 10 2V10"));
        assert!(bar.ends_with('Z'));
        // open: no bottom edge
        let open = top_rounded_path(0.0, 0.0, 10.0, 10.0, 2.0, false);
        assert!(!open.ends_with('Z'));
        // a radius larger than the box is kept in it
        let clamped = top_rounded_path(0.0, 0.0, 10.0, 4.0, 99.0, false);
        assert!(clamped.contains("Q0 0 4 0"));
        let tile = round_rect_path(0.0, 0.0, 10.0, 10.0, 2.0);
        assert!(tile.starts_with("M2 0H8Q10 0 10 2"));
        assert!(tile.ends_with('Z'));
        assert!(round_rect_path(0.0, 0.0, 10.0, 10.0, 99.0).contains("H5Q10 0 10 5"));
    }

    #[test]
    fn the_two_column_board() {
        let items = vec![
            widget("a", "widget", 1),
            widget("b", "widget", 1),
            widget("c", "widget", 2),
            widget("d", "widget", 1),
        ];
        let rows = phone_rows(&items);
        assert_eq!(rows.iter().map(Vec::len).collect::<Vec<_>>(), [2, 1, 1]);
        assert_eq!(rows[0][0].id, "a");
        assert_eq!(rows[1][0].id, "c");
        // ordered by position
        let mut late = widget("x", "widget", 1);
        late.position = 9;
        let mut early = widget("y", "widget", 1);
        early.position = 1;
        let ordered = widgets_in_order(&[late, early]);
        assert_eq!(ordered[0].id, "y");
        // a board's thumbnail: two columns, a 2-wide tile across
        let thumbs =
            thumb_rects(&[("a".to_owned(), 1), ("a".to_owned(), 1), ("b".to_owned(), 2)], 100.0, 50.0, 5.0, 3.0, 12.0);
        assert_eq!(thumbs.len(), 3);
        assert_eq!((thumbs[0].0, thumbs[0].1, thumbs[0].4.as_str()), (5.0, 5.0, "a"));
        assert!(thumbs[1].0 > thumbs[0].0);
        assert_eq!(thumbs[2].2, 43.5 * 2.0 + 3.0);
        // past the box, nothing more
        assert_eq!(thumb_rects(&[("a".to_owned(), 1); 9], 100.0, 20.0, 5.0, 3.0, 12.0).len(), 2);
    }

    #[test]
    fn a_widgets_number_and_its_unit() {
        assert_eq!(widget_number(18_420.0), "18,420");
        assert_eq!(widget_number(4.5), "4.5");
        assert_eq!(widget_number(0.25), "0.25");
        assert_eq!(widget_number(-1234.5), "-1,235");
        assert_eq!(widget_number(999.96), "1,000");
        assert_eq!(format_with_unit(9200.0, Some("$")), "$ 9,200");
        assert_eq!(format_with_unit(42.0, Some("%")), "42%");
        assert_eq!(format_with_unit(6.0, Some("min")), "6 min");
        assert_eq!(format_with_unit(5.0, None), "5");
        assert_eq!(format_with_unit(5.0, Some("")), "5");
        // a tapped point
        assert_eq!(point_tip(&["Nov 12".to_owned()], &[10.0], 0, &|value| widget_number(value)), "Nov 12 · 10");
        assert_eq!(point_tip(&[], &[], 3, &|value| widget_number(value)), "0");
    }

    #[test]
    fn the_bars_and_the_goal() {
        assert_eq!(bar_words(10, 260.0, 26.0), (1, true));
        assert_eq!(bar_words(10, 100.0, 26.0), (3, false));
        assert_eq!(bar_words(0, 100.0, 26.0), (1, false));
        assert_eq!(bar_words(3, -5.0, 26.0), (1, false));
        assert_eq!(goal_share(150.0), 1.0);
        assert_eq!(goal_share(-3.0), 0.0);
        assert_eq!(goal_share(25.0), 0.25);
    }

    #[test]
    fn organizing() {
        let items =
            vec![widget("a", "widget", 1), widget("t", "tile", 1), widget("b", "widget", 1), widget("c", "widget", 1)];
        // the tile stays; the widgets trade places around it
        let moved = move_widget_item(&items, "b", -1);
        assert_eq!(moved.iter().map(|item| item.id.as_str()).collect::<Vec<_>>(), ["b", "t", "a", "c"]);
        assert_eq!(moved[1].kind, "tile");
        // an end has nowhere to go
        let same = move_widget_item(&items, "a", -1);
        assert_eq!(same.iter().map(|item| item.id.as_str()).collect::<Vec<_>>(), ["a", "t", "b", "c"]);
        // where a widget stands
        assert_eq!(widget_place(&items, "c"), (3, 3));
        assert_eq!(widget_place(&items, "t"), (0, 3));
        // what Organize changed
        assert!(layout_changed(&[("a".to_owned(), 1, 1)], &[("a".to_owned(), 2, 1)]));
        assert!(layout_changed(
            &[("a".to_owned(), 1, 1), ("b".to_owned(), 1, 1)],
            &[("b".to_owned(), 1, 1), ("a".to_owned(), 1, 1)]
        ));
        assert!(!layout_changed(&[("a".to_owned(), 1, 1)], &[("a".to_owned(), 1, 1)]));
    }

    #[test]
    fn a_boards_menu() {
        // My Home: only organizing
        assert_eq!(board_menu_keys("home", true, false, "workspace", false, false), ["home", "organize"]);
        // already on Home, nothing to add
        assert_eq!(board_menu_keys("home", false, false, "workspace", false, true), Vec::<&str>::new());
        // a workspace board a manager may change
        assert_eq!(
            board_menu_keys("board", true, true, "workspace", false, false),
            ["home", "organize", "share", "edit", "pin", "delete"]
        );
        assert_eq!(board_menu_keys("board", false, false, "roles", false, true), ["unhome"]);
        // pinned: the menu offers to unpin
        assert!(board_menu_keys("board", false, true, "workspace", true, false).contains(&"unpin"));
        // Home's real board
        assert_eq!(real_board_id("home", Some("h1")).as_deref(), Some("h1"));
        assert_eq!(real_board_id("home", None), None);
        assert_eq!(real_board_id("b1", Some("h1")).as_deref(), Some("b1"));
    }

    #[test]
    fn the_test_of_a_new_widget() {
        let key = test_key_of(" Sum the day ", Some("atlas"), "line");
        assert_eq!(key, "[\"Sum the day\",\"atlas\",\"line\"]");
        assert_eq!(test_phase(true, None, None, "k"), TestPhase::Testing);
        assert_eq!(test_phase(false, None, None, "k"), TestPhase::Untested);
        assert_eq!(test_phase(false, Some("ok"), None, "k"), TestPhase::Untested);
        assert_eq!(test_phase(false, Some("ok"), Some("old"), "new"), TestPhase::Stale);
        assert_eq!(test_phase(false, Some("ok"), Some("k"), "k"), TestPhase::Ok);
        assert_eq!(test_phase(false, Some("failed"), Some("k"), "k"), TestPhase::Failed);
        assert_eq!(test_phase(false, Some("working"), Some("k"), "k"), TestPhase::Testing);
        assert_eq!(new_widget_action(TestPhase::Ok), "create");
        assert_eq!(new_widget_action(TestPhase::Stale), "test");
        assert_eq!(confirm_title(Some(" New "), "Old").as_deref(), Some("New"));
        assert_eq!(confirm_title(Some(" Old "), "Old"), None);
        assert_eq!(confirm_title(None, "Old"), None);
        assert_eq!(confirm_title(Some("  "), "Old"), None);
    }

    #[test]
    fn the_agents_that_match() {
        let agents = vec![
            ("Atlas".to_owned(), Some("Lead".to_owned())),
            ("Bea".to_owned(), Some("Sales".to_owned())),
            ("Caio".to_owned(), None),
        ];
        assert_eq!(agents_matching(&agents, "").len(), 3);
        assert_eq!(agents_matching(&agents, " sales ").len(), 1);
        assert_eq!(agents_matching(&agents, "ca").len(), 1);
        assert_eq!(agents_matching(&agents, "zzz").len(), 0);
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["rowSizes"], json!([2, 1, 1]));
        assert_eq!(state["order"], json!(["a", "b", "c"]));
        assert_eq!(state["place"]["at"], 3);
        assert_eq!(state["changed"], true);
        assert_eq!(state["dither"], 8);
        assert_eq!(state["numbers"][0], "18,420");
        assert_eq!(state["units"][1], "42%");
        assert_eq!(state["narrow"]["every"], 3);
        assert_eq!(state["home"], "h1");
        assert_eq!(state["phase"], "ok");
        assert_eq!(state["action"], "create");
        assert_eq!(state["title"], "New");
        assert_eq!(state["agents"], 1);
        assert_eq!(state["summary"][0]["key"], "rows");
    }
}
