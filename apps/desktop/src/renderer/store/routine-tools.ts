import { useCallback, useEffect, useRef, useState } from 'react'
import { useStore } from './context'
import { exportedFile, type RoutineTools } from './routine-tool-values'

export { actionValues, exportedFile, type ExportedFile, type ToolAction, type ToolCard, type ToolField } from './routine-tool-values'

export function useRoutineTools(botId: string) {
  const store = useStore()
  const [data, setData] = useState<RoutineTools | null>(null)
  const [error, setError] = useState<string | null>(null)
  const [busy, setBusy] = useState(false)
  const [notice, setNotice] = useState<string | null>(null)
  const generation = useRef(0)
  const perform = useCallback(async (action = 'load', values: Record<string, unknown> = {}) => {
    const request = ++generation.current
    setBusy(true)
    try {
      const next = await (await store.ready()).call<RoutineTools>('routineWorkbench', { botId, action, values })
      if (generation.current === request) { setData(next); setError(null) }
    } catch (e) {
      if (generation.current === request) setError(e instanceof Error ? e.message : String(e))
    } finally { if (generation.current === request) setBusy(false) }
  }, [store, botId])
  // A refresh stays on the page shown.
  const refresh = useCallback(() => perform('load', { section: data?.section ?? 'planner' }), [perform, data?.section])
  const exportFile = exportedFile(data)
  /** Saves the page's export where the person picks; the file stays on the page to save again. */
  const saveExport = useCallback(async () => {
    if (!exportFile) return
    try {
      const saved = await window.codync.archive.save(exportFile.name, exportFile.text)
      setNotice(saved ? `Saved ${exportFile.name}` : null)
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e))
    }
  }, [exportFile])
  useEffect(() => { setData(null); setNotice(null); void perform(); return () => { generation.current++ } }, [perform])
  return { data, error, busy, perform, refresh, exportFile, saveExport, notice, offline: store.isOffline }
}
