# OpenBot 0.81.2 → 0.81.3 in Codync

Source: tags `v0.81.2` and `v0.81.3`, plus the 67 `changelog.d` fragments on
`origin/main@17af3a593`, checked against the 257 commits already on this branch.

## State

Integrated in this branch, one logical commit per area: host turns and providers/MCP, the desktop
chat and marketplace/browser surfaces, the iPhone/Android/TUI roster and queue parity, plus the
usage pace toggle and the usage-balance classification. Every item below has a pure decision with a
test and a production call site, except where a layout-only change is named. Static checks: 333 Rust
files pass `rustfmt --check`, `tsc --noEmit` is clean, the desktop suite is 1179 tests with 0
failures (24 skipped), and all 11 catalogs parse. No build, Xcode, Gradle or end-to-end run was made,
so compile correctness is statically reviewed only.

Surfaces that do not exist in Codync were documented instead of faked: the OpenCode per-model image
warning, a saved-login/password card and its reset-fields card, the provider account rename field,
the Terminal side-panel pane with draggable tab groups, and Wear OS/Apple Watch messaging. The Live
Activity plan step is wired only where that surface exists.

## Portable work (this batch)

### Host — agent turns
- A long complete answer is recognized from its start and end, so it no longer continues by itself
  or says the agent stopped before the request was done (`triage-17655`).
- A short reply style changes wording only; it never reduces the work (`v0.81.3`).
- The agent chooses small details and says what it chose (`v0.81.3`).
- Steps done, then no answer: the host continues automatically while work remains; the notice shows
  only when it does not (`mobile-triage-18675`).
- An automatic continuation that only writes text, uses no tools and names no next step stops after
  that message and leaves the Keep working state (`triage-17534`).
- A teammate update that needs no reply no longer produces the no-answer notice (`triage-17362`).
- A failed-subagent alert survives a turn ending at the same moment (`v0.81.3`).
- A re-sent Claude message does not duplicate the answer after a restart (`triage-17984`).

### Host — providers, MCP and runtime
- Grok uses its saved sign-in over `XAI_API_KEY` (`mobile-triage-18687`).
- Gemini rechecks its saved Google sign-in shortly after opening offline (`triage-18655`).
- A Claude chat gets a dropped MCP app's tools back on the next message (`triage-18683`).
- Routine/workflow runs wait about 30 s for a slow MCP app instead of losing its tools (`triage-16316`).
- Hermes names an unusable model and moves to the backup (`triage-18647`).
- Codex live voice has plain messages for a 404 and an unknown failure (`triage-17951`, `triage-17452`).
- Small runtime downloads retry twice and then name the connection (`triage-18394`).
- Saving a custom provider stops the stale OpenCode process and starts it again (`triage-16776`).
- A ChatGPT workspace Codex cannot use asks for a different account (`triage-16817`).
- Devin's new download folder is accepted (`triage-16857`).
- Slack events up to 512 KiB are accepted (`t3-slack-events-over-64k`).

### Desktop — chat
- Thread card height is bounded and scrolls (`scrollable-thread-list`).
- Scroll position survives new messages while the pointer is on a page (`triage-17512`).
- An unshowable old-message jump happens once (`triage-18201`).
- Chat images retry, then show unavailable after about 15 s (`triage-18302`).
- A reply sits below the message it answers and the Thinking row is gone (`v0.81.2`).
- A thread waiting for the person shows under Needs you and opens that thread (`triage-18405`).
- A small pointer move does not reorder the roster (`triage-18703`).
- Nested folder names do not cover the first chat (`triage-17992`).
- A message behind an unsent one says it waits (`triage-17727`).
- `guide.md#install` links open the file at its part (`triage-17884`).
- Browser content recognizes F1–F24, Insert and the modifiers (`v0.81.2`).
- Renaming an account keeps the typed name (`v0.81.2`).
- Menus and popovers stay solid on CPU drawing (`v0.81.2`).
- Usage pace lines are hidden by default, with a per-provider eye toggle kept on this computer
  (`t3-usage-lines-hover-toggles`).

### Desktop — Marketplace, MCP and browser
- Test connection shows Sign-in app needed and its form (`triage-17363`).
- A disabled custom MCP server appears under Your apps with an Off tag (`triage-17427`).
- The WhatsApp Add group button stays visible with long names (`triage-17973`).
- A text-only OpenCode model warns about an attached image and offers Turn on images
  (`triage-18628`).
- The password card says why a saved login was not used (`triage-16750`).
- The browser card says fields can be empty again after an unfinished fill
  (`mobile-triage-18702`).
- Closing the last tab does not open a Google tab (`triage-16888`).
- The pooled-account Use accounts choice stays selected (`triage-18351`).

### Phones and terminal
- A waiting thread shows under Needs you and opens the thread (`triage-18405`).
- Replies sit below their message; Thinking is removed (`v0.81.2`).
- The unsent-waiting label is shared by both phones and the TUI (`triage-17727`).
- Nested folder names do not cover the first chat (`triage-17992`).
- On-device dictation transcribes once at the end of the turn (`triage-16938`).
- The iOS Live Activity shows the plan step when that surface exists (`mobile-triage-18652`).

## Not portable (with reason)

- Joined servers, Signal homes, account service, access tokens, D1 replica reads and write cuts,
  ingress tickets, host state objects, owner transfers, server-list traffic, credits and billing.
- Chrome extension and web client surfaces.
- OS packaging and VM-specific work: macOS Space pull-back, Hyprland/Wayland island rules, macOS
  window-less update, SwiftShader, Linux socket-number install paths.
- Performance-only internals: Windows freeze reductions, SQLite size/index/retention work, APNs
  token reuse, Signal connection scale, chat scroll CPU, WASM/worker caching.
- Hosted security items: crypto wallet relay, upload signatures/CSP, session idle expiry, sign-in
  code letters/digits, email inbox free-credit rules.
- Surfaces Codync does not have: Wear OS, Apple Watch messaging, iPhone Live Activity notifications,
  remote-desktop session cleanup, Terminal side-panel pane with draggable tab groups (no terminal
  surface exists in this host today).
