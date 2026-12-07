import { useCallback, useEffect, useState } from 'react'
import type { SubscriptionStatus } from '@shared/subscription'
import { subscriptionRows } from '@shared/subscription'
import { Button, CardSection, IconButton, Spinner, ValueRow } from '../../components/Controls'
import { Icon } from '../../components/Icon'
import { HStack, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useModel } from '../../lib/observable'
import type { BotStore } from '../../store/bot-store'
import { useTr } from '../../lib/use-language'
import { errorText, liveClient, relativeDay } from './parts'

/**
 * Codync Cloud on one computer: the plan, its hosted computer, limits and the move off this computer.
 * The free state is not an error: everything on the card below keeps working without a subscription.
 */
export function SubscriptionSection({ store }: { store: BotStore }) {
  const tr = useTr()
  useModel(store)
  const [data, setData] = useState<SubscriptionStatus | { error: string } | null>(null)
  const [busy, setBusy] = useState(false)
  const [actionError, setActionError] = useState<string | null>(null)
  const online = store.connection.kind === 'online'

  const load = useCallback(async () => {
    setActionError(null)
    const client = liveClient(store)
    if (!client) {
      setData({ error: `${store.hostName} isn't connected.` })
      return
    }
    try {
      setData(await client.call<SubscriptionStatus>('subscriptionStatus'))
    } catch (e) {
      setData({ error: errorText(e) })
    }
  }, [store])

  useEffect(() => void load(), [load, online])

  const run = async (work: () => Promise<SubscriptionStatus>) => {
    setBusy(true)
    setActionError(null)
    try {
      setData(await work())
    } catch (e) {
      setActionError(errorText(e))
    } finally {
      setBusy(false)
    }
  }

  const retry = async () => {
    const client = liveClient(store)
    if (!client) return
    await run(() => client.call<SubscriptionStatus>('retrySubscriptionProvisioning'))
  }

  const saveBundle = async () => {
    const client = liveClient(store)
    if (!client) throw new Error(`Connect to ${store.hostName} to export your setup`)
    const archive = await client.call<unknown>('exportAccount', {}, 120_000)
    await window.codync.archive.save('Codync Account.json', JSON.stringify(archive, null, 2))
  }

  // The host counts the bundle and records that it is ready; the file itself is the existing account archive.
  const prepare = async () => {
    const client = liveClient(store)
    if (!client) return
    await run(async () => {
      const next = await client.call<SubscriptionStatus>('prepareSubscriptionMigration')
      await saveBundle()
      return next
    })
  }

  const exportBundle = async () => {
    setBusy(true)
    setActionError(null)
    try {
      await saveBundle()
    } catch (e) {
      setActionError(errorText(e))
    } finally {
      setBusy(false)
    }
  }

  const open = (url: string) => window.codync.app.openExternal(url)

  return (
    <>
      <CardSection title="Codync Cloud" accessory={<IconButton title="Refresh" icon="arrow.clockwise" onClick={() => void load()} />}>
        {data === null ? (
          [<Spinner key="loading" />]
        ) : 'error' in data ? (
          <VStack key="error" gap={8} className="settings-stack">
            <Text tone="danger">{data.error}</Text>
            <HStack>
              <Button kind="secondary" onClick={() => void load()}>{tr('Try again')}</Button>
            </HStack>
          </VStack>
        ) : (
          <>
            {data.warning ? <Text tone="danger" className="settings-appear">{tr(data.warning)}</Text> : null}
            <HStack gap={10} className="settings-row settings-appear">
              <Icon name={cloudIcon(data.status)} size={14} color={data.status === 'failed' ? 'var(--danger)' : 'var(--secondary)'} />
              <VStack grow className="settings-stack">
                <Text>{tr(data.notice)}</Text>
                <Text size="caption" tone="secondary">{tr(data.nextStep)}</Text>
              </VStack>
              <Text size="caption" tone={data.status === 'failed' ? 'danger' : 'secondary'}>{tr(stateLabel(data.status))}</Text>
            </HStack>
            {data.plan === 'managed' && !data.provider.available ? (
              <Text size="caption" tone="attention" className="settings-appear">{tr(data.provider.notice)}</Text>
            ) : null}
            {data.hostedComputer ? (
              <HStack gap={10} className="settings-row settings-appear">
                <Icon name="cloud" size={13} color="var(--secondary)" />
                <VStack grow className="settings-stack">
                  <Text>{data.hostedComputer.name}</Text>
                  <Text size="caption" tone="tertiary">
                    {[tr(machineLabel(data.hostedComputer.state)), data.hostedComputer.address, data.hostedComputer.region]
                      .filter(Boolean)
                      .join(' · ')}
                  </Text>
                </VStack>
              </HStack>
            ) : null}
            {subscriptionDates(data, tr).map((line) => (
              <Text key={line} size="caption" tone="secondary" className="settings-appear">{line}</Text>
            ))}
            {actionError ? <Text tone="danger">{tr(actionError)}</Text> : null}
            {hasActions(data) ? (
              <HStack gap={8} wrap className="settings-appear">
                {data.actions.canChoosePlan && data.plansUrl ? (
                  <Button hint="Opens the plan page in your browser." onClick={() => open(data.plansUrl!)}>
                    {data.plan === 'managed' ? 'Change plan' : 'See plans'}
                  </Button>
                ) : null}
                {data.actions.canManageBilling && data.manageUrl ? (
                  <Button kind="secondary" hint="Opens billing in your browser." onClick={() => open(data.manageUrl!)}>
                    Manage billing
                  </Button>
                ) : null}
                {data.actions.canRetry ? (
                  <Button
                    kind="secondary"
                    disabled={busy}
                    hint="Asks Codync to set up or check the cloud computer."
                    onClick={() => void retry()}
                  >
                    {retryLabel(data, busy)}
                  </Button>
                ) : null}
                {data.actions.canPrepareMigration && data.migration.state === 'none' ? (
                  <Button kind="secondary" disabled={busy} onClick={() => void prepare()}>{busy ? 'Preparing…' : 'Prepare my setup'}</Button>
                ) : null}
                {data.actions.canPrepareMigration && data.migration.state === 'ready' ? (
                  <Button kind="secondary" disabled={busy} onClick={() => void exportBundle()}>{busy ? 'Exporting…' : 'Export setup file'}</Button>
                ) : null}
              </HStack>
            ) : null}
          </>
        )}
      </CardSection>

      {data && !('error' in data) && data.plan === 'managed' && subscriptionRows(data).length > 0 ? (
        <CardSection title="Plan limits" footer={data.limitsNotice}>
          {subscriptionRows(data).map((row) => (
            <ValueRow key={row.label} label={row.label}>
              <Text tone={row.over ? 'danger' : undefined} tabular>{row.value}</Text>
            </ValueRow>
          ))}
        </CardSection>
      ) : null}

      {data && !('error' in data) && data.actions.canPrepareMigration && data.migration.state === 'ready' ? (
        <CardSection title="Moving this computer" footer="Bots, their settings, routines, memory and artifact metadata; no credentials, folders, conversations or artifact contents.">
          <Text size="caption" tone="secondary" className="settings-appear">
            {tr('Bundle ready: {bots} bots, {routines} routines, {notes} memory notes and {artifacts} artifact records.').replaceAll('{bots}', String(data.migration.bots)).replaceAll('{routines}', String(data.migration.routines)).replaceAll('{notes}', String(data.migration.memoryNotes)).replaceAll('{artifacts}', String(data.migration.artifacts))}
          </Text>
          {data.migration.exportedAt ? (
            <Text size="caption" tone="tertiary">{tr('Prepared {when}.').replaceAll('{when}', relativeDay(new Date(data.migration.exportedAt)))}</Text>
          ) : null}
        </CardSection>
      ) : null}

      {data && !('error' in data) ? (
        <CardSection title="Cloud activity" footer={data.billingNotice}>
          {data.activity.length === 0 ? (
            <Text tone="secondary">{tr('Nothing recorded yet.')}</Text>
          ) : (
            data.activity.map((event, index) => (
              <HStack key={`${event.at}-${index}`} gap={8} className="settings-row">
                <Text grow>{tr(event.action)}</Text>
                <Text size="caption" tone="tertiary">{relativeDay(new Date(event.at))}</Text>
              </HStack>
            ))
          )}
        </CardSection>
      ) : null}
    </>
  )
}

/** The dates a person needs to judge a lapsed plan, in one place. */
function subscriptionDates(data: SubscriptionStatus, tr: (text: string) => string): string[] {
  const date = (at: number) => new Date(at).toLocaleDateString()
  const lines: string[] = []
  if (data.status === 'pastDue' && data.graceEndsAt) {
    lines.push(tr('The cloud computer stops on {date}.').replaceAll('{date}', date(data.graceEndsAt)))
  }
  if (data.periodEnd) lines.push(tr('Current period ends {date}.').replaceAll('{date}', date(data.periodEnd)))
  if (data.status === 'canceled' && data.keepStoppedUntil) {
    lines.push(tr('Its disk is kept until {date}.').replaceAll('{date}', date(data.keepStoppedUntil)))
  }
  return lines
}

function hasActions(data: SubscriptionStatus): boolean {
  return Boolean(
    (data.actions.canChoosePlan && data.plansUrl) ||
      (data.actions.canManageBilling && data.manageUrl) ||
      data.actions.canRetry ||
      (data.actions.canPrepareMigration && data.migration.state === 'ready') ||
      (data.actions.canPrepareMigration && data.migration.state === 'none'),
  )
}

/** A provisioning plan with no machine starts it; one with a machine checks it; a failed one retries. */
function retryLabel(data: SubscriptionStatus, busy: boolean): string {
  if (busy) return data.status === 'failed' ? 'Trying…' : data.hostedComputer ? 'Checking…' : 'Setting up…'
  return data.status === 'failed' ? 'Try again' : data.hostedComputer ? 'Check again' : 'Set up now'
}

function cloudIcon(state: SubscriptionStatus['status']): string {
  switch (state) {
    case 'active':
      return 'checkmark.circle'
    case 'failed':
      return 'exclamationmark.triangle'
    case 'pastDue':
    case 'canceled':
      return 'clock'
    case 'provisioning':
      return 'arrow.clockwise'
    case 'localOnly':
      return 'desktopcomputer'
  }
}

function stateLabel(state: SubscriptionStatus['status']): string {
  switch (state) {
    case 'localOnly':
      return 'On its own'
    case 'provisioning':
      return 'Being set up'
    case 'active':
      return 'Active'
    case 'pastDue':
      return 'Payment due'
    case 'canceled':
      return 'Ended'
    case 'failed':
      return "Couldn't be set up"
  }
}

function machineLabel(state: NonNullable<SubscriptionStatus['hostedComputer']>['state']): string {
  switch (state) {
    case 'provisioning':
      return 'Starting'
    case 'running':
      return 'Running'
    case 'stopped':
      return 'Stopped'
    case 'failed':
      return 'Failed'
  }
}
