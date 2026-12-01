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

test('a belief correction carries its reason and the loaded hash without rewriting the host action', () => {
  const action: MemoryAction = {
    id: 'beliefCorrect', label: 'Correct', args: { file: 'home.md', shared: 'false', base: 'sha256' },
    confirmation: '', fields: [
      { key: 'content', label: 'Corrected note', value: 'Lives in Lisbon.', multiline: true, options: [] },
      { key: 'reason', label: 'Why', value: 'moved in May', multiline: false, options: [] },
    ],
  }
  assert.deepEqual(memoryArguments(action), {
    file: 'home.md', shared: 'false', base: 'sha256', content: 'Lives in Lisbon.', reason: 'moved in May',
  })
  assert.equal('reason' in action.args, false)
})
