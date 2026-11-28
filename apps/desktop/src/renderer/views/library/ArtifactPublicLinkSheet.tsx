import { useEffect, useState } from 'react'
import type { Artifact, ArtifactPublicLink } from '@shared/artifacts'
import { Button, ChoicePicker, Spinner } from '../../components/Controls'
import { Dialog, ModalHeader, Sheet, SheetPage } from '../../components/Overlay'
import { HStack, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useTr } from '../../lib/use-language'
import { useStore } from '../../store/context'

const EXPIRY_CHOICES: { id: number; label: string }[] = [
  { id: 7, label: '7 days' },
  { id: 30, label: '30 days' },
  { id: 90, label: '90 days' },
]

/**
 * An artifact's public links ("Anyone with the link"): create one, copy its HTTPS URL, or revoke it.
 * The host uploads the version shown now as a snapshot, so a later publish leaves the link unchanged.
 */
export function ArtifactPublicLinkSheet({ artifact, onClose }: { artifact: Artifact; onClose: () => void }) {
  const tr = useTr()
  const store = useStore()
  const [links, setLinks] = useState<ArtifactPublicLink[] | null>(null)
  const [error, setError] = useState<string | null>(null)
  const [days, setDays] = useState(7)
  const [creating, setCreating] = useState(false)
  const [copied, setCopied] = useState<string | null>(null)
  const [revoking, setRevoking] = useState<ArtifactPublicLink | null>(null)
  const [round, setRound] = useState(0)
  useEffect(() => {
    let live = true
    setLinks(null)
    setError(null)
    store.artifacts.publicLinks(store.client, artifact.botId, artifact.id).then(
      (answer) => live && setLinks(answer),
      (e: unknown) => live && setError(e instanceof Error ? e.message : String(e)),
    )
    return () => {
      live = false
    }
  }, [store, store.client, artifact.botId, artifact.id, round])

  const copy = (link: ArtifactPublicLink) => {
    if (!link.url) return
    void window.codync.app.copy(link.url)
    setCopied(link.id)
  }
  const create = () => {
    setCreating(true)
    setError(null)
    setCopied(null)
    store.artifacts.publishLink(store.client, artifact.botId, artifact.id, days).then(
      (link) => {
        void window.codync.app.copy(link.url)
        setCopied(link.id)
        setRound((n) => n + 1)
      },
      (e: unknown) => setError(e instanceof Error ? e.message : String(e)),
    ).finally(() => setCreating(false))
  }
  const revoke = (link: ArtifactPublicLink) => {
    setRevoking(null)
    setError(null)
    store.artifacts.revokeLink(store.client, artifact.botId, artifact.id, link.id).then(
      () => setRound((n) => n + 1),
      (e: unknown) => setError(e instanceof Error ? e.message : String(e)),
    )
  }

  return (
    <Sheet open onClose={onClose} width={620}>
      <SheetPage>
        <ModalHeader title={tr('Public link')} subtitle={artifact.title} onClose={onClose} closeTitle={tr('Close')} />
        <VStack gap={12}>
          <Text size="caption" tone="secondary">
            {tr('Anyone with the link can open this version of the artifact. It is served from Codync’s cloud, so it opens even when this computer is offline, until it expires or you revoke it.')}
          </Text>
          <HStack gap={8} align="center">
            <ChoicePicker selection={days} options={EXPIRY_CHOICES} onChange={setDays} />
            <Button kind="primary" onClick={create} disabled={creating}>{creating ? tr('Creating…') : tr('Create public link')}</Button>
            {copied ? <Text size="caption2" tone="tertiary">{tr('Copied')}</Text> : null}
          </HStack>
          {error ? (
            <VStack gap={8}>
              <Text size="caption" tone="danger" role="alert">{error}</Text>
              <HStack justify="flex-end">
                <Button kind="secondary" onClick={() => setRound((n) => n + 1)}>{tr('Refresh')}</Button>
              </HStack>
            </VStack>
          ) : null}
          {links === null ? (
            error ? null : (
              <HStack gap={8}>
                <Spinner size={16} />
                <Text size="callout" tone="secondary">{tr('Loading links…')}</Text>
              </HStack>
            )
          ) : links.length ? (
            <VStack gap={8}>
              {links.map((link) => (
                <HStack key={link.id} gap={10} className="outlined-card library-row">
                  <VStack gap={1} grow shrink>
                    <Text size="callout" truncate title={link.url}>{link.url ?? tr('This link no longer works')}</Text>
                    <Text size="caption2" tone="tertiary">{stateLine(tr, link)}</Text>
                  </VStack>
                  {link.state === 'active' ? (
                    <Button kind="secondary" onClick={() => copy(link)}>{copied === link.id ? tr('Copied') : tr('Copy')}</Button>
                  ) : null}
                  {link.state !== 'revoked' ? (
                    <Button kind="secondary" onClick={() => setRevoking(link)}>{tr('Revoke')}</Button>
                  ) : null}
                </HStack>
              ))}
            </VStack>
          ) : (
            <Text size="callout" tone="secondary">{tr('No public links yet.')}</Text>
          )}
        </VStack>
      </SheetPage>
      <Dialog
        open={revoking !== null}
        title={tr('Revoke public link?')}
        message={tr('Anyone with this link will no longer be able to open the artifact. A new link can be made later.')}
        onClose={() => setRevoking(null)}
        actions={[{ title: 'Revoke link', destructive: true, action: () => revoking && revoke(revoking) }]}
      />
    </Sheet>
  )
}

function stateLine(tr: (text: string) => string, link: ArtifactPublicLink): string {
  const when = new Date(link.expiresAt).toLocaleString()
  switch (link.state) {
    case 'active':
      return `${tr('Expires')} ${when}`
    case 'expired':
      return `${tr('Expired')} ${when}`
    case 'revoked':
      return tr('Revoked')
  }
}
