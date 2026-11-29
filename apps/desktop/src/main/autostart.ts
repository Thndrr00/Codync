import { existsSync, mkdirSync, rmSync, writeFileSync } from 'node:fs'
import { homedir } from 'node:os'
import { dirname, join } from 'node:path'

/**
 * Linux has no login item in Electron: a freedesktop autostart entry does the same job. It is a
 * `.desktop` file under `$XDG_CONFIG_HOME/autostart` (usually `~/.config/autostart`), which every
 * desktop session starts. The app's own name keeps the development build and the packaged app apart.
 */
export function autostartFile(name: string, configHome = process.env.XDG_CONFIG_HOME || join(homedir(), '.config')): string {
  const slug = name.toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '') || 'codync'
  return join(configHome, 'autostart', `${slug}.desktop`)
}

/**
 * The Desktop Entry that opens the app with the command's arguments. `Exec` is not a shell: each
 * part is quoted and the characters the format reserves are escaped, so a folder with spaces works.
 */
export function autostartEntry(name: string, command: string[]): string {
  const quote = (part: string) => `"${part.replace(/([\\"`$%])/g, '\\$1')}"`
  return [
    '[Desktop Entry]',
    'Type=Application',
    `Name=${name}`,
    'Comment=Your bots, on this computer',
    `Exec=${command.map(quote).join(' ')}`,
    'Terminal=false',
    'X-GNOME-Autostart-enabled=true',
    '',
  ].join('\n')
}

export function writeAutostart(file: string, name: string, command: string[]) {
  mkdirSync(dirname(file), { recursive: true })
  writeFileSync(file, autostartEntry(name, command))
}

export function removeAutostart(file: string) {
  rmSync(file, { force: true })
}

export const hasAutostart = (file: string) => existsSync(file)
