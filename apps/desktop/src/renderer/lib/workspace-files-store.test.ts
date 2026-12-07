import assert from 'node:assert/strict'
import { existsSync, readFileSync } from 'node:fs'
import { registerHooks } from 'node:module'
import { test } from 'node:test'
import ts from 'typescript'
import type { HostClient } from '../client/host-client'

registerHooks({
  resolve(specifier, context, nextResolve) {
    if (specifier.startsWith('@shared/')) return nextResolve(new URL(`../../shared/${specifier.slice(8)}.ts`, import.meta.url).href, context)
    if (specifier.startsWith('.') && context.parentURL && !/\.[a-z]+$/.test(specifier)) {
      const url = new URL(`${specifier}.ts`, context.parentURL)
      if (existsSync(url)) return nextResolve(url.href, context)
    }
    return nextResolve(specifier, context)
  },
  load(url, context, nextLoad) {
    if (url.endsWith('.ts')) return {
      format: 'module',
      shortCircuit: true,
      source: ts.transpileModule(readFileSync(new URL(url), 'utf8'), { compilerOptions: { target: ts.ScriptTarget.ESNext, module: ts.ModuleKind.ESNext } }).outputText,
    }
    return nextLoad(url, context)
  },
})

const { WorkspaceFilesStore } = await import('../store/workspace-files-store.ts')

type Call = { method: string; body: Record<string, unknown> }

function store(handle: (method: string, body: Record<string, unknown>) => Promise<unknown>, calls: Call[] = []) {
  const client = {
    call: async (method: string, body: Record<string, unknown>) => {
      calls.push({ method, body })
      return handle(method, body)
    },
  } as unknown as HostClient
  return new WorkspaceFilesStore('bot', async () => client)
}

test('a failed chunk keeps the failure on screen and marks the upload failed', async () => {
  const model = store(async () => {
    throw new Error('No space left on the computer')
  })
  await model.uploadFiles([{ name: 'notes.txt', data: new TextEncoder().encode('hello') }])
  assert.equal(model.upload?.state, 'failed')
  assert.match(model.upload?.message ?? '', /No space left/)
  assert.match(model.error ?? '', /No space left/)
  assert.equal(model.busy, false)
})

test('a retry resumes from the byte the host already holds instead of resending the whole file', async () => {
  const bytes = new TextEncoder().encode('x'.repeat(1000))
  const offsets: number[] = []
  let offline = true
  const model = store(async (method, body) => {
    if (method !== 'uploadWorkspaceFile') return { items: [], truncated: false }
    if (offline) throw new Error('The host restarted')
    if (body.data === '') return { resume: 384, size: 384, done: false }
    offsets.push(Number(body.offset))
    return { size: 1000, done: true }
  })
  await model.uploadFiles([{ name: 'big.bin', data: bytes }])
  assert.equal(model.upload?.state, 'failed')
  offline = false
  await model.retryUpload()
  assert.equal(model.upload?.state, 'done')
  assert.deepEqual(offsets, [384], 'the retry continues where the host stopped, not from zero')
})

test('a retry only sends what is left after a failed first chunk', async () => {
  const bytes = new TextEncoder().encode('z'.repeat(1000))
  const seen: number[] = []
  let attempts = 0
  const model = store(async (method, body) => {
    if (method !== 'uploadWorkspaceFile') return { items: [], truncated: false }
    if (body.data === '') {
      attempts += 1
      return { resume: attempts === 1 ? null : 0, done: false }
    }
    if (attempts === 1) throw new Error('Offline')
    seen.push(Number(body.offset))
    return { size: 1000, done: true }
  })
  await model.uploadFiles([{ name: 'big.bin', data: bytes }])
  assert.deepEqual(seen, [], 'the first attempt wrote nothing before failing')
  await model.retryUpload()
  assert.deepEqual(seen, [0], 'a fresh retry starts again from zero when the host holds nothing')
})

test('a chunk the host refuses at an offset it already passed is resent from the host position', async () => {
  const bytes = new TextEncoder().encode('y'.repeat(1000))
  const offsets: number[] = []
  let refused = false
  let asked = 0
  const model = store(async (method, body) => {
    if (method !== 'uploadWorkspaceFile') return { items: [], truncated: false }
    if (body.data === '') {
      asked += 1
      return { resume: refused ? 768 : null, size: refused ? 768 : 0, done: false }
    }
    const offset = Number(body.offset)
    if (offset === 384 && !refused) {
      refused = true
      throw new Error('Upload chunks arrived out of order')
    }
    offsets.push(offset)
    return { size: 1000, done: true }
  })
  await model.uploadFiles([{ name: 'big.bin', data: bytes }])
  assert.equal(model.upload?.state, 'done')
  assert.deepEqual(offsets, [0, 768])
  assert.equal(asked, 2, 'the client asks where the host stands once after the refusal')
})

test('a picker that left a file behind says which file and why', async () => {
  Object.assign(globalThis, {
    window: { codync: { app: { pickFiles: async () => ({ files: [], rejected: ['movie.mov'] }) } } },
  })
  const model = store(async () => ({ items: [], truncated: false }))
  await model.pickAndUpload()
  assert.match(model.error ?? '', /movie\.mov/)
  assert.match(model.error ?? '', /100 MiB/)
  assert.equal(model.upload, null)
})

test('history pages append older changes until the host says there are no more', async () => {
  const calls: Call[] = []
  const model = store(async (_method, body) => {
    const before = Number(body.before ?? 0)
    const events = before === 0
      ? [{ at: 3, path: 'a.md', action: 'uploaded', size: 1, actor: 'owner' }, { at: 2, path: 'a.md', action: 'renamed', size: 1, actor: 'owner' }]
      : [{ at: 1, path: 'a.md', action: 'uploaded', size: 1, actor: 'owner' }]
    return { events, total: 3, next: before === 0 ? 2 : null }
  }, calls)
  await model.loadHistory('a.md')
  assert.equal(model.history?.length, 2)
  assert.equal(model.historyNext, 2)
  assert.equal(model.historyTotal, 3)
  await model.loadOlderHistory()
  assert.equal(model.history?.length, 3, 'the older page adds to what is on screen')
  assert.equal(model.historyNext, null)
  assert.deepEqual(calls.map((call) => call.body.before), [0, 2])
  await model.loadOlderHistory()
  assert.equal(calls.length, 2, 'nothing is asked once the end is reached')
})
