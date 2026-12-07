import { useCallback, useEffect, useState } from 'react'
import { SlidingTabs } from '../../components/SlidingTabs'
import { Text } from '../../components/Text'
import { VStack } from '../../components/Stack'
import { useTr } from '../../lib/use-language'
import type { BotStore } from '../../store/bot-store'
import { loadTeam, messageOf, type TeamOverview, type TeamTab } from './team'
import { TeamRoom } from './TeamRoom'
import { TeamTasks } from './TeamTasks'
import { TeamHandoffs } from './TeamHandoffs'
import { TeamRoles } from './TeamRoles'
import { TeamAudit } from './TeamAudit'
import './team.css'

/** The team screen: control room, task board, handoffs, the role matrix and the audit trail. */
export function TeamView({ store }: { store: BotStore | null }) {
  const tr = useTr()
  const [tab, setTab] = useState<TeamTab>('room')
  const [data, setData] = useState<TeamOverview | null>(null)
  const [error, setError] = useState<string | null>(null)
  const [busy, setBusy] = useState<string | null>(null)

  const reload = useCallback(async () => {
    if (!store) return
    try {
      setData(await loadTeam(store))
      setError(null)
    } catch (e) {
      if (!store.isOffline) setError(messageOf(e))
    }
  }, [store])

  useEffect(() => {
    if (!store) return
    let stopped = false
    let timer: ReturnType<typeof setTimeout> | undefined
    const tick = async () => {
      if (stopped) return
      await reload()
      if (!stopped) timer = setTimeout(tick, 8000)
    }
    void tick()
    return () => {
      stopped = true
      clearTimeout(timer)
    }
  }, [store, reload])

  const run = useCallback(async (label: string, work: () => Promise<unknown>) => {
    setBusy(label)
    setError(null)
    try {
      await work()
      await reload()
    } catch (e) {
      setError(messageOf(e))
    } finally {
      setBusy(null)
    }
  }, [reload])

  if (!store) {
    return <Text as="div" tone="secondary" className="team-empty">{tr('This computer is not connected.')}</Text>
  }

  return (
    <VStack gap={14} className="team-view">
      <SlidingTabs<TeamTab>
        value={tab}
        onChange={setTab}
        ariaLabel={tr('Team')}
        items={[
          { id: 'room', label: tr('Control room'), badge: data?.summary.blocked || undefined },
          { id: 'tasks', label: tr('Tasks'), badge: data?.summary.tasksOpen || undefined },
          { id: 'handoffs', label: tr('Handoffs'), badge: data?.summary.handoffsActive || undefined },
          { id: 'roles', label: tr('Roles') },
          { id: 'audit', label: tr('Audit') },
        ]}
      />
      {error ? <Text as="div" size="callout" tone="danger">{error}</Text> : null}
      {!data ? <Text as="div" size="callout" tone="secondary">{tr('Loading the team…')}</Text> : null}
      {data && tab === 'room' ? <TeamRoom data={data} store={store} busy={busy} run={run} /> : null}
      {data && tab === 'tasks' ? <TeamTasks data={data} store={store} busy={busy} run={run} /> : null}
      {data && tab === 'handoffs' ? <TeamHandoffs data={data} store={store} busy={busy} run={run} /> : null}
      {data && tab === 'roles' ? <TeamRoles data={data} store={store} busy={busy} run={run} /> : null}
      {data && tab === 'audit' ? <TeamAudit data={data} store={store} /> : null}
    </VStack>
  )
}
