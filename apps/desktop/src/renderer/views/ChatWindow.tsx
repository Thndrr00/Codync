import { useCallback, useEffect, useRef, useState, type ReactNode } from 'react'
import type { WindowCommand } from '@shared/ipc'
import { isSSHConnecting, showsChat as shouldShowChat } from '@shared/ssh-startup'
import { draftOf, type Bot, type BotDraft } from '@shared/models'
import { CharacterAvatar } from '../components/Avatar'
import { ChromeIconButton } from '../components/Chrome'
import { Button, IconButton, ResizeHandle } from '../components/Controls'
import { Dialog, ModalHeader, Sheet } from '../components/Overlay'
import { AnchoredMenu, type MenuItem } from '../components/Menu'
import { HStack, Spacer, VStack } from '../components/Stack'
import { Text } from '../components/Text'
import { useModels } from '../lib/observable'
import { prefs, stepTextSize, usePref, DEFAULT_TEXT_SIZE } from '../lib/prefs'
import { limitSectionName, sectionName } from '../lib/roster-sections'
import { useApp, StoreContext } from '../store/context'
import { analytics } from '../store/analytics'
import { refKey, sameRef, parseRef } from '../store/app-model'
import type { BotStore } from '../store/bot-store'
import { useComputerRoster } from '../store/computer-roster'
import { BotRoster } from './BotRoster'
import { ExtensionsMovedTip } from './ExtensionsMovedTip'
import { RailAccountNotice } from './SidebarFooter'
import { AppRail } from './AppRail'
import { NotificationCenter } from './chrome/NotificationCenter'
import { OnboardingSheet } from './OnboardingSheet'
import { SidebarUsage } from './SidebarUsage'
import { RoutineFlowView } from './routines/flow/RoutineFlowView'
import { UpdateBadge } from './UpdateButton'
import { ComputerFilterHeader, computerSelection } from './ComputerFilterHeader'
import { ThreadView } from './thread/ThreadView'
import { queueVoiceKey } from './thread/voice-shortcut-keys'
import { NewBotView, NewGroupView } from './bots/NewBotView'
import { ImportBotsSheet } from './bots/ImportBotsView'
import { BotEditorView } from './bots/BotEditorView'
import { BotTasksSheet } from './bots/BotTasksSheet'
import { AgentTasksSheet } from './tasks/AgentTasksSheet'
import { BotFilesSheet } from './bots/BotFilesSheet'
import { MarketplaceView } from './marketplace/MarketplaceView'
import { SignInCodeDialog } from './marketplace/ConnectorSheets'
import { SettingsView, type SettingsPage } from './settings/SettingsView'
import { ApprovalSheet } from './settings/ApprovalSheet'
import { SearchPalette } from './SearchPalette'
import { CommandPalette, type Command } from '../components/CommandPalette'
import { KeyboardCheatsheet } from '../components/KeyboardCheatsheet'
import { BotStatusDetail, BOT_STATUS_DETAIL_TITLE } from './BotStatusDetail'
import { AccountWelcomeView, useWelcomeGate } from './AccountWelcomeView'
import { ComputerAccessView } from './computer-access/ComputerAccessView'
import { AccessOnboarding } from './computer-access/AccessOnboarding'
import { HostStateView } from './HostStateView'
import { StartupRecovery } from './StartupRecovery'
export { EmptyState } from './HostStateView'
import { RefreshIndicator } from './RefreshIndicator'
import { MainPrompts } from './MainPrompts'
import { PairingRequestPrompt } from './PairingRequestPrompt'
import { OpenVoiceSettings } from './call/CallView'
import { AccountPanelLayer, ProfileAvatar } from './PanelMenus'
import { DesktopActionMenu } from './DesktopActionMenu'
import { moveToSectionItems, sectionHeaderItems } from './section-menus'
import { unreadAction, unreadEntryId } from './roster-unread'
import { makeLeadItems, offersDelete, voiceTarget } from './lead-menus'
import { NameDialog, type Naming } from './NameDialog'
import { useTraySummary } from './tray-summary'
import { useIslandSummary } from './island-summary'
import { useSSH, useSSHAttachments } from './settings/ssh-model'
import { useCloudAttachments } from '../store/cloud-attachments'
import './chat-window.css'
import './sidebar-header.css'
import { useOnboardingTelemetry } from './use-onboarding-telemetry'
import { useTr } from '../lib/use-language'
import type { ExtensionSection } from './marketplace/market-models'
import { useTool } from '../lib/use-tool'
import { registerBackHandler, useBackGesture, useChatNavigation } from './chat-navigation'
import { shortcutForEvent } from '../components/keyboard-shortcuts'


/** Native desktop chat: roster on the left, the conversation on the right (Grok Bot's desktop layout). */
export function ChatWindow() {
  const tr = useTr()
  const app = useApp()
  const welcome = useWelcomeGate()
  const [accessSetup, setAccessSetup] = usePref(prefs.computerAccessSetup)
  const [onboarded] = usePref(prefs.onboardingDone)
  const [showAccess, setShowAccess] = useState(false)
  const [confirmReset, setConfirmReset] = useState(false)
  const [upToDate, setUpToDate] = useState(false)
  useSSHAttachments(app)
  useCloudAttachments(app)
  const ssh = useSSH()
  const showsChat = shouldShowChat(app.host.state.kind, app.computers.length, ssh.state)
  useOnboardingTelemetry(!onboarded ? 'welcome' : accessSetup === null ? 'computer_access' : showsChat ? 'ready' : 'pairing')
  const finishAccess = (ready: boolean, onboarding: boolean) => {
    setAccessSetup(ready ? 'ready' : 'later')
    analytics.track({ event: 'computer_access_finished', ready, onboarding })
  }

  useEffect(
    () =>
      window.codync.app.onCommand((c: WindowCommand) => {
        switch (c.kind) {
          case 'computerAccess':
            return setShowAccess(true)
          case 'confirmReset':
            return setConfirmReset(true)
          case 'upToDate':
            return setUpToDate(true)
          case 'reviewApprovals':
            return app.reviewApprovals()
          case 'setTextSize':
            return prefs.textSize.set(c.size)
          case 'stepTextSize':
            return prefs.textSize.set(c.up === null ? DEFAULT_TEXT_SIZE : stepTextSize(prefs.textSize.get(), c.up))
          case 'setUsageIconStyle':
            return prefs.usageIconStyle.set(c.style)
          case 'openBot': {
            const ref = parseRef(c.ref)
            if (ref) app.select(ref)
            return
          }
          case 'stopBot': {
            const ref = parseRef(c.ref)
            if (ref) app.store(ref.computerId)?.stop(ref.botId)
            return
          }
          case 'refresh':
            return void app.refresh()
          case 'setRemoteScreen':
            void app.setRemoteScreen(c.on)
            return
          case 'respondPermission': {
            const ref = parseRef(c.ref)
            const store = ref ? app.store(ref.computerId) : null
            const entry = ref ? store?.allEntries(ref.botId).find((e) => e.id === c.entryId) : undefined
            if (store && entry) store.respond(entry, c.optionId)
            return
          }
          case 'sendMessage': {
            const ref = parseRef(c.ref)
            if (ref) app.store(ref.computerId)?.send(c.text, ref.botId)
            return
          }
          case 'sendFiles': {
            // Files dropped on the island: read here, then sent to that bot with no message of their own.
            const ref = parseRef(c.ref)
            const store = ref ? app.store(ref.computerId) : null
            if (ref && store) {
              void window.codync.app.readPaths(c.paths).then((files) => {
                if (files.length) store.send('', ref.botId, { files: files.map((f) => ({ id: crypto.randomUUID(), ...f })) })
              })
            }
            return
          }
        }
      }),
    [app],
  )

  const approval = app.currentApproval
  return (
    <div className="chat-window">
      <Summaries />
      <RefreshIndicator />
      {!welcome.shown ? (
        accessSetup === null ? (
          <AccessOnboarding onContinue={(ready) => finishAccess(ready, true)} onBack={welcome.back} />
        ) : showsChat ? (
          <ChatSplitView />
        ) : (
          <HostStateView />
        )
      ) : (
        <AccountWelcomeView onContinue={welcome.finish} />
      )}
      {!welcome.shown && accessSetup !== null && showsChat ? null : <div className="window-drag drag" />}
      <MainPrompts ready={!welcome.shown && accessSetup !== null} />
      <Sheet open={showAccess} onClose={() => setShowAccess(false)} width={660} height={Math.min(820, window.innerHeight - 80)}>
        <ModalHeader icon="hand.raised" title={tr(`Computer access`)} />
        <ComputerAccessView onContinue={(ready) => { finishAccess(ready, false); setShowAccess(false) }} />
      </Sheet>
      <Dialog
        open={confirmReset}
        title={tr('Reset all data?')}
        message={tr("Signs out every account and deletes this computer's bots, conversations, keys and settings. Codync then starts over from the welcome screen.")}
        actions={[{ title: 'Reset everything', destructive: true, action: () => void window.codync.app.resetAllData() }]}
        onClose={() => setConfirmReset(false)}
      />
      <Dialog
        open={upToDate}
        title={tr("You're up to date")}
        message={tr('Codync {version} is currently the newest version available.').replaceAll('{version}', window.codync.appVersion)}
        actions={[]}
        cancel="OK"
        onClose={() => setUpToDate(false)}
      />
      {/* Approving a device: the code the device shows must match (spec §4.2 B). Closing puts it off. */}
      <Sheet open={approval !== null} onClose={() => approval && app.deferApproval(approval)}>
        {approval ? <ApprovalSheet key={approval.id} approval={approval} /> : null}
      </Sheet>
      <PairingRequestPrompt />
    </div>
  )
}

/** Keeps the tray and the approval island current: it follows every store, so it renders nothing. */
function Summaries() {
  const app = useApp()
  useTraySummary(app)
  useIslandSummary(app)
  // A quit with an unsent draft asks first (the main process shows it).
  useEffect(() => {
    const sync = () => window.codync.app.setDraftsDirty([...app.stores.values()].some((store) => store.composerDrafts.dirty))
    sync()
    const stops = [...app.stores.values()].map((store) => store.composerDrafts.subscribe(sync))
    const unsubscribe = app.subscribe(sync)
    return () => {
      for (const stop of stops) stop()
      unsubscribe()
    }
  }, [app])
  return null
}

interface BotTarget {
  bot: Bot
  store: BotStore
}

interface EditTarget {
  id: string
  draft: BotDraft
  store: BotStore
}

/** A new bot or group chat being made, and the computer it goes to. */
interface CreateTarget {
  kind: 'bot' | 'group'
  computerId: string
}

function ChatSplitView() {
  // Only the rail's dot needs it, so a slow poll.
  const comfyTool = useTool('comfy', true, 5000)
  const tr = useTr()
  const app = useApp()
  const ssh = useSSH()
  const connecting = ssh.state.profiles.some((p) => isSSHConnecting(ssh.status(p.id))) || [...app.stores.values()].some((s) => s.shownConnection.kind === 'connecting')
  const [compact, setCompact] = usePref(prefs.sidebarCompact)
  const [sidebarWidth, setSidebarWidth] = usePref(prefs.sidebarWidth)
  const [hidden, setHidden] = usePref(prefs.hiddenComputers)
  const [startupAnimation] = usePref(prefs.startupAnimation)
  const [bindings] = usePref(prefs.keyboardBindings)
  const [searching, setSearching] = useState(false)
  const [palette, setPalette] = useState(false)
  const [cheatsheet, setCheatsheet] = useState(false)
  const [statusBot, setStatusBot] = useState<BotTarget | null>(null)
  const [creating, setCreating] = useState<CreateTarget | null>(null)
  const [importing, setImporting] = useState(false)
  const [newMenu, setNewMenu] = useState(false)
  const [railNewMenu, setRailNewMenu] = useState(false)
  const [context, setContext] = useState<{ items: MenuItem[]; x: number; y: number } | null>(null)
  const setContextBot = (c: { target: { bot: Bot; store: BotStore }; x: number; y: number }) =>
    setContext({ items: botActions(c.target.bot, c.target.store), x: c.x, y: c.y })
  const [naming, setNaming] = useState<Naming | null>(null)
  const [editing, setEditing] = useState<EditTarget | null>(null)
  const [confirmDelete, setConfirmDelete] = useState<BotTarget | null>(null)
  const [tasksBot, setTasksBot] = useState<BotTarget | null>(null)
  const [agentTasksBot, setAgentTasksBot] = useState<BotTarget | null>(null)
  const [filesBot, setFilesBot] = useState<BotTarget | null>(null)
  const [onboarding, setOnboarding] = useState(() => localStorage.getItem('codync.onboarding') !== 'done')
  const [marketplace, setMarketplace] = useState<string | null>(null)
  const [marketplaceLink, setMarketplaceLink] = useState<{ section: ExtensionSection; id?: string; installedConnectorId?: string; requestId?: string } | null>(null)
  const [canvasBot, setCanvasBot] = useState<string | null>(null)
  const [canvasStore, setCanvasStore] = useState<BotStore | null>(null)
  const [settings, setSettings] = useState<SettingsPage | null>(null)
  const openVoiceSettings = useCallback(() => setSettings('voice'), [])
  const [showAccount, setShowAccount] = useState(false)
  const [windowSize, setWindowSize] = useState({ width: window.innerWidth, height: window.innerHeight })
  const newButton = useRef<HTMLButtonElement>(null)
  const railNewButton = useRef<HTMLButtonElement>(null)
  const listRef = useRef<HTMLDivElement>(null)
  useModels([...app.stores.values()])

  useEffect(() => {
    const onResize = () => {
      setWindowSize({ width: window.innerWidth, height: window.innerHeight })
      setSidebarWidth(Math.min(prefs.sidebarWidth.get(), Math.max(260, window.innerWidth - 420)))
    }
    window.addEventListener('resize', onResize)
    return () => window.removeEventListener('resize', onResize)
  }, [setSidebarWidth])

  const sheetHeight = Math.max(420, windowSize.height - 76)
  const stores = app.computers.map((c) => app.store(c.id)).filter((s): s is BotStore => !!s)
  const shown = new Set(computerSelection(app.computers.map((c) => c.id), hidden).shown)
  const onlineStores = stores.filter((s) => shown.has(s.computer.id) && s.connection.kind === 'online' && !s.mismatch)
  const selectedStore = app.selectedStore
  const createStore = creating ? app.store(creating.computerId) : null
  const localOnline = !!app.local && onlineStores.includes(app.local)
  const roster = useComputerRoster(app, shown)
  const visibleRoster = roster.items

  const create = (kind: CreateTarget['kind']) => {
    // The selected bot's computer if it's online, else this computer, else any online one.
    const target = [selectedStore, app.local].find((s) => s && onlineStores.includes(s)) ?? onlineStores[0]
    if (target) setCreating({ kind, computerId: target.computer.id })
  }
  // The window-wide shortcuts, all matched against the binding map Settings › Keyboard saves on
  // this device. None fires from a text field, where the same keys belong to typing and IME.
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.defaultPrevented || e.isComposing) return
      const target = e.target
      const typing = target instanceof HTMLElement && (target.isContentEditable || ['INPUT', 'TEXTAREA', 'SELECT'].includes(target.tagName))
      // `?` keeps opening the cheatsheet even after ⌘/ is rebound.
      const legacy = !typing && !e.metaKey && !e.ctrlKey && !e.altKey && (e.key === '?' || (e.key === '/' && e.shiftKey))
      const id = shortcutForEvent(e, bindings, typing) ?? (legacy ? 'keyboardShortcuts' : undefined)
      if (!id) return
      e.preventDefault()
      switch (id) {
        case 'commandPalette':
          setPalette(true)
          return
        case 'keyboardShortcuts':
          setCheatsheet(true)
          return
        case 'toggleSidebar':
          prefs.sidebarCompact.set(!prefs.sidebarCompact.get())
          return
        case 'openSettings':
          setSettings('general')
          return
        case 'findInChat':
        case 'openRosterSearch':
          setSearching(true)
          return
        case 'addAgent':
          create('bot')
          return
        case 'muteSelected': {
          const selected = app.selection
          if (!selected) return
          const store = app.store(selected.computerId)
          const bot = store?.bots.get(selected.botId)
          if (store && bot) store.setMuted(bot, bot.notify !== false)
          return
        }
        case 'unreadPrevious':
        case 'unreadNext': {
          // The unread bots in roster order, skipping computers hidden by the filter.
          const shown = new Set(computerSelection(app.computers.map((c) => c.id), prefs.hiddenComputers.get()).shown)
          const unread = app.roster.filter((item) => shown.has(item.ref.computerId) && item.bot.unread > 0)
          if (!unread.length) return
          const current = app.selection
          const at = current ? unread.findIndex((item) => sameRef(item.ref, current)) : -1
          const step = id === 'unreadPrevious' ? -1 : 1
          const next = unread[at < 0 ? (step > 0 ? 0 : unread.length - 1) : (at + step + unread.length) % unread.length]!
          app.select(next.ref)
          return
        }
      }
    }
    window.addEventListener('keydown', onKey)
    return () => window.removeEventListener('keydown', onKey)
  }, [app, bindings, create])
  const computerChoice = creating && onlineStores.length > 1
    ? { options: onlineStores.map((s) => ({ id: s.computer.id, label: s.hostName })), selection: creating.computerId, onChange: (computerId: string) => setCreating({ ...creating, computerId }) }
    : null

  useBackGesture()
  useEffect(() => registerBackHandler(() => app.back()), [app])

  useChatNavigation({
    operationSettings: (page) => { setCanvasBot(null); if (page === 'channels') { setSettings(null); openMarketplace('channels') } else { setMarketplace(null); setSettings(page) } },
    reveal: (key, connectorId) => {
      const ref = parseRef(key)
      if (!ref || !app.store(ref.computerId)?.bots.has(ref.botId)) return
      app.select(ref)
      setSettings(null); setMarketplace(null); setCanvasBot(null)
      if (connectorId) { setMarketplaceLink({ section: 'apps', installedConnectorId: connectorId, requestId: crypto.randomUUID() }); setMarketplace(ref.computerId) }
    },
    newBot: () => { if (onlineStores.length) create('bot') },
    search: () => setSearching(true),
    network: () => setSettings('network'),
    sidebar: () => setCompact(!prefs.sidebarCompact.get()),
    marketplace: (c) => {
          const target = (selectedStore ?? onlineStores[0])?.computer.id
          if (target) {
            setMarketplaceLink({ section: c.section, id: c.id })
            setMarketplace(target)
          }
    },
    voice: (key) => {
          if (key === 'double' && !app.selection) app.select((voiceTarget(roster as any) as any)?.ref ?? null)
          queueVoiceKey(key)
    },
    island: (action) => {
      if (action.kind === 'openDiagnostics') setSettings('diagnostics')
      if (action.kind === 'openChannels') openMarketplace('channels')
      if (action.kind === 'openFlow') {
        const ref = parseRef(action.ref)
        const store = ref ? app.store(ref.computerId) : null
        if (ref && store) {
          app.select(ref)
          setCanvasStore(store)
          setCanvasBot(ref.botId)
        }
      }
    },
  })

  // Screenshot/UI checks (development builds): open a screen at launch.
  const debugOpened = useRef(false)
  useEffect(() => {
    const target = window.codync.debugOpen
    if (!target || debugOpened.current) return
    if (target === 'newBot' || target === 'newGroup') {
      if (!onlineStores.length) return
      debugOpened.current = true
      create(target === 'newBot' ? 'bot' : 'group')
    } else if (target === 'importBots') {
      if (!localOnline) return
      debugOpened.current = true
      setImporting(true)
    } else if (target === 'plugins') {
      if (!app.local) return
      debugOpened.current = true
      setMarketplace(app.local.computer.id)
    } else if (target === 'computers') {
      debugOpened.current = true
      setSettings('computers')
    } else {
      const item = app.roster.find((i) => i.bot.name === target)
      if (!item) return
      debugOpened.current = true
      app.select(item.ref)
    }
  })

  const newItems = (): MenuItem[] => [
    { title: 'New bot', icon: 'plus', action: () => create('bot') },
    { title: 'New group chat', icon: 'person.2', action: () => create('group') },
    ...(localOnline ? [{ title: 'Import bots…', icon: 'square.and.arrow.down', action: () => setImporting(true) }] : []),
  ]

  const openMarketplace = (section?: ExtensionSection) => {
    setMarketplaceLink(section ? { section } : null)
    setMarketplace((selectedStore ?? app.local ?? onlineStores[0])?.computer.id ?? null)
  }

  // The lead stays in sight: no hide. Four groups, divided (openbot 0.83.0, t3-group-agent-context-menu):
  // open, then pin/read/mute, then edit/duplicate/move/hide, then delete.
  const botActions = (bot: Bot, store: BotStore): MenuItem[] => {
    const unread = unreadAction(unreadEntryId(store.allEntries(bot.id)))
    const groups: MenuItem[][] = [
      [
        { title: BOT_STATUS_DETAIL_TITLE, icon: 'info.circle', action: () => setStatusBot({ bot, store }) },
        { title: 'Threads', icon: 'checklist', action: () => setTasksBot({ bot, store }) },
        { title: 'Agent tasks…', icon: 'square.stack.3d.up', action: () => setAgentTasksBot({ bot, store }) },
        { title: 'Files', icon: 'folder', action: () => setFilesBot({ bot, store }) },
      ],
      [
        { title: bot.pinned ? 'Unpin' : 'Pin', icon: 'pin', action: () => store.setPinned(bot, !bot.pinned) },
        { title: 'Mark as Read', icon: 'bell.badge', action: () => store.markAllRead(bot.id) },
        ...(unread ? [{ title: 'Mark unread', icon: 'envelope.fill', action: () => store.markUnread(bot.id, unread.entryId) }] : []),
        {
          title: bot.notify === false ? 'Unmute agent' : 'Mute agent',
          icon: bot.notify === false ? 'bell' : 'bell.slash',
          action: () => store.setMuted(bot, bot.notify !== false),
        },
      ],
      [
        { title: 'Edit Profile…', icon: 'square.and.pencil', action: () => setEditing({ id: crypto.randomUUID(), draft: draftOf(bot), store }) },
        ...(bot.kind === 'group' ? [] : [{ title: 'Duplicate', icon: 'square.on.square', action: () => void store.duplicateBot(bot) }]),
        ...moveToSectionItems(bot, store, setNaming),
        { title: 'Copy conversation ID', icon: 'square.on.square', action: () => window.codync.app.copy(bot.id) },
        ...makeLeadItems(bot, store),
        ...(bot.lead ? [] : [{ title: 'Hide from sidebar', icon: 'eye.slash', action: () => store.setHidden(bot, true) }]),
      ],
      offersDelete(bot, store) ? [{ title: 'Delete', icon: 'trash', destructive: true, action: () => setConfirmDelete({ bot, store }) }] : [],
    ]
    return groups.flatMap((rows, index) => rows.map((row, at) => (index > 0 && at === 0 ? { ...row, divider: true } : row)))
  }

  // ↑/↓ in the roster move the selection; Alt+↑/↓ moves the selected bot itself.
  const onListKey = (e: React.KeyboardEvent) => {
    if (e.key !== 'ArrowUp' && e.key !== 'ArrowDown') return
    if (e.target instanceof HTMLElement && e.target.closest('.computer-roster-heading')) return
    if (e.altKey) {
      e.preventDefault()
      if (app.selection) roster.moveBot(app.selection, e.key === 'ArrowUp' ? -1 : 1)
      return
    }
    const refs = (roster.navigable as any[]).map((i) => i.ref)
    if (!refs.length) return
    e.preventDefault()
    const current = refs.findIndex((r) => sameRef(r, app.selection))
    const next = e.key === 'ArrowDown' ? Math.min(current + 1, refs.length - 1) : Math.max(current - 1, 0)
    app.select(refs[next]!)
  }

  // The sidebar's edge drags its width; narrower than 180 collapses it to the rail.
  const [resizing, setResizing] = useState(false)
  const sidebarMax = Math.min(420, window.innerWidth - 420)
  const resizeSidebar = (proposed: number) => {
    const nextCompact = proposed < 180
    if (nextCompact !== compact) setCompact(nextCompact)
    if (!nextCompact) setSidebarWidth(Math.min(Math.max(260, proposed), sidebarMax))
  }

  const errorMessage = app.errorMessage
  const mismatchStores = stores.filter((s) => shown.has(s.computer.id) && s.mismatch)
  const selected = app.selection
  const selectedBot = selected && selectedStore?.bots.get(selected.botId)

  // One list feeds the command palette: bots to select, settings pages and common actions. Each
  // action calls the store/app method the rest of the window already uses.
  const commands: Command[] = [
    ...visibleRoster.map((item) => ({
      id: `bot:${refKey(item.ref)}`,
      title: item.bot.name,
      group: 'Bots',
      icon: item.bot.kind === 'group' ? 'person.2' : 'terminal',
      keywords: item.bot.description,
      run: () => app.select(item.ref),
    })),
    ...(onlineStores.length ? [
      { id: 'new-bot', title: 'New bot', group: 'Actions', icon: 'plus', shortcutId: 'addAgent', run: () => create('bot') },
      { id: 'new-group', title: 'New group', group: 'Actions', icon: 'person.2', run: () => create('group') },
    ] : []),
    { id: 'search', title: 'Search bots and history', group: 'Actions', icon: 'magnifyingglass', shortcutId: 'commandPalette', run: () => setSearching(true) },
    { id: 'shortcuts', title: 'Keyboard shortcuts', group: 'Actions', icon: 'info.circle', shortcutId: 'keyboardShortcuts', run: () => setCheatsheet(true) },
    { id: 'account', title: 'Account', group: 'Actions', icon: 'person.crop.circle', run: () => setShowAccount(true) },
    { id: 'extensions', title: 'Extensions', group: 'Actions', icon: 'square.grid.2x2', run: () => openMarketplace() },
    { id: 'channels', title: 'Channels', group: 'Actions', icon: 'bubble.left.and.bubble.right', run: () => openMarketplace('channels') },
    { id: 'agents', title: 'Agents', group: 'Actions', icon: 'terminal', run: () => openMarketplace('agents') },
    { id: 'skills', title: 'Skills', group: 'Actions', icon: 'book.pages', run: () => openMarketplace('skills') },
    { id: 'settings-general', title: 'Settings: General', group: 'Settings', icon: 'gearshape', run: () => setSettings('general') },
    { id: 'settings-computers', title: 'Settings: Computers', group: 'Settings', icon: 'desktopcomputer', run: () => setSettings('computers') },
    { id: 'settings-network', title: 'Settings: Network', group: 'Settings', icon: 'network', run: () => setSettings('network') },
    { id: 'settings-access', title: 'Settings: Computer access', group: 'Settings', icon: 'lock.shield', run: () => setSettings('access') },
    { id: 'settings-voice', title: 'Settings: Voice chat', group: 'Settings', icon: 'waveform', run: () => setSettings('voice') },
    { id: 'settings-usage', title: 'Settings: Usage', group: 'Settings', icon: 'gauge.with.dots.needle.33percent', run: () => setSettings('usage') },
    { id: 'settings-updates', title: 'Settings: Updates', group: 'Settings', icon: 'arrow.down.circle', run: () => setSettings('updates') },
    { id: 'settings-keyboard', title: 'Settings: Keyboard', group: 'Settings', icon: 'keyboard.chevron.compact.down', run: () => setSettings('keyboard') },
  ]

  let detail: ReactNode
  if (selected && selectedStore && selectedBot) {
    detail = (
      <StoreContext.Provider value={selectedStore}>
        <ThreadView key={refKey(selected)} botId={selected.botId} />
      </StoreContext.Provider>
    )
  } else if (!onlineStores.length && ssh.state.profiles.length) {
    detail = <StartupRecovery manage={() => setSettings('computers')} />
  } else {
    detail = (
      <div className="empty-detail">
        <div className="detail-drag drag" />
        {startupAnimation ? (
          <HStack align="stretch" gap={12}>
            <CharacterAvatar shape="blob" color="blue" size={60} mood="working" />
            <CharacterAvatar shape="squircle" color="orange" size={60} />
            <CharacterAvatar shape="teardrop" color="violet" size={60} mood="working" />
          </HStack>
        ) : (
          <HStack gap={10} className="startup-dots-row" aria-label={tr('Opening a computer')}>
            <CharacterAvatar shape="squircle" color="blue" size={60} mood="working" />
            <span className="startup-dots" aria-hidden><i /><i /><i /></span>
          </HStack>
        )}
        <Text as="div" size="title2" weight="semibold">{connecting ? tr(`Connecting to your computers…`) : tr(`Your coding agents, as teammates.`)}</Text>
        <Text as="div" tone="secondary" className="empty-detail-message">{connecting ? tr(`Your bots will appear once connected. Manage computers to see connection progress.`) : tr(`Pick a bot, or create one for each kind of work and point it at a project.`)}</Text>
        <Button onClick={() => create('bot')} disabled={!onlineStores.length}>
          New bot
        </Button>
      </div>
    )
  }

  const railActive = canvasBot !== null ? 'canvas' : settings === 'usage' ? 'usage' : marketplace !== null ? 'marketplace' : settings !== null ? 'settings' : 'bots'
  const width = compact ? 76 : sidebarWidth
  return (
    <div className={`split ${showAccount || context ? 'covered' : ''}`}>
      <aside className={`sidebar ${compact ? 'compact' : ''} ${resizing ? 'resizing' : ''}`} style={{ width }}>
        <div className="sidebar-rail">
          <AppRail
            active={railActive}
            // openbot 0.83.0 (triage-20182): the Agents icon opens the list again after the sidebar
            // was collapsed; the sidebar keeps the width it had.
            onBots={() => { setSettings(null); setMarketplace(null); setCanvasBot(null); setCompact(false) }}
            onCanvas={() => {
              if (selectedBot && selectedStore) {
                setCanvasBot(selectedBot.id)
                setCanvasStore(selectedStore)
                return
              }
              const first = roster.navigable[0] ?? roster.items[0]
              if (!first) return
              app.select(first.ref)
              setCanvasBot(first.bot.id)
              setCanvasStore(first.store)
            }}
            onUsage={() => setSettings('usage')}
            onN8n={() => window.codync.n8n.open()}
            onBrowser={() => void window.codync.browser.open()}
            onComfy={() => void window.codync.tools.open('comfy')}
            comfy={comfyTool.state}
            onExtensions={() => openMarketplace()}
            onSettings={() => setSettings('general')}
            onAccount={() => setShowAccount((s) => !s)}
            accountOpen={showAccount}
            update={<UpdateBadge size={24} />}
            account={<ProfileAvatar />}
          />
          {compact ? (
            <div className="sidebar-rail-actions">
              <IconButton title="Search" icon="magnifyingglass" onClick={() => setSearching(true)} />
              <NotificationCenter size={36} />
              <IconButton title="New" icon="plus" size={36} buttonRef={railNewButton} menuOpen={railNewMenu} disabled={!onlineStores.length} onClick={() => setRailNewMenu((o) => !o)} />
              <AnchoredMenu open={railNewMenu} onClose={() => setRailNewMenu(false)} anchor={railNewButton} items={newItems} />
              <UpdateBadge size={32} />
              <RailAccountNotice />
            </div>
          ) : null}
        </div>
        <div className="sidebar-panel">
        <div className="sidebar-header drag" inert={compact}>
          <Spacer />
          <HStack gap={6} className="no-drag">
            <ComputerFilterHeader hidden={hidden} setHidden={setHidden} manage={() => setSettings('computers')} compact />
            <IconButton title="Keyboard shortcuts" icon="info.circle" size={32} className="sidebar-header-action" onClick={() => setCheatsheet(true)} />
            <IconButton title="Search" icon="magnifyingglass" size={32} className="sidebar-header-action" onClick={() => setSearching(true)} />
            <IconButton title="New" icon="plus" size={32} className="sidebar-header-action" buttonRef={newButton} menuOpen={newMenu} onClick={() => setNewMenu((o) => !o)} disabled={!onlineStores.length} />
            <NotificationCenter />
            {/* The sidebar toggle shares the side-panel toggle's button (icon size, shape and hover fill),
                at the end of the open sidebar (OpenBot 0.74.0's top-row chrome alignment). */}
            <ChromeIconButton ringed icon="sidebar.left" label="Collapse sidebar" onClick={() => setCompact(true)} />
          </HStack>
          <AnchoredMenu open={newMenu} onClose={() => setNewMenu(false)} anchor={newButton} items={newItems} />
        </div>
        {compact ? (
          <div className="rail-header drag">
            <HStack align="stretch" justify="center" className="no-drag">
              <ComputerFilterHeader hidden={hidden} setHidden={setHidden} manage={() => setSettings('computers')} compact />
            </HStack>
          </div>
        ) : null}
        <div className="roster" ref={listRef} tabIndex={0} onKeyDown={onListKey}>
          {roster.grouped && !compact ? <ExtensionsMovedTip /> : null}
          <BotRoster roster={roster as any} compact={compact} onContext={(bot, store, x, y) => setContextBot({ target: { bot, store }, x, y })}
            onSectionContext={(section, store, x, y) => {
              const items = sectionHeaderItems(section, store, setNaming, (to) => roster.renameSection(store, section, to))
              if (items.length) setContext({ items, x, y })
            }}
            openExtensions={(id) => {
            // Found it: the tip about where Extensions went has done its job.
            prefs.extensionsMovedTipSeen.set(true)
            setMarketplace(id)
          }} />
          {roster.allItems.length === 0 && !roster.grouped && !compact && mismatchStores.length === 0 ? (
            <div className="roster-empty">
              <Text as="div" size="body" weight="medium">{onlineStores.length ? tr(`No bots yet`) : tr(`Waiting for a computer`)}</Text>
              {onlineStores.length ? <Text as="div" size="callout" tone="secondary">{tr(`Use + to create a bot.`)}</Text> : null}
            </div>
          ) : null}
        </div>
        <SidebarUsage usage={app.local?.usage ?? { providers: [] }} onRefresh={() => app.local?.refreshUsage() ?? Promise.resolve()} />
        </div>

      </aside>
      <ResizeHandle label={tr('Resize sidebar')} width={width} min={76} max={sidebarMax} edge="trailing" onResize={resizeSidebar} onDragging={setResizing} />
      <main className="detail">
        {/* The call bar's settings open this window's Settings at Voice chat. */}
        <OpenVoiceSettings.Provider value={openVoiceSettings}>{detail}</OpenVoiceSettings.Provider>
      </main>

      {showAccount ? (
        <AccountPanelLayer
          compact={compact}
          approvals={app.approvals.length}
          onDismiss={() => setShowAccount(false)}
          onUsage={() => {
            setShowAccount(false)
            setSettings('usage')
          }}
          onSettings={() => {
            setShowAccount(false)
            setSettings('general')
          }}
        />
      ) : null}
      {context ? (
        <div className="context-layer" onMouseDown={(e) => e.target === e.currentTarget && setContext(null)}>
          <DesktopActionMenu
            items={context.items}
            onDismiss={() => setContext(null)}
            x={context.x}
            y={context.y}
          />
        </div>
      ) : null}

      <SearchPalette open={searching} items={visibleRoster} onPick={(ref) => app.select(ref)} onClose={() => setSearching(false)} actions={[
        ...(onlineStores.length ? [
          { id: 'new-bot', title: 'New bot', icon: 'plus', run: () => { setSearching(false); create('bot') } },
          { id: 'new-group', title: 'New group', icon: 'person.2', run: () => { setSearching(false); create('group') } },
        ] : []),
        { id: 'settings', title: 'Settings', icon: 'gearshape', run: () => { setSearching(false); setSettings('general') } },
        { id: 'computers', title: 'Computers', icon: 'desktopcomputer', run: () => { setSearching(false); setSettings('computers') } },
        { id: 'account', title: 'Account', icon: 'person.crop.circle', run: () => { setSearching(false); setShowAccount(true) } },
        { id: 'extensions', title: 'Extensions', icon: 'square.grid.2x2', run: () => { setSearching(false); openMarketplace() } },
        { id: 'channels', title: 'Channels', icon: 'bubble.left.and.bubble.right', run: () => { setSearching(false); openMarketplace('channels') } },
        { id: 'agents', title: 'Agents', icon: 'terminal', run: () => { setSearching(false); openMarketplace('agents') } },
        { id: 'skills', title: 'Skills', icon: 'book.pages', run: () => { setSearching(false); openMarketplace('skills') } },
        { id: 'usage', title: 'Usage', icon: 'gauge.with.dots.needle.33percent', run: () => { setSearching(false); setSettings('usage') } },
        { id: 'network', title: 'Network', icon: 'network', run: () => { setSearching(false); setSettings('network') } },
        { id: 'voice', title: 'Voice', icon: 'waveform', run: () => { setSearching(false); setSettings('voice') } },
        { id: 'updates', title: 'Updates', icon: 'arrow.down.circle', run: () => { setSearching(false); setSettings('updates') } },
        { id: 'access', title: 'Computer access', icon: 'lock.shield', run: () => { setSearching(false); setSettings('access') } },
      ]} />
      <CommandPalette open={palette} onClose={() => setPalette(false)} commands={commands} />
      <Sheet open={cheatsheet} onClose={() => setCheatsheet(false)} width={520}>
        <KeyboardCheatsheet onClose={() => setCheatsheet(false)} />
      </Sheet>
      <Sheet open={statusBot !== null} onClose={() => setStatusBot(null)} width={460}>
        {statusBot ? <VStack gap={8} className="bot-status-sheet">
          <ModalHeader icon="info.circle" title={`${tr('Status')} · ${statusBot.bot.name}`} onClose={() => setStatusBot(null)} />
          <BotStatusDetail bot={statusBot.bot} store={statusBot.store} />
        </VStack> : null}
      </Sheet>
      <Sheet open={editing !== null} onClose={() => setEditing(null)} width={520} height={Math.min(680, sheetHeight)}>
        {editing ? (
          <StoreContext.Provider value={editing.store}>
            <BotEditorView key={editing.id} draft={editing.draft} />
          </StoreContext.Provider>
        ) : null}
      </Sheet>
      <OnboardingSheet
        open={onboarding}
        onClose={() => { localStorage.setItem('codync.onboarding', 'done'); setOnboarding(false) }}
        onExtensions={() => { setOnboarding(false); openMarketplace() }}
        onAccess={() => { setOnboarding(false); setSettings('access') }}
        onAccount={() => { setOnboarding(false); setShowAccount(true) }}
      />
      <Sheet open={filesBot !== null} onClose={() => setFilesBot(null)} width={Math.min(620, windowSize.width - 80)} height={Math.min(680, sheetHeight)}>
        {filesBot ? <BotFilesSheet bot={filesBot.bot} store={filesBot.store} onClose={() => setFilesBot(null)} /> : null}
      </Sheet>
      <Sheet open={tasksBot !== null} onClose={() => setTasksBot(null)} width={Math.min(620, windowSize.width - 80)} height={Math.min(680, sheetHeight)}>
        {tasksBot ? <BotTasksSheet bot={tasksBot.bot} store={tasksBot.store} onClose={() => setTasksBot(null)} /> : null}
      </Sheet>
      <Sheet open={agentTasksBot !== null} onClose={() => setAgentTasksBot(null)} width={Math.min(620, windowSize.width - 80)} height={Math.min(680, sheetHeight)}>
        {agentTasksBot ? <AgentTasksSheet bot={agentTasksBot.bot} store={agentTasksBot.store} onClose={() => setAgentTasksBot(null)} /> : null}
      </Sheet>
      <Sheet open={creating !== null} onClose={() => setCreating(null)} maxHeight={sheetHeight}>
        {creating && createStore ? (
          <StoreContext.Provider value={createStore}>
            {/* A group's bots belong to its computer: another computer starts it over. */}
            {creating.kind === 'bot' ? <NewBotView computer={computerChoice} /> : <NewGroupView key={creating.computerId} computer={computerChoice} />}
          </StoreContext.Provider>
        ) : null}
      </Sheet>
      <ImportBotsSheet store={localOnline ? app.local : null} open={importing} onClose={() => setImporting(false)} maxHeight={sheetHeight} />
      <Sheet open={marketplace !== null} onClose={() => { setMarketplace(null); setMarketplaceLink(null) }} width={Math.min(920, windowSize.width - 80)} height={sheetHeight} dismissOnDim>
        {marketplace && app.store(marketplace) ? (
          <StoreContext.Provider value={app.store(marketplace)!}>
            <MarketplaceView key={`${marketplace}:${marketplaceLink?.requestId ?? ''}`} initialSection={marketplaceLink?.section} initialAgent={marketplaceLink?.id} initialInstalledConnector={marketplaceLink?.installedConnectorId} />
          </StoreContext.Provider>
        ) : null}
      </Sheet>
      <Sheet open={canvasBot !== null} onClose={() => setCanvasBot(null)} width={Math.min(1120, windowSize.width - 40)} height={Math.min(780, windowSize.height - 40)}>
        {canvasBot && canvasStore ? (
          <StoreContext.Provider value={canvasStore}>
            <VStack gap={14} className="routine-flow-sheet">
              <ModalHeader
                icon="arrow.triangle.branch"
                title={tr('Bot canvas')}
                subtitle={tr('Every routine that starts or passes through this bot, and where its replies go.')}
                onClose={() => setCanvasBot(null)}
              />
              <RoutineFlowView botId={canvasBot} />
            </VStack>
          </StoreContext.Provider>
        ) : null}
      </Sheet>
      <Sheet open={settings !== null} onClose={() => setSettings(null)} width={Math.min(800, windowSize.width - 80)} height={Math.min(620, sheetHeight)}>
        {settings ? <SettingsView page={settings} setPage={setSettings} onExtensions={() => { setSettings(null); openMarketplace('channels') }} /> : null}
      </Sheet>
      <Dialog
        open={confirmDelete !== null}
        title={tr('Delete {name}?').replaceAll('{name}', () => confirmDelete?.bot.name ?? 'bot')}
        message={tr('Files it changed on your computer stay as they are.')}
        actions={confirmDelete ? [{ title: 'Delete bot and its conversation', destructive: true, action: () => confirmDelete.store.delete(confirmDelete.bot) }] : []}
        onClose={() => setConfirmDelete(null)}
      />
      <NameDialog naming={naming} placeholder="Section name" limit={limitSectionName} clean={sectionName} onClose={() => setNaming(null)} />
      <Dialog open={errorMessage !== null} title={tr('Something went wrong')} message={errorMessage} actions={[]} cancel="OK" onClose={() => app.clearErrors()} />
      <SignInCodeDialog />
    </div>
  )
}
