import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { test } from 'node:test'
import { fileURLToPath } from 'node:url'
import { SERVICES } from './services.ts'

/**
 * The host's table and this app's list are two files with one truth: a service in one and missing
 * from the other is a rail icon that never opens, or a window the host refuses. Compiling is not
 * needed to catch it, so the check reads the Rust table as text.
 */

const hostTable = fileURLToPath(new URL('../../../../host/src/services.rs', import.meta.url))

/** The `("id", "Name", "owner/repo")` rows of `pub const SERVICES`. */
function hostServices(): { id: string; name: string }[] {
  const source = readFileSync(hostTable, 'utf8')
  const start = source.indexOf('pub const SERVICES')
  assert.ok(start >= 0, 'the host table moved: `pub const SERVICES` is not in host/src/services.rs')
  const body = source.slice(source.indexOf('[', start), source.indexOf('];', start))
  const rows = [...body.matchAll(/\(\s*"([^"]+)",\s*"([^"]+)",\s*"([^"]+)"\s*\)/g)]
  assert.ok(rows.length > 0, 'no rows found in the host table')
  return rows.map((row) => ({ id: row[1], name: row[2] }))
}

test('the host and the app name the same services', () => {
  const host = hostServices()
  const hostIds = host.map((service) => service.id)
  const appIds = SERVICES.map((service) => service.id)
  assert.deepEqual([...appIds].sort(), [...hostIds].sort(), 'the two lists disagree on which services exist')
})

test('a service keeps the same name in both places', () => {
  const app = new Map(SERVICES.map((service) => [service.id, service.title]))
  for (const { id, name } of hostServices()) {
    assert.equal(app.get(id), name, `${id} is "${name}" on the host and "${app.get(id)}" in the app`)
  }
})

test('every service id is a URL segment a Codync link can carry', () => {
  // `codync://services/<id>` is read straight off the path, so an id with a slash or a space
  // would never reach the window.
  for (const { id } of hostServices()) {
    assert.match(id, /^[a-z0-9]+(-[a-z0-9]+)*$/, `${id} cannot be a Codync link`)
  }
})
