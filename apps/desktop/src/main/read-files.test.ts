import assert from 'node:assert/strict'
import { mkdtemp, rm, truncate, writeFile } from 'node:fs/promises'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { test } from 'node:test'
import { MAX_PICKED_FILE_SIZE, readFilesDetailed } from './read-files.ts'

test('a picker names a file it cannot take instead of dropping it silently', async () => {
  const folder = await mkdtemp(join(tmpdir(), 'codync-pick-'))
  const small = join(folder, 'note.txt')
  const large = join(folder, 'movie.mov')
  const missing = join(folder, 'gone.txt')
  try {
    await writeFile(small, 'hello')
    await writeFile(large, '')
    await truncate(large, MAX_PICKED_FILE_SIZE + 1)
    const picked = await readFilesDetailed([small, large, missing])
    assert.deepEqual(picked.files.map((file) => file.name), ['note.txt'])
    assert.equal(new TextDecoder().decode(picked.files[0].data), 'hello')
    assert.deepEqual(picked.rejected, ['movie.mov', 'gone.txt'])
  } finally {
    await rm(folder, { recursive: true, force: true })
  }
})
