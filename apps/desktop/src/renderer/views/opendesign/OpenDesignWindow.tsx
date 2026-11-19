import { useEffect, useRef, useState } from 'react'
import type { DesignStudioStatus, OfflineArtifactPage } from '@shared/design'
import type { HostSnapshot } from '@shared/ipc'
import { Button, Spinner } from '../../components/Controls'
import { Icon } from '../../components/Icon'
import { useTr } from '../../lib/use-language'
import './opendesign.css'

const POLL_MS = 3000

/**
 * The OpenDesign window's own page, shown while the OpenDesign on this computer doesn't answer
 * (or isn't connected yet). Once it does, the main process loads OpenDesign's own web UI into
 * this same window, signed in with the token the host keeps.
 */
export function OpenDesignWindow() {
  const [host, setHost] = useState<HostSnapshot | null>(null)
  const [status, setStatus] = useState<DesignStudioStatus | null>(null)
  const [checking, setChecking] = useState(true)
  const [opening, setOpening] = useState(false)
  const [error, setError] = useState<string | null>(null)
  /** The last artifact page, shown only while the daemon is down and offline is on. */
  const [cached, setCached] = useState<OfflineArtifactPage | null>(null)
  /** The window was handed over to OpenDesign's UI once; a failure waits for the button. */
  const handedOver = useRef(false)
  const tr = useTr()

  useEffect(() => {
    let alive = true
    void window.codync.host.snapshot().then((s) => alive && setHost(s))
    const off = window.codync.host.onChange((s) => alive && setHost(s))
    return () => {
      alive = false
      off()
    }
  }, [])

  // The daemon's health changes while this page shows; poll it.
  useEffect(() => {
    let alive = true
    const load = () =>
      void window.codync.opendesign
        .status()
        .then((s) => {
          if (!alive) return
          setStatus(s)
          setChecking(false)
        })
        .catch(() => alive && setChecking(false))
    load()
    const timer = setInterval(load, POLL_MS)
    return () => {
      alive = false
      clearInterval(timer)
    }
  }, [])

  const openStudio = () => {
    if (opening) return
    setOpening(true)
    setError(null)
    void window.codync.opendesign
      .status()
      .then(async (s) => {
        setStatus(s)
        setChecking(false)
        if (!s || !s.configured || !s.healthy || !s.url) throw new Error(tr("OpenDesign isn't answering. Start it from Settings, then open it again."))
        handedOver.current = true
        await window.codync.opendesign.gotoStudio()
      })
      .catch((e: unknown) => setError(e instanceof Error ? e.message : String(e)))
      .finally(() => setOpening(false))
  }

  // Answering: hand the window over to OpenDesign's own UI.
  const ready = !!status && status.configured && status.healthy && !!status.url
  useEffect(() => {
    if (!ready || handedOver.current) return
    handedOver.current = true
    setOpening(true)
    void window.codync.opendesign
      .gotoStudio()
      .catch((e: unknown) => setError(e instanceof Error ? e.message : String(e)))
      .finally(() => setOpening(false))
  }, [ready])

  // Offline: the cached artifact, when the host says the switch is on. Loaded once per status change.
  useEffect(() => {
    let alive = true
    if (ready || status?.offline !== true) {
      setCached(null)
      return
    }
    void window.codync.opendesign.offlinePage().then((page) => {
      if (alive) setCached(page)
    })
    return () => {
      alive = false
    }
  }, [ready, status?.offline, status?.cachedTitle])

  const noHost = host === null || host.local === null
  const configured = status?.configured === true
  const openSettings = () => window.codync.opendesign.openSettings()

  return (
    <div className="opendesign-window">
      <div className="opendesign-status">
        <div className="opendesign-icon">
          <Icon name="pencil" size={26} weight="medium" />
        </div>
        <div className="opendesign-title">OpenDesign</div>
        {noHost ? (
          <>
            <Spinner size={20} />
            <p className="opendesign-detail">{tr("Waiting for this computer's host…")}</p>
          </>
        ) : checking && status === null ? (
          <>
            <Spinner size={20} />
            <p className="opendesign-detail">{tr('Checking OpenDesign…')}</p>
          </>
        ) : !ready && status?.offline === true && cached ? (
          <div className="opendesign-offline">
            <div className="opendesign-offline-head">
              <p className="opendesign-detail">
                {tr('OpenDesign is offline. Showing the cached copy of {title}.').replace('{title}', cached.title)}
              </p>
              <Button kind="secondary" onClick={openStudio} disabled={opening}>
                {opening ? tr('Opening…') : tr('Try again')}
              </Button>
            </div>
            <iframe title={cached.title} srcDoc={cached.html} sandbox="allow-scripts" />
          </div>
        ) : !configured ? (
          <>
            <p className="opendesign-detail">
              {tr(
                "OpenDesign isn't running yet. Start Codync's studio in Settings, or connect the OpenDesign that runs on this computer, and its own studio opens here.",
              )}
            </p>
            <div className="opendesign-actions">
              <Button onClick={openSettings}>{tr('Open settings')}</Button>
            </div>
          </>
        ) : error || !ready ? (
          <>
            <p className="opendesign-detail opendesign-error">
              {error ?? tr("OpenDesign isn't answering at {url}. Start it from Settings, then open it again.").replace('{url}', status?.url ?? tr('its address'))}
            </p>
            <div className="opendesign-actions">
              <Button onClick={openStudio} disabled={opening}>
                {opening ? tr('Opening…') : tr('Open OpenDesign')}
              </Button>
              <Button kind="secondary" onClick={openSettings}>
                {tr('Open settings')}
              </Button>
            </div>
          </>
        ) : (
          <>
            <Spinner size={20} />
            <p className="opendesign-detail">{tr('Opening OpenDesign…')}</p>
          </>
        )}
      </div>
    </div>
  )
}
