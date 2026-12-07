import assert from 'node:assert/strict'
import { test } from 'node:test'
import type { ServiceState } from '../../shared/models'
import { railServices } from './rail-order.ts'

const service = (id: string) => ({ id, title: id, icon: 'circle', placeholder: `https://${id}.example.com`, releases: 'https://example.com' })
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

const catalog = [service('penpot'), service('gitea'), service('omniroute'), service('umami')]

test('the rail puts what opens first, each group in catalog order', () => {
  const ids = railServices(catalog, {
    gitea: state({ url: 'https://git.example.com/' }),
    omniroute: state({ url: 'http://127.0.0.1:20128/', defaultUrl: 'http://127.0.0.1:20128/' }),
  }).map((s) => s.id)
  assert.deepEqual(ids, ['gitea', 'omniroute', 'penpot', 'umami'])
})

test('nothing known yet keeps the catalog as it is, and never drops a service', () => {
  assert.deepEqual(railServices(catalog, null).map((s) => s.id), catalog.map((s) => s.id))
  assert.deepEqual(railServices(catalog, {}).map((s) => s.id), catalog.map((s) => s.id))
  assert.equal(railServices(catalog, { gitea: state({ url: 'https://x/' }) }).length, catalog.length)
})
