import assert from 'node:assert/strict'
import test from 'node:test'
import { defaultNotificationSettings, deliveryNow, deviceDeliveryNow, deviceRuleFor, inQuietHours, ruleFor, type NotificationSettings } from './sync.ts'
import { digestPreviewLines } from '../renderer/views/settings/notification-preview.ts'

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

test("a device's own override wins over the shared rules for that device only", () => {
  const at = new Date(2026, 10, 30, 12, 0)
  const configured = settings({
    quietStart: 22 * 60,
    quietEnd: 8 * 60,
    deviceRules: [
      { device: 'phone', name: 'iPhone', channel: 'off', quietStart: null, quietEnd: null, digest: '' },
      { device: 'tablet', name: 'iPad', channel: '', quietStart: 12 * 60, quietEnd: 13 * 60, digest: '' },
    ],
  })
  assert.equal(deviceRuleFor(configured, 'phone')?.channel, 'off')
  assert.equal(deviceDeliveryNow(configured, 'phone', 'b1', 'done', at), 'off')
  assert.equal(deviceDeliveryNow(configured, 'tablet', 'b1', 'done', new Date(2026, 10, 30, 12, 30)), 'quiet')
  assert.equal(deviceDeliveryNow(configured, 'tablet', 'b1', 'done', at), 'push')
  assert.equal(deviceDeliveryNow(configured, 'laptop', 'b1', 'done', at), 'push', 'no override follows the shared rules')
  // A shared rule set to Off keeps every device quiet; a device override cannot undo it.
  const silenced = settings({
    rules: [{ id: 'off', botId: 'b1', event: 'all', channel: 'off', quietStart: null, quietEnd: null, enabled: true }],
    deviceRules: [{ device: 'phone', name: 'iPhone', channel: 'push', quietStart: null, quietEnd: null, digest: '' }],
  })
  assert.equal(deviceDeliveryNow(silenced, 'phone', 'b1', 'done', at), 'off')
})

test('the summary preview names the bots and keeps the newest three lines', () => {
  const item = (botName: string, body: string, title = botName) => ({
    botId: botName.toLowerCase(), botName, kind: 'done', title, body, from: null, at: 1,
  })
  assert.deepEqual(digestPreviewLines([]), { title: '', lines: [] })
  const preview = digestPreviewLines([
    item('Builder', 'first'),
    item('Reviewer', 'second'),
    item('Builder', 'third'),
    item('Docs', 'fourth'),
  ])
  assert.equal(preview.title, '4 updates from your bots')
  assert.deepEqual(preview.lines, ['fourth', 'third', 'second'])
  const single = digestPreviewLines([item('Builder', 'done', 'Finished')])
  assert.equal(single.title, 'Builder · 1 update')
  // An empty body names the bot and its notice instead.
  assert.deepEqual(digestPreviewLines([item('Builder', '', 'Finished')]).lines, ['Builder: Finished'])
})
