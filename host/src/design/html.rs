//! A small, dependency-free HTML reader: the tags, attributes and text of an artifact's page, enough to
//! inspect its headings, landmarks, images and links without launching a browser.
//!
//! It is not a general HTML parser. It reads the start and end tags a document contains (attributes may
//! hold `>` inside quotes), skips comments, doctypes and the contents of `script`, `style` and
//! `template`, and decodes the entities that matter to a label or a link. Malformed markup is read the
//! way a browser would guess at it: whatever it can't make sense of is left as text.

/// One start or end tag, with its attributes and where it sits in the document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tag {
    /// Lowercase element name (`h1`, `nav`).
    pub name: String,
    /// Lowercase attribute names with their decoded values, in the order written.
    pub attrs: Vec<(String, String)>,
    /// The index of the `<`.
    pub start: usize,
    /// The index just past the tag's `>`.
    pub end: usize,
    /// A `</name>` tag.
    pub closing: bool,
}

impl Tag {
    /// The first value written for `name`, if the tag has it.
    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs.iter().find(|(key, _)| key == name).map(|(_, value)| value.as_str())
    }
}

/// Every start and end tag in `html`, in document order. Raw text elements are kept as their opening tag
/// only; their contents and closing tag are skipped.
pub fn tags(html: &str) -> Vec<Tag> {
    let mut found = Vec::new();
    let mut index = 0;
    while index < html.len() {
        let Some(offset) = html[index..].find('<') else { break };
        let at = index + offset;
        let rest = &html[at..];
        if rest.starts_with("<!--") {
            index = rest.find("-->").map_or(html.len(), |end| at + end + 3);
            continue;
        }
        if rest.starts_with("<!") || rest.starts_with("<?") {
            index = rest.find('>').map_or(html.len(), |end| at + end + 1);
            continue;
        }
        let Some(tag) = tag_at(html, at) else {
            index = at + 1;
            continue;
        };
        index = tag.end;
        if !tag.closing && is_raw_text(&tag.name) {
            index = after_raw_text(html, tag.end, &tag.name);
        }
        found.push(tag);
    }
    found
}

/// The text a fragment holds: its tags and the contents of raw text elements dropped, entities decoded,
/// whitespace collapsed to one space each. What a heading or an `aria-label` reads as.
pub fn text(fragment: &str) -> String {
    let mut out = String::new();
    let mut cursor = 0;
    let mut index = 0;
    while index < fragment.len() {
        if fragment.as_bytes()[index] == b'<' {
            let rest = &fragment[index..];
            let skip = if rest.starts_with("<!--") {
                Some(rest.find("-->").map_or(fragment.len(), |end| index + end + 3))
            } else if rest.starts_with("<!") || rest.starts_with("<?") {
                Some(rest.find('>').map_or(fragment.len(), |end| index + end + 1))
            } else {
                None
            };
            if let Some(end) = skip {
                out.push_str(&fragment[cursor..index]);
                index = end;
                cursor = index;
                continue;
            }
            if let Some(tag) = tag_at(fragment, index) {
                out.push_str(&fragment[cursor..index]);
                index = if !tag.closing && is_raw_text(&tag.name) {
                    after_raw_text(fragment, tag.end, &tag.name)
                } else {
                    tag.end
                };
                cursor = index;
                continue;
            }
        }
        index += fragment[index..].chars().next().map_or(1, char::len_utf8);
    }
    out.push_str(&fragment[cursor..]);
    collapse(&decode_entities(&out))
}

fn is_raw_text(name: &str) -> bool {
    matches!(name, "script" | "style" | "template")
}

/// The first tag at `index`, when one starts there.
fn tag_at(html: &str, index: usize) -> Option<Tag> {
    let bytes = html.as_bytes();
    if bytes.get(index) != Some(&b'<') {
        return None;
    }
    let mut cursor = index + 1;
    let closing = bytes.get(cursor) == Some(&b'/');
    if closing {
        cursor += 1;
    }
    let name_start = cursor;
    while cursor < bytes.len() && is_name_byte(bytes[cursor]) {
        cursor += 1;
    }
    if cursor == name_start {
        return None;
    }
    let name = html[name_start..cursor].to_ascii_lowercase();
    if closing {
        let end = html[cursor..].find('>').map_or(html.len(), |offset| cursor + offset + 1);
        return Some(Tag { name, attrs: Vec::new(), start: index, end, closing: true });
    }
    let (attrs, end) = attributes(html, cursor);
    Some(Tag { name, attrs, start: index, end, closing: false })
}

fn is_name_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b':')
}

/// A tag's attributes from `cursor` to its `>`, with the index just past that.
fn attributes(html: &str, mut cursor: usize) -> (Vec<(String, String)>, usize) {
    let bytes = html.as_bytes();
    let mut attrs = Vec::new();
    loop {
        while cursor < bytes.len() && bytes[cursor].is_ascii_whitespace() {
            cursor += 1;
        }
        let Some(&byte) = bytes.get(cursor) else { return (attrs, html.len()) };
        if byte == b'>' {
            return (attrs, cursor + 1);
        }
        if byte == b'/' {
            cursor += 1;
            continue;
        }
        let name_start = cursor;
        while cursor < bytes.len()
            && !bytes[cursor].is_ascii_whitespace()
            && !matches!(bytes[cursor], b'=' | b'>' | b'/')
        {
            cursor += 1;
        }
        if cursor == name_start {
            // Something that can't start an attribute name: step over a whole character and keep reading.
            cursor += html[cursor..].chars().next().map_or(1, char::len_utf8);
            continue;
        }
        let name = html[name_start..cursor].to_ascii_lowercase();
        while cursor < bytes.len() && bytes[cursor].is_ascii_whitespace() {
            cursor += 1;
        }
        let mut value = String::new();
        if bytes.get(cursor) == Some(&b'=') {
            cursor += 1;
            while cursor < bytes.len() && bytes[cursor].is_ascii_whitespace() {
                cursor += 1;
            }
            match bytes.get(cursor).copied() {
                Some(quote @ (b'"' | b'\'')) => {
                    cursor += 1;
                    let value_start = cursor;
                    while cursor < bytes.len() && bytes[cursor] != quote {
                        cursor += 1;
                    }
                    value = decode_entities(&html[value_start..cursor]);
                    if cursor < bytes.len() {
                        cursor += 1;
                    }
                }
                _ => {
                    let value_start = cursor;
                    while cursor < bytes.len() && !bytes[cursor].is_ascii_whitespace() && bytes[cursor] != b'>' {
                        cursor += 1;
                    }
                    value = decode_entities(&html[value_start..cursor]);
                }
            }
        }
        attrs.push((name, value));
    }
}

/// The index just past `</name>`'s `>`, from the opening tag's end.
fn after_raw_text(html: &str, from: usize, name: &str) -> usize {
    let needle = format!("</{name}");
    match find_ci(&html[from..], &needle) {
        Some(offset) => {
            let close = from + offset;
            html[close..].find('>').map_or(html.len(), |end| close + end + 1)
        }
        None => html.len(),
    }
}

fn find_ci(haystack: &str, needle: &str) -> Option<usize> {
    let hay = haystack.as_bytes();
    let needle = needle.as_bytes();
    if needle.is_empty() || needle.len() > hay.len() {
        return None;
    }
    (0..=hay.len() - needle.len()).find(|&start| hay[start..start + needle.len()].eq_ignore_ascii_case(needle))
}

/// The named and numeric entities a label or a link is likely to carry.
fn decode_entities(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut rest = value;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        let after = &rest[at..];
        let decoded = after.find(';').filter(|end| *end <= 10).and_then(|end| entity(&after[1..end]));
        match decoded {
            Some(text) => {
                out.push_str(&text);
                rest = &after[after.find(';').map_or(after.len(), |end| end + 1)..];
            }
            None => {
                out.push('&');
                rest = &after[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

fn entity(name: &str) -> Option<String> {
    match name {
        "amp" => return Some("&".into()),
        "lt" => return Some("<".into()),
        "gt" => return Some(">".into()),
        "quot" => return Some("\"".into()),
        "apos" => return Some("'".into()),
        "nbsp" => return Some(" ".into()),
        _ => {}
    }
    let number = name.strip_prefix('#')?;
    let code = match number.strip_prefix('x').or_else(|| number.strip_prefix('X')) {
        Some(hex) => u32::from_str_radix(hex, 16).ok()?,
        None => number.parse().ok()?,
    };
    char::from_u32(code).filter(|character| !character.is_control() || character.is_whitespace()).map(String::from)
}

fn collapse(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut pending_space = false;
    for character in text.chars() {
        if character.is_whitespace() {
            pending_space = !out.is_empty();
            continue;
        }
        if pending_space {
            out.push(' ');
            pending_space = false;
        }
        out.push(character);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tags_keep_their_name_attributes_and_position() {
        let html = r#"<p class="lead" data-note="a > b">Hi</p>"#;
        let found = tags(html);
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].name, "p");
        assert_eq!(found[0].attr("class"), Some("lead"));
        assert_eq!(found[0].attr("data-note"), Some("a > b"), "a > inside quotes isn't the tag's end");
        assert_eq!(&html[found[0].start..found[0].end], r#"<p class="lead" data-note="a > b">"#);
        assert!(found[1].closing);
        assert_eq!(found[1].name, "p");
    }

    #[test]
    fn comments_and_raw_text_are_not_read_as_tags() {
        let html = r#"<!-- <h1>old</h1> --><script>const s = "<h2>no</h2>";</script><h1>Yes</h1>"#;
        let found = tags(html);
        let opened: Vec<&str> = found.iter().filter(|tag| !tag.closing).map(|tag| tag.name.as_str()).collect();
        assert_eq!(opened, ["script", "h1"]);
        assert_eq!(text(html), "Yes", "the script's contents never become page text");
    }

    #[test]
    fn text_decodes_entities_and_collapses_whitespace() {
        assert_eq!(text("  Q3 &amp; <strong>beyond</strong>\n "), "Q3 & beyond");
        assert_eq!(text("Caf&#233; &#x2014; open"), "Café — open");
        assert_eq!(text("a < b"), "a < b", "a lone < stays text");
    }
}
