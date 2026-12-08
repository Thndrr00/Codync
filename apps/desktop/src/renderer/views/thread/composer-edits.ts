// Composer shortcuts as pure edits (idea 27, as Android's ComposerEdits). Each returns one
// replacement of a range, never the whole draft, so the field keeps its undo history and the
// caller only moves the selection. No shortcut sends anything.

export interface ComposerEdit {
  start: number
  end: number
  replacement: string
  selectionStart: number
  selectionEnd: number
}

const FENCE = '```'

/**
 * Wraps the selection in code: a single line becomes inline code, several lines a fenced block.
 * With nothing selected, inserts an empty pair and puts the cursor between. A selection that
 * already holds a fence is left alone (null), since it would end the new block early.
 */
export function wrapInCode(text: string, selStart: number, selEnd: number): ComposerEdit | null {
  const [start, end] = ordered(text, selStart, selEnd)
  const selected = text.slice(start, end)
  if (selected.includes(FENCE)) return null
  return selected === ''
    ? inlineCode('', start, end)
    : selected.includes('\n') ? fenced(text, selected, start, end) : inlineCode(selected, start, end)
}

/** Inserts a fenced block on its own lines, around the selection when there is one. */
export function insertCodeBlock(text: string, selStart: number, selEnd: number): ComposerEdit | null {
  const [start, end] = ordered(text, selStart, selEnd)
  const selected = text.slice(start, end)
  return selected.includes(FENCE) ? null : fenced(text, selected, start, end)
}

/** Prefixes every line of the selection (or the cursor's line) with a quote marker. */
export function quote(text: string, selStart: number, selEnd: number): ComposerEdit {
  const [start, end] = ordered(text, selStart, selEnd)
  const lineStart = text.lastIndexOf('\n', start - 1) + 1
  const at = text.indexOf('\n', end)
  const lineEnd = at < 0 ? text.length : at
  const quoted = text.slice(lineStart, lineEnd).split('\n').map((l) => `> ${l}`).join('\n')
  return { start: lineStart, end: lineEnd, replacement: quoted, selectionStart: lineStart, selectionEnd: lineStart + quoted.length }
}

/** Formats a whole message's text as a multi-line quote to insert into the draft (idea 34's fallback). */
export function quoteText(text: string): string {
  return text.split('\n').map((l) => `> ${l}`).join('\n')
}

/** A list item's marker: its indent, the marker itself and how far the text starts (openbot 084-A06). */
const LIST_ITEM = /^([ \t]*)((?:[-*+]|\d+[.)])[ \t]+)/
const THEMATIC_BREAK = /^\s{0,3}(?:(?:-[ \t]*){3,}|(?:\*[ \t]*){3,}|(?:_[ \t]*){3,})$/

interface ListLine {
  start: number
  indent: number
  /** The marker plus the spaces after it: what a child item indents by. */
  markerWidth: number
}

function listLine(text: string, start: number): ListLine | null {
  const at = text.indexOf('\n', start)
  const content = text.slice(start, at < 0 ? text.length : at)
  if (THEMATIC_BREAK.test(content)) return null
  const item = LIST_ITEM.exec(content)
  if (!item) return null
  return { start, indent: item[1]!.length, markerWidth: item[2]!.length }
}

/** The nearest list line above that `accept`s, stopping at a plain line that ends the list. */
function earlierListLine(text: string, start: number, accept: (line: ListLine) => boolean): ListLine | null {
  let from = start
  while (from > 0) {
    from = from < 2 ? 0 : text.lastIndexOf('\n', from - 2) + 1
    const line = listLine(text, from)
    if (line) {
      if (accept(line)) return line
      continue
    }
    const at = text.indexOf('\n', from)
    const content = text.slice(from, at < 0 ? text.length : at)
    if (content.trim() && !/^[ \t]/.test(content)) return null
  }
  return null
}

/** Whether the line at `start` sits inside a fence, where a dash is code and not a list item. */
function insideFence(text: string, start: number): boolean {
  let open = false
  for (const line of text.slice(0, start).split('\n')) {
    if (/^\s*(?:```|~~~)/.test(line)) open = !open
  }
  return open
}

/** The indent Tab or Shift+Tab moves this item to: under its previous sibling, or out to its parent. */
function indentFor(text: string, line: ListLine, direction: 'in' | 'out'): number {
  if (direction === 'in') {
    const above = earlierListLine(text, line.start, (item) => item.indent <= line.indent)
    return above?.indent === line.indent ? line.indent + above.markerWidth : line.indent
  }
  if (line.indent === 0) return 0
  return earlierListLine(text, line.start, (item) => item.indent < line.indent)?.indent ?? 0
}

/**
 * Tab indents a list item in the message box and Shift+Tab moves it out (openbot 084-A06): the new
 * indent is the parent's marker width, so the sent message reads as a nested list, and the item's
 * child lines move with it. Numbers stay as they are. A line that is not a list item returns null,
 * which leaves Tab its other jobs (a mention pick, steering a busy agent, moving the focus).
 */
export function indentList(text: string, selStart: number, selEnd: number, direction: 'in' | 'out'): ComposerEdit | null {
  const [start, end] = ordered(text, selStart, selEnd)
  const last = end > start && text[end - 1] === '\n' ? end - 1 : end
  const edits: { start: number; end: number; text: string }[] = []
  let moved = -1
  for (let lineStart = start === 0 ? 0 : text.lastIndexOf('\n', start - 1) + 1; lineStart <= last;) {
    const next = text.indexOf('\n', lineStart)
    const lineEnd = next < 0 ? text.length : next
    if (lineStart >= moved) {
      const line = listLine(text, lineStart)
      // A list item indents; a fenced line is code and a plain line is not a list, so Tab keeps its jobs.
      if (line && !insideFence(text, lineStart)) {
        const delta = indentFor(text, line, direction) - line.indent
        // The item and the lines it holds move as one, so the list keeps its shape.
        for (let at = lineStart; ;) {
          const stop = text.indexOf('\n', at)
          const content = text.slice(at, stop < 0 ? text.length : stop)
          const indent = content.length - content.trimStart().length
          if (at !== lineStart && content.trim() && indent <= line.indent) { moved = at; break }
          if (delta !== 0 && content.trim()) edits.push({ start: at, end: at + indent, text: ' '.repeat(Math.max(0, indent + delta)) })
          if (stop < 0) { moved = text.length + 1; break }
          at = stop + 1
        }
      } else if (text.slice(lineStart, lineEnd).trim()) return null
    }
    if (next < 0) break
    lineStart = next + 1
  }
  if (!edits.length) return null
  // One edit over the range the moved lines span, so one undo reverses the whole indent.
  const from = edits[0]!.start
  const to = edits[edits.length - 1]!.end
  let replacement = ''
  let cursor = from
  let selectionStart = start
  let selectionEnd = end
  for (const edit of edits) {
    replacement += text.slice(cursor, edit.start) + edit.text
    const shift = edit.text.length - (edit.end - edit.start)
    if (edit.start <= selectionStart) selectionStart += shift
    if (edit.start < selectionEnd) selectionEnd += shift
    cursor = edit.end
  }
  return { start: from, end: to, replacement: replacement + text.slice(cursor, to), selectionStart, selectionEnd }
}

function inlineCode(selected: string, start: number, end: number): ComposerEdit {
  const replacement = `\`${selected}\``
  return selected === ''
    ? { start, end, replacement, selectionStart: start + 1, selectionEnd: start + 1 }
    : { start, end, replacement, selectionStart: start + 1, selectionEnd: start + 1 + selected.length }
}

function fenced(text: string, selected: string, start: number, end: number): ComposerEdit {
  const before = start > 0 && text[start - 1] !== '\n' ? '\n' : ''
  const after = end < text.length && text[end] !== '\n' ? '\n' : ''
  const open = `${before}${FENCE}\n`
  const replacement = `${open}${selected}\n${FENCE}${after}`
  const bodyStart = start + open.length
  return selected === ''
    ? { start, end, replacement, selectionStart: bodyStart, selectionEnd: bodyStart }
    : { start, end, replacement, selectionStart: bodyStart, selectionEnd: bodyStart + selected.length }
}

/** The selection as `start <= end`, clamped to the text; a reversed drag is the same range. */
function ordered(text: string, a: number, b: number): [number, number] {
  const lo = Math.max(0, Math.min(a, b))
  const hi = Math.max(0, Math.max(a, b))
  return [Math.min(lo, text.length), Math.min(hi, text.length)]
}
