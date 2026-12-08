import assert from 'node:assert/strict'
import test from 'node:test'
import { xFailure, xSignedIn } from './market-models.ts'

test('a connected account reports the poller failure it carries, and nothing when it is fine', () => {
  // Configured and failing: the account is there, so only the state says nothing is answered.
  const stopped = { configured: true, state: 'error: X mentions answered 401' }
  assert.equal(xSignedIn(stopped), true)
  assert.equal(xFailure(stopped), 'X mentions answered 401')

  assert.equal(xFailure({ configured: true, state: 'ok' }), null)
  assert.equal(xFailure({ configured: true, state: 'rate limited for 600s' }), null)
  assert.equal(xFailure({ configured: true, state: null }), null)
  assert.equal(xFailure(null), null)
  // A bare `error` with no reason keeps its whole self rather than dropping the word.
  assert.equal(xFailure({ configured: true, state: 'error' }), null)
})
