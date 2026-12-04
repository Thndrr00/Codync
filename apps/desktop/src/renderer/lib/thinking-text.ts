/**
 * A thinking step's text without its Markdown writing marks (OpenBot 0.83.0, #16951). GPT reasoning
 * summaries start each part with a bold title, such as `**Checking files**`, so the steps list used
 * to show the marks. It drops the same marks `messagePreview` and the terminal's roster preview drop,
 * line by line so the reasoning keeps its shape, plus HTML comments, which say nothing to a reader
 * (also when one spans lines). A thought with nothing left (a lone comment) is not a step. Trace
 * titles keep the raw text.
 */
const BLOCK_MARK = /^\s*(?:#{1,6}|>|[-*+]|\d+[.)])\s+/

/** The line without its comments: `<!-- … -->`, closed on it or by a later one. */
function withoutComment(line: string, open: boolean): { text: string; open: boolean } {
  let text = ''
  let rest = line
  for (;;) {
    if (open) {
      const end = rest.indexOf('-->')
      if (end < 0) return { text, open: true }
      rest = rest.slice(end + 3)
      open = false
      continue
    }
    const start = rest.indexOf('<!--')
    if (start < 0) return { text: text + rest, open }
    text += rest.slice(0, start)
    rest = rest.slice(start + 4)
    open = true
  }
}

export function thinkingText(text: string): string {
  const lines: string[] = []
  let open = false
  for (const raw of text.split(/\r?\n/)) {
    const body = withoutComment(raw, open)
    open = body.open
    // A line that held only a comment says nothing, so it does not leave a blank behind.
    if (raw.trim() && !body.text.trim()) continue
    lines.push(body.text.replace(BLOCK_MARK, '').replaceAll('**', '').replaceAll('`', '').trimEnd())
  }
  return lines.join('\n').trim()
}
