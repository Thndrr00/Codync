/** One render in the studio's queue, normalized from whatever `renders.json` holds. */
export interface RenderRow {
  id: string
  project: string | null
  projectId: string | null
  kind: string | null
  state: string | null
  progress: number | null
}

/** Reads one queue entry; an item without a usable id is named by its position. */
export function renderRow(value: unknown, index: number): RenderRow {
  const item = (value ?? {}) as Record<string, unknown>
  const text = (key: string) => (typeof item[key] === 'string' ? (item[key] as string) : null)
  const id =
    typeof item.id === 'string' || typeof item.id === 'number'
      ? String(item.id)
      : typeof item.renderId === 'string'
        ? item.renderId
        : String(index)
  return {
    id,
    project: text('projectName') ?? text('project') ?? text('name'),
    projectId: text('projectId'),
    kind: text('kind') ?? text('format') ?? text('type'),
    state: text('state') ?? text('status'),
    progress: typeof item.progress === 'number' ? item.progress : null,
  }
}

/** `"3 renders · 1 running · 2 done"`: only the parts the queue actually has. */
export function renderCounts(rows: RenderRow[]): string {
  if (!rows.length) return '0 renders'
  const running = rows.filter((row) => /run|queued|pending|progress/i.test(row.state ?? '')).length
  const failed = rows.filter((row) => /fail|error|cancel/i.test(row.state ?? '')).length
  const done = rows.filter((row) => /done|complete|finish|ready/i.test(row.state ?? '')).length
  return [
    `${rows.length} ${rows.length === 1 ? 'render' : 'renders'}`,
    running ? `${running} running` : null,
    done ? `${done} done` : null,
    failed ? `${failed} failed` : null,
  ]
    .filter(Boolean)
    .join(' · ')
}

/** A render's kind, state and progress as one line for `ValueRow`. */
export function renderDetail(row: RenderRow): string {
  const progress = row.progress === null ? null : `${Math.round(row.progress * 100)}%`
  return [row.kind, row.state, progress].filter(Boolean).join(' · ')
}

/** Whether a row matches a free-text filter over its project, id, kind and state. */
export function renderMatches(row: RenderRow, query: string): boolean {
  const needle = query.trim().toLowerCase()
  if (!needle) return true
  return [row.project, row.id, row.kind, row.state].some((value) => value?.toLowerCase().includes(needle))
}
