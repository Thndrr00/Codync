import { promises as fs } from 'node:fs'
import { basename } from 'node:path'
import type { PickedFile, PickedFiles } from '../shared/ipc'

/** The shared file limit (shared/files.ts): a bigger file could never be sent or uploaded. */
export const MAX_PICKED_FILE_SIZE = 100 * 1024 * 1024
/** More files than this in one go is a mistake, not a message. */
export const MAX_PICKED_FILES = 20

/**
 * Reads picked files, naming every file it could not take so the client can say so instead of
 * silently dropping it. A folder or an unreadable file is skipped the same way.
 */
export async function readFilesDetailed(paths: string[]): Promise<PickedFiles> {
  const files: PickedFile[] = []
  const rejected: string[] = []
  for (const path of paths.slice(0, MAX_PICKED_FILES)) {
    try {
      if ((await fs.stat(path)).size > MAX_PICKED_FILE_SIZE) {
        rejected.push(basename(path))
        continue
      }
      files.push({ name: basename(path), data: new Uint8Array(await fs.readFile(path)) })
    } catch {
      rejected.push(basename(path))
    }
  }
  for (const path of paths.slice(MAX_PICKED_FILES)) rejected.push(basename(path))
  return { files, rejected }
}

/** The same read for callers that only need the bytes (drag and drop, clipboard). */
export async function readFiles(paths: string[]) {
  return (await readFilesDetailed(paths)).files
}
