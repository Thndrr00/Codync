import assert from 'node:assert/strict'
import { existsSync, readFileSync } from 'node:fs'
import { registerHooks } from 'node:module'
import { test } from 'node:test'
import ts from 'typescript'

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

const { panelDefault, pullRequestBases } = await import('../store/workspace-git-bases.ts')

test('the pull request base list keeps the current branch out and origin first', () => {
  const bases = pullRequestBases({
    branch: 'feat/files',
    branches: [
      { name: 'feat/files', current: true },
      { name: 'release', current: false },
      { name: 'draft', current: false },
    ],
    remoteBranches: ['main', 'release'],
    defaultBranch: 'main',
  })
  assert.ok(!bases.includes('feat/files'), 'the head is never its own base')
  assert.deepEqual(bases, ['main', 'release', 'draft'])
})

test('a fresh pull request form starts at the default branch, never the head', () => {
  assert.equal(panelDefault({
    branch: 'feat/files',
    branches: [{ name: 'feat/files', current: true }, { name: 'release', current: false }],
    defaultBranch: 'main',
  }), 'main')
  assert.equal(panelDefault({
    branch: 'feat/files',
    branches: [{ name: 'feat/files', current: true }, { name: 'release', current: false }],
    defaultBranch: null,
  }), 'release')
  assert.equal(panelDefault(null), null)
})
