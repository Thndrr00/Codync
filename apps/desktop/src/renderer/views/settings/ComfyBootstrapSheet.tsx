import { useEffect, useState } from 'react'
import type { ComfyBootstrapPlan, ComfyState } from '@shared/models'
import { Button, CardForm, CardSection, Spinner, Switch, ValueRow } from '../../components/Controls'
import { Icon } from '../../components/Icon'
import { Sheet } from '../../components/Overlay'
import { HStack, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { lastPathComponent } from '../../lib/path'
import { useTr } from '../../lib/use-language'
import { useStore } from '../../store/context'
import { FolderPicker } from '../../components/FolderPicker'
import { errorText } from './parts'

/** Which step the first-run wizard shows: what it will do, where, and doing it. */
type Step = 'plan' | 'folder' | 'install'

/**
 * ComfyUI's first run: what Codync would download, the checksum that must match, then the phases of
 * the install itself. The release and its commit come from the host, so a phone or the terminal and
 * this wizard all describe the same download.
 */
export function ComfyBootstrapSheet({
  open,
  onClose,
  live,
  onLive,
}: {
  open: boolean
  onClose: () => void
  live: ComfyState | null
  onLive: (state: ComfyState) => void
}) {
  const store = useStore()
  const tr = useTr()
  const [plan, setPlan] = useState<ComfyBootstrapPlan | null>(null)
  const [step, setStep] = useState<Step>('plan')
  const [path, setPath] = useState<string | null>(null)
  const [picking, setPicking] = useState(false)
  const [dependencies, setDependencies] = useState(false)
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const [note, setNote] = useState<string | null>(null)

  useEffect(() => {
    if (!open) return
    setPlan(null)
    setStep('plan')
    setError(null)
    setNote(null)
    setBusy(false)
    void store
      .ready()
      .then((client) => client.call<ComfyBootstrapPlan>('comfyBootstrap', {}, 60_000))
      .then((answer) => {
        setPlan(answer)
        setPath(answer.target ?? null)
      })
      .catch((e) => setError(errorText(e)))
  }, [open, store])

  const install = () => {
    setStep('install')
    setBusy(true)
    setError(null)
    setNote(null)
    void store
      .ready()
      .then((client) =>
        client.call<{ bootstrap: ComfyBootstrapPlan; state: ComfyState }>(
          'comfyBootstrapInstall',
          { path: path ?? undefined, installDependencies: dependencies },
          60 * 60_000,
        ),
      )
      .then(async (answer) => {
        onLive(answer.state)
        setPlan(answer.bootstrap)
        setNote(tr('ComfyUI is in place and connected to this computer.'))
      })
      .catch((e) => setError(errorText(e)))
      .finally(() => setBusy(false))
  }

  const installPackages = () => {
    setStep('install')
    setBusy(true)
    setError(null)
    void store
      .ready()
      .then((client) => client.call<{ bootstrap: ComfyBootstrapPlan }>('comfyBootstrapDependencies', {}, 60 * 60_000))
      .then((answer) => {
        setPlan(answer.bootstrap)
        setNote(tr("ComfyUI's packages are installed. Start it when you're ready."))
      })
      .catch((e) => setError(errorText(e)))
      .finally(() => setBusy(false))
  }

  const phase = plan?.phase ?? 'idle'
  const installed = live?.path != null

  return (
    <Sheet open={open} onClose={onClose} width={560} height={640}>
      <CardForm>
        <CardSection
          title="Set up ComfyUI"
          footer="Codync downloads ComfyUI, checks it, and points Settings at it. Your models and workflows stay in the checkout; nothing is uploaded."
        >
          {!plan && !error ? (
            <HStack gap={8}>
              <Spinner size={13} />
              <Text tone="secondary">{tr("Reading ComfyUI's newest release…")}</Text>
            </HStack>
          ) : null}
          {plan && step === 'plan' ? (
            <>
              {plan.available ? (
                <>
                  <ValueRow label="Release" detail={plan.release ? `${plan.release.tag}${plan.release.version && plan.release.version !== plan.release.tag ? ` (${plan.release.version})` : ''}` : null} />
                  <ValueRow label="Method" detail={plan.method === 'archive' ? tr('Pinned archive') : tr('Git clone of the release tag')} />
                  <ValueRow label="Checksum" detail={plan.checksum ?? null} />
                  <ValueRow label="Folder" detail={path ? lastPathComponent(path) : null}>
                    <Button kind="secondary" disabled={busy} onClick={() => setPicking(true)}>{tr('Change…')}</Button>
                  </ValueRow>
                  <Switch on={dependencies} onChange={setDependencies} label="Packages">
                    {tr("Also install its Python packages (creates .venv; downloads several GB)")}
                  </Switch>
                  <HStack gap={8} align="center">
                    <Icon name={plan.checks?.git ? 'checkmark.circle' : 'exclamationmark.triangle'} size={13} />
                    <Text size="caption" tone={plan.checks?.git ? 'secondary' : 'danger'}>
                      {plan.checks?.git
                        ? tr('Git is ready for the download.')
                        : tr('Git is missing; pin an archive or install git first.')}
                    </Text>
                  </HStack>
                  <HStack gap={8} align="center">
                    <Icon name={plan.checks?.python ? 'checkmark.circle' : 'exclamationmark.triangle'} size={13} />
                    <Text size="caption" tone={plan.checks?.python ? 'secondary' : 'danger'}>
                      {plan.checks?.python
                        ? `${tr('Python:')} ${plan.checks.python}`
                        : tr('Python 3.10 or newer is needed to run ComfyUI.')}
                    </Text>
                  </HStack>
                  <HStack gap={6}>
                    <Button disabled={busy || !path || (plan.method === 'git' && !plan.checks?.git)} onClick={install}>
                      {tr('Download and set up')}
                    </Button>
                    <Button kind="secondary" onClick={onClose}>{tr('Not now')}</Button>
                  </HStack>
                </>
              ) : (
                <>
                  <Text size="caption" tone="secondary">{plan.message ?? tr("A download isn't offered on this computer.")}</Text>
                  <ValueRow label="Folder" detail={path ? lastPathComponent(path) : null}>
                    <Button kind="secondary" disabled={busy} onClick={() => setPicking(true)}>{tr('Choose…')}</Button>
                  </ValueRow>
                  <HStack gap={6}>
                    <Button kind="secondary" onClick={onClose}>{tr('Close')}</Button>
                  </HStack>
                </>
              )}
            </>
          ) : null}

          {plan && step === 'install' ? (
            <BootstrapProgress plan={plan} busy={busy} error={error} installed={installed} onStart={installPackages} />
          ) : null}

          {error ? <Text size="footnote" tone="danger" className="fade-in">{error}</Text> : null}
          {note ? <Text size="footnote" tone="secondary" className="fade-in">{note}</Text> : null}
          {busy && step === 'install' ? (
            <HStack gap={8}>
              <Spinner size={13} />
              <Text size="caption" tone="secondary">{tr('Working… this can take a few minutes.')}</Text>
            </HStack>
          ) : null}
          {installed && step !== 'install' ? (
            <Text size="caption" tone="secondary">{tr('This computer already has a ComfyUI checkout; downloading again replaces it.')}</Text>
          ) : null}
        </CardSection>
      </CardForm>
      <Sheet open={picking} onClose={() => setPicking(false)} width={460} height={520}>
        <FolderPicker
          start={path ?? store.hello?.home ?? null}
          onPick={(chosen) => {
            setPicking(false)
            setPath(chosen)
          }}
        />
      </Sheet>
    </Sheet>
  )
}

/** The phases of one first-run install, then whether to add its Python packages. */
function BootstrapProgress({
  plan,
  busy,
  error,
  installed,
  onStart,
}: {
  plan: ComfyBootstrapPlan
  busy: boolean
  error: string | null
  installed: boolean
  onStart: () => void
}) {
  const tr = useTr()
  const phases = ['checking', 'cloning', 'downloading', 'verifying', 'unpacking', 'dependencies', 'done']
  const current = phases.indexOf(plan.phase)
  const stopped = plan.phase === 'failed' || error !== null
  return (
    <>
      <VStack gap={4}>
        {phases.map((phase, index) => (
          <HStack key={phase} gap={8} align="center">
            <Icon
              name={stopped && index === current ? 'xmark.circle' : index < current ? 'checkmark.circle.fill' : phase === plan.phase && busy ? 'arrow.triangle.2.circlepath' : 'circle'}
              size={13}
            />
            <Text size="caption" tone={index <= current ? 'text' : 'tertiary'}>{tr(phaseLabel(phase))}</Text>
          </HStack>
        ))}
      </VStack>
      {plan.phase === 'failed' ? <Text size="caption" tone="danger">{plan.error ?? error}</Text> : null}
      {installed ? (
        <HStack gap={6}>
          <Button kind="secondary" disabled={busy} onClick={onStart}>{tr('Install Python packages')}</Button>
        </HStack>
      ) : null}
    </>
  )
}

function phaseLabel(phase: string): string {
  switch (phase) {
    case 'checking':
      return 'Check the release'
    case 'cloning':
      return 'Clone the release tag'
    case 'downloading':
      return 'Download the archive'
    case 'verifying':
      return 'Verify the checksum'
    case 'unpacking':
      return 'Put the checkout in place'
    case 'dependencies':
      return 'Install Python packages'
    case 'done':
      return 'Ready'
    case 'failed':
      return 'Did not finish'
    default:
      return 'Waiting'
  }
}
