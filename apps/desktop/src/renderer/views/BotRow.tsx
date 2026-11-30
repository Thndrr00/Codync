import { memo } from 'react'
import { folderName, isGroup, isWorking, needsInput, type Bot } from '@shared/models'
import { popover_name } from '../lib/popover-name.ts'
import { AvatarWithStatus } from '../components/Avatar'
import { Icon } from '../components/Icon'
import { HStack, VStack } from '../components/Stack'
import { Text } from '../components/Text'
import { ThinkingOrb } from '../components/ThinkingOrb'
import { messagePreview } from '../lib/message-preview'
import { useModel } from '../lib/observable'
import { useTr } from '../lib/use-language'
import type { BotStore } from '../store/bot-store'
import { RosterElapsed } from './RosterElapsed'

/** A roster row: avatar with status, name, and the live activity or last message (Grok Bot's desktop sidebar).
 * `agent` is the one whose logo marks the avatar, if any. */
export const BotRow = memo(function BotRow({ bot, store, compact, usingComputer, members, agent, waiting = false }: { bot: Bot; store: BotStore; compact: boolean; usingComputer: boolean; members: Bot[]; agent: string | null; waiting?: boolean }) {
  // The cached roster paints before hello names the agents. Follow the store so that arrival replaces "Custom agent".
  useModel(store)
  // Ported from OpenBot 0.72.0: with only the avatars showing, the pointer names the agent, its purpose and
  // what it said last, and a reader hears the same. A waiting line says what it needs.
  // v0.80: the full name stays on one line; only a long Title badge is cut.
  const popover = popover_name(bot.name, '')
  const compactLabel = compact
    ? [popover.name, popover.title || bot.description, bot.activity || messagePreview(bot.lastMessage ?? '')].filter((part) => part && part.trim()).join(' · ')
    : undefined
  return (
    <HStack gap={compact ? 0 : 10} justify={compact ? 'center' : 'flex-start'} className="bot-row" title={compactLabel} aria-label={compactLabel}>
      <AvatarWithStatus bot={bot} members={members} size={30} agent={agent ? store.agentRegistry(agent) : null} />
      <VStack gap={2} className={`bot-row-text ${compact ? 'collapsed' : ''}`} aria-hidden={compact}>
        <HStack align="baseline" gap={4} shrink>
          {bot.pinned ? <Icon name="pin.fill" size={10} color="var(--tertiary)" /> : null}
          <Text size="body" weight={bot.unread > 0 ? 'semibold' : 'medium'} tone="text" truncate>{bot.name}</Text>
          {usingComputer ? <Icon name="cursorarrow.motionlines" size={10} color="var(--accent)" title="Using the computer" /> : null}
        </HStack>
        <HStack gap={6} shrink>
          <HStack align="stretch" grow>
            <Preview bot={bot} store={store} waiting={waiting} />
          </HStack>
          {bot.unread > 0 ? <span className="unread-badge">{bot.unread}</span> : null}
        </HStack>
        {isWorking(bot) ? <RosterElapsed bot={bot} online={store.connection.kind === 'online'} /> : null}
      </VStack>
    </HStack>
  )
})

/** Live activity while working, otherwise the last message (Grok Bot row behavior). */
function Preview({ bot, store, waiting }: { bot: Bot; store: BotStore; waiting: boolean }) {
  const tr = useTr()
  const place = bot.managedWorkspace ? tr('Personal workspace') : folderName(bot)
  if (needsInput(bot) || waiting) {
    return (
      <HStack as="span" gap={6} shrink>
        <ThinkingOrb state="listening" size={16} color="var(--warning)" />
        <Text size="callout" tone="attention" truncate>{tr(needsInput(bot) ? bot.activity || 'Needs your approval' : 'Needs your approval')}</Text>
      </HStack>
    )
  }
  if (isWorking(bot)) {
    return (
      <HStack as="span" gap={6} shrink>
        <ThinkingOrb size={13} color="var(--secondary)" />
        <Text size="callout" tone="secondary" truncate>{tr(bot.activity || 'Working…')}</Text>
      </HStack>
    )
  }
  if (bot.status === 'error') return <Text size="callout" tone="danger" truncate>{messagePreview(bot.lastMessage ?? tr(`Something went wrong`))}</Text>
  return <Text size="callout" tone="secondary" truncate>{messagePreview(bot.lastMessage ?? (isGroup(bot) ? `${bot.members.length} bots` : `${store.backendName(bot.backend)} · ${place}`))}</Text>
}
