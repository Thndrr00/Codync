# OpenBot 0.81.1 in Codync

Source: tag `v0.81.1` (11 bullets) and the 27 fragments on `origin/main@d57ba366c`, checked against
the 241 commits already on this branch.

## Portable additions

Two new host fixes and three UI fixes are integrated in this batch:

- `/compact` followed by a quiet turn shows only "Context compacted", not a no-answer error.
- A Gemini turn that used Codync's tools slowly is not reported as failed.
- A Mistral tool call silent for 30 minutes ends the turn and frees the queue; answer cards stay open.
- Channel send failures name the concrete reason (offline, archived, unconfirmed).
- The island meter shows the account with the most limit left when one provider has several accounts,
  not the one closest to running out (`best_accounts_by_provider`).
- Workflow instructions resolve qualified field names `{{step.field}}` at run time, matching the chip
  the editor already inserts when two steps give one field (inventory A.23).

## Client parity

- The channel send failure appears wherever a channel message is sent. The iPhone and Android apps
  use the host's error text directly and have no second-send button; their shared catalogs carry the
  three new reason strings, so the wording follows the chosen language.
- The pointer-following tooltip is not portable: Codync has no daily usage series to chart. OpenBot's
  chart reads one from the account service; an unwired chart component would only be dead code, so it
  is not shipped. Phones show the same current-window numbers in their own usage view.
- `best-account` lives in the desktop renderer because the island meter is a desktop surface. The
  phones show one account per provider and have no such constrained meter, so nothing is hidden.
  Phones still read the shared catalogs, so the three channel reason strings are translated there.
- The terminal UI shows text usage only, so it has no chart, tooltip or ring to update.
- The three new labels were added to all 11 shared catalogs; `catalogs.test.ts` confirms identical
  key sets.

## Not portable (with reason)

- Joined servers and Signal/account service: synced agent lists, Signal restarts and cross-home
  handoffs, D1 replica reads and write cuts, access tokens, ingress tickets, session caches, host
  state objects, owner transfers, server-list traffic, remote credits, hosted server reachability.
- Chrome extension: hidden servers on startup, background tab clicks (triage-18142), connection screens.
- Web site / site router: worker cost and CPU cuts, page caching, XSS fix.
- OS packaging: Electron 45.3.4 for web terminals, macOS remote-desktop version check and dock jump.
- Apple Watch: live-activity notifications, background messaging, logo and color.
- Credits by Gmail inbox, hosted sign-in mailbox overflow, marketplace animated banner.
