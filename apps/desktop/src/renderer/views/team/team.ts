import type { BotStore } from '../../store/bot-store'

export type TeamRole = 'owner' | 'editor' | 'operator' | 'reader'
export type TaskState = 'todo' | 'doing' | 'blocked' | 'done'
export type HandoffStatus = 'queued' | 'running' | 'completed' | 'failed' | 'cancelled'
export type TeamTab = 'room' | 'tasks' | 'handoffs' | 'roles' | 'audit'

export interface TeamPowers {
  chat: boolean
  approve: boolean
  changeRules: boolean
  installExtensions: boolean
  viewArtifacts: boolean
}

export interface TeamRoleRow {
  actor: string
  name: string
  platform: string
  role: TeamRole
  you: boolean
  assigned: boolean
  powers: TeamPowers
}

export interface TeamRoleBot {
  botId: string
  name: string
  kind: 'bot' | 'group'
  roles: TeamRoleRow[]
  matrix?: TeamMatrixRow[]
}

export interface TeamMatrixRow extends TeamPowers {
  role: TeamRole
}

export interface TeamTask {
  id: string
  title: string
  detail: string
  botId: string | null
  state: TaskState
  blocker: string | null
  conversation: { botId: string; entryId?: string | null } | null
  routineId: string | null
  createdBy: string
  createdAt: number
  updatedAt: number
  evidence: { at: number; by: string; text: string }[]
}

export interface TeamHandoff {
  id: string
  taskId: string | null
  fromBotId: string
  toBotId: string
  title: string
  context: string
  status: HandoffStatus
  requestId: string
  result: string | null
  error: string | null
  computer: string | null
  createdAt: number
  updatedAt: number
}

export interface TeamNode {
  botId: string
  name: string
  kind: 'bot'
  lead: boolean
  hidden: boolean
  backend: string
  model: string | null
  status: 'idle' | 'working' | 'needsInput' | 'error'
  activity: string
  startedAt: number | null
  tasks: number
  budget: { used: number; limit: number | null; level: string | null }
  canPause: boolean
  canAskSummary: boolean
}

export interface TeamGroup {
  botId: string
  name: string
  members: string[]
  status: string
}

export interface TeamLink {
  from: string
  to: string
  kind: 'group' | 'handoff'
  status?: string
}

export interface TeamBlocker {
  kind: 'task' | 'approval' | 'routine'
  botId: string | null
  taskId?: string | null
  routineId?: string | null
  title: string
  detail: string | null
  since: number | null
}

export interface TeamControl {
  id: 'pause' | 'askSummary' | 'reassign' | 'clearBlocker'
  label: string
  icon: string
  detail: string
  needs: 'bot' | 'task'
}

export interface TeamAuditLine {
  at: number
  action: string
  detail: string
  /** The device key that made the change; `local` for this computer, absent in old lines. */
  by?: string | null
  /** `roles`, `cards`, `handoffs` or `interventions`, as the host classifies the line. */
  kind?: 'roles' | 'cards' | 'handoffs' | 'interventions'
}

export type TeamAuditKind = 'roles' | 'cards' | 'handoffs' | 'interventions'

export interface TeamRolePreset {
  role: TeamRole
  label: string
  summary: string
  powers: TeamPowers
}

export type TeamBoardSort = 'updated' | 'created' | 'state' | 'title'

export interface TeamBoardFilter {
  query: string
  owner: string | null
  state: TaskState | null
}

export interface TeamBoardView {
  id: string
  name: string
  filter: TeamBoardFilter
  sort: TeamBoardSort
  descending?: boolean | null
  createdAt: number
  updatedAt: number
}

export interface TeamBoardSortOption {
  id: TeamBoardSort
  descending: boolean
}

export interface TeamOverview {
  summary: {
    bots: number
    groups: number
    working: number
    needsInput: number
    blocked: number
    tasksOpen: number
    handoffsActive: number
  }
  nodes: TeamNode[]
  groups: TeamGroup[]
  links: TeamLink[]
  blockers: TeamBlocker[]
  tasks: TeamTask[]
  handoffs: TeamHandoff[]
  roles: TeamRoleBot[]
  roleMatrix: TeamMatrixRow[]
  rolePresets?: TeamRolePreset[]
  audit: TeamAuditLine[]
  controls: TeamControl[]
  usage: { id: string; name: string; percent: number; source: string; updatedAt: number }[]
}

export const ROLE_LABELS: Record<TeamRole, string> = {
  owner: 'Owner',
  editor: 'Editor',
  operator: 'Operator',
  reader: 'Reader',
}

export const ROLE_DETAILS: Record<TeamRole, string> = {
  owner: 'Everything, including installing extensions.',
  editor: 'Chat, approve, change rules and see artifacts.',
  operator: 'Chat, approve and see artifacts.',
  reader: 'See artifacts only.',
}

export const STATE_LABELS: Record<TaskState, string> = {
  todo: 'To do',
  doing: 'Doing',
  blocked: 'Blocked',
  done: 'Done',
}

export const STATE_ORDER: TaskState[] = ['todo', 'doing', 'blocked', 'done']

export const AUDIT_KIND_LABELS: Record<TeamAuditKind, string> = {
  roles: 'Roles',
  cards: 'Cards',
  handoffs: 'Handoffs',
  interventions: 'Interventions',
}

export const SORT_LABELS: Record<TeamBoardSort, string> = {
  updated: 'Last touched',
  created: 'Newest',
  state: 'State',
  title: 'Title',
}

/** A board filter with nothing chosen keeps every card. */
export const EMPTY_FILTER: TeamBoardFilter = { query: '', owner: null, state: null }

/** Whether a filter narrows the board at all, so a client only shows it when it does. */
export function filterIsActive(filter: TeamBoardFilter | null | undefined): boolean {
  if (!filter) return false
  return filter.query.trim() !== '' || filter.owner != null || filter.state != null
}

/** The numbers a board's tab and headers show, so they agree with the host's own count. */
export function boardCounts(tasks: TeamTask[]): Record<TaskState, number> {
  const counts: Record<TaskState, number> = { todo: 0, doing: 0, blocked: 0, done: 0 }
  for (const task of tasks) counts[task.state] += 1
  return counts
}

export const HANDOFF_LABELS: Record<HandoffStatus, string> = {
  queued: 'Queued',
  running: 'Running',
  completed: 'Completed',
  failed: 'Failed',
  cancelled: 'Stopped',
}

/** Runs a team action, labels it while busy, and reloads the overview afterwards. */
export type RunAction = (label: string, work: () => Promise<unknown>) => Promise<void>

export function messageOf(error: unknown): string {
  return error instanceof Error ? error.message : String(error)
}

export async function loadTeam(store: BotStore): Promise<TeamOverview> {
  const client = await store.ready()
  return client.call<TeamOverview>('teamOverview', {}, 20_000)
}

export async function setRole(store: BotStore, botId: string, actor: string, role: TeamRole): Promise<void> {
  const client = await store.ready()
  await client.call('setTeamRole', { botId, actor, role }, 20_000)
}

/** Gives several devices one role preset (or clears them) in one call. */
export async function setRoles(
  store: BotStore,
  botId: string,
  assignments: { actor: string; role: TeamRole | 'clear' }[],
): Promise<void> {
  const client = await store.ready()
  await client.call('setTeamRoles', { botId, assignments }, 20_000)
}

/** Applies one preset to every actor (`undefined` covers every paired device). */
export async function applyRolePreset(
  store: BotStore,
  botId: string,
  preset: TeamRole,
  actors?: string[],
): Promise<void> {
  const client = await store.ready()
  await client.call('setTeamRoles', { botId, preset, actors }, 20_000)
}

export async function loadTeamAudit(
  store: BotStore,
  filter: { kind?: TeamAuditKind; botId?: string; by?: string; since?: number; limit?: number },
): Promise<{ lines: TeamAuditLine[]; total: number; kinds: { id: TeamAuditKind; count: number }[] }> {
  const client = await store.ready()
  return client.call('teamAudit', filter, 20_000)
}

export async function loadBoardViews(
  store: BotStore,
): Promise<{ views: TeamBoardView[]; sorts: TeamBoardSortOption[] }> {
  const client = await store.ready()
  return client.call('teamBoardViews', {}, 20_000)
}

export async function saveBoardView(
  store: BotStore,
  view: { id?: string; name: string; filter: TeamBoardFilter; sort: TeamBoardSort; descending?: boolean },
): Promise<TeamBoardView> {
  const client = await store.ready()
  const answer = await client.call<{ view: TeamBoardView }>('saveTeamBoardView', view, 20_000)
  return answer.view
}

export async function deleteBoardView(store: BotStore, id: string): Promise<void> {
  const client = await store.ready()
  await client.call('deleteTeamBoardView', { id }, 20_000)
}

export async function loadTeamTasks(
  store: BotStore,
  options: {
    botId?: string
    query?: string
    owner?: string
    state?: TaskState
    sort?: TeamBoardSort
    descending?: boolean
    view?: string
  },
): Promise<TeamTask[]> {
  const client = await store.ready()
  const answer = await client.call<{ tasks: TeamTask[] }>('teamTasks', options, 20_000)
  return answer.tasks
}

export async function createTask(
  store: BotStore,
  task: { title: string; detail?: string; botId?: string; state?: TaskState; conversation?: { botId: string; entryId?: string } },
): Promise<TeamTask> {
  const client = await store.ready()
  const answer = await client.call<{ task: TeamTask }>('createTeamTask', task, 20_000)
  return answer.task
}

export async function updateTask(
  store: BotStore,
  taskId: string,
  patch: Partial<Pick<TeamTask, 'title' | 'detail' | 'botId' | 'state' | 'blocker' | 'routineId'>> & { evidence?: string },
): Promise<TeamTask> {
  const client = await store.ready()
  const answer = await client.call<{ task: TeamTask }>('updateTeamTask', { taskId, ...patch }, 20_000)
  return answer.task
}

export async function sendHandoff(
  store: BotStore,
  handoff: { fromBotId?: string; toBotId?: string; taskId?: string; title: string; context: string; model?: string; across?: boolean },
): Promise<TeamHandoff> {
  const client = await store.ready()
  const answer = await client.call<{ handoff: TeamHandoff }>('handoffTask', handoff, 30_000)
  return answer.handoff
}

/** Closes a handoff by hand; `cancelled` returns its card to todo, `failed` blocks it with a line. */
export async function closeHandoff(store: BotStore, handoffId: string, status: 'cancelled' | 'failed' = 'cancelled'): Promise<TeamOverview> {
  const client = await store.ready()
  return client.call<TeamOverview>('handoffClose', { handoffId, status }, 30_000)
}

export async function teamAction(
  store: BotStore,
  action: TeamControl['id'],
  body: { botId?: string; taskId?: string },
): Promise<TeamOverview> {
  const client = await store.ready()
  return client.call<TeamOverview>('teamAction', { action, ...body }, 20_000)
}

/** The bot's name from the overview, or its id for a bot on another computer. */
export function nameOf(data: TeamOverview | null, botId: string | null | undefined): string {
  if (!botId) return 'Unassigned'
  const node = data?.nodes.find((node) => node.botId === botId)
  if (node) return node.name
  const group = data?.groups.find((group) => group.botId === botId)
  return group?.name ?? botId
}

/** Places the lead at the top, the other bots along the bottom, and the groups between them. */
export function graphPositions(data: Pick<TeamOverview, 'nodes' | 'groups'>): Map<string, { x: number; y: number }> {
  const positions = new Map<string, { x: number; y: number }>()
  const lead = data.nodes.find((node) => node.lead)
  if (lead) positions.set(lead.botId, { x: 380, y: 54 })
  const rest = data.nodes.filter((node) => node !== lead)
  rest.forEach((node, i) => {
    const x = rest.length === 1 ? 380 : 70 + (i * 620) / Math.max(1, rest.length - 1)
    positions.set(node.botId, { x, y: 206 })
  })
  data.groups.forEach((group, i) => {
    positions.set(group.botId, { x: 100 + i * 130, y: 130 })
  })
  return positions
}
