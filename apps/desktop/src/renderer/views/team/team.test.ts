import assert from 'node:assert/strict'
import { test } from 'node:test'
import { graphPositions, HANDOFF_LABELS, nameOf, ROLE_DETAILS, STATE_ORDER, type TeamOverview } from './team.ts'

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
