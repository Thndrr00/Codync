//! A settings file saved as "UTF-8 with BOM" by a Windows editor (Notepad, PowerShell's `>`)
//! starts with U+FEFF before the JSON or the front matter. Every reader of a file a person may
//! have edited by hand strips it, so the file is read instead of silently skipped (OpenBot
//! `triage-20136` for themes, `f36e3e2117` for saved custom endpoints).

/// `text` without a leading byte-order mark. UTF-16 is not decoded: its bytes are not UTF-8 at
/// all, so a file saved that way still fails to parse and stays skipped.
pub(crate) fn without(text: &str) -> &str {
    text.strip_prefix('\u{feff}').unwrap_or(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_leading_mark_is_removed() {
        assert_eq!(without("\u{feff}{\"a\":1}"), "{\"a\":1}");
        assert_eq!(without("{\"a\":1}"), "{\"a\":1}");
        assert_eq!(without(""), "");
        // A mark that is not first is content, and the call is a no-op.
        assert_eq!(without("a\u{feff}"), "a\u{feff}");
        // Removing the mark is what makes a BOM file parse, which is the whole point.
        let with_mark = "\u{feff}{\"version\":1}";
        assert!(serde_json::from_str::<serde_json::Value>(with_mark).is_err());
        assert!(serde_json::from_str::<serde_json::Value>(without(with_mark)).is_ok());
    }
}
