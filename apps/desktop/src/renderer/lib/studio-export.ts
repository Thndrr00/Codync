import { sha256Hex } from '../../shared/files.ts'
import type { BotStore } from '../store/bot-store'
import { exportName, saveHostExport } from './save-export'

export type StudioExportFormat = 'pptx' | 'pdf' | 'png'

/** What the host answers for a studio project export. */
export interface StudioExport {
  data: string
  size: number
  sha256: string
  format: string
}

/**
 * Exports one HTML page of a studio project through the host (`exportStudioProject`), verifies the
 * bytes against the answer, and saves them with the native dialog. Returns false when the person
 * cancels. Both the project list and the project files sheet use this one path.
 */
export async function exportStudioFile(
  store: BotStore,
  projectId: string,
  projectName: string,
  fileName: string,
  format: StudioExportFormat,
): Promise<boolean> {
  const client = await store.ready()
  const answer = await client.call<StudioExport>(
    'exportStudioProject',
    { projectId, fileName, format },
    120_000,
  )
  const bytes = Uint8Array.from(atob(answer.data), (byte) => byte.charCodeAt(0))
  if (bytes.length !== answer.size || (await sha256Hex(bytes)) !== answer.sha256) {
    throw new Error(`"${projectName}" failed its integrity check`)
  }
  const base = fileName.replace(/\.[^.]+$/, '') || projectName
  return saveHostExport(
    `studio-${projectId}-${encodeURIComponent(fileName)}`,
    exportName(base, format),
    bytes,
    answer.sha256,
  )
}
