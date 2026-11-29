import { app } from 'electron'
import { autostartFile, hasAutostart, removeAutostart, writeAutostart } from './autostart'

// Open at login (macOS, Windows and Linux: a freedesktop autostart entry, since Electron has no
// login item there). Windows starts the login item with a flag so that launch can tell itself
// apart; macOS says so itself; Linux reads the flag from the entry's Exec.

const LOGIN_FLAG = '--opened-at-login'
const options = process.platform === 'win32' ? { args: [LOGIN_FLAG] } : {}

/** What the autostart entry runs: the packaged app, or Electron with this build's folder in development. */
const loginCommand = () => [
  // An AppImage runs from a mount path that changes each launch; `APPIMAGE` is the file itself.
  ...(app.isPackaged ? [process.env.APPIMAGE || process.execPath] : [process.execPath, app.getAppPath()]),
  LOGIN_FLAG,
]

const linuxEntry = () => autostartFile(app.getName())

export const launchAtLogin = () =>
  process.platform === 'linux' ? hasAutostart(linuxEntry()) : app.getLoginItemSettings(options).openAtLogin

export function setLaunchAtLogin(on: boolean) {
  if (process.platform === 'linux') {
    if (on) writeAutostart(linuxEntry(), app.getName(), loginCommand())
    else removeAutostart(linuxEntry())
    return launchAtLogin()
  }
  app.setLoginItemSettings({ ...options, openAtLogin: on })
  return launchAtLogin()
}

/** This launch came from the login item (`app_opened`'s `at_login`). */
export const openedAtLogin = () =>
  process.platform === 'darwin' ? app.getLoginItemSettings().wasOpenedAtLogin : process.argv.includes(LOGIN_FLAG)

/** Windows: a login item registered without the flag gets it, so its sign-in launches count. */
export function updateLoginItem() {
  if (process.platform !== 'win32' || launchAtLogin()) return
  // Quoted: Electron splits its own unquoted path at the first space ("Codync Dev.exe"), so the entry never matches.
  if (app.getLoginItemSettings({ path: `"${process.execPath}"` }).executableWillLaunchAtLogin) setLaunchAtLogin(true)
}
