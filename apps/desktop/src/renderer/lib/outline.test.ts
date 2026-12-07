import assert from 'node:assert/strict'
import test from 'node:test'
import { outlineDuration, outlineMatches, type OutlineTurn } from './outline.ts'

test('outline durations read as minutes, then hours', () => {
  assert.equal(outlineDuration(0), '0:00')
  assert.equal(outlineDuration(65_000), '1:05')
  assert.equal(outlineDuration(3_723_000), '1:02:03')
})

const turn = (overrides: Partial<OutlineTurn>): OutlineTurn => ({
  turn: 1, title: 'Build the report', entryId: 'e1', lastEntryId: 'e9', startedAt: 0, endedAt: 0, durationMs: 0,
  status: 'done', userMessages: 1, agentReplies: 1, tools: [], artifacts: [], approvals: 0, pendingApprovals: 0,
  errors: [], ...overrides,
})

test('the outline search reads titles, tools, artifacts and errors, case-insensitively', () => {
  const tools = turn({ tools: [{ kind: 'execute', title: 'make report', status: 'completed' }] })
  const artifacts = turn({ turn: 2, artifacts: [{ id: 'a', title: 'Pricing' }] })
  const errors = turn({ turn: 3, errors: ['Tool failed: edit'] })
  assert.equal(outlineMatches(tools, 'MAKE REPORT'), true, 'a tool title')
  assert.equal(outlineMatches(artifacts, 'pricing'), true, 'an artifact title')
  assert.equal(outlineMatches(errors, 'failed'), true, 'an error')
  assert.equal(outlineMatches(errors, 'refactor'), false, 'no match')
  assert.equal(outlineMatches(errors, '   '), true, 'an empty search keeps every turn')
})
