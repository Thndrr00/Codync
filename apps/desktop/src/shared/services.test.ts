import assert from 'node:assert/strict'
import { test } from 'node:test'
import { SERVICES } from './services.ts'

/** The list feeds the rail, Settings and the windows, so a bad entry breaks all three. */

test('every service has one id, one title and one address hint', () => {
  const ids = SERVICES.map((service) => service.id)
  assert.equal(new Set(ids).size, ids.length, 'two services share an id')
  assert.equal(new Set(SERVICES.map((service) => service.title)).size, SERVICES.length, 'two services share a title')
  for (const service of SERVICES) {
    assert.match(service.id, /^[a-z0-9]+(-[a-z0-9]+)*$/, `${service.id} is not a plain id`)
    assert.ok(service.title.trim(), `${service.id} has no title`)
    assert.ok(service.icon.trim(), `${service.id} has no icon`)
    assert.match(service.placeholder, /^https?:\/\//, `${service.id} has no address hint`)
    assert.match(service.releases, /^https:\/\//, `${service.id} has no release page`)
  }
})

test('the gateway known on this computer is one of the services', () => {
  const omniroute = SERVICES.find((service) => service.id === 'omniroute')
  assert.ok(omniroute, 'OmniRoute is not in the list, so its card cannot open a window')
  assert.equal(omniroute.placeholder, 'http://127.0.0.1:20128')
})
