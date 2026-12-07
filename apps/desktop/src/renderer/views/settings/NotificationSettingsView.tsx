import { useEffect, useMemo, useState } from 'react'
import type {
  DeviceNotificationRule,
  NotificationEvent,
  NotificationRule,
  NotificationSettings,
  NotificationView,
} from '@shared/sync'
import { defaultNotificationSettings, deliveryNow, deviceDeliveryNow, deviceRuleFor } from '@shared/sync'
import { Button, CardForm, CardSection, ChoicePicker, IconButton, ValueRow } from '../../components/Controls'
import { HStack, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useTr } from '../../lib/use-language'
import { useApp } from '../../store/context'
import { TimeZonePicker } from '../routines/TimeZonePicker'
import { countLabel, digestPreviewLines } from './notification-preview'

const events: { id: NotificationEvent; label: string }[] = [
  { id: 'all', label: 'Every event' },
  { id: 'needsInput', label: 'Needs input' },
  { id: 'done', label: 'Finished' },
  { id: 'failed', label: 'Failed' },
  { id: 'paused', label: 'Paused' },
]

const channels = [
  { id: 'push', label: 'Notification' },
  { id: 'inApp', label: 'In app only' },
  { id: 'off', label: 'Off' },
] as const

const hours = Array.from({ length: 48 }, (_, index) => {
  const hour = Math.floor(index / 2)
  const minute = index % 2 === 0 ? '00' : '30'
  return { id: String(index * 30), label: `${String(hour).padStart(2, '0')}:${minute}` }
})

const timeOptions = [{ id: 'off', label: 'Off' }, ...hours]

function minutes(id: string): number | null {
  return id === 'off' ? null : Number(id)
}

function timeValue(value: number | null): string {
  return value === null ? 'off' : String(value)
}

export function NotificationSettingsView() {
  const app = useApp()
  const tr = useTr()
  const store = app.local ?? app.selectedStore
  const [view, setView] = useState<NotificationView | null>(null)
  const [settings, setSettings] = useState<NotificationSettings>(defaultNotificationSettings)
  const [loading, setLoading] = useState(true)
  const [saving, setSaving] = useState(false)
  const [error, setError] = useState<string | null>(null)

  useEffect(() => {
    if (!store) return
    let live = true
    setLoading(true)
    void store.notificationView().then((answer) => {
      if (!live) return
      setLoading(false)
      if (!answer) {
        setError(tr('Notifications need a connection to this computer.'))
        return
      }
      setView(answer)
      setSettings(answer.settings)
    })
    return () => {
      live = false
    }
  }, [store, tr])

  if (!store) {
    return (
      <CardForm>
        <CardSection title="Notifications" footer="This computer's host isn't running.">
          <Text tone="secondary">{tr('Open this computer to edit its notification rules.')}</Text>
        </CardSection>
      </CardForm>
    )
  }

  const bots = [...store.bots.values()].filter((bot) => !bot.hidden)
  const update = (change: Partial<NotificationSettings>) => setSettings((current) => ({ ...current, ...change }))
  const updateRule = (id: string, change: Partial<NotificationRule>) =>
    update({ rules: settings.rules.map((rule) => (rule.id === id ? { ...rule, ...change } : rule)) })
  const devices = useMemo(() => view?.devices ?? [], [view])
  const updateDeviceRule = (device: string, change: Partial<DeviceNotificationRule>) => {
    const existing = deviceRuleFor(settings, device) ?? { device, name: devices.find((d) => d.key === device)?.name ?? device, channel: '', quietStart: null, quietEnd: null, digest: '' }
    const next = { ...existing, ...change }
    update({ deviceRules: [...settings.deviceRules.filter((rule) => rule.device !== device), next] })
    void store?.setDeviceNotificationRule(next).then((answer) => {
      if (!answer) return
      setView(answer)
      setSettings(answer.settings)
    })
  }
  const clearDeviceRule = (device: string) => {
    update({ deviceRules: settings.deviceRules.filter((rule) => rule.device !== device) })
    void store?.clearDeviceNotificationRule(device).then((answer) => {
      if (!answer) return
      setView(answer)
      setSettings(answer.settings)
    })
  }
  const preview = digestPreviewLines(view?.pending ?? [])
  const addRule = () =>
    update({
      rules: [
        ...settings.rules,
        {
          id: crypto.randomUUID(),
          botId: bots[0]?.id ?? null,
          event: 'all',
          channel: 'push',
          quietStart: null,
          quietEnd: null,
          enabled: true,
        },
      ],
    })
  const save = async () => {
    setSaving(true)
    setError(null)
    const answer = await store.saveNotificationSettings(settings)
    setSaving(false)
    if (!answer) {
      setError(tr("Couldn't save the notification rules. Check the connection and try again."))
      return
    }
    setView(answer)
    setSettings(answer.settings)
  }
  /** Sends the held alerts now; the host replaces the summary with an individual one. */
  const sendDigest = async () => {
    setSaving(true)
    setError(null)
    const sent = await store.sendNotificationDigest()
    setSaving(false)
    if (!sent) {
      setError(tr("Couldn't send the summary. Check the connection and try again."))
      return
    }
    // The sent alerts leave the pending list; the view reloads it.
    const refreshed = await store.notificationView()
    if (refreshed) {
      setView(refreshed)
      setSettings(refreshed.settings)
    }
  }

  return (
    <CardForm>
      <CardSection
        title="Quiet hours"
        footer="Held alerts arrive together when the window ends. A daily summary replaces individual notifications instead."
      >
        <ValueRow label="Time zone">
          <TimeZonePicker zone={settings.timezone || Intl.DateTimeFormat().resolvedOptions().timeZone} onChange={(zone) => update({ timezone: zone })} />
        </ValueRow>
        <ValueRow label="Quiet from">
          <ChoicePicker selection={timeValue(settings.quietStart)} options={timeOptions} onChange={(id) => update({ quietStart: minutes(id) })} />
        </ValueRow>
        <ValueRow label="Quiet until">
          <ChoicePicker selection={timeValue(settings.quietEnd)} options={timeOptions} onChange={(id) => update({ quietEnd: minutes(id) })} />
        </ValueRow>
        <ValueRow label="Summary" detail={view ? `${countLabel(view.pending.length)} ${tr('waiting')}` : undefined}>
          <ChoicePicker
            selection={settings.digest}
            options={[
              { id: 'off', label: 'Individual alerts' },
              { id: 'daily', label: 'One daily summary' },
            ]}
            onChange={(id) => update({ digest: id as NotificationSettings['digest'] })}
          />
        </ValueRow>
        {settings.digest === 'daily' ? (
          <ValueRow label="Summary at">
            <ChoicePicker
              selection={String(settings.digestHour)}
              options={Array.from({ length: 24 }, (_, hour) => ({ id: String(hour), label: `${String(hour).padStart(2, '0')}:00` }))}
              onChange={(id) => update({ digestHour: Number(id) })}
            />
          </ValueRow>
        ) : null}
      </CardSection>

      {settings.digest === 'daily' ? (
        <CardSection title="Next summary" footer="What the next summary will send, exactly as the host builds it. The text arrives sealed and follows your notification previews.">
          {preview.lines.length === 0 ? (
            <Text tone="secondary">{tr('Nothing is waiting for the next summary.')}</Text>
          ) : (
            <VStack gap={6}>
              <Text weight="semibold">{preview.title}</Text>
              {preview.lines.map((line, index) => (
                <Text key={index} size="callout">{line}</Text>
              ))}
              <HStack gap={8}>
                <Button kind="secondary" onClick={() => void sendDigest()}>{tr('Send it now')}</Button>
              </HStack>
            </VStack>
          )}
        </CardSection>
      ) : null}

      <CardSection
        title="Per device"
        footer="Each device can keep its own channel, quiet window and summary. They win over the shared rules for that device only; a rule set to Off still keeps every device quiet."
      >
        {devices.length === 0 ? <Text tone="secondary">{tr('No device has registered for alerts yet.')}</Text> : null}
        {devices.map((device) => {
          const rule = deviceRuleFor(settings, device.key)
          return (
            <VStack key={device.key} gap={8} className="settings-card">
              <HStack gap={8} justify="space-between">
                <Text weight="semibold">{device.name}</Text>
                {rule ? <IconButton title={tr('Follow the shared rules')} icon="arrow.uturn.backward" onClick={() => clearDeviceRule(device.key)} /> : null}
              </HStack>
              <HStack gap={8}>
                <ChoicePicker
                  selection={rule?.channel ?? ''}
                  options={[
                    { id: '', label: 'Shared' },
                    { id: 'push', label: 'Notification' },
                    { id: 'inApp', label: 'In app only' },
                    { id: 'off', label: 'Off' },
                  ]}
                  onChange={(id) => updateDeviceRule(device.key, { channel: id as DeviceNotificationRule['channel'] })}
                />
                <ChoicePicker
                  selection={rule?.digest ?? ''}
                  options={[
                    { id: '', label: 'Shared summary' },
                    { id: 'off', label: 'No summary' },
                    { id: 'daily', label: 'One daily summary' },
                  ]}
                  onChange={(id) => updateDeviceRule(device.key, { digest: id as DeviceNotificationRule['digest'] })}
                />
              </HStack>
              <HStack gap={8}>
                <ChoicePicker selection={timeValue(rule?.quietStart ?? null)} options={timeOptions} onChange={(id) => updateDeviceRule(device.key, { quietStart: minutes(id) })} />
                <ChoicePicker selection={timeValue(rule?.quietEnd ?? null)} options={timeOptions} onChange={(id) => updateDeviceRule(device.key, { quietEnd: minutes(id) })} />
              </HStack>
              <Text size="caption" tone="secondary">
                {tr('Now')}: {tr(deviceDeliveryNow(settings, device.key, bots[0]?.id ?? '', 'done'))}
              </Text>
            </VStack>
          )
        })}
      </CardSection>

      <CardSection
        title="Rules"
        footer="The most specific rule wins: one bot and event, then one bot, then one event, then every alert. A rule's own window replaces the quiet hours above."
      >
        {settings.rules.length === 0 ? <Text tone="secondary">{tr('Every bot uses the quiet hours above.')}</Text> : null}
        {settings.rules.map((rule) => (
          <VStack key={rule.id} gap={8} className="settings-card">
            <HStack gap={8} justify="space-between">
              <ChoicePicker
                selection={rule.botId ?? 'all'}
                options={[{ id: 'all', label: tr('All bots') }, ...bots.map((bot) => ({ id: bot.id, label: bot.name }))]}
                onChange={(id) => updateRule(rule.id, { botId: id === 'all' ? null : id })}
              />
              <IconButton title={tr('Remove rule')} icon="trash" onClick={() => update({ rules: settings.rules.filter((saved) => saved.id !== rule.id) })} />
            </HStack>
            <HStack gap={8}>
              <ChoicePicker selection={rule.event} options={events} onChange={(id) => updateRule(rule.id, { event: id as NotificationEvent })} />
              <ChoicePicker selection={rule.channel} options={channels.map((channel) => ({ ...channel }))} onChange={(id) => updateRule(rule.id, { channel: id as NotificationRule['channel'] })} />
            </HStack>
            <HStack gap={8}>
              <ChoicePicker selection={timeValue(rule.quietStart)} options={timeOptions} onChange={(id) => updateRule(rule.id, { quietStart: minutes(id) })} />
              <ChoicePicker selection={timeValue(rule.quietEnd)} options={timeOptions} onChange={(id) => updateRule(rule.id, { quietEnd: minutes(id) })} />
            </HStack>
            <Text size="caption" tone="secondary">
              {tr('Now')}: {tr(deliveryNow(settings, rule.botId ?? bots[0]?.id ?? '', rule.event))}
            </Text>
          </VStack>
        ))}
        <Button kind="secondary" onClick={addRule} disabled={bots.length === 0}>
          {tr('Add rule')}
        </Button>
      </CardSection>

      <HStack gap={8}>
        <Button kind="primary" onClick={() => void save()} disabled={saving || loading}>
          {saving ? tr('Saving…') : tr('Save')}
        </Button>
        {error ? <Text size="caption" tone="secondary">{error}</Text> : null}
      </HStack>
    </CardForm>
  )
}
