import assert from 'node:assert/strict'
import { test } from 'node:test'
import {
  AUDIT_KIND_LABELS,
  EMPTY_FILTER,
  boardCounts,
  filterIsActive,
  graphPositions,
  HANDOFF_LABELS,
  nameOf,
  ROLE_DETAILS,
  SORT_LABELS,
  STATE_ORDER,
  type TeamOverview,
  type TeamTask,
} from './team.ts'

const node = (botId: string, name: string, lead = false) => ({ botId, name, lead })
const graph = (nodes: ReturnType<typeof node>[], groups: { botId: string; name: string }[] = []) =>
  ({ nodes, groups }) as unknown as Pick<TeamOverview, 'nodes' | 'groups'>

test('a bot or group in the team keeps its name, and a remote id stands for itself', () => {
  const data = {
    nodes: [node('builder', 'Builder'), node('reviewer', 'Reviewer')],
    groups: [{ botId: 'crew', name: 'Crew' }],
  } as unknown as TeamOverview
  assert.equal(nameOf(data, 'builder'), 'Builder')
  assert.equal(nameOf(data, 'crew'), 'Crew')
  assert.equal(nameOf(data, 'reviewer@desk'), 'reviewer@desk')
  assert.equal(nameOf(data, null), 'Unassigned')
})

test('the graph puts the lead on top, the other bots below and groups between them', () => {
  const positions = graphPositions(
    graph([node('lead', 'Lead', true), node('a', 'A'), node('b', 'B')], [{ botId: 'crew', name: 'Crew' }]),
  )
  assert.deepEqual(positions.get('lead'), { x: 380, y: 54 })
  assert.deepEqual(positions.get('a'), { x: 70, y: 206 })
  assert.deepEqual(positions.get('b'), { x: 690, y: 206 })
  assert.deepEqual(positions.get('crew'), { x: 100, y: 130 })
})

test('one bot besides the lead sits centered and an empty team has no nodes', () => {
  assert.deepEqual(
    graphPositions(graph([node('lead', 'Lead', true), node('only', 'Only')])).get('only'),
    { x: 380, y: 206 },
  )
  assert.equal(graphPositions(graph([])).size, 0)
})

test('the board order and labels read the same on every client', () => {
  assert.deepEqual(STATE_ORDER, ['todo', 'doing', 'blocked', 'done'])
  assert.equal(HANDOFF_LABELS.cancelled, 'Stopped')
  assert.match(ROLE_DETAILS.reader, /artifacts only/)
})

test('the audit tab classifies every team change it shows', () => {
  assert.deepEqual(Object.keys(AUDIT_KIND_LABELS), ['roles', 'cards', 'handoffs', 'interventions'])
  assert.equal(AUDIT_KIND_LABELS.roles, 'Roles')
})

test('a filter is active only when a field narrows it', () => {
  assert.equal(filterIsActive(EMPTY_FILTER), false)
  assert.equal(filterIsActive(undefined), false)
  assert.equal(filterIsActive({ ...EMPTY_FILTER, query: '   ' }), false)
  assert.equal(filterIsActive({ ...EMPTY_FILTER, query: 'login' }), true)
  assert.equal(filterIsActive({ ...EMPTY_FILTER, owner: 'builder' }), true)
  assert.equal(filterIsActive({ ...EMPTY_FILTER, state: 'blocked' }), true)
})

test('the order labels name every sort the host accepts', () => {
  assert.deepEqual(Object.keys(SORT_LABELS), ['updated', 'created', 'state', 'title'])
})

test('the board counts add up to the visible cards per state', () => {
  const tasks = [
    { id: 'a', state: 'todo' },
    { id: 'b', state: 'todo' },
    { id: 'c', state: 'blocked' },
    { id: 'd', state: 'done' },
  ] as unknown as TeamTask[]
  assert.deepEqual(boardCounts(tasks), { todo: 2, doing: 0, blocked: 1, done: 1 })
  assert.deepEqual(boardCounts([]), { todo: 0, doing: 0, blocked: 0, done: 0 })
})
