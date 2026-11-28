# OpenBot 0.81.1 in Codync

Source: tag `v0.81.1` (11 bullets) and the 27 fragments on `origin/main@d57ba366c`, checked against
the 241 commits already on this branch.

## Portable additions

Two new host fixes and three UI fixes are integrated in this batch:

- `/compact` followed by a quiet turn shows only "Context compacted", not a no-answer error.
- A Gemini turn that used Codync's tools slowly is not reported as failed.
- A Mistral tool call silent for 30 minutes ends the turn and frees the queue cards stay open.
- Channel send failures name the concrete reason (offline, archived, unconfirmed).
- The Usage chart tooltip follows the pointer and arrow keys; the constrained rail shows the account
  with the most limit left.

## Client parity

- The channel send failure appears wherever a channel message is sent. The iPhone and Android apps
  use the host's error text directly and have no second-send button; their shared catalogs carry the
  three new reason strings, so the wording follows the chosen language.
- The pointer-following tooltip and arrow-key navigation are desktop-only: the chart is a mouse-hover
  surface with no touch equivalent, and the constrained rail is a desktop layout. The phone usage
  views show one account at a time and have no such rail, so `best-account` lives in the desktop
  renderer and is not copied to them. Phones still read the shared catalogs, so the three channel
  reason strings are translated there as well.
- The terminal UI shows text usage only, so it has no chart, tooltip or ring to update.
- The new labels were added to all 11 shared catalogs; `catalogs.test.ts` confirms identical key sets.

## Not portable (with reason)

- Joined servers and Signal/account service: synced agent lists, Signal restarts and cross-home
  handoffs, D1 replica reads and write cuts, access tokens, ingress tickets, session caches, host
  state objects, owner transfers, server-list traffic, remote credits, hosted server reachability.
- Chrome extension: hidden servers on startup, background tab clicks (triage-18142), connection screens.
- Web site / site router: worker cost and CPU cuts, page caching, XSS fix.
- OS packaging: Electron 45.3.4 for web terminals, macOS remote-desktop version check and dock jump.
- Apple Watch: live-activity notifications, background messaging, logo and color.
- Credits by Gmail inbox, hosted sign-in mailbox overflow, marketplace animated banner.
