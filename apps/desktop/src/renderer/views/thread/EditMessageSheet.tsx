import { useEffect, useState } from 'react'
import type { Entry } from '@shared/models'
import type { MessageVersion } from '@shared/slash'
import { Button } from '../../components/Controls'
import { ModalHeader, SheetPage } from '../../components/Overlay'
import { HStack, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useStore } from '../../store/context'
import { relativeTime } from './chat-items'
import './edit-message.css'

/**
 * Editing one of the user's messages, with every earlier version kept: pick a version to compare it
 * with the current text (`messageEditDiff`) and restore it as the newest one (`restoreMessage`).
 * The message already given to the bot keeps `editedFrom`, so the transcript says what it answered.
 */
export function EditMessageSheet({ entry, close, onSaved }: { entry: Entry; close: () => void; onSaved?: () => void }) {
  const store = useStore()
  const [text, setText] = useState(entry.data.text ?? '')
  const [versions, setVersions] = useState<MessageVersion[] | null>(null)
  const [current, setCurrent] = useState(1)
  const [diff, setDiff] = useState<{ from: number; to: number; text: string } | null>(null)
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState<string | null>(null)

  const load = async () => {
    try {
      const answer = await store.messageEdits(entry.botId, entry.id)
      setVersions(answer.versions)
      setCurrent(answer.current)
      setError(null)
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e))
    }
  }
  useEffect(() => { void load() }, [store, entry.id])

  const save = async () => {
    if (busy || !text.trim() || text === (entry.data.text ?? '')) return
    setBusy(true); setError(null)
    try {
      await store.editMessage(entry.botId, entry.id, text)
      onSaved?.()
      close()
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e))
    } finally {
      setBusy(false)
    }
  }

  const compare = async (version: number) => {
    try {
      const answer = await store.messageEditDiff(entry.botId, entry.id, version, current)
      setDiff({ from: version, to: current, text: answer })
      setError(null)
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e))
    }
  }

  const restore = async (version: number) => {
    if (busy) return
    setBusy(true); setError(null)
    try {
      await store.restoreMessage(entry.botId, entry.id, version)
      onSaved?.()
      close()
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e))
    } finally {
      setBusy(false)
    }
  }

  return <SheetPage className="edit-message">
    <ModalHeader title="Edit message" subtitle={entry.data.editedAt ? `Edited ${relativeTime.day(entry.data.editedAt)}` : 'Every earlier version is kept'} onClose={close} />
    <textarea className="edit-message-field" aria-label="Message text" rows={6} value={text} onChange={(e) => setText(e.target.value)} />
    {entry.data.editedFrom ? <Text size="caption2" tone="tertiary">The bot answered: {entry.data.editedFrom}</Text> : null}
    {error ? <Text tone="danger" role="alert">{error}</Text> : null}
    <HStack gap={8}>
      <Button disabled={busy || !text.trim() || text === (entry.data.text ?? '')} onClick={() => void save()}>Save</Button>
      <Button kind="secondary" onClick={close}>Cancel</Button>
    </HStack>
    <VStack gap={6} className="edit-message-history">
      <Text weight="semibold">History</Text>
      {versions === null ? <Text tone="secondary" role="status">Loading history…</Text> : null}
      {versions !== null && versions.length <= 1 ? <Text tone="secondary">No earlier versions yet.</Text> : null}
      {(versions ?? []).map((version) => <HStack key={version.version} gap={8} className="edit-message-version">
        <Text as="div" grow>{`Version ${version.version}${version.current ? ' · current' : ''} · ${version.chars} characters`}</Text>
        {version.current ? null : <>
          <Button kind="secondary" disabled={busy} onClick={() => void compare(version.version)}>Compare</Button>
          <Button kind="secondary" disabled={busy} onClick={() => void restore(version.version)}>Restore</Button>
        </>}
      </HStack>)}
    </VStack>
    {diff ? <VStack gap={4} className="edit-message-diff">
      <HStack gap={8}><Text weight="semibold" grow>{`Versions ${diff.from} → ${diff.to}`}</Text><Button kind="secondary" onClick={() => setDiff(null)}>Close diff</Button></HStack>
      <pre className="edit-message-diff-text">{diff.text || 'No line changed.'}</pre>
    </VStack> : null}
  </SheetPage>
}
