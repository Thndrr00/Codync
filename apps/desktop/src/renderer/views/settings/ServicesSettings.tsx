import { useEffect, useState } from 'react'
import type { ServiceState, ServicesState } from '@shared/models'
import { SERVICES } from '@shared/services'
import { Button, CardForm, CardSection, Spinner, Switch, ValueRow } from '../../components/Controls'
import { HStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useTr } from '../../lib/use-language'
import { StoreContext, useApp, useStore } from '../../store/context'
import { errorText, thisMac } from './parts'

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
  const [error, setError] = useState<string | null>(null)
  const online = store.connection.kind === 'online'

  // Automatic checks: a service with an address whose last check is a day old is asked once, when this
  // page opens. The result lands in the store through the host's event.
  const [autoChecked, setAutoChecked] = useState(false)
  useEffect(() => {
    if (autoChecked || !online) return
    setAutoChecked(true)
    const day = 24 * 60 * 60 * 1000
    for (const { id } of SERVICES) {
      const service = services[id]
      if (!service?.url || !service.autoUpdate) continue
      if (service.checkedAt && Date.now() - service.checkedAt < day) continue
      void store.ready().then((client) => client.call('serviceCheck', { service: id }, 30_000)).catch(() => {})
    }
  }, [autoChecked, online, services, store])

  const value = (id: string) => drafts[id] ?? services[id]?.url ?? ''
  const configured = SERVICES.filter(({ id }) => services[id]?.url).length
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

  const save = (id: string) => {
    void (async () => {
      const next = await act(id, 'setServiceUrl', { url: value(id) })
      const live = next?.services[id]
      if (!next || !live) return
      // The host's copy is the one kept (a trailing slash, a canonical host): show that, and check it.
      setDrafts((current) => ({ ...current, [id]: live.url ?? '' }))
      if (live.url && live.autoUpdate) void act(id, 'serviceCheck', {}, 30_000)
    })()
  }

  /** Asks every instance with an address at once; each answer lands through the host's event. */
  const checkAll = () => {
    const ids = SERVICES.filter(({ id }) => services[id]?.url).map(({ id }) => id)
    if (ids.length === 0) return
    void (async () => {
      setCheckingAll(true)
      setError(null)
      try {
        const client = await store.ready()
        await Promise.all(ids.map((id) => client.call('serviceCheck', { service: id }, 30_000).catch(() => null)))
      } catch (e) {
        setError(errorText(e))
      } finally {
        setCheckingAll(false)
      }
    })()
  }

  return (
    <CardForm>
      <CardSection
        title="Services"
        accessory={
          <Text size="caption" tone="tertiary">
            {configured}/{SERVICES.length}
          </Text>
        }
        footer="Your own instances, self-hosted or hosted. Each opens in a window of Codync; the addresses stay on this computer. Codync checks the version and the latest release, but a server it doesn't run updates on its own side."
      >
        {error ? <Text size="footnote" tone="danger" className="fade-in">{error}</Text> : null}
        <HStack gap={6}>
          <Button kind="secondary" disabled={checkingAll || configured === 0 || !online} onClick={checkAll}>
            {tr('Check all')}
          </Button>
          {checkingAll ? <Spinner size={14} /> : null}
        </HStack>
      </CardSection>
      {SERVICES.map(({ id, title, placeholder, releases }) => {
        const live = services[id]
        return (
          <CardSection key={id} title={title} footer={live?.url ?? undefined}>
            <ValueRow label={tr('Address')}>
              <HStack gap={6}>
                <input
                  className="port-field"
                  type="url"
                  inputMode="url"
                  spellCheck={false}
                  autoComplete="off"
                  placeholder={placeholder}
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
                <Button disabled={!live?.url} onClick={() => void window.codync.services.open(id)}>
                  {tr('Open')}
                </Button>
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
                <Button kind="secondary" onClick={() => window.codync.app.openExternal(releases)}>
                  {tr('Releases')}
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
    </CardForm>
  )
}

/** What the last check found: both versions, whether one is newer, when it ran, or why it failed. */
function updateDetail(live: ServiceState | undefined, tr: (text: string) => string): string {
  if (!live) return ''
  if (live.error) return live.error
  const when = live.checkedAt ? new Date(live.checkedAt).toLocaleString() : null
  const checked = when ? ` · ${tr('checked')} ${when}` : ''
  if (live.version && live.latest) {
    return live.updateAvailable
      ? `${live.version} → ${live.latest} · ${tr('update available')}${checked}`
      : `${live.version} · ${tr('up to date')}${checked}`
  }
  if (live.latest) return `${tr('latest release')} ${live.latest}${checked}`
  if (when) return `${tr('checked; this instance does not say its version')} · ${when}`
  return tr('not checked yet')
}
