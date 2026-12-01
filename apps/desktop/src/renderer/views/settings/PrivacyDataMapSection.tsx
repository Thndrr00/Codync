import { useCallback, useEffect, useState } from 'react'
import type { PrivacyDataMap } from '@shared/privacy'
import { CardSection, IconButton, Spinner } from '../../components/Controls'
import { VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useModel } from '../../lib/observable'
import type { BotStore } from '../../store/bot-store'
import { useTr } from '../../lib/use-language'
import { WebLink } from '../marketplace/pieces'
import { errorText, liveClient } from './parts'

/** Where each kind of data lives, how long it stays and what leaves the computer, as the host reports it. */
export function PrivacyDataMapSection({ store }: { store: BotStore }) {
  const tr = useTr()
  useModel(store)
  const [data, setData] = useState<PrivacyDataMap | { error: string } | null>(null)
  const online = store.connection.kind === 'online'

  const load = useCallback(async () => {
    const client = liveClient(store)
    // Offline: say so instead of spinning forever; the `online` dependency loads it when it returns.
    if (!client) {
      setData({ error: 'Connect to this computer to see where your data lives.' })
      return
    }
    try {
      setData(await client.call<PrivacyDataMap>('privacyDataMap'))
    } catch (e) {
      setData({ error: errorText(e) })
    }
  }, [store])

  useEffect(() => void load(), [load, online])

  return (
    <CardSection title="Data and privacy" accessory={<IconButton title="Refresh" icon="arrow.clockwise" onClick={() => void load()} />}>
      {data === null
        ? [<Spinner key="loading" />]
        : 'error' in data
          ? [<Text key="error" tone="danger" className="settings-appear">{tr(data.error)}</Text>]
          : [
              ...(data.entries.length === 0
                ? [<Text key="none" tone="secondary">{tr('No data categories reported by this computer.')}</Text>]
                : data.entries.map((entry) => (
                    <VStack key={entry.id} className="settings-stack settings-appear">
                      <span>{tr(entry.title)}</span>
                      <Text size="caption" tone="secondary">{tr('Stored')}: {tr(entry.location)}</Text>
                      <Text size="caption" tone="secondary">{tr('Kept')}: {tr(entry.retention)}</Text>
                      <Text size="caption" tone="secondary">{tr('Leaves the computer')}: {tr(entry.egress)}</Text>
                      <WebLink title="Export or remove this data" url={entry.manageUrl} />
                    </VStack>
                  ))),
              <WebLink key="policy" title="Privacy policy" url={data.policyUrl} />,
            ]}
    </CardSection>
  )
}
