import assert from 'node:assert/strict'
import test from 'node:test'
import {
  connectorStatus,
  SIGN_IN_APP_NEEDED,
  SIGN_IN_NEEDED,
  signInAppRefused,
  signInFieldsOnFailure,
  verifyOutcome,
} from './connector-status.ts'
import type { InstalledConnector } from './market-models'

function connector(patch: Partial<InstalledConnector> = {}): InstalledConnector {
  return { id: 'm', name: 'Mail', description: '', kind: 'remote', keys: [], ...patch }
}

test('a saved sign-in that still needs a person is marked Sign-in needed', () => {
  assert.deepEqual(connectorStatus(connector({ auth: 'signedOut' })), { label: SIGN_IN_NEEDED, needsSignIn: true })
  assert.deepEqual(
    connectorStatus(connector({ auth: 'signedIn', lastFailure: { kind: 'auth', message: 'expired', at: 1 } })),
    { label: SIGN_IN_NEEDED, needsSignIn: true }
  )
  assert.deepEqual(connectorStatus(connector({ url: 'https://example.com/mcp' })), {
    label: 'https://example.com/mcp',
    needsSignIn: false,
  })
})

test('sign-in fields appear only under an auth failure on a remote server', () => {
  assert.deepEqual(signInFieldsOnFailure(connector({ url: 'https://x.test/mcp', keys: ['token', 'client_id'] })), [] , 'no failure means no fields')
  const failed = connector({
    url: 'https://x.test/mcp',
    keys: ['token', 'client_id'],
    lastFailure: { kind: 'auth', message: 'expired', at: 1 },
  })
  assert.deepEqual(signInFieldsOnFailure(failed), ['client_id', 'token'])
  assert.deepEqual(signInFieldsOnFailure({ ...failed, url: null }), [], 'a local server has no sign-in fields')
  assert.deepEqual(signInFieldsOnFailure({ ...failed, lastFailure: { kind: 'unreachable', message: 'offline', at: 1 } }), [])
})

test('a check on a signed-out server asks for sign-in instead of claiming failure', () => {
  assert.match(verifyOutcome(connector({ auth: 'signedOut' }), false), /Sign in/)
  assert.equal(verifyOutcome(connector(), true), 'Connected')
  assert.match(verifyOutcome(connector(), false), /failed/)
})

test('a sign-in server that refuses to register Codync needs a sign-in app', () => {
  assert.equal(
    signInAppRefused('Asana refused the registration (400). Save that server in Marketplace, Apps, then add a sign-in app to it.'),
    true,
  )
  assert.equal(
    signInAppRefused("Asana doesn't let new apps sign in on their own. Save that server in Marketplace, Apps, then add a sign-in app to it."),
    true,
  )
  assert.equal(signInAppRefused('Could not reach the sign-in server.'), false)
  assert.equal(signInAppRefused(null), false, 'a missing failure is not a refusal')

  const signedOut = connector({ auth: 'signedOut' })
  assert.equal(verifyOutcome(signedOut, false, 'Asana refused the registration (400).'), SIGN_IN_APP_NEEDED)
  assert.equal(verifyOutcome(signedOut, false), 'Sign in to this connection before checking it.')
  assert.equal(verifyOutcome(connector(), false, 'connection refused'), 'Test connection failed. Check the server and its sign-in.')
})

test("the sign-in app form shows a remote server's saved keys, even without an auth failure", () => {
  const saved = connector({ url: 'https://x.test/mcp', keys: ['token', 'client_id'] })
  assert.deepEqual(signInFieldsOnFailure(saved), [], 'a plain saved server has no form')
  assert.deepEqual(signInFieldsOnFailure(saved, true), ['client_id', 'token'])
  assert.deepEqual(signInFieldsOnFailure({ ...saved, url: null }, true), [], 'a local server has no sign-in app')
})

test('a server that takes an API key is never offered a sign-in', () => {
  const keyOnly = connector({
    auth: 'signedOut',
    url: 'https://x.test/mcp',
    keys: ['Authorization'],
    lastFailure: { kind: 'auth', message: 'This server takes an API key, not a sign-in.', at: 1, keyOnly: true },
  })
  assert.deepEqual(connectorStatus(keyOnly), {
    label: 'AUTH: This server takes an API key, not a sign-in.',
    needsSignIn: false,
  })
  assert.deepEqual(signInFieldsOnFailure(keyOnly), [], 'no sign-in app form for a key-only server')
  assert.equal(verifyOutcome(keyOnly, false), 'Test connection failed. Check the server and its sign-in.')
  assert.deepEqual(
    connectorStatus({ ...keyOnly, lastFailure: { ...keyOnly.lastFailure!, keyOnly: false } }),
    { label: SIGN_IN_NEEDED, needsSignIn: true },
    'any other auth failure still needs a sign-in',
  )
})
