import { useEffect, useMemo, useState } from 'react'
import type { ServiceState, ServicesState } from '@shared/models'
import { SERVICES } from '@shared/services'
import { Button, CardForm, CardSection, IconButton, SearchField, Spinner, Switch, ValueRow } from '../../components/Controls'
import { Dialog } from '../../components/Overlay'
import { HStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useTr } from '../../lib/use-language'
import { StoreContext, useApp, useStore } from '../../store/context'
import { errorText, thisMac } from './parts'
import { isDefaultAddress, isStale, serviceRows } from './service-order'
import { updateLine } from './update-line'
import { ago } from '../../lib/relative-time'
import { mapLimit } from '../../lib/map-limit'

/** "just now", "5 min ago", "3 h ago", "2 d ago", translated; empty when there is no time. */
function relativeAgo(at: number | null | undefined, tr: (text: string) => string): string {
  const elapsed = ago(at)
  if (!elapsed) return ''
  switch (elapsed.unit) {
    case 'now':
      return tr('just now')
    case 'minute':
      return tr('{n} min ago').replace('{n}', String(elapsed.count))
    case 'hour':
      return tr('{n} h ago').replace('{n}', String(elapsed.count))
    case 'day':
      return tr('{n} d ago').replace('{n}', String(elapsed.count))
  }
}

/** The host's answer to one update: its output, and whether the time limit stopped it. */
interface UpdateAnswer {
  code: number | null
  stdout: string
  stderr: string
  timedOut: boolean
}

/** The user's own web services: address, how they sign in and their updates. */
export function ServicesSettings() {
  const app = useApp()
  const store = app.local
  const tr = useTr()
  if (!store) {
    return (
      <CardForm>
        <Text tone="secondary">{tr(`Your services are kept by ${thisMac}'s host, which isn't running.`)}</Text>
      </CardForm>
    )
  }
  return (
    <StoreContext.Provider value={store}>
      <ServicesSettingsBody />
    </StoreContext.Provider>
  )
}

function ServicesSettingsBody() {
  const store = useStore()
  const tr = useTr()
  const services = store.services ?? {}
  const [drafts, setDrafts] = useState<Record<string, string>>({})
  const [busy, setBusy] = useState<string | null>(null)
  const [checkingAll, setCheckingAll] = useState(false)
  /** How many of the batch have answered, so a slow instance doesn't look like a frozen button. */
  const [checkedCount, setCheckedCount] = useState(0)
  const [updateDrafts, setUpdateDrafts] = useState<Record<string, string>>({})
  const [updating, setUpdating] = useState<string | null>(null)
  const [confirm, setConfirm] = useState<{ id: string; name: string; command: string } | null>(null)
  const [confirmAll, setConfirmAll] = useState(false)
  const [output, setOutput] = useState<{ title: string; text: string } | null>(null)
  const [error, setError] = useState<string | null>(null)
  /** Which services the page shows: by name, address, sign-in or update state. */
  const [query, setQuery] = useState('')
  const online = store.connection.kind === 'online'

  // Automatic checks: a service with an address whose last check is a day old is asked once, when this
  // page opens. The result lands in the store through the host's event.
  const [autoChecked, setAutoChecked] = useState(false)
  useEffect(() => {
    if (autoChecked || !online) return
    setAutoChecked(true)
    const day = 24 * 60 * 60 * 1000
    const due = SERVICES.filter(({ id }) => {
      const service = services[id]
      if (!service?.url || !service.autoUpdate) return false
      // The gateway's own default is not an instance the person set up: checking it every day would
      // only report that it is not running.
      if (isDefaultAddress(service)) return false
      return !service.checkedAt || Date.now() - service.checkedAt >= day
    }).map(({ id }) => id)
    if (due.length === 0) return
    void (async () => {
      const client = await store.ready()
      // The same four at a time the manual batch uses: opening the page is not a reason to burst.
      await mapLimit(due, 4, (id) =>
        client.call('serviceCheck', { service: id }, 30_000).catch(() => null),
      )
    })()
  }, [autoChecked, online, services, store])

  const value = (id: string) => drafts[id] ?? services[id]?.url ?? ''
  const configured = SERVICES.filter(({ id }) => services[id]?.url).length

  /**
   * The list as the search narrows it: a service with a newer release, an address or a check in
   * progress comes first, so the ones that need a hand are not buried under the idle ones.
   */
  const listed = useMemo(() => serviceRows(SERVICES, services, query), [services, query])
  const act = (id: string, method: string, body: object, wait = 20_000) =>
    store.ready().then(async (client) => {
      setBusy(id)
      setError(null)
      try {
        return await client.call<ServicesState>(method, { service: id, ...body }, wait)
      } catch (e) {
        setError(errorText(e))
        return null
      } finally {
        setBusy(null)
      }
    })

  const save = (id: string, address?: string) => {
    void (async () => {
      const next = await act(id, 'setServiceUrl', { url: address ?? value(id) })
      const live = next?.services[id]
      if (!next || !live) return
      // The host's copy is the one kept (a trailing slash, a canonical host): show that, and check it.
      setDrafts((current) => ({ ...current, [id]: live.url ?? '' }))
      // A new address forgot the old command; show what the host kept (nothing).
      setUpdateDrafts((current) => ({ ...current, [id]: live.update ?? '' }))
      if (live.url && live.autoUpdate) void act(id, 'serviceCheck', {}, 30_000)
    })()
  }

  /** Asks every instance with an address at once; each answer lands through the host's event. */
  const checkAll = () => {
    const ids = SERVICES.filter(({ id }) => services[id]?.url).map(({ id }) => id)
    if (ids.length === 0) return
    void (async () => {
      setCheckingAll(true)
      setCheckedCount(0)
      setError(null)
      try {
        const client = await store.ready()
        // Four at a time, as the terminal does: a host answers a few checks better than thirty.
        await mapLimit(ids, 4, (id) =>
          client
            .call('serviceCheck', { service: id }, 30_000)
            .catch(() => null)
            .finally(() => setCheckedCount((done) => done + 1)),
        )
      } catch (e) {
        setError(errorText(e))
      } finally {
        setCheckingAll(false)
        setCheckedCount(0)
      }
    })()
  }

  /** How many instances the batch covers, for the progress in its button. */
  const toBeChecked = SERVICES.filter(({ id }) => services[id]?.url).length
  const updates = SERVICES.filter(({ id }) => services[id]?.updateAvailable).length
  const failures = SERVICES.filter(({ id }) => services[id]?.error && services[id]?.url).length
  const stale = SERVICES.filter(({ id }) => isStale(services[id])).length

  const updateValue = (id: string) => updateDrafts[id] ?? services[id]?.update ?? ''
  const saveUpdate = (id: string) => {
    void (async () => {
      const next = await act(id, 'setServiceUpdate', { command: updateValue(id) })
      const live = next?.services[id]
      if (live) setUpdateDrafts((current) => ({ ...current, [id]: live.update ?? '' }))
    })()
  }

  /** Services with a command and a reason to run it: a newer release, or a known release and no version to compare. */
  const updatable = SERVICES.filter(({ id }) => {
    const live = services[id]
    return Boolean(live?.url && live.update && (live.updateAvailable || (!live.version && live.latest)))
  })

  const runUpdate = async (id: string, name: string) => {
    setUpdating(id)
    setError(null)
    try {
      const client = await store.ready()
      const answer = await client.call<UpdateAnswer>('serviceUpdate', { service: id }, 640_000)
      const text = [answer.stdout, answer.stderr].filter((part) => part.trim() !== '').join('\n').trim()
      setOutput({
        title: name,
        text: answer.timedOut ? tr('The update took too long and was stopped.') : text || tr('The update finished without output.'),
      })
    } catch (e) {
      setError(errorText(e))
    } finally {
      setUpdating(null)
    }
  }

  /** Where an update all got to, so a batch over several minutes says which one it is on. */
  const [updateProgress, setUpdateProgress] = useState<{ done: number; all: number; name: string } | null>(null)

  /** One after another, so two containers that share a host don't update at once. */
  const runAll = async () => {
    setUpdating('*')
    setError(null)
    const lines: string[] = []
    try {
      const client = await store.ready()
      for (const [index, { id, title }] of updatable.entries()) {
        setUpdateProgress({ done: index, all: updatable.length, name: title })
        try {
          const answer = await client.call<UpdateAnswer>('serviceUpdate', { service: id }, 640_000)
          const result = answer.timedOut
            ? tr('stopped after 10 minutes')
            : answer.code === 0
              ? tr('updated')
              : `${tr('exit')} ${answer.code ?? '?'}`
          lines.push(`${title}: ${result}`)
        } catch (e) {
          lines.push(`${title}: ${errorText(e)}`)
        }
        setUpdateProgress({ done: index + 1, all: updatable.length, name: title })
      }
      setOutput({ title: tr('Updates'), text: lines.join('\n') })
    } finally {
      setUpdating(null)
      setUpdateProgress(null)
    }
  }

  return (
    <CardForm>
      <CardSection
        title="Services"
        accessory={
          <HStack gap={8} align="center">
            {updates > 0 ? (
              <Text size="caption" tone="attention">
                {updates === 1 ? tr('1 update') : tr('{n} updates').replace('{n}', String(updates))}
              </Text>
            ) : null}
            {failures > 0 ? (
              <Text size="caption" tone="danger">
                {failures === 1 ? tr('1 failed check') : tr('{n} failed checks').replace('{n}', String(failures))}
              </Text>
            ) : null}
            {stale > 0 ? (
              <Text size="caption" tone="secondary">
                {stale === 1 ? tr('1 not checked in a week') : tr('{n} not checked in a week').replace('{n}', String(stale))}
              </Text>
            ) : null}
            <Text size="caption" tone="tertiary">
              {configured}/{SERVICES.length}
              {listed.length !== SERVICES.length ? ` · ${tr('{n} shown').replace('{n}', String(listed.length))}` : ''}
            </Text>
          </HStack>
        }
        footer="Your own instances, self-hosted or hosted. Each opens in a window of Codync; the addresses stay on this computer. Codync checks the version and the latest release, and with an update command it applies the new version from here."
      >
        {error ? <Text size="footnote" tone="danger" className="fade-in">{error}</Text> : null}
        <HStack gap={6}>
          <Button kind="secondary" disabled={checkingAll || configured === 0 || !online} onClick={checkAll}>
            {checkingAll && checkedCount > 0
              ? tr('Checking {done} of {all}…').replace('{done}', String(checkedCount)).replace('{all}', String(toBeChecked))
              : tr('Check all')}
          </Button>
          {updatable.length > 0 ? (
            <Button kind="secondary" disabled={updating !== null || !online} onClick={() => setConfirmAll(true)}>
              {updateProgress
                ? tr('Updating {name} ({done} of {all})…')
                    .replace('{name}', updateProgress.name)
                    .replace('{done}', String(updateProgress.done + 1))
                    .replace('{all}', String(updateProgress.all))
                : updating === '*'
                  ? tr('Updating…')
                  : tr('Update all')}
            </Button>
          ) : null}
          {checkingAll ? <Spinner size={14} /> : null}
          {updating ? <Spinner size={14} /> : null}
        </HStack>
        <SearchField value={query} onChange={setQuery} prompt={tr('Search services')} />
      </CardSection>
      {listed.map(({ id, title, placeholder, releases }) => {
        const live = services[id]
        return (
          <CardSection
            key={id}
            title={title}
            footer={
              live?.url && isDefaultAddress(live)
                ? tr('This computer knows this address; it is not one you typed.')
                : (live?.url ?? undefined)
            }
          >
            <ValueRow label={tr('Address')}>
              <HStack gap={6}>
                <input
                  className="port-field"
                  type="url"
                  inputMode="url"
                  spellCheck={false}
                  autoComplete="off"
                  placeholder={!live?.url && live?.defaultUrl ? live.defaultUrl : placeholder}
                  title={live?.defaultUrl ? tr('The default address for this service') : undefined}
                  aria-label={`${title} address`}
                  value={value(id)}
                  disabled={busy === id || !online}
                  onChange={(e) => setDrafts((current) => ({ ...current, [id]: e.target.value }))}
                  onKeyDown={(e) => {
                    if (e.key === 'Enter' && value(id) !== (live?.url ?? '')) save(id)
                  }}
                />
                <Button kind="secondary" disabled={busy === id || !online || value(id) === (live?.url ?? '')} onClick={() => save(id)}>
                  {tr('Save')}
                </Button>
                <Button
                  disabled={!live?.url || !online}
                  title={live?.url ?? undefined}
                  onClick={() =>
                    void window.codync.services.open(id).then((result) => {
                      if (result === 'noAddress') setError(tr('That service has no address yet.'))
                      if (result === 'offline') setError(tr('This computer is not answering.'))
                    })
                  }
                >
                  {tr('Open')}
                </Button>
                {live?.url ? (
                  <Button
                    kind="secondary"
                    disabled={busy === id || !online}
                    title={tr('Copy the address')}
                    onClick={() =>
                      void Promise.resolve(navigator.clipboard?.writeText(live.url ?? '')).catch((reason: unknown) =>
                        setError(reason instanceof Error ? reason.message : String(reason)),
                      )
                    }
                  >
                    {tr('Copy')}
                  </Button>
                ) : null}
                <IconButton
                  title={tr('Copy the Codync link to this service')}
                  icon="link"
                  onClick={() =>
                    void Promise.resolve(navigator.clipboard?.writeText(`codync://services/${id}`)).catch(
                      (reason: unknown) => setError(reason instanceof Error ? reason.message : String(reason)),
                    )
                  }
                />
                {!live?.url && live?.defaultUrl ? (
                  <Button
                    kind="secondary"
                    disabled={busy === id || !online}
                    onClick={() => save(id, live.defaultUrl ?? '')}
                  >
                    {tr('Use the default')}
                  </Button>
                ) : null}
                {live?.url ? (
                  <Button kind="secondary" disabled={busy === id || !online} onClick={() => save(id, '')}>
                    {tr('Clear')}
                  </Button>
                ) : null}
              </HStack>
            </ValueRow>
            <ValueRow label={tr('Sign-in')} detail={tr('A session of its own, or the one this app already has.')}>
              <HStack gap={6}>
                <Button
                  kind={(live?.auth ?? 'own') === 'own' ? 'primary' : 'secondary'}
                  disabled={busy === id || !online}
                  onClick={() => void act(id, 'setServiceOption', { auth: 'own' })}
                >
                  {tr('Its own')}
                </Button>
                <Button
                  kind={live?.auth === 'app' ? 'primary' : 'secondary'}
                  disabled={busy === id || !online}
                  onClick={() => void act(id, 'setServiceOption', { auth: 'app' })}
                >
                  {tr("The app's")}
                </Button>
              </HStack>
            </ValueRow>
            <ValueRow label={tr('Updates')} detail={updateDetail(live, tr)}>
              <HStack gap={6}>
                <Button kind="secondary" disabled={busy === id || !live?.url} onClick={() => void act(id, 'serviceCheck', {}, 30_000)}>
                  {tr('Check for updates')}
                </Button>
                {busy === id || updating === id ? <Spinner size={14} /> : null}
                {live?.update ? (
                  <Button
                    kind="secondary"
                    disabled={updating !== null || busy === id}
                    onClick={() => {
                      if (live.update) setConfirm({ id, name: live.name ?? title, command: live.update })
                    }}
                  >
                    {updating === id ? tr('Updating…') : tr('Update')}
                  </Button>
                ) : null}
                <Button kind="secondary" onClick={() => window.codync.app.openExternal(releases)}>
                  {tr('Releases')}
                </Button>
              </HStack>
            </ValueRow>
            <ValueRow
              label={tr('Update command')}
              detail={tr('The line this computer runs when you update. It runs as you, with your files and network; leave it empty to only open the release page.')}
            >
              <HStack gap={6}>
                <input
                  className="port-field"
                  type="text"
                  spellCheck={false}
                  autoComplete="off"
                  placeholder="cd /srv/app && docker compose pull && docker compose up -d"
                  aria-label={`${title} update command`}
                  value={updateValue(id)}
                  disabled={busy === id || !online}
                  onChange={(e) => setUpdateDrafts((current) => ({ ...current, [id]: e.target.value }))}
                  onKeyDown={(e) => {
                    if (e.key === 'Enter' && updateValue(id) !== (live?.update ?? '')) saveUpdate(id)
                  }}
                />
                <Button kind="secondary" disabled={busy === id || !online || updateValue(id) === (live?.update ?? '')} onClick={() => saveUpdate(id)}>
                  {tr('Save')}
                </Button>
              </HStack>
            </ValueRow>
            <Switch
              on={live?.autoUpdate ?? true}
              onChange={(on) => void act(id, 'setServiceOption', { autoUpdate: on })}
              disabled={busy === id || !online}
              label={`${title} updates`}
            >
              {tr('Check for updates by itself')}
            </Switch>
          </CardSection>
        )
      })}
      <Dialog
        open={confirm !== null}
        title={tr('Update {name}?').replace('{name}', confirm?.name ?? '')}
        message={confirm ? `${tr('This runs on this computer:')} ${confirm.command}` : null}
        actions={[{
          title: tr('Update'),
          destructive: true,
          action: () => {
            const target = confirm
            setConfirm(null)
            if (target) void runUpdate(target.id, target.name)
          },
        }]}
        cancel={tr('Cancel')}
        onClose={() => setConfirm(null)}
      />
      <Dialog
        open={confirmAll}
        title={tr('Update all services?')}
        message={updatable.length > 0 ? `${tr('These run on this computer, one after another:')} ${updatable.map((service) => service.title).join(', ')}` : null}
        actions={[{
          title: tr('Update all'),
          destructive: true,
          action: () => {
            setConfirmAll(false)
            void runAll()
          },
        }]}
        cancel={tr('Cancel')}
        onClose={() => setConfirmAll(false)}
      />
      <Dialog
        open={output !== null}
        title={output?.title ?? ''}
        actions={[{ title: tr('Done'), action: () => setOutput(null) }]}
        cancel={null}
        onClose={() => setOutput(null)}
      >
        <pre style={{ whiteSpace: 'pre-wrap', maxHeight: 260, overflow: 'auto', margin: 0, fontSize: 12 }}>{output?.text}</pre>
      </Dialog>
    </CardForm>
  )
}

/** What the last check found: both versions, whether one is newer, when it ran, or why it failed. */
function updateDetail(live: ServiceState | undefined, tr: (text: string) => string): string {
  if (!live) return ''
  const when = live.checkedAt ? new Date(live.checkedAt).toLocaleString() : null
  const relative = relativeAgo(live.checkedAt, tr)
  return updateLine(live, {
    when: when ? (relative ? `${when} (${relative})` : when) : null,
    checked: tr('checked'),
    updateAvailable: tr('update available'),
    upToDate: tr('up to date'),
    latestRelease: tr('latest release'),
    noVersion: tr('checked; this instance does not say its version'),
    notChecked: tr('not checked yet'),
  })
}
