import type { AttachmentLimits, SharedFile } from './models'

export const FILE_CHUNK_SIZE = 384 * 1024
export const FILE_LIMIT = 100 * 1024 * 1024

/** What every client uses until its host announces its own limits. */
export const DEFAULT_ATTACHMENT_LIMITS: AttachmentLimits = { maxFileSize: FILE_LIMIT, maxFiles: 20, maxTotal: 256 * 1024 * 1024 }

/**
 * Why these files can't all go with one message, in the words every client shows: the first file over
 * the limit is named, then too many files, then their total. null when they fit.
 */
export function attachmentLimitProblem(
  files: { name: string; size: number }[],
  limits: AttachmentLimits = DEFAULT_ATTACHMENT_LIMITS,
): string | null {
  const megabytes = Math.round(limits.maxFileSize / 1024 / 1024)
  const big = files.find((file) => file.size > limits.maxFileSize)
  if (big) return `${big.name} is larger than ${megabytes} MB.`
  if (files.length > limits.maxFiles) return `A message carries at most ${limits.maxFiles} files.`
  const total = files.reduce((sum, file) => sum + file.size, 0)
  if (total > limits.maxTotal) return `These files weigh more than ${Math.round(limits.maxTotal / 1024 / 1024)} MB together.`
  return null
}

/** What to tell someone when a picker left files behind, in the same words on every screen. */
export function pickedFilesError(rejected: string[]): string | null {
  if (!rejected.length) return null
  const names = rejected.slice(0, 3).join(', ')
  const more = rejected.length > 3 ? ` and ${rejected.length - 3} more` : ''
  return `Couldn't add ${names}${more}: each file must be at most 100 MiB and readable.`
}

export function validateSharedFile(file: SharedFile) {
  if (!Number.isSafeInteger(file.size) || file.size < 0 || file.size > FILE_LIMIT || !/^[a-f0-9]{64}$/.test(file.sha256)) throw new Error('Invalid file metadata')
  if (!file.name || file.name.length > 200 || /[/\\\x00-\x1f\x7f]/.test(file.name) || file.name === '.' || file.name === '..') throw new Error('Invalid filename')
}

/** A display filename is a suggestion to the native dialog, never a storage path. */
export function saveName(name: string) {
  const portable = name.replace(/[<>:"|?*]/g, '_').replace(/[. ]+$/, '')
  return portable && !/^(con|prn|aux|nul|com[1-9]|lpt[1-9])(\.|$)/i.test(portable) ? portable : `file-${portable || 'download'}`
}

/** A shared file's whole bytes, read chunk by chunk with `read(offset)` and checked against its SHA-256. */
export async function readSharedFile(file: SharedFile, read: (offset: number) => Promise<{ data: string; size: number }>): Promise<Uint8Array> {
  validateSharedFile(file)
  const bytes = new Uint8Array(file.size)
  let offset = 0
  do {
    const chunk = decodeFileChunk(await read(offset), file.size, offset)
    bytes.set(chunk, offset)
    offset += chunk.length
  } while (offset < file.size)
  if ((await sha256Hex(bytes)) !== file.sha256) throw new Error('The file failed its integrity check')
  return bytes
}

export async function sha256Hex(bytes: Uint8Array<ArrayBuffer>): Promise<string> {
  const digest = new Uint8Array(await crypto.subtle.digest('SHA-256', bytes))
  return Array.from(digest, (b) => b.toString(16).padStart(2, '0')).join('')
}

export function decodeFileChunk(chunk: { data: string; size: number }, size: number, offset: number): Uint8Array {
  if (chunk.size !== size || typeof chunk.data !== 'string' || chunk.data.length > Math.ceil(FILE_CHUNK_SIZE / 3) * 4) throw new Error('Invalid download response')
  const bytes = Uint8Array.from(atob(chunk.data), (v) => v.charCodeAt(0))
  if (bytes.length !== Math.min(FILE_CHUNK_SIZE, size - offset)) throw new Error('Download was truncated or changed')
  return bytes
}
