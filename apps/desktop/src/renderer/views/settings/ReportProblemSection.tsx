import { useEffect, useState } from 'react'
import { Button, CardSection, Spinner, Switch } from '../../components/Controls'
import { HStack, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useTr } from '../../lib/use-language'
import { reportState } from '../../lib/report-state'
import { useApp } from '../../store/context'
import { errorText } from './parts'

interface Preview {
  versions: { host: string; app: string }
  platform: string
  correlation: Record<string, unknown>
  diagnostics: { log?: string[]; [key: string]: unknown }
  errors: unknown[]
}

interface Report {
  id: string
  at: number
  state: string
  attempts?: number
  nextAttemptAt?: number | null
  lastError?: string | null
  kind: string
  description: string
  screenshot?: { format: string; bytes: number } | null
}

const MAX_SCREENSHOT = 1024 * 1024

/**
 * Report a problem: the app shows exactly what will be sent before the person confirms. Recent errors, the
 * diagnostics snapshot and the end of the host log are identifiers, versions and frames, never messages or files;
 * a screenshot is attached only when the person picks one.
 */
export function ReportProblemSection({ online }: { online: boolean }) {
  const app = useApp()
  const tr = useTr()
  const local = app.local
  const [description, setDescription] = useState('')
  const [includeErrors, setIncludeErrors] = useState(true)
  const [includeLog, setIncludeLog] = useState(false)
  const [screenshot, setScreenshot] = useState<{ name: string; data: string } | null>(null)
  const [preview, setPreview] = useState<Preview | null>(null)
  const [reports, setReports] = useState<Report[]>([])
  const [busy, setBusy] = useState<'preview' | 'submit' | null>(null)
  const [error, setError] = useState<string | null>(null)
  const [sent, setSent] = useState<string | null>(null)

  const loadReports = async () => {
    if (!local) return
    try {
      const answer = await (await local.ready()).call<{ reports: Report[] }>('problemReports')
      setReports(answer.reports ?? [])
    } catch {
      // A host too old for reports keeps this section empty.
    }
  }

  useEffect(() => {
    if (online) void loadReports()
  }, [online, local])

  // The bot and the last failed turn in the open chat: identifiers only, never its text.
  const botId = app.selection?.botId
  const entryId = botId ? app.local?.allEntries(botId).filter((entry) => entry.data.style === 'error').at(-1)?.id : undefined

  const body = () => ({
    kind: 'problem' as const,
    description,
    platform: window.codync.platform === 'darwin' ? 'macos' : window.codync.platform === 'win32' ? 'windows' : 'linux',
    appVersion: window.codync.appVersion,
    includeErrors,
    includeLog,
    ...(botId ? { botId } : {}),
    ...(entryId ? { entryId } : {}),
    ...(screenshot ? { screenshot: screenshot.data } : {}),
  })

  const makePreview = async () => {
    if (!local || !description.trim()) {
      setError(tr('Describe what went wrong first.'))
      return
    }
    setBusy('preview')
    setError(null)
    setSent(null)
    try {
      setPreview(await (await local.ready()).call<Preview>('problemReportPreview', body()))
    } catch (e) {
      setError(errorText(e))
    } finally {
      setBusy(null)
    }
  }

  const submit = async () => {
    if (!local) return
    setBusy('submit')
    setError(null)
    try {
      const answer = await (await local.ready()).call<{ report: Report }>('submitProblemReport', { ...body(), consent: true })
      // "Sent" is the host's word: a failed delivery stays on the computer and is retried.
      setSent(answer.report.state === 'sent' ? tr('Report sent. Thank you.') : tr('The report was saved. Codync will retry it.'))
      setDescription('')
      setScreenshot(null)
      setPreview(null)
      await loadReports()
    } catch (e) {
      setError(errorText(e))
    } finally {
      setBusy(null)
    }
  }

  const retry = async (report: Report) => {
    if (!local) return
    setBusy('submit')
    setError(null)
    try {
      const answer = await (await local.ready()).call<{ report: Report }>('retryProblemReport', { id: report.id })
      setSent(answer.report.state === 'sent' ? tr('Report sent. Thank you.') : tr('Still not sent. Codync will try again.'))
      await loadReports()
    } catch (e) {
      setError(errorText(e))
    } finally {
      setBusy(null)
    }
  }

  const attach = (file: File | undefined) => {
    setError(null)
    setPreview(null)
    if (!file) {
      setScreenshot(null)
      return
    }
    if (file.size > MAX_SCREENSHOT) {
      setError(tr('A screenshot is at most 1 MB.'))
      return
    }
    const reader = new FileReader()
    reader.onload = () => {
      setScreenshot({ name: file.name, data: String(reader.result) })
      setPreview(null)
    }
    reader.onerror = () => setError(tr('The screenshot could not be read.'))
    reader.readAsDataURL(file)
  }

  return (
    <CardSection
      title="Report a problem"
      footer="Nothing is sent until you confirm. Messages and files stay on this computer; a screenshot is attached only when you choose one."
    >
      <VStack gap={8}>
        <textarea
          className="field-box report-description"
          rows={3}
          value={description}
          aria-label={tr('What went wrong?')}
          placeholder={tr('What went wrong? What did you expect?')}
          onChange={(event) => {
            setDescription(event.target.value)
            setPreview(null)
            setSent(null)
          }}
        />
        <HStack gap={16} wrap>
          <Switch on={includeErrors} onChange={(on) => { setIncludeErrors(on); setPreview(null) }}>
            {tr('Include recent errors')}
          </Switch>
          <Switch on={includeLog} onChange={(on) => { setIncludeLog(on); setPreview(null) }}>
            {tr('Include the end of the host log')}
          </Switch>
        </HStack>
        <HStack gap={10}>
          <input
            type="file"
            accept="image/png,image/jpeg,image/webp"
            aria-label={tr('Attach a screenshot')}
            onChange={(event) => attach(event.target.files?.[0])}
          />
          {screenshot ? <Text size="caption" tone="secondary">{screenshot.name}</Text> : null}
        </HStack>
        <HStack gap={8}>
          <Button
            kind="secondary"
            disabled={!online || busy !== null}
            hint="Shows exactly what will be sent before you confirm."
            onClick={() => void makePreview()}
          >
            {busy === 'preview' ? <Spinner size={12} /> : null}
            {tr('Preview')}
          </Button>
          <Button
            disabled={!online || !preview || busy !== null}
            hint="Sends the report you previewed."
            onClick={() => void submit()}
          >
            {busy === 'submit' ? <Spinner size={12} /> : null}
            {tr('Send report')}
          </Button>
        </HStack>
        {preview ? (
          <VStack gap={4} className="report-preview">
            <Text size="footnote" weight="semibold">{tr('This is what will be sent')}</Text>
            <Text size="caption" tone="secondary">
              {`Codync ${preview.versions.host} · app ${preview.versions.app} · ${preview.platform}`}
            </Text>
            <Text size="caption" tone="secondary">
              {`${preview.errors.length} ${tr('recent errors')}`}
              {includeLog ? ` · ${preview.diagnostics.log?.length ?? 0} ${tr('log lines')}` : ''}
              {screenshot ? ` · ${tr('one screenshot')}` : ''}
            </Text>
            <details>
              <summary>{tr('Show the exact report')}</summary>
              <pre className="report-json">{JSON.stringify(preview, null, 2)}</pre>
            </details>
          </VStack>
        ) : null}
        {sent ? <Text size="footnote" tone="secondary">{sent}</Text> : null}
        {error ? <Text size="footnote" tone="danger">{error}</Text> : null}
      </VStack>
      {reports.length ? (
        <VStack gap={4} className="report-history">
          <Text size="caption" tone="tertiary" weight="semibold">{tr('Recent reports')}</Text>
          {reports.slice(0, 5).map((report) => (
            <HStack key={report.id} gap={8} align="start">
              <Text size="caption" tone="secondary" tabular>
                {new Date(report.at).toLocaleString()}
              </Text>
              <Text size="caption" tone="secondary" grow truncate>{report.description || report.kind}</Text>
              <Text size="caption" tone={report.state === 'sent' ? 'secondary' : 'tertiary'}>
                {reportState(report) === 'sent'
                  ? report.screenshot ? tr('sent, with screenshot') : tr('sent')
                  : tr(reportState(report))}
              </Text>
              {report.state === 'failed' ? (
                <Button kind="secondary" disabled={busy !== null} hint="Tries to send this report again." onClick={() => void retry(report)}>
                  {tr('Retry')}
                </Button>
              ) : null}
            </HStack>
          ))}
        </VStack>
      ) : null}
    </CardSection>
  )
}
