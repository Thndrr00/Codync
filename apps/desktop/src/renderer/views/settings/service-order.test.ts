import assert from 'node:assert/strict'
import { test } from 'node:test'
import type { ServiceState } from '../../../shared/models'
import { SERVICES } from '../../../shared/services.ts'
import { isDefaultAddress, isStale, serviceRows, serviceWeight, STALE_AFTER } from './service-order.ts'

const state = (patch: Partial<ServiceState>): ServiceState => ({
  url: null,
  auth: 'own',
  autoUpdate: true,
  version: null,
  latest: null,
  checkedAt: null,
  error: null,
  updateAvailable: false,
  ...patch,
})

test('what needs a hand comes first: a release, a failure, a stale check, an address', () => {
  const now = Date.now()
  assert.equal(serviceWeight(state({ updateAvailable: true })), 0)
  assert.equal(serviceWeight(state({ error: 'nothing answers' })), 1)
  // Checked today: fine. Never checked, or a week old: as much a hand as an unconfigured row.
  assert.equal(serviceWeight(state({ url: 'https://git.example.com', checkedAt: now })), 3)
  assert.equal(serviceWeight(state({ url: 'https://git.example.com', checkedAt: now - STALE_AFTER - 1 })), 2)
  assert.equal(serviceWeight(state({ url: 'https://git.example.com', checkedAt: null })), 2)
  assert.equal(serviceWeight(undefined), 4)
  // A newer release outranks its own failed check.
  assert.equal(serviceWeight(state({ updateAvailable: true, error: 'x' })), 0)
})

test('the rows are the whole catalog when nothing is typed, most urgent first', () => {
  const rows = serviceRows(SERVICES, { gitea: state({ url: 'https://git.example.com', updateAvailable: true }) }, '')
  assert.equal(rows.length, SERVICES.length)
  assert.equal(rows[0].id, 'gitea')
  // Everything else keeps the catalog's order behind it.
  assert.equal(rows.at(-1)?.id, 'omniroute')
})

test('a search matches a name, an id, an address or an error', () => {
  const services = {
    omniroute: state({ defaultUrl: 'http://127.0.0.1:20128/' }),
    gitea: state({ url: 'https://git.example.com', error: 'nothing answers' }),
  }
  assert.deepEqual(serviceRows(SERVICES, services, 'omni').map((row) => row.id), ['omniroute'])
  assert.deepEqual(serviceRows(SERVICES, services, 'GIT').map((row) => row.id), ['gitea'])
  assert.deepEqual(serviceRows(SERVICES, services, '20128').map((row) => row.id), ['omniroute'])
  assert.deepEqual(serviceRows(SERVICES, services, 'answers').map((row) => row.id), ['gitea'])
  assert.deepEqual(serviceRows(SERVICES, services, 'nothing like this'), [])
  // An untouched service still answers to its placeholder, the hint in its field.
  assert.ok(serviceRows(SERVICES, {}, 'penpot.example.com').some((row) => row.id === 'penpot'))
})

test('a stale check is one that is a week old, and an error is its own problem', () => {
  const now = 1_800_000_000_000
  const week = 7 * 24 * 60 * 60 * 1000
  const live = (patch = {}) => state({ url: 'https://git.example.com/', ...patch })
  assert.equal(isStale(live({ checkedAt: now - 1000 }), now), false)
  assert.equal(isStale(live({ checkedAt: now - week - 1 }), now), true)
  // Never checked counts as stale, but an unaddressed service is simply not one of the rows.
  assert.equal(isStale(live({ checkedAt: null }), now), true)
  assert.equal(isStale(state({}), now), false)
  // A failed check carries its own error; it is not "stale" on top of it.
  assert.equal(isStale(live({ checkedAt: now - week * 2, error: 'nothing answers' }), now), false)
})

test("an address that is only this computer's default is told apart from one typed in", () => {
  const fallback = state({ url: 'http://127.0.0.1:20128/', defaultUrl: 'http://127.0.0.1:20128/' })
  assert.equal(isDefaultAddress(fallback), true)
  const typed = state({ url: 'https://gateway.example.com/', defaultUrl: 'http://127.0.0.1:20128/' })
  assert.equal(isDefaultAddress(typed), false)
  // A service with no default at all never counts as one.
  assert.equal(isDefaultAddress(state({ url: 'https://git.example.com' })), false)
  assert.equal(isDefaultAddress(undefined), false)
})
