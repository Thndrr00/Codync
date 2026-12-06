import assert from 'node:assert/strict'
import { test } from 'node:test'
import { localPage, sameOrigin } from './web-address.ts'

/** A dashboard may only open on this computer; a page may only keep its own origin. */

test('only a loopback web address is a page on this computer', () => {
  assert.equal(localPage('http://127.0.0.1:20128/')?.port, '20128')
  assert.equal(localPage('http://localhost:7700')?.hostname, 'localhost')
  assert.equal(localPage('http://[::1]:8080/')?.hostname, '[::1]')
  assert.equal(localPage('https://192.168.1.10:8080/'), null)
  assert.equal(localPage('https://git.example.com'), null)
  assert.equal(localPage('file:///etc/passwd'), null)
  assert.equal(localPage('not an address'), null)
})

test('a page keeps its own origin, port included', () => {
  assert.equal(sameOrigin('https://git.example.com', 'https://git.example.com/team/repo'), true)
  assert.equal(sameOrigin('https://git.example.com', 'https://git.example.com:8443/'), false)
  assert.equal(sameOrigin('https://git.example.com', 'https://other.example.com/'), false)
  assert.equal(sameOrigin('https://git.example.com', 'not an address'), false)
  // No origin to lock: the first load is left alone.
  assert.equal(sameOrigin(null, 'https://anything.example.com/'), true)
})
