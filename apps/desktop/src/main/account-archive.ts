import { readFile, stat, writeFile } from 'node:fs/promises'
import path from 'node:path'
import { BrowserWindow, dialog, ipcMain } from 'electron'

/** An account file holds bots, routines, memory and artifact metadata; 32 MiB is far above a real one. */
const MAX_ARCHIVE_BYTES = 32 * 1024 * 1024

function suggestedName(name: string) {
  const clean = name.replace(/[/\\\x00-\x1f\x7f]/g, '-').trim().slice(0, 190)
  const base = clean || 'Codync Account'
  return base.toLowerCase().endsWith('.json') ? base : `${base}.json`
}

/** `archive:save` and `archive:open`: the Save and Open dialogs for one portable account file. */
export function registerAccountArchive() {
  ipcMain.handle('archive:save', async (event, name: string, text: string) => {
    if (typeof text !== 'string' || text.length > MAX_ARCHIVE_BYTES) throw new Error('That account file is too large')
    const window = BrowserWindow.fromWebContents(event.sender)
    const options = {
      defaultPath: suggestedName(typeof name === 'string' ? name : ''),
      buttonLabel: 'Save',
      filters: [{ name: 'Codync account file', extensions: ['json'] }],
    }
    const result = window ? await dialog.showSaveDialog(window, options) : await dialog.showSaveDialog(options)
    if (result.canceled || !result.filePath) return null
    await writeFile(result.filePath, text, 'utf8')
    return result.filePath
  })
  ipcMain.handle('archive:open', async (event) => {
    const window = BrowserWindow.fromWebContents(event.sender)
    const options = {
      properties: ['openFile' as const],
      buttonLabel: 'Import',
      filters: [{ name: 'Codync account file', extensions: ['json'] }],
    }
    const result = window ? await dialog.showOpenDialog(window, options) : await dialog.showOpenDialog(options)
    const file = result.filePaths[0]
    if (result.canceled || !file) return null
    if ((await stat(file)).size > MAX_ARCHIVE_BYTES) throw new Error('That account file is larger than 32 MB')
    return { name: path.basename(file), text: await readFile(file, 'utf8') }
  })
}
