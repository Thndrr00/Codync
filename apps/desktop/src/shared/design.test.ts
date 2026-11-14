import assert from 'node:assert/strict'
import { test } from 'node:test'
import { designProjectsOf } from './design.ts'

test('the project list is read from OpenDesign either way it answers', () => {
  const projects = [{ id: 'p1', name: 'Website' }, { id: 'p2', name: 'App' }]
  assert.deepEqual(designProjectsOf(projects), projects)
  assert.deepEqual(designProjectsOf({ projects }), projects)
})

test('anything without a project id is left out, and a nameless project keeps its id', () => {
  assert.deepEqual(designProjectsOf(null), [])
  assert.deepEqual(designProjectsOf({}), [])
  assert.deepEqual(designProjectsOf([null, 'x', { name: 'No id' }, { id: '' }]), [])
  assert.deepEqual(designProjectsOf([{ id: 'p1' }]), [{ id: 'p1', name: 'p1' }])
})
