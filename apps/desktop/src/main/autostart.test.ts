import assert from 'node:assert/strict'
import { mkdtempSync, readFileSync, rmSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { test } from 'node:test'
import { autostartEntry, autostartFile, hasAutostart, removeAutostart, writeAutostart } from './autostart.ts'

test('each app name gets its own autostart file', () => {
  const config = join(tmpdir(), 'config')
  assert.equal(autostartFile('Codync', config), join(config, 'autostart', 'codync.desktop'))
  assert.equal(autostartFile('Codync Dev', config), join(config, 'autostart', 'codync-dev.desktop'))
  assert.equal(autostartFile('  ', config), join(config, 'autostart', 'codync.desktop'))
})

test('the entry opens the app with the login flag, quoting a path with spaces', () => {
  const entry = autostartEntry('Codync', ['/home/x/My Apps/Codync', '--opened-at-login'])
  assert.match(entry, /^\[Desktop Entry\]\n/)
  assert.match(entry, /^Exec="\/home\/x\/My Apps\/Codync" "--opened-at-login"$/m)
  assert.match(entry, /^X-GNOME-Autostart-enabled=true$/m)
  assert.match(entry, /^Terminal=false$/m)
})

test('the format reserves quotes, backslashes, dollars, backticks and percent', () => {
  assert.equal(autostartEntry('Codync', ['/opt/a$b/`c`/d%"e\\f']).split('\n')[4],
    'Exec="/opt/a\\$b/\\`c\\`/d\\%\\"e\\\\f"')
})

test('writing and removing the entry leaves the folder and nothing else behind', () => {
  const root = mkdtempSync(join(tmpdir(), 'codync-autostart-'))
  try {
    const file = autostartFile('Codync', root)
    assert.equal(hasAutostart(file), false)
    writeAutostart(file, 'Codync', ['/opt/codync', '--opened-at-login'])
    assert.equal(hasAutostart(file), true)
    assert.match(readFileSync(file, 'utf8'), /Comment=Your bots, on this computer/)
    removeAutostart(file)
    assert.equal(hasAutostart(file), false)
    // Removing one that is already gone is fine (a first launch after the user deleted it).
    removeAutostart(file)
  } finally {
    rmSync(root, { recursive: true, force: true })
  }
})
