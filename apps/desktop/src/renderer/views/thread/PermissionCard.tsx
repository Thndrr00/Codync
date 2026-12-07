import { useEffect, useState } from 'react'
import type { ApprovalRule, RuleProposal } from '@shared/approval-rules'
import type { Entry, FileDiff, PermissionOption } from '@shared/models'
import { Button, Disclosure, Spinner } from '../../components/Controls'
import { Icon } from '../../components/Icon'
import { HStack, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import './permission-card.css'
import { useTr } from '../../lib/use-language'
import { AutoTextArea } from '../bots/parts'
import { trNow } from '../../lib/l10n.ts'
import { fill } from '../../lib/fill.ts'


/** What the agent wants, from the tool's kind (also the notch island's headline). */
export const permissionHeadline = (toolKind?: string) => {
  switch (toolKind) {
    case 'execute':
      return trNow('Wants to run a command')
    case 'edit':
    case 'delete':
    case 'move':
      return trNow('Wants to change files')
    case 'fetch':
      return trNow('Wants to access the web')
    case 'read':
    case 'search':
      return trNow('Wants to read files')
    case 'question':
      return trNow('Asks you a question')
    case 'plan':
      return trNow('Wants your approval of a plan')
    case 'skill':
      return trNow('Wants to save a skill')
    default:
      return trNow('Wants to use a tool')
  }
}

const rank: Record<string, number> = { allow_once: 0, allow_always: 1, reject_once: 2, reject_always: 3, save: 0, discard: 2 }

/** " · 4:59" on a plan card's Start button when the plan starts by itself in a minute or more. */
export const countdownLabel = (ms: number) => {
  const total = Math.ceil(ms / 1_000)
  return total < 60 ? '' : ` · ${Math.floor(total / 60)}:${String(total % 60).padStart(2, '0')}`
}

/** Allow before deny, once before always. */
export const sortedOptions = (options: PermissionOption[]) => [...options].sort((a, b) => (rank[a.kind] ?? 9) - (rank[b.kind] ?? 9))

export function optionLabel(o: PermissionOption) {
  switch (o.kind) {
    case 'allow_once':
      return trNow('Allow once')
    case 'allow_always':
      return trNow('Always allow')
    case 'reject_once':
      return 'Deny'
    case 'reject_always':
      return trNow('Never')
    default:
      return o.name
  }
}

/** The Back row of a question card: it re-asks the question before this one. */
const isBack = (o: PermissionOption) => o.optionId === '__back'

/** Approval card in Grok Bot's choice-card style: what the agent wants, where it runs, the answers. */
export function PermissionCard({ entry, hostName, answering, respond, propose }: {
  entry: Entry
  hostName: string
  answering: string | null
  respond: (option: string | null, rule?: ApprovalRule) => void
  /** Asks the host which rule "always allow" would keep; without it the answer goes straight to the agent. */
  propose?: () => Promise<RuleProposal | null>
}) {
  const tr = useTr()
  const [expanded, setExpanded] = useState(false)
  const [rejectedShake, setRejectedShake] = useState(false)
  const [always, setAlways] = useState<{ option: PermissionOption; proposal: RuleProposal; pattern: string } | null>(null)
  /** A question card's last pick, shown with the earlier answers before anything is sent. */
  const [summary, setSummary] = useState<PermissionOption | null>(null)
  const d = entry.data
  const pending = d.status === 'pending'
  // A plan card with a start time counts down on its allow button once a minute or more is left.
  const startsAt = typeof d.autoApproveAt === 'number' ? d.autoApproveAt : null
  const [now, setNow] = useState(() => Date.now())
  useEffect(() => {
    if (!pending || startsAt === null) return
    const timer = setInterval(() => setNow(Date.now()), 1_000)
    return () => clearInterval(timer)
  }, [pending, startsAt])
  const countdown = startsAt === null ? null : Math.max(0, startsAt - now)
  const hasDetail = !!d.command || !!d.detail || !!d.diffs?.length
  const options = sortedOptions(d.options ?? [])
  const once = options.find((o) => o.kind === 'allow_once')
  // A question card asks one question at a time; the last one shows the summary before answering.
  const question = d.toolKind === 'question' && typeof d.questionIndex === 'number'
  const lastQuestion = (d.questionIndex ?? 0) >= (d.questionCount ?? 1) - 1
  // "Always" shows the rule it would keep, which the person may edit, before anything is answered.
  const choose = async (o: PermissionOption) => {
    if (isBack(o)) return respond(o.optionId)
    if (question && lastQuestion) return setSummary(o)
    if (o.kind.startsWith('reject')) {
      setRejectedShake(true)
      setTimeout(() => setRejectedShake(false), 450)
    }
    if (o.kind === 'allow_always' && propose) {
      const proposal = await propose()
      if (proposal) return setAlways({ option: o, proposal, pattern: proposal.rule?.pattern ?? '' })
    }
    respond(o.optionId)
  }
  const cwd = d.cwd ? ` · ${d.cwd.split('/').filter(Boolean).pop() ?? d.cwd}` : ''
  return (
    <div className="agent-inset">
      <VStack gap={10} className={`permission-card t-input-shake ${rejectedShake ? "is-invalid" : ""}`}>
        <HStack gap={8}>
          <Text size="headline" tone="text">{permissionHeadline(d.toolKind)}</Text>
          {pending ? <span className="permission-card-dot" /> : null}
        </HStack>
        {question ? (
          <Text size="caption" tone="secondary">
            {fill(tr('Question {current} of {total}'), { current: String((d.questionIndex ?? 0) + 1), total: String(d.questionCount ?? 1) })}
          </Text>
        ) : null}
        <Text as="div" size="subheadline" mono tone="secondary" lines={expanded ? undefined : 3} className="selectable permission-card-title">
          {d.title ?? ''}
        </Text>
        <HStack gap={6}>
          <Icon name="desktopcomputer" size={10} color="var(--tertiary)" />
          <Text size="caption" tone="tertiary">{fill(tr('Runs on {name}{path}'), { name: hostName, path: cwd })}</Text>
        </HStack>
        {hasDetail ? (
          <Disclosure expanded={expanded} onToggle={() => setExpanded((e) => !e)} label={<Text size="caption" weight="medium" tone="secondary">{tr(`Details`)}</Text>}>
            <VStack gap={8} className={`permission-card-details t-resize ${expanded ? "is-open" : ""}`}>
              {d.command ? <CodeBox text={d.command} /> : null}
              {d.detail ? <CodeBox text={d.detail} /> : null}
              {(d.diffs ?? []).map((diff, i) => <DiffView key={i} diff={diff} />)}
            </VStack>
          </Disclosure>
        ) : null}
        {pending ? (
          summary ? (
            <VStack gap={8} className="permission-summary">
              <Text size="subheadline" weight="medium" tone="text">{tr('Summary')}</Text>
              {(d.answers ?? []).map((answer) => (
                <HStack key={answer.text} gap={6}>
                  <Text size="caption" tone="secondary" truncate>{answer.text}</Text>
                  <Text size="body" tone="text">{answer.label}</Text>
                </HStack>
              ))}
              <HStack gap={6}>
                <Text size="caption" tone="secondary" truncate>{d.title}</Text>
                <Text size="body" weight="semibold" tone="text">{optionLabel(summary)}</Text>
              </HStack>
              <HStack gap={8}>
                <Button kind="primary" disabled={answering !== null} onClick={() => respond(summary.optionId)}>{tr('Send answers')}</Button>
                <Button kind="secondary" onClick={() => setSummary(null)}>{tr('Back')}</Button>
              </HStack>
            </VStack>
          ) : (
            <div className="permission-card-options">
              {options.map((o, i) => (
                <div key={o.optionId}>
                  {i > 0 ? <div className="thread-hairline" /> : null}
                  <button
                    className={answering === null || answering === o.optionId ? 'permission-option' : 'permission-option dimmed'}
                    disabled={answering !== null}
                    onClick={() => void choose(o)}
                  >
                    <Text size="body" weight={o.kind === 'allow_once' || o.kind === 'save' ? 'semibold' : 'regular'} tone={isBack(o) ? 'secondary' : o.kind.startsWith('allow') || o.kind === 'save' ? 'text' : 'danger'} className="permission-option-label">{isBack(o) ? tr('Back') : optionLabel(o)}{o.kind === 'allow_once' && countdown !== null ? countdownLabel(countdown) : ''}</Text>
                    {answering === o.optionId ? <Spinner size={14} /> : null}
                  </button>
                </div>
              ))}
            </div>
          )
        ) : (
          <Text as="div" size="caption" weight="medium" tone="secondary">{outcome(entry)}</Text>
        )}
        {pending && always ? (
          <VStack gap={8} className="permission-always">
            {always.proposal.rule ? (
              <>
                <Text size="footnote" tone="secondary">{tr('Always allow keeps this rule for the bot. Edit it to cover more: * stands for any text.')}</Text>
                <AutoTextArea className="field-box" value={always.pattern} minRows={1} maxRows={3} onChange={(pattern) => setAlways({ ...always, pattern })} />
                <HStack gap={8}>
                  <Button
                    kind="primary"
                    disabled={!always.pattern.trim()}
                    onClick={() => respond(always.option.optionId, { ...always.proposal.rule!, pattern: always.pattern.trim() })}
                  >
                    {tr('Keep rule and allow')}
                  </Button>
                  <Button kind="secondary" onClick={() => setAlways(null)}>{tr('Cancel')}</Button>
                </HStack>
              </>
            ) : (
              <>
                <Text size="footnote" tone="secondary">{always.proposal.reason ?? tr('No rule can be kept for this request.')}</Text>
                <HStack gap={8}>
                  {once ? <Button kind="primary" onClick={() => respond(once.optionId)}>{tr('Allow once')}</Button> : null}
                  <Button kind="secondary" onClick={() => setAlways(null)}>{tr('Cancel')}</Button>
                </HStack>
              </>
            )}
          </VStack>
        ) : null}
      </VStack>
    </div>
  )
}

function outcome(entry: Entry) {
  const d = entry.data
  switch (d.status) {
    case 'answered': {
      const chosen = d.options?.find((o) => o.optionId === d.selected)
      switch (chosen?.kind) {
        case 'allow_once':
          return trNow('Allowed once')
        case 'allow_always':
          return trNow('Always allowed')
        case 'reject_once':
          return trNow('Denied')
        case 'reject_always':
          return trNow('Never allowed')
        case 'save':
          return trNow('Saved')
        case 'discard':
          return trNow('Discarded')
        default:
          return chosen?.name ?? trNow('Answered')
      }
    }
    case 'cancelled':
      return 'Cancelled'
    default:
      return trNow('Expired — the agent moved on')
  }
}

export function CodeBox({ text }: { text: string }) {
  return (
    <div className="code-box">
      <pre className="selectable code-box-text">{text}</pre>
    </div>
  )
}

export function DiffView({ diff }: { diff: FileDiff }) {
  const lines = diff.patch.split('\n').slice(0, 80)
  return (
    <VStack gap={4}>
      <HStack gap={6} className="diff-header">
        <Icon name={diff.isNew ? 'doc.badge.plus' : 'doc.text'} size={10} />
        <Text truncate grow>{diff.path.split('/').pop()}</Text>
        <Text tone="added">+{diff.added}</Text>
        <Text tone="removed">−{diff.removed}</Text>
      </HStack>
      <div className="code-box diff-box">
        <div className="code-box-text">
          {lines.map((line, i) => (
            <Text as="div" key={i} tone={line.startsWith('+') ? 'added' : line.startsWith('-') ? 'removed' : 'secondary'} className="diff-line">
              {line || ' '}
            </Text>
          ))}
        </div>
      </div>
    </VStack>
  )
}
