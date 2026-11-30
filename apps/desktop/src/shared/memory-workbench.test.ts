import assert from 'node:assert/strict'
import test from 'node:test'
import { memoryArguments, type MemoryAction } from './memory-workbench'

test('editing preserves the loaded hash and starts with the current note', () => {
  const action: MemoryAction = { id: 'save', label: 'Edit', args: { base: 'sha256', shared: 'false' }, confirmation: '', fields: [
    { key: 'content', label: 'Note', value: 'Current note', multiline: true, options: [] },
  ] }
  const args = memoryArguments(action)
  assert.deepEqual(args, { base: 'sha256', shared: 'false', content: 'Current note' })
  args.base = 'changed'
  assert.equal(action.args.base, 'sha256')
})
