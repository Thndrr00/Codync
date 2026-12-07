import { ChoicePicker } from '../../components/Controls'
import { Icon } from '../../components/Icon'
import { HStack, Spacer, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useTr } from '../../lib/use-language'
import type { BotStore } from '../../store/bot-store'
import { ROLE_DETAILS, ROLE_LABELS, setRole, type RunAction, type TeamOverview, type TeamRole } from './team'

/** Who may do what: the role matrix, recent changes and one picker per paired device. */
export function TeamRoles({ data, store, busy, run }: { data: TeamOverview; store: BotStore; busy: string | null; run: RunAction }) {
  const tr = useTr()
  return (
    <VStack gap={14} className="team-roles">
      <section className="team-panel">
        <HStack align="center">
          <Text as="h3" size="body" weight="semibold">{tr('Who can do what')}</Text>
          <Spacer />
          <Text size="caption" tone="tertiary">{tr('Also kept in Diagnostics → Audit log.')}</Text>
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
              <HStack key={i} gap={8}>
                <Text size="caption" tone="secondary" className="team-audit-time">
                  {new Date(line.at).toLocaleString(undefined, { month: 'short', day: 'numeric', hour: '2-digit', minute: '2-digit' })}
                </Text>
                <Text size="caption" grow>{tr(line.action)}</Text>
                <Text size="caption" tone="tertiary" truncate>{line.detail}</Text>
              </HStack>
            ))}
          </VStack>
        </section>
      ) : null}
      {data.roles.map((bot) => (
        <section key={bot.botId} className="team-panel">
          <HStack align="center">
            <Text as="h3" size="body" weight="semibold">{bot.name}</Text>
            <Text size="caption" tone="tertiary">{tr(bot.kind === 'group' ? 'Group' : 'Bot')}</Text>
          </HStack>
          <VStack gap={4} className="team-rows">
            {bot.roles.map((actor) => (
              <HStack key={actor.actor} gap={10} align="center">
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
      ))}
    </VStack>
  )
}

function mark(on: boolean) {
  return on ? <Icon name="checkmark" size={13} /> : <Text tone="tertiary">—</Text>
}
