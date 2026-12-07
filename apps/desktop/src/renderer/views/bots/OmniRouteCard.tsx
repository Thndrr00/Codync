import { useCallback, useEffect, useRef, useState } from 'react'
import type { BotDraft, OmniRouteMode, OmniRouteSettings, OmniRouteStatus } from '@shared/models'
import { OMNIROUTE_OFF, omnirouteSupports } from '@shared/models'
import { Button, ChoicePicker, IconButton } from '../../components/Controls'
import { HStack, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useTr } from '../../lib/use-language'
import { useStore } from '../../store/context'
import { Field, SwitchRow } from './parts'

/** How long the card keeps asking while the engine opens its port. */
const POLL_MS = 1_500
/** The package OmniRoute publishes; Codync never installs it by itself. */
const INSTALL = 'npm install -g omniroute'

/**
 * The local OmniRoute gateway as one explicit choice: never, from the first turn, or only after the
 * bot's own account reaches a usage limit. The key is typed here, on the computer, and kept in its
 * vault; phones only see whether it is saved.
 */
export function OmniRouteCard({
  draft,
  onChange,
}: {
  draft: BotDraft
  onChange: (update: (d: BotDraft) => BotDraft) => void
}) {
  const tr = useTr()
  const store = useStore()
  const settings: OmniRouteSettings = draft.omniroute ?? OMNIROUTE_OFF
  const [status, setStatus] = useState<OmniRouteStatus | null>(null)
  const [key, setKey] = useState('')
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const [copied, setCopied] = useState(false)
  const [models, setModels] = useState<string[]>([])
  const [modelsError, setModelsError] = useState<string | null>(null)
  const [loadingModels, setLoadingModels] = useState(false)
  const poll = useRef<ReturnType<typeof setTimeout> | null>(null)
  const copyTimer = useRef<ReturnType<typeof setTimeout> | null>(null)
  const mounted = useRef(true)
  const supported = omnirouteSupports(draft.backend)

  const refresh = useCallback(async () => {
    if (poll.current) clearTimeout(poll.current)
    poll.current = null
    try {
      const next = await store.omnirouteStatus()
      if (!mounted.current) return
      setStatus(next)
      setError(null)
      // A start in flight gets another look until its port opens (or its error arrives).
      if (next.starting) poll.current = setTimeout(() => void refresh(), POLL_MS)
    } catch (reason) {
      if (!mounted.current) return
      setError(reason instanceof Error ? reason.message : String(reason))
    }
  }, [store])

  useEffect(() => {
    mounted.current = true
    void refresh()
    return () => {
      mounted.current = false
      if (poll.current) clearTimeout(poll.current)
      poll.current = null
      if (copyTimer.current) clearTimeout(copyTimer.current)
      copyTimer.current = null
    }
  }, [refresh])

  const update = (change: Partial<OmniRouteSettings>) =>
    onChange((d) => ({ ...d, omniroute: { ...(d.omniroute ?? OMNIROUTE_OFF), ...change } }))

  const run = async (action: () => Promise<unknown>) => {
    setBusy(true)
    setError(null)
    try {
      await action()
      await refresh()
    } catch (reason) {
      setError(reason instanceof Error ? reason.message : String(reason))
    }
    setBusy(false)
  }

  const modes: { id: OmniRouteMode; label: string }[] = [
    { id: 'off', label: tr('Off') },
    { id: 'now', label: tr('Now') },
    { id: 'onQuota', label: tr('On quota') },
  ]

  // The gateway lists what it really offers; a failure keeps the text input and says why beside it.
  const loadModels = async () => {
    setLoadingModels(true)
    setModelsError(null)
    try {
      const result = await store.omnirouteModels()
      if (!mounted.current) return
      setModels(result.models)
      setModelsError(result.error ?? null)
      // A saved combo the gateway still lists keeps its place; one it no longer has is said so.
      if (result.models.length && settings.model && !result.models.includes(settings.model)) {
        setModelsError(tr('The saved model “{model}” is not in the list any more.').replace('{model}', settings.model))
      }
    } catch (reason) {
      if (!mounted.current) return
      setModels([])
      setModelsError(reason instanceof Error ? reason.message : String(reason))
    }
    if (mounted.current) setLoadingModels(false)
  }

  const engine = (() => {
    if (!status) return tr('Checking this computer…')
    if (!status.installed && !status.answering) return tr('OmniRoute is not installed on this computer.')
    if (status.running) {
      return status.external
        ? tr('Running on {url} (started outside Codync).').replace('{url}', status.url)
        : tr('Running on {url}.').replace('{url}', status.url)
    }
    if (status.answering) {
      // Something holds the port but hasn't proved it is OmniRoute: the key never goes to it.
      return tr('Something answers on {url} but is not confirmed as OmniRoute.').replace('{url}', status.url)
    }
    if (status.starting) return tr('Starting on 127.0.0.1:{port}…').replace('{port}', String(status.port))
    return tr('Stopped. It starts on 127.0.0.1:{port} when a routed turn needs it.').replace(
      '{port}',
      String(status.port),
    )
  })()

  return (
    <VStack gap={10} className="settings-stack">
      <Field
        label={tr('OmniRoute')}
        detail={tr('A local gateway on this computer, on 127.0.0.1:20128, with its own dashboard and keys.')}
      >
        <ChoicePicker selection={settings.mode} options={modes} onChange={(mode) => update({ mode })} fits />
      </Field>

      {!supported && settings.mode !== 'off' ? (
        <Text size="caption" tone="attention">
          {tr('This agent cannot go through OmniRoute yet. Turn off OmniRoute or pick Claude Code, Codex or OpenCode.')}
        </Text>
      ) : null}

      {settings.mode === 'off' ? (
        <Text size="caption" tone="secondary">
          {tr('The bot uses its own agent and account.')}
        </Text>
      ) : null}
      {settings.mode === 'now' ? (
        <Text size="caption" tone="secondary">
          {tr('Every turn goes through OmniRoute from the start. OmniRoute chooses the provider and applies its own fallback.')}
        </Text>
      ) : null}
      {settings.mode === 'onQuota' ? (
        <Text size="caption" tone="secondary">
          {tr('Your account answers first. When it reaches its usage limit, runs out of credits or is rate limited, the bot continues on OmniRoute in the same chat, and comes back when the limit resets.')}
        </Text>
      ) : null}

      {settings.mode !== 'off' ? (
        <>
          <Field label={tr('Model or combo')} detail={tr('The model OmniRoute routes to. Empty uses auto.')}>
            <HStack gap={6}>
              {models.length ? (
                <select
                  className="field-box"
                  value={settings.model ?? 'auto'}
                  aria-label={tr('Model or combo')}
                  onChange={(event) => update({ model: event.target.value === 'auto' ? null : event.target.value })}
                >
                  <option value="auto">auto</option>
                  {settings.model && settings.model !== 'auto' && !models.includes(settings.model) ? (
                    <option value={settings.model}>{settings.model}</option>
                  ) : null}
                  {models.map((id) => (
                    <option key={id} value={id}>
                      {id}
                    </option>
                  ))}
                </select>
              ) : (
                <input
                  className="field-box"
                  value={settings.model ?? ''}
                  placeholder="auto"
                  spellCheck={false}
                  aria-label={tr('Model or combo')}
                  onChange={(event) => update({ model: event.target.value.trim() || null })}
                />
              )}
              <IconButton
                title={tr('Load models')}
                icon="arrow.clockwise"
                disabled={loadingModels || busy}
                onClick={() => void loadModels()}
              />
            </HStack>
            {modelsError ? (
              <Text size="caption" tone="attention">
                {modelsError}
              </Text>
            ) : null}
          </Field>

          <SwitchRow
            title={tr('Start it when needed')}
            detail={tr('The host starts OmniRoute the first time a routed turn needs it.')}
            on={settings.autostart}
            onChange={(autostart) => update({ autostart })}
          />

          <Field
            label={tr('Key')}
            detail={
              status?.keySaved
                ? status.keyWorks === false
                  ? tr('Saved, but OmniRoute did not accept it.')
                  : tr('Saved in this computer. It never leaves it.')
                : tr('Paste the key from OmniRoute’s dashboard, Endpoints.')
            }
          >
            <HStack gap={6}>
              <input
                className="field-box"
                type="password"
                value={key}
                placeholder={status?.keySaved ? tr('Replace the saved key') : tr('OmniRoute key')}
                spellCheck={false}
                aria-label={tr('OmniRoute key')}
                onChange={(event) => setKey(event.target.value)}
              />
              <Button
                kind="secondary"
                disabled={busy || !key.trim()}
                onClick={() => {
                  const value = key
                  setKey('')
                  void run(() => store.setOmniRouteKey(value))
                }}
              >
                {tr('Save key')}
              </Button>
              {status?.keySaved ? (
                <Button kind="secondary" disabled={busy} onClick={() => void run(() => store.clearOmniRouteKey())}>
                  {tr('Forget')}
                </Button>
              ) : null}
            </HStack>
          </Field>

          <HStack gap={8} align="center">
            <Text size="caption" tone="secondary" grow>
              {engine}
            </Text>
            <IconButton title={tr('Check again')} icon="arrow.clockwise" disabled={busy} onClick={() => void refresh()} />
            {status?.answering ? (
              <Button
                kind="secondary"
                disabled={busy}
                title={tr('Open the dashboard in a window of Codync')}
                onClick={() =>
                  void window.codync.services
                    .open('omniroute')
                    .then((result) => {
                      if (result === 'noAddress') setError(tr('Set OmniRoute’s address in Settings → Services.'))
                      if (result === 'offline') setError(tr('This computer isn’t answering.'))
                    })
                    .catch((reason: unknown) =>
                      setError(reason instanceof Error ? reason.message : String(reason)),
                    )
                }
              >
                {tr('Dashboard')}
              </Button>
            ) : null}
            {status?.running && !status.external ? (
              <Button kind="secondary" disabled={busy} onClick={() => void run(() => store.stopOmniRoute())}>
                {tr('Stop')}
              </Button>
            ) : status?.installed && !status.running && !status.starting && !status.answering ? (
              <Button kind="secondary" disabled={busy} onClick={() => void run(() => store.startOmniRoute())}>
                {tr('Start')}
              </Button>
            ) : null}
          </HStack>

          {status && !status.installed ? (
            <Field
              label={tr('Install OmniRoute')}
              detail={tr('It is a Node package, installed on this computer like any other tool: Codync does not run installers by itself. Then check again.')}
            >
              <HStack gap={6} align="center">
                <input
                  className="field-box"
                  readOnly
                  value={INSTALL}
                  aria-label={tr('Install command')}
                  onFocus={(event) => event.currentTarget.select()}
                />
                <Button
                  kind="secondary"
                  onClick={() => {
                    navigator.clipboard
                      ?.writeText(INSTALL)
                      .then(() => {
                        if (!mounted.current) return
                        setCopied(true)
                        if (copyTimer.current) clearTimeout(copyTimer.current)
                        copyTimer.current = setTimeout(() => setCopied(false), 2_000)
                      })
                      .catch((reason: unknown) =>
                        setError(reason instanceof Error ? reason.message : String(reason)),
                      )
                  }}
                >
                  {copied ? tr('Copied') : tr('Copy')}
                </Button>
                <Button
                  kind="secondary"
                  onClick={() =>
                    window.codync.app.openExternal('https://github.com/diegosouzapw/OmniRoute#-quick-start')
                  }
                >
                  {tr('Docs')}
                </Button>
              </HStack>
            </Field>
          ) : null}

          <Text size="caption" tone="tertiary">
            {tr('OmniRoute routes to third-party providers with their own terms. Codync does not create accounts or bypass their limits.')}
          </Text>
        </>
      ) : null}

      {status?.error ? (
        <Text size="caption" tone="secondary">
          {status.error}
        </Text>
      ) : null}

      {error ? (
        <Text size="caption" role="alert" tone="danger">
          {error}
        </Text>
      ) : null}
    </VStack>
  )
}
