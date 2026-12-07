import assert from 'node:assert/strict'
import { test } from 'node:test'
import { serviceLinkId } from './service-link.ts'

test('a service link names one of the services the app knows', () => {
  assert.equal(serviceLinkId('codync://services/gitea'), 'gitea')
  assert.equal(serviceLinkId('codync://services/omniroute/'), 'omniroute')
  assert.equal(serviceLinkId('codync-dev://services/penpot'), 'penpot')
})

test('anything else is left to the rest of the app', () => {
  // A marketplace link is the Extensions section's.
  assert.equal(serviceLinkId('codync://marketplace/apps/foo'), null)
  // An id nobody knows, a bare scheme, an empty path, a different scheme, a broken URL.
  assert.equal(serviceLinkId('codync://services/not-a-service'), null)
  assert.equal(serviceLinkId('codync://services'), null)
  assert.equal(serviceLinkId('codync://services/'), null)
  assert.equal(serviceLinkId('https://services/gitea'), null)
  assert.equal(serviceLinkId('not a url'), null)
  // Case in the scheme is allowed, as browsers send it.
  assert.equal(serviceLinkId('Codync://services/gitea'), 'gitea')
})
