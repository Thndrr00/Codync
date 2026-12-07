import { useEffect, useState } from 'react'
import { Button, CardSection, ValueRow } from '../../components/Controls'
import { HStack, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useTr } from '../../lib/use-language'
import { useApp } from '../../store/context'
import { Field } from '../marketplace/pieces'
import { errorText } from './parts'

interface ProviderStatus {
  provider: string
  name: string
  clientId: string
  issuer: string
  scopes: string[]
  clientSecretSet: boolean
}

interface SignInStatus {
  configured: boolean
  providers: ProviderStatus[]
  adminEmails: string[]
  callbackUrl: string
}

const PROVIDERS = ['google', 'microsoft', 'okta']
const NAMES: Record<string, string> = { google: 'Google', microsoft: 'Microsoft', okta: 'Okta' }
const ISSUERS: Record<string, string> = {
  google: 'https://accounts.google.com',
  microsoft: 'https://login.microsoftonline.com/common/v2.0',
  okta: 'https://example.okta.com/oauth2/default',
}

/**
 * The OpenID Connect providers a member can sign in with (docs/reference/sign-in-providers.md),
 * and the emails that always sign in as administrators. Each provider is checked by its discovery
 * document before it is saved; its client secret goes to the vault and is never shown again.
 */
export function SignInProvidersSection() {
  const tr = useTr()
  const app = useApp()
  const [status, setStatus] = useState<SignInStatus | null>(null)
  const [editing, setEditing] = useState<string | null>(null)
  const [clientId, setClientId] = useState('')
  const [clientSecret, setClientSecret] = useState('')
  const [issuer, setIssuer] = useState('')
  const [scopes, setScopes] = useState('openid email profile')
  const [admins, setAdmins] = useState('')
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const [copied, setCopied] = useState(false)

  const client = async () => {
    const local = app.local
    return local ? await local.ready() : null
  }
  const load = async () => {
    const c = await client()
    if (!c) return
    try {
      const answer = await c.call<SignInStatus>('signInSettings', {})
      setStatus(answer)
      setAdmins((answer.adminEmails ?? []).join(', '))
      setError(null)
    } catch (reason) {
      setError(errorText(reason))
    }
  }
  useEffect(() => {
    void load()
  }, [app])

  const edit = (id: string) => {
    const existing = status?.providers.find((entry) => entry.provider === id)
    setEditing(id)
    setClientId(existing?.clientId ?? '')
    setIssuer(existing?.issuer ?? ISSUERS[id] ?? '')
    setScopes((existing?.scopes ?? ['openid', 'email', 'profile']).join(' '))
    setClientSecret('')
    setError(null)
  }
  const save = async () => {
    if (!editing) return
    const c = await client()
    if (!c) return
    setBusy(true)
    setError(null)
    try {
      setStatus(
        await c.call<SignInStatus>('setSignInProvider', {
          provider: editing,
          clientId: clientId.trim(),
          issuer: issuer.trim(),
          scopes: scopes.split(/[\s,]+/).filter(Boolean),
          ...(clientSecret.trim() ? { clientSecret: clientSecret.trim() } : {}),
        }),
      )
      setEditing(null)
      setClientSecret('')
    } catch (reason) {
      setError(errorText(reason))
    }
    setBusy(false)
  }
  const remove = async (id: string) => {
    const c = await client()
    if (!c) return
    setBusy(true)
    try {
      setStatus(await c.call<SignInStatus>('setSignInProvider', { provider: id, remove: true }))
      if (editing === id) setEditing(null)
      setError(null)
    } catch (reason) {
      setError(errorText(reason))
    }
    setBusy(false)
  }
  const saveAdmins = async () => {
    const c = await client()
    if (!c) return
    setBusy(true)
    try {
      setStatus(await c.call<SignInStatus>('setSignInAdmins', { adminEmails: admins.split(/[\s,]+/).filter(Boolean) }))
      setError(null)
    } catch (reason) {
      setError(errorText(reason))
    }
    setBusy(false)
  }
  if (!status) return null
  const callbackUrl = status.callbackUrl
  const editingStatus = status.providers.find((entry) => entry.provider === editing)
  return (
    <CardSection
      title={tr('Sign-in providers')}
      footer={tr(
        'Google, Microsoft or Okta: the member consents in their browser and Codync opens the same session an invitation does. A provider missing a part is refused when saved. Register the callback URL with each provider.',
      )}
    >
      <ValueRow label={tr('Callback URL')}>
        <HStack gap={6}>
          <Text size="caption">{callbackUrl}</Text>
          <Button
            kind="secondary"
            onClick={() => {
              window.codync.app.copy(callbackUrl)
              setCopied(true)
            }}
          >
            {copied ? tr('Copied') : tr('Copy')}
          </Button>
        </HStack>
      </ValueRow>
      {status.providers.map((entry) => (
        <ValueRow key={entry.provider} label={entry.name}>
          <HStack gap={6}>
            <Text size="caption" tone="secondary">{entry.issuer}</Text>
            <Button kind="secondary" onClick={() => edit(entry.provider)}>{tr('Edit')}</Button>
            <Button kind="secondary" disabled={busy} onClick={() => void remove(entry.provider)}>{tr('Remove')}</Button>
          </HStack>
        </ValueRow>
      ))}
      {editing ? (
        <VStack gap={8} className="settings-stack">
          <Field label={tr('Issuer')} value={issuer} onChange={setIssuer} placeholder={ISSUERS[editing]} />
          <Field label={tr('Client id')} value={clientId} onChange={setClientId} />
          <Field
            label={tr('Client secret')}
            value={clientSecret}
            onChange={setClientSecret}
            secret
            placeholder={editingStatus?.clientSecretSet ? tr('Saved: leave empty to keep it') : ''}
          />
          <Field label={tr('Scopes')} value={scopes} onChange={setScopes} />
          <HStack gap={6}>
            <Button disabled={busy || !clientId.trim()} onClick={() => void save()}>
              {busy ? tr('Checking…') : tr('Save provider')}
            </Button>
            <Button kind="secondary" onClick={() => setEditing(null)}>{tr('Cancel')}</Button>
          </HStack>
        </VStack>
      ) : (
        <HStack gap={6} wrap>
          {PROVIDERS.filter((id) => !status.providers.some((entry) => entry.provider === id)).map((id) => (
            <Button key={id} kind="secondary" onClick={() => edit(id)}>
              {tr('Add {provider}').replace('{provider}', NAMES[id] ?? id)}
            </Button>
          ))}
        </HStack>
      )}
      <Field label={tr('Administrator emails')} value={admins} onChange={setAdmins} placeholder="you@example.com" />
      <Text size="caption" tone="secondary">
        {tr('An address here signs in as an administrator every time; the list is read again at each sign-in.')}
      </Text>
      <Button kind="secondary" disabled={busy} onClick={() => void saveAdmins()}>
        {tr('Save administrators')}
      </Button>
      {error ? <Text role="alert" tone="danger">{error}</Text> : null}
    </CardSection>
  )
}
