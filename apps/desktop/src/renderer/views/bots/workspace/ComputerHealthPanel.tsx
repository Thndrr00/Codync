import { useEffect, useMemo } from 'react'
import { Button } from '../../../components/Controls'
import { HStack, VStack } from '../../../components/Stack'
import { Text } from '../../../components/Text'
import { ErrorText } from '../../marketplace/pieces'
import { useModel } from '../../../lib/observable'
import { useTr } from '../../../lib/use-language'
import type { BotStore } from '../../../store/bot-store'
import { ComputerHealthStore } from '../../../store/computer-health-store'
import { byteCount } from '../../../store/workspace-tools'
import { ApprovalDialog } from './ApprovalDialog'
import './workspace-tools.css'

function stateText(state: unknown): string {
  if (typeof state === 'string') return state
  if (state && typeof state === 'object') {
    const record = state as Record<string, unknown>
    return String(record.state ?? record.status ?? (record.enabled === true ? 'enabled' : 'stopped'))
  }
  return 'unknown'
}

/** CPU, memory, disk per service, the ports in use, large files, and reviewed cleanup. */
export function ComputerHealthPanel({ botId, store }: { botId: string; store: BotStore }) {
  const tr = useTr()
  const model = useModel(useMemo(() => new ComputerHealthStore(botId, () => store.ready()), [botId, store]))
  useEffect(() => {
    void model.load()
  }, [model])
  const panel = model.panel
  const used = panel?.health.ramUsedPercent
  const diskUsed = panel?.diskTotal && panel.diskFree !== undefined ? Math.max(0, panel.diskTotal - panel.diskFree) : null
  return <VStack gap={12} className="workspace-panel">
    <HStack gap={8}>
      <Button kind="secondary" disabled={model.loading} onClick={() => void model.load(true)}>{tr('Refresh')}</Button>
      <Button disabled={model.busy || !model.chosen.size} onClick={() => void model.clean()}>{tr('Clean selected')}</Button>
    </HStack>
    {panel ? <>
      <HStack gap={10} wrap className="workspace-health-summary">
        <VStack gap={1}><Text size="caption" tone="secondary">{tr('Memory')}</Text><Text weight="semibold">{used !== undefined ? `${used}%` : '—'}</Text></VStack>
        <VStack gap={1}><Text size="caption" tone="secondary">{tr('CPU')}</Text><Text weight="semibold">{typeof panel.health.cpu === 'number' ? `${Math.round(panel.health.cpu)}%` : '—'}</Text></VStack>
        <VStack gap={1}><Text size="caption" tone="secondary">{tr('Disk')}</Text><Text weight="semibold">{diskUsed !== null ? `${byteCount(diskUsed)} / ${byteCount(panel.diskTotal ?? 0)}` : '—'}</Text></VStack>
        <VStack gap={1}><Text size="caption" tone="secondary">{tr('Level')}</Text><Text weight="semibold">{String(panel.health.level ?? 'normal')}</Text></VStack>
      </HStack>
      <VStack gap={5}>
        <Text weight="semibold">{tr('Services')}</Text>
        {panel.services.map((service) => <HStack key={service.id} gap={8} className="workspace-health-row">
          <Text size="caption" grow>{service.name}</Text>
          <Text size="caption" tone="secondary">{stateText(service.state)}{service.pid ? ` · pid ${service.pid}` : ''}{service.rss ? ` · ${byteCount(service.rss)}` : ''}</Text>
        </HStack>)}
      </VStack>
      <VStack gap={5}>
        <Text weight="semibold">{tr('Disk by service')}</Text>
        {panel.disk.services.map((entry) => <HStack key={entry.id} gap={8}>
          <Text size="caption" grow truncate>{entry.label}</Text>
          <Text size="caption" tone="secondary">{byteCount(entry.bytes)}</Text>
          <Text size="caption2" tone="tertiary" truncate>{entry.path}</Text>
        </HStack>)}
      </VStack>
      <VStack gap={4}>
        <Text weight="semibold">{tr('Ports in use')}</Text>
        {panel.ports.note ? <Text size="caption" tone="tertiary">{panel.ports.note}</Text> : null}
        {panel.ports.ports.map((port) => <HStack key={`${port.address}:${port.port}:${port.pid ?? 0}`} gap={8}>
          <Text size="caption" grow>{port.address}:{port.port ?? '—'}</Text>
          <Text size="caption" tone="secondary">{port.process ?? tr('unknown process')}{port.pid ? ` · ${port.pid}` : ''}</Text>
        </HStack>)}
        {!panel.ports.ports.length && !panel.ports.note ? <Text size="caption" tone="tertiary">{tr('No listening ports reported.')}</Text> : null}
      </VStack>
      <VStack gap={4}>
        <Text weight="semibold">{tr('Largest files in the workspace')}</Text>
        {panel.largeFiles.map((file) => <HStack key={file.path} gap={8}>
          <Text size="caption" grow truncate>{file.path}</Text>
          <Text size="caption" tone="secondary">{byteCount(file.size)}</Text>
        </HStack>)}
        {!panel.largeFiles.length ? <Text size="caption" tone="tertiary">{tr('No workspace file is larger than 10 MB.')}</Text> : null}
      </VStack>
      <VStack gap={5} className="workspace-cleanup">
        <HStack gap={8}>
          <Text weight="semibold" grow>{tr('Safe cleanup')}</Text>
          <Text size="caption" tone="secondary">{byteCount(panel.cleanup.bytes)}</Text>
          <Button kind="secondary" disabled={!panel.cleanup.candidates.length} onClick={() => model.chooseAll()}>{model.chosen.size === panel.cleanup.candidates.length ? tr('Clear') : tr('Select all')}</Button>
        </HStack>
        {panel.cleanup.candidates.map((candidate) => <label key={candidate.id} className="workspace-diff-row">
          <input type="checkbox" checked={model.chosen.has(candidate.id)} onChange={() => model.toggle(candidate.id)} />
          <VStack gap={1} grow>
            <Text size="caption" truncate>{candidate.label}: {candidate.name}</Text>
            <Text size="caption2" tone="tertiary" truncate>{candidate.path}</Text>
          </VStack>
          <Text size="caption" tone="secondary">{byteCount(candidate.size)}</Text>
        </label>)}
        {!panel.cleanup.candidates.length ? <Text size="caption" tone="tertiary">{tr('Nothing to clean: no old snapshots, stale uploads or large files.')}</Text> : null}
        <Text size="caption" tone="tertiary">{tr('Old snapshots keep the ten newest. Nothing is deleted until you approve the exact list.')}</Text>
      </VStack>
    </> : null}
    {model.loading && !panel ? <Text tone="secondary">{tr('Reading this computer…')}</Text> : null}
    {model.error ? <ErrorText text={model.error} /> : null}
    {model.notice ? <Text role="status" size="caption" tone="secondary">{model.notice}</Text> : null}
    <ApprovalDialog pending={model.pending} busy={model.busy} onApprove={() => void model.resolve(true)} onCancel={() => model.cancelApproval()} />
  </VStack>
}
