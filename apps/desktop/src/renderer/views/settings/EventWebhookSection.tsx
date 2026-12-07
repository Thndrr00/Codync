import { useEffect, useMemo } from 'react'
import { Button, CardSection, Spinner, Switch, ValueRow } from '../../components/Controls'
import { HStack, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useModel } from '../../lib/observable'
import { useTr } from '../../lib/use-language'
import { useApp } from '../../store/context'
import { EventWebhookStore, type EventKind, type EventWebhook } from '../../store/event-webhook-store'
import { ErrorText, Field } from '../marketplace/pieces'

const KIND_LABELS: Record<EventKind, string> = {
  bot: 'Bot changes',
  entry: 'Chat messages',
  artifact: 'Artifacts',
  routine: 'Routine runs',
  approval: 'Approvals',
  report: 'Problem reports',
}

/** Where this computer posts signed, metadata-only events for scripts and automations. */
export function EventWebhookSection({ online }: { online: boolean }) {
  const tr = useTr()
  const app = useApp()
  const local = useModel(app.local)
  const model = useModel(useMemo(() => new EventWebhookStore(async () => {
    if (!local) throw new Error('Start this computer’s host first.')
    return local.ready()
  }), [local]))
  useEffect(() => { if (online) void model.load() }, [model, online])
  const editing = model.editing !== null
  const formOpen = editing || model.creating
  return (
    <CardSection
      title="Event webhooks"
      accessory={<Button kind="secondary" disabled={!online || model.busy} onClick={() => model.add()}>{tr('Add')}</Button>}
      footer="Each address receives only the event kinds you select, signed with its own secret. Messages, files and keys never leave this computer; read them through the local API."
    >
      {model.subscriptions.length === 0 && !formOpen ? (
        <Text size="footnote" tone="secondary">{model.loading ? tr('Loading…') : tr('No webhooks yet. Add one to post events to a script.')}</Text>
      ) : null}
      {model.subscriptions.map((subscription) => (
        <Saved key={subscription.id} subscription={subscription} model={model} online={online} />
      ))}
      <VStack gap={6} className="settings-row">
        <Text size="footnote" tone="secondary">
          {editing ? tr('Edit this webhook') : tr('New webhook')}
        </Text>
        <Field label="Webhook address" value={model.url} onChange={(url) => model.setUrl(url)} placeholder="https://example.com/codync" mono />
        <Field
          label="Signing secret"
          secret
          value={model.secret}
          onChange={(secret) => model.setSecret(secret)}
          placeholder={editing ? 'Saved. Type a new one to replace it.' : 'At least 32 characters'}
        />
        {model.kinds.map((kind) => (
          <Switch key={kind} on={model.events.has(kind)} onChange={(on) => model.toggle(kind, on)} disabled={model.busy}>
            {tr(KIND_LABELS[kind] ?? kind)}
          </Switch>
        ))}
        <HStack gap={8}>
          {formOpen ? (
            <Button kind="secondary" disabled={model.busy} onClick={() => model.cancel()}>{tr('Cancel')}</Button>
          ) : null}
          <Button disabled={!online || !model.canSave} onClick={() => void model.save()}>
            {model.busy ? <Spinner size={12} /> : null}
            {editing ? tr('Save changes') : tr('Add webhook')}
          </Button>
        </HStack>
      </VStack>
      {!online ? <Text size="footnote" tone="secondary">{tr('Host is offline')}</Text> : null}
      {model.error ? <ErrorText text={model.error} /> : null}
    </CardSection>
  )
}

/** One saved subscription: its address, its kinds, its last delivery and the actions on it. */
function Saved({ subscription, model, online }: { subscription: EventWebhook; model: EventWebhookStore; online: boolean }) {
  const tr = useTr()
  const last = subscription.lastDelivery
  const kinds = subscription.events.map((kind) => tr(KIND_LABELS[kind as EventKind] ?? kind)).join(' · ')
  return (
    <ValueRow
      label={subscription.url}
      detail={`${kinds}${last ? ` · ${tr(last.state === 'delivered' ? 'Delivered' : 'Failed')} ${new Date(last.at).toLocaleString()} · ${last.httpStatus ?? '—'}` : ''}`}
    >
      <HStack gap={8}>
        <Button kind="secondary" disabled={!online || model.busy} onClick={() => model.edit(subscription)}>{tr('Edit')}</Button>
        <Button kind="secondary" disabled={!online || model.busy} onClick={() => void model.remove(subscription.id)}>{tr('Remove')}</Button>
      </HStack>
    </ValueRow>
  )
}
