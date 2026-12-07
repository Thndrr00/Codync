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

const { WorkspaceSnapshotsStore } = await import('../store/workspace-snapshots-store.ts')
const { WorkspaceGitStore } = await import('../store/workspace-git-store.ts')

function client(handle: (method: string, body: Record<string, unknown>) => Promise<unknown>) {
  return { call: async (method: string, body: Record<string, unknown>) => handle(method, body) } as unknown as HostClient
}

test('saving retention asks the host once and shows the list it answers', async () => {
  const calls: Record<string, unknown>[] = []
  const store = new WorkspaceSnapshotsStore('bot', async () => client(async (method, body) => {
    if (method === 'setSnapshotRetention') {
      calls.push(body)
      return {
        snapshots: [{ id: 's1', label: 'one', reason: 'manual', createdAt: 2, files: 1, bytes: 10, archiveBytes: 8, skipped: 0 }],
        retention: { keep: 4, days: 7, archiveBytes: 8 },
      }
    }
    return { snapshots: [] }
  }))
  await store.saveRetention(4, 7)
  assert.deepEqual(calls.map(({ keep, days }) => ({ keep, days })), [{ keep: 4, days: 7 }])
  assert.equal(store.snapshots?.length, 1)
  assert.deepEqual(store.retention, { keep: 4, days: 7, archiveBytes: 8 })
  assert.match(store.notice ?? '', /newest 4/)
})

test('cleaning up prepares the reviewed retention plan and reports what it deleted', async () => {
  const store = new WorkspaceSnapshotsStore('bot', async () => client(async (method) => {
    if (method === 'workspaceSnapshots') return { snapshots: [], retention: { keep: 2, days: null, archiveBytes: 0 } }
    if (method === 'prepareComputerAction') {
      return { approvalId: 'a1', summary: 'Delete 2 snapshot(s)', kind: 'snapshot.cleanup', details: { snapshotIds: ['a', 'b'], keep: 2 }, expiresAt: 1 }
    }
    if (method === 'resolveComputerAction') return { deleted: ['a', 'b'], bytes: 40 }
    return {}
  }))
  await store.cleanUp()
  assert.equal(store.pending?.kind, 'snapshot.cleanup')
  await store.resolve(true)
  assert.match(store.notice ?? '', /Deleted 2 snapshot/)
  assert.equal(store.pending, null)
})

test('a pull request review says when the branch needs a push first', async () => {
  const store = new WorkspaceGitStore('bot', async () => client(async (method) => {
    if (method === 'prepareComputerAction') {
      return { approvalId: 'a1', summary: 'Pull request feat/x -> main (push feat/x first)', kind: 'git.pullRequest', details: { head: 'feat/x', base: 'main', repo: 'acme/site', pushed: false }, expiresAt: 1 }
    }
    if (method === 'gitPanel') return { available: true, repository: true, branch: 'feat/x', branches: [], status: [], clean: true, lastCommit: null, remote: 'git@github.com:acme/site.git', repositoryName: 'acme/site', remoteBranches: ['main'], defaultBranch: 'main', githubConfigured: true, ahead: 1, behind: 0 }
    if (method === 'gitLog') return { commits: [] }
    return {}
  }))
  await store.pullRequest('Ship it', '', 'main')
  assert.equal(store.needsPush, true)
  assert.equal(store.pending?.details.pushed, false)
})
