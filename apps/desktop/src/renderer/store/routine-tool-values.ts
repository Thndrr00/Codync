/** One input of a host-built action: free text, or one of `options`. */
export interface ToolField { key: string; label: string; value: string; options: { value: string; label: string }[] }
/** An intent the host offers: sent back as `action` with its `values` and the fields' values. */
export interface ToolAction { name: string; label: string; values: Record<string, unknown>; fields: ToolField[]; submitOnChange?: boolean }
/** A card of the routine tools page; `diff` marks a detail whose `+`/`−` lines are changes. */
export interface ToolCard { title: string; detail: string; actions: ToolAction[]; columns?: { title: string; detail: string }[]; diff?: boolean }
/** `routineWorkbench`: the host's routine tools page (load planner, pipelines, webhooks, templates, run comparison). */
export interface RoutineTools { section: string; cards: ToolCard[] }

/** The values an action sends: its own, then each field's typed value or its default (the first choice). */
export function actionValues(action: ToolAction, draft: Record<string, string>): Record<string, unknown> {
  return { ...action.values, ...Object.fromEntries(action.fields.map((f) => [f.key, draft[f.key] ?? (f.value || f.options[0]?.value || '')])) }
}
