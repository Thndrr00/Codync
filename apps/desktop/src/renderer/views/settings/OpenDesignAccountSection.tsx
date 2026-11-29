import { useCallback, useEffect, useState } from 'react'
import type { OpenDesignAccount } from '@shared/design'
import { Button, CardSection, Spinner, ValueRow } from '../../components/Controls'
import { HStack, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useTr } from '../../lib/use-language'
import { useStore } from '../../store/context'
import { errorText } from './parts'

/**
 * The optional OpenDesign account: sign in to use the plan and credits behind an OpenDesign
 * account, or stay local. The daemon owns the sign-in (a device flow in the browser) and the
 * credentials; Codync only shows its status and forwards the activation URL and code.
 */
export function OpenDesignAccountSection({ online }: { online: boolean }) {
  const store = useStore()
  const tr = useTr()
  const [account, setAccount] = useState<OpenDesignAccount | null>(null)
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState<string | null>(null)

  const load = useCallback(
    async (quiet = false) => {
      if (!online) return
      try {
        const next = await (await store.ready()).call<OpenDesignAccount>('openDesignAccount', {})
        setAccount(next)
        if (!quiet) setError(null)
      } catch (e) {
        if (!quiet) setError(errorText(e))
      }
    },
    [online, store],
  )

  useEffect(() => {
    void load()
  }, [load])

  // While a device authorization runs, the daemon gains the account after the browser step, so a
  // quiet poll follows it until the status flips or the person cancels.
  useEffect(() => {
    if (!account?.loginInFlight) return
    const timer = window.setInterval(() => void load(true), 2500)
    return () => window.clearInterval(timer)
  }, [account?.loginInFlight, load])

  const act = async (method: string, timeout = 30_000) => {
    setBusy(true)
    setError(null)
    try {
      const next = await (await store.ready()).call<OpenDesignAccount>(method, {}, timeout)
      setAccount(next)
      // The daemon opens the browser itself; only take over when it says it couldn't.
      if (method === 'openDesignSignIn' && next.browserOpenFailed && next.activationUrl) {
        openExternal(next.activationUrl)
      }
    } catch (e) {
      setError(errorText(e))
    } finally {
      setBusy(false)
    }
  }

  const activation = safeHttps(account?.activationUrl)
  const consoleLink = safeHttps(account?.consoleOrigin)
  const name = account?.user?.name?.trim() || account?.user?.email || ''

  return (
    <CardSection
      title="OpenDesign account"
      footer="Optional: sign in to use the plan and credits behind an OpenDesign account. Without one, the local studio, the design tools and artifacts keep working."
    >
      {!online ? (
        <Text tone="secondary">{tr("Connect to this computer to see its OpenDesign account.")}</Text>
      ) : account === null ? (
        <HStack gap={8}>
          <Spinner size={14} />
          <Text tone="secondary">{tr('Checking…')}</Text>
        </HStack>
      ) : !account.configured ? (
        <Text tone="secondary">
          {tr(account.reason ?? 'Start OpenDesign on this computer to sign in to an account.')}
        </Text>
      ) : !account.supported ? (
        <VStack gap={4}>
          <Text tone="secondary">
            {tr(account.reason ?? 'This OpenDesign build has no account support. The local studio keeps working.')}
          </Text>
        </VStack>
      ) : account.loginInFlight ? (
        <VStack gap={10}>
          <Text tone="secondary">
            {account.browserOpenFailed
              ? tr('OpenDesign could not open the browser. Finish signing in with this link and code.')
              : tr('Finish signing in with the link and code OpenDesign opened in your browser.')}
          </Text>
          {activation ? (
            <ValueRow label="Sign-in link" detail={shortLink(activation)}>
              <Button kind="secondary" onClick={() => openExternal(activation)}>
                {tr('Open browser')}
              </Button>
            </ValueRow>
          ) : null}
          {account.userCode ? (
            <ValueRow label="Code" detail={account.userCode}>
              <Button kind="secondary" onClick={() => window.codync.app.copy(account.userCode ?? '')}>
                {tr('Copy')}
              </Button>
            </ValueRow>
          ) : null}
          <HStack gap={8}>
            <Spinner size={14} />
            <Text tone="secondary">{tr('Waiting for the browser…')}</Text>
            <Button kind="secondary" disabled={busy} onClick={() => void act('openDesignSignInCancel', 20_000)}>
              {tr('Cancel')}
            </Button>
          </HStack>
        </VStack>
      ) : account.signedIn ? (
        <VStack gap={2}>
          <ValueRow label="Account" detail={name}>
            {account.user?.email ? (
              <Button kind="secondary" onClick={() => window.codync.app.copy(account.user?.email ?? '')}>
                {tr('Copy email')}
              </Button>
            ) : null}
          </ValueRow>
          {account.plan ? <ValueRow label="Plan" detail={account.plan} /> : null}
          {account.balanceUsd ? <ValueRow label="Credits" detail={`$${account.balanceUsd}`} /> : null}
          <div className="settings-row">
            <Text tone="secondary">
              {tr('OpenDesign models and plan features use this account. The local studio keeps working without it.')}
            </Text>
            <HStack gap={6}>
              {consoleLink ? (
                <Button kind="secondary" onClick={() => openExternal(consoleLink)}>
                  {tr('Plan and billing')}
                </Button>
              ) : null}
              <Button kind="secondary" disabled={busy} onClick={() => void act('openDesignSignOut', 30_000)}>
                {tr('Sign out')}
              </Button>
            </HStack>
          </div>
        </VStack>
      ) : (
        <div className="settings-row">
          <VStack gap={2} grow>
            <Text>{tr('Using OpenDesign locally')}</Text>
            <Text tone="secondary">
              {account.session === 'reauth_required'
                ? tr('The OpenDesign account needs to sign in again.')
                : tr('No account is connected. Sign in only if you want your OpenDesign plan inside Codync.')}
            </Text>
          </VStack>
          <Button disabled={busy || !online} onClick={() => void act('openDesignSignIn')}>
            {busy ? tr('Signing in…') : tr('Sign in')}
          </Button>
        </div>
      )}
      {error ? (
        <Text size="footnote" tone="danger" className="fade-in">
          {error}
        </Text>
      ) : null}
    </CardSection>
  )
}

/** Only HTTPS links leave the app; the daemon's activation URL and console are HTTPS. */
function safeHttps(value: string | null | undefined): string | null {
  if (!value) return null
  try {
    const url = new URL(value)
    return url.protocol === 'https:' ? url.toString() : null
  } catch {
    return null
  }
}

function openExternal(url: string) {
  const safe = safeHttps(url)
  if (safe) window.codync.app.openExternal(safe)
}

function shortLink(url: string): string {
  try {
    return new URL(url).host
  } catch {
    return url
  }
}
