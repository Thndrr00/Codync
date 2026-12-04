package com.codync.android.core

/**
 * A thinking step's text without its Markdown writing marks (OpenBot 0.83.0, #16951): GPT reasoning
 * summaries start each part with a bold title, such as `**Checking files**`, and the steps used to
 * show the marks. Drops the same marks the roster preview drops, line by line so the reasoning keeps
 * its shape, plus HTML comments, which say nothing to a reader (also when one spans lines). A thought
 * with nothing left (a lone comment) is not a step. Trace titles keep the raw text.
 */
private val thinkingBlockMark = Regex("^\\s*(?:#{1,6}|>|[-*+]|\\d+[.)])\\s+")

/** The line without its comments: `<!-- … -->`, closed on it or by a later one. */
private fun withoutThinkingComment(line: String, wasOpen: Boolean): Pair<String, Boolean> {
    val text = StringBuilder()
    var rest = line
    var open = wasOpen
    while (true) {
        if (open) {
            val end = rest.indexOf("-->")
            if (end < 0) return text.toString() to true
            rest = rest.substring(end + 3)
            open = false
            continue
        }
        val start = rest.indexOf("<!--")
        if (start < 0) return (text.toString() + rest) to open
        text.append(rest, 0, start)
        rest = rest.substring(start + 4)
        open = true
    }
}

fun thinkingText(text: String): String {
    val lines = mutableListOf<String>()
    var open = false
    for (raw in text.lines()) {
        val (body, stillOpen) = withoutThinkingComment(raw, open)
        open = stillOpen
        // A line that held only a comment says nothing, so it does not leave a blank behind.
        if (raw.isNotBlank() && body.isBlank()) continue
        lines += body.replace(thinkingBlockMark, "").replace("**", "").replace("`", "").trimEnd()
    }
    return lines.joinToString("\n").trim()
}
