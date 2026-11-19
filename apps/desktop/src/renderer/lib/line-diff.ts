/**
 * A line diff for two versions of an artifact's HTML: each row names the line on the left and on the right, with
 * unchanged lines paired. Long documents are compared by their common start and end, with the changed middle marked
 * as a block, so a 5 MiB artifact doesn't turn a sheet into a million-row table.
 */

/** One row of the side-by-side diff; a missing side is the gap opposite an added or removed line. */
export interface DiffRow {
  left?: number
  right?: number
  leftText?: string
  rightText?: string
  kind: 'same' | 'add' | 'remove' | 'change'
}

/** The most lines one side may have for a full comparison; longer documents compare by blocks. */
const MAX_LINES = 1200
/** The most cells a full table may hold (lines × lines); past it, blocks. */
const MAX_CELLS = 400_000

/** The rows comparing `before` with `after`, line by line. */
export function lineDiff(before: string, after: string): { rows: DiffRow[]; truncated: boolean } {
  const a = before.split('\n')
  const b = after.split('\n')
  if (a.length > MAX_LINES || b.length > MAX_LINES || a.length * b.length > MAX_CELLS) return blocks(a, b)
  // One table cell per pair: 0 leaves it out, 1 keeps it. It is small enough here to hold whole.
  const table = Array.from({ length: a.length + 1 }, () => new Uint32Array(b.length + 1))
  for (let i = a.length - 1; i >= 0; i--) {
    for (let j = b.length - 1; j >= 0; j--) {
      table[i][j] = a[i] === b[j] ? table[i + 1][j + 1] + 1 : Math.max(table[i + 1][j], table[i][j + 1])
    }
  }
  const rows: DiffRow[] = []
  let i = 0
  let j = 0
  while (i < a.length || j < b.length) {
    if (i < a.length && j < b.length && a[i] === b[j]) {
      rows.push({ left: i + 1, right: j + 1, leftText: a[i], rightText: b[j], kind: 'same' })
      i++
      j++
    } else if (j < b.length && (i >= a.length || table[i][j + 1] >= table[i + 1][j])) {
      rows.push({ right: j + 1, rightText: b[j], kind: 'add' })
      j++
    } else {
      rows.push({ left: i + 1, leftText: a[i], kind: 'remove' })
      i++
    }
  }
  return { rows: pair(rows), truncated: false }
}

/** What both documents start and end with is kept; the changed middle is one removed and one added block. */
function blocks(a: string[], b: string[]): { rows: DiffRow[]; truncated: boolean } {
  let start = 0
  while (start < a.length && start < b.length && a[start] === b[start]) start++
  let end = 0
  while (end < a.length - start && end < b.length - start && a[a.length - 1 - end] === b[b.length - 1 - end]) end++
  const rows: DiffRow[] = []
  for (let i = 0; i < start; i++) rows.push({ left: i + 1, right: i + 1, leftText: a[i], rightText: b[i], kind: 'same' })
  const leftEnd = a.length - end
  const rightEnd = b.length - end
  const middle = Math.max(leftEnd - start, rightEnd - start)
  const shown = Math.min(middle, MAX_LINES)
  for (let i = 0; i < shown; i++) {
    const left = start + i < leftEnd ? start + i : undefined
    const right = start + i < rightEnd ? start + i : undefined
    rows.push({
      left: left === undefined ? undefined : left + 1,
      right: right === undefined ? undefined : right + 1,
      leftText: left === undefined ? undefined : a[left],
      rightText: right === undefined ? undefined : b[right],
      kind: 'change',
    })
  }
  if (middle > shown) {
    const note = `${middle - shown} more changed lines`
    rows.push({ leftText: note, rightText: note, kind: 'change' })
  }
  for (let i = 0; i < end; i++) {
    const left = a.length - end + i
    const right = b.length - end + i
    rows.push({ left: left + 1, right: right + 1, leftText: a[left], rightText: b[right], kind: 'same' })
  }
  return { rows, truncated: true }
}

/** A removed line followed by an added one reads as a changed line: one row with both sides. */
function pair(rows: DiffRow[]): DiffRow[] {
  const paired: DiffRow[] = []
  for (let i = 0; i < rows.length; i++) {
    const row = rows[i]
    const next = rows[i + 1]
    if (row.kind === 'remove' && next?.kind === 'add') {
      paired.push({ left: row.left, right: next.right, leftText: row.leftText, rightText: next.rightText, kind: 'change' })
      i++
    } else {
      paired.push(row)
    }
  }
  return paired
}

/** How many lines the two versions add, remove and change, for the sheet's summary line. */
export function diffCounts(rows: DiffRow[]): { added: number; removed: number; changed: number } {
  let added = 0
  let removed = 0
  let changed = 0
  for (const row of rows) {
    if (row.kind === 'add') added++
    else if (row.kind === 'remove') removed++
    else if (row.kind === 'change') changed++
  }
  return { added, removed, changed }
}
