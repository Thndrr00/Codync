#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `apps/mobile/src/features/live-files/spreadsheet/grid-view.ts` (Apache
//! 2.0): a spreadsheet's camera — where rows and columns start, what the screen shows, the cell under a finger, and
//! the frozen rows and columns that stay put while the rest moves.
//!
//! Grid units are points at 100%; the column letters and row numbers keep their size at any zoom. Rows and columns
//! are drawn in whole blocks, so cells redraw only when the view crosses one. The scrolling part never shows past
//! its first or last row or column, and a sheet smaller than the screen stays at its start. Only `botInsights` uses
//! this.
//!
//! `bdots_canvas_camera` moves over an endless plane; this keeps a sheet's edges and its frozen part.

use serde_json::{Value, json};

/// The farthest out and the closest in a pinch goes.
pub const MIN_ZOOM: f64 = 0.5;
pub const MAX_ZOOM: f64 = 2.0;

/// The column letters' strip, in points.
pub const HEADER_H: f64 = 24.0;

/// The row numbers' strip is at least this wide.
pub const ROW_HEADER_MIN: f64 = 36.0;

/// Rows and columns are drawn in whole blocks.
pub const ROW_BLOCK: i64 = 16;
pub const COL_BLOCK: i64 = 4;

/// A point, or a size.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

/// The grid's box on screen, its headers included.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Frame {
    pub width: f64,
    pub height: f64,
}

/// A block of cells, in index space, inclusive.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GridBox {
    pub r1: i64,
    pub c1: i64,
    pub r2: i64,
    pub c2: i64,
}

/// What the camera needs of a sheet.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GridAxes {
    /// Where each row starts, its end last.
    pub row_starts: Vec<f64>,
    pub col_starts: Vec<f64>,
    pub frozen_rows: usize,
    pub frozen_cols: usize,
    /// The row numbers' strip, in points.
    pub header_w: f64,
}

/// The camera: the grid point at the scrolling part's top left, and the zoom.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    pub x: f64,
    pub y: f64,
    pub s: f64,
}

/// A value kept between two others.
pub fn clamp_value(value: f64, min: f64, max: f64) -> f64 {
    value.min(max).max(min)
}

/// Where each row (or column) starts, its end last: n + 1 numbers from 0.
pub fn axis_starts(sizes: &[f64]) -> Vec<f64> {
    let mut out = vec![0.0; sizes.len() + 1];
    let mut at = 0.0;
    for (index, size) in sizes.iter().enumerate() {
        at += size.max(0.0);
        out[index + 1] = at;
    }
    out
}

/// The row (or column) at a position along its axis, clamped to the sheet; -1 for an empty axis.
pub fn index_at(starts: &[f64], pos: f64) -> i64 {
    let n = starts.len() as i64 - 1;
    if n <= 0 {
        return -1;
    }
    if pos <= 0.0 {
        return 0;
    }
    let total = starts[n as usize];
    if pos >= total {
        return n - 1;
    }
    let (mut low, mut high) = (0i64, n - 1);
    while low < high {
        let middle = (low + high + 1) / 2;
        if starts[middle as usize] <= pos {
            low = middle;
        } else {
            high = middle - 1;
        }
    }
    low
}

/// The row numbers' strip: as wide as the last row's number needs, never under its least.
pub fn row_header_width(rows: f64) -> f64 {
    let last = rows.floor().max(1.0) as i64;
    ROW_HEADER_MIN.max(14.0 + last.to_string().len() as f64 * 8.0)
}

/// The frozen part's size in grid units.
pub fn frozen_size(axes: &GridAxes) -> Point {
    Point {
        x: axes.col_starts.get(axes.frozen_cols).copied().unwrap_or(0.0),
        y: axes.row_starts.get(axes.frozen_rows).copied().unwrap_or(0.0),
    }
}

/// Where the scrolling part starts on screen, past the headers and the frozen rows and columns.
pub fn pane_origin(axes: &GridAxes, s: f64) -> Point {
    let frozen = frozen_size(axes);
    Point { x: axes.header_w + frozen.x * s, y: HEADER_H + frozen.y * s }
}

/// The camera kept on the sheet: the scrolling part never shows past its first or last row or column.
pub fn clamp_camera(x: f64, y: f64, s: f64, frame: Frame, axes: &GridAxes) -> Point {
    let frozen = frozen_size(axes);
    let total_w = axes.col_starts.last().copied().unwrap_or(0.0);
    let total_h = axes.row_starts.last().copied().unwrap_or(0.0);
    let seen_w = ((frame.width - axes.header_w) / s - frozen.x).max(0.0);
    let seen_h = ((frame.height - HEADER_H) / s - frozen.y).max(0.0);
    Point {
        x: clamp_value(x, frozen.x, (total_w - seen_w).max(frozen.x)),
        y: clamp_value(y, frozen.y, (total_h - seen_h).max(frozen.y)),
    }
}

/// The zoom changed with the grid point under the fingers staying under them.
pub fn zoom_camera(camera: Camera, next: f64, focal: Point, frame: Frame, axes: &GridAxes) -> Camera {
    let s = clamp_value(next, MIN_ZOOM, MAX_ZOOM);
    let from = pane_origin(axes, camera.s);
    let to = pane_origin(axes, s);
    let gx = camera.x + (focal.x - from.x) / camera.s;
    let gy = camera.y + (focal.y - from.y) / camera.s;
    let at = clamp_camera(gx - (focal.x - to.x) / s, gy - (focal.y - to.y) / s, s, frame, axes);
    Camera { x: at.x, y: at.y, s }
}

/// A column edge's x on screen: frozen columns stay, the rest move with the camera.
pub fn edge_x(gx: f64, frozen: bool, camera: Camera, axes: &GridAxes) -> f64 {
    if frozen {
        return axes.header_w + gx * camera.s;
    }
    pane_origin(axes, camera.s).x + (gx - camera.x) * camera.s
}

/// A row edge's y on screen.
pub fn edge_y(gy: f64, frozen: bool, camera: Camera, axes: &GridAxes) -> f64 {
    if frozen {
        return HEADER_H + gy * camera.s;
    }
    pane_origin(axes, camera.s).y + (gy - camera.y) * camera.s
}

/// The cell under a point: -1 on the column letters, -1 on the row numbers, and past the end the last cell.
pub fn hit_cell(p: Point, camera: Camera, axes: &GridAxes) -> (i64, i64) {
    let frozen = frozen_size(axes);
    let origin = pane_origin(axes, camera.s);
    let col = if p.x >= axes.header_w {
        let gx = if p.x < origin.x {
            ((p.x - axes.header_w) / camera.s).min(frozen.x - 0.001)
        } else {
            camera.x + (p.x - origin.x) / camera.s
        };
        index_at(&axes.col_starts, gx)
    } else {
        -1
    };
    let row = if p.y >= HEADER_H {
        let gy = if p.y < origin.y {
            ((p.y - HEADER_H) / camera.s).min(frozen.y - 0.001)
        } else {
            camera.y + (p.y - origin.y) / camera.s
        };
        index_at(&axes.row_starts, gy)
    } else {
        -1
    };
    (row, col)
}

/// A block of cells on screen, cut where the frozen part or the headers cover it: (x, y, w, h).
pub fn box_on_screen(b: GridBox, camera: Camera, axes: &GridAxes) -> Option<(f64, f64, f64, f64)> {
    let rows = axes.row_starts.len() as i64 - 1;
    let cols = axes.col_starts.len() as i64 - 1;
    if b.r1 < 0 || b.c1 < 0 || b.r2 >= rows || b.c2 >= cols || b.r1 > b.r2 || b.c1 > b.c2 {
        return None;
    }
    let origin = pane_origin(axes, camera.s);
    let (x1, x2) = (
        edge_x(
            axes.col_starts.get(b.c1 as usize).copied().unwrap_or(0.0),
            (b.c1 as usize) < axes.frozen_cols,
            camera,
            axes,
        ),
        edge_x(
            axes.col_starts.get(b.c2 as usize + 1).copied().unwrap_or(0.0),
            (b.c2 as usize) < axes.frozen_cols,
            camera,
            axes,
        ),
    );
    let (y1, y2) = (
        edge_y(
            axes.row_starts.get(b.r1 as usize).copied().unwrap_or(0.0),
            (b.r1 as usize) < axes.frozen_rows,
            camera,
            axes,
        ),
        edge_y(
            axes.row_starts.get(b.r2 as usize + 1).copied().unwrap_or(0.0),
            (b.r2 as usize) < axes.frozen_rows,
            camera,
            axes,
        ),
    );
    let left = if (b.c1 as usize) < axes.frozen_cols { axes.header_w } else { origin.x };
    let top = if (b.r1 as usize) < axes.frozen_rows { HEADER_H } else { origin.y };
    let x = x1.max(left);
    let y = y1.max(top);
    Some((x, y, (x2 - x).max(0.0), (y2 - y).max(0.0)))
}

/// The rows and columns of the scrolling part on screen now (empty as r2 < r1).
pub fn visible_box(camera: Camera, frame: Frame, axes: &GridAxes) -> GridBox {
    let frozen = frozen_size(axes);
    let seen_w = ((frame.width - axes.header_w) / camera.s - frozen.x).max(0.0);
    let seen_h = ((frame.height - HEADER_H) / camera.s - frozen.y).max(0.0);
    let rows = axes.row_starts.len() as i64 - 1;
    let cols = axes.col_starts.len() as i64 - 1;
    if rows <= 0 || cols <= 0 {
        return GridBox { r1: 0, c1: 0, r2: -1, c2: -1 };
    }
    GridBox {
        r1: (axes.frozen_rows as i64).max(index_at(&axes.row_starts, camera.y)),
        r2: index_at(&axes.row_starts, camera.y + seen_h),
        c1: (axes.frozen_cols as i64).max(index_at(&axes.col_starts, camera.x)),
        c2: index_at(&axes.col_starts, camera.x + seen_w),
    }
}

/// The cells to draw: what shows, rounded out to whole blocks, one more on every side.
pub fn drawn_box(visible: GridBox, rows: i64, cols: i64, frozen_rows: i64, frozen_cols: i64) -> GridBox {
    if visible.r2 < visible.r1 || visible.c2 < visible.c1 {
        return GridBox { r1: 0, c1: 0, r2: -1, c2: -1 };
    }
    GridBox {
        r1: frozen_rows.max((visible.r1 as f64 / ROW_BLOCK as f64).floor() as i64 * ROW_BLOCK - ROW_BLOCK),
        r2: (rows - 1).min((visible.r2 as f64 / ROW_BLOCK as f64).floor() as i64 * ROW_BLOCK + 2 * ROW_BLOCK - 1),
        c1: frozen_cols.max((visible.c1 as f64 / COL_BLOCK as f64).floor() as i64 * COL_BLOCK - COL_BLOCK),
        c2: (cols - 1).min((visible.c2 as f64 / COL_BLOCK as f64).floor() as i64 * COL_BLOCK + 2 * COL_BLOCK - 1),
    }
}

/// Whether two boxes are the same.
pub fn same_box(left: Option<GridBox>, right: Option<GridBox>) -> bool {
    match (left, right) {
        (Some(left), Some(right)) => left == right,
        _ => false,
    }
}

/// The camera moved as little as it takes for a block to be in view.
pub fn reveal_camera(camera: Camera, b: GridBox, frame: Frame, axes: &GridAxes) -> Point {
    let frozen = frozen_size(axes);
    let seen_w = ((frame.width - axes.header_w) / camera.s - frozen.x).max(0.0);
    let seen_h = ((frame.height - HEADER_H) / camera.s - frozen.y).max(0.0);
    let mut x = camera.x;
    let mut y = camera.y;
    if (b.c1 as usize) >= axes.frozen_cols {
        let left = axes.col_starts.get(b.c1 as usize).copied().unwrap_or(0.0);
        let right =
            axes.col_starts.get((b.c2.min(axes.col_starts.len() as i64 - 2) + 1) as usize).copied().unwrap_or(left);
        if right - left >= seen_w || left < x {
            x = left;
        } else if right > x + seen_w {
            x = right - seen_w;
        }
    }
    if (b.r1 as usize) >= axes.frozen_rows {
        let top = axes.row_starts.get(b.r1 as usize).copied().unwrap_or(0.0);
        let bottom =
            axes.row_starts.get((b.r2.min(axes.row_starts.len() as i64 - 2) + 1) as usize).copied().unwrap_or(top);
        if bottom - top >= seen_h || top < y {
            y = top;
        } else if bottom > y + seen_h {
            y = bottom - seen_h;
        }
    }
    clamp_camera(x, y, camera.s, frame, axes)
}

/// Summary rows for the card.
pub fn summary(axes: &GridAxes, camera: Camera) -> Vec<(&'static str, String)> {
    let frozen = frozen_size(axes);
    vec![
        ("rows", (axes.row_starts.len().saturating_sub(1)).to_string()),
        ("cols", (axes.col_starts.len().saturating_sub(1)).to_string()),
        ("frozen", format!("{}×{}", axes.frozen_rows, axes.frozen_cols)),
        ("zoom", format!("{:.2}×", camera.s)),
        ("frozenSize", format!("{:.0}×{:.0}", frozen.x, frozen.y)),
    ]
}

/// The state the card reads.
pub fn view(camera: Camera, frame: Frame, axes: &GridAxes) -> Value {
    let visible = visible_box(camera, frame, axes);
    let origin = pane_origin(axes, camera.s);
    json!({
        "x": camera.x,
        "y": camera.y,
        "zoom": camera.s,
        "visible": { "r1": visible.r1, "c1": visible.c1, "r2": visible.r2, "c2": visible.c2 },
        "pane": { "x": origin.x, "y": origin.y },
        "rows": axes.row_starts.len().saturating_sub(1),
        "cols": axes.col_starts.len().saturating_sub(1),
        "line": format!("{:.2}× · rows {}–{}", camera.s, visible.r1, visible.r2),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn axes() -> GridAxes {
        // 100 rows of 20 points, 26 columns of 60
        let rows = vec![20.0; 100];
        let cols = vec![60.0; 26];
        GridAxes {
            row_starts: axis_starts(&rows),
            col_starts: axis_starts(&cols),
            frozen_rows: 1,
            frozen_cols: 1,
            header_w: 44.0,
        }
    }

    fn camera() -> Camera {
        Camera { x: 60.0, y: 20.0, s: 1.0 }
    }

    fn frame() -> Frame {
        Frame { width: 390.0, height: 844.0 }
    }

    #[test]
    fn constants() {
        assert_eq!((MIN_ZOOM, MAX_ZOOM), (0.5, 2.0));
        assert_eq!((HEADER_H, ROW_HEADER_MIN), (24.0, 36.0));
        assert_eq!((ROW_BLOCK, COL_BLOCK), (16, 4));
    }

    #[test]
    fn the_axis_starts() {
        assert_eq!(axis_starts(&[10.0, 20.0, 30.0]), [0.0, 10.0, 30.0, 60.0]);
        // a negative size takes no room
        assert_eq!(axis_starts(&[-5.0, 10.0]), [0.0, 0.0, 10.0]);
        assert_eq!(axis_starts(&[]), [0.0]);
    }

    #[test]
    fn the_index_at_a_position() {
        let starts = axis_starts(&[10.0, 20.0, 30.0]);
        assert_eq!(index_at(&starts, -5.0), 0);
        assert_eq!(index_at(&starts, 0.0), 0);
        assert_eq!(index_at(&starts, 9.9), 0);
        assert_eq!(index_at(&starts, 10.0), 1);
        assert_eq!(index_at(&starts, 29.9), 1);
        assert_eq!(index_at(&starts, 30.0), 2);
        // past the end is the last, and an empty axis nothing
        assert_eq!(index_at(&starts, 99.0), 2);
        assert_eq!(index_at(&[0.0], 5.0), -1);
        // many starts, the middle found
        let many: Vec<f64> = (0..=100).map(|i| i as f64).collect();
        assert_eq!(index_at(&many, 50.4), 50);
    }

    #[test]
    fn the_row_numbers_strip() {
        // 36 points is the least, and ten rows need no more
        assert_eq!(row_header_width(10.0), ROW_HEADER_MIN);
        assert_eq!(row_header_width(0.0), ROW_HEADER_MIN);
        // three digits still fit in 36 (14 + 24), four need 46
        assert_eq!(row_header_width(999.0), ROW_HEADER_MIN);
        assert_eq!(row_header_width(1000.0), 46.0);
        assert!(row_header_width(100_000.0) > 46.0);
    }

    #[test]
    fn the_frozen_size_and_the_pane() {
        let frozen = frozen_size(&axes());
        assert_eq!((frozen.x, frozen.y), (60.0, 20.0));
        let origin = pane_origin(&axes(), 1.0);
        assert_eq!((origin.x, origin.y), (44.0 + 60.0, 24.0 + 20.0));
        // at twice the zoom, the frozen part takes twice the room
        let origin = pane_origin(&axes(), 2.0);
        assert_eq!((origin.x, origin.y), (44.0 + 120.0, 24.0 + 40.0));
    }

    #[test]
    fn the_camera_stays_on_the_sheet() {
        let clamped = clamp_camera(-50.0, -50.0, 1.0, frame(), &axes());
        // never before the frozen part
        assert_eq!((clamped.x, clamped.y), (60.0, 20.0));
        // never past the end: 26 columns of 60 is 1560, the screen shows (390-44) - 60
        let far = clamp_camera(9_999.0, 9_999.0, 1.0, frame(), &axes());
        assert!(close(far.x, 1560.0 - (346.0 - 60.0)));
        // a sheet smaller than the screen stays at its start
        let tiny = GridAxes { row_starts: vec![0.0, 10.0], col_starts: vec![0.0, 10.0], ..GridAxes::default() };
        assert_eq!(clamp_camera(50.0, 50.0, 1.0, frame(), &tiny), Point { x: 0.0, y: 0.0 });
    }

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-6
    }

    #[test]
    fn a_zoom_keeps_the_grid_point() {
        let focal = Point { x: 200.0, y: 300.0 };
        let before = {
            let origin = pane_origin(&axes(), camera().s);
            Point {
                x: camera().x + (focal.x - origin.x) / camera().s,
                y: camera().y + (focal.y - origin.y) / camera().s,
            }
        };
        let zoomed = zoom_camera(camera(), 2.0, focal, frame(), &axes());
        assert_eq!(zoomed.s, 2.0);
        let after = {
            let origin = pane_origin(&axes(), zoomed.s);
            Point { x: zoomed.x + (focal.x - origin.x) / zoomed.s, y: zoomed.y + (focal.y - origin.y) / zoomed.s }
        };
        // the point stays, unless the sheet's edge had to hold it
        assert!((after.x - before.x).abs() < 1.0 || close(after.x, 60.0));
        assert!((after.y - before.y).abs() < 1.0);
        // past the most, the zoom stays in range
        assert_eq!(zoom_camera(camera(), 99.0, focal, frame(), &axes()).s, MAX_ZOOM);
    }

    #[test]
    fn the_edges_of_the_grid() {
        // a frozen column stays under its header
        assert_eq!(edge_x(60.0, true, camera(), &axes()), 44.0 + 60.0);
        // the rest move with the camera
        assert_eq!(edge_x(120.0, false, camera(), &axes()), 104.0 + 60.0);
        assert_eq!(edge_y(20.0, true, camera(), &axes()), 24.0 + 20.0);
        assert_eq!(edge_y(40.0, false, camera(), &axes()), 44.0 + 20.0);
    }

    #[test]
    fn the_cell_under_a_finger() {
        // on the corner: neither row nor column
        assert_eq!(hit_cell(Point { x: 10.0, y: 10.0 }, camera(), &axes()), (-1, -1));
        // on the row numbers
        assert_eq!(hit_cell(Point { x: 10.0, y: 100.0 }, camera(), &axes()).1, -1);
        // on the column letters
        assert_eq!(hit_cell(Point { x: 200.0, y: 10.0 }, camera(), &axes()).0, -1);
        // a scrolling cell: the finger is 100 past the pane's top, and the camera starts 60 across and 20 down
        let (row, col) = hit_cell(Point { x: 204.0, y: 100.0 }, camera(), &axes());
        assert_eq!(row, 3);
        assert_eq!(col, 2);
        // past the end, the last cell
        let (row, col) = hit_cell(Point { x: 5_000.0, y: 9_000.0 }, camera(), &axes());
        assert_eq!((row, col), (99, 25));
    }

    #[test]
    fn a_box_on_screen_is_cut_under_the_frozen_part() {
        // a box wholly in the frozen row and column has no size past the headers
        let frozen_cell = GridBox { r1: 0, c1: 0, r2: 0, c2: 0 };
        let (x, y, w, h) = box_on_screen(frozen_cell, camera(), &axes()).unwrap();
        assert_eq!((x, y, w, h), (44.0, 24.0, 60.0, 20.0));
        // a box outside the sheet is nothing
        assert!(box_on_screen(GridBox { r1: 0, c1: 0, r2: 500, c2: 0 }, camera(), &axes()).is_none());
        assert!(box_on_screen(GridBox { r1: 5, c1: 5, r2: 4, c2: 6 }, camera(), &axes()).is_none());
        // a scrolling cell is placed through the camera
        let (x, _, _, _) = box_on_screen(GridBox { r1: 1, c1: 1, r2: 1, c2: 1 }, camera(), &axes()).unwrap();
        assert_eq!(x, 104.0);
    }

    #[test]
    fn what_shows_and_what_is_drawn() {
        let visible = visible_box(camera(), frame(), &axes());
        // the frozen row and column are not part of the scrolling view
        assert_eq!(visible.r1, 1);
        assert_eq!(visible.c1, 1);
        assert!(visible.r2 > visible.r1);
        assert!(visible.c2 >= visible.c1);
        // drawn rounds out to whole blocks
        let drawn = drawn_box(visible, 100, 26, 1, 1);
        assert!(drawn.r1 <= visible.r1 && drawn.r2 >= visible.r2);
        assert!(drawn.c1 <= visible.c1 && drawn.c2 >= visible.c2);
        assert!(drawn.r2 <= 99 && drawn.c2 <= 25);
        // a drawn edge starts on a block's boundary unless the frozen part holds it
        assert!(drawn.r1 == 1 || drawn.r1 % ROW_BLOCK == 0);
        assert!(drawn.c1 == 1 || drawn.c1 % COL_BLOCK == 0);
        // an empty view draws nothing
        let none = drawn_box(GridBox { r1: 0, c1: 0, r2: -1, c2: -1 }, 100, 26, 0, 0);
        assert_eq!(none, GridBox { r1: 0, c1: 0, r2: -1, c2: -1 });
        assert!(same_box(Some(visible), Some(visible)));
        assert!(!same_box(Some(visible), None));
        assert!(!same_box(None, Some(visible)));
    }

    #[test]
    fn revealing_a_block() {
        // the cell being edited, far below and to the right
        let target = GridBox { r1: 50, c1: 10, r2: 50, c2: 10 };
        let revealed = reveal_camera(camera(), target, frame(), &axes());
        let visible = visible_box(Camera { x: revealed.x, y: revealed.y, s: 1.0 }, frame(), &axes());
        assert!(visible.r1 <= 50 && visible.r2 >= 50);
        assert!(visible.c1 <= 10 && visible.c2 >= 10);
    }

    #[test]
    fn the_state() {
        let state = view(camera(), frame(), &axes());
        assert_eq!(state["zoom"], 1.0);
        assert_eq!(state["rows"], 100);
        assert_eq!(state["cols"], 26);
        assert_eq!(state["pane"]["x"], 104.0);
        assert!(state["line"].as_str().unwrap().starts_with("1.00× · rows "));
        assert_eq!(summary(&axes(), camera()).len(), 5);
        assert_eq!(summary(&axes(), camera())[2].1, "1×1");
    }
}
