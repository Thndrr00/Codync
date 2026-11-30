import assert from 'node:assert/strict'
import test from 'node:test'
import { customServerOff, DISABLED_LABEL, isCustomServer, OFF_TAG } from './custom-server-status.ts'
import type { InstalledConnector } from './market-models'

function connector(patch: Partial<InstalledConnector> = {}): InstalledConnector {
  return { id: 'mine', name: 'Mine', description: '', kind: 'local', keys: [], ...patch }
}

test('a custom server with no bot using it is off, and still installed', () => {
  const custom = connector({ command: 'node server.js' })
  assert.equal(isCustomServer(custom), true)
  assert.equal(customServerOff(custom, []), true, 'no bot means no bot has it on')
  assert.equal(customServerOff(custom, [{ connectors: ['other'] }]), true)
  assert.equal(customServerOff(custom, [{ connectors: [] }, { connectors: ['mine'] }]), false)
  assert.equal(OFF_TAG, 'Off')
  assert.equal(DISABLED_LABEL, 'Disabled')
})

test('registry, marketplace and Composio connectors are not custom servers', () => {
  assert.equal(isCustomServer(connector({ registryName: 'io.example/server' })), false)
  assert.equal(isCustomServer(connector({ catalog: 'notion' })), false)
  assert.equal(isCustomServer(connector({ kind: 'composio' })), false)
  assert.equal(customServerOff(connector({ registryName: 'io.example/server' }), []), false)
  assert.equal(customServerOff(connector({ catalog: 'notion' }), []), false)
  assert.equal(customServerOff(connector({ kind: 'composio' }), []), false)
})
