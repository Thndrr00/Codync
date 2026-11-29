import assert from 'node:assert/strict'
import { test } from 'node:test'
import { pastedSignIn, SignInAddress } from './sign-in-address.ts'

test('a pasted sign-in address yields only state, code and error', () => {
  assert.deepEqual(pastedSignIn('https://example.com/done?state=s1&code=c2&token=secret'), {
    state: 's1', code: 'c2', error: null,
  })
  assert.deepEqual(pastedSignIn('codync://oauth#state=s3&code=c4'), { state: 's3', code: 'c4', error: null })
  assert.deepEqual(pastedSignIn('https://example.com/done?state=s5&error=access_denied'), {
    state: 's5', code: null, error: 'access_denied',
  })
})

test('an address without a sign-in result is refused', () => {
  for (const value of ['', 'not an address', 'javascript:alert(1)', 'https://example.com/done?code=x', 'https://example.com/done?state=s', 'x'.repeat(9_000)]) {
    assert.equal(pastedSignIn(value), null, value)
  }
})

test('the paste prompt resolves once and clears its fields', async () => {
  const prompt = new SignInAddress()
  const answer = prompt.ask()
  prompt.set('https://example.com/done?state=s&code=c')
  prompt.submit()
  assert.deepEqual(await answer, { state: 's', code: 'c', error: null })
  assert.equal(prompt.open, false)
  assert.equal(prompt.value, '')
  const cancelled = prompt.ask()
  prompt.close()
  assert.equal(await cancelled, null)
})
