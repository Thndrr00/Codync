import { useEffect, useLayoutEffect, useRef, useState, useSyncExternalStore, type ReactNode } from 'react'
import { groupFastMode } from '@shared/fast-mode'
import { artifactDraftKey, artifactQuote, type Artifact } from '@shared/artifacts'
import { isGroup, isWorkingIn, quoteOf, type Bot, type Entry } from '@shared/models'
import type { PickedFile } from '@shared/ipc'
import { Icon } from '../../components/Icon'
import { Button, DropdownMenu, IconButton } from '../../components/Controls'
import { Text } from '../../components/Text'
import { RecordingPill } from '../../components/RecordingPill'
import { Sheet, usePresence } from '../../components/Overlay'
import { VoiceChatSettingsView } from '../settings/VoiceChatSettingsView'
import { QueuedStrip } from './QueuedStrip'
import { HStack, VStack } from '../../components/Stack'
import { useModel } from '../../lib/observable'
import { useTr } from '../../lib/use-language'
import { useStore } from '../../store/context'
import { MAX_FILE_SIZE, type OutgoingFile } from '../../store/outgoing-files'
import { pluginsFor } from '../marketplace/plugins'
import { officeTextPaste, pastedFiles, readPicked } from './composer-files'
import { composerEnter } from './composer-keyboard'
import { CommandMenu, MentionMenu, useComposerMenu } from './ComposerMenu'
import { MediaSheet } from './MediaSheet'
import { ComposerAttachment } from './ComposerAttachment'
import { QuoteRow } from './ChatRows'
import { indentList, insertCodeBlock, wrapInCode, type ComposerEdit } from './composer-edits'
import { useDictation } from './dictation-platform'
import type { MediaKind } from '@shared/media'
import { DictationEngineMenu } from './DictationEngineMenu'
import { mentionSuggestions, returnMentions, withMention } from './mentions'
import { builtInCommand, returnRuns, slashCommands, slashQuery, type SlashCommand } from './slash-commands'
import { useVoiceShortcut } from './voice-shortcut-keys'
import { pageNotice } from '../../lib/page-notice'
import { composerFocusAfter } from '../../lib/composer-focus'

type Trailing = 'interrupt' | 'stop' | 'call' | 'send'

/**
 * The message box under a chat: send, or stop while the bot (or the group) is working there. A leading `/` lists
 * the commands (a group's are its bots'); in a group, typing `@` lists its bots. While `reply` is set, the
 * message it quotes sits at the top of the box and goes out with the next send. Under an artifact, `about` is the
 * artifact: the box keeps a draft of its own, and every message replies to the artifact's card.
 */
export function Composer({ botId, thread = null, reply = null, about = null, cancelReply, onCall, onInterrupt, openPage }: {
  botId: string
  /** A document's side conversation (`doc:<id>`) the message goes to, instead of the chat. */
  thread?: string | null
  reply?: Entry | null
  about?: Artifact | null
  cancelReply?: () => void
  /** Starts a voice call; while the box is empty it takes the send button's place. */
  onCall?: (() => void) | null
  /** Interrupts the bot while it is speaking in a voice call. */
  onInterrupt?: (() => void) | null
  /** Opens a page artifact the agent just published; web links use the system browser. */
  openPage?: (artifactId: string) => void
}) {
  const store = useStore()
  // Remount transient editor state (selection, attachments, IME) when its destination changes.
  return <DestinationComposer key={JSON.stringify([store.contextId, store.computer.id, botId, thread, about?.id])}
    botId={botId} thread={thread} about={about} reply={reply} cancelReply={cancelReply} onCall={onCall} onInterrupt={onInterrupt} openPage={openPage} />
}

function DestinationComposer({ botId, thread, reply, about, cancelReply, onCall, onInterrupt, openPage }: {
  botId: string; thread: string | null; about: Artifact | null; reply: Entry | null; cancelReply?: () => void; onCall?: (() => void) | null; onInterrupt?: (() => void) | null; openPage?: (artifactId: string) => void
}) {
  const store = useStore()
  const tr = useTr()
  const plugins = useModel(pluginsFor(store))
  const bot = store.bots.get(botId) ?? null
  const drafts = store.composerDrafts
  // A document's conversation keeps its own draft.
  const draftKey = thread ? `${botId}/${thread}` : about ? artifactDraftKey(about) : botId
  const draft = useSyncExternalStore(drafts.subscribe, () => drafts.get(draftKey))
  const setDraft = (text: string) => drafts.set(draftKey, text)
  const [files, setFiles] = useState<OutgoingFile[]>([])
  const [voiceSettings, setVoiceSettings] = useState(false)
  const dictation = useDictation((change) => drafts.set(draftKey, change(drafts.get(draftKey))), () => setVoiceSettings(true))
  const field = useRef<HTMLTextAreaElement>(null)
  const measure = useRef<HTMLDivElement>(null)
  const composing = useRef(false)
  /** Text pasted into this draft since the last send. */
  const pasted = useRef<string[]>([])
  const working = !!bot && isWorkingIn(bot, botId)
  const empty = !draft.trim() && !files.length
  /** A session the person runs in their own terminal: it is read here, answered in that terminal. */
  const terminal = !!bot && bot.backend === 'external'
  const canSend = !terminal && !empty && (store.connection.kind === 'online' || (store.canQueue && !files.length))
  const canAttach = !!bot && !terminal

  const members = bot && isGroup(bot) ? store.members(bot) : []
  // The page the agent just put here: the notice stays with this conversation, including side threads.
  const notice = pageNotice(store.chatEntries(botId).filter((e) => e.kind === 'agent' && (e.threadId ?? null) === thread).at(-1) ?? null)

  const name = bot?.name ?? ''
  const placeholder = terminal
    ? tr('This bot runs in your terminal — reply there; approvals still work here')
    : about
      ? tr('Message about “{title}”').replace('{title}', about.title)
      : reply || thread
      ? thread
        ? tr('Message {name} in this thread').replace('{name}', name)
        : tr('Reply…')
      : bot && isGroup(bot)
        ? tr('Ask everyone · @ to ask one bot')
        : working
          ? tr('Message {name}').replace('{name}', name)
          : tr('Ask {name}').replace('{name}', name)

  // A routine's "Try it" fills the chat's box (an artifact's leaves it for the chat).
  const routineDraft = about ? undefined : store.routineDrafts.get(botId)
  useEffect(() => {
    if (routineDraft === undefined) return
    const incoming = store.consumeRoutineDraft(botId)
    if (incoming === undefined) return
    const previous = drafts.get(draftKey)
    drafts.set(draftKey, previous ? `${previous}\n${incoming}` : incoming)
    field.current?.focus()
  }, [routineDraft, botId, store, drafts])

  // Picking a message to reply to brings the caret here.
  useEffect(() => {
    if (reply) field.current?.focus()
  }, [reply])

  // A new thread's composer takes the caret as soon as it mounts. `Composer` keys this component by
  // destination, so opening a thread remounts the field instead of reusing the old chat's focus.
  useEffect(() => {
    if (thread) field.current?.focus()
  }, [thread])

  // Measure a separate, wrapping copy: collapsing the live textarea to zero breaks its
  // height transition, caret scroll and IME composition. Observe font/width changes too.
  useLayoutEffect(() => {
    const el = field.current
    const mirror = measure.current
    if (!el || !mirror) return
    const resize = () => {
      const style = getComputedStyle(el)
      const line = parseFloat(style.lineHeight)
      const padding = parseFloat(style.paddingTop) + parseFloat(style.paddingBottom)
      const height = Math.min(mirror.getBoundingClientRect().height, line * 8 + padding)
      el.style.height = `${height}px`
    }
    resize()
    const observer = new ResizeObserver(resize)
    observer.observe(mirror)
    return () => observer.disconnect()
  }, [])

  const suggestions = mentionSuggestions(draft, members)
  const mention = (member: Bot) => {
    setDraft(withMention(draft, member))
    field.current?.focus()
  }
  const mentionMenu = useComposerMenu(draft, suggestions, mention, returnMentions)

  const slash = slashQuery(draft)
  const commands = slash === null ? [] : slashCommands(bot, slash, plugins.installedSkills, members)
  // The image and video picker: which command opened it.
  const [media, setMedia] = useState<MediaKind | null>(null)

  const run = (command: SlashCommand) => {
    if (!bot) return
    switch (command.action.kind) {
      case 'fast':
        if (isGroup(bot)) {
          // Each member's own Fast mode: all on, or all back off.
          const fast = groupFastMode(members)
          for (const m of fast?.members ?? []) store.setFastMode(m, fast?.state === 'off')
        } else {
          store.setFastMode(bot, !bot.fastMode)
        }
        setDraft('')
        break
      case 'skill':
        setDraft(`/${command.action.id} `)
        break
      case 'media':
        setMedia(command.action.media)
        break
    }
    field.current?.focus()
  }
  const commandMenu = useComposerMenu(draft, commands, run, returnRuns)
  // The caret stays in the field while a picker is open, so the field carries the listbox
  // relationship and the id of the highlighted row for screen readers (NVDA, #14099).
  const activeMenu = commandMenu.shown.length ? commandMenu : mentionMenu.shown.length ? mentionMenu : null

  const append = (incoming: PickedFile[]) => {
    if (!canAttach) return
    const accepted: OutgoingFile[] = []
    for (const f of incoming) {
      if (f.data.length > MAX_FILE_SIZE) {
        store.setError(tr('{name} is larger than 100 MB.').replaceAll('{name}', () => f.name))
        continue
      }
      accepted.push({ id: crypto.randomUUID(), name: f.name, data: f.data })
    }
    setFiles((list) => [...list, ...accepted])
  }

  // A composer shortcut edits one range and moves the selection; it never replaces the draft or sends.
  const pendingSelection = useRef<[number, number] | null>(null)
  useLayoutEffect(() => {
    const el = field.current
    if (el && pendingSelection.current) {
      el.focus()
      el.setSelectionRange(pendingSelection.current[0], pendingSelection.current[1])
      pendingSelection.current = null
    }
  }, [draft])
  const applyEdit = (edit: ComposerEdit | null) => {
    if (!edit) return
    pendingSelection.current = [edit.selectionStart, edit.selectionEnd]
    setDraft(draft.slice(0, edit.start) + edit.replacement + draft.slice(edit.end))
  }
  // The textarea keeps its selection when the menu takes focus, so it is still there at click time.
  const fieldSelection = () => {
    const el = field.current
    return { start: el ? el.selectionStart : draft.length, end: el ? el.selectionEnd : draft.length }
  }

  const submit = () => {
    const command = files.length ? null : builtInCommand(bot, draft, members)
    if (!command && !canSend) return
    // Words still on their way would land in the emptied box (and the shortcut's tap would send them again).
    dictation.cancel()
    if (command) return run(command)
    if (!canSend || terminal) return
    store.send(draft, botId, { files, pasted: pasted.current, replyTo: reply ? quoteOf(reply) : about && artifactQuote(about), thread })
    cancelReply?.()
    pasted.current = []
    setDraft('')
    setFiles([])
    if (composerFocusAfter('send')) field.current?.focus()
  }
  useVoiceShortcut(dictation, draft, submit, () => field.current?.focus())

  const trailing: Trailing = terminal ? 'send' : onInterrupt && !draft && !files.length ? 'interrupt' : working && !draft && !files.length ? 'stop' : onCall && !draft && !files.length ? 'call' : 'send'
  const [symbol, label] = ({
    interrupt: ['stop.fill', 'Interrupt'],
    stop: ['stop.fill', tr('Stop')],
    call: ['waveform', tr('Call')],
    send: ['arrow.up', 'Send'],
  } as const)[trailing]
  const enabled = trailing !== 'send' || canSend

  return (
    <VStack>
      <ComposerReveal open={notice !== null}>
        {notice ? (
          <HStack gap={8} className="composer-page-notice">
            <Text size="caption" tone="secondary" truncate grow>{tr('The agent opened a page')}</Text>
            <Button kind="secondary" onClick={() => /^https?:\/\//i.test(notice.href) ? window.codync.app.openExternal(notice.href) : openPage?.(notice.href)}>
              {tr(notice.label)}
            </Button>
          </HStack>
        ) : null}
      </ComposerReveal>
      {/* The messages waiting behind the running turn, with what can be done with the next one. */}
      <QueuedStrip botId={botId} thread={thread} />
      <div
        className="composer"
        onDragOver={(e) => {
          if (canAttach && e.dataTransfer.types.includes('Files')) e.preventDefault()
        }}
        onDrop={(e) => {
          if (!canAttach) return
          e.preventDefault()
          void readPicked([...e.dataTransfer.files]).then(append)
        }}
      >
        <div className="composer-surface">
          <CommandMenu menu={commandMenu} />
          <MentionMenu menu={mentionMenu} />
          <ComposerReveal open={!!reply}>
            {reply ? (
              <HStack gap={4} className="composer-reply">
                <QuoteRow quote={quoteOf(reply)} className="composer-reply-quote" />
                <IconButton title="Cancel reply" icon="xmark" size={24} onClick={cancelReply} />
              </HStack>
            ) : null}
          </ComposerReveal>
          <ComposerReveal open={files.length > 0}>
            <div className="file-chips">
              {files.map((f) => (
                <ComposerAttachment key={f.id} file={f} remove={() => setFiles((list) => list.filter((x) => x.id !== f.id))} />
              ))}
            </div>
          </ComposerReveal>
          <div className="composer-box">
            {/* One capsule: attachments, the field, and send / stop / call. */}
            {canAttach ? (
              <DropdownMenu
                className="press composer-add"
                title="Add files"
                items={() => [
                  { title: 'Add files', icon: 'folder', action: () => void window.codync.app.pickFiles().then(append) },
                  { title: 'Wrap in code', icon: 'terminal', action: () => applyEdit(wrapInCode(draft, fieldSelection().start, fieldSelection().end)) },
                  { title: 'Code block', icon: 'terminal', action: () => applyEdit(insertCodeBlock(draft, fieldSelection().start, fieldSelection().end)) },
                ]}
              >
                <Icon name="plus" size={13} weight="medium" color="var(--text)" />
              </DropdownMenu>
            ) : null}
            <div className="composer-field">
              <div ref={measure} className="composer-measure" aria-hidden="true">{draft + '\u200b'}</div>
              <textarea
                ref={field}
                rows={1}
                value={draft}
                placeholder={placeholder}
                readOnly={terminal}
                spellCheck
                aria-label={tr(reply ? 'Reply' : 'Message')}
                aria-keyshortcuts="Enter Shift+Enter"
                aria-autocomplete={activeMenu ? 'list' : undefined}
                aria-haspopup={activeMenu ? 'listbox' : undefined}
                aria-expanded={activeMenu ? true : undefined}
                aria-controls={activeMenu?.listId}
                aria-activedescendant={activeMenu ? activeMenu.optionId(activeMenu.index) : undefined}
                onCompositionStart={() => { composing.current = true }}
                onCompositionEnd={() => { composing.current = false }}
                onChange={(e) => {
                  setDraft(e.target.value)
                  // The other devices see the typing while the keys come (`presence`).
                  store.noteTyping(botId)
                  // Starting a command: list the computer's skills again.
                  if (bot && e.target.value === '/') void plugins.refresh()
                }}
                onKeyDown={(e) => {
                  const inInputMethod = composing.current || e.nativeEvent.isComposing || e.keyCode === 229
                  if (commandMenu.onKey(e, inInputMethod) || mentionMenu.onKey(e, inInputMethod)) return
                  // Tab indents a list item and Shift+Tab moves it out (openbot 084-A06). On any other
                  // line it keeps its jobs: a mention pick above, steering, or moving the focus.
                  if (e.key === 'Tab' && !e.altKey && !e.ctrlKey && !e.metaKey && !inInputMethod) {
                    const sel = fieldSelection()
                    const edit = indentList(draft, sel.start, sel.end, e.shiftKey ? 'out' : 'in')
                    if (edit) {
                      e.preventDefault()
                      applyEdit(edit)
                      return
                    }
                  }
                  if (e.key === 'Escape' && reply) {
                    e.preventDefault()
                    cancelReply?.()
                    return
                  }
                  // Return sends a dictation still recording or transcribing too (OpenBot 0.74.0): before it
                  // did nothing after the mic was clicked. An input method's Return still picks its candidate.
                  if (dictation.busy && e.key === 'Enter' && !e.shiftKey && !e.altKey && !e.repeat && !inInputMethod) {
                    e.preventDefault()
                    dictation.finish(submit)
                    return
                  }
                  // Return sends, Shift-Return adds a line; an input method's Return picks its candidate.
                  const action = composerEnter({ key: e.key, shiftKey: e.shiftKey, altKey: e.altKey, repeat: e.repeat, isComposing: composing.current || e.nativeEvent.isComposing, keyCode: e.keyCode })
                  if (e.key === 'Enter' && e.repeat && !e.shiftKey && !e.altKey) e.preventDefault()
                  if (action === 'send') {
                    e.preventDefault()
                    submit()
                  }
                }}
                onPaste={(e) => {
                  const types = [...e.clipboardData.types]
                  const hasFiles = types.includes('Files')
                  // Paste out of Word, Excel or PowerPoint stays text (openbot triage-19520): the file it
                  // carries is only a picture of that text.
                  const office = officeTextPaste([...e.clipboardData.files], e.clipboardData.getData('text/plain'), e.clipboardData.getData('text/html'))
                  // Pasted text is sent marked as pasted: memory never takes it as the user's own words.
                  if (types.includes('text/plain') && (!e.clipboardData.files.length || office)) pasted.current.push(e.clipboardData.getData('text/plain'))
                  // ⌘V with a copied file or image: attach it (the field alone would paste a name).
                  if (!canAttach) return
                  if (office) {
                    e.stopPropagation()
                    return
                  }
                  if (!hasFiles || (types.includes('text/plain') && !e.clipboardData.files.length)) return
                  e.preventDefault()
                  void pastedFiles(window.codync.app.readClipboardFiles, [...e.clipboardData.files]).then(append)
                }}
              />
            </div>
            {dictation.listening || dictation.transcribing ? (
              <RecordingPill
                startedAt={dictation.startedAt}
                sample={() => dictation}
                onStop={() => dictation.finish()}
                transcribing={dictation.transcribing}
                className="composer-recording"
              />
            ) : dictation.available ? (
              <HStack as="span" gap={0} className="composer-mic-group">
                <button className="press composer-mic" aria-label="Dictate" title="Dictate" onClick={() => { field.current?.focus(); dictation.start(draft) }}>
                  <Icon name="mic" size={13} weight="medium" />
                </button>
                <DictationEngineMenu />
              </HStack>
            ) : null}
            <button
              className={trailing === 'interrupt' ? 'press composer-send interrupt' : 'press composer-send'}
              disabled={!enabled}
              aria-label={label}
              title={label}
              onClick={() => {
                if (trailing === 'interrupt') onInterrupt?.()
                else if (trailing === 'stop') store.stop(botId)
                else if (trailing === 'call') onCall?.()
                else submit()
              }}
            >
              {(['stop.fill', 'waveform', 'arrow.up'] as const).map((name) => (
                <span key={name} aria-hidden="true" className={`composer-symbol ${name === symbol ? 'active' : ''}`}>
                  <Icon name={name} size={name === 'stop.fill' ? 12 : name === 'waveform' ? 15 : 14} weight="bold" />
                </span>
              ))}
            </button>
          </div>
        </div>
      </div>
      <Sheet open={voiceSettings} onClose={() => setVoiceSettings(false)}>
        <VoiceChatSettingsView />
      </Sheet>
      <MediaSheet
        botId={botId}
        kind={media ?? 'image'}
        draft={draft}
        open={media !== null}
        onClose={() => setMedia(null)}
        onUse={(message) => {
          setDraft(message)
          field.current?.focus()
        }}
      />
    </VStack>
  )
}

/** Keep the outgoing row until its height/fade transition finishes. */
export function ComposerReveal({ open, children }: { open: boolean; children: ReactNode }) {
  const { mounted, shown } = usePresence(open)
  const last = useRef(children)
  if (open) last.current = children
  return <div className={`composer-reveal ${shown ? 'shown' : ''}`} inert={!open}>
    <div>{mounted ? (open ? children : last.current) : null}</div>
  </div>
}
