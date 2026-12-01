import assert from 'node:assert/strict'
import { existsSync, readFileSync } from 'node:fs'
import { registerHooks } from 'node:module'
import { test } from 'node:test'
import ts from 'typescript'
import type { HostClient } from '../client/host-client'

registerHooks({
  resolve(specifier, context, nextResolve) {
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

const { WorkspaceTerminalStore } = await import('../store/workspace-terminal-store.ts')

test('snapshot first is one host call that snapshots before the terminal opens', async () => {
  const calls: { method: string; body: Record<string, unknown>; timeout?: number }[] = []
  const client = {
    call: async (method: string, body: Record<string, unknown>, timeout?: number) => {
      calls.push({ method, body, timeout })
      if (method === 'openTerminalTab') return { id: 'tab-1' }
      if (method === 'terminalTabs') return { tabs: [] }
      if (method === 'reconnectTerminalTab') return { data: '', offset: 0, reset: false, alive: true, exit: null, size: 0 }
      return {}
    },
  } as unknown as HostClient
  const model = new WorkspaceTerminalStore('bot', async () => client)
  await model.open(true)
  const opened = calls.find((call) => call.method === 'openTerminalTab')
  assert.equal(opened?.body.snapshotBefore, true)
  assert.equal(opened?.timeout, 120_000)
  assert.equal(calls.some((call) => call.method === 'createWorkspaceSnapshot'), false)
  assert.match(model.notice ?? '', /Snapshot saved/)
})
