import assert from 'node:assert/strict'
import { test } from 'node:test'
import { fromProfile, teamProfiles, type BotCatalog, type BotProfile } from './catalog.ts'

const profile = (id: string): BotProfile => ({
  id, name: id, summary: '', instructions: `${id} rules`, avatarColor: 'blue', avatarShape: 'blob', featured: false,
})

test('a profile fills the look and instructions but keeps the chosen agent and model', () => {
  const draft = { name: '', description: '', avatarColor: 'red', avatarShape: 'hex', backend: 'codex', model: 'gpt', cwd: '', permission: 'auto' }
  const next = fromProfile(draft, profile('tenant-acme-writer'))
  assert.equal(next.name, 'tenant-acme-writer')
  assert.equal(next.description, 'tenant-acme-writer rules')
  assert.equal(next.avatarColor, 'blue')
  assert.equal(next.backend, 'codex')
  assert.equal(next.model, 'gpt')
  assert.equal(next.catalog, 'tenant-acme-writer')
})

test("Codync's own profiles do not claim a marketplace agent's id", () => {
  const next = fromProfile({ name: '', description: '', avatarColor: 'red', avatarShape: 'hex', backend: 'claude', cwd: '', permission: 'ask' }, profile('writer'))
  assert.equal(next.catalog, null)
})

test('a team lists its coordinator first and skips members the catalog lacks', () => {
  const catalog: BotCatalog = { bots: [profile('a'), profile('b')], teams: [] }
  const team = { id: 't', name: 'T', summary: '', purpose: '', coordinator: profile('lead'), members: ['b', 'gone', 'a'] }
  assert.deepEqual(teamProfiles(catalog, team).map((p) => p.id), ['lead', 'b', 'a'])
})
