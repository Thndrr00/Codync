import assert from 'node:assert/strict'
import test from 'node:test'
import { branchIsOpen, branchStateLabel, branchThread } from './branches.ts'
import { type Branch } from './branches.ts'

const branch = (state: Branch['state']): Branch => ({
  id: 'b1', botId: 'bot', name: 'Parser', color: 'blue', state, parentSeq: 0, parentText: '',
  createdAt: 1, updatedAt: 2, summary: '',
})

test('branches name their thread and stay writable until they close', () => {
  assert.equal(branchThread('b1'), 'branch:b1')
  assert.equal(branchStateLabel.merged, 'Brought back')
  assert.equal(branchIsOpen(branch('open')), true)
  assert.equal(branchIsOpen(branch('working')), true)
  assert.equal(branchIsOpen(branch('merged')), false)
  assert.equal(branchIsOpen(branch('archived')), false)
})
