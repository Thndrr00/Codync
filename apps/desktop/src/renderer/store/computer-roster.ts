import { computerSections, moveInOrder, orderedComputers } from '../lib/computer-roster'
import { renamedSectionOrder } from '../lib/roster-section-order'
import { prefs, usePref } from '../lib/prefs'
import { useModel } from '../lib/observable'
import { foldsAfterRename, rosterGroups, rosterLines, sameRosterGroup, sectionRename, shownRows, shownSection } from '../lib/roster-sections'
import type { BotStore } from './bot-store'
import type { AppModel, BotRef } from './app-model'
import { useEffect, useState } from 'react'
import { matchesRoster, type RosterFilter, type RosterGrouping, type RosterView } from '../lib/roster-query'
import { RosterViewsModel } from './roster-views'

/** Device-local section ordering and folding, matching the iPhone roster. */
export function useComputerRoster(app: AppModel, shown: Set<string>) {
  const [query, setQuery] = useState('')
  const [filter, setFilterState] = useState<RosterFilter>('all')
  const [grouping, setGrouping] = useState<RosterGrouping>('manual')
  const [model, setModel] = useState('')
  const [section, setSection] = useState('')
  const [computer, setComputer] = useState('')
  const [activeView, setActiveView] = useState<string | null>(null)
  const [views] = useState(() => new RosterViewsModel())
  useModel(views)
  const order = useModel(app.computerOrder).ids
  const [collapsed, setCollapsed] = usePref(prefs.collapsedComputers)
  const [sectionOrders, setSectionOrders] = usePref(prefs.rosterSectionOrder)
  const [folded, setFolded] = usePref(prefs.collapsedRosterSections)
  const computers = orderedComputers(app.computers, order)
  const storeIds = computers.map((computer) => computer.id).join(',')
  useEffect(() => {
    views.follow(computers.map((computer) => app.store(computer.id)).filter((store): store is BotStore => store !== null))
    return () => views.dispose()
  }, [app, views, storeIds]) // eslint-disable-line react-hooks/exhaustive-deps
  const allItems = app.roster.filter((item) => shown.has(item.ref.computerId))
  const matchesView = (bot: { model?: string | null; section?: string | null }, computerId: string) =>
    (!model || bot.model === model) && (!section || bot.section === section) && (!computer || computerId === computer)
  const filtered = query.trim() !== '' || filter !== 'all' || model !== '' || section !== '' || computer !== ''
  const sections = computerSections(computers.filter((c) => shown.has(c.id) && (!computer || c.id === computer)), allItems.filter((i) => matchesRoster(i.bot, query, filter) && matchesView(i.bot, i.ref.computerId)))
    .map((section) => ({ ...section, store: app.store(section.computer.id) }))
    .filter((section): section is typeof section & { store: BotStore } => section.store !== null)
  const grouped = sections.length > 1
  const viewModels = [...new Set(allItems.map((item) => item.bot.model).filter((value): value is string => !!value))].sort()
  const viewSections = [...new Set(allItems.map((item) => item.bot.section).filter((value): value is string => !!value))].sort()
  return {
    sections,
    allItems, query, setQuery, filter, grouping, setGrouping, filtered,
    /** A status filter the person picked: it replaces any saved view that was narrowing the roster. */
    setFilter(value: RosterFilter) {
      setFilterState(value)
      setModel('')
      setSection('')
      setComputer('')
      setActiveView(null)
    },
    views: views.views, viewsBusy: views.busy, viewsLoading: !views.loaded, viewsError: views.error,
    activeView, viewModels, viewSections,
    currentView: {
      filter,
      ...(model ? { model } : {}),
      ...(section ? { section } : {}),
      ...(computer && computers.some((c) => shown.has(c.id) && c.id === computer) ? { computerId: computer } : {}),
    },
    viewComputers: computers.filter((c) => shown.has(c.id)).map((c) => ({ id: c.id, name: c.name })),
    applyView(view: RosterView) {
      setQuery(''); setFilterState(view.filter); setModel(view.model ?? ''); setSection(view.section ?? ''); setComputer(view.computerId ?? ''); setActiveView(view.id)
    },
    clearView() {
      setQuery(''); setFilterState('all'); setModel(''); setSection(''); setComputer(''); setActiveView(null)
    },
    async saveView(name: string, choices: { filter?: RosterFilter; model?: string; section?: string; computerId?: string } = {}) {
      const chosenComputer = choices.computerId ?? computer
      const shownComputers = computers.filter((c) => shown.has(c.id))
      const view: RosterView = {
        id: '', name, filter: choices.filter ?? filter,
        ...((choices.model ?? model) ? { model: choices.model ?? model } : {}),
        ...((choices.section ?? section) ? { section: choices.section ?? section } : {}),
        ...(chosenComputer && shownComputers.some((c) => c.id === chosenComputer) ? { computerId: chosenComputer } : {}),
      }
      const saved = await views.save(view)
      if (saved) {
        const latest = views.views.find((candidate) => candidate.name === name.trim())
        if (latest) setActiveView(latest.id)
      }
      return saved
    },
    async deleteView(id: string) {
      if (await views.remove(id)) setActiveView((current) => current === id ? null : current)
    },
    canReorder: !filtered && grouping === 'manual',
    grouped,
    collapsed,
    folded,
    sectionOrders,
    orderSections(computerId: string, names: string[]) {
      setSectionOrders({ ...prefs.rosterSectionOrder.get(), [computerId]: names })
    },
    items: sections.flatMap((section) => section.items),
    /** The rows on screen, top to bottom, for â†‘/â†“. */
    navigable: sections.flatMap((section) => grouped && collapsed.includes(section.computer.id) ? [] : shownRows(rosterLines(section.items, folded, sectionOrders[section.computer.id]))),
    toggle(id: string) {
      setCollapsed(toggled(collapsed, id))
    },
    /** Folds or unfolds roster section `name` on this device. */
    toggleFold(name: string) {
      setFolded(toggled(folded, name))
    },
    /** Renames or removes (null) a section on `store`'s computer; a folded one stays folded under its new name, on this device, unless the host refuses. */
    renameSection(store: BotStore, from: string, to: string | null) {
      const orders = prefs.rosterSectionOrder.get()
      const oldOrder = orders[store.computer.id] ?? []
      const displayed = rosterGroups(store.roster.map((bot) => ({ bot })), [], oldOrder).map((group) => group.name)
      const newOrder = renamedSectionOrder(displayed, from, sectionRename(from, to).to)
      setSectionOrders({ ...orders, [store.computer.id]: newOrder })
      // Read now: a name dialog saves after the render that built its menu.
      const before = prefs.collapsedRosterSections.get()
      const after = foldsAfterRename(before, from, sectionRename(from, to).to)
      setFolded(after)
      // Refused: the folds go back with the bots (one render, no open-then-fold), unless they were toggled while the host answered.
      void store.sections.rename(from, to, () => {
        const current = prefs.rosterSectionOrder.get()
        if (current[store.computer.id] === newOrder) setSectionOrders({ ...current, [store.computer.id]: oldOrder })
        if (prefs.collapsedRosterSections.get() === after) setFolded(before)
      })
    },
    move(id: string, target: string) {
      app.computerOrder.move(id, target, computers.map((c) => c.id))
    },
    /** One place up (-1) or down (+1) among its computer's bots in the same band (lead, pinned, the rest) and, for the rest, the same section. */
    moveBot(ref: BotRef, offset: number) {
      if (filtered || grouping !== 'manual') return
      const section = sections.find((s) => s.computer.id === ref.computerId)
      const items = section?.items ?? []
      const moved = items.find((item) => item.bot.id === ref.botId)
      const shown = moved && shownSection(moved.bot)
      // A folded section shows no order to change.
      if (!section || !moved || (shown && folded.includes(shown))) return
      const group = items.filter((item) => sameRosterGroup(item.bot, moved.bot))
      const target = group[group.indexOf(moved) + offset]
      if (target) section.store.reorder(moveInOrder(items.map((item) => item.bot.id), ref.botId, target.bot.id))
    },
  }
}

/** `list` with `value` added, or taken out when it's there. */
function toggled(list: string[], value: string) {
  return list.includes(value) ? list.filter((v) => v !== value) : [...list, value]
}
