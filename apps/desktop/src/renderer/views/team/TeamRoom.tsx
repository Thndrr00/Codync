import { useMemo } from 'react'
import { Button, IconButton, ProgressBar } from '../../components/Controls'
import { Icon } from '../../components/Icon'
import { HStack, Spacer, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useTr } from '../../lib/use-language'
import type { BotStore } from '../../store/bot-store'
import {
  nameOf,
  teamAction,
  type RunAction,
  type TeamNode,
  type TeamOverview,
} from './team'

const STATUS_LABELS: Record<string, string> = {
  idle: 'Idle',
  working: 'Working',
  needsInput: 'Needs you',
  error: 'Error',
}

/** The control room: summary, live graph, current work, blockers and budgets. */
export function TeamRoom({ data, store, busy, run }: { data: TeamOverview; store: BotStore; busy: string | null; run: RunAction }) {
  const tr = useTr()
  const positions = useMemo(() => graphPositions(data), [data])
  const lead = data.nodes.find((node) => node.lead)
  return (
    <VStack gap={14} className="team-room">
      <HStack gap={10} className="team-summary">
        <Summary label={tr('Bots')} value={data.summary.bots} icon="person.2" />
        <Summary label={tr('Working')} value={data.summary.working} icon="bolt" tone={data.summary.working ? 'accent' : 'secondary'} />
        <Summary label={tr('Blocked')} value={data.summary.blocked} icon="exclamationmark.triangle" tone={data.summary.blocked ? 'danger' : 'secondary'} />
        <Summary label={tr('Tasks open')} value={data.summary.tasksOpen} icon="checklist" tone="secondary" />
        <Summary label={tr('Handoffs')} value={data.summary.handoffsActive} icon="arrow.triangle.swap" tone="secondary" />
      </HStack>

      <section className="team-panel">
        <HStack align="center">
          <Text as="h3" size="body" weight="semibold">{tr(lead ? `${lead.name}'s control room` : 'Live team')}</Text>
          <Spacer />
          <Text size="caption" tone="tertiary">{tr('Updates every 8 seconds')}</Text>
        </HStack>
        <div className="team-graph-wrap">
          <svg className="team-graph" viewBox="0 0 760 260" role="img" aria-label={tr('Live team graph')}>
            {data.links.map((link, i) => {
              const from = positions.get(link.from)
              const to = positions.get(link.to)
              if (!from || !to) return null
              return (
                <line
                  key={i}
                  x1={from.x}
                  y1={from.y}
                  x2={to.x}
                  y2={to.y}
                  className={`team-link ${link.kind} ${link.status ?? ''}`}
                />
              )
            })}
            {positions.size === 0 ? <text x="380" y="130" className="team-graph-empty">{tr('No bots yet.')}</text> : null}
            {data.nodes.map((node) => {
              const at = positions.get(node.botId)
              if (!at) return null
              return (
                <g key={node.botId} className={`team-node ${node.status}${node.lead ? ' lead' : ''}`}>
                  <circle cx={at.x} cy={at.y} r={node.lead ? 26 : 19} />
                  {node.lead ? <path d={`M${at.x} ${at.y - 36} l5 9 10 1 -7 7 2 10 -10 -5 -10 5 2 -10 -7 -7 10 -1z`} className="team-star" /> : null}
                  <text x={at.x} y={at.y + (node.lead ? 44 : 34)} textAnchor="middle" className="team-node-name">
                    {shortName(node.name)}
                  </text>
                  <text x={at.x} y={at.y + 4} textAnchor="middle" className="team-node-initial">{initial(node.name)}</text>
                </g>
              )
            })}
            {data.groups.map((group) => {
              const at = positions.get(group.botId)
              if (!at) return null
              return (
                <g key={group.botId} className="team-node group">
                  <rect x={at.x - 15} y={at.y - 13} width={30} height={26} rx={8} />
                  <text x={at.x} y={at.y + 34} textAnchor="middle" className="team-node-name">{shortName(group.name)}</text>
                  <text x={at.x} y={at.y + 4} textAnchor="middle" className="team-node-initial">{group.members.length}</text>
                </g>
              )
            })}
          </svg>
        </div>
        <HStack gap={14} className="team-legend">
          <Legend tone="working" label={tr('Working')} />
          <Legend tone="needsInput" label={tr('Needs you')} />
          <Legend tone="idle" label={tr('Idle')} />
          <Legend tone="error" label={tr('Error')} />
          <span className="team-legend-line group" />{tr('Group')}
          <span className="team-legend-line handoff" />{tr('Handoff')}
        </HStack>
      </section>

      <div className="team-columns">
        <section className="team-panel">
          <Text as="h3" size="body" weight="semibold">{tr('Current work')}</Text>
          <VStack gap={4} className="team-rows">
            {data.nodes.map((node) => (
              <WorkRow key={node.botId} node={node} store={store} busy={busy} run={run} />
            ))}
          </VStack>
        </section>
        <section className="team-panel">
          <Text as="h3" size="body" weight="semibold">{tr('Blockers')}</Text>
          {data.blockers.length === 0 ? (
            <Text as="div" size="callout" tone="tertiary">{tr('Nothing is blocked.')}</Text>
          ) : (
            <VStack gap={6} className="team-rows">
              {data.blockers.map((blocker, i) => (
                <HStack key={i} gap={8} align="flex-start" className="team-blocker">
                  <Icon name={blocker.kind === 'approval' ? 'hand.raised' : blocker.kind === 'routine' ? 'clock.badge.exclamationmark' : 'exclamationmark.triangle'} size={14} />
                  <VStack gap={2} grow>
                    <Text size="callout" weight="medium">{blocker.title}</Text>
                    <Text size="caption" tone="secondary" lines={2}>{blocker.detail || nameOf(data, blocker.botId)}</Text>
                    <Text size="caption" tone="tertiary">{nameOf(data, blocker.botId)}</Text>
                  </VStack>
                  {blocker.kind === 'task' && blocker.taskId ? (
                    <Button kind="secondary" disabled={busy !== null} onClick={() => void run(`clear-${blocker.taskId}`, () => teamAction(store, 'clearBlocker', { taskId: blocker.taskId! }))}>
                      {tr('Clear')}
                    </Button>
                  ) : null}
                </HStack>
              ))}
            </VStack>
          )}
        </section>
      </div>

      <section className="team-panel">
        <Text as="h3" size="body" weight="semibold">{tr('Budgets today')}</Text>
        <VStack gap={6} className="team-rows">
          {data.nodes.map((node) => {
            const limit = node.budget.limit
            const share = limit ? Math.min(1, node.budget.used / limit) : 0
            return (
              <HStack key={node.botId} gap={10} align="center" className="team-budget">
                <Text size="callout" className="team-budget-name" truncate>{node.name}</Text>
                <div className="team-budget-bar">
                  <ProgressBar value={share} label={tr('Budget used by {name}').replace('{name}', node.name)} fill={share > 0.9 ? 'var(--danger)' : undefined} />
                </div>
                <Text size="caption" tone={share > 0.9 ? 'danger' : 'secondary'} tabular>
                  {limit ? `${node.budget.used.toLocaleString()} / ${limit.toLocaleString()}` : `${node.budget.used.toLocaleString()} ${tr('tokens')}`}
                </Text>
              </HStack>
            )
          })}
          {data.usage.length ? (
            <HStack gap={10} className="team-usage">
              {data.usage.map((provider) => (
                <Text key={provider.id} size="caption" tone={provider.percent > 85 ? 'danger' : 'secondary'}>
                  {provider.name} · {Math.round(provider.percent)}%
                </Text>
              ))}
            </HStack>
          ) : null}
        </VStack>
      </section>
    </VStack>
  )
}

function Summary({ label, value, icon, tone = 'text' }: { label: string; value: number; icon: string; tone?: 'text' | 'secondary' | 'accent' | 'danger' }) {
  return (
    <VStack gap={2} className="team-summary-card">
      <HStack gap={6} align="center">
        <Icon name={icon} size={14} />
        <Text size="title2" weight="semibold" tone={tone} tabular>{value}</Text>
      </HStack>
      <Text size="caption" tone="secondary">{label}</Text>
    </VStack>
  )
}

function Legend({ tone, label }: { tone: string; label: string }) {
  return <span className={`team-legend-item ${tone}`}><span className="team-legend-dot" />{label}</span>
}

function WorkRow({ node, store, busy, run }: { node: TeamNode; store: BotStore; busy: string | null; run: RunAction }) {
  const tr = useTr()
  return (
    <HStack gap={10} align="center" className="team-work-row">
      <span className={`team-status ${node.status}`} title={tr(STATUS_LABELS[node.status])} />
      <VStack gap={1} grow>
        <HStack gap={6}>
          <Text size="callout" weight="medium">{node.name}</Text>
          {node.lead ? <Text size="caption" tone="accent">{tr('Lead')}</Text> : null}
        </HStack>
        <Text size="caption" tone="secondary" lines={1}>{node.activity || tr(STATUS_LABELS[node.status])}</Text>
      </VStack>
      {node.tasks ? <Text size="caption" tone="tertiary">{node.tasks} {tr('open')}</Text> : null}
      <Button kind="secondary" disabled={!node.canAskSummary || busy !== null} onClick={() => void run(`summary-${node.botId}`, () => teamAction(store, 'askSummary', { botId: node.botId }))}>
        {tr('Summary')}
      </Button>
      <IconButton title={tr('Pause')} icon="pause.fill" disabled={!node.canPause || busy !== null} onClick={() => void run(`pause-${node.botId}`, () => teamAction(store, 'pause', { botId: node.botId }))} />
    </HStack>
  )
}

function graphPositions(data: TeamOverview): Map<string, { x: number; y: number }> {
  const positions = new Map<string, { x: number; y: number }>()
  const lead = data.nodes.find((node) => node.lead)
  if (lead) positions.set(lead.botId, { x: 380, y: 54 })
  const rest = data.nodes.filter((node) => node !== lead)
  rest.forEach((node, i) => {
    const x = rest.length === 1 ? 380 : 70 + (i * 620) / Math.max(1, rest.length - 1)
    positions.set(node.botId, { x, y: 206 })
  })
  data.groups.forEach((group, i) => {
    positions.set(group.botId, { x: 100 + i * 130, y: 130 })
  })
  return positions
}

function shortName(name: string) {
  return name.length > 14 ? `${name.slice(0, 13)}…` : name
}

function initial(name: string) {
  return name.trim().slice(0, 1).toUpperCase() || '?'
}

