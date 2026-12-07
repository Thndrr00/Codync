import { useEffect, useState } from 'react'
import type { ComfyModels, ComfyState } from '@shared/models'
import { Button, CardForm, CardSection, Spinner, Switch, ValueRow } from '../../components/Controls'
import { FolderPicker } from '../../components/FolderPicker'
import { Sheet } from '../../components/Overlay'
import { HStack, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { lastPathComponent } from '../../lib/path'
import { useTr } from '../../lib/use-language'
import { StoreContext, useApp, useStore } from '../../store/context'
import { ComfyBootstrapSheet } from './ComfyBootstrapSheet'
import { ComfyUpdateSection } from './ComfyUpdateSection'
import { errorText, thisMac } from './parts'

/** The ComfyUI checkout this computer runs: where it lives, its models, queue and updates. */
export function ComfySettings() {
  const app = useApp()
  const store = app.local
  const tr = useTr()
  if (!store) {
    return (
      <CardForm>
        <Text tone="secondary">{tr(`ComfyUI is kept by ${thisMac}'s host, which isn't running.`)}</Text>
      </CardForm>
    )
  }
  return (
    <StoreContext.Provider value={store}>
      <ComfySettingsBody />
    </StoreContext.Provider>
  )
}

function ComfySettingsBody() {
  const store = useStore()
  const tr = useTr()
  const [live, setLive] = useState<ComfyState | null>(store.comfyui)
  const [models, setModels] = useState<ComfyModels | null>(null)
  const [busy, setBusy] = useState(false)
  const [loading, setLoading] = useState(true)
  const [error, setError] = useState<string | null>(null)
  const [picking, setPicking] = useState(false)
  const [wizard, setWizard] = useState(false)
  const [port, setPort] = useState(String(store.comfyui?.port ?? 8188))
  const online = store.connection.kind === 'online'

  useEffect(() => {
    setLive(store.comfyui)
    if (store.comfyui?.port) setPort(String(store.comfyui.port))
  }, [store.comfyui])

  useEffect(() => {
    if (!online) return
    let cancelled = false
    const read = () =>
      void store
        .ready()
        .then((client) => client.call<ComfyState>('comfyStatus', {}, 20_000))
        .then((next) => {
          if (!cancelled) setLive(next)
        })
        .catch((e) => {
          if (!cancelled) setError(errorText(e))
        })
        .finally(() => {
          if (!cancelled) setLoading(false)
        })
    read()
    const timer = window.setInterval(read, 5_000)
    return () => {
      cancelled = true
      window.clearInterval(timer)
    }
  }, [online, store])

  const loadModels = () =>
    store.ready().then(async (client) => {
      try {
        setModels(await client.call<ComfyModels>('comfyModels', {}, 20_000))
      } catch (e) {
        setError(errorText(e))
      }
    })

  useEffect(() => {
    if (online) void loadModels()
  }, [online, live?.path])

  const act = (method: string, body: object) =>
    store.ready().then(async (client) => {
      setBusy(true)
      setError(null)
      try {
        setLive(await client.call<ComfyState>(method, body, 120_000))
      } catch (e) {
        setError(errorText(e))
      } finally {
        setBusy(false)
      }
    })

  const running = live?.state === 'running'
  const starting = live?.state === 'starting'
  const dot = running ? 'running' : starting ? 'starting' : live?.state === 'error' ? 'error' : 'off'
  const queue = live?.queue
  const modelCount = models?.count ?? 0

  if (loading && live === null) {
    return (
      <CardForm>
        <CardSection>
          <HStack gap={8}>
            <Spinner size={14} />
            <Text tone="secondary">{tr('Reading ComfyUI…')}</Text>
          </HStack>
        </CardSection>
      </CardForm>
    )
  }

  return (
    <CardForm>
      <CardSection
        title="ComfyUI"
        footer="ComfyUI runs from your own checkout. Codync keeps its port, state, models and queue, and starts it with the host."
      >
        <Switch
          on={live?.enabled ?? false}
          onChange={(on) => void act('setComfyEnabled', { enabled: on })}
          disabled={busy || !online}
          label="ComfyUI"
        >
          {tr('Run ComfyUI with this computer')}
        </Switch>
        <div className="settings-row">
          <HStack gap={8} grow className="settings-stack">
            <span className={`n8n-dot ${dot}`} />
            <VStack grow>
              <Text truncate>{tr(stateLabel(live?.state ?? null))}</Text>
              {live?.error ? (
                <Text size="caption" tone="danger" truncate>
                  {live.error}
                </Text>
              ) : null}
            </VStack>
          </HStack>
          <HStack gap={6}>
            {running || starting ? (
              <Button kind="secondary" disabled={busy} onClick={() => void act('comfyStop', {})}>
                {tr('Stop')}
              </Button>
            ) : (
              <Button disabled={busy || !online || live === null} onClick={() => void act('comfyStart', {})}>
                {starting ? tr('Starting…') : tr('Start')}
              </Button>
            )}
            {live?.url ? (
              <Button kind="secondary" onClick={() => { if (live?.url) void window.codync.app.openExternal(live.url) }}>
                {tr('Open')}
              </Button>
            ) : null}
          </HStack>
        </div>
        {error ? (
          <Text size="footnote" tone="danger" className="fade-in">
            {error}
          </Text>
        ) : null}
      </CardSection>

      <CardSection title="Instance" footer={live?.url ?? tr('Set the install folder to choose where ComfyUI runs.')}>
        {live?.path == null ? (
          <div className="settings-row">
            <HStack gap={8} grow className="settings-stack">
              <Text>{tr('ComfyUI isn’t set up on this computer yet.')}</Text>
              <Text size="caption" tone="secondary">
                {tr('Codync can download it, check the release’s checksum and point this page at it.')}
              </Text>
            </HStack>
            <Button disabled={!online} onClick={() => setWizard(true)}>
              {tr('Set up ComfyUI…')}
            </Button>
          </div>
        ) : null}
        <ValueRow label="Install folder" detail={live?.path ? lastPathComponent(live.path) : null}>
          <Button kind="secondary" disabled={!online} onClick={() => setPicking(true)}>
            {tr('Change…')}
          </Button>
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
            <Button kind="secondary" disabled={busy || port === String(live?.port)} onClick={() => void act('setComfyPort', { port: Number(port) })}>
              {tr('Save')}
            </Button>
          </HStack>
        </ValueRow>
        {live?.version ? <ValueRow label="Version" detail={live.version} /> : null}
      </CardSection>

      <CardSection title="Queue" footer="What ComfyUI is generating now and what waits behind it.">
        {queue?.available ? (
          <>
            <ValueRow label="Running" detail={String(queue.running)} />
            <ValueRow label="Pending" detail={String(queue.pending)} />
            {queue.items.length === 0 ? <Text size="caption" tone="secondary">{tr('The queue is empty.')}</Text> : null}
            {queue.items.slice(0, 8).map((item, index) => (
              <ValueRow key={`${item.id}-${index}`} label={item.state === 'running' ? tr('Generating') : tr('Waiting')} detail={item.id || `#${item.number ?? index + 1}`} />
            ))}
          </>
        ) : (
          <Text size="caption" tone="secondary">
            {tr(running ? 'ComfyUI is not answering its queue yet.' : 'Start ComfyUI to see its queue.')}
          </Text>
        )}
      </CardSection>

      <CardSection
        title="Models"
        footer={live?.path ? `${modelCount} ${modelCount === 1 ? 'model' : 'models'} in this checkout's models folder.` : 'Choose the ComfyUI folder to read its models.'}
      >
        {models && models.folders.length > 0 ? (
          models.folders.map((folder) => (
            <ValueRow key={folder.name} label={folder.name} detail={`${folder.models.length} ${folder.models.length === 1 ? 'file' : 'files'}`} />
          ))
        ) : models ? (
          <Text size="caption" tone="secondary">{tr('No model files in this checkout yet.')}</Text>
        ) : (
          <Text size="caption" tone="secondary">{tr('Reading models…')}</Text>
        )}
        <Button kind="secondary" disabled={!online || !live?.path} onClick={() => void loadModels()}>
          {tr('Refresh models')}
        </Button>
      </CardSection>

      <ComfyUpdateSection live={live} online={online} onLive={setLive} onError={setError} />

      {starting ? (
        <CardSection>
          <HStack gap={8}>
            <Spinner size={14} />
            <Text tone="secondary">{tr('Starting… the first start can take a minute.')}</Text>
          </HStack>
        </CardSection>
      ) : null}

      <Sheet open={picking} onClose={() => setPicking(false)} width={460} height={520}>
        <FolderPicker
          start={live?.path ?? store.hello?.home ?? null}
          onPick={(path) => {
            setPicking(false)
            void act('setComfyPath', { path })
          }}
        />
      </Sheet>
      <ComfyBootstrapSheet open={wizard} onClose={() => setWizard(false)} live={live} onLive={(state) => { setLive(state); void loadModels() }} />
    </CardForm>
  )
}
function stateLabel(state: string | null): string {
  switch (state) {
    case 'running':
      return 'Running'
    case 'starting':
      return 'Starting…'
    case 'error':
      return 'Not running'
    case 'missing':
      return 'Not installed'
    case 'stopped':
      return 'Stopped'
    default:
      return 'Unknown'
  }
}
