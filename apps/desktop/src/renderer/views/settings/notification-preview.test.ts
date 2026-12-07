import assert from 'node:assert/strict'
import test from 'node:test'
import { countLabel, digestPreviewLines } from './notification-preview.ts'

const item = (botName: string, body: string, title = botName) => ({
  botId: botName.toLowerCase(),
  botName,
  kind: 'done',
  title,
  body,
  from: null,
  at: 1,
})

test('an empty summary has nothing to preview', () => {
  assert.deepEqual(digestPreviewLines([]), { title: '', lines: [] })
})

test('a summary names one bot with its count and keeps the newest three lines', () => {
  const preview = digestPreviewLines([item('Builder', 'first', 'Finished'), item('Builder', 'second', 'Tests')])
  assert.equal(preview.title, 'Builder · 2 updates')
  assert.deepEqual(preview.lines, ['second', 'first'])
})

test('a summary across bots says "from your bots" and keeps only three lines', () => {
  const preview = digestPreviewLines([
    item('Builder', 'first'),
    item('Reviewer', 'second'),
    item('Builder', 'third'),
    item('Docs', 'fourth'),
  ])
  assert.equal(preview.title, '4 updates from your bots')
  assert.deepEqual(preview.lines, ['fourth', 'third', 'second'], 'the oldest line makes room for the newest')
})

test('a line without a body names the bot and its notice', () => {
  assert.deepEqual(digestPreviewLines([item('Builder', '', 'Finished')]).lines, ['Builder: Finished'])
})

test('a single alert reads singular', () => {
  assert.equal(countLabel(1), '1 alert')
  assert.equal(countLabel(3), '3 alerts')
  assert.equal(digestPreviewLines([item('Builder', 'done')]).title, 'Builder · 1 update')
})
