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

function store(handle: (method: string) => Promise<unknown>) {
  const client = { call: async (method: string) => handle(method) } as unknown as HostClient
  return new WorkspaceFilesStore('bot', async () => client)
}

test('a failed chunk keeps the failure on screen and marks the upload failed', async () => {
  const model = store(async () => { throw new Error('No space left on the computer') })
  await model.uploadFiles([{ name: 'notes.txt', data: new TextEncoder().encode('hello') }])
  assert.equal(model.upload?.state, 'failed')
  assert.match(model.upload?.message ?? '', /No space left/)
  assert.match(model.error ?? '', /No space left/)
  assert.equal(model.busy, false)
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
