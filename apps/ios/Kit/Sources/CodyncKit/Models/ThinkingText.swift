import Foundation

/// A thinking step's text without its Markdown writing marks (OpenBot 0.83.0, #16951): GPT reasoning
/// summaries start each part with a bold title, such as `**Checking files**`, and the steps used to
/// show the marks. Drops the same marks `MessagePreview` drops, line by line so the reasoning keeps
/// its shape, plus HTML comments, which say nothing to a reader (also when one spans lines). A thought
/// with nothing left (a lone comment) is not a step. Trace titles keep the raw text.
public enum ThinkingText {
    private static let blockMark = try! NSRegularExpression(pattern: "^\\s*(?:#{1,6}|>|[-*+]|\\d+[.)])\\s+")

    /// The line without its comments: `<!-- … -->`, closed on it or by a later one.
    private static func withoutComment(_ line: String, open wasOpen: Bool) -> (text: String, open: Bool) {
        var text = ""
        var rest = Substring(line)
        var open = wasOpen
        while true {
            if open {
                guard let end = rest.range(of: "-->") else { return (text, true) }
                rest = rest[end.upperBound...]
                open = false
                continue
            }
            guard let start = rest.range(of: "<!--") else { return (text + rest, open) }
            text += rest[..<start.lowerBound]
            rest = rest[start.upperBound...]
            open = true
        }
    }

    public static func text(_ text: String) -> String {
        var lines: [String] = []
        var open = false
        for raw in text.components(separatedBy: .newlines) {
            let body = withoutComment(raw, open: open)
            open = body.open
            // A line that held only a comment says nothing, so it does not leave a blank behind.
            if !raw.trimmingCharacters(in: .whitespaces).isEmpty && body.text.trimmingCharacters(in: .whitespaces).isEmpty {
                continue
            }
            let marked = blockMark.stringByReplacingMatches(in: body.text, range: NSRange(body.text.startIndex..., in: body.text), withTemplate: "")
            lines.append(marked.replacingOccurrences(of: "**", with: "").replacingOccurrences(of: "`", with: "")
                .replacingOccurrences(of: "[ \\t]+$", with: "", options: .regularExpression))
        }
        return lines.joined(separator: "\n").trimmingCharacters(in: .whitespacesAndNewlines)
    }
}
