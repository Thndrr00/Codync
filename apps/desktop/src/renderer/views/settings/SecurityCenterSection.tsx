import { useCallback, useEffect, useState } from 'react'
import type { SecurityCenter, SecurityDevice } from '@shared/security-center'
import { CardSection, IconButton, Spinner } from '../../components/Controls'
import { Icon } from '../../components/Icon'
import { Dialog } from '../../components/Overlay'
import { HStack, IconSlot, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useModel } from '../../lib/observable'
import type { BotStore } from '../../store/bot-store'
import { useTr } from '../../lib/use-language'
import { deviceIcon, errorText, liveClient, relativeDay } from './parts'

/** The security center of a computer this app manages: devices and their keys, scopes and last access, revocation, and recorded security activity. */
export function SecurityCenterSection({ store }: { store: BotStore }) {
  const tr = useTr()
  useModel(store)
  const [data, setData] = useState<SecurityCenter | { error: string } | null>(null)
  const [target, setTarget] = useState<SecurityDevice | null>(null)
  const online = store.connection.kind === 'online'

  const load = useCallback(async () => {
    const client = liveClient(store)
    // Offline: say so instead of spinning forever; the `online` dependency loads it when it returns.
    if (!client) {
      setData({ error: 'Connect to this computer to see the security center.' })
      return
    }
    try {
      setData(await client.call<SecurityCenter>('securityCenter'))
    } catch (e) {
      setData({ error: errorText(e) })
    }
  }, [store])

  // Also when it changes account: the devices approved through the old one lose access.
  useEffect(() => void load(), [load, online, store.accessRequests.length, store.pairingRequests.length, store.cloud?.owner?.userId])

  const revoke = async (device: SecurityDevice) => {
    try {
      await (await store.ready()).call('revokeSecurityDevice', { key: device.key })
    } catch (e) {
      store.setError(errorText(e))
    }
    await load()
  }

  return (
    <>
      <CardSection title="Security center" accessory={<IconButton title="Refresh" icon="arrow.clockwise" onClick={() => void load()} />}>
        {data === null
          ? [<Spinner key="loading" />]
          : 'error' in data
            ? [<Text key="error" tone="danger" className="settings-appear">{tr(data.error)}</Text>]
            : [
                <Text key="notice" size="caption" tone="secondary">{tr(data.revocationNotice)}</Text>,
                ...(data.devices.length === 0
                  ? [<Text key="none" tone="secondary">{tr('No devices have access.')}</Text>]
                  : data.devices.map((device) => (
                      <HStack key={device.key} gap={8} className="settings-row settings-appear">
                        <IconSlot width={18} tone="secondary">
                          <Icon name={deviceIcon(device.platform)} size={13} />
                        </IconSlot>
                        <VStack grow className="settings-stack">
                          <span>{device.isCurrent ? tr('{name} (this device)').replaceAll('{name}', device.name) : device.name}</span>
                          <Text size="caption" tone="tertiary">{deviceDetail(device, tr)}</Text>
                          <Text size="caption" tone="tertiary" mono truncate>{tr('Public device key')}: {device.key}</Text>
                          {device.alerts.map((alert) => <Text key={alert} size="caption" tone="danger">{tr(alert)}</Text>)}
                        </VStack>
                        {device.canRevoke ? <IconButton title="Revoke access" icon="xmark.circle" onClick={() => setTarget(device)} /> : null}
                      </HStack>
                    ))),
                <VStack key="keys" className="settings-stack">
                  <Text size="caption" tone="secondary" mono truncate>{tr('Computer signing key')}: {data.signKey}</Text>
                  <Text size="caption" tone="secondary" mono truncate>{tr('Computer encryption key')}: {data.boxKey}</Text>
                </VStack>,
              ]}
      </CardSection>
      {data && !('error' in data) ? (
        <CardSection title="Security activity" footer={data.activityNotice}>
          {data.activity.length === 0
            ? [<Text key="none" tone="secondary">{tr('No recorded security activity.')}</Text>]
            : data.activity.map((event, index) => (
                <HStack key={`${event.at}-${index}`} gap={8} className="settings-row">
                  <Text grow>{tr(event.action)}</Text>
                  <Text size="caption" tone="tertiary">{relativeDay(new Date(event.at))}</Text>
                </HStack>
              ))}
        </CardSection>
      ) : null}
      <Dialog
        open={target !== null}
        title={tr('Revoke {name}?').replaceAll('{name}', target?.name ?? 'device')}
        message={tr('It disconnects right away and has to pair or ask again.')}
        actions={target ? [{ title: 'Revoke access', destructive: true, action: () => void revoke(target) }] : []}
        onClose={() => setTarget(null)}
      />
    </>
  )
}

/** How the device got in, whether it is connected, when it was last seen, and what it may do. */
function deviceDetail(device: SecurityDevice, tr: (text: string) => string) {
  const paired = tr(device.source === 'account' ? 'Approved through the account' : 'Paired with a QR code')
  const seen = device.connected
    ? tr('connected')
    : device.lastSeenAt
      ? tr('seen {when}').replaceAll('{when}', tr(relativeDay(new Date(device.lastSeenAt))))
      : tr('Last access not recorded')
  const scopes = device.scopes.length ? device.scopes.map((scope) => tr(scope)).join(', ') : tr('no scopes')
  return `${paired} · ${seen} · ${scopes}`
}
