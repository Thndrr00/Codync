# Workspace terminals

A bot can have several interactive shells at once, each a real PTY started in its workspace on the
computer. Desktop and the terminal UI type into them; iPhone and Android are read-only and can
approve closing one.

## The host

`openTerminalTab {botId, cols?, rows?, snapshotBefore?}` starts a shell (PowerShell on Windows,
`$SHELL -l` elsewhere) with `TERM=xterm-256color`, up to eight live tabs per bot. `snapshotBefore`
writes the workspace snapshot first and needs **Workspace files** too. Each tab keeps 512 KiB of
scrollback and its exit code. Finished tabs stay readable for 30 minutes.

- `terminalTabs` lists id, title, folder, creation time, last activity, alive/exit and buffer size.
- `readTerminalTab {tabId, since}` returns new output from a byte offset; `reset` says the oldest
  bytes scrolled out. `reconnectTerminalTab` returns the whole buffer for a client that just
  connected.
- `writeTerminalTab {tabId, data}` accepts up to 64 KiB of base64 keystrokes.
- `searchTerminalTab {query}` searches the text case-insensitively and returns up to 50 matching
  lines.
- `prepareComputerAction` with kind `terminal.close` stops the shell and everything it started;
  the tab is removed only when the plan is approved.

All require the bot's **Shell commands** capability. Opening, writing and resizing are local-only;
a paired phone cannot send keystrokes. A phone closes a tab with the same prepared plan, so the
confirmation covers every destructive action.

The host answers Windows' cursor-position query itself and keeps it out of the client's output. A
network failure can leave the result of the last keystrokes unknown; Codync never retries input.

## Clients

Desktop's **Terminal** tab has tabs, live output, search, copy, reconnect, a send box, Ctrl+C and
close. **Snapshot first** makes `openTerminalTab` write the workspace snapshot before the shell
starts. `reconnectTerminalTab` is the reconnect: it replays the host's scrollback from byte 0, so a
dropped stream, a restarted host or a tab the client stopped polling leaves nothing missing, and the
copy button a person pressed always copies what the host still holds: desktop, the terminal UI and
both phones confirm a copy with a short **Copied** note and read the same cleaned text a search
returns. The terminal UI has the same list and keys: `n` new, `N` new after a snapshot, Enter attach,
`R` reconnect, `i` type, Esc leave typing, `c` copy, `r` read new output, `/` search, `x` close.
iPhone and Android list tabs, show live output, search, copy, reconnect and close with approval,
with a note that typing stays on the computer.
