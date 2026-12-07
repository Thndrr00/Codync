import { useEffect, useState } from 'react'
import type {
  AcpAdapterOverview,
  ConnectorHealthOverview,
  CredentialAudit,
  CredentialReference,
  CredentialVault,
  PluginReview,
  PluginReviewQueue,
  PluginReviewSummary,
} from '@shared/extension-health'
import { Button, CardForm, CardSection, Spinner, ValueRow } from '../../components/Controls'
import { Sheet, SheetFrame } from '../../components/Overlay'
import { HStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useTr } from '../../lib/use-language'
import { StoreContext, useApp, useStore } from '../../store/context'
import { Field } from '../marketplace/pieces'
import { errorText, thisMac } from './parts'

/** Extension health: connector tests, vault references, the plugin review queue and ACP adapters. */
export function ExtensionsHealthView() {
  const app = useApp()
  const store = app.local
  const tr = useTr()
  if (!store) {
    return (
      <CardForm>
        <Text tone="secondary">{tr(`Extension health is kept by ${thisMac}'s host, which isn't running.`)}</Text>
      </CardForm>
    )
  }
  return (
    <StoreContext.Provider value={store}>
      <ExtensionsHealthBody />
    </StoreContext.Provider>
  )
}

function ExtensionsHealthBody() {
  const store = useStore()
  const tr = useTr()
  const [connectors, setConnectors] = useState<ConnectorHealthOverview | null>(null)
  const [vault, setVault] = useState<CredentialVault | null>(null)
  const [audit, setAudit] = useState<CredentialAudit['lines']>([])
  const [queue, setQueue] = useState<PluginReviewQueue | null>(null)
  const [adapters, setAdapters] = useState<AcpAdapterOverview | null>(null)
  const [loading, setLoading] = useState(true)
  const [busy, setBusy] = useState<string | null>(null)
  const [error, setError] = useState<string | null>(null)
  const [unavailable, setUnavailable] = useState<string[]>([])
  const [rotating, setRotating] = useState<CredentialReference | null>(null)
  const [reviewing, setReviewing] = useState<PluginReviewSummary | null>(null)

  const load = async () => {
    setError(null)
    const client = await store.ready().catch((e) => {
      setError(errorText(e))
      setLoading(false)
      return null
    })
    if (!client) return
    const missing: string[] = []
    try { setConnectors(await client.call<ConnectorHealthOverview>('connectorHealth', {}, 60_000)) } catch { missing.push(tr('Connectors')) }
    try { setVault(await client.call<CredentialVault>('credentialVault', {}, 60_000)) } catch { missing.push(tr('Credentials')) }
    try { setQueue(await client.call<PluginReviewQueue>('pluginReviewQueue', {}, 60_000)) } catch { missing.push(tr('Plugin review')) }
    try { setAdapters(await client.call<AcpAdapterOverview>('acpAdapters', {}, 60_000)) } catch { missing.push(tr('Agent adapters')) }
    try { setAudit((await client.call<CredentialAudit>('credentialAudit', {}, 60_000)).lines) } catch { /* an older host has no credential log */ }
    setUnavailable(missing)
    if (missing.length === 4) setError(tr('Update Codync on this computer to see its extension health.'))
    setLoading(false)
  }

  useEffect(() => {
    void load()
  }, [])

  const act = (key: string, work: () => Promise<unknown>) => {
    setBusy(key)
    setError(null)
    void work()
      .then(() => load())
      .catch((e) => setError(errorText(e)))
      .finally(() => setBusy(null))
  }

  if (loading) {
    return (
      <CardForm>
        <CardSection>
          <HStack gap={8}>
            <Spinner size={14} />
            <Text tone="secondary">{tr("Checking this computer's extensions…")}</Text>
          </HStack>
        </CardSection>
      </CardForm>
    )
  }

  return (
    <CardForm>
      {error ? (
        <CardSection footer={error}>
          <Text tone="secondary">{tr("Some checks didn't finish.")}</Text>
        </CardSection>
      ) : unavailable.length > 0 ? (
        <CardSection footer={tr('Update Codync on this computer to see this panel.')}>
          <Text tone="secondary">{tr('Not available:')} {unavailable.join(', ')}</Text>
        </CardSection>
      ) : null}

      {connectors ? (
        connectors.items.length === 0 ? (
          <CardSection title="Connectors" footer="Install an MCP server from Extensions to see its health here.">
            <Text tone="secondary">{tr('No connectors are installed.')}</Text>
          </CardSection>
        ) : (
          connectors.items.map((connector) => (
            <CardSection
              key={connector.id}
              title={connector.name}
              footer={connector.lastFailure ? `${connector.lastFailure.kind}: ${connector.lastFailure.message}` : undefined}
            >
              <ValueRow label="State" detail={connector.enabled ? tr('On') : tr('Off')} />
              <ValueRow label="Sign-in" detail={authLabel(connector.auth, tr)} />
              <ValueRow label="Tools" detail={String(connector.toolCount)} />
              {connector.bots.length > 0 ? <ValueRow label="Used by" detail={connector.bots.map((bot) => bot.name).join(', ')} /> : null}
              {connector.lastTest?.at ? (
                <ValueRow label="Last test" detail={`${connector.lastTest.ok ? tr('Passed') : tr('Failed')} · ${dateText(connector.lastTest.at)}`} />
              ) : null}
              {connector.tools.length > 0 ? (
                <Text size="caption" tone="secondary">{connector.tools.slice(0, 8).map((tool) => `${tool.tool} (${tool.mode})`).join(' · ')}</Text>
              ) : null}
              <HStack gap={6} wrap>
                <Button
                  kind="secondary"
                  disabled={busy !== null}
                  ariaLabel={`Test ${connector.name}`}
                  onClick={() => act(`test-${connector.id}`, () => store.ready().then((client) => client.call('connectorTest', { id: connector.id }, 120_000)))}
                >
                  {tr('Test')}
                </Button>
                <Button
                  kind="secondary"
                  disabled={busy !== null}
                  ariaLabel={`${connector.enabled ? tr('Disable') : tr('Enable')} ${connector.name}`}
                  onClick={() => act(`toggle-${connector.id}`, () => store.ready().then((client) => client.call('setConnectorEnabled', { id: connector.id, enabled: !connector.enabled }, 60_000)))}
                >
                  {connector.enabled ? tr('Disable') : tr('Enable')}
                </Button>
                <Button
                  kind="secondary"
                  disabled={busy !== null}
                  ariaLabel={`Reinstall ${connector.name}`}
                  onClick={() => act(`reinstall-${connector.id}`, () => store.ready().then((client) => client.call('reinstallConnector', { id: connector.id }, 180_000)))}
                >
                  {tr('Reinstall')}
                </Button>
              </HStack>
              {busy?.endsWith(connector.id) ? <Spinner size={12} /> : null}
            </CardSection>
          ))
        )
      ) : null}

      {vault ? (
        <CardSection title="Credentials" footer="References only. Values stay encrypted on the computer; replace a connector's value where the connector uses it.">
          {vault.items.length === 0 ? <Text tone="secondary">{tr('No saved credentials yet.')}</Text> : null}
          {vault.items.map((item) => (
            <HStack key={item.id} gap={10}>
              <div style={{ flex: 1, minWidth: 0 }}>
                <Text truncate>{item.label}</Text>
                <Text size="caption" tone="secondary" truncate>
                  {item.serviceName}
                  {item.updatedAt ? ` · ${dateText(item.updatedAt)}` : ''}
                  {item.fingerprint ? ` · ${item.fingerprint}` : ''}
                </Text>
              </div>
              <HStack gap={6}>
                <Button
                  kind="secondary"
                  disabled={busy !== null || !item.testable}
                  ariaLabel={`Test ${item.label}`}
                  onClick={() => act(`cred-${item.id}`, () => store.ready().then((client) => client.call('credentialTest', { id: item.id }, 120_000)))}
                >
                  {tr('Test')}
                </Button>
                <Button
                  kind="secondary"
                  disabled={busy !== null || !item.rotatable}
                  ariaLabel={`Rotate ${item.label}`}
                  onClick={() => {
                    if (item.requiresValue) setRotating(item)
                    else act(`rotate-${item.id}`, () => store.ready().then((client) => client.call('credentialRotate', { id: item.id }, 120_000)))
                  }}
                >
                  {tr('Rotate')}
                </Button>
              </HStack>
            </HStack>
          ))}
          {audit.length > 0 ? (
            <>
              <Text size="caption" tone="secondary">{tr('Recent credential activity')}</Text>
              {audit.slice(0, 6).map((line, index) => (
                <Text key={`${line.at}-${index}`} size="caption" tone="secondary">
                  {line.action} · {line.detail} · {dateText(line.at)}
                </Text>
              ))}
            </>
          ) : null}
        </CardSection>
      ) : null}

      {queue ? (
        <CardSection title="Plugin review" footer="A plugin installs nothing until you approve it; approving installs the files and permissions shown in its review.">
          {queue.items.length === 0 ? <Text tone="secondary">{tr('No plugin waits for review.')}</Text> : null}
          {queue.items.map((item) => (
            <HStack key={`${item.id}@${item.version}`} gap={10}>
              <div style={{ flex: 1, minWidth: 0 }}>
                <Text truncate>{item.title}</Text>
                <Text size="caption" tone="secondary" truncate>
                  {item.kind} · {item.version} · {item.fileCount} files · {item.permissions.actions.join(' ')}
                </Text>
              </div>
              <Button kind="secondary" ariaLabel={`Review ${item.title}`} onClick={() => setReviewing(item)}>
                {tr('Review')}
              </Button>
            </HStack>
          ))}
        </CardSection>
      ) : null}

      {adapters ? (
        <CardSection title="Agent adapters" footer={`Workarounds last checked ${adapters.checked}. The table lives at ${adapters.workaroundsPath}.`}>
          {adapters.adapters.map((adapter) => (
            <div key={adapter.id} style={{ display: 'flex', flexDirection: 'column', gap: 6, padding: '8px 0' }}>
              <HStack gap={8}>
                <Text grow truncate>{adapter.name}</Text>
                <Text size="caption" tone="secondary">{adapter.health.message}</Text>
              </HStack>
              <Text size="caption" tone="secondary">
                {adapter.version ?? tr('Version unknown')} · {adapter.workarounds.length} workarounds · {adapter.upstreamIssues.length} upstream issues
              </Text>
              {adapter.workarounds.map((row, index) => (
                <div key={`${adapter.id}-${index}`} style={{ paddingLeft: 12 }}>
                  <Text size="caption">{row.defect}</Text>
                  <Text size="caption" tone="secondary">{row.patch}</Text>
                  <Text size="caption" tone="tertiary">{row.dropWhen}</Text>
                  {row.upstream ? (
                    row.upstream.startsWith('http') ? (
                      <button className="plain-row-button" onClick={() => window.codync.app.openExternal(row.upstream)}>
                        <Text size="caption" tone="accent">{row.upstream}</Text>
                      </button>
                    ) : (
                      <Text size="caption" tone="secondary">{row.upstream}</Text>
                    )
                  ) : null}
                </div>
              ))}
              {adapter.failures.map((failure, index) => (
                <Text key={`${failure.botId}-${index}`} size="caption" tone="danger">
                  {failure.botName} · {dateText(failure.at)} · {failure.text}
                </Text>
              ))}
            </div>
          ))}
        </CardSection>
      ) : null}

      <Sheet open={rotating !== null} onClose={() => setRotating(null)} width={460} height={320}>
        {rotating ? <RotateCredential item={rotating} onClose={() => setRotating(null)} onSaved={() => void load()} /> : null}
      </Sheet>
      <Sheet open={reviewing !== null} onClose={() => setReviewing(null)} width={560} height={620}>
        {reviewing ? <PluginReviewSheet item={reviewing} onClose={() => setReviewing(null)} onChanged={() => void load()} /> : null}
      </Sheet>
    </CardForm>
  )
}

function RotateCredential({ item, onClose, onSaved }: { item: CredentialReference; onClose: () => void; onSaved: () => void }) {
  const store = useStore()
  const tr = useTr()
  const [value, setValue] = useState('')
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState<string | null>(null)
  return (
    <SheetFrame
      title={tr('Rotate {name}').replace('{name}', item.label)}
      subtitle="Paste the provider's new value. It is stored encrypted on the computer and is never shown again."
      icon="key"
      onClose={onClose}
    >
      <CardSection>
        <Field value={value} onChange={setValue} placeholder="New value" secret label="New value" autofocus />
        <HStack gap={6}>
          <Button
            disabled={busy || !value.trim()}
            onClick={() => {
              setBusy(true)
              setError(null)
              void store
                .ready()
                .then((client) => client.call('credentialRotate', { id: item.id, value }, 120_000))
                .then(() => {
                  setValue('')
                  onSaved()
                  onClose()
                })
                .catch((e) => setError(errorText(e)))
                .finally(() => setBusy(false))
            }}
          >
            {busy ? tr('Saving…') : tr('Save new value')}
          </Button>
          <Button kind="secondary" onClick={onClose}>{tr('Cancel')}</Button>
        </HStack>
        {error ? <Text size="footnote" tone="danger">{error}</Text> : null}
      </CardSection>
    </SheetFrame>
  )
}

function PluginReviewSheet({ item, onClose, onChanged }: { item: PluginReviewSummary; onClose: () => void; onChanged: () => void }) {
  const store = useStore()
  const tr = useTr()
  const [review, setReview] = useState<PluginReview | null>(null)
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState<string | null>(null)

  useEffect(() => {
    void store
      .ready()
      .then((client) => client.call<PluginReview>('pluginReview', { id: item.id, version: item.version }, 60_000))
      .then(setReview)
      .catch((e) => setError(errorText(e)))
  }, [item.id, item.version, store])

  const change = (method: 'approvePlugin' | 'revokePlugin') => {
    setBusy(true)
    setError(null)
    void store
      .ready()
      .then((client) => client.call(method, { id: item.id, version: item.version }, 120_000))
      .then(() => {
        onChanged()
        onClose()
      })
      .catch((e) => setError(errorText(e)))
      .finally(() => setBusy(false))
  }

  return (
    <SheetFrame title={item.title} subtitle={`${item.kind} · ${item.version}`} icon="puzzlepiece" onClose={onClose}>
      {review ? (
        <>
          <CardSection title="Permissions" footer={review.permissions.files}>
            {review.permissions.actions.map((action) => <Text key={action} size="caption">• {action}</Text>)}
            <Text size="caption" tone="secondary">{review.permissions.capabilities.join(' · ')}</Text>
          </CardSection>
          <CardSection title="Files" footer={`${review.files.length} files, read only. Nothing in a plugin is executed.`}>
            {review.files.slice(0, 30).map((file) => (
              <Text key={file.path} size="caption">{file.path} · {file.size} bytes</Text>
            ))}
            {review.files.length > 30 ? <Text size="caption" tone="secondary">{tr('And more files.')}</Text> : null}
          </CardSection>
          {review.diff ? (
            <CardSection title={`Changes since ${review.diffFrom ?? tr('the previous version')}`}>
              {review.diff.files ? (
                <Text size="caption" tone="secondary">+ {review.diff.files.added.length} · ~ {review.diff.files.changed.length} · − {review.diff.files.removed.length}</Text>
              ) : null}
              {review.diff.manifest?.capabilitiesAdded.map((capability) => (
                <Text key={capability} size="caption" tone="danger">New permission: {capability}</Text>
              ))}
              {review.diff.manifest?.capabilitiesRemoved.map((capability) => (
                <Text key={capability} size="caption">Removed permission: {capability}</Text>
              ))}
            </CardSection>
          ) : null}
          <HStack gap={6}>
            <Button disabled={busy || review.approved} hint="Installs the files and permissions shown above." data-autofocus onClick={() => change('approvePlugin')}>
              {tr('Approve')}
            </Button>
            <Button kind="secondary" disabled={busy} hint="Withdraws this plugin's approval." onClick={() => change('revokePlugin')}>
              {tr('Revoke')}
            </Button>
            <Button kind="secondary" onClick={onClose}>{tr('Close')}</Button>
          </HStack>
        </>
      ) : error ? (
        <CardSection footer={error}><Text tone="secondary">{tr("The review isn't available.")}</Text></CardSection>
      ) : (
        <CardSection><HStack gap={8}><Spinner size={13} /><Text tone="secondary">{tr('Reading the plugin…')}</Text></HStack></CardSection>
      )}
      {error && review ? <Text size="footnote" tone="danger">{error}</Text> : null}
    </SheetFrame>
  )
}

function authLabel(auth: string, tr: (text: string) => string): string {
  if (auth === 'signedIn') return tr('Signed in')
  if (auth === 'signedOut') return tr('Needs sign-in')
  return tr('No sign-in')
}

function dateText(milliseconds: number): string {
  return new Date(milliseconds).toLocaleString()
}
