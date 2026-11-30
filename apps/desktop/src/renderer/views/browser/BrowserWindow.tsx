import { useCallback, useEffect, useRef, useState } from 'react'
import { Button, IconButton } from '../../components/Controls'
import { ModalHeader, Sheet, SheetPage } from '../../components/Overlay'
import { HStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import {
  EMPTY_TAB,
  PAGE_NOT_ANSWERING,
  browserNotice,
  finishSignInAddress,
  newTabUrl,
  pageStalled,
  signInCardAction,
} from '../../lib/browser-cards'
import { useTr } from '../../lib/use-language'
import { basicAuth, basicAuthAddress } from '../../lib/basic-auth.ts'
import { useApp } from '../../store/context'
import './browser-window.css'

interface Tab {
  id: string
  title: string
  url: string
}

interface Panel {
  open: boolean
  activeId?: string
  tabs: Tab[]
}

const label = (tab: Tab) => tab.title.trim() || tab.url.replace(/^https?:\/\//, '').replace(/\/$/, '')

/** The host's browser, one tab at a time: a picture of the page, the tab strip and the address bar. */
export function BrowserWindow() {
  const tr = useTr()
  const app = useApp()
  const [panel, setPanel] = useState<Panel>({ open: false, tabs: [] })
  const [image, setImage] = useState<string | null>(null)
  const [address, setAddress] = useState('')
  const [compact, setCompact] = useState(() => localStorage.getItem('codync.browser.compact') === '1')
  const toggleCompact = () => {
    setCompact((on) => {
      localStorage.setItem('codync.browser.compact', on ? '0' : '1')
      return !on
    })
  }
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const [notice, setNotice] = useState<string | null>(null)
  const [lastFrameAt, setLastFrameAt] = useState<number | null>(null)
  const [now, setNow] = useState(() => Date.now())
  const [finishOpen, setFinishOpen] = useState(false)
  const [pasted, setPasted] = useState('')
  const [basicOpen, setBasicOpen] = useState(false)
  const [basicUser, setBasicUser] = useState('')
  const [basicPass, setBasicPass] = useState('')
  const active = useRef<string | null>(null)
  active.current = panel.activeId ?? null
  // The callbacks read these through refs, so they stay stable while the page renders.
  const appRef = useRef(app)
  appRef.current = app
  const trRef = useRef(tr)
  trRef.current = tr
  const started = useRef(false)
  const client = async () => {
    const local = appRef.current.local
    return local ? await local.ready() : null
  }
  const fail = (reason: unknown) => setError(reason instanceof Error ? reason.message : String(reason))
  const call = useCallback(async <T = Panel,>(method: string, params: object = {}): Promise<T> => {
    const c = await client()
    if (!c) throw new Error(trRef.current('This computer’s host is not answering.'))
    return c.call<T>(method, params)
  }, [])

  const load = useCallback(async () => {
    try {
      const current = await call('browserPanel')
      setPanel(current)
      const tab = current.tabs.find((item) => item.id === current.activeId)
      // 0.77.0: the host owns the words for a sign-in page that is no longer active.
      const answer = await call<{ text?: string }>('browserPanelNotice', { url: tab?.url ?? '', active: current.open })
      setNotice(browserNotice(answer.text))
    } catch (reason) {
      fail(reason)
    }
  }, [call])

  const shoot = useCallback(async () => {
    const tab = active.current
    if (!tab) return setImage(null)
    try {
      const c = await client()
      if (!c) return
      setImage((await c.call<{ image: string }>('browserPanelShot', { tabId: tab })).image)
      // A frame that arrived means the page answered; no frame for a whole window means stalled.
      setLastFrameAt(Date.now())
    } catch (reason) {
      // A page still loading gives no picture; the next tick tries again.
      fail(reason)
    }
  }, [])

  useEffect(() => {
    if (started.current) return
    started.current = true
    void (async () => {
      try {
        // Reopening after the last tab closed starts blank: never a search page (OpenBot triage-16888).
        setPanel(await call('browserPanelOpen', { url: EMPTY_TAB }))
      } catch (reason) {
        fail(reason)
      }
    })()
  }, [call])

  useEffect(() => {
    const timer = setInterval(() => {
      setNow(Date.now())
      void load()
    }, 3_000)
    return () => clearInterval(timer)
  }, [load])

  useEffect(() => {
    const timer = setInterval(() => void shoot(), 2_000)
    return () => clearInterval(timer)
  }, [shoot])
  useEffect(() => {
    void shoot()
  }, [panel.activeId, shoot])

  useEffect(() => {
    let timer: ReturnType<typeof setTimeout> | null = null
    const place = () => {
      if (timer) clearTimeout(timer)
      timer = setTimeout(() => {
        void (async () => {
          const c = await client()
          if (!c) return
          const width = Math.max(480, Math.round(window.screen.availWidth / 2))
          const height = Math.max(420, window.screen.availHeight - 80)
          try {
            await c.call('browserPanelPlace', { x: window.screen.availWidth - width, y: 40, width, height })
          } catch {
            // A host without placement keeps the browser where Chrome put it.
          }
        })()
      }, 150)
    }
    place()
    window.addEventListener('resize', place)
    return () => {
      window.removeEventListener('resize', place)
      if (timer) clearTimeout(timer)
    }
  }, [client])

  const run = async (method: string, params: object = {}) => {
    setBusy(true)
    setError(null)
    try {
      setPanel(await call(method, params))
      await shoot()
    } catch (reason) {
      fail(reason)
    }
    setBusy(false)
  }

  const openTab = async () => {
    const url = address.trim()
    if (!url) return
    // 0.77.0: a page shown from a chat keeps its tab, so its clicks and selections survive new
    // messages in a long chat. The key is the page, not a new tab id.
    await run('browserPanelOpenPage', { pageKey: url, url })
    setAddress('')
  }

  const navigate = async () => {
    const tab = panel.activeId
    if (!tab || !address.trim()) return
    await run('browserPanelNavigate', { tabId: tab, url: address.trim() })
    setAddress('')
  }

  const reloadStuck = async () => {
    const tab = panel.activeId
    if (!tab) return
    setLastFrameAt(null)
    await run('browserPanelReload', { tabId: tab })
  }

  const signInHere = async () => {
    const tab = panel.tabs.find((item) => item.id === panel.activeId)
    if (!tab) return
    setBusy(true)
    setError(null)
    try {
      const data = await call<{ closed?: boolean; message?: string }>('browserPanelSignInOpen', { url: tab.url })
      if (data.closed) {
        setPanel({ open: false, tabs: [] })
        setImage(null)
        setNotice(browserNotice(data.message))
      } else {
        await load()
      }
    } catch (reason) {
      fail(reason)
    }
    setBusy(false)
  }

  const finishSignIn = async () => {
    const parsed = finishSignInAddress(pasted)
    if (!parsed) {
      setError(tr('Paste the address the other browser showed at the end of the sign-in.'))
      return
    }
    setBusy(true)
    setError(null)
    try {
      // The existing connector OAuth wait path finishes the sign-in from the pasted result.
      await call('connectorSignInFinish', { state: parsed.state, code: parsed.code, error: parsed.error })
      setFinishOpen(false)
      setPasted('')
      setNotice(tr('The sign-in from the other device is finished.'))
    } catch (reason) {
      fail(reason)
    }
    setBusy(false)
  }

  const stalled = image !== null && pageStalled(lastFrameAt, now)
  const isSignInNotice = !!notice && /sign-in/i.test(notice)
  const singleAction = signInCardAction(true, false)
  const activeTab = panel.tabs.find((tab) => tab.id === panel.activeId)
  // A Basic sign-in card is only offered for HTTPS; plain HTTP never gets a password field.
  const auth = basicAuth(activeTab?.url ?? '')
  const submitBasic = async () => {
    if (!panel.activeId) return
    const url = basicAuthAddress(activeTab?.url ?? '', basicUser, basicPass)
    if (!url) return
    await run('browserPanelNavigate', { tabId: panel.activeId, url })
    setBasicOpen(false)
    setBasicUser('')
    setBasicPass('')
  }

  return (
    <div className="browser-window">
      <header className="browser-tabs">
        <HStack gap={4} className="browser-tab-strip">
          {panel.tabs.map((tab) => (
            <div key={tab.id} className="browser-tab" data-current={tab.id === panel.activeId ? 'true' : undefined}>
              <button type="button" className="browser-tab-name" title={tab.url} onClick={() => void run('browserPanelActivate', { tabId: tab.id })}>
                {label(tab) || tr('New tab')}
              </button>
              <IconButton title={tr('Close tab')} icon="xmark" size={16} disabled={busy || panel.tabs.length === 1}
                onClick={() => void run('browserPanelClose', { tabId: tab.id })} />
            </div>
          ))}
          <IconButton title={tr('New tab')} icon="plus" size={16} disabled={busy}
            onClick={() => void run('browserPanelOpen', { url: newTabUrl(address) }).then(() => setAddress(''))} />
          <IconButton title={tr('Close all tabs')} icon="trash" size={16} disabled={busy || !panel.open}
            onClick={() => void run('browserPanelShutdown')} />
          <IconButton title={tr('Finish a sign-in from another device')} icon="key" size={16}
            onClick={() => { setError(null); setFinishOpen(true) }} />
        </HStack>
        <HStack gap={6} className="browser-address">
          <input className="field-box" value={address} spellCheck={false} aria-label={tr('Address')}
            placeholder={tr('Paste an address, or type one')} onChange={(e) => setAddress(e.target.value)}
            onKeyDown={(e) => { if (e.key === 'Enter') void (panel.activeId ? navigate() : openTab()) }} />
          <Button kind="secondary" disabled={busy || !address.trim()}
            onClick={() => void (panel.activeId ? navigate() : openTab())}>{tr('Go')}</Button>
          <Button kind="secondary" disabled={busy || !panel.activeId} onClick={() => void run('browserPanelShot', { tabId: panel.activeId })}>{tr('Refresh')}</Button>
          <IconButton title={tr(compact ? 'Show the page' : 'Hide the page')} icon={compact ? 'rectangle.expand.vertical' : 'rectangle.compress.vertical'} size={16} onClick={toggleCompact} />
          <IconButton title={tr('Sign in to this site')} icon="person.crop.circle" size={16} disabled={!auth || busy}
            onClick={() => { setError(null); setBasicOpen((open) => !open) }} />
        </HStack>
        {auth && basicOpen ? <div className="browser-basic" role="group" aria-label={tr('Sign in to this site')}>
          <Text size="caption" weight="semibold">{tr(auth.title)} {auth.host}</Text>
          {auth.realm ? <Text size="caption" tone="secondary">{auth.realm}</Text> : null}
          <Text size="caption" tone="secondary">{tr(auth.detail)}</Text>
          <input className="field-box" value={basicUser} spellCheck={false} autoComplete="username" aria-label={tr('Username')}
            placeholder={tr('Username')} onChange={(e) => setBasicUser(e.target.value)} />
          <input className="field-box" type="password" value={basicPass} autoComplete="current-password" aria-label={tr('Password')}
            placeholder={tr('Password')} onChange={(e) => setBasicPass(e.target.value)}
            onKeyDown={(e) => { if (e.key === 'Enter') void submitBasic() }} />
          <Button kind="primary" disabled={!basicUser || !basicPass || busy} onClick={() => void submitBasic()}>{tr('Sign in')}</Button>
        </div> : null}
      </header>
      {error ? <Text size="caption" role="alert" tone="danger" className="browser-error">{error}</Text> : null}
      {notice ? <div className="browser-notice" role="status">
        <Text size="caption" tone="secondary">{tr(notice)}</Text>
        {isSignInNotice && singleAction ? <Button kind="primary" disabled={busy} onClick={() => void signInHere()}>{tr(singleAction.label)}</Button> : null}
      </div> : null}
      {stalled ? <div className="browser-notice" role="status">
        <Text size="caption" tone="secondary">{tr(PAGE_NOT_ANSWERING)}</Text>
        <IconButton title={tr('Reload this page')} icon="arrow.clockwise" size={16} disabled={busy} onClick={() => void reloadStuck()} />
      </div> : null}
      {compact ? null : <div className="browser-page">
        {image ? <img src={image} alt={tr('Browser page')} draggable={false} /> : (
          <Text tone="secondary">{panel.open ? tr('Loading the page…') : tr('Opening the browser…')}</Text>
        )}
      </div>}
      <footer>
        <Text size="caption" tone="tertiary">{tr('Type and click in its own window; this panel shows it and keeps its tabs.')}</Text>
      </footer>
      <Sheet open={finishOpen} onClose={() => setFinishOpen(false)} width={420}>
        <SheetPage className="browser-finish">
          <ModalHeader title={tr('Finish a sign-in from another device')} onClose={() => setFinishOpen(false)} />
          <Text size="caption" tone="secondary">{tr('Paste the address the other device’s browser shows at the end of the sign-in.')}</Text>
          <input className="field-box" value={pasted} spellCheck={false} aria-label={tr('Sign-in address')}
            placeholder={tr('Paste the address')} onChange={(e) => setPasted(e.target.value)}
            onKeyDown={(e) => { if (e.key === 'Enter') void finishSignIn() }} />
          <HStack gap={6}>
            <Button kind="secondary" onClick={() => setFinishOpen(false)}>{tr('Cancel')}</Button>
            <Button disabled={busy || !pasted.trim()} onClick={() => void finishSignIn()}>{tr('Finish sign-in')}</Button>
          </HStack>
        </SheetPage>
      </Sheet>
    </div>
  )
}
