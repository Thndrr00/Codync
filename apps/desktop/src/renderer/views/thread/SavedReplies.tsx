import { useEffect, useMemo, useState } from 'react'
import { Button, IconButton, SearchField, Switch } from '../../components/Controls'
import { ModalHeader } from '../../components/Overlay'
import { HStack, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useModel } from '../../lib/observable'
import { useTr } from '../../lib/use-language'
import { useStore } from '../../store/context'
import { SavedReplies as RepliesModel, type SavedReply } from '../../store/saved-replies'
import './saved-replies.css'

/** The saved-reply variables the host fills, named once so a person knows what they can type. */
const SAVED_REPLY_VARIABLES = '{{bot}} · {{computer}} · {{date}} · {{time}} · {{datetime}}'

export function SavedReplies({ botId, draft, insert, close }: { botId: string; draft: string; insert: (text: string) => void; close: () => void }) {
  const store = useStore()
  const tr = useTr()
  const model = useModel(useMemo(() => new RepliesModel(store, botId), [store, botId]))
  const [query, setQuery] = useState('')
  const [name, setName] = useState('')
  const [text, setText] = useState(draft.startsWith('/') ? '' : draft)
  const [global, setGlobal] = useState(false)
  const [id, setId] = useState<string | undefined>()
  const [preview, setPreview] = useState<string | null>(null)
  useEffect(() => { void model.request() }, [model])
  const edit = (reply: SavedReply) => { setId(reply.id); setName(reply.name); setText(reply.text); setGlobal(reply.botId === null); setPreview(null) }
  const save = async () => {
    if (await model.request('saveReply', { id, name, text, scope: global ? 'global' : 'bot' })) { setId(undefined); setName(''); setText(''); setPreview(null) }
  }
  // Insert the reply with its variables filled, so `{{bot}}` reads as this bot's name in the composer.
  const insertReply = async (raw: string) => { insert(await model.expand(raw)); close() }
  const showPreview = async (raw: string) => { setPreview(await model.expand(raw)) }
  return <VStack className="saved-replies">
    <ModalHeader title="Saved replies" onClose={close} />
    <SearchField value={query} onChange={setQuery} prompt="Search saved replies" />
    <Text size="caption2" tone="tertiary">{tr('Variables: {list}').replace('{list}', SAVED_REPLY_VARIABLES)}</Text>
    {model.busy ? <Text tone="secondary">Loading…</Text> : null}
    {model.error ? <HStack gap={8}><Text tone="danger">{model.error}</Text><Button kind="secondary" onClick={() => void model.request()}>Retry</Button></HStack> : null}
    {!model.busy && !model.error && !model.replies.length ? <Text tone="secondary">No saved replies yet. Save text, a prompt, or code below.</Text> : null}
    <VStack className="saved-replies-list">
      {model.replies.filter((r) => `${r.name} ${r.text}`.toLowerCase().includes(query.toLowerCase())).map((reply) => <HStack key={reply.id} gap={8}>
        <Button kind="secondary" disabled={model.busy} onClick={() => void insertReply(reply.text)}>{reply.name} · {reply.botId ? 'This bot' : 'Global'}</Button>
        <IconButton title="Preview" icon="eye" onClick={() => void showPreview(reply.text)} />
        <IconButton title="Edit" icon="pencil" onClick={() => edit(reply)} />
        <IconButton title="Delete" icon="trash" onClick={() => void model.request('deleteReply', { id: reply.id })} />
      </HStack>)}
    </VStack>
    {preview !== null ? <VStack className="saved-replies-preview">
      <Text weight="semibold">{tr('Preview')}</Text>
      <Text as="div" className="saved-replies-preview-text">{preview}</Text>
      <HStack gap={8}><Button kind="secondary" onClick={() => setPreview(null)}>{tr('Close preview')}</Button></HStack>
    </VStack> : null}
    <input className="saved-replies-field" aria-label="Reply name" placeholder="Reply name" maxLength={80} value={name} onChange={(e) => setName(e.target.value)} />
    <textarea className="saved-replies-field" aria-label="Reply text" rows={6} value={text} onChange={(e) => setText(e.target.value)} />
    <Switch on={global} onChange={setGlobal}>Available to every bot on this computer</Switch>
    <HStack gap={8}>
      <Button disabled={model.busy || !name.trim() || !text.trim()} onClick={() => void save()}>{id ? 'Update reply' : 'Save reply'}</Button>
      <Button kind="secondary" disabled={!text.trim()} onClick={() => void showPreview(text)}>{tr('Preview')}</Button>
      {id ? <Button kind="secondary" onClick={() => { setId(undefined); setName(''); setText(''); setPreview(null) }}>Cancel edit</Button> : null}
    </HStack>
  </VStack>
}
