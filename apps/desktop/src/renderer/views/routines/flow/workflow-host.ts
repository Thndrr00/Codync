// The UI half of the host's workflow methods (host/src/routines/flow/api.rs). Every decision is the
// host's: this file only sends a typed body with the bot and routine the canvas is showing, and maps
// the host's run/version/delivery wire shapes onto the types the panels render. An older host that
// does not know a method answers "unknown method"; the call then returns null and the canvas keeps
// what it has (the store's `firstAnswer` pattern, kept here because the store file is out of scope).

import type {
  WorkflowDelivery, WorkflowFields, WorkflowGitHubHistory, WorkflowGraph, WorkflowHistoryStep,
  WorkflowNode, WorkflowRun, WorkflowRunDetail, WorkflowRunPage, WorkflowVersion,
} from '../../../lib/routine-flow.ts'

export type WorkflowCall = <T>(method: string, body: object) => Promise<T>

/** The routine whose workflow is being edited; the host keys its tables by bot and routine id. */
export interface WorkflowScope {
  botId: string
  routineId: string
  /** 1-based run numbers, oldest first, sent on the routine card. */
  runNumbers?: Record<string, number>
}

async function first<T>(
  call: WorkflowCall,
  methods: readonly string[],
  body: object,
  accept: (answer: unknown) => T | null,
): Promise<T | null> {
  for (const method of methods) {
    try {
      const value = accept(await call<unknown>(method, body))
      if (value !== null) return value
    } catch (error) {
      const text = error instanceof Error ? error.message : String(error)
      if (!/unknown method|404|not found/i.test(text)) throw error
    }
  }
  return null
}

const object = (value: unknown): Record<string, unknown> | null =>
  value && typeof value === 'object' && !Array.isArray(value) ? value as Record<string, unknown> : null

const text = (value: unknown): string => typeof value === 'string' ? value : ''
const num = (value: unknown): number => typeof value === 'number' && Number.isFinite(value) ? value : 0
const when = (value: unknown): string => typeof value === 'number' ? new Date(value).toISOString() : text(value) || new Date(0).toISOString()

/** The host's `UserVersion` summary: `at` is an epoch millisecond and `rev` the canvas revision. */
function normalizeVersion(value: unknown): WorkflowVersion | null {
  const version = object(value)
  if (!version || !text(version.id)) return null
  return {
    id: text(version.id),
    at: when(version.at),
    kind: (['auto', 'restore', 'run'].includes(text(version.kind)) ? text(version.kind) : 'auto') as WorkflowVersion['kind'],
    revision: num(version.rev ?? version.revision),
  }
}

/** A FlowStep (camelCase) in the history shape the sheet renders. */
function normalizeStep(value: unknown): WorkflowHistoryStep | null {
  const step = object(value)
  if (!step || !text(step.id)) return null
  const at = text(step.startedAt ?? step.createdAt)
  return {
    id: text(step.id), workflowId: text(step.routineId), runId: text(step.runId),
    nodeId: text(step.nodeId ?? step.botId), attempt: Math.max(1, num(step.attempt) || 1),
    agentId: null, status: text(step.status), output: typeof step.output === 'string' ? step.output : null,
    branch: step.branch === 'yes' || step.branch === 'no' ? step.branch : null,
    error: typeof step.error === 'string' ? step.error : null,
    startedAt: at || null, endedAt: text(step.endedAt ?? step.updatedAt) || null,
    waiting: step.waiting === true,
  }
}

/** The host's `{entries, next_before}` page → a numbered page of run details. */
function normalizePage(value: unknown, scope: WorkflowScope): WorkflowRunPage | null {
  const page = object(value)
  if (!page || !Array.isArray(page.entries)) return null
  const runs: WorkflowRunDetail[] = page.entries.flatMap((entry, index) => {
    const row = object(entry)
    if (!row) return []
    const steps = (Array.isArray(row.steps) ? row.steps : []).flatMap((step) => {
      const normalized = normalizeStep(step)
      return normalized ? [normalized] : []
    })
    const id = text(row.runId ?? row.id)
    const run: WorkflowRun = {
      id, workflowId: text(row.routineId ?? scope.routineId),
      number: scope.runNumbers?.[id] ?? index + 1,
      triggerNodeId: null,
      source: (text(row.source) || 'manual') as WorkflowRun['source'],
      status: steps.some((step) => step.waiting) ? 'approval'
        : steps.some((step) => step.status === 'failed') ? 'failed' : 'done',
      error: null,
      startedAt: when(row.runAt ?? row.startedAt),
      endedAt: null,
    }
    return [{ run, steps }]
  })
  return {
    runs,
    soloSteps: [],
    nextBefore: text(page.next_before ?? page.nextBefore) || null,
  }
}

/** A FlowDocument's keyed entries → the graph panels draw. Unknown shapes are simply omitted. */
export function documentGraph(value: unknown): WorkflowGraph {
  const doc = object(value)
  const entries = (name: string): Record<string, unknown> => object(doc?.[name]) ?? {}
  const nodes: WorkflowNode[] = Object.entries(entries('nodes')).flatMap(([id, raw]) => {
    const node = object(raw)
    if (!node) return []
    const fields = object(node.fields) ?? node
    const at = object(node.at)
    return [{
      id,
      kind: (text(node.kind) || 'note') as WorkflowNode['kind'],
      at: { x: num(at?.x ?? node.x), y: num(at?.y ?? node.y) },
      ...(object(node.size) ? { size: object(node.size)! as WorkflowNode['size'] } : {}),
      ...(node.locked === true ? { locked: true } : {}),
      fields: fields as WorkflowFields,
    }]
  })
  const edges = Object.entries(entries('links')).flatMap(([id, raw]) => {
    const edge = object(raw)
    if (!edge || !text(edge.from) || !text(edge.to)) return []
    const type = text(edge.type)
    return [{
      id,
      from: text(edge.from),
      to: text(edge.to),
      type: (type === 'image' || type === 'file' ? type : 'text') as 'text' | 'image' | 'file',
      ...(edge.branch === 'yes' || edge.branch === 'no' ? { branch: edge.branch as 'yes' | 'no' } : {}),
    }]
  })
  const strokes = Object.values(entries('strokes')).flatMap((raw) => {
    const stroke = object(raw)
    if (!stroke || !Array.isArray(stroke.points)) return []
    return [{
      id: text(stroke.id) || crypto.randomUUID(),
      brush: text(stroke.brush) || 'pen', color: text(stroke.color) || 'var(--accent)',
      width: num(stroke.width) || 2,
      points: stroke.points.flatMap((point) => {
        const at = object(point)
        return at ? [{ x: num(at.x), y: num(at.y) }] : []
      }),
    }]
  })
  return { nodes, edges, strokes }
}

/** Saves the whole drawing with the revision it was read at; the host decides on a conflict. */
export function saveGraph(call: WorkflowCall, scope: WorkflowScope, baseRevision: number, graph: WorkflowGraph) {
  return first(call, ['saveWorkflowGraph', 'saveRoutineWorkflowGraph'], {
    botId: scope.botId, workflowId: scope.routineId, baseRevision, graph,
  }, (answer) => {
    const value = object(answer)
    return value ? { ok: value.saved === true || value.ok === true } : null
  })
}

/** Saves one node's fields; the host validates the kind and the values. */
export function updateNode(call: WorkflowCall, scope: WorkflowScope, node: WorkflowNode, fields: WorkflowFields) {
  return first(call, ['updateRoutineFlowNode'], {
    botId: scope.botId, routineId: scope.routineId, nodeId: node.id, kind: node.kind, fields,
  }, (answer) => object(answer)?.node !== undefined)
}

/** Up to 50 autosave, restore and run versions. */
export function versions(call: WorkflowCall, scope: WorkflowScope) {
  return first(call, ['workflowVersions', 'workflowVersionList'], { botId: scope.botId }, (answer) => {
    const value = object(answer)
    const list = (Array.isArray(value?.versions) ? value!.versions : Array.isArray(answer) ? answer : []) as unknown[]
    const normalized = list.flatMap((item) => {
      const version = normalizeVersion(item)
      return version ? [version] : []
    })
    return normalized.length > 0 || list.length === 0 ? normalized : null
  })
}

/** The graph a version held, for the preview before a restore. */
export function versionGraph(call: WorkflowCall, scope: WorkflowScope, versionId: string) {
  return first(call, ['workflowVersionGraph', 'workflowGraphVersion'], { botId: scope.botId, versionId }, (answer) => {
    const value = object(answer)
    if (!value) return null
    const graph = object(value.graph) ?? value
    if (!Array.isArray(graph.nodes)) return null
    return documentGraph(graph)
  })
}

export function restoreVersion(call: WorkflowCall, scope: WorkflowScope, versionId: string) {
  return first(call, ['restoreWorkflowVersion', 'workflowRestoreVersion'], { botId: scope.botId, versionId },
    (answer) => object(answer)?.restored === true)
}

/** One numbered page of runs; `before` is the previous page's `nextBefore`. */
export function runs(call: WorkflowCall, scope: WorkflowScope, before: string | null, limit: number) {
  return first(call, ['workflowRuns', 'workflowRunHistory'],
    { botId: scope.botId, before: before ?? undefined, limit },
    (answer) => normalizePage(answer, scope))
}

/** Retries one failed attempt with a fresh request id. */
export function retryStep(call: WorkflowCall, stepId: string, requestId: string) {
  return first(call, ['retryWorkflowStep', 'workflowRetryStep'], { stepId, requestId },
    (answer) => object(answer)?.stepId !== undefined)
}

/** The human's Approve / Reject on a waiting approval step. */
export function decide(call: WorkflowCall, stepId: string, approved: boolean) {
  return first(call, ['decideWorkflowStep'], { stepId, approved },
    (answer) => object(answer)?.stepId !== undefined)
}

/** Stops one step, or every step of one run, by id. */
export function stopStep(call: WorkflowCall, stepId: string) {
  return first(call, ['stopWorkflowStep', 'workflowStopStep'], { stepId }, (answer) => object(answer)?.stopped === true)
}

export function stopRun(call: WorkflowCall, runId: string) {
  return first(call, ['stopWorkflowRun', 'workflowStopRun'], { runId }, (answer) => object(answer)?.stopped === true)
}

/** Rotates a workflow webhook's secret; the host returns it once. */
export function rotateWebhookSecret(call: WorkflowCall, scope: WorkflowScope) {
  return first(call, ['rotateWorkflowWebhookSecret', 'workflowRotateWebhookSecret'],
    { botId: scope.botId, routineId: scope.routineId },
    (answer) => text(object(answer)?.secret) || null)
}

function normalizeDelivery(value: unknown): WorkflowDelivery | null {
  const delivery = object(value)
  if (!delivery) return null
  const outcome = text(delivery.outcome)
  return {
    id: text(delivery.id) || crypto.randomUUID(), nodeId: text(delivery.nodeId),
    event: text(delivery.event || delivery.source || delivery.messageId || 'message'),
    item: object(delivery.item) as WorkflowDelivery['item'] ?? null,
    receivedAt: when(delivery.receivedAt),
    outcome: (['started', 'waiting', 'skipped'].includes(outcome) ? outcome : 'started') as WorkflowDelivery['outcome'],
    reason: typeof delivery.reason === 'string' ? delivery.reason as WorkflowDelivery['reason'] : null,
    runId: typeof delivery.runId === 'string' ? delivery.runId : null,
  }
}

/** The bounded GitHub or chat delivery history of one workflow. */
export function deliveryHistory(call: WorkflowCall, scope: WorkflowScope, chat = false) {
  return first(call,
    chat ? ['workflowChatHistory'] : ['workflowGitHubHistory'],
    { botId: scope.botId, routineId: scope.routineId },
    (answer) => {
      const deliveries = object(answer)?.deliveries
      if (!Array.isArray(deliveries)) return null
      const history: WorkflowGitHubHistory = {
        deliveries: deliveries.flatMap((item) => {
          const delivery = normalizeDelivery(item)
          return delivery ? [delivery] : []
        }),
        runs: [],
      }
      return history
    })
}

/** Replays the newest event a workflow trigger saw, into a fresh run. */
export function runLastEvent(call: WorkflowCall, scope: WorkflowScope) {
  return first(call, ['runWorkflowWithLastEvent'], { botId: scope.botId, routineId: scope.routineId },
    (answer) => object(answer))
}
