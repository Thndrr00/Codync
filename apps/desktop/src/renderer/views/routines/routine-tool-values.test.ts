import assert from 'node:assert/strict'
import { test } from 'node:test'
import { actionValues, type ToolAction } from '../../store/routine-tool-values.ts'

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
