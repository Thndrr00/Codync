import { useEffect, useState } from 'react'
import type {
  AcpAdapterOverview,
  ConnectorHealthOverview,
  ConnectorTestAll,
  CredentialAudit,
  CredentialReference,
  CredentialVault,
  PluginFilePair,
  PluginReview,
  PluginReviewQueue,
  PluginReviewSummary,
  PluginRisk,
} from '@shared/extension-health'
import { Button, CardForm, CardSection, Pill, Spinner, ValueRow } from '../../components/Controls'
import { Sheet, SheetFrame } from '../../components/Overlay'
import { HStack, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useTr } from '../../lib/use-language'
import { StoreContext, useApp, useStore } from '../../store/context'
import { Field } from '../marketplace/pieces'
import { errorText, thisMac } from './parts'
import './extension-health.css'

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
  const [note, setNote] = useState<string | null>(null)
  const [unavailable, setUnavailable] = useState<string[]>([])
  const [rotating, setRotating] = useState<CredentialReference | null>(null)
  const [expiry, setExpiry] = useState<CredentialReference | null>(null)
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

  const act = (key: string, work: () => Promise<unknown>, after?: (answer: unknown) => void) => {
    setBusy(key)
    setError(null)
    setNote(null)
    void work()
      .then((answer) => {
        after?.(answer)
        return load()
      })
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

      {note ? <Text size="caption" tone="secondary" className="fade-in">{note}</Text> : null}

      {connectors ? (
        connectors.items.length === 0 ? (
          <CardSection title="Connectors" footer="Install an MCP server from Extensions to see its health here.">
            <Text tone="secondary">{tr('No connectors are installed.')}</Text>
          </CardSection>
        ) : (
          <>
            <CardSection footer="Each connector is tested in turn; a failure is retried twice before it counts, so a slow server doesn't read as broken.">
              <HStack gap={8} align="center">
                <Text grow>
                  {tr('{count} connectors installed').replace('{count}', String(connectors.items.length))}
                </Text>
                <Button
                  disabled={busy !== null}
                  onClick={() =>
                    act('test-all', () => store.ready().then((client) => client.call<ConnectorTestAll>('connectorTestAll', {}, 10 * 60_000)), (answer) => {
                      const result = answer as ConnectorTestAll
                      setNote(
                        result.failed === 0
                          ? tr('Every connector answered.')
                          : tr('{passed} passed · {failed} failed').replace('{passed}', String(result.passed)).replace('{failed}', String(result.failed)),
                      )
                    })
                  }
                >
                  {busy === 'test-all' ? tr('Testing all…') : tr('Test all')}
                </Button>
              </HStack>
              {busy === 'test-all' ? <Spinner size={12} /> : null}
            </CardSection>
            {connectors.items.map((connector) => (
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
                  <ValueRow
                    label="Last test"
                    detail={`${connector.lastTest.ok ? tr('Passed') : tr('Failed')} · ${dateText(connector.lastTest.at)}${
                      (connector.lastTest.attempts ?? 1) > 1 ? ` · ${tr('tries')} ${connector.lastTest.attempts}` : ''
                    }`}
                  />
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
            ))}
          </>
        )
      ) : null}

      {vault ? (
        <CardSection
          title="Credentials"
          footer="References only. Values stay encrypted on the computer; replace a connector's value where the connector uses it. An expiry is a reminder: it changes nothing about the value."
        >
          {vault.due && vault.due > 0 ? (
            <HStack gap={8} align="center">
              <Pill className="health-risk high">{tr('{count} due').replace('{count}', String(vault.due))}</Pill>
              <Text size="caption" tone="secondary">{tr('Expired or expiring in the next {days} days.').replace('{days}', String(vault.soonDays ?? 14))}</Text>
            </HStack>
          ) : null}
          {vault.items.length === 0 ? <Text tone="secondary">{tr('No saved credentials yet.')}</Text> : null}
          {vault.items.map((item) => (
            <HStack key={item.id} gap={10}>
              <div style={{ flex: 1, minWidth: 0 }}>
                <Text truncate>{item.label}</Text>
                <Text size="caption" tone="secondary" truncate>
                  {item.serviceName}
                  {item.updatedAt ? ` · ${dateText(item.updatedAt)}` : ''}
                  {item.fingerprint ? ` · ${item.fingerprint}` : ''}
                  {item.expiry ? ` · ${expiryLine(item.expiry.state, item.expiry.daysLeft)}` : ''}
                </Text>
                {item.expiry?.note ? <Text size="caption" tone="tertiary" truncate>{item.expiry.note}</Text> : null}
              </div>
              <HStack gap={6}>
                {item.expiry && item.expiry.state !== 'fine' ? (
                  <Pill className={`health-risk ${item.expiry.state === 'expired' ? 'high' : 'medium'}`}>
                    {item.expiry.state === 'expired' ? tr('Expired') : tr('Soon')}
                  </Pill>
                ) : null}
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
                <Button kind="secondary" disabled={busy !== null} onClick={() => setExpiry(item)}>
                  {tr('Expiry…')}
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
                <HStack gap={6} align="center">
                  {item.risk ? <RiskBadge risk={item.risk} /> : null}
                  <Text truncate>{item.title}</Text>
                </HStack>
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
        <CardSection
          title="Agent adapters"
          footer={`Workarounds last checked ${adapters.checked}. The table lives at ${adapters.workaroundsPath}.`}
          accessory={
            <Button
              kind="secondary"
              disabled={busy !== null}
              onClick={() =>
                act('refresh-adapters', () => store.ready().then((client) => client.call<AcpAdapterOverview>('acpAdapters', { refresh: true }, 60_000)), () => {
                  setNote(tr("Adapters were re-detected and the ACP registry fetched."))
                })
              }
            >
              {busy === 'refresh-adapters' ? tr('Refreshing…') : tr('Refresh')}
            </Button>
          }
        >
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
                  {(row.links ?? []).length > 0 ? (
                    (row.links ?? []).map((link) => (
                      <button key={link} className="plain-row-button" onClick={() => void window.codync.app.openExternal(link)}>
                        <Text size="caption" tone="accent">{link}</Text>
                      </button>
                    ))
                  ) : row.upstream ? (
                    <Text size="caption" tone="secondary">{row.upstream}</Text>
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
      <Sheet open={expiry !== null} onClose={() => setExpiry(null)} width={460} height={360}>
        {expiry ? <ExpiryCredential item={expiry} onClose={() => setExpiry(null)} onSaved={() => void load()} /> : null}
      </Sheet>
      <Sheet open={reviewing !== null} onClose={() => setReviewing(null)} width={720} height={660}>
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

/** The date a credential stops working, at noon that day; an empty date clears it. */
function ExpiryCredential({ item, onClose, onSaved }: { item: CredentialReference; onClose: () => void; onSaved: () => void }) {
  const store = useStore()
  const tr = useTr()
  const [date, setDate] = useState(item.expiry ? isoDay(item.expiry.expiresAt) : '')
  const [note, setNote] = useState(item.expiry?.note ?? '')
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const save = (cleared: boolean) => {
    setBusy(true)
    setError(null)
    const expiresAt = cleared || !date ? null : dayMs(date)
    if (!cleared && date && expiresAt === null) {
      setError(tr('Pick a date, like 2027-03-31.'))
      setBusy(false)
      return
    }
    void store
      .ready()
      .then((client) => client.call('credentialSetExpiry', { id: item.id, expiresAt, note }, 60_000))
      .then(() => {
        onSaved()
        onClose()
      })
      .catch((e) => setError(errorText(e)))
      .finally(() => setBusy(false))
  }
  return (
    <CardForm>
      <CardSection title={`${item.label} expiry`} footer="Codync reminds you once a day from fourteen days before the date, in the credential activity list. The value is not changed.">
        <Field value={date} onChange={setDate} placeholder="2027-03-31" label="Expiry date" />
        <Field value={note} onChange={setNote} placeholder="Renews with the team plan" label="Note" />
        <HStack gap={6}>
          <Button disabled={busy} onClick={() => save(false)}>{busy ? tr('Saving…') : tr('Save expiry')}</Button>
          <Button kind="secondary" disabled={busy || !item.expiry} onClick={() => save(true)}>{tr('Clear')}</Button>
          <Button kind="secondary" onClick={onClose}>{tr('Cancel')}</Button>
        </HStack>
        {error ? <Text size="footnote" tone="danger">{error}</Text> : null}
      </CardSection>
    </CardForm>
  )
}

function PluginReviewSheet({ item, onClose, onChanged }: { item: PluginReviewSummary; onClose: () => void; onChanged: () => void }) {
  const store = useStore()
  const tr = useTr()
  const [review, setReview] = useState<PluginReview | null>(null)
  const [pair, setPair] = useState<PluginFilePair | null>(null)
  const [pairing, setPairing] = useState<string | null>(null)
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState<string | null>(null)

  useEffect(() => {
    void store
      .ready()
      .then((client) => client.call<PluginReview>('pluginReview', { id: item.id, version: item.version }, 60_000))
      .then(setReview)
      .catch((e) => setError(errorText(e)))
  }, [item.id, item.version, store])

  const openPair = (path: string) => {
    setPairing(path)
    setError(null)
    void store
      .ready()
      .then((client) =>
        client.call<PluginFilePair>('pluginFilePair', { id: item.id, version: item.version, path, from: null, to: item.version }, 60_000),
      )
      .then(setPair)
      .catch((e) => setError(errorText(e)))
      .finally(() => setPairing(null))
  }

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
          <CardSection title="Permissions" footer={review.permissions.files} accessory={review.risk ? <RiskBadge risk={review.risk} /> : null}>
            {review.permissions.actions.map((action) => <Text key={action} size="caption">• {action}</Text>)}
            <Text size="caption" tone="secondary">{review.permissions.capabilities.join(' · ')}</Text>
            {review.risk?.reasons.map((reason) => <Text key={reason} size="caption" tone="secondary">• {reason}</Text>)}
          </CardSection>
          <CardSection title="Files" footer={`${review.files.length} files, read only. Nothing in a plugin is executed. Select a changed file to see both versions side by side.`}>
            {review.files.slice(0, 30).map((file) => (
              <button key={file.path} className="plain-row-button" onClick={() => openPair(file.path)}>
                <Text size="caption">{file.path} · {file.size} bytes</Text>
                {pairing === file.path ? <Spinner size={11} /> : null}
              </button>
            ))}
            {review.files.length > 30 ? <Text size="caption" tone="secondary">{tr('And more files.')}</Text> : null}
          </CardSection>
          {pair ? <SideBySide pair={pair} /> : null}
          {review.diff ? (
            <CardSection title={`Changes since ${review.diffFrom ?? tr('the previous version')}`}>
              {review.diff.files ? (
                <Text size="caption" tone="secondary">+ {review.diff.files.added.length} · ~ {review.diff.files.changed.length} · − {review.diff.files.removed.length}</Text>
              ) : null}
              {review.diff.risk && review.diff.risk.from.level !== review.diff.risk.to.level ? (
                <HStack gap={6} align="center">
                  <Text size="caption" tone="secondary">{tr('Risk')}</Text>
                  <RiskBadge risk={review.diff.risk.from} />
                  <Text size="caption" tone="secondary">→</Text>
                  <RiskBadge risk={review.diff.risk.to} />
                </HStack>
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

/** The same file in two versions, one beside the other; an added or removed file shows an empty side. */
function SideBySide({ pair }: { pair: PluginFilePair }) {
  const tr = useTr()
  return (
    <CardSection
      title={`${pair.path} · ${pair.from ?? tr('previous')} → ${pair.to}`}
      footer="The left side is the earlier version; the right side is what you would approve."
    >
      <div className="health-pair">
        <PairSide side={pair.left} label={pair.from ?? tr('Not in this version')} />
        <PairSide side={pair.right} label={pair.to} />
      </div>
    </CardSection>
  )
}

function PairSide({ side, label }: { side: PluginFilePair['left']; label: string }) {
  const tr = useTr()
  if (!side) {
    return (
      <VStack gap={4}>
        <Text size="caption" tone="secondary">{label}</Text>
        <Text size="caption" tone="tertiary">{tr('Not in this version.')}</Text>
      </VStack>
    )
  }
  return (
    <VStack gap={4}>
      <Text size="caption" tone="secondary">{label} · {side.size} bytes</Text>
      {side.binary ? (
        <Text size="caption" tone="tertiary">{tr('A binary file, not shown.')}</Text>
      ) : side.truncated ? (
        <Text size="caption" tone="tertiary">{tr('Larger than 256 KB, not shown.')}</Text>
      ) : (
        <pre className="health-pair-text">{side.text ?? ''}</pre>
      )}
    </VStack>
  )
}

/** The pending-approval risk: a colored pill and every reason under it. */
function RiskBadge({ risk }: { risk: PluginRisk }) {
  const tr = useTr()
  const label = risk.level === 'high' ? tr('High risk') : risk.level === 'medium' ? tr('Medium risk') : tr('Low risk')
  return <Pill className={`health-risk ${risk.level}`} fill="transparent">{label}</Pill>
}

function authLabel(auth: string, tr: (text: string) => string): string {
  if (auth === 'signedIn') return tr('Signed in')
  if (auth === 'signedOut') return tr('Needs sign-in')
  return tr('No sign-in')
}

function expiryLine(state: string, daysLeft: number): string {
  if (state === 'expired') return `${Math.abs(daysLeft)} days over`
  return `${daysLeft} days left`
}

function dateText(milliseconds: number): string {
  return new Date(milliseconds).toLocaleString()
}

/** `YYYY-MM-DD` from an instant, in this computer's time zone. */
function isoDay(milliseconds: number): string {
  const at = new Date(milliseconds)
  const month = String(at.getMonth() + 1).padStart(2, '0')
  const day = String(at.getDate()).padStart(2, '0')
  return `${at.getFullYear()}-${month}-${day}`
}

/** Noon, local time, on a typed `YYYY-MM-DD`; null when it isn't a date. */
function dayMs(raw: string): number | null {
  const match = /^(\d{4})-(\d{2})-(\d{2})$/.exec(raw.trim())
  if (!match) return null
  const [, year, month, day] = match
  const at = new Date(Number(year), Number(month) - 1, Number(day), 12, 0, 0)
  return Number.isNaN(at.getTime()) ? null : at.getTime()
}
