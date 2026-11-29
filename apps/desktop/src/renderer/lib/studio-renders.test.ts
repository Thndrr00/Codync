import assert from 'node:assert/strict'
import { test } from 'node:test'
import { renderCounts, renderDetail, renderMatches, renderRow } from './studio-renders.ts'

test('a render row reads the names the studio writes', () => {
  const row = renderRow({ id: 7, projectName: 'Acme deck', kind: 'pptx', state: 'running', progress: 0.42 }, 0)
  assert.deepEqual(row, {
    id: '7',
    project: 'Acme deck',
    projectId: null,
    kind: 'pptx',
    state: 'running',
    progress: 0.42,
  })
  assert.equal(renderDetail(row), 'pptx · running · 42%')
})

test('a render without an id falls back to its place and other keys', () => {
  const row = renderRow({ format: 'pdf', status: 'done' }, 3)
  assert.equal(row.id, '3')
  assert.equal(row.kind, 'pdf')
  assert.equal(row.state, 'done')
  assert.equal(row.project, null)
})

test('render counts name only the states the queue has', () => {
  const rows = [
    renderRow({ id: 'a', state: 'running' }, 0),
    renderRow({ id: 'b', state: 'done' }, 1),
    renderRow({ id: 'c', state: 'done' }, 2),
    renderRow({ id: 'd', state: 'failed' }, 3),
  ]
  assert.equal(renderCounts(rows), '4 renders · 1 running · 2 done · 1 failed')
  assert.equal(renderCounts([renderRow({ state: 'done' }, 0)]), '1 render · 1 done')
  assert.equal(renderCounts([]), '0 renders')
})

test('a render filter looks at the project, id, kind and state', () => {
  const row = renderRow({ id: 'r-1', projectName: 'Acme deck', kind: 'pptx', state: 'running' }, 0)
  assert.equal(renderMatches(row, 'acme'), true)
  assert.equal(renderMatches(row, 'R-1'), true)
  assert.equal(renderMatches(row, 'pdf'), false)
  assert.equal(renderMatches(row, '  '), true)
})
