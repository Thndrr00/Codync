import { useState } from 'react'
import type { N8nState } from '@shared/models'
import { Button, CardSection, Spinner, ValueRow } from '../../components/Controls'
import { HStack, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useTr } from '../../lib/use-language'
import { useStore } from '../../store/context'
import { errorText } from './parts'

/**
 * n8n's own updates: a newer tag is built from the person's clone in a separate folder, tested and
 * then switched. Workflows and credentials live in Codync's n8n data folder, so they stay put.
 */
export function N8nUpdateSection({ live, online }: { live: N8nState | null; online: boolean }) {
  const store = useStore()
  const tr = useTr()
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const update = live?.update
  const working = !!update && update.phase !== 'idle' && update.phase !== 'error'

  const act = async (method: string, body: object, timeout = 30_000) => {
    setBusy(true)
    setError(null)
    try {
      await (await store.ready()).call(method, body, timeout)
    } catch (e) {
      setError(errorText(e))
    } finally {
      setBusy(false)
    }
  }

  return (
    <CardSection
      title="Updates"
      footer="Builds a newer n8n from the same git clone in its own folder, tests it, then switches. Workflows, credentials and the database stay in Codync's n8n data folder."
    >
      <ValueRow label="Installed" detail={update?.installed ?? tr('Unknown')} />
      <ValueRow label="Latest" detail={update?.latest ?? tr('Not checked yet')}>
        <Button kind="secondary" disabled={busy || working || !online || !update?.manageable} onClick={() => void act('n8nUpdateCheck', {})}>
          {tr('Check now')}
        </Button>
      </ValueRow>
      {update?.available && update.latest ? (
        <div className="settings-row">
          <Text tone="secondary">{tr('A newer n8n is on the source’s origin. The build runs while the instance keeps working.')}</Text>
          <Button disabled={busy || working || !online} onClick={() => void act('n8nUpdateApply', { version: update.latest }, 2 * 60 * 60_000)}>
            {tr(`Update to ${update.latest}`)}
          </Button>
        </div>
      ) : null}
      {update && !update.manageable ? (
        <Text tone="secondary">
          {tr('This install folder isn’t a git clone, so Codync can’t build a newer version from it.')}
        </Text>
      ) : null}
      {working ? (
        <HStack gap={8}>
          <Spinner size={14} />
          <Text tone="secondary">{phaseText(update.phase, tr)}</Text>
        </HStack>
      ) : null}
      {error || update?.error ? (
        <Text size="footnote" tone="danger" className="fade-in">
          {error ?? update?.error}
        </Text>
      ) : null}
      {(update?.versions ?? []).length > 0 ? (
        <VStack gap={2}>
          {update?.versions.map((version) => (
            <ValueRow
              key={version.path}
              label={version.version}
              detail={version.current ? tr('Running') : null}
            >
              {version.current ? null : (
                <Button
                  kind="secondary"
                  disabled={busy || working || !online}
                  onClick={() => void act('n8nUpdateUse', { version: version.version }, 5 * 60_000)}
                >
                  {tr('Use')}
                </Button>
              )}
            </ValueRow>
          ))}
        </VStack>
      ) : null}
    </CardSection>
  )
}

function phaseText(phase: string, tr: (text: string) => string): string {
  switch (phase) {
    case 'checking': return tr('Checking the source’s tags…')
    case 'fetching': return tr('Fetching the new tag…')
    case 'installing': return tr('Installing the new n8n…')
    case 'compiling': return tr('Building n8n… this is the long step.')
    case 'testing': return tr('Starting the new build on a temporary folder…')
    case 'backing up': return tr('Backing up n8n’s data before switching…')
    case 'switching': return tr('Switching to the new build…')
    default: return tr('Working…')
  }
}
