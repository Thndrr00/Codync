import assert from 'node:assert/strict'
import { test } from 'node:test'
import { basicAuth, basicAuthAddress } from './basic-auth.ts'

test('an HTTPS Basic challenge gets a Sign in to card with the site and realm', () => {
  assert.deepEqual(basicAuth('https://example.com/private?x=1', 'Basic', 'Private area'), {
    title: 'Sign in to',
    host: 'example.com',
    realm: 'Private area',
    detail: 'Enter the username and password for this site.',
  })
})

test('plain HTTP, another scheme and broken addresses get no card', () => {
  assert.equal(basicAuth('http://example.com', 'basic'), null)
  assert.equal(basicAuth('https://example.com', 'bearer'), null)
  assert.equal(basicAuth('not an address', 'basic'), null)
  assert.ok(basicAuth('https://example.com', 'BASIC'), 'the scheme match is case-insensitive')
})

test('credentials keep the path and query only for HTTPS addresses', () => {
  assert.equal(basicAuthAddress('https://example.com/a?x=1', 'me', 'p@ss'), 'https://me:p%40ss@example.com/a?x=1')
  assert.equal(basicAuthAddress('http://example.com/a', 'me', 'pw'), null)
})
