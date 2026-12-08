import { useCallback, useEffect, useRef, useState } from 'react'
import { Button, CardForm, CardSection, ChoicePicker, Spinner } from '../../components/Controls'
import { ModalHeader, SheetPage } from '../../components/Overlay'
import { HStack, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useApp, useStore } from '../../store/context'
import { useTr } from '../../lib/use-language'
import { errorText, market, xFailure, xSignedIn, type XStatus } from './market-models'
import { ErrorText, Field } from './pieces'

/** How often the sheet looks for the sign-in that finishes in the browser on the computer (openbot X app). */
const POLL_MS = 1500

/**
 * The computer's X account: who answers there, and the account itself. Signing in opens the X page
 * in the browser on the computer; the sheet waits and reads the account again. Nothing here holds a
 * token — the host keeps it.
 */
export function XSheet({ initial, onChanged }: { initial: XStatus | null; onChanged: (status: XStatus | null) => void }) {
  const tr = useTr()
  const store = useStore()
  const app = useApp()
  const [status, setStatus] = useState<XStatus | null>(initial)
  const [agent, setAgent] = useState(initial?.agentId ?? '')
  const [clientId, setClientId] = useState('')
  const [waiting, setWaiting] = useState(false)
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const alive = useRef(true)
  // The sheet outlives a parent render; the newest callback is the one to call.
  const changed = useRef(onChanged)
  changed.current = onChanged
  const signedIn = xSignedIn(status)
  const bots = [...(app.local?.roster ?? [])].filter((bot) => bot.kind !== 'group' && bot.backend !== 'external')
  const options = bots.map((bot) => ({ id: bot.id, label: bot.name }))
  // A poll that failed leaves the account configured, so it is said here rather than looking healthy.
  const pollerFailure = xFailure(status)

  const read = useCallback(async () => {
    try {
      const next = await market.xStatus(await store.ready())
      if (!alive.current) return
      setStatus(next)
      setAgent((current) => current || next.agentId || '')
      changed.current(next)
      // The browser part is done once the account is there.
      if (xSignedIn(next)) setWaiting(false)
    } catch (e) {
      if (alive.current) setError(errorText(e))
    }
  }, [store])

  useEffect(() => {
    alive.current = true
    return () => {
      alive.current = false
    }
  }, [])

  useEffect(() => {
    void read()
  }, [read])

  useEffect(() => {
    if (!waiting) return
    const timer = setInterval(() => void read(), POLL_MS)
    return () => clearInterval(timer)
  }, [waiting, read])

  const act = async (work: () => Promise<XStatus>) => {
    setBusy(true)
    setError(null)
    try {
      const next = await work()
      if (!alive.current) return
      setStatus(next)
      setAgent((current) => current || next.agentId || '')
      changed.current(next)
    } catch (e) {
      if (alive.current) setError(errorText(e))
    } finally {
      if (alive.current) setBusy(false)
    }
  }

  const signIn = async () => {
    if (!agent || !clientId.trim()) return
    setBusy(true)
    setError(null)
    try {
      const next = await market.xSignIn(await store.ready(), agent, clientId.trim())
      if (!alive.current) return
      setStatus(next)
      changed.current(next)
      setWaiting(!xSignedIn(next))
    } catch (e) {
      if (alive.current) setError(errorText(e))
    } finally {
      if (alive.current) setBusy(false)
    }
  }

  /** Picking an agent while signed in reassigns it; before that it is the agent `xSignIn` gets. */
  const chooseAgent = (id: string) => {
    setAgent(id)
    if (signedIn) void act(async () => market.setXAgent(await store.ready(), id))
  }

  const handle = status?.handle ?? tr('Connected')
  const agentLine = status?.agentName
    ? tr('Answers with {agent}').replace('{agent}', status.agentName)
    : tr('Pick the agent that answers on X.')

  return (
    <SheetPage>
      <ModalHeader
        title="X"
        subtitle={tr('Reply to a post on X and the agent you pick answers there. Only you can write to it.')}
      />
      <CardForm>
        <CardSection>
          <VStack gap={10}>
            {status === null && !error ? (
              <HStack gap={8}><Spinner size={16} /><Text tone="secondary">{tr('Checking the X account…')}</Text></HStack>
            ) : signedIn ? (
              <>
                <VStack gap={2}>
                  <Text tone="text" weight="medium">{handle}</Text>
                  <Text size="caption" tone="secondary">{agentLine}</Text>
                </VStack>
                {waiting ? <Text size="caption" tone="secondary">{tr('Finish signing in in the browser on this computer.')}</Text> : null}
                {pollerFailure ? <Text size="caption" tone="secondary">{tr('X stopped answering: {reason}').replace('{reason}', pollerFailure)}</Text> : null}
                <VStack gap={4}>
                  <Text size="caption" tone="secondary">{tr('Agent')}</Text>
                  <ChoicePicker selection={agent} options={options} onChange={chooseAgent} />
                </VStack>
                <HStack gap={8}>
                  <Button kind="secondary" disabled={busy} onClick={() => void act(async () => market.xSignOut(await store.ready()))}>
                    {tr('Sign out')}
                  </Button>
                </HStack>
              </>
            ) : (
              <>
                <Text tone="secondary">
                  {tr('X adds one agent to this computer. Reply to any post and mention your bot with what you want: summarize it, translate it, draft a reply. The answer comes back as a reply on X; the agent never posts, likes or follows on its own.')}
                </Text>
                <VStack gap={4}>
                  <Text size="caption" tone="secondary">{tr('Agent')}</Text>
                  <ChoicePicker selection={agent} options={options} onChange={setAgent} />
                </VStack>
                {bots.length === 0 ? <Text size="caption" tone="secondary">{tr('Add a bot first.')}</Text> : null}
                <Field
                  label={tr("The X app's OAuth 2.0 client id")}
                  placeholder={tr('From the X developer portal. The app must allow the loopback address this computer opens.')}
                  value={clientId}
                  onChange={setClientId}
                />
                <HStack gap={8}>
                  <Button disabled={!agent || !clientId.trim() || busy} onClick={() => void signIn()}>
                    {busy ? tr('Opening X…') : tr('Sign in to X')}
                  </Button>
                </HStack>
                {waiting ? <Text size="caption" tone="secondary">{tr('Finish signing in in the browser on this computer.')}</Text> : null}
              </>
            )}
            {error ? <ErrorText text={error} /> : null}
          </VStack>
        </CardSection>
      </CardForm>
    </SheetPage>
  )
}
