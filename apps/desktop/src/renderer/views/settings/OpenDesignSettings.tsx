import { useEffect, useState } from 'react'
import type { DesignSource } from '@shared/design'
import { Button, CardForm, CardSection, Spinner } from '../../components/Controls'
import { HStack, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useTr } from '../../lib/use-language'
import { StoreContext, useApp, useStore } from '../../store/context'
import { ErrorText, Field } from '../marketplace/pieces'
import { errorText, thisMac } from './parts'

/** The local OpenDesign daemon whose live projects this computer's bots design from. */
export function OpenDesignSettings() {
  const app = useApp()
  const store = app.local
  const tr = useTr()
  if (!store) {
    return (
      <CardForm>
        <Text tone="secondary">{tr(`The OpenDesign connection is kept by ${thisMac}'s host, which isn't running.`)}</Text>
      </CardForm>
    )
  }
  return (
    <StoreContext.Provider value={store}>
      <OpenDesignSettingsBody />
    </StoreContext.Provider>
  )
}

function OpenDesignSettingsBody() {
  const store = useStore()
  const tr = useTr()
  const [source, setSource] = useState<DesignSource | null>(null)
  const [address, setAddress] = useState('')
  const [token, setToken] = useState('')
  const [loading, setLoading] = useState(true)
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState<string | null>(null)

  // The token never comes back, so the address is the only part to fill in again.
  useEffect(() => {
    let active = true
    void (async () => {
      try {
        const answer = await (await store.ready()).call<DesignSource>('designSource', {})
        if (!active) return
        setSource(answer)
        setAddress((current) => current || answer.url || '')
      } catch (e) {
        if (active) setError(errorText(e))
      } finally {
        if (active) setLoading(false)
      }
    })()
    return () => {
      active = false
    }
  }, [store])

  const connect = async () => {
    if (!address.trim() || !token.trim()) return
    setBusy(true)
    setError(null)
    try {
      const connected = await (await store.ready()).call<DesignSource>('setDesignSource', { url: address.trim(), token: token.trim() }, 30_000)
      setSource(connected)
      setAddress(connected.url ?? address.trim())
      setToken('')
    } catch (e) {
      setError(errorText(e))
    } finally {
      setBusy(false)
    }
  }

  const configured = source?.configured === true
  const status = loading
    ? tr('Checking…')
    : !configured
      ? tr('Not connected')
      : source?.healthy
        ? tr('Connected')
        : tr(`Not answering. Is OpenDesign running?`)

  return (
    <CardForm>
      <CardSection
        title="OpenDesign"
        footer="A local OpenDesign (127.0.0.1 only) whose live projects a bot's visual work reads. The token stays in this computer's credential vault; Codync never sends it anywhere else."
      >
        <HStack gap={8} className="settings-row">
          {loading ? <Spinner size={12} /> : null}
          <Text role="status" tone={!configured ? 'secondary' : source?.healthy ? 'text' : 'attention'} grow>
            {status}
          </Text>
        </HStack>
        <VStack gap={6} className="settings-stack">
          <Field
            label="OpenDesign address"
            value={address}
            onChange={setAddress}
            placeholder="http://127.0.0.1:7456"
            mono
          />
          <Field
            label="OpenDesign token"
            secret
            value={token}
            onChange={setToken}
            placeholder="The token OpenDesign prints when it starts"
          />
          <HStack gap={8}>
            <Button disabled={busy || !address.trim() || !token.trim()} onClick={() => void connect()}>
              {busy ? tr('Checking…') : configured ? tr('Save') : tr('Connect')}
            </Button>
            {configured ? <Text size="caption" tone="tertiary">{tr('Enter the token again to change the connection.')}</Text> : null}
          </HStack>
        </VStack>
        {error ? <ErrorText text={error} /> : null}
      </CardSection>
    </CardForm>
  )
}
