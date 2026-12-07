import { test } from 'node:test'
import assert from 'node:assert/strict'
import {
  approvalDetail,
  byteCount,
  decodeBase64,
  encodeBase64,
  isDestructive,
  workspacePath,
} from '../store/workspace-tools.ts'

test('approval details name the exact file or branch being changed', () => {
  assert.equal(approvalDetail('file.delete', { path: 'src/old.ts' }), 'src/old.ts')
  assert.equal(approvalDetail('file.rename', { path: 'a.ts', name: 'b.ts' }), 'a.ts → b.ts')
  assert.equal(approvalDetail('git.pullRequest', { head: 'feat/x', base: 'main', repo: 'acme/site' }), 'feat/x → main on acme/site')
})

test('a retention cleanup names how many snapshots it drops', () => {
  assert.equal(approvalDetail('snapshot.cleanup', { snapshotIds: ['a', 'b'], keep: 60 }), '2 snapshot(s) older than the 60 newest')
})

test('destructive approvals are marked and reading one is not', () => {
  assert.equal(isDestructive('file.delete'), true)
  assert.equal(isDestructive('cleanup'), true)
  assert.equal(isDestructive('snapshot.cleanup'), true)
  assert.equal(isDestructive('file.rename'), false)
})

test('workspace paths join without a leading slash', () => {
  assert.equal(workspacePath('', 'note.md'), 'note.md')
  assert.equal(workspacePath('src/lib', 'note.md'), 'src/lib/note.md')
})

test('file chunks survive base64 encoding', () => {
  const bytes = Uint8Array.from({ length: 400_000 }, (_, index) => index % 251)
  assert.deepEqual(decodeBase64(encodeBase64(bytes)), bytes)
})

test('sizes read the way people say them', () => {
  assert.equal(byteCount(0), '0 B')
  assert.equal(byteCount(1536), '2 KB')
  assert.equal(byteCount(2 * 1024 * 1024), '2.0 MB')
})
