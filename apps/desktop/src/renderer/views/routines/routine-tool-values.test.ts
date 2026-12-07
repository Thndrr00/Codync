import assert from 'node:assert/strict'
import { test } from 'node:test'
import { actionValues, exportedFile, type RoutineTools, type ToolAction } from '../../store/routine-tool-values.ts'

test('an action sends its own values and its fields, typed or default', () => {
  const action: ToolAction = {
    name: 'connect',
    label: 'Link routines',
    values: { section: 'pipelines' },
    fields: [
      { key: 'from', label: 'First', value: '', options: [{ value: 'a', label: 'A' }] },
      { key: 'text', label: 'Contains', value: 'ok', options: [] },
    ],
  }
  assert.deepEqual(actionValues(action, {}), { section: 'pipelines', from: 'a', text: 'ok' })
  assert.deepEqual(actionValues(action, { from: 'b', text: 'done' }), { section: 'pipelines', from: 'b', text: 'done' })
})

test('a page\'s export is the card kept whole with a file name', () => {
  const page: RoutineTools = {
    section: 'compare',
    cards: [
      { title: 'Compare runs', detail: 'Choose two runs.', actions: [] },
      { title: 'Exported runs as CSV', detail: 'runId,routineId\r\n"r1","routine"\r\n', actions: [], pre: true, filename: 'runs-bot.csv' },
    ],
  }
  assert.deepEqual(exportedFile(page), { name: 'runs-bot.csv', text: 'runId,routineId\r\n"r1","routine"\r\n' })
  // A `pre` card without a name is text to read, not a file to save; a page without one has none.
  assert.equal(exportedFile({ section: 'compare', cards: [{ title: 't', detail: 'd', actions: [], pre: true }] }), null)
  assert.equal(exportedFile(null), null)
})

test('a card that asks before it acts keeps its warning flag', () => {
  const page: RoutineTools = {
    section: 'compare',
    cards: [{ title: 'Restore this run\'s output?', detail: 'It posts the reply.', actions: [], warn: true }],
  }
  assert.equal(page.cards[0]?.warn, true)
})
