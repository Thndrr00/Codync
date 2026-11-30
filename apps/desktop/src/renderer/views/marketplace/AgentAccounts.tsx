import { useEffect, useRef, useState } from 'react'
import type { Backend } from '@shared/models'
import { Button, CardSection, ChoicePicker, IconButton, SegmentedChoice, Spinner } from '../../components/Controls'
import { Dialog } from '../../components/Overlay'
import { HStack, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useStore } from '../../store/context'
import { useTr } from '../../lib/use-language'
import { errorText } from './market-models'
import { accountLabels } from './account-labels'
import { accountAdd, signInFailureReason } from '../../lib/account-add'
import { chosenRotation, settledRotation } from './account-rotation'

type RotationMode = 'manual' | 'roundRobin' | 'onRateLimit'

interface AccountRotation {
  mode: RotationMode
  accountId: string | null
  cursor: number
  rev: number
}

interface AccountRow {
  id: string
  name: string
  email?: string | null
  state: 'ready' | 'resting' | 'signedOut'
  restingReason?: string | null
}

/**
 * The accounts an agent keeps on this computer: the computer's own sign-in and the isolated
 * profiles a bot can pick. Account sign-in can take a few minutes; the host call waits for it.
 */
export function AgentAccounts({ backend, onChanged }: { backend: Backend; onChanged: () => void }) {
  const store = useStore()
  const tr = useTr()
  const host = store.hostName
  const [accounts, setAccounts] = useState<AccountRow[]>([])
  const [rotation, setRotation] = useState<AccountRotation>({ mode: 'manual', accountId: null, cursor: 0, rev: 0 })
  const [loading, setLoading] = useState(true)
  const [adding, setAdding] = useState(false)
  const [removing, setRemoving] = useState<string | null>(null)
  const [disconnecting, setDisconnecting] = useState(false)
  const [saving, setSaving] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const saveSequence = useRef(0)
  const [confirmRemove, setConfirmRemove] = useState<AccountRow | null>(null)
  const [confirmSignOut, setConfirmSignOut] = useState(false)

  useEffect(() => {
    let cancelled = false
    const loadedAt = saveSequence.current
    setLoading(true)
    setError(null)
    const client = store.ready()
    client.then((hostClient) => Promise.all([
      hostClient.call<{ accounts: AccountRow[] }>('accountStates', { backend: backend.id }),
      hostClient.call<{ rotation: AccountRotation }>('accountRotation', { backend: backend.id }),
    ])).then(([states, policy]) => {
      if (!cancelled) {
        setAccounts(states.accounts)
        // A choice made while the first read was on its way stays selected.
        if (saveSequence.current === loadedAt) setRotation(policy.rotation)
      }
    }).catch((cause: unknown) => {
      if (!cancelled) setError(`Couldn't load accounts: ${errorText(cause)}`)
    }).finally(() => {
      if (!cancelled) setLoading(false)
    })
    return () => { cancelled = true }
  }, [backend.id, store])

  const labels = accountLabels(accounts, backend.name)
  const busy = loading || adding || removing !== null || disconnecting || saving

  const saveRotation = async (mode: RotationMode, accountId: string | null) => {
    // OpenBot triage-18351: show the saved choice at once; an older answer or a refresh must not snap it back.
    const before = rotation
    const picked = chosenRotation(rotation, mode, accountId)
    const sequence = ++saveSequence.current
    setRotation(picked)
    setSaving(true)
    setError(null)
    try {
      const client = await store.ready()
      const saved = await client.call<{ rotation: AccountRotation }>('setAccountRotation', {
        backend: backend.id,
        mode,
        accountId,
      })
      const latest = sequence === saveSequence.current
      setRotation((current) => settledRotation(current, saved.rotation, latest))
      if (latest) onChanged()
    } catch (cause) {
      if (sequence === saveSequence.current) {
        setRotation(before)
        setError(`Couldn't save the rotation: ${errorText(cause)}`)
      }
    } finally {
      if (sequence === saveSequence.current) setSaving(false)
    }
  }

  const add = async () => {
    setAdding(true)
    setError(null)
    try {
      const account = await store.authenticateAgentAccount(backend.id)
      const row: AccountRow = { ...account, state: 'ready' }
      setAccounts((current) => [...current.filter((item) => item.id !== account.id), row])
      onChanged()
    } catch (cause) {
      setError(`Couldn't add the account: ${signInFailureReason(errorText(cause))}`)
    }
    setAdding(false)
  }

  const remove = async (account: AccountRow) => {
    setConfirmRemove(null)
    setRemoving(account.id)
    setError(null)
    try {
      await store.deleteAgentAccount(account.id)
      setAccounts((current) => current.filter((item) => item.id !== account.id))
      if (rotation.accountId === account.id) await saveRotation(rotation.mode, null)
      onChanged()
    } catch (cause) {
      setError(`Couldn't remove the account: ${errorText(cause)}`)
    }
    setRemoving(null)
  }

  const signOut = async () => {
    setConfirmSignOut(false)
    setDisconnecting(true)
    setError(null)
    try {
      await store.signOutAgent(backend.id)
      onChanged()
    } catch (cause) {
      setError(`Couldn't sign out: ${errorText(cause)}`)
    }
    setDisconnecting(false)
  }

  const defaultDetail = backend.signedIn === true
    ? (backend.email ? `Signed in as ${backend.email} on ${host}.` : `Signed in on ${host}.`)
    : backend.signedIn === false ? `Not signed in on ${host}.`
    : `Couldn't tell whether ${host} is signed in.`

  // A second Gemini account is added with a code; the page keeps the first account signed in.
  const addingAccount = accountAdd({ backendId: backend.id, hasFirstAccount: backend.signedIn === true || accounts.length > 0, adding })

  const rotationDetail = rotation.mode === 'roundRobin'
    ? 'A bot without a pinned account uses the next available account each turn.'
    : rotation.mode === 'onRateLimit'
      ? 'A bot without a pinned account changes accounts only when its current one runs out or is rate limited.'
      : 'Bots use the account chosen below or their own pinned account.'

  return (
    <CardSection title={tr('Accounts')} footer={`Each account keeps its own sign-in on ${host}. Bots can use the default account or any isolated one.`}>
      <HStack gap={10}>
        <VStack grow gap={2}>
          <Text size="body" weight="medium" tone="text">{tr('Default account')}</Text>
          <Text size="subheadline" tone="secondary" className="selectable">{defaultDetail}</Text>
        </VStack>
        {backend.signOut ? (
          <Button kind="secondary" disabled={busy} onClick={() => setConfirmSignOut(true)}>
            {disconnecting ? 'Signing out...' : 'Disconnect'}
          </Button>
        ) : null}
      </HStack>
      <HStack gap={10}>
        <VStack grow gap={2}>
          <Text size="body" weight="medium" tone="text">Account rotation</Text>
          <Text size="subheadline" tone="secondary">{rotationDetail}</Text>
        </VStack>
        <SegmentedChoice
          selection={rotation.mode}
          options={[
            { id: 'manual', label: 'Manual' },
            { id: 'roundRobin', label: 'Each turn' },
            { id: 'onRateLimit', label: 'On limit' },
          ]}
          onChange={(mode) => { void saveRotation(mode, rotation.accountId) }}
        />
      </HStack>
      {rotation.mode === 'manual' ? (
        <HStack gap={10}>
          <VStack grow gap={2}>
            <Text size="body" weight="medium" tone="text">Rotation account</Text>
            <Text size="subheadline" tone="secondary">The account bots without a pin use; Default keeps the computer's own sign-in.</Text>
          </VStack>
          <ChoicePicker
            selection={rotation.accountId ?? ''}
            options={[
              { id: '', label: 'Default account' },
              ...accounts.map((account, index) => ({ id: account.id, label: labels[index].label })),
            ]}
            onChange={(id) => { void saveRotation(rotation.mode, id || null) }}
          />
        </HStack>
      ) : null}
      {loading ? (
        <HStack gap={8}>
          <Spinner size={12} />
          <Text size="subheadline" tone="secondary">Loading accounts...</Text>
        </HStack>
      ) : accounts.map((account, index) => (
        <HStack key={account.id} gap={10}>
          <VStack grow gap={2}>
            <Text size="body" weight="medium" tone="text">{labels[index].label}</Text>
            <Text size="subheadline" tone="secondary" className="selectable">
              {account.email ? `Signed in as ${account.email} on ${host}.` : `Isolated account on ${host}.`}
              {labels[index].sameEmailAs !== null ? ` Same email as Account ${labels[index].sameEmailAs}.` : ''}
              {account.state === 'ready' ? ' Ready.' : account.state === 'signedOut' ? ' Signed out.' : ' Resting.'}
            </Text>
          </VStack>
          <IconButton
            title={`Remove ${labels[index].label}`}
            icon="trash"
            disabled={busy}
            onClick={() => setConfirmRemove(account)}
          />
        </HStack>
      ))}
      <HStack gap={10}>
        <VStack grow gap={2}>
          <Text size="body" weight="medium" tone="text">{tr(addingAccount.label)}</Text>
          <Text size="subheadline" tone="secondary">
            {adding ? `Finish signing in in the browser on ${host}...` : tr(addingAccount.detail)}
          </Text>
        </VStack>
        <Button disabled={busy} onClick={() => { void add() }}>
          {adding ? 'Signing in...' : '+ ' + tr(addingAccount.label)}
        </Button>
      </HStack>
      {error ? <Text size="caption" tone="attention" className="selectable">{error}</Text> : null}
      <Dialog
        open={confirmRemove !== null}
        title="Remove account?"
        message={confirmRemove ? `${confirmRemove.name} will be signed out and its saved sign-in removed from ${host}. Bots using it will need another account.` : null}
        actions={[{ title: 'Remove', destructive: true, action: () => { if (confirmRemove) void remove(confirmRemove) } }]}
        onClose={() => setConfirmRemove(null)}
      />
      <Dialog
        open={confirmSignOut}
        title={`Sign out of ${backend.name}?`}
        message={`This removes the computer's own sign-in on ${host}, as if you no longer have this account. Isolated accounts are not affected.`}
        actions={[{ title: 'Sign out', destructive: true, action: () => { void signOut() } }]}
        onClose={() => setConfirmSignOut(false)}
      />
    </CardSection>
  )
}
