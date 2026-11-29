import assert from 'node:assert/strict'
import { test } from 'node:test'
import { mcpTarget, urlHasToken } from './connector-url.ts'

test('a token query stays on the MCP address', () => {
  const url = 'https://mcp.example.com/sse?token=abc123'
  assert.equal(urlHasToken(url), true)
  assert.deepEqual(mcpTarget(url, {}), { url, headers: {} })
  assert.equal(mcpTarget(url, {}).url, url, 'no normalisation drops the query')
  assert.equal(urlHasToken('https://mcp.example.com/sse?path=x'), false)
  assert.equal(urlHasToken('not an address'), false)
})

test('a bearer header cannot shadow a token in the address', () => {
  const url = 'https://mcp.example.com/sse?access_token=abc'
  assert.deepEqual(mcpTarget(url, { Authorization: 'Bearer other', 'X-Trace': '1' }), {
    url,
    headers: { 'X-Trace': '1' },
  })
  assert.deepEqual(mcpTarget('https://mcp.example.com/sse', { Authorization: 'Bearer own' }), {
    url: 'https://mcp.example.com/sse',
    headers: { Authorization: 'Bearer own' },
  })
})
