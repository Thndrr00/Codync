import { FILE_CHUNK_SIZE } from '../../shared/files.ts'

/**
 * Saves bytes the host exported through the native Save dialog, one verified chunk at a time. The
 * caller has already checked the digest and size against the host's answer. Returns false when the
 * person cancels the dialog.
 */
export async function saveHostExport(id: string, name: string, bytes: Uint8Array, sha256: string): Promise<boolean> {
  const handle = await window.codync.files.begin({ id, name, size: bytes.length, sha256 })
  if (!handle) return false
  try {
    for (let offset = 0; offset < bytes.length; offset += FILE_CHUNK_SIZE) {
      await window.codync.files.write(handle, offset, bytes.subarray(offset, offset + FILE_CHUNK_SIZE))
    }
    await window.codync.files.finish(handle)
    return true
  } finally {
    await window.codync.files.cancel(handle).catch(console.error)
  }
}

/** A title as one safe file name, with the format's extension. */
export function exportName(title: string, extension: string): string {
  const safe = title
    .replace(/[/\\:*?"<>|\x00-\x1f\x7f]/g, '-')
    .trim()
    .replace(/[. ]+$/, '')
    .slice(0, 170)
  return `${safe || 'OpenDesign'}.${extension}`
}
