import { useEffect, useState } from 'react'
import type { OpenDesignState, OpenDesignUpdateState } from '@shared/design'
import { bytesText } from '@shared/health'
import { Button, CardSection, DropdownMenu, Spinner, Switch, ValueRow } from '../../components/Controls'
import { HStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useTr } from '../../lib/use-language'
import { useStore } from '../../store/context'
import { errorText } from './parts'

/** The phases an install is in while it works; the card shows a spinner through them. */
const WORKING: readonly string[] = ['checking', 'downloading', 'verifying', 'unpacking', 'backingUp', 'testing', 'switching']

/**
 * Settings → OpenDesign → Updates: the channel and minor pin the managed studio updates from
 * (`openDesignUpdatePolicy`), a check against OpenDesign's releases (`openDesignUpdateCheck`) and
 * an install that only switches the running version once the new build has answered
 * (`openDesignUpdateApply`). The host reports progress and the last error in `opendesign.update`,
 * so the card follows its events while a download runs.
 */
export function OpenDesignUpdateSection({
  live,
  online,
  onState,
}: {
  live: OpenDesignState | null
  online: boolean
  onState: (next: OpenDesignState) => void
}) {
  const store = useStore()
  const tr = useTr()
  const [update, setUpdate] = useState<OpenDesignUpdateState | null>(live?.update ?? null)
  const [pin, setPin] = useState(live?.update?.minorPin ?? '')
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState<string | null>(null)

  // The store's copy comes from the events stream; the host repeats the updater in every one.
  useEffect(() => {
    const next = live?.update
    if (!next) return
    setUpdate(next)
    setPin((current) => (current === '' ? (next.minorPin ?? '') : current))
  }, [live?.update])

  useEffect(() => {
    let alive = true
    void (async () => {
      try {
        const policy = await (await store.ready()).call<OpenDesignUpdateState | null>('openDesignUpdatePolicy', {})
        if (!alive || !policy) return
        setUpdate(policy)
        setPin(policy.minorPin ?? '')
      } catch {
        // An older host has no updater: the section stays out of the card.
      }
    })()
    return () => {
      alive = false
    }
  }, [store])

  const savePolicy = (body: Record<string, unknown>) =>
    store.ready().then(async (client) => {
      setBusy(true)
      setError(null)
      try {
        const next = await client.call<OpenDesignUpdateState | null>('setOpenDesignUpdatePolicy', body)
        if (next) {
          setUpdate(next)
          setPin(next.minorPin ?? '')
        }
      } catch (e) {
        setError(errorText(e))
      } finally {
        setBusy(false)
      }
    })

  const check = () =>
    store.ready().then(async (client) => {
      setBusy(true)
      setError(null)
      try {
        const next = await client.call<OpenDesignUpdateState | null>('openDesignUpdateCheck', {}, 30_000)
        if (next) setUpdate(next)
      } catch (e) {
        setError(errorText(e))
      } finally {
        setBusy(false)
      }
    })

  const apply = (version: string) =>
    store.ready().then(async (client) => {
      setBusy(true)
      setError(null)
      try {
        const next = await client.call<OpenDesignState>('openDesignUpdateApply', { version }, 600_000)
        onState(next)
        try {
          const policy = await client.call<OpenDesignUpdateState | null>('openDesignUpdatePolicy', {})
          if (policy) setUpdate(policy)
        } catch {
          // The state that came back already names the version now running.
        }
      } catch (e) {
        setError(errorText(e))
      } finally {
        setBusy(false)
      }
    })

  const lastError = error ?? update?.error ?? null
  const phase = update?.phase ?? 'idle'
  const working = busy || WORKING.includes(phase)
  const channel = update?.channel === 'prerelease' ? tr('Prerelease') : tr('Stable')
  const notes = update?.notes?.trim() ?? ''
  const latest = update?.latest ?? null
  const installer = update?.asset?.manual && update.asset ? update.asset : null

  // A host without the updater keeps the card off; the studio still starts and rolls back locally.
  if (!update) return null

  return (
    <CardSection
      title="Updates"
      footer="The studio updates from OpenDesign's releases. Each download is checked against the release's SHA-256, unpacked away from the running build, and started with its own health check before it becomes the version in use."
    >
      <ValueRow label="Channel" detail={channel}>
        <DropdownMenu
          title={tr('Choose the channel the studio updates from')}
          items={() => [
            { title: tr('Stable'), action: () => void savePolicy({ channel: 'stable' }) },
            { title: tr('Prerelease'), action: () => void savePolicy({ channel: 'prerelease' }) },
          ]}
        >
          <Button kind="secondary" disabled={busy || !online}>
            {tr('Change…')}
          </Button>
        </DropdownMenu>
      </ValueRow>
      <ValueRow label="Minor version pin" detail={update?.minorPin ?? tr('None')}>
        <HStack gap={6}>
          <input
            className="port-field"
            aria-label="Minor version pin"
            placeholder="0.13"
            value={pin}
            disabled={busy || !online}
            onChange={(e) => setPin(e.target.value)}
          />
          <Button
            kind="secondary"
            disabled={busy || !online || pin.trim() === (update?.minorPin ?? '')}
            onClick={() => void savePolicy({ minorPin: pin.trim() || null })}
          >
            {tr('Save')}
          </Button>
        </HStack>
      </ValueRow>
      <Switch
        on={update?.auto ?? false}
        onChange={(on) => void savePolicy({ auto: on })}
        disabled={busy || !online}
        label="Update automatically"
      >
        {tr('Check once a day and install a patch or minor release, never a major one')}
      </Switch>
      <ValueRow label="Latest version" detail={latest ?? tr('Not checked yet')}>
        <HStack gap={6}>
          <Button kind="secondary" disabled={busy || !online} onClick={() => void check()}>
            {tr('Check now')}
          </Button>
          {update?.available && latest ? (
            installer ? (
              <HStack gap={6}>
                <Button
                  kind="secondary"
                  disabled={busy || !online}
                  onClick={() => {
                    const safe = URL.canParse(installer.url) ? new URL(installer.url) : null
                    if (safe?.protocol === 'https:') window.codync.app.openExternal(installer.url)
                  }}
                >
                  {tr('Download installer')}
                </Button>
                <Button kind="secondary" onClick={() => window.codync.app.copy(installer.url)}>
                  {tr('Copy link')}
                </Button>
              </HStack>
            ) : (
              <Button disabled={busy || !online} onClick={() => void apply(latest)}>
                {tr('Update to {version}').replace('{version}', latest)}
              </Button>
            )
          ) : null}
        </HStack>
      </ValueRow>
      <ValueRow
        label="Last checked"
        detail={update?.checkedAt ? new Date(update.checkedAt).toLocaleString() : tr('Not checked yet')}
      />
      {update?.asset ? (
        <ValueRow
          label="Download"
          detail={[
            update.asset.name,
            bytesText(update.asset.size),
            update.asset.checksum ? tr('SHA-256') : tr('No checksum'),
          ]
            .filter(Boolean)
            .join(' · ')}
        />
      ) : null}
      {installer ? (
        <Text size="caption" tone="secondary">
          {tr(
            'This release ships a desktop installer instead of a daemon archive. Download and install it, then point Settings → OpenDesign at the installed folder.',
          )}
        </Text>
      ) : null}
      {working ? (
        <HStack gap={8}>
          <Spinner size={14} />
          <Text tone="secondary">{tr(phaseText(phase, busy))}</Text>
        </HStack>
      ) : null}
      {notes ? (
        <Text size="caption" tone="secondary" className="settings-code settings-output">
          {notes.length > 600 ? `${notes.slice(0, 600)}…` : notes}
        </Text>
      ) : null}
      {lastError ? (
        <Text size="footnote" tone="danger" className="fade-in">
          {lastError}
        </Text>
      ) : null}
    </CardSection>
  )
}

/** What the card says while an install works. */
function phaseText(phase: string, busy: boolean): string {
  switch (phase) {
    case 'checking':
      return 'Checking for updates…'
    case 'downloading':
      return 'Downloading the update…'
    case 'verifying':
      return 'Verifying the download…'
    case 'unpacking':
      return 'Unpacking the update…'
    case 'backingUp':
      return 'Backing up the studio’s data…'
    case 'testing':
      return 'Testing the new version…'
    case 'switching':
      return 'Restarting OpenDesign…'
    default:
      return busy ? 'Working…' : ''
  }
}
