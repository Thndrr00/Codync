import assert from 'node:assert/strict'
import { test } from 'node:test'
import { designProjectsOf, sharedDesignProjectArtifacts, sharedDesignProjectMembers, sharedDesignProjectsOf } from './design.ts'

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

test('a shared design project keeps its folder, its readers and what it holds', () => {
  const answer = {
    projects: [
      { id: 'acme-1a2b3c4d', name: 'Acme site', path: '/Users/me/acme', members: [{ id: 'b1', name: 'Mika' }], artifactCount: 4 },
    ],
  }
  const [project] = sharedDesignProjectsOf(answer)
  assert.equal(project.name, 'Acme site')
  assert.equal(project.path, '/Users/me/acme')
  assert.deepEqual(project.members, [{ id: 'b1', name: 'Mika' }])
  assert.equal(sharedDesignProjectMembers(project), 'Mika')
  assert.equal(sharedDesignProjectArtifacts(project), '4 artifacts')
})

test('a project shared with nobody, or from an older host, reads as empty', () => {
  assert.deepEqual(sharedDesignProjectsOf(null), [])
  assert.deepEqual(sharedDesignProjectsOf({}), [])
  assert.deepEqual(sharedDesignProjectsOf({ projects: [{ name: 'No id' }] }), [])
  const [bare] = sharedDesignProjectsOf({ projects: [{ id: 'p1' }] })
  assert.deepEqual(bare, { id: 'p1', name: 'p1', path: '', members: [], artifactCount: 0 })
  assert.equal(sharedDesignProjectMembers(bare), 'Shared with nobody yet')
  assert.equal(sharedDesignProjectArtifacts(bare), '0 artifacts')
})
