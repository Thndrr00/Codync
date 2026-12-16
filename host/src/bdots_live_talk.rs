#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `apps/mobile/src/features/live-files/talk/logic.ts` (Apache 2.0): a live
//! file's own conversation — the quote over the composer, the line under the file, the agent "Ask Atlas" calls, and the
//! comment pins a canvas, a picture, a video or a PDF draws.
//!
//! A spreadsheet's label is "Sheet!Range"; a slide's label carries its number. A picture's, a video's or a PDF's
//! comment is pinned where it points (a point or an area in fractions), with its number in the conversation's order;
//! a resolved pin leaves the picture but keeps its number. A pin keeps the screen's own size at any zoom, its corner on
//! its spot. Only `botInsights` uses this.
//!
//! `bdots_picture_zoom` moves a picture; `bdots_canvas_board` draws its shapes.

use serde_json::{Value, json};

/// The draft's pin key: it stands for no message yet.
pub const DRAFT_PIN: &str = "draft";

/// A pin on a picture, on screen: its height and the most width a tap reaches it by.
pub const MEDIA_PIN_H: f64 = 24.0;
pub const MEDIA_PIN_W: f64 = 48.0;

/// A point or an area, in fractions (0 to 1) of the picture, the video's frame or the PDF's page.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mark {
    pub x: f64,
    pub y: f64,
    pub w: Option<f64>,
    pub h: Option<f64>,
}

/// The part of a file a message is about.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Selection {
    pub label: String,
    pub sheet: Option<String>,
    pub range: Option<String>,
    pub slide: Option<u32>,
    pub point: Option<(f64, f64)>,
    pub text: Option<String>,
    pub block: Option<String>,
    pub mark: Option<Mark>,
    pub time: Option<f64>,
    pub page: Option<u32>,
    pub version: Option<u32>,
}

/// A message of a live file's conversation, as the pins read it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TalkMessage {
    pub id: String,
    pub author_type: String,
    pub author_id: String,
    /// The file its `liveRef` names.
    pub artifact_id: Option<String>,
    /// The comment's spot on a canvas (a point).
    pub point: Option<(f64, f64)>,
    pub selection: Option<Selection>,
    /// Whether its pin was resolved.
    pub resolved: bool,
}

/// A comment pinned on a canvas: a message of its conversation whose `liveRef` names a point.
#[derive(Clone, Debug, PartialEq)]
pub struct TalkPin {
    pub message_id: String,
    pub author_type: String,
    pub author_id: String,
    /// Its number, in the conversation's order (1 for the first pin).
    pub n: usize,
    pub x: f64,
    pub y: f64,
}

/// A comment with a pin on a picture, a video or a PDF.
#[derive(Clone, Debug, PartialEq)]
pub struct MediaPin {
    pub message_id: String,
    pub author_type: String,
    pub author_id: String,
    /// Its number, oldest first.
    pub n: usize,
    pub selection: Selection,
    pub resolved: bool,
    /// Made on a version older than the one shown: drawn faded.
    pub old: bool,
}

/// What the line under a file says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TalkLine {
    /// An agent at work in the conversation now.
    Working { agent_id: String, text: String, count: usize },
    /// The last message, and how many.
    Last { text: String, count: usize },
    /// Nobody wrote yet.
    Start,
}

/// A spreadsheet's label is "Sheet!Range": its sheet's name and its range ("Custos", "C2:D6").
pub fn sheet_parts(label: &str) -> Option<(String, String)> {
    let at = label.rfind('!')?;
    if at == 0 || at == label.len() - 1 {
        return None;
    }
    Some((label[..at].to_owned(), label[at + 1..].to_owned()))
}

/// What a file's conversation is about: a live file's kind, or a picture's, a video's or a PDF's by its type.
pub fn talk_kind(kind: &str, content_type: Option<&str>) -> Option<&'static str> {
    match kind {
        "spreadsheet" => return Some("spreadsheet"),
        "slides" => return Some("slides"),
        "canvas" => return Some("canvas"),
        "document" => return Some("document"),
        _ => {}
    }
    let content_type = content_type?;
    if content_type.starts_with("image/") {
        Some("image")
    } else if content_type.starts_with("video/") {
        Some("video")
    } else if content_type == "application/pdf" {
        Some("pdf")
    } else {
        None
    }
}

/// A comment's pin number, as its app wrote it in the label; none when the label is no number.
fn pin_number(selection: &Selection) -> Option<u32> {
    let label = selection.label.as_str();
    if label.is_empty() || label.len() > 5 || !label.chars().all(|ch| ch.is_ascii_digit()) {
        return None;
    }
    label.parse().ok()
}

/// A message's words on one line: Markdown's fences, images and marks out, links to their words.
pub fn one_line(text: &str) -> String {
    let mut body = String::new();
    let mut fenced = false;
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
            body.push(' ');
            continue;
        }
        if fenced {
            continue;
        }
        body.push_str(&strip_links(line));
        body.push(' ');
    }
    let bare: String = body.chars().filter(|ch| !matches!(ch, '*' | '_' | '`' | '~' | '#' | '>')).collect();
    bare.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The first `]` (or `)`) at or after `start`.
fn find_char(chars: &[char], start: usize, target: char) -> Option<usize> {
    (start..chars.len()).find(|index| chars[*index] == target)
}

/// A line without images, its links kept as their words.
fn strip_links(line: &str) -> String {
    let chars: Vec<char> = line.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        let image = chars[i] == '!' && chars.get(i + 1) == Some(&'[');
        let link = chars[i] == '[';
        if image || link {
            let open = if image { i + 1 } else { i };
            if let Some(close) = find_char(&chars, open + 1, ']') {
                if chars.get(close + 1) == Some(&'(') {
                    if let Some(end) = find_char(&chars, close + 2, ')') {
                        if !image {
                            out.extend(&chars[open + 1..close]);
                        }
                        i = end + 1;
                        continue;
                    }
                }
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

/// "Atlas: Done, summed by status.": the name, then the words on one line.
pub fn last_words(name: &str, text: &str) -> String {
    let words = one_line(text);
    if name.is_empty() {
        return words;
    }
    if words.is_empty() { name.to_owned() } else { format!("{name}: {words}") }
}

/// The line's state: an agent at work wins, then the last message; nothing written yet: the invitation.
pub fn talk_line(count: i64, working: Option<(&str, &str)>, last: Option<(&str, &str)>) -> TalkLine {
    let n = usize::try_from(count.max(0)).unwrap_or(0);
    if let Some((agent_id, text)) = working {
        if !text.is_empty() {
            return TalkLine::Working { agent_id: agent_id.to_owned(), text: text.to_owned(), count: n };
        }
    }
    if let Some((name, text)) = last {
        if !text.is_empty() || !name.is_empty() {
            return TalkLine::Last { text: last_words(name, text), count: n };
        }
    }
    if n > 0 { TalkLine::Last { text: String::new(), count: n } } else { TalkLine::Start }
}

/// The file's agent, whom "Ask Atlas" calls; only agents this person may ask.
pub fn file_agent_id(
    created_by: (&str, &str),
    spoke: &[(&str, &str)],
    participants: &[(&str, &str)],
    right_hand_id: Option<&str>,
    agent_ids: &[String],
    askable: &[String],
) -> Option<String> {
    let ok = |who: &(&str, &str)| -> Option<String> {
        let (kind, id) = *who;
        if kind == "agent" && !id.is_empty() && askable.iter().any(|allowed| allowed == id) {
            Some(id.to_owned())
        } else {
            None
        }
    };
    if let Some(id) = ok(&created_by) {
        return Some(id);
    }
    if let Some(id) = spoke.iter().rev().find_map(ok) {
        return Some(id);
    }
    if let Some(id) = participants.iter().rev().find_map(ok) {
        return Some(id);
    }
    if let Some(id) = right_hand_id.filter(|id| askable.iter().any(|allowed| allowed == *id)) {
        return Some(id.to_owned());
    }
    agent_ids.iter().find(|id| askable.contains(id)).cloned()
}

/// What "Ask Atlas" writes in the composer: the agent's handle, ready for the person's words.
pub fn ask_text(handle: &str, words: &str) -> String {
    if words.is_empty() { format!("@{handle} ") } else { format!("@{handle} {words}") }
}

/// The pins a canvas draws: the conversation's messages about this file with a point, numbered as written.
pub fn talk_pins(file_id: &str, messages: &[TalkMessage]) -> Vec<TalkPin> {
    let mut pins: Vec<TalkPin> = Vec::new();
    for message in messages {
        let at = if message.artifact_id.as_deref() == Some(file_id) { message.point } else { None };
        let Some((x, y)) = at else { continue };
        if !x.is_finite() || !y.is_finite() {
            continue;
        }
        pins.push(TalkPin {
            message_id: message.id.clone(),
            author_type: message.author_type.clone(),
            author_id: message.author_id.clone(),
            n: pins.len() + 1,
            x,
            y,
        });
    }
    pins
}

/// Whether a selection pins something: a mark, a moment or a page.
fn is_pinned(selection: &Selection) -> bool {
    selection.mark.is_some() || selection.time.is_some() || selection.page.is_some()
}

/// The comments with a pin on this file, numbered oldest first (resolved ones keep their number).
pub fn media_pins(file_id: &str, messages: &[TalkMessage], version: u32) -> Vec<MediaPin> {
    let mut pins: Vec<MediaPin> = Vec::new();
    for message in messages {
        let selection = if message.artifact_id.as_deref() == Some(file_id) { message.selection.clone() } else { None };
        let Some(selection) = selection else { continue };
        if !is_pinned(&selection) {
            continue;
        }
        pins.push(MediaPin {
            message_id: message.id.clone(),
            author_type: message.author_type.clone(),
            author_id: message.author_id.clone(),
            n: pins.len() + 1,
            old: selection.version.is_some_and(|shown| shown < version),
            selection,
            resolved: message.resolved,
        });
    }
    pins
}

/// The conversation's messages with mine still on their way after them, each once.
pub fn with_sending(
    messages: &[(String, Option<String>)],
    sending: &[(String, Option<String>)],
) -> Vec<(String, Option<String>)> {
    if sending.is_empty() {
        return messages.to_vec();
    }
    let echoed: Vec<&String> = messages.iter().filter_map(|(_, client)| client.as_ref()).collect();
    let mut out = messages.to_vec();
    for (id, client) in sending {
        if messages.iter().any(|(seen, _)| seen == id) {
            continue;
        }
        if let Some(client) = client {
            if echoed.iter().any(|seen| *seen == client) {
                continue;
            }
        }
        out.push((id.clone(), client.clone()));
    }
    out
}

/// The pins drawn on a picture: those with a mark, open.
pub fn picture_pins(pins: &[MediaPin]) -> Vec<MediaPin> {
    pins.iter().filter(|pin| pin.selection.mark.is_some() && !pin.resolved).cloned().collect()
}

/// Where a mark's pin stands: an area's top right corner, a point itself.
pub fn pin_anchor(mark: &Mark) -> (f64, f64) {
    match mark.w {
        Some(w) => (mark.x + w, mark.y),
        None => (mark.x, mark.y),
    }
}

/// The pin under a tap on the picture, the newest on top; the index into `pins`, or none.
pub fn pin_under(pins: &[MediaPin], tap: (f64, f64, f64, f64)) -> Option<usize> {
    for index in (0..pins.len()).rev() {
        let Some(mark) = pins[index].selection.mark.as_ref() else { continue };
        let (spot_x, spot_y) = pin_anchor(mark);
        let dx = (tap.0 - spot_x) * tap.2;
        let dy = (tap.1 - spot_y) * tap.3;
        if (-6.0..=MEDIA_PIN_W + 6.0).contains(&dx) && (-MEDIA_PIN_H - 10.0..=10.0).contains(&dy) {
            return Some(index);
        }
    }
    None
}

/// A fraction in ten-thousandths.
fn fraction(value: f64) -> f64 {
    (value * 10_000.0).round() / 10_000.0
}

/// A tap that marks, as a comment's point; none off the picture (the black around it).
pub fn point_mark(at: (f64, f64)) -> Option<Mark> {
    if !((0.0..=1.0).contains(&at.0) && (0.0..=1.0).contains(&at.1)) {
        return None;
    }
    Some(Mark { x: fraction(at.0), y: fraction(at.1), w: None, h: None })
}

/// The quote a new comment opens its conversation with: its number, where it points, and the version on screen.
pub fn comment_selection(
    pins: usize,
    mark: Option<Mark>,
    time: Option<f64>,
    page: Option<u32>,
    version: u32,
) -> Selection {
    Selection {
        label: (pins + 1).to_string(),
        mark,
        time: time.map(|seconds| (seconds.max(0.0) * 10.0).round() / 10.0),
        page: page.map(|page| page.max(1)),
        version: Some(version),
        ..Selection::default()
    }
}

/// The comment being written, as a pin on the file: the person's face and the number it will take.
pub fn draft_pin(
    about: Option<&Selection>,
    about_file: Option<&str>,
    file_id: &str,
    me: Option<(&str, &str)>,
) -> Option<MediaPin> {
    let (author_type, author_id) = me?;
    let selection = about.filter(|_| about_file == Some(file_id))?;
    selection.mark?;
    Some(MediaPin {
        message_id: DRAFT_PIN.to_owned(),
        author_type: author_type.to_owned(),
        author_id: author_id.to_owned(),
        n: pin_number(selection).map_or(0, |n| n as usize),
        selection: selection.clone(),
        resolved: false,
        old: false,
    })
}

/// A PDF page's pins (`page` from 1): its open comments with a mark there.
pub fn page_pins(pins: &[MediaPin], page: u32) -> Vec<MediaPin> {
    pins.iter()
        .filter(|pin| pin.selection.page == Some(page) && pin.selection.mark.is_some() && !pin.resolved)
        .cloned()
        .collect()
}

/// Two selections are the same part of the file.
pub fn selection_key(selection: Option<&Selection>) -> String {
    let Some(selection) = selection else { return String::new() };
    let mark = selection.mark.map(|mark| {
        json!({
            "x": mark.x,
            "y": mark.y,
            "w": mark.w,
            "h": mark.h,
        })
    });
    json!([
        selection.label,
        selection.sheet,
        selection.range,
        selection.slide,
        selection.point,
        selection.text,
        selection.block,
        mark,
        selection.time,
        selection.page,
    ])
    .to_string()
}

/// The state the card reads.
pub fn view() -> Value {
    let file = "f1";
    let messages = vec![
        TalkMessage {
            id: "m1".to_owned(),
            author_type: "agent".to_owned(),
            author_id: "atlas".to_owned(),
            artifact_id: Some(file.to_owned()),
            point: Some((0.25, 0.5)),
            selection: Some(Selection {
                label: "1".to_owned(),
                mark: Some(Mark { x: 0.25, y: 0.5, w: None, h: None }),
                version: Some(2),
                ..Selection::default()
            }),
            resolved: false,
        },
        TalkMessage {
            id: "m2".to_owned(),
            author_type: "person".to_owned(),
            author_id: "u1".to_owned(),
            artifact_id: Some(file.to_owned()),
            point: None,
            selection: Some(Selection {
                label: "2".to_owned(),
                mark: Some(Mark { x: 0.1, y: 0.2, w: Some(0.3), h: Some(0.2) }),
                time: Some(42.4),
                page: Some(3),
                version: Some(1),
                ..Selection::default()
            }),
            resolved: true,
        },
    ];
    let canvas_pins = talk_pins(file, &messages);
    let pins = media_pins(file, &messages, 2);
    let open = picture_pins(&pins);
    let sheet = sheet_parts("Custos!C2:D6");
    let line = talk_line(2, Some(("atlas", "Summing by status")), Some(("Atlas", "**Done**, summed")));
    let sending =
        with_sending(&[("m1".to_owned(), Some("c1".to_owned()))], &[("m9".to_owned(), Some("c1".to_owned()))]);
    let mark = point_mark((0.25, 0.5)).unwrap_or_default();
    let draft = draft_pin(Some(&pins[0].selection), Some(file), file, Some(("person", "u1")));
    let quote = comment_selection(2, Some(mark), Some(42.47), Some(3), 2);
    json!({
        "headline": format!("{} pins · {}", pins.len(), sheet.as_ref().map_or("", |(_, range)| range.as_str())),
        "tone": if open.is_empty() { "secondary" } else { "accent" },
        "icon": "text.bubble",
        "kind": talk_kind("spreadsheet", None),
        "sheet": sheet.as_ref().map(|(sheet, range)| json!({ "sheet": sheet, "range": range })).unwrap_or(Value::Null),
        "line": match &line {
            TalkLine::Working { agent_id, text, count } => json!({ "state": "working", "agent": agent_id, "text": text, "count": count }),
            TalkLine::Last { text, count } => json!({ "state": "last", "text": text, "count": count }),
            TalkLine::Start => json!({ "state": "start", "text": null, "count": 0 }),
        },
        "last": last_words("Atlas", "**Done**, summed"),
        "oneLine": one_line("[docs](https://x) ![a](b) **here**"),
        "ask": ask_text("atlas", "sum it"),
        "agent": file_agent_id(
            ("person", "u1"),
            &[("agent", "atlas")],
            &[],
            Some("atlas"),
            &["atlas".to_owned()],
            &["atlas".to_owned()],
        ),
        "canvasPins": canvas_pins.len(),
        "pins": pins.len(),
        "open": open.len(),
        "old": pins.first().map(|pin| pin.old),
        "anchor": { "x": pin_anchor(&mark).0, "y": pin_anchor(&mark).1 },
        "under": pin_under(&pins, (0.25, 0.5, 1_000.0, 800.0)),
        "point": { "x": mark.x, "y": mark.y },
        "draft": draft.as_ref().map(|pin| json!({ "id": pin.message_id, "n": pin.n })),
        "page": page_pins(&pins, 3).len(),
        "sending": sending.len(),
        "quote": { "label": quote.label, "mark": quote.mark.map(|mark| json!({ "x": mark.x, "y": mark.y, "w": mark.w, "h": mark.h })), "time": quote.time, "page": quote.page, "version": quote.version },
        "key": selection_key(Some(&pins[0].selection)),
        "draftPin": DRAFT_PIN,
        "pinSize": { "w": MEDIA_PIN_W, "h": MEDIA_PIN_H },
        "lineKey": format!("{} pins · {} open", pins.len(), open.len()),
        "summary": [
            { "key": "pins", "value": pins.len().to_string() },
            { "key": "open", "value": open.len().to_string() },
            { "key": "canvas", "value": canvas_pins.len().to_string() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mark(x: f64, y: f64, w: Option<f64>) -> Mark {
        Mark { x, y, w, h: w.map(|_| 0.2) }
    }

    fn message(id: &str, file: &str, point: Option<(f64, f64)>) -> TalkMessage {
        TalkMessage {
            id: id.to_owned(),
            author_type: "person".to_owned(),
            author_id: "u1".to_owned(),
            artifact_id: Some(file.to_owned()),
            point,
            ..TalkMessage::default()
        }
    }

    #[test]
    fn constants() {
        assert_eq!(DRAFT_PIN, "draft");
        assert_eq!((MEDIA_PIN_H, MEDIA_PIN_W), (24.0, 48.0));
    }

    #[test]
    fn a_spreadsheets_label() {
        assert_eq!(sheet_parts("Custos!C2:D6"), Some(("Custos".to_owned(), "C2:D6".to_owned())));
        assert_eq!(sheet_parts("A!B!C"), Some(("A!B".to_owned(), "C".to_owned())));
        assert_eq!(sheet_parts("no bang"), None);
        assert_eq!(sheet_parts("!A1"), None);
        assert_eq!(sheet_parts("A1!"), None);
    }

    #[test]
    fn what_a_file_talks_about() {
        assert_eq!(talk_kind("spreadsheet", None), Some("spreadsheet"));
        assert_eq!(talk_kind("canvas", None), Some("canvas"));
        assert_eq!(talk_kind("file", Some("image/png")), Some("image"));
        assert_eq!(talk_kind("file", Some("video/mp4")), Some("video"));
        assert_eq!(talk_kind("file", Some("application/pdf")), Some("pdf"));
        assert_eq!(talk_kind("file", Some("text/plain")), None);
        assert_eq!(talk_kind("file", None), None);
    }

    #[test]
    fn words_on_one_line() {
        assert_eq!(one_line("**Fix** the *bug*"), "Fix the bug");
        assert_eq!(one_line("# A title"), "A title");
        assert_eq!(one_line("`code` and ~gone~"), "code and gone");
        assert_eq!(one_line("[docs](https://x) here"), "docs here");
        assert_eq!(one_line("![a](b) gone"), "gone");
        // a fenced block is not words of the line
        assert_eq!(one_line("before\n```\ncode\n```\nafter"), "before after");
        assert_eq!(one_line("  one   two  "), "one two");
    }

    #[test]
    fn the_last_line() {
        assert_eq!(last_words("Atlas", "**Done**, summed"), "Atlas: Done, summed");
        assert_eq!(last_words("", "**Done**"), "Done");
        assert_eq!(last_words("Atlas", ""), "Atlas");
        assert_eq!(last_words("", ""), "");
    }

    #[test]
    fn the_line_under_a_file() {
        assert_eq!(
            talk_line(2, Some(("atlas", "Summing")), Some(("Atlas", "Hi"))),
            TalkLine::Working { agent_id: "atlas".to_owned(), text: "Summing".to_owned(), count: 2 }
        );
        // an agent with nothing to say leaves the last message
        assert_eq!(
            talk_line(2, Some(("atlas", "")), Some(("Atlas", "Hi"))),
            TalkLine::Last { text: "Atlas: Hi".to_owned(), count: 2 }
        );
        // words and nobody: the count alone
        assert_eq!(talk_line(2, None, None), TalkLine::Last { text: String::new(), count: 2 });
        assert_eq!(talk_line(0, None, None), TalkLine::Start);
        // a negative count is nothing
        assert_eq!(talk_line(-3, None, None), TalkLine::Start);
        // an empty last with a name still shows the name
        assert_eq!(talk_line(1, None, Some(("Atlas", ""))), TalkLine::Last { text: "Atlas".to_owned(), count: 1 });
    }

    #[test]
    fn the_files_agent() {
        let askable = vec!["atlas".to_owned(), "max".to_owned()];
        // the one that made it
        assert_eq!(file_agent_id(("agent", "atlas"), &[], &[], None, &[], &askable).as_deref(), Some("atlas"));
        // not one this person may ask: the last agent that spoke
        assert_eq!(
            file_agent_id(("agent", "ghost"), &[("agent", "max"), ("person", "u1")], &[], None, &[], &askable)
                .as_deref(),
            Some("max")
        );
        // then the last agent among those who took part
        assert_eq!(
            file_agent_id(("person", "u1"), &[], &[("agent", "atlas")], None, &[], &askable).as_deref(),
            Some("atlas")
        );
        // then the right hand, then the first this person may ask
        assert_eq!(file_agent_id(("person", "u1"), &[], &[], Some("max"), &[], &askable).as_deref(), Some("max"));
        assert_eq!(
            file_agent_id(
                ("person", "u1"),
                &[],
                &[],
                Some("ghost"),
                &["ghost".to_owned(), "atlas".to_owned()],
                &askable
            )
            .as_deref(),
            Some("atlas")
        );
        assert_eq!(file_agent_id(("person", "u1"), &[], &[], None, &[], &[]), None);
        assert_eq!(ask_text("atlas", "sum it"), "@atlas sum it");
        assert_eq!(ask_text("atlas", ""), "@atlas ");
    }

    #[test]
    fn the_canvas_pins() {
        let messages = vec![
            message("m1", "f1", Some((0.2, 0.3))),
            message("m2", "other", Some((0.4, 0.5))),
            message("m3", "f1", None),
            message("m4", "f1", Some((f64::NAN, 0.5))),
            message("m5", "f1", Some((0.6, 0.7))),
        ];
        let pins = talk_pins("f1", &messages);
        assert_eq!(pins.len(), 2);
        assert_eq!((pins[0].message_id.as_str(), pins[0].n), ("m1", 1));
        assert_eq!((pins[1].message_id.as_str(), pins[1].n, pins[1].x), ("m5", 2, 0.6));
    }

    #[test]
    fn the_picture_pins() {
        let messages = vec![
            TalkMessage {
                id: "m1".to_owned(),
                author_type: "agent".to_owned(),
                author_id: "atlas".to_owned(),
                artifact_id: Some("f1".to_owned()),
                selection: Some(Selection {
                    label: "1".to_owned(),
                    mark: Some(mark(0.2, 0.3, None)),
                    version: Some(2),
                    ..Selection::default()
                }),
                ..TalkMessage::default()
            },
            TalkMessage {
                id: "m2".to_owned(),
                author_type: "person".to_owned(),
                author_id: "u1".to_owned(),
                artifact_id: Some("f1".to_owned()),
                selection: Some(Selection {
                    label: "2".to_owned(),
                    page: Some(3),
                    version: Some(1),
                    ..Selection::default()
                }),
                resolved: true,
                ..TalkMessage::default()
            },
            // no mark, moment or page: no pin
            message("m3", "f1", None),
        ];
        let pins = media_pins("f1", &messages, 2);
        assert_eq!(pins.len(), 2);
        assert_eq!((pins[0].n, pins[0].old), (1, false));
        // made on an older version, resolved, and on page 3
        assert_eq!((pins[1].n, pins[1].old, pins[1].resolved), (2, true, true));
        let open = picture_pins(&pins);
        assert_eq!(open.len(), 1);
        assert_eq!(open[0].message_id, "m1");
        assert_eq!(page_pins(&pins, 3).len(), 0);
        // an open one on page 3 counts
        let mut with_page = pins.clone();
        with_page.push(MediaPin {
            message_id: "m4".to_owned(),
            author_type: "person".to_owned(),
            author_id: "u1".to_owned(),
            n: 3,
            selection: Selection {
                label: "3".to_owned(),
                page: Some(3),
                mark: Some(mark(0.4, 0.4, None)),
                ..Selection::default()
            },
            resolved: false,
            old: false,
        });
        assert_eq!(page_pins(&with_page, 3).len(), 1);
        assert_eq!(page_pins(&with_page, 2).len(), 0);
    }

    #[test]
    fn mine_still_on_their_way() {
        let messages = vec![("m1".to_owned(), Some("c1".to_owned()))];
        // the server's copy is already in: the local one goes
        let sent = with_sending(&messages, &[("m9".to_owned(), Some("c1".to_owned()))]);
        assert_eq!(sent.len(), 1);
        // the same id twice, also once
        let sent = with_sending(&messages, &[("m1".to_owned(), None)]);
        assert_eq!(sent.len(), 1);
        // a new one stays at the end
        let sent = with_sending(&messages, &[("m9".to_owned(), Some("c9".to_owned()))]);
        assert_eq!(sent.len(), 2);
        assert_eq!(sent[1].0, "m9");
        assert_eq!(with_sending(&messages, &[]), messages);
    }

    #[test]
    fn where_a_pin_stands() {
        assert_eq!(pin_anchor(&mark(0.2, 0.3, None)), (0.2, 0.3));
        // an area's pin is its top right corner
        let (x, y) = pin_anchor(&mark(0.2, 0.3, Some(0.4)));
        assert!((x - 0.6).abs() < 1e-9 && y == 0.3);
    }

    #[test]
    fn the_pin_under_a_tap() {
        let pins = vec![MediaPin {
            message_id: "m1".to_owned(),
            author_type: "person".to_owned(),
            author_id: "u1".to_owned(),
            n: 1,
            selection: Selection { label: "1".to_owned(), mark: Some(mark(0.5, 0.5, None)), ..Selection::default() },
            resolved: false,
            old: false,
        }];
        // on its corner, within the pin's own size
        assert_eq!(pin_under(&pins, (0.5, 0.5, 1_000.0, 800.0)), Some(0));
        assert_eq!(pin_under(&pins, (0.51, 0.5, 1_000.0, 800.0)), Some(0));
        // far from it
        assert_eq!(pin_under(&pins, (0.9, 0.9, 1_000.0, 800.0)), None);
        // below the pin's height
        assert_eq!(pin_under(&pins, (0.5, 0.54, 1_000.0, 800.0)), None);
        // a pin with no mark answers nothing
        let bare = vec![MediaPin { selection: Selection::default(), ..pins[0].clone() }];
        assert_eq!(pin_under(&bare, (0.5, 0.5, 1_000.0, 800.0)), None);
    }

    #[test]
    fn a_tap_that_marks() {
        let marked = point_mark((0.123456, 0.5)).unwrap();
        assert_eq!((marked.x, marked.y), (0.1235, 0.5));
        assert!(marked.w.is_none());
        assert_eq!(point_mark((1.2, 0.5)), None);
        assert_eq!(point_mark((-0.1, 0.5)), None);
        assert!(point_mark((0.0, 1.0)).is_some());
    }

    #[test]
    fn the_quote_of_a_new_comment() {
        let quote = comment_selection(2, Some(mark(0.2, 0.3, None)), Some(42.47), Some(0), 3);
        assert_eq!(quote.label, "3");
        assert_eq!(quote.time, Some(42.5));
        // a page counts from one
        assert_eq!(quote.page, Some(1));
        assert_eq!(quote.version, Some(3));
        // nothing pointed at: no mark, no moment, no page
        let quote = comment_selection(0, None, None, None, 1);
        assert_eq!(quote.label, "1");
        assert!(quote.mark.is_none() && quote.time.is_none() && quote.page.is_none());
    }

    #[test]
    fn the_drafts_pin() {
        let selection = Selection { label: "4".to_owned(), mark: Some(mark(0.2, 0.3, None)), ..Selection::default() };
        // the quote is about this file, and the person is known
        let draft = draft_pin(Some(&selection), Some("f1"), "f1", Some(("person", "u1"))).unwrap();
        assert_eq!((draft.message_id.as_str(), draft.n), (DRAFT_PIN, 4));
        assert_eq!((draft.author_type.as_str(), draft.author_id.as_str()), ("person", "u1"));
        // another file's quote, no person, or no mark: no pin
        assert!(draft_pin(Some(&selection), Some("f2"), "f1", Some(("person", "u1"))).is_none());
        assert!(draft_pin(Some(&selection), Some("f1"), "f1", None).is_none());
        let bare = Selection { label: "1".to_owned(), ..Selection::default() };
        assert!(draft_pin(Some(&bare), Some("f1"), "f1", Some(("person", "u1"))).is_none());
        // a label that is no number is the first
        let odd = Selection { label: "x".to_owned(), mark: Some(mark(0.2, 0.3, None)), ..Selection::default() };
        assert_eq!(draft_pin(Some(&odd), Some("f1"), "f1", Some(("person", "u1"))).unwrap().n, 0);
    }

    #[test]
    fn two_selections_alike() {
        let one = Selection { label: "1".to_owned(), time: Some(4.5), ..Selection::default() };
        let same = one.clone();
        assert_eq!(selection_key(Some(&one)), selection_key(Some(&same)));
        let other = Selection { label: "2".to_owned(), ..one.clone() };
        assert_ne!(selection_key(Some(&one)), selection_key(Some(&other)));
        // nothing selected is nothing
        assert_eq!(selection_key(None), "");
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["kind"], "spreadsheet");
        assert_eq!(state["sheet"]["range"], "C2:D6");
        assert_eq!(state["last"], "Atlas: Done, summed");
        assert_eq!(state["oneLine"], "docs here");
        assert_eq!(state["ask"], "@atlas sum it");
        assert_eq!(state["agent"], "atlas");
        assert_eq!(state["canvasPins"], 1);
        assert_eq!(state["pins"], 2);
        assert_eq!(state["open"], 1);
        assert_eq!(state["old"], false);
        assert_eq!(state["page"], 0);
        assert_eq!(state["sending"], 1);
        assert_eq!(state["quote"]["time"], 42.5);
        assert_eq!(state["draftPin"], "draft");
        assert_eq!(state["summary"][0]["key"], "pins");
        assert!(state["lineKey"].as_str().unwrap().starts_with("2 pins · 1 open"));
    }
}
