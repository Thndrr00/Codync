#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's `apps/desktop/src/main/core/documents/slides.ts`
//! (Apache 2.0): how a 16:9 slide is laid out in inches — a title slide or a content slide, the text
//! column beside a chart/table/picture, and a picture fitted into its box. Only `botInsights` uses this.

use serde_json::{Value, json};

/// The slide's width, in inches.
pub const SLIDE_W: f64 = 13.333;

/// The slide's height, in inches.
pub const SLIDE_H: f64 = 7.5;

/// The slide's side margin.
pub const MX: f64 = 0.6;

/// Where the content starts under a title.
pub const TOP_TITLED: f64 = 1.5;

/// Where it starts on a slide with no title.
pub const TOP_PLAIN: f64 = 0.6;

/// What the bottom keeps free.
pub const BOTTOM_RESERVE: f64 = 0.55;

/// The gap between two stacked visuals.
pub const GAP: f64 = 0.25;

/// The text column's width beside a visual.
pub const TEXT_COL: f64 = 4.7;

/// The gap between the text column and the visual column.
pub const COL_GAP: f64 = 0.4;

/// Text longer than this makes a title slide a content slide.
pub const TITLE_SLIDE_MAX: usize = 160;

/// The slide drawn at 960 px wide, so a point is about a pixel.
pub fn slide_px(width_inches: f64) -> f64 {
    if width_inches <= 0.0 { 72.0 } else { 960.0 / width_inches }
}

/// The slide's width-to-height ratio.
pub fn aspect() -> f64 {
    SLIDE_W / SLIDE_H
}

/// Whether a block is drawn rather than read.
pub fn is_visual(kind: &str) -> bool {
    matches!(kind, "chart" | "table" | "image")
}

/// The text a block carries, for deciding how big it is set.
pub fn block_text_len(block: &Value) -> usize {
    match block["kind"].as_str().unwrap_or("") {
        "paragraph" | "heading" => runs_len(block),
        "code" => block["text"].as_str().map_or(0, |text| text.chars().count()),
        "quote" => block["blocks"].as_array().map_or(0, |blocks| blocks.iter().map(block_text_len).sum()),
        "list" => block["items"].as_array().map_or(0, |items| {
            items
                .iter()
                .map(|item| {
                    runs_len(item)
                        + item["children"].as_array().map_or(0, |kids| kids.iter().map(block_text_len).sum::<usize>())
                        + 20
                })
                .sum()
        }),
        _ => 0,
    }
}

/// The text of a block's runs.
fn runs_len(block: &Value) -> usize {
    block["runs"]
        .as_array()
        .map_or(0, |runs| runs.iter().filter_map(|run| run["text"].as_str()).map(|text| text.chars().count()).sum())
}

/// The text a slide carries.
pub fn text_len(blocks: &[Value]) -> usize {
    blocks.iter().map(block_text_len).sum()
}

/// The body's size in points: smaller as the text gets longer, so it stays on the slide.
pub fn body_size(len: usize) -> u32 {
    if len > 700 {
        13
    } else if len > 480 {
        15
    } else if len > 300 {
        16
    } else {
        18
    }
}

/// The blocks worth laying out (a page break and a rule are dropped).
pub fn layout_blocks(blocks: &[Value]) -> Vec<Value> {
    blocks.iter().filter(|block| !matches!(block["kind"].as_str(), Some("pagebreak" | "rule"))).cloned().collect()
}

/// The slide's title, taking its first heading when it carries none of its own.
pub fn title_of(title: Option<&str>, blocks: &[Value]) -> (Option<String>, Vec<Value>) {
    let text = title.map(str::trim).filter(|text| !text.is_empty());
    if let Some(text) = text {
        return (Some(text.to_owned()), blocks.to_vec());
    }
    match blocks.first() {
        Some(first) if first["kind"].as_str() == Some("heading") => {
            let plain: String = first["runs"].as_array().map_or(String::new(), |runs| {
                runs.iter().filter_map(|run| run["text"].as_str()).collect::<Vec<_>>().join("")
            });
            let trimmed = plain.trim();
            if trimmed.is_empty() { (None, blocks.to_vec()) } else { (Some(trimmed.to_owned()), blocks[1..].to_vec()) }
        }
        _ => (None, blocks.to_vec()),
    }
}

/// Whether a slide is a title slide: a title, no visuals, only short paragraphs.
pub fn is_title_slide(title: bool, visuals: usize, only_paragraphs: bool, len: usize) -> bool {
    title && visuals == 0 && only_paragraphs && len <= TITLE_SLIDE_MAX
}

/// A box in inches.
pub fn box_of(x: f64, y: f64, w: f64, h: f64) -> Value {
    json!({"x": x, "y": y, "w": w, "h": h})
}

/// The title slide's boxes.
pub fn title_slide_boxes(has_text: bool) -> (Value, Option<Value>) {
    let title = box_of(0.9, 1.6, SLIDE_W - 1.8, 2.5);
    let text = has_text.then(|| box_of(0.9, 4.3, SLIDE_W - 1.8, 1.6));
    (title, text)
}

/// A content slide's title box.
pub fn content_title_box() -> Value {
    box_of(MX, 0.35, SLIDE_W - 2.0 * MX, 1.0)
}

/// The area under the title a content slide may use.
pub fn content_area(titled: bool) -> Value {
    let top = if titled { TOP_TITLED } else { TOP_PLAIN };
    box_of(MX, top, SLIDE_W - 2.0 * MX, SLIDE_H - BOTTOM_RESERVE - top)
}

/// The text column and the visual column of a content slide.
pub fn columns(area: &Value, has_text: bool, has_visual: bool) -> (Option<Value>, Value) {
    let (x, y, w, h) = (
        area["x"].as_f64().unwrap_or(MX),
        area["y"].as_f64().unwrap_or(TOP_PLAIN),
        area["w"].as_f64().unwrap_or(SLIDE_W),
        area["h"].as_f64().unwrap_or(1.0),
    );
    if !has_text {
        return (None, box_of(x, y, w, h));
    }
    let text_w = if has_visual { TEXT_COL } else { w };
    let text = box_of(x, y, text_w, h);
    let visual = if has_visual { box_of(x + text_w + COL_GAP, y, w - text_w - COL_GAP, h) } else { box_of(x, y, w, h) };
    (Some(text), visual)
}

/// The boxes of `count` visuals stacked in a column.
pub fn visual_boxes(vis: &Value, count: usize) -> Vec<Value> {
    let (x, y, w, h) = (
        vis["x"].as_f64().unwrap_or(0.0),
        vis["y"].as_f64().unwrap_or(0.0),
        vis["w"].as_f64().unwrap_or(1.0),
        vis["h"].as_f64().unwrap_or(1.0),
    );
    if count == 0 {
        return Vec::new();
    }
    let each = (h - GAP * (count as f64 - 1.0)) / count as f64;
    (0..count).map(|index| box_of(x, y + index as f64 * (each + GAP), w, each)).collect()
}

/// A picture's box inside `outer`, as big as fits with its own proportions, centred (fitBox).
pub fn fit_box(outer: &Value, width: f64, height: f64) -> Value {
    let (bx, by, bw, bh) = (
        outer["x"].as_f64().unwrap_or(0.0),
        outer["y"].as_f64().unwrap_or(0.0),
        outer["w"].as_f64().unwrap_or(1.0),
        outer["h"].as_f64().unwrap_or(1.0),
    );
    if width <= 0.0 || height <= 0.0 {
        return outer.clone();
    }
    let k = (bw / width).min(bh / height);
    let (w, h) = (width * k, height * k);
    box_of(bx + (bw - w) / 2.0, by + (bh - h) / 2.0, w, h)
}

/// A whole slide's layout, as the file and its preview place it.
pub fn layout(title: Option<&str>, blocks: &[Value], notes: Option<&str>) -> Value {
    let kept = layout_blocks(blocks);
    let (title, blocks) = title_of(title, &kept);
    let visuals: Vec<Value> =
        blocks.iter().filter(|block| is_visual(block["kind"].as_str().unwrap_or(""))).cloned().collect();
    let text: Vec<Value> =
        blocks.iter().filter(|block| !is_visual(block["kind"].as_str().unwrap_or(""))).cloned().collect();
    let len = text_len(&text);
    let only_paragraphs = text.iter().all(|block| block["kind"].as_str() == Some("paragraph"));
    let mut out = json!({"notes": notes.unwrap_or(""), "visuals": []});
    if is_title_slide(title.is_some(), visuals.len(), only_paragraphs, len) {
        let (title_box, text_box) = title_slide_boxes(!text.is_empty());
        out["kind"] = Value::String("title".to_owned());
        out["title"] = json!({"text": title.unwrap_or_default(), "box": title_box});
        if let Some(text_box) = text_box {
            out["text"] = json!({"blocks": text.len(), "box": text_box, "size": 20});
        }
        return out;
    }
    out["kind"] = Value::String("content".to_owned());
    if let Some(title) = title {
        out["title"] = json!({"text": title, "box": content_title_box()});
    }
    let area = content_area(true);
    let (text_col, vis_col) = columns(&area, !text.is_empty(), !visuals.is_empty());
    if let Some(text_box) = text_col {
        let size = body_size(if visuals.is_empty() { len } else { len * 2 });
        out["text"] = json!({"blocks": text.len(), "box": text_box, "size": size});
    }
    let boxes = visual_boxes(&vis_col, visuals.len());
    out["visuals"] = Value::Array(boxes.into_iter().map(|box_| json!({"box": box_})).collect());
    out
}

/// A slide row for the card.
pub fn slide_row(index: usize, laid: &Value) -> Value {
    json!({
        "index": index + 1,
        "kind": laid["kind"],
        "text": laid["text"]["blocks"].as_u64().unwrap_or(0),
        "visuals": laid["visuals"].as_array().map_or(0, Vec::len),
        "size": laid["text"]["size"].as_u64().unwrap_or(0),
    })
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(slides: usize, titled: usize, visuals: usize) -> Vec<(&'static str, String)> {
    vec![
        ("slides", count_label(slides)),
        ("titled", count_label(titled)),
        ("visuals", count_label(visuals)),
        ("ratio", format!("{:.2}", aspect())),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn para(text: &str) -> Value {
        json!({"kind": "paragraph", "runs": [{"text": text}]})
    }

    #[test]
    fn geometry() {
        assert!((SLIDE_W - 13.333).abs() < 1e-9);
        assert!((SLIDE_H - 7.5).abs() < 1e-9);
        assert!((MX - 0.6).abs() < 1e-9);
        assert!((TOP_TITLED - 1.5).abs() < 1e-9);
        assert!((TOP_PLAIN - 0.6).abs() < 1e-9);
        assert!((BOTTOM_RESERVE - 0.55).abs() < 1e-9);
        assert!((GAP - 0.25).abs() < 1e-9);
        assert!((TEXT_COL - 4.7).abs() < 1e-9);
        assert!((COL_GAP - 0.4).abs() < 1e-9);
        assert_eq!(TITLE_SLIDE_MAX, 160);
        assert!((slide_px(SLIDE_W) - 72.0).abs() < 1e-6);
        assert_eq!(slide_px(0.0), 72.0);
        assert!((aspect() - 1.777).abs() < 0.01);
        assert!(is_visual("chart"));
        assert!(is_visual("table"));
        assert!(is_visual("image"));
        assert!(!is_visual("paragraph"));
    }

    #[test]
    fn text_sizes() {
        assert_eq!(block_text_len(&para("hello")), 5);
        assert_eq!(block_text_len(&json!({"kind": "code", "text": "abc"})), 3);
        assert_eq!(
            block_text_len(&json!({"kind": "quote", "blocks": [{"kind": "paragraph", "runs": [{"text": "ab"}]}]})),
            2
        );
        assert_eq!(block_text_len(&json!({"kind": "list", "items": [{"runs": [{"text": "ab"}], "children": []}]})), 22);
        assert_eq!(block_text_len(&json!({"kind": "rule"})), 0);
        assert_eq!(text_len(&[para("abc"), para("de")]), 5);
        assert_eq!(text_len(&[]), 0);
        assert_eq!(body_size(800), 13);
        assert_eq!(body_size(500), 15);
        assert_eq!(body_size(350), 16);
        assert_eq!(body_size(100), 18);
    }

    #[test]
    fn titles() {
        assert_eq!(layout_blocks(&[para("a"), json!({"kind": "rule"}), json!({"kind": "pagebreak"})]).len(), 1);
        let (title, rest) = title_of(Some("  Given  "), &[para("a")]);
        assert_eq!(title.as_deref(), Some("Given"));
        assert_eq!(rest.len(), 1);
        let (title, rest) =
            title_of(None, &[json!({"kind": "heading", "runs": [{"text": "From heading"}]}), para("b")]);
        assert_eq!(title.as_deref(), Some("From heading"));
        assert_eq!(rest.len(), 1);
        let (title, rest) = title_of(None, &[json!({"kind": "heading", "runs": []}), para("b")]);
        assert!(title.is_none());
        assert_eq!(rest.len(), 2);
        assert!(is_title_slide(true, 0, true, 100));
        assert!(!is_title_slide(true, 1, true, 100));
        assert!(!is_title_slide(true, 0, false, 100));
        assert!(!is_title_slide(true, 0, true, 200));
        assert!(!is_title_slide(false, 0, true, 100));
    }

    #[test]
    fn boxes() {
        let (title_box, no_text) = title_slide_boxes(false);
        assert_eq!(title_box["y"], 1.6);
        assert!(no_text.is_none());
        let (_, text_box) = title_slide_boxes(true);
        assert_eq!(text_box.unwrap()["y"], 4.3);
        let area = content_area(true);
        assert_eq!(area["y"], TOP_TITLED);
        assert!((area["h"].as_f64().unwrap() - (SLIDE_H - BOTTOM_RESERVE - TOP_TITLED)).abs() < 1e-9);
        let (text, vis) = columns(&area, true, true);
        assert_eq!(text.unwrap()["w"], TEXT_COL);
        assert!(vis["x"].as_f64().unwrap() > MX + TEXT_COL);
        let (text, vis) = columns(&area, false, true);
        assert!(text.is_none());
        assert_eq!(vis["w"], area["w"]);
        let (text, vis) = columns(&area, true, false);
        assert_eq!(text.unwrap()["w"], area["w"]);
        assert_eq!(vis["w"], area["w"]);
        let vis_col = box_of(1.0, 1.0, 5.0, 4.0);
        assert!(visual_boxes(&vis_col, 0).is_empty());
        let one = visual_boxes(&vis_col, 1);
        assert_eq!(one[0]["h"], 4.0);
        let two = visual_boxes(&vis_col, 2);
        assert!((two[0]["h"].as_f64().unwrap() - (4.0 - GAP) / 2.0).abs() < 1e-9);
        assert!(two[1]["y"].as_f64().unwrap() > two[0]["y"].as_f64().unwrap());
        let fitted = fit_box(&box_of(0.0, 0.0, 4.0, 4.0), 2.0, 1.0);
        assert_eq!(fitted["w"], 4.0);
        assert_eq!(fitted["h"], 2.0);
        assert_eq!(fitted["y"], 1.0);
        let same = fit_box(&box_of(0.0, 0.0, 4.0, 4.0), 0.0, 0.0);
        assert_eq!(same["w"], 4.0);
    }

    #[test]
    fn layouts() {
        let slide = layout(Some("Quarterly"), &[para("Short body")], None);
        assert_eq!(slide["kind"], "title");
        assert_eq!(slide["title"]["text"], "Quarterly");
        assert_eq!(slide["text"]["size"], 20);
        let body = vec![json!({"kind": "chart"}), para("A long explanation")];
        let content = layout(Some("Chart"), &body, Some("notes"));
        assert_eq!(content["kind"], "content");
        assert_eq!(content["visuals"].as_array().unwrap().len(), 1);
        assert!(content["text"]["size"].as_u64().unwrap() <= 18);
        assert_eq!(content["notes"], "notes");
        let visual_only = layout(None, &[json!({"kind": "image"})], None);
        assert_eq!(visual_only["kind"], "content");
        assert!(visual_only.get("title").is_none());
        assert_eq!(visual_only["visuals"].as_array().unwrap().len(), 1);
        let long = layout(Some("T"), &[para(&"x".repeat(200))], None);
        assert_eq!(long["kind"], "content");
        let row = slide_row(0, &content);
        assert_eq!(row["index"], 1);
        assert_eq!(row["visuals"], 1);
        assert_eq!(count_label(1_500), "1.5K");
        assert_eq!(summary(2, 1, 1).len(), 4);
    }
}
