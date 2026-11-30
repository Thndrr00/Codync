import { useEffect, useMemo } from 'react'
import { Button, CardSection, Spinner, Switch, ValueRow } from '../../components/Controls'
import { HStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useModel } from '../../lib/observable'
import { useTr } from '../../lib/use-language'
import { useApp } from '../../store/context'
import { EVENT_KINDS, EventWebhookStore, type EventKind } from '../../store/event-webhook-store'
import { ErrorText, Field } from '../marketplace/pieces'

const KIND_LABELS: Record<EventKind, string> = { bot: 'Bot changes', entry: 'Chat messages', artifact: 'Artifacts' }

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
  const last = model.status?.lastDelivery
  return (
    <CardSection
      title="Event webhook"
      footer="Sends only the event kind, its id and revision, signed with your secret. Messages, files and keys never leave this computer; read them through the local API."
    >
      <Field label="Webhook address" value={model.url} onChange={(url) => model.setUrl(url)} placeholder="https://example.com/codync" mono />
      <Field
        label="Signing secret"
        secret
        value={model.secret}
        onChange={(secret) => model.setSecret(secret)}
        placeholder={model.status?.secret ? 'Saved. Type a new one to replace it.' : 'At least 32 characters'}
      />
      {EVENT_KINDS.map((kind) => (
        <Switch key={kind} on={model.events.has(kind)} onChange={(on) => model.toggle(kind, on)} disabled={model.busy}>
          {tr(KIND_LABELS[kind])}
        </Switch>
      ))}
      <ValueRow
        label="Last delivery"
        detail={last
          ? `${tr(last.state === 'delivered' ? 'Delivered' : 'Failed')} · ${new Date(last.at).toLocaleString()} · ${last.httpStatus ?? '—'}`
          : model.loading ? tr('Loading…') : tr('Nothing sent yet.')}
      >
        <HStack gap={8}>
          {model.status?.url ? (
            <Button kind="secondary" disabled={!online || model.busy} onClick={() => void model.remove()}>{tr('Remove')}</Button>
          ) : null}
          <Button disabled={!online || !model.canSave} onClick={() => void model.save()}>
            {model.busy ? <Spinner size={12} /> : null}
            {tr('Save')}
          </Button>
        </HStack>
      </ValueRow>
      {!online ? <Text size="footnote" tone="secondary">{tr('Host is offline')}</Text> : null}
      {model.error ? <ErrorText text={model.error} /> : null}
    </CardSection>
  )
}
