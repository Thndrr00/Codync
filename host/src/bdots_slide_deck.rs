#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `apps/mobile/src/features/live-files/slides/logic.ts` (Apache 2.0):
//! presentations on the phone. A slide is drawn in its own units (the deck's 1920×1080) scaled to the screen; its
//! texts are drawn as the web draws them (lists, levels, marks); the phone's text field holds one paragraph a line;
//! and a presentation shows the slides that aren't hidden.
//!
//! A line's frame comes from both of its ends. A finger answers to a box at least `min` points on each side, so a thin
//! line or a short caption on a small slide is still easy to tap. An ordered list restarts below and after it. Only
//! `botInsights` uses this.
//!
//! `bdots_slide_layout` lays a deck's blocks out in inches; this draws a slide the deck already has.

use serde_json::{Value, json};

/// A slide's width in slide units.
pub const DECK_W: f64 = 1920.0;

/// A slide's height in slide units.
pub const DECK_H: f64 = 1080.0;

/// Ems a list level indents (the web's 1.4em gutter).
pub const LEVEL_EM: f64 = 1.4;

/// Ems between two paragraphs.
pub const PARAGRAPH_GAP_EM: f64 = 0.3;

/// A line break inside a paragraph, as the field holds it.
pub const LINE_BREAK: &str = "\u{2028}";

/// The layouts "New slide" offers, in the web's order.
pub const SLIDE_LAYOUTS: &[&str] = &[
    "title",
    "title-body",
    "section",
    "two-columns",
    "image-left",
    "image-right",
    "big-number",
    "quote",
    "title-only",
    "blank",
];

/// A bullet list's markers by level.
const BULLETS: &[&str] = &["•", "◦", "▪", "▫", "·"];

/// A deck's size in slide units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DeckSize {
    pub w: f64,
    pub h: f64,
}

/// The deck's own size.
const DECK: DeckSize = DeckSize { w: DECK_W, h: DECK_H };

/// Where an element sits on a slide drawn at `k` points per unit.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ElementFrame {
    pub left: f64,
    pub top: f64,
    pub width: f64,
    pub height: f64,
    /// Degrees, clockwise around its middle.
    pub rot: f64,
}

/// A styled piece of a paragraph.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Run {
    pub text: String,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strike: bool,
    pub color: Option<String>,
}

/// A paragraph of rich text.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RichParagraph {
    pub runs: Vec<Run>,
    /// `bullet`, `ordered` or nothing.
    pub list: Option<String>,
    pub level: Option<f64>,
    pub align: Option<String>,
}

/// One paragraph as drawn: its marker, its indent and its alignment.
#[derive(Clone, Debug, PartialEq)]
pub struct DrawnParagraph {
    pub marker: Option<String>,
    /// Where the marker hangs, in ems of the box's size.
    pub marker_at: f64,
    /// Where the words start, in ems.
    pub indent: f64,
    pub align: Option<String>,
}

/// A run's look in the phone's words.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RunLook {
    pub font_weight: Option<&'static str>,
    pub font_style: Option<&'static str>,
    pub decoration: Option<&'static str>,
    pub color: Option<String>,
}

/// Points per slide unit for a slide `width` points wide.
pub fn slide_scale(width: f64, deck: DeckSize) -> f64 {
    if deck.w > 0.0 && width > 0.0 { width / deck.w } else { 0.0 }
}

/// How tall a slide `width` points wide is.
pub fn slide_height(width: f64, deck: DeckSize) -> f64 {
    if deck.w > 0.0 && width > 0.0 { width * deck.h / deck.w } else { 0.0 }
}

/// The biggest slide that fits a box whole, centered in it: `(width, height, left, top)`.
pub fn fit_slide(box_w: f64, box_h: f64, deck: DeckSize) -> (f64, f64, f64, f64) {
    if box_w <= 0.0 || box_h <= 0.0 || deck.w <= 0.0 || deck.h <= 0.0 {
        return (0.0, 0.0, 0.0, 0.0);
    }
    let width = box_w.min(box_h * deck.w / deck.h);
    let height = width * deck.h / deck.w;
    (width, height, (box_w - width) / 2.0, (box_h - height) / 2.0)
}

/// Where an element sits on a slide drawn at `k` points per unit: its box (a line's from both of its ends).
pub fn element_frame(kind: &str, x: f64, y: f64, w: f64, h: f64, rot: Option<f64>, k: f64) -> ElementFrame {
    let line = kind == "line";
    let left = if line { x.min(x + w) } else { x };
    let top = if line { y.min(y + h) } else { y };
    ElementFrame { left: left * k, top: top * k, width: w.abs() * k, height: h.abs() * k, rot: rot.unwrap_or(0.0) }
}

/// The box a finger answers to around an element: at least `min` on each side, grown evenly around it.
pub fn touch_slop(width: f64, height: f64, min: f64) -> (f64, f64, f64, f64) {
    let x = ((min - width) / 2.0).max(0.0);
    let y = ((min - height) / 2.0).max(0.0);
    (y, y, x, x)
}

/// Elements whose words the phone edits: text boxes and shapes' labels.
pub fn holds_text(kind: &str) -> bool {
    kind == "text" || kind == "shape"
}

/// Whether rich text has no words.
pub fn rich_empty(rich: &[RichParagraph]) -> bool {
    !rich.iter().any(|paragraph| paragraph.runs.iter().any(|run| !run.text.is_empty()))
}

/// Roles that hold a slide's headline.
fn is_headline(role: Option<&str>) -> bool {
    matches!(role, Some("title" | "number" | "quote"))
}

/// What an empty text box says while it can be edited; none for anything else.
pub fn placeholder_of(kind: &str, role: Option<&str>, rich: &[RichParagraph]) -> Option<&'static str> {
    if kind != "text" || !rich_empty(rich) {
        return None;
    }
    Some(if is_headline(role) { "title" } else { "text" })
}

/// What a text box is, in words.
pub fn part_of(kind: &str, role: Option<&str>) -> &'static str {
    if kind == "shape" {
        return "shape";
    }
    match role {
        Some("title") => "title",
        Some("subtitle") => "subtitle",
        Some("caption") => "caption",
        Some("number") => "number",
        Some("quote") => "quote",
        Some("body" | "body2") => "body",
        _ => "text",
    }
}

/// A list item's ordinal by paragraph, restarting below and after a list.
pub fn list_numbers(paragraphs: &[RichParagraph]) -> Vec<Option<usize>> {
    let mut counts: Vec<usize> = Vec::new();
    paragraphs
        .iter()
        .map(|paragraph| {
            let level = paragraph.level.unwrap_or(0.0).max(0.0).floor() as usize;
            counts.truncate((level + 1).min(counts.len()));
            if paragraph.list.as_deref() != Some("ordered") {
                counts.truncate(level.min(counts.len()));
                return None;
            }
            while counts.len() <= level {
                counts.push(0);
            }
            counts[level] += 1;
            Some(counts[level])
        })
        .collect()
}

/// One paragraph as drawn: its marker ("•", "1."), its hanging indent and its alignment.
pub fn drawn_paragraphs(rich: &[RichParagraph]) -> Vec<DrawnParagraph> {
    let numbers = list_numbers(rich);
    rich.iter()
        .enumerate()
        .map(|(index, paragraph)| {
            let level = (paragraph.level.unwrap_or(0.0).floor() as i64).clamp(0, 4) as usize;
            let marker = match paragraph.list.as_deref() {
                Some("bullet") => Some(BULLETS[level].to_owned()),
                Some("ordered") => Some(format!("{}.", numbers[index].unwrap_or(1))),
                _ => None,
            };
            DrawnParagraph {
                marker_at: level as f64 * LEVEL_EM,
                indent: (level + usize::from(marker.is_some())) as f64 * LEVEL_EM,
                marker,
                align: paragraph.align.clone(),
            }
        })
        .collect()
}

/// A run's look in the phone's words.
pub fn run_look(run: &Run) -> RunLook {
    let decoration = match (run.underline, run.strike) {
        (true, true) => Some("underline line-through"),
        (true, false) => Some("underline"),
        (false, true) => Some("line-through"),
        (false, false) => None,
    };
    RunLook {
        font_weight: if run.bold { Some("700") } else { None },
        font_style: if run.italic { Some("italic") } else { None },
        decoration,
        color: run.color.clone(),
    }
}

/// A text box's words for the field: one paragraph a line, a typed break as the line separator.
pub fn editor_text(rich: &[RichParagraph]) -> String {
    rich.iter()
        .map(|paragraph| {
            paragraph.runs.iter().map(|run| run.text.as_str()).collect::<String>().replace('\n', LINE_BREAK)
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// The field's words back as paragraphs' texts.
pub fn paragraph_texts(text: &str) -> Vec<String> {
    text.replace("\r\n", "\n").replace('\r', "\n").split('\n').map(|line| line.replace(LINE_BREAK, "\n")).collect()
}

/// A layout's key under the phone's words ("title-body" → "titleBody").
pub fn layout_key(layout: &str) -> String {
    let mut out = String::with_capacity(layout.len());
    let mut chars = layout.chars();
    while let Some(ch) = chars.next() {
        if ch == '-' {
            if let Some(next) = chars.next() {
                out.extend(next.to_uppercase());
            }
        } else {
            out.push(ch);
        }
    }
    out
}

/// Where a slide goes when moved one place up (-1) or down (1); none when it can't go that way.
pub fn move_target(index: usize, count: usize, step: i64) -> Option<usize> {
    let to = index as i64 + step;
    if to < 0 || to >= count as i64 { None } else { Some(to as usize) }
}

/// Where presenting starts: the slide asked for, or the first shown after it, as a place among the shown slides.
pub fn show_start(slides: &[(String, bool)], slide_id: Option<&str>) -> usize {
    let shown: Vec<usize> = (0..slides.len()).filter(|index| !slides[*index].1).collect();
    let Some(slide_id) = slide_id.filter(|id| !id.is_empty()) else { return 0 };
    if shown.is_empty() {
        return 0;
    }
    if let Some(at) = shown.iter().position(|index| slides[*index].0 == slide_id) {
        return at;
    }
    let Some(from) = slides.iter().position(|(id, _)| id == slide_id) else { return 0 };
    match (from + 1..slides.len()).find(|index| !slides[*index].1) {
        Some(next) => shown.iter().position(|index| *index == next).unwrap_or(0),
        None => 0,
    }
}

/// The state the card reads.
pub fn view() -> Value {
    let rich = vec![
        RichParagraph {
            runs: vec![Run { text: "Agenda".to_owned(), bold: true, ..Run::default() }],
            align: Some("left".to_owned()),
            ..RichParagraph::default()
        },
        RichParagraph {
            runs: vec![Run { text: "One".to_owned(), ..Run::default() }],
            list: Some("ordered".to_owned()),
            ..RichParagraph::default()
        },
        RichParagraph {
            runs: vec![Run { text: "Two".to_owned(), ..Run::default() }],
            list: Some("ordered".to_owned()),
            ..RichParagraph::default()
        },
        RichParagraph {
            runs: vec![Run {
                text: "Note".to_owned(),
                italic: true,
                underline: true,
                color: Some("#e5484d".to_owned()),
                ..Run::default()
            }],
            list: Some("bullet".to_owned()),
            level: Some(1.0),
            ..RichParagraph::default()
        },
    ];
    let numbers = list_numbers(&rich);
    let drawn = drawn_paragraphs(&rich);
    let look = run_look(&rich[3].runs[0]);
    let editor = editor_text(&rich);
    let fit = fit_slide(390.0, 844.0, DECK);
    let frame = element_frame("line", 100.0, 50.0, -40.0, 10.0, Some(15.0), 1.0);
    let slop = touch_slop(10.0, 400.0, 44.0);
    let slides = vec![("a".to_owned(), false), ("b".to_owned(), true), ("c".to_owned(), false)];
    json!({
        "headline": format!("{} layouts · {:.0}×{:.0}", SLIDE_LAYOUTS.len(), DECK.w, DECK.h),
        "tone": if rich_empty(&rich) { "secondary" } else { "accent" },
        "icon": "rectangle.on.rectangle",
        "deck": { "w": DECK.w, "h": DECK.h },
        "scale": slide_scale(960.0, DECK),
        "height": slide_height(960.0, DECK),
        "fit": { "w": fit.0, "h": fit.1, "left": fit.2, "top": fit.3 },
        "frame": { "left": frame.left, "top": frame.top, "width": frame.width, "height": frame.height, "rot": frame.rot },
        "slop": { "top": slop.0, "bottom": slop.1, "left": slop.2, "right": slop.3 },
        "numbers": numbers,
        "paragraphs": drawn.iter().map(|paragraph| json!({
            "marker": paragraph.marker,
            "markerAt": paragraph.marker_at,
            "indent": paragraph.indent,
            "align": paragraph.align,
        })).collect::<Vec<_>>(),
        "look": { "weight": look.font_weight, "style": look.font_style, "decoration": look.decoration, "color": look.color },
        "editor": editor,
        "texts": paragraph_texts(&editor),
        "key": layout_key("title-body"),
        "move": move_target(1, 3, 1),
        "start": show_start(&slides, Some("b")),
        "placeholder": placeholder_of("text", Some("title"), &[]),
        "part": part_of("shape", Some("body2")),
        "heldText": holds_text("shape"),
        "gap": PARAGRAPH_GAP_EM,
        "line": format!("{} paragraphs · {:.1} scale", rich.len(), slide_scale(960.0, DECK)),
        "summary": [
            { "key": "layouts", "value": SLIDE_LAYOUTS.len().to_string() },
            { "key": "deck", "value": format!("{:.0}×{:.0}", DECK.w, DECK.h) },
            { "key": "paragraphs", "value": rich.len().to_string() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paragraph(text: &str) -> RichParagraph {
        RichParagraph { runs: vec![Run { text: text.to_owned(), ..Run::default() }], ..RichParagraph::default() }
    }

    fn item(text: &str, list: &str, level: f64) -> RichParagraph {
        RichParagraph {
            runs: vec![Run { text: text.to_owned(), ..Run::default() }],
            list: Some(list.to_owned()),
            level: Some(level),
            ..RichParagraph::default()
        }
    }

    #[test]
    fn constants() {
        assert_eq!((DECK_W, DECK_H), (1920.0, 1080.0));
        assert_eq!((LEVEL_EM, PARAGRAPH_GAP_EM), (1.4, 0.3));
        assert_eq!(SLIDE_LAYOUTS.len(), 10);
        assert_eq!(SLIDE_LAYOUTS[1], "title-body");
        assert_eq!(LINE_BREAK, "\u{2028}");
    }

    #[test]
    fn a_slide_on_the_screen() {
        assert_eq!(slide_scale(960.0, DECK), 0.5);
        assert_eq!(slide_height(960.0, DECK), 540.0);
        // a width of nothing, or a deck of nothing
        assert_eq!(slide_scale(0.0, DECK), 0.0);
        assert_eq!(slide_height(960.0, DeckSize { w: 0.0, h: 1080.0 }), 0.0);
        // the biggest slide that fits, centered
        let (w, h, left, top) = fit_slide(960.0, 1080.0, DECK);
        assert_eq!((w, h, left, top), (960.0, 540.0, 0.0, 270.0));
        // a box of nothing fits nothing
        assert_eq!(fit_slide(0.0, 100.0, DECK), (0.0, 0.0, 0.0, 0.0));
        // the deck's own shape: 16:9
        let (w, h, _, _) = fit_slide(400.0, 400.0, DECK);
        assert_eq!((w, h), (400.0, 225.0));
    }

    #[test]
    fn an_elements_frame() {
        let frame = element_frame("text", 100.0, 50.0, 30.0, 20.0, None, 0.5);
        assert_eq!((frame.left, frame.top, frame.width, frame.height, frame.rot), (50.0, 25.0, 15.0, 10.0, 0.0));
        // a line's box comes from both of its ends
        let frame = element_frame("line", 100.0, 50.0, -40.0, -10.0, Some(15.0), 1.0);
        assert_eq!((frame.left, frame.top, frame.width, frame.height, frame.rot), (60.0, 40.0, 40.0, 10.0, 15.0));
        // a thin line still answers to a finger
        let (top, bottom, left, right) = touch_slop(10.0, 400.0, 44.0);
        assert_eq!((top, bottom), (17.0, 17.0));
        assert_eq!((left, right), (17.0, 17.0));
        // a big element grows no slop
        assert_eq!(touch_slop(400.0, 400.0, 44.0), (0.0, 0.0, 0.0, 0.0));
    }

    #[test]
    fn what_holds_words() {
        assert!(holds_text("text"));
        assert!(holds_text("shape"));
        assert!(!holds_text("image"));
        assert!(rich_empty(&[]));
        assert!(rich_empty(&[paragraph("")]));
        assert!(!rich_empty(&[paragraph("hi")]));
        // an empty text box says what it is; a filled one says nothing
        assert_eq!(placeholder_of("text", Some("title"), &[]), Some("title"));
        assert_eq!(placeholder_of("text", Some("number"), &[]), Some("title"));
        assert_eq!(placeholder_of("text", Some("body"), &[]), Some("text"));
        assert_eq!(placeholder_of("text", Some("title"), &[paragraph("x")]), None);
        assert_eq!(placeholder_of("shape", Some("title"), &[]), None);
        // its part
        assert_eq!(part_of("shape", Some("body2")), "shape");
        assert_eq!(part_of("text", Some("body2")), "body");
        assert_eq!(part_of("text", Some("title")), "title");
        assert_eq!(part_of("text", Some("weird")), "text");
        assert_eq!(part_of("text", None), "text");
    }

    #[test]
    fn an_ordered_list_restarts() {
        let numbers = list_numbers(&[
            item("a", "ordered", 0.0),
            item("b", "ordered", 0.0),
            item("c", "bullet", 0.0),
            item("d", "ordered", 0.0),
        ]);
        assert_eq!(numbers, [Some(1), Some(2), None, Some(1)]);
        // a deeper level counts on its own and goes back
        let numbers = list_numbers(&[
            item("a", "ordered", 0.0),
            item("b", "ordered", 1.0),
            item("c", "ordered", 1.0),
            item("d", "ordered", 0.0),
        ]);
        assert_eq!(numbers, [Some(1), Some(1), Some(2), Some(2)]);
        // nothing listed at all
        assert_eq!(list_numbers(&[paragraph("x")]), [None]);
    }

    #[test]
    fn the_drawn_paragraphs() {
        let drawn = drawn_paragraphs(&[paragraph("Title"), item("One", "ordered", 0.0), item("Deep", "bullet", 2.0)]);
        assert_eq!(drawn[0].marker, None);
        assert_eq!((drawn[0].indent, drawn[0].marker_at), (0.0, 0.0));
        assert_eq!(drawn[1].marker.as_deref(), Some("1."));
        assert_eq!((drawn[1].indent, drawn[1].marker_at), (1.4, 0.0));
        // a level-two bullet hangs and indents three ems
        assert_eq!(drawn[2].marker.as_deref(), Some("▪"));
        assert_eq!((drawn[2].marker_at, drawn[2].indent), (2.8, 4.2));
        // a level past the markers' five stays at the deepest
        let deep = drawn_paragraphs(&[item("x", "bullet", 9.0)]);
        assert_eq!(deep[0].marker.as_deref(), Some("·"));
        assert_eq!(deep[0].marker_at, 5.6);
    }

    #[test]
    fn a_runs_look() {
        let look = run_look(&Run {
            bold: true,
            italic: true,
            underline: true,
            strike: true,
            color: Some("#123456".to_owned()),
            ..Run::default()
        });
        assert_eq!(look.font_weight, Some("700"));
        assert_eq!(look.font_style, Some("italic"));
        assert_eq!(look.decoration, Some("underline line-through"));
        assert_eq!(look.color.as_deref(), Some("#123456"));
        assert_eq!(run_look(&Run::default()), RunLook::default());
        let underline = run_look(&Run { underline: true, ..Run::default() });
        assert_eq!(underline.decoration, Some("underline"));
        let strike = run_look(&Run { strike: true, ..Run::default() });
        assert_eq!(strike.decoration, Some("line-through"));
    }

    #[test]
    fn the_editors_words() {
        let rich = vec![
            RichParagraph {
                runs: vec![
                    Run { text: "One".to_owned(), ..Run::default() },
                    Run { text: " run".to_owned(), ..Run::default() },
                ],
                ..RichParagraph::default()
            },
            RichParagraph {
                runs: vec![Run { text: "Two\nlines".to_owned(), ..Run::default() }],
                ..RichParagraph::default()
            },
        ];
        let parsed = editor_text(&rich);
        assert_eq!(parsed, format!("One run\nTwo{LINE_BREAK}lines"));
        // and back
        let texts = paragraph_texts(&parsed);
        assert_eq!(texts.len(), 2);
        assert_eq!(texts[0], "One run");
        assert_eq!(texts[1], "Two\nlines");
        // a field's own new lines, and Windows' returns
        assert_eq!(paragraph_texts("a\r\nb\rc"), ["a", "b", "c"]);
        assert_eq!(editor_text(&[]), "");
    }

    #[test]
    fn the_layouts_and_the_order() {
        assert_eq!(layout_key("title-body"), "titleBody");
        assert_eq!(layout_key("two-columns"), "twoColumns");
        assert_eq!(layout_key("blank"), "blank");
        assert_eq!(move_target(1, 3, 1), Some(2));
        assert_eq!(move_target(0, 3, -1), None);
        assert_eq!(move_target(2, 3, 1), None);
    }

    #[test]
    fn where_presenting_starts() {
        let slides = vec![("a".to_owned(), false), ("b".to_owned(), true), ("c".to_owned(), false)];
        // the slide asked for is shown
        assert_eq!(show_start(&slides, Some("a")), 0);
        assert_eq!(show_start(&slides, Some("c")), 1);
        // hidden: the first shown after it
        assert_eq!(show_start(&slides, Some("b")), 1);
        // nothing asked, an unknown id, or all hidden
        assert_eq!(show_start(&slides, None), 0);
        assert_eq!(show_start(&slides, Some("gone")), 0);
        let hidden = vec![("a".to_owned(), true)];
        assert_eq!(show_start(&hidden, Some("a")), 0);
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["deck"]["w"], 1920.0);
        assert_eq!(state["scale"], 0.5);
        assert_eq!(state["height"], 540.0);
        assert_eq!(state["fit"]["left"], 0.0);
        assert_eq!(state["fit"]["w"], 390.0);
        assert_eq!(state["frame"]["left"], 60.0);
        assert_eq!(state["numbers"][1], 1);
        assert_eq!(state["paragraphs"][3]["marker"], "◦");
        assert_eq!(state["look"]["decoration"], "underline");
        assert_eq!(state["key"], "titleBody");
        assert_eq!(state["move"], 2);
        assert_eq!(state["start"], 1);
        assert_eq!(state["placeholder"], "title");
        assert_eq!(state["part"], "shape");
        assert_eq!(state["summary"][0]["key"], "layouts");
        assert!(state["line"].as_str().unwrap().contains("4 paragraphs"));
    }
}
