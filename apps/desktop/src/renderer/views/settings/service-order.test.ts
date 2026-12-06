import assert from 'node:assert/strict'
import { test } from 'node:test'
import type { ServiceState } from '../../../shared/models'
import { SERVICES } from '../../../shared/services.ts'
import { isDefaultAddress, serviceRows, serviceWeight } from './service-order.ts'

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

test('a newer release comes before a failed check, an address and an untouched service', () => {
  assert.equal(serviceWeight(state({ updateAvailable: true })), 0)
  assert.equal(serviceWeight(state({ error: 'nothing answers' })), 1)
  assert.equal(serviceWeight(state({ url: 'https://git.example.com' })), 2)
  assert.equal(serviceWeight(undefined), 3)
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

test("an address that is only this computer's default is told apart from one typed in", () => {
  const fallback = state({ url: 'http://127.0.0.1:20128/', defaultUrl: 'http://127.0.0.1:20128/' })
  assert.equal(isDefaultAddress(fallback), true)
  const typed = state({ url: 'https://gateway.example.com/', defaultUrl: 'http://127.0.0.1:20128/' })
  assert.equal(isDefaultAddress(typed), false)
  // A service with no default at all never counts as one.
  assert.equal(isDefaultAddress(state({ url: 'https://git.example.com' })), false)
  assert.equal(isDefaultAddress(undefined), false)
})
