import { test } from 'node:test'
import assert from 'node:assert/strict'
import { usageLine, turnUsage } from './turn-usage.ts'
import type { Entry } from '../../shared/models.ts'

const tr = (text: string) => text

function entry(kind: string, data: Record<string, unknown>): Entry {
  return { id: 'e', botId: 'b', seq: 1, rev: 1, turn: 2, kind, data, createdAt: 1, updatedAt: 1 } as unknown as Entry
}

test('the turn usage comes from its final reply, never a narration step', () => {
  const entries = [entry('agent', { text: 'working' }), entry('agent', { text: 'done', final: true, usage: { totalTokens: 12 } })]
  assert.equal(turnUsage(entries)?.totalTokens, 12)
  assert.equal(turnUsage([entry('agent', { text: 'working', usage: { totalTokens: 3 } })]), undefined)
  assert.equal(turnUsage([]), undefined)
})

test('a usage line names the tokens and only a reported cost', () => {
  assert.equal(usageLine({ totalTokens: 12_340, costUsd: 0.031 }, tr), '12,340 tokens · $0.03')
  assert.equal(usageLine({ inputTokens: 10, outputTokens: 5 }, tr), '15 tokens')
  assert.equal(usageLine({ costUsd: 0.5 }, tr), '$0.50')
  assert.equal(usageLine({}, tr), undefined)
  assert.equal(usageLine(undefined, tr), undefined)
})
