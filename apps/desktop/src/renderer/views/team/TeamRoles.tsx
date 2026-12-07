import { useState } from 'react'
import { Button, ChoicePicker } from '../../components/Controls'
import { Icon } from '../../components/Icon'
import { HStack, Spacer, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useTr } from '../../lib/use-language'
import type { BotStore } from '../../store/bot-store'
import {
  ROLE_DETAILS,
  ROLE_LABELS,
  applyRolePreset,
  setRole,
  setRoles,
  type RunAction,
  type TeamOverview,
  type TeamRole,
} from './team'

/** Who may do what: the role matrix, a preset applied in batch, and one picker per paired device. */
export function TeamRoles({ data, store, busy, run }: { data: TeamOverview; store: BotStore; busy: string | null; run: RunAction }) {
  const tr = useTr()
  return (
    <VStack gap={14} className="team-roles">
      <section className="team-panel">
        <HStack align="center">
          <Text as="h3" size="body" weight="semibold">{tr('Who can do what')}</Text>
          <Spacer />
          <Text size="caption" tone="tertiary">{tr('Also kept in Team → Audit and Diagnostics → Audit log.')}</Text>
        </HStack>
        <table className="team-matrix">
          <thead>
            <tr>
              <th>{tr('Role')}</th>
              <th>{tr('Chat')}</th>
              <th>{tr('Approve')}</th>
              <th>{tr('Change rules')}</th>
              <th>{tr('Install extensions')}</th>
              <th>{tr('View artifacts')}</th>
            </tr>
          </thead>
          <tbody>
            {data.roleMatrix.map((row) => (
              <tr key={row.role}>
                <td><Text weight="medium">{tr(ROLE_LABELS[row.role])}</Text><Text as="div" size="caption" tone="tertiary">{tr(ROLE_DETAILS[row.role])}</Text></td>
                <td>{mark(row.chat)}</td>
                <td>{mark(row.approve)}</td>
                <td>{mark(row.changeRules)}</td>
                <td>{mark(row.installExtensions)}</td>
                <td>{mark(row.viewArtifacts)}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </section>
      {data.audit.length ? (
        <section className="team-panel">
          <Text as="h3" size="body" weight="semibold">{tr('Recent changes')}</Text>
          <VStack gap={3} className="team-rows">
            {data.audit.slice(0, 8).map((line, i) => (
              <HStack key={`${line.at}-${i}`} gap={8}>
                <Text size="caption" tone="secondary" className="team-audit-time">
                  {new Date(line.at).toLocaleString(undefined, { month: 'short', day: 'numeric', hour: '2-digit', minute: '2-digit' })}
                </Text>
                <Text size="caption" grow>{tr(line.action)}</Text>
                <Text size="caption" tone="tertiary" truncate>{line.detail}</Text>
              </HStack>
            ))}
          </VStack>
          <Text size="caption" tone="tertiary">{tr('Filter them all in Audit.')}</Text>
        </section>
      ) : null}
      {data.roles.map((bot) => (
        <RoleBotPanel key={bot.botId} bot={bot} store={store} busy={busy} run={run} />
      ))}
    </VStack>
  )
}

function RoleBotPanel({ bot, store, busy, run }: { bot: TeamOverview['roles'][number]; store: BotStore; busy: string | null; run: RunAction }) {
  const tr = useTr()
  const devices = bot.roles.filter((actor) => actor.actor !== 'local')
  const [selected, setSelected] = useState<string[]>([])
  const [preset, setPreset] = useState<TeamRole>('reader')
  const [batch, setBatch] = useState(false)
  const toggle = (actor: string) => setSelected((list) => (list.includes(actor) ? list.filter((a) => a !== actor) : [...list, actor]))
  const everyone = selected.length === devices.length && devices.length > 0
  return (
    <section className="team-panel">
      <HStack align="center">
        <Text as="h3" size="body" weight="semibold">{bot.name}</Text>
        <Text size="caption" tone="tertiary">{tr(bot.kind === 'group' ? 'Group' : 'Bot')}</Text>
        <Spacer />
        {devices.length > 1 ? (
          <Button kind="secondary" onClick={() => setBatch((on) => !on)} aria-expanded={batch}>
            {tr(batch ? 'Done' : 'Apply in batch')}
          </Button>
        ) : null}
      </HStack>
      {batch && devices.length > 0 ? (
        <div className="team-form">
          <HStack gap={8} align="center" wrap>
            {devices.map((actor) => (
              <label key={actor.actor} className="team-batch-pick">
                <input type="checkbox" checked={selected.includes(actor.actor)} onChange={() => toggle(actor.actor)} />
                <Text size="callout">{actor.name}</Text>
              </label>
            ))}
            <Spacer />
            <Button kind="secondary" onClick={() => setSelected(everyone ? [] : devices.map((actor) => actor.actor))}>
              {tr(everyone ? 'Clear selection' : 'Select all')}
            </Button>
          </HStack>
          <HStack gap={8} align="center" wrap>
            <ChoicePicker<TeamRole>
              selection={preset}
              label={tr('Role')}
              options={(Object.keys(ROLE_LABELS) as TeamRole[]).map((id) => ({ id, label: tr(ROLE_LABELS[id]) }))}
              onChange={setPreset}
            />
            <Button
              disabled={!selected.length || busy !== null}
              onClick={() => void run(`batch-${bot.botId}`, async () => {
                await applyRolePreset(store, bot.botId, preset, selected)
                setSelected([])
              })}
            >
              {tr('Apply to {count}').replace('{count}', String(selected.length))}
            </Button>
            <Button
              kind="secondary"
              disabled={!selected.length || busy !== null}
              onClick={() => void run(`clear-${bot.botId}`, async () => {
                await setRoles(store, bot.botId, selected.map((actor) => ({ actor, role: 'clear' })))
                setSelected([])
              })}
            >
              {tr('Clear roles')}
            </Button>
          </HStack>
          <Text size="caption" tone="tertiary">{tr('A preset gives every selected device the same role; it is the same owner-only decision as one change.')}</Text>
        </div>
      ) : null}
      <VStack gap={4} className="team-rows">
        {bot.roles.map((actor) => (
          <HStack key={actor.actor} gap={10} align="center">
            {batch && actor.actor !== 'local' ? (
              <input type="checkbox" checked={selected.includes(actor.actor)} onChange={() => toggle(actor.actor)}
                aria-label={tr('Select {name}').replace('{name}', actor.name)} />
            ) : null}
            <VStack gap={1} grow>
              <HStack gap={6}>
                <Text size="callout">{actor.name}</Text>
                {actor.you ? <Text size="caption" tone="accent">{tr('You')}</Text> : null}
                {!actor.assigned ? <Text size="caption" tone="tertiary">{tr('default')}</Text> : null}
              </HStack>
              <Text size="caption" tone="tertiary">{actor.platform}</Text>
            </VStack>
            {actor.actor === 'local' ? (
              <Text size="callout" tone="secondary">{tr('Owner')}</Text>
            ) : (
              <ChoicePicker<TeamRole>
                selection={actor.role}
                label={`Role of ${actor.name} on ${bot.name}`}
                options={(Object.keys(ROLE_LABELS) as TeamRole[]).map((id) => ({ id, label: tr(ROLE_LABELS[id]) }))}
                onChange={(role) => void run(`role-${bot.botId}-${actor.actor}`, () => setRole(store, bot.botId, actor.actor, role))}
              />
            )}
          </HStack>
        ))}
        {bot.roles.length === 1 ? <Text size="caption" tone="tertiary">{tr('Pair a phone to give someone else a role.')}</Text> : null}
      </VStack>
    </section>
  )
}

function mark(on: boolean) {
  return on ? <Icon name="checkmark" size={13} /> : <Text tone="tertiary">—</Text>
}
