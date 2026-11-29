import assert from 'node:assert/strict'
import { test } from 'node:test'
import { renameField } from './rename-field.ts'

test('a rename starts with the current name selected', () => {
  assert.deepEqual(renameField('Work/Clients'), { value: 'Work/Clients', selectAll: true })
})

test('a new name starts empty with nothing selected', () => {
  assert.deepEqual(renameField(''), { value: '', selectAll: false })
  assert.deepEqual(renameField(null), { value: '', selectAll: false })
  assert.deepEqual(renameField(undefined), { value: '', selectAll: false })
})
