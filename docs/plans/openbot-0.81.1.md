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

## Not portable (with reason)

- Joined servers and Signal/account service: synced agent lists, Signal restarts and cross-home
  handoffs, D1 replica reads and write cuts, access tokens, ingress tickets, session caches, host
  state objects, owner transfers, server-list traffic, remote credits, hosted server reachability.
- Chrome extension: hidden servers on startup, background tab clicks (triage-18142), connection screens.
- Web site / site router: worker cost and CPU cuts, page caching, XSS fix.
- OS packaging: Electron 45.3.4 for web terminals, macOS remote-desktop version check and dock jump.
- Apple Watch: live-activity notifications, background messaging, logo and color.
- Credits by Gmail inbox, hosted sign-in mailbox overflow, marketplace animated banner.
