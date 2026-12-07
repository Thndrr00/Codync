import assert from 'node:assert/strict'
import { test } from 'node:test'
import { attachmentLimitProblem, DEFAULT_ATTACHMENT_LIMITS, FILE_LIMIT } from '../../shared/files.ts'

test('attachment limits name the first problem, as the other clients do', () => {
  assert.equal(attachmentLimitProblem([{ name: 'a', size: 10 }]), null)
  assert.equal(attachmentLimitProblem([{ name: 'big.bin', size: FILE_LIMIT + 1 }]), 'big.bin is larger than 100 MB.')
  const many = Array.from({ length: 21 }, (_, i) => ({ name: `f${i}`, size: 1 }))
  assert.equal(attachmentLimitProblem(many), 'A message carries at most 20 files.')
  const heavy = [1, 2, 3].map((i) => ({ name: `f${i}`, size: FILE_LIMIT }))
  assert.equal(attachmentLimitProblem(heavy), 'These files weigh more than 256 MB together.')
  assert.equal(DEFAULT_ATTACHMENT_LIMITS.maxFiles, 20)
  // A host's own limits replace the defaults.
  const smaller = { maxFileSize: 4 * 1024 * 1024, maxFiles: 2, maxTotal: 6 * 1024 * 1024 }
  assert.equal(attachmentLimitProblem([{ name: 'a', size: 5 * 1024 * 1024 }], smaller), 'a is larger than 4 MB.')
  assert.equal(attachmentLimitProblem([{ name: 'a', size: 1 }, { name: 'b', size: 1 }, { name: 'c', size: 1 }], smaller),
    'A message carries at most 2 files.')
  assert.equal(attachmentLimitProblem([{ name: 'a', size: 4 * 1024 * 1024 }, { name: 'b', size: 4 * 1024 * 1024 }], smaller),
    'These files weigh more than 6 MB together.')
})
