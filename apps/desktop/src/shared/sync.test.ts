import assert from 'node:assert/strict'
import test from 'node:test'
import { defaultNotificationSettings, deliveryNow, inQuietHours, ruleFor, type NotificationSettings } from './sync.ts'

const settings = (change: Partial<NotificationSettings>): NotificationSettings => ({ ...defaultNotificationSettings, ...change })

test('quiet windows wrap midnight and equal ends turn them off', () => {
  assert.equal(inQuietHours(22 * 60, 8 * 60, 23 * 60), true)
  assert.equal(inQuietHours(22 * 60, 8 * 60, 7 * 60 + 59), true)
  assert.equal(inQuietHours(22 * 60, 8 * 60, 8 * 60), false)
  assert.equal(inQuietHours(9 * 60, 9 * 60, 9 * 60), false)
  assert.equal(inQuietHours(null, 8 * 60, 2 * 60), false)
})

test('the most specific enabled rule decides', () => {
  const configured = settings({
    rules: [
      { id: 'all', botId: null, event: 'all', channel: 'push', quietStart: null, quietEnd: null, enabled: true },
      { id: 'bot', botId: 'b1', event: 'all', channel: 'off', quietStart: null, quietEnd: null, enabled: true },
      { id: 'failed', botId: 'b1', event: 'failed', channel: 'push', quietStart: null, quietEnd: null, enabled: true },
    ],
  })
  assert.equal(ruleFor(configured, 'b1', 'done')?.id, 'bot')
  assert.equal(ruleFor(configured, 'b1', 'failed')?.id, 'failed')
  assert.equal(ruleFor(configured, 'b2', 'done')?.id, 'all')
})

test('a daily digest replaces individual pushes', () => {
  const at = new Date(2026, 10, 30, 12, 0)
  assert.equal(deliveryNow(settings({ digest: 'daily' }), 'b1', 'done', at), 'digest')
  assert.equal(deliveryNow(settings({ quietStart: 22 * 60, quietEnd: 8 * 60 }), 'b1', 'done', at), 'push')
  assert.equal(
    deliveryNow(settings({ quietStart: 22 * 60, quietEnd: 8 * 60 }), 'b1', 'done', new Date(2026, 10, 30, 23, 0)),
    'quiet',
  )
})
