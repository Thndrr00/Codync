import { useEffect, useState } from 'react'
import { bytesText } from '@shared/health'
import type { DesignSource, OpenDesignState, OpenDesignUpdate } from '@shared/design'
import { Button, CardForm, CardSection, DropdownMenu, Spinner, Switch, ValueRow } from '../../components/Controls'
import { FolderPicker } from '../../components/FolderPicker'
import { ModalHeader, Sheet, SheetPage } from '../../components/Overlay'
import { HStack, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { filterLog } from '../../lib/log-filter'
import { lastPathComponent } from '../../lib/path'
import { useTr } from '../../lib/use-language'
import { StoreContext, useApp, useStore } from '../../store/context'
import { ErrorText, Field } from '../marketplace/pieces'
import { DesignProjectsSection } from './DesignProjectsSection'
import { OpenDesignAccountSection } from './OpenDesignAccountSection'
import { OpenDesignBackupsSection } from './OpenDesignBackupsSection'
import { OpenDesignUpdateSection } from './OpenDesignUpdateSection'
import { OpenDesignWorkspaceSection } from './OpenDesignWorkspaceSection'
import { errorText, thisMac } from './parts'

/** The OpenDesign studio Codync runs, and another OpenDesign the person runs themselves. */
export function OpenDesignSettings() {
  const app = useApp()
  const store = app.local
  const tr = useTr()
  if (!store) {
    return (
      <CardForm>
        <Text tone="secondary">{tr(`OpenDesign is kept by ${thisMac}'s host, which isn't running.`)}</Text>
      </CardForm>
    )
  }
  return (
    <StoreContext.Provider value={store}>
      <OpenDesignSettingsBody />
    </StoreContext.Provider>
  )
}

function OpenDesignSettingsBody() {
  const store = useStore()
  const tr = useTr()

  // The store's copy comes from the events stream; a fresh status covers a missed event.
  const [live, setLive] = useState<OpenDesignState | null>(store.opendesign)
  const [offline, setOffline] = useState(store.opendesign?.offline ?? false)
  const [update, setUpdate] = useState<OpenDesignUpdate | null>(null)
  const [source, setSource] = useState<DesignSource | null>(null)
  const [address, setAddress] = useState('')
  const [token, setToken] = useState('')
  const [loading, setLoading] = useState(true)
  const [busy, setBusy] = useState(false)
  const [serviceError, setServiceError] = useState<string | null>(null)
  const [sourceError, setSourceError] = useState<string | null>(null)
  const [picking, setPicking] = useState(false)
  const [logs, setLogs] = useState(false)
  const [logQuery, setLogQuery] = useState('')
  const [port, setPort] = useState<string>(String(store.opendesign?.port ?? 7456))

  useEffect(() => {
    setLive(store.opendesign)
    setOffline(store.opendesign?.offline ?? false)
  }, [store.opendesign])

  useEffect(() => {
    let active = true
    void (async () => {
      try {
        const current = await (await store.ready()).call<OpenDesignState>('openDesignStatus', {})
        if (!active) return
        setLive(current)
        setPort(String(current.port))
        // The installed version and any newer pinned build already on this computer.
        const report = await (await store.ready()).call<OpenDesignUpdate>('openDesignUpdate', {})
        if (active) setUpdate(report)
      } catch {
        // The events stream carries the state; a missing answer just leaves the card as it is.
      }
    })()
    return () => {
      active = false
    }
  }, [store])

  const online = store.connection.kind === 'online'
  const running = live?.state === 'running'
  const starting = live?.state === 'starting'
  const managed = running

  const act = (body: object) =>
    store.ready().then(async (client) => {
      setBusy(true)
      setServiceError(null)
      try {
        const next = await client.call<OpenDesignState>('setOpenDesignService', body, 60_000)
        setLive(next)
        setPort(String(next.port))
        const report = await client.call<OpenDesignUpdate>('openDesignUpdate', {})
        setUpdate(report)
      } catch (e) {
        setServiceError(errorText(e))
      } finally {
        setBusy(false)
      }
    })

  /** Update and Rollback: switch `current` to one of the pinned local builds and restart from it. */
  const useVersion = (version: string) =>
    store.ready().then(async (client) => {
      setBusy(true)
      setServiceError(null)
      try {
        const next = await client.call<OpenDesignState>('rollbackOpenDesign', { version }, 60_000)
        setLive(next)
        setPort(String(next.port))
        setUpdate(await client.call<OpenDesignUpdate>('openDesignUpdate', {}))
      } catch (e) {
        setServiceError(errorText(e))
      } finally {
        setBusy(false)
      }
    })

  /** The offline switch: one host flag, so every client's card agrees. */
  const toggleOffline = (on: boolean) => {
    setOffline(on)
    setServiceError(null)
    void store
      .ready()
      .then((client) => client.call<{ on: boolean }>('studioOffline', { on }))
      .then((answer) => setOffline(answer.on))
      .catch((e: unknown) => {
        setOffline(!on)
        setServiceError(errorText(e))
      })
  }

  // The token never comes back, so the address is the only part to fill in again. While Codync's
  // own studio runs, `designSource` reports it and `managed` keeps the other connection out of the way.
  useEffect(() => {
    let active = true
    setLoading(true)
    void (async () => {
      try {
        const answer = await (await store.ready()).call<DesignSource>('designSource', {})
        if (!active) return
        setSource(answer)
        if (answer.managed) {
          setAddress('')
          setToken('')
        } else {
          setAddress((current) => current || answer.url || '')
        }
      } catch (e) {
        if (active) setSourceError(errorText(e))
      } finally {
        if (active) setLoading(false)
      }
    })()
    return () => {
      active = false
    }
  }, [store, managed])

  const connect = async () => {
    if (!address.trim() || !token.trim()) return
    setBusy(true)
    setSourceError(null)
    try {
      const connected = await (await store.ready()).call<DesignSource>('setDesignSource', { url: address.trim(), token: token.trim() }, 30_000)
      setSource(connected)
      setAddress(connected.url ?? address.trim())
      setToken('')
    } catch (e) {
      setSourceError(errorText(e))
    } finally {
      setBusy(false)
    }
  }

  const dot = live?.state === 'running' ? 'running' : live?.state === 'starting' ? 'starting' : live?.state === 'error' || live?.state === 'missing' ? 'error' : 'off'
  const shownLog = filterLog(live?.logTail ?? '', logQuery)
  const configured = source?.configured === true
  const sourceStatus = loading
    ? tr('Checking…')
    : !configured
      ? tr('Not connected')
      : source?.healthy
        ? tr('Connected')
        : tr(`Not answering. Is OpenDesign running?`)

  return (
    <CardForm>
      <CardSection
        title="OpenDesign studio"
        footer="Codync's own OpenDesign, run by this computer's host. Its studio opens in a window of Codync."
      >
        <Switch
          on={live?.enabled ?? false}
          onChange={(on) => void act({ enabled: on })}
          disabled={busy || !online}
          label="OpenDesign"
        >
          {tr('Run OpenDesign with this computer')}
        </Switch>
        <Switch on={offline} onChange={toggleOffline} disabled={!online} label="Offline copy">
          {tr('Keep the last artifact in the window when OpenDesign is down')}
        </Switch>
        <div className="settings-row">
          <HStack gap={8} grow className="settings-stack">
            <span className={`n8n-dot ${dot}`} />
            <VStack grow>
              <Text truncate>{tr(stateLabel(live?.state ?? null))}</Text>
              {live?.error ? <Text size="caption" tone="danger">{live.error}</Text> : null}
            </VStack>
          </HStack>
          <HStack gap={6}>
            {running || starting ? (
              <Button kind="secondary" disabled={busy} onClick={() => void act({ enabled: false })}>
                {tr('Stop')}
              </Button>
            ) : (
              <Button disabled={busy || !online || live === null} onClick={() => void act({ enabled: true })}>
                {starting ? tr('Starting…') : tr('Start')}
              </Button>
            )}
            <Button kind="secondary" disabled={!running} onClick={() => void window.codync.opendesign.open()}>
              {tr('Open')}
            </Button>
            <Button
              kind="secondary"
              title={tr('Restart the studio from the files installed with Codync')}
              disabled={busy || !online || !running}
              onClick={() => void act({ restart: true })}
            >
              {tr('Restart')}
            </Button>
            <Button kind="secondary" onClick={() => setLogs(true)}>
              {tr('Log')}
            </Button>
          </HStack>
        </div>
        {serviceError ? <Text size="footnote" tone="danger" className="fade-in">{serviceError}</Text> : null}
      </CardSection>
      <CardSection
        title="Install"
        footer={live?.url ?? live?.path ?? tr('The studio ships beside this computer’s host.')}
      >
        <ValueRow label="Install folder" detail={live?.path ? lastPathComponent(live.path) : null}>
          <HStack gap={6}>
            {live?.path ? (
              <Button kind="secondary" onClick={() => window.codync.app.copy(live?.path ?? '')}>
                {tr('Copy path')}
              </Button>
            ) : null}
            <Button kind="secondary" disabled={!online || busy} onClick={() => setPicking(true)}>
              {tr('Change…')}
            </Button>
          </HStack>
        </ValueRow>
        <ValueRow label="Port">
          <HStack gap={6}>
            <input
              className="port-field"
              type="number"
              min={1024}
              aria-label="Port"
              value={port}
              disabled={busy}
              onChange={(e) => setPort(e.target.value)}
            />
            <Button kind="secondary" disabled={busy || port === String(live?.port)} onClick={() => void act({ port: Number(port) })}>
              {tr('Save')}
            </Button>
          </HStack>
        </ValueRow>
        <ValueRow label="Version" detail={update?.installed ?? live?.version ?? tr('Unknown')}>
          <HStack gap={6}>
            <Button
              kind="secondary"
              title={
                update?.available
                  ? tr(`Update to ${update.available}, already on this computer`)
                  : tr('No newer version is on this computer')
              }
              disabled={busy || !online || !update?.available}
              onClick={() => {
                const next = update?.available
                if (next) void useVersion(next)
              }}
            >
              {tr('Update')}
            </Button>
            <DropdownMenu
              title={tr('Go back to a version on this computer')}
              items={() =>
                (update?.versions ?? [])
                  .filter((version) => !version.current)
                  .map((version) => ({ title: version.version, action: () => void useVersion(version.version) }))
              }
            >
              <Button kind="secondary" disabled={busy || !online || !(update?.versions ?? []).some((version) => !version.current)}>
                {tr('Rollback')}
              </Button>
            </DropdownMenu>
          </HStack>
        </ValueRow>
        <ValueRow label="Data folder" detail={live?.dataPath ? lastPathComponent(live.dataPath) : tr('Unknown')}>
          {live?.dataPath ? (
            <Button kind="secondary" onClick={() => window.codync.app.copy(live?.dataPath ?? '')}>
              {tr('Copy folder')}
            </Button>
          ) : null}
        </ValueRow>
        <ValueRow label="Space used" detail={bytesText(live?.space ?? 0)} />
      </CardSection>
      <OpenDesignUpdateSection
        live={live}
        online={online}
        onState={(next) => {
          setLive(next)
          setPort(String(next.port))
        }}
      />
      <OpenDesignBackupsSection running={running || starting} />
      <OpenDesignAccountSection online={online} />
      {starting ? (
        <CardSection>
          <HStack gap={8}>
            <Spinner size={14} />
            <Text tone="secondary">{tr('Starting… the first start can take a minute.')}</Text>
          </HStack>
        </CardSection>
      ) : null}
      {source?.managed ? (
        <CardSection
          title="Your own OpenDesign"
          footer="Stop Codync's studio above to connect another OpenDesign that runs on this computer."
        >
          <Text tone="secondary">{tr('Codync’s own studio is running and is the design source.')}</Text>
        </CardSection>
      ) : (
        <CardSection
          title="OpenDesign connection"
          footer="Another OpenDesign (127.0.0.1 only) whose live projects a bot's visual work reads. The token stays in this computer's credential vault; Codync never sends it anywhere else."
        >
          <HStack gap={8} className="settings-row">
            {loading ? <Spinner size={12} /> : null}
            <Text role="status" tone={!configured ? 'secondary' : source?.healthy ? 'text' : 'attention'} grow>
              {sourceStatus}
            </Text>
            <Button kind="secondary" disabled={!configured} onClick={() => void window.codync.opendesign.open()}>
              {tr('Open OpenDesign')}
            </Button>
          </HStack>
          <VStack gap={6} className="settings-stack">
            <Field
              label="OpenDesign address"
              value={address}
              onChange={setAddress}
              placeholder="http://127.0.0.1:7456"
              mono
            />
            <Field
              label="OpenDesign token"
              secret
              value={token}
              onChange={setToken}
              placeholder="The token OpenDesign prints when it starts"
            />
            <HStack gap={8}>
              <Button disabled={busy || !address.trim() || !token.trim()} onClick={() => void connect()}>
                {busy ? tr('Checking…') : configured ? tr('Save') : tr('Connect')}
              </Button>
              {configured ? <Text size="caption" tone="tertiary">{tr('Enter the token again to change the connection.')}</Text> : null}
            </HStack>
          </VStack>
          {sourceError ? <ErrorText text={sourceError} /> : null}
        </CardSection>
      )}
      <OpenDesignWorkspaceSection running={running} />
      <DesignProjectsSection />
      <Sheet open={picking} onClose={() => setPicking(false)} width={460} height={520}>
        <FolderPicker
          start={live?.state === 'missing' ? store.hello?.home ?? null : live?.path ?? store.hello?.home ?? null}
          onPick={(path) => {
            setPicking(false)
            void act({ path })
          }}
        />
      </Sheet>
      <Sheet open={logs} onClose={() => setLogs(false)} width={640} height={560}>
        <SheetPage>
          <ModalHeader title={tr('OpenDesign log')} onClose={() => setLogs(false)} closeTitle={tr('Close')} />
          <VStack gap={10}>
            <HStack gap={6}>
              <input
                className="field-box settings-filter"
                aria-label={tr('Filter the log')}
                placeholder={tr('Filter the log')}
                value={logQuery}
                onChange={(event) => setLogQuery(event.target.value)}
              />
              <Button
                kind="secondary"
                disabled={!shownLog}
                onClick={() => window.codync.app.copy(shownLog)}
              >
                {tr('Copy log')}
              </Button>
            </HStack>
            {shownLog ? (
              <div className="settings-code settings-output">{shownLog}</div>
            ) : (
              <Text tone="secondary">
                {logQuery.trim() ? tr('No log line matches that filter.') : tr('No output yet.')}
              </Text>
            )}
          </VStack>
        </SheetPage>
      </Sheet>
    </CardForm>
  )
}

function stateLabel(state: string | null): string {
  switch (state) {
    case 'running': return 'Running'
    case 'starting': return 'Starting…'
    case 'missing': return 'Not installed'
    case 'error': return 'Not running'
    case 'stopped': return 'Stopped'
    default: return 'Unknown'
  }
}
