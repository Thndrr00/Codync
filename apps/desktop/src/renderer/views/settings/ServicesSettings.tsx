import { useEffect, useState } from 'react'
import type { ServicesState } from '@shared/models'
import { Button, CardForm, CardSection, ValueRow } from '../../components/Controls'
import { HStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useTr } from '../../lib/use-language'
import { StoreContext, useApp, useStore } from '../../store/context'
import { errorText, thisMac } from './parts'

/** The services with a window of their own, their names and an address to show as a hint. */
const SERVICES: { id: string; title: string; placeholder: string }[] = [
  { id: 'penpot', title: 'Penpot', placeholder: 'https://penpot.example.com' },
  { id: 'gitea', title: 'Gitea', placeholder: 'https://git.example.com' },
  { id: 'karakeep', title: 'Karakeep', placeholder: 'https://keep.example.com' },
  { id: 'outline', title: 'Outline', placeholder: 'https://docs.example.com' },
  { id: 'vaultwarden', title: 'Vaultwarden', placeholder: 'https://vault.example.com' },
  { id: 'immich', title: 'Immich', placeholder: 'https://photos.example.com' },
  { id: 'uptime-kuma', title: 'Uptime Kuma', placeholder: 'https://status.example.com' },
  { id: 'linkding', title: 'Linkding', placeholder: 'https://links.example.com' },
]

/** The user's own web services: where each lives, and the window that opens it. */
export function ServicesSettings() {
  const app = useApp()
  const store = app.local
  const tr = useTr()
  if (!store) {
    return (
      <CardForm>
        <Text tone="secondary">{tr(`Your services are kept by ${thisMac}'s host, which isn't running.`)}</Text>
      </CardForm>
    )
  }
  return (
    <StoreContext.Provider value={store}>
      <ServicesSettingsBody />
    </StoreContext.Provider>
  )
}

function ServicesSettingsBody() {
  const store = useStore()
  const tr = useTr()
  const saved = store.services ?? {}
  const [drafts, setDrafts] = useState<Record<string, string>>({})
  const [busy, setBusy] = useState<string | null>(null)
  const [error, setError] = useState<string | null>(null)

  // What the host says wins whenever it changes (another window saved one).
  useEffect(() => {
    setDrafts((current) => {
      const next: Record<string, string> = {}
      for (const { id } of SERVICES) next[id] = current[id] ?? saved[id] ?? ''
      return next
    })
  }, [saved])

  const online = store.connection.kind === 'online'
  const value = (id: string) => drafts[id] ?? saved[id] ?? ''

  const save = (id: string) => {
    void store.ready().then(async (client) => {
      setBusy(id)
      setError(null)
      try {
        const next = await client.call<ServicesState>('setServiceUrl', { service: id, url: value(id) }, 20_000)
        setDrafts((current) => ({ ...current, [id]: next.services[id] ?? '' }))
      } catch (e) {
        setError(errorText(e))
      } finally {
        setBusy(null)
      }
    })
  }

  return (
    <CardForm>
      <CardSection
        title="Services"
        footer="Your own instances of these services, self-hosted or hosted. Each opens in a window of Codync; the addresses stay on this computer."
      >
        {SERVICES.map(({ id, title, placeholder }) => (
          <ValueRow key={id} label={title}>
            <HStack gap={6}>
              <input
                className="port-field"
                type="url"
                inputMode="url"
                spellCheck={false}
                autoComplete="off"
                placeholder={placeholder}
                aria-label={`${title} address`}
                value={value(id)}
                disabled={busy === id || !online}
                onChange={(e) => setDrafts((current) => ({ ...current, [id]: e.target.value }))}
                onKeyDown={(e) => {
                  if (e.key === 'Enter' && value(id) !== (saved[id] ?? '')) save(id)
                }}
              />
              <Button kind="secondary" disabled={busy === id || !online || value(id) === (saved[id] ?? '')} onClick={() => save(id)}>
                {tr('Save')}
              </Button>
              <Button disabled={!saved[id]} onClick={() => void window.codync.services.open(id)}>
                {tr('Open')}
              </Button>
            </HStack>
          </ValueRow>
        ))}
        {error ? <Text size="footnote" tone="danger" className="fade-in">{error}</Text> : null}
      </CardSection>
    </CardForm>
  )
}
