import { useEffect, useState } from 'react'
import type { Artifact } from '@shared/artifacts'
import type {
  ArtifactAudit,
  ArtifactAuditIssue,
  ArtifactMetricDeltas,
  ArtifactMetrics,
  ArtifactMetricsReport,
  ArtifactVisualBatch,
} from '@shared/artifact-audit'
import { Button, Spinner } from '../../components/Controls'
import { ModalHeader, Sheet, SheetPage } from '../../components/Overlay'
import { HStack, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useTr } from '../../lib/use-language'
import { useStore } from '../../store/context'
import { byteCount } from '../thread/Attachments'

const message = (error: unknown) => (error instanceof Error ? error.message : String(error))

/**
 * An artifact's audit: axe-core's accessibility findings (or the host's lint, when axe-core isn't vendored) with the
 * element each one is about, the page's measured weight and paint, and how the bot's artifacts compare with their
 * baselines. Everything is read from the artifact as it renders; nothing here changes it.
 */
export function ArtifactAuditSheet({ artifact, onClose }: { artifact: Artifact; onClose: () => void }) {
  const tr = useTr()
  const store = useStore()
  const [audit, setAudit] = useState<ArtifactAudit | null>(null)
  const [report, setReport] = useState<ArtifactMetricsReport | null>(null)
  const [batch, setBatch] = useState<ArtifactVisualBatch | null>(null)
  const [comparing, setComparing] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const [round, setRound] = useState(0)
  useEffect(() => {
    let live = true
    setAudit(null)
    setReport(null)
    setError(null)
    Promise.all([
      store.artifacts.audit(store.client, artifact),
      store.artifacts.measure(store.client, artifact),
    ]).then(
      ([audit, report]) => live && (setAudit(audit), setReport(report)),
      (e: unknown) => live && setError(message(e)),
    )
    return () => {
      live = false
    }
  }, [store, store.client, artifact, round])
  const compare = () => {
    setComparing(true)
    setError(null)
    store.artifacts.visualTestAll(store.client, artifact.botId).then(
      (answer) => setBatch(answer),
      (e: unknown) => setError(message(e)),
    ).finally(() => setComparing(false))
  }
  return (
    <Sheet open onClose={onClose} width={620}>
      <SheetPage>
        <ModalHeader title={tr('Audit')} subtitle={artifact.title} onClose={onClose} closeTitle={tr('Close')} />
        {error ? (
          <VStack gap={10}>
            <Text size="caption" tone="danger" role="alert">{error}</Text>
            <HStack justify="flex-end">
              <Button kind="secondary" onClick={() => setRound((n) => n + 1)}>{tr('Try again')}</Button>
            </HStack>
          </VStack>
        ) : audit === null || report === null ? (
          <HStack gap={8}>
            <Spinner size={16} />
            <Text size="callout" tone="secondary">{tr('Auditing the artifact…')}</Text>
          </HStack>
        ) : (
          <VStack gap={24}>
            <Issues audit={audit} />
            <Metrics report={report} />
            <HStack gap={10}>
              <Button disabled={comparing} onClick={compare}>
                {comparing ? tr('Comparing…') : tr('Compare every artifact')}
              </Button>
              <Button kind="secondary" onClick={() => setRound((n) => n + 1)}>{tr('Audit again')}</Button>
            </HStack>
            {batch ? <VisualBatch batch={batch} /> : null}
          </VStack>
        )}
      </SheetPage>
    </Sheet>
  )
}

/** The merged findings, errors first, each naming the element it is about. */
function Issues({ audit }: { audit: ArtifactAudit }) {
  const tr = useTr()
  const issues = [...audit.issues].sort((left, right) => rank(left) - rank(right))
  const errors = issues.filter((issue) => issue.level === 'error').length
  return (
    <VStack gap={8}>
      <Text size="caption" tone="secondary" weight="semibold">{tr('Accessibility')}</Text>
      <Text size="caption2" tone="tertiary">
        {audit.source === 'axe'
          ? `${errors} ${tr(errors === 1 ? 'error' : 'errors')} · ${issues.length} ${tr('findings')} · axe-core`
          : tr("axe-core isn't installed on this computer, so the host's own lint answered.")}
      </Text>
      {issues.length === 0 ? (
        <Text size="callout" tone="secondary">{tr('Nothing to fix: the page passes this audit.')}</Text>
      ) : (
        <VStack gap={6} className="artifact-audit-issues">
          {issues.map((issue, index) => (
            <VStack key={index} gap={2} className="artifact-audit-issue">
              <HStack gap={8}>
                <Text size="caption2" tone={issue.level === 'error' ? 'danger' : 'attention'} weight="semibold">
                  {tr(issue.level === 'error' ? 'Error' : 'Warning')}
                </Text>
                <Text size="caption" weight="medium" grow truncate title={issue.rule}>{issue.rule}</Text>
                <Text size="caption2" tone="tertiary">{issue.source}</Text>
              </HStack>
              <Text size="callout" tone="secondary">{issue.message}</Text>
              {issue.selector ? (
                <Text size="caption2" tone="tertiary" truncate title={issue.selector} mono>
                  {issue.selector}
                </Text>
              ) : null}
            </VStack>
          ))}
        </VStack>
      )}
    </VStack>
  )
}

/** Errors before warnings, then the order the audit answered in. */
function rank(issue: ArtifactAuditIssue) {
  return issue.level === 'error' ? 0 : 1
}

/** What the rendered page weighs and when its largest content drew, with the change since the last run. */
function Metrics({ report }: { report: ArtifactMetricsReport }) {
  const tr = useTr()
  if (report.metrics === null) {
    return (
      <VStack gap={6}>
        <Text size="caption" tone="secondary" weight="semibold">{tr('Page metrics')}</Text>
        <Text size="callout" tone="secondary">{tr('No run is stored for this artifact yet.')}</Text>
      </VStack>
    )
  }
  return (
    <VStack gap={6}>
      <Text size="caption" tone="secondary" weight="semibold">{tr('Page metrics')}</Text>
      {rows(report.metrics, report.deltas).map((row) => (
        <HStack key={row.key} gap={10} className="artifact-audit-row">
          <Text size="callout" tone="secondary" grow>{tr(row.label)}</Text>
          {row.delta ? <Text size="caption2" tone="tertiary">{row.delta}</Text> : null}
          <Text size="callout" weight="medium">{row.value}</Text>
        </HStack>
      ))}
      {report.deltas ? (
        <Text size="caption2" tone="tertiary">
          {tr('Compared with the previous time this artifact was measured.')}
        </Text>
      ) : (
        <Text size="caption2" tone="tertiary">{tr('This is the first measurement; the next one shows what changed.')}</Text>
      )}
    </VStack>
  )
}

type Row = { key: string; label: string; value: string; delta: string | null }

/** One table row per number the host keeps, its change signed and in the same unit. */
function rows(metrics: ArtifactMetrics, deltas: ArtifactMetricDeltas | null): Row[] {
  return [
    { key: 'bytes', label: 'Transferred', value: byteCount(metrics.bytes), delta: change(deltas?.bytes, byteCount) },
    { key: 'nodes', label: 'DOM elements', value: String(metrics.nodes), delta: change(deltas?.nodes, String) },
    {
      key: 'images',
      label: 'Images',
      value: `${metrics.images} · ${byteCount(metrics.imageBytes)}`,
      delta: change(deltas?.images, String),
    },
    { key: 'fonts', label: 'Fonts', value: String(metrics.fonts), delta: change(deltas?.fonts, String) },
    {
      key: 'lcp',
      label: 'Largest contentful paint',
      value: metrics.lcp ? `${Math.round(metrics.lcp)} ms` : '—',
      delta: change(deltas?.lcp, (value) => `${Math.round(value)} ms`),
    },
  ]
}

/** `+500 B` or `-3`; no change is no note at all. */
function change(delta: number | undefined, format: (value: number) => string) {
  if (!delta) return null
  return `${delta > 0 ? '+' : '-'}${format(Math.abs(delta))}`
}

/** Every artifact that moved from its baseline, most changed first, and what the batch covered. */
function VisualBatch({ batch }: { batch: ArtifactVisualBatch }) {
  const tr = useTr()
  const store = useStore()
  const title = (id: string) => store.artifacts.byId.get(id)?.title ?? id.slice(0, 8)
  return (
    <VStack gap={6}>
      <Text size="caption" tone="secondary" weight="semibold">{tr('Visual tests')}</Text>
      <Text size="caption2" tone="tertiary">
        {`${batch.total} ${tr('artifacts compared')}`}
        {batch.stored ? ` · ${batch.stored} ${tr('new baselines stored')}` : ''}
      </Text>
      {batch.changed.length === 0 ? (
        <Text size="callout" tone="secondary">{tr('Every artifact matches its baseline.')}</Text>
      ) : (
        batch.changed.map((entry) => (
          <HStack key={entry.artifactId} gap={10} className="artifact-audit-row">
            <Text size="callout" grow truncate>{title(entry.artifactId)}</Text>
            <Text size="caption" tone="attention">{`${entry.percent}% ${tr('changed')}`}</Text>
          </HStack>
        ))
      )}
      {batch.failed.map((entry) => (
        <Text key={entry.artifactId} size="caption2" tone="danger">
          {`${title(entry.artifactId)}: ${entry.error}`}
        </Text>
      ))}
    </VStack>
  )
}
