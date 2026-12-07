import { useCallback, useEffect, useState } from 'react'
import { Button, ChoicePicker } from '../../components/Controls'
import { HStack, Spacer, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useTr } from '../../lib/use-language'
import type { BotStore } from '../../store/bot-store'
import {
  AUDIT_KIND_LABELS,
  loadTeamAudit,
  messageOf,
  type TeamAuditKind,
  type TeamAuditLine,
  type TeamOverview,
} from './team'

/** The team audit trail: who changed a role or a card, filtered by kind, bot and who did it. */
export function TeamAudit({ data, store }: { data: TeamOverview; store: BotStore }) {
  const tr = useTr()
  const [kind, setKind] = useState<TeamAuditKind | ''>('')
  const [bot, setBot] = useState('')
  const [lines, setLines] = useState<TeamAuditLine[]>(data.audit)
  const [total, setTotal] = useState(data.audit.length)
  const [error, setError] = useState<string | null>(null)
  const [loading, setLoading] = useState(false)

  const reload = useCallback(async () => {
    setLoading(true)
    try {
      const answer = await loadTeamAudit(store, {
        kind: kind || undefined,
        botId: bot || undefined,
        limit: 100,
      })
      setLines(answer.lines)
      setTotal(answer.total)
      setError(null)
    } catch (e) {
      setError(messageOf(e))
    } finally {
      setLoading(false)
    }
  }, [store, kind, bot])

  useEffect(() => {
    // The overview's own lines are the unfiltered view; fetch once a filter is actually applied.
    if (!kind && !bot) {
      setLines(data.audit)
      setTotal(data.audit.length)
      return
    }
    void reload()
  }, [data.audit, kind, bot, reload])

  const botOptions = [
    { id: '', label: tr('Anyone') },
    ...data.nodes.map((node) => ({ id: node.botId, label: node.name })),
  ]

  return (
    <VStack gap={14} className="team-audit">
      <HStack gap={8} align="center" wrap>
        <ChoicePicker<TeamAuditKind | ''>
          selection={kind}
          options={[
            { id: '', label: tr('Everything') },
            ...(Object.keys(AUDIT_KIND_LABELS) as TeamAuditKind[]).map((id) => ({ id, label: tr(AUDIT_KIND_LABELS[id]) })),
          ]}
          onChange={setKind}
        />
        <ChoicePicker selection={bot} options={botOptions} onChange={setBot} />
        <Spacer />
        <Text size="caption" tone="tertiary">{tr('{count} of {total}').replace('{count}', String(lines.length)).replace('{total}', String(total))}</Text>
        <Button kind="secondary" disabled={loading} onClick={() => void reload()}>{tr('Refresh')}</Button>
      </HStack>
      {error ? <Text as="div" size="callout" tone="danger">{error}</Text> : null}
      {lines.length === 0 ? (
        <Text as="div" size="callout" tone="tertiary">{tr('No team changes match this filter.')}</Text>
      ) : (
        <section className="team-panel">
          <VStack gap={3} className="team-rows">
            {lines.map((line, i) => (
              <HStack key={`${line.at}-${i}`} gap={8} align="center" className="team-audit-row">
                <Text size="caption" tone="secondary" className="team-audit-time">
                  {new Date(line.at).toLocaleString(undefined, { month: 'short', day: 'numeric', hour: '2-digit', minute: '2-digit' })}
                </Text>
                <Text size="caption" grow>{tr(line.action)}</Text>
                <Text size="caption" tone="tertiary" truncate className="team-audit-who">
                  {line.by === 'local' || !line.by ? tr('This computer') : line.by}
                </Text>
                <Text size="caption" tone="tertiary" truncate className="team-audit-detail">{line.detail}</Text>
              </HStack>
            ))}
          </VStack>
        </section>
      )}
    </VStack>
  )
}
