# Context and memory

How a bot keeps its instructions, context and long-term memory. Codync owns memory; the ACP harness owns the
conversation and compaction. The design, including what is still to come, is in
[bot memory and compaction](../design/bot-memory.md).

## Transcript, context and memory

| | Where | Owner | Lifetime |
|---|---|---|---|
| Transcript | SQLite `entries` | Codync | One persistent chat per bot; replies quote the message they answer |
| Model context | ACP session (`bots.session_id`) | The harness | Until a rollover (Fresh conversations), a host-side `newSession`, a failed resume, or an agent/command/folder change (the apps offer no New session); each [fallback agent](agent-fallback.md) keeps its own, parked while another answers |
| Long-term memory | Markdown files per layer (`MEMORY.md` and notes); versions and who wrote what in SQLite `memory_*` tables | Codync: the bots, through their tools or their own file tools, and dreaming | Forever, across sessions |

Codync never replays the transcript into a session. Each turn sends only the new message(s); the harness keeps
its own context and compacts it itself.

## Instruction snapshot (`host/src/chat/context.rs`)

- The bot's instructions are rendered once, in English and kept general: profile (name, description), how to
  message the user, where the user is (Codync's apps, not the engine's own CLI; one conversation that goes on, so no starting over),
  other conversations, workspace, skills, plus the memory section. How to use each tool
  lives with the tool (MCP server instructions, tool descriptions), not here. They're stored as a snapshot in `kv` under `context.<bot>`, keyed by **session + compaction
  epoch**, and don't change until one of those changes. This keeps the prompt byte-identical so the prompt
  cache stays warm.
- How the snapshot reaches the agent (`Instructions` in `agent/bot`):
  - **Claude** (`agentCapabilities._meta.claudeCode` present) receives it as a real system prompt:
    `_meta.systemPrompt.append` on `session/new` and `session/load`. It survives compaction.
  - **An agent advertising ACP `sessionCapabilities.systemPrompt`** receives it as `systemPrompt`
    (`append`) on `session/new`, `session/load` and `session/fork`, and keeps it across compaction.
  - **Every other harness** receives it in the first message of each session (`<bot-profile>…</bot-profile>`; repeated with each message until one carrying it succeeds, the snapshot's `unprompted`, kept across a host restart),
    and once more, marked as replacing the earlier one, on the first message after a compaction.
- **Compaction epoch:** Codync advertises `clientCapabilities.session.compaction`. Each completed
  `compaction_update` (deduplicated by `compactionId`) increments `context.epoch.<bot>`; for an agent that has
  never sent one, so does its `usage_update.used` falling below half of a previous value of at least 20k. The
  next turn re-renders the snapshot, and Claude's session is loaded again with the new system prompt. The adapter
  rebuilds its query and resumes the same conversation.
- **Profile edits mid-session** (name, description, skills, the lead role) are sent once as an `<agent_profile_update>` block
  appended to the next message. After that turn reaches the agent, the change is recorded in
  `snapshot.announced`. The next compaction folds it into the snapshot.

## Memory (`host/src/chat/memory/`, crate `host/crates/memory`)

Memory records the person, not the work; what a bot learns about a project goes in a note of its own. The
[design](../design/bot-memory.md#memory-is-files) explains why. Memory is Markdown files the bot keeps itself, like
Claude Code's own memory; the rules live in the `codync-mem` crate, and `chat/memory` runs them in the host.

- **Two layers, two kinds of file.** Each layer is a folder: "yours", shared by every bot that uses it, in
  `<data>/shared-memory/`, and one per bot in `<data>/bots/<id>/bot-memory/`. A bot in its own workspace uses
  "yours" by default and one in a project folder doesn't; the user switches it per bot (`sharedMemory`).
  - `MEMORY.md`: the short version, one short fact per line (at most 150 tokens a line), the way a project keeps
    its `CLAUDE.md` short and its `docs/` detailed. Caps count tokens (one per CJK character, one per four others):
    400 for "yours", 1,200 per bot. It may be empty. Dreaming keeps it within its cap (below).
  - Notes: the detail, one topic each, `lowercase-with-dashes.md` in up to three topic folders
    (`health/allergies.md`), starting with frontmatter whose `description:` says when to read it; at most 2,000
    tokens a note and 20 notes a layer, marked when passed, never cut. Links (a topic folder too: the host never
    reads or writes through one), hidden files and folders, and folders deeper than three are ignored.
- **The opening** holds each `MEMORY.md` the bot sees in full (over its cap: marked, never cut), then the index of
  its notes (path, description, tokens). It doesn't change for a memory change, so the prompt cache holds: every
  change (the bot's, another bot's in "yours", dreaming's, an edit on the computer) reaches each session of the
  bots that see it on its next message as a `<memory_update>` with the whole memory. The session whose own change
  it was isn't told. A ledger in `kv` keeps, per session, the revision its opening holds and the one it has heard;
  after a compaction the second falls back to the first, so whatever is newer is told again.
- **One way to write, for every harness.** The bot changes memory by editing the files:
  - The built-in `memory` MCP server is the same for every harness: `read_memory` (a file, or the list),
    `edit_memory` (`append` a line, `old`/`new`, the whole `content`, or `delete`), `search_memory` (lines of the
    files; a `MEMORY.md` line names the message it was learned from as `source`) and `search_history`.
  - Agents that take ACP `additionalDirectories` (Claude, Codex) get both folders on every session request and may
    use their own file tools instead. A tool call that changes a file there (an edit, delete or move, or one with
    diffs, naming the path) is noted with the turn it came in; a change no tool call named (a shell command) is
    still the bot's when it turns up during a turn of the bot that ran a tool able to write files (an edit,
    delete, move or command).
  - Memory writes go in at once whatever the bot's permission: memory isn't an action on the user's computer.
    Nothing about memory shows in the chat.
- **What a bot may change** (`codync_mem::files::admit`). What every change brings in passes the checks
  (`codync_mem::files::check_change`): no hidden characters, prompt-carrying links, planted instructions,
  passwords, keys, ID or card numbers, and the caps. Lines already there aren't checked again, and a file over its
  cap may still shrink. In a turn the user started in the bot's own chat (`Runtime.message`; a message the
  host wrote in the user's place doesn't count), the bot may change anything, and `MEMORY.md` may grow to twice
  its cap, so what the user asks to remember is never turned away for space. Otherwise (routines, rooms, other
  bots) it may only add lines, none the user had forgotten, and within the cap: a full `MEMORY.md` sends the bot
  to a note instead.
- **Forgetting.** When a change in the user's own turn takes a fact out of a layer (and no other file of the layer
  holds it), that fact and the message it was learned from are tombstoned (`codync_mem::store::bury`): no bot
  outside the user's turn and no dream writes it again or learns from that message. Written again in the user's
  own turn, it may come back. Earlier versions are kept 30 days (`files::prune`, once a day), so what was forgotten
  is gone from the history after that.
- **The scan** at the start and end of every turn, on the memory screen and before a tool call records each change
  as a version with its full content: mtime and size first, then SHA-256; a file younger than 2 s waits (the
  turn-end scan looks again once it settles). A bot's change that breaks a rule is put back, and the session that
  made it hears why at the start of its next message (`memory::put_back`). A change is the bot's when its tool call named the file,
  or when it turns up from the bot's prompt until the scan after its turn, and that turn ran a tool that can write
  files (`turns::begin_turn`; when several bots' turns could have made it, the strictest rules apply). Any other
  change (an editor, another program) is recorded as the computer's, unchecked; the opening withholds each of its
  lines that fails the checks. Host writes (`edit_memory`, dreaming, the moves below) are compare-and-swap on the
  content's hash, one at a time with the scans, through a temporary file renamed over it. Each fact of `MEMORY.md`
  keeps who wrote it, when, and the message it was learned from (`memory_facts`).
- **Dreaming** (`chat/memory/dream.rs`). After five idle minutes or eight user messages (sooner on a new session or
  compaction, and once a day for the time review, which rewrites a dated line whose date has passed, once), it
  reads the bot's chat since its bookmark on the bot's own harness (Claude: Haiku, no tools) and proposes lines to
  add to and take out of `MEMORY.md` and lines to append to notes. Each change must quote what the user typed:
  pasted text (the apps send `pasted`), fenced code, quoted lines and forwarded messages don't count, nor do bare
  acknowledgements. At most 10 changes and never more than a quarter of the lines taken out; it never takes out a
  line the user wrote, never writes one the user had forgotten (an add, a review's rewrite, a pointer below), and
  never rewrites a note.
  **Tidying:** when a `MEMORY.md` the bot sees is nine-tenths full (`codync_mem::dream::full`), a run moves its
  detail word for word into the notes of their topics (`moveOut`), a topic's lines together, the user's lines too,
  and leaves one line per topic that sums it up and points to its note, the way `CLAUDE.md` points into `docs/`
  (`Allergic to peanuts → health/allergies.md`): the run's `summary`, else the note's description, else its name,
  the first that passes `MEMORY.md`'s checks and fits; when none does, the topic gets no line and the index still
  lists the note, so a pointer never costs the run its other changes. A topic that already points to its note
  keeps that line unless the run sums it up anew and the user didn't write it; a pointing line never moves itself.
  A move keeps the line, so it doesn't count toward the quarter. It runs for this even with no new conversation,
  and again after each run that moved something, until there is room or a run moves nothing (`tidied` in `kv`
  holds, per layer, the hash of the `MEMORY.md` a run last saw nearly full). Runs of bots that see the shared
  layer take turns, so one run tidies it and the others find it tidied. It waits while the plan's usage is above 75%. It writes the files
  compare-and-swap; when one changed meanwhile, the rest waits for the next run. Every run is logged (the lines it
  added and took out, the notes it wrote).
- **Site-scoped hints** (OpenBot `browser.md`): a `MEMORY.md` line beginning `@site example.com ` carries a lower-case host and is a hint for that site and its subdomains. The pure `site_memory_match(site, host)` decision in `chat/memory/site.rs` requires a dot boundary, so `example.com` matches `shop.example.com` but not `notexample.com`. A browser snapshot adds up to five matching lines for the page's host and parent domains as `siteMemories`, once per host per turn, as data the agent reads beside the page. They live in the same Markdown files and store as every other fact — no second store, no new tool — and a page, file or tool result cannot create one: only the user's own request can. The bot's memory instructions say how to write them; see [browser tools](browser-tools.md#cookie-banners-bot-checks-and-site-memories).

### Learning from browsing (off by default)

The device pref `teach.learnFromBrowsing` (`chat/teach.rs`, host `kv`, off unless explicitly `true`, `1` or `on`) lets a finished browser teaching session add one such site fact from the person's own control press. The pure `site_fact(url, text)` decision in `chat/memory/site.rs` keeps only the lower-case host of an http(s) page and a whitespace-collapsed, bounded note from the step's own description; an empty, oversized or non-http address gives nothing. `learning_enabled(value)` is the pure pref decision, and `learn_from_browsing` / `set_learn_from_browsing` are the additive host `kv` helpers a client toggle can call. A secret, a field's value and a failed step are never learned. The fact goes into the bot's existing `MEMORY.md` through `memory::add_facts` (the same checked, de-duplicated path as an import) — there is no second memory store. See [browser tools](browser-tools.md#learning-from-my-browsing-opt-in).

- **The harness's own memory** is off for every bot and for background jobs (`agent/own_memory.rs`): Claude Code
  (`autoMemoryEnabled` and `autoDreamEnabled` false, `CLAUDE_CODE_DISABLE_AUTO_MEMORY`), Copilot (its memory tools
  excluded), CodeBuddy, WorkBuddy (the same switch as CodeBuddy), and Qwen Code (workspace settings, so only in a bot's own workspace: a project folder's
  files are the user's). Gemini CLI, Kilo Code, Kiro and Hermes Agent have no switch Codync can use. Project
  knowledge goes in the bot's own notes, and into the project's `CLAUDE.md` or `AGENTS.md` only when the user asks.
- **Keeping it on.** Where Codync has the switch, the memory screen's "This bot" section offers "<harness>'s own
  memory" (bot field `harnessMemory`, `null` without a switch), off by default, with an info button: the bot may
  remember things twice, the two memories can disagree, and forgetting something in Codync doesn't reach it.
  Changing it restarts the agent, which resumes its session where it can, and moves `memoryRev`. Kept on, the
  harness runs its memory as it sets it, and Claude Code's `MEMORY.md` shows read-only in a "Claude Code" section
  (empty until it saves something). An edit to another harness turns the switch off. Using the harness's memory
  instead of Codync's is planned: [harness memory](../plans/harness-memory.md).
- **Shared by every bot.** Gemini CLI (`~/.gemini/GEMINI.md`) and Hermes Agent (`~/.hermes/memories`) keep one
  memory for all their sessions that Codync can't turn off (`own_memory::shared`, bot field `harnessMemoryShared`).
  In place of the switch, "This bot" shows "<harness>'s own memory · Shared" with an info button (the host doesn't
  read whether the user turned it off in the harness's settings, so the row names no state): every bot on that
  harness reads and writes the same notes, and so does the harness outside Codync; forgetting in Codync doesn't reach
  them, Codync can't show them, and a harness setting, where there is one (Hermes Agent's `memory.*` flags; Gemini CLI has none), turns them off for every session at once.
  The terminal UI says it in the section's note. Kilo Code and Kiro aren't marked: how far their memory is shared
  isn't confirmed.
- **The apps** (iPhone, desktop, terminal) show "About you", "This bot", the dream log and Claude Code's notes,
  read-only: the user changes memory by telling the bot in the chat. Each layer shows its `MEMORY.md` facts with
  who wrote them (the `memory` method keeps the shape of the earlier entries: one per fact, `state` active), then
  its notes (the terminal: a Notes section) with description, size and date, marked past a cap; a note opens to
  read. The dream log shows added lines green and taken-out ones red, beside an info button (the terminal: a short
  paragraph above it) saying what dreaming does. The switches stay: "Use what your bots share" and the harness's
  own memory. They fetch with `memory` and `memoryFile`, and fetch again when the bot's `memoryRev` moves. The
  apps' edit methods of 2.18 to 2.20 are gone, so the host's `minApp` is 2.21.0
  ([floor history](../reference/compatibility.md#floor-history)).
- **Moving the old memory**, once, on the first start of a host that has it:
  - the memory entries of 2.18 to 2.20 (`codync_mem::legacy`): each layer's active entries go into its `MEMORY.md`
    as far as the cap allows (pinned first, then the newest), each with who wrote it and its source message; the
    rest, the archived ones and any too long for one line go into a note, `earlier.md`. Entries a newer one
    replaced, and facts the checks refuse (secrets, planted instructions, hidden characters), stay out. Old dream
    runs keep their lines. Then the entries' tables go.
  - each bot's Engram database (or the Markdown memory before it), the same way. Then the old files (deleted bots'
    too) and the Engram download go, and dreaming starts from that point in the chat.

## Messaging connection memories (`host/src/chat/memory/messaging.rs`)

Following OpenBot's messaging docs, a connected place keeps its own short facts, not a copy of its
transcript: at most **32 facts of at most 500 characters** per connection. A connection is the
linked WhatsApp number, a named Telegram bot, a Slack workspace or a Discord server; every
conversation on that connection sees the facts, and none of them go into the agent's own chat, its
routines, `MEMORY.md`, dreaming or the apps. The host keeps them in its existing `kv` store beside
channel notes, under `messaging.facts.<provider>.<connection>`; there is no second memory store.

- The built-in `memory` MCP server adds `messaging_list_places`, `messaging_remember` and
  `messaging_forget_memory`. A fact is trimmed, kept to one line, redacted like memory notes, and
  refused when it repeats one already there or when the connection is full (forget one first). Each
  answer lists the facts so the next call can name an index. The pure `messaging_fact(text,
  existing, cap)` decides all of that before any write.
- A tool call names a place from `messaging_list_places`, and only a connection bound to this bot
  accepts facts. The four channel ingress builders (WhatsApp, Telegram, Slack, Discord) prepend the
  connection's facts to the message they queue; a chat or routine message never gets that block.
- The same module owns the outgoing `messaging_post` tool: see
  [groups and replies](groups-and-replies.md#posting-to-a-connected-place).

## Compaction and rollover (`host/src/agent/bot/compaction.rs`, rules in `codync_mem::compaction`)

- **What the host records**, per session in `kv` (`compaction.<bot>.<session>`): context use and window size
  from `usage_update`, compactions, and when turns end. How long the provider keeps prompts cached is learned
  from turns that came after a pause (`cache.life.<bot>`); until then it is an hour for Claude on a subscription
  and five minutes otherwise. Each turn's cached read and write tokens are logged (`turn usage`).
- **Compacting ahead of time**, when the user's threshold asks for it (Early's rules here):
  - at the end of a turn past three quarters of the window or 200k tokens, whichever is less, in the bot's own
    session only (never rooms, routines or bot requests);
  - while idle, with a one-hour cache and **200K or more tokens** in use, five minutes before the cache expires —
    in the bot's chat, its task threads and its channel threads, never while a message waits for its turn
    (OpenBot 0.77.0). A context with nothing new since its last compaction is left alone.

  It runs as a hidden turn: dreaming first, then the opening rendered again (a Claude session reloads only when
  it changed), then `/compact <keep-list>` for Claude, or `/compact` for Codex, whose keep-list is its
  `CODEX_CONFIG` `compact_prompt`. **Pi** has no slash command, so it gets the same keep-list as a raw summary
  prompt; its "Nothing to compact" answer is a quiet success with no notice. Other harnesses compact on their own.
  The keep-list is also in the opening. A compaction queued behind another turn runs only if it is still due when
  its turn comes.
- **A compaction that fails** is retried for at most ten minutes: the chat says "Compaction failed,
  retrying." once, the conversation is left due, and a later turn or idle tick tries again. At the
  cap the failure is reported normally and the queued messages go on (OpenBot triage-15426; pure
  `compaction_retry` in `agent/bot/compaction.rs`).
- **The "Compact before the cache expires" switch** (OpenBot 0.77.0) is per bot in `kv`
  (`compact.beforeExpiry.<bot>`, on unless explicitly `false`; the desktop editor has the switch next to the
  compaction menu, and `compactBeforeExpiry` / `setCompactBeforeExpiry` are the host methods). Turned off, idle
  chats keep their full context; turn-end compaction and rollovers are unaffected. The provider's own one-hour
  prompt-cache setting (`provider.promptCache.<backend>`, `"oneHour"` or `"providerDefault"`, with
  `promptCacheLife` / `setPromptCacheLife` on the host API) now applies to Pi as well as Claude and wins over the
  life learned from a turn's cache reads; without it the learned or guessed life stays as before.
- **The user's threshold** (*Summarize long chats* in a Claude Code, Codex or Pi bot's settings, the bot's
  `compaction`): Auto (`"off"`, the default: no compaction or rollover from the host, the harness compacts on its
  own), Early (the rules above), Near the limit, or a size from 50k up to the window less 40k (the apps list 100k
  steps and take any other size typed, rounded to 10k). A size or Near the limit also keeps idle compaction and
  the cold rollover away until the context reaches it. The bot's JSON carries `compaction`
  (`null` for other agents, or a custom command until it turns out to run Claude's or Codex's adapter) and
  `compactionTokens` (`{min, max, step, presets}`, `null` until the agent has reported the window, kept in
  `context.window.<bot>`). The rules and the table are in the [design](../design/bot-memory.md#compaction).
- **Loop guard:** after three host compactions in a day, or one that left 60% of the trigger in use, or one
  fewer than five turns ago, the host rolls over instead of compacting again.
- **Rollover:** also due when a conversation over 100k went cold (its cache expired) or after eight hours away
  with three compactions behind it. A handoff card appears in the chat (`chat/handoff.rs`): the last summary,
  the user's last four messages and the last reply (each cut at 2,000 characters, so a pasted document doesn't fill
  the new conversation), the open plan, and a bookmark for `search_history`. The user can
  edit it (`editHandoff`) or keep the conversation (`keepConversation`); otherwise their next message there starts
  a new session that begins with it. A change of the threshold withdraws a card it no longer calls for (shown as
  kept, not counted as the user turning it down).
- **After every compaction** the host records a notice ("Earlier context was summarized to make room.", or
  "Context compacted before the prompt cache expired" for an idle one, its `compaction` field carrying Claude's
  summary, which the next handoff starts from). The apps don't show it: the same conversation goes on.
- **A quiet compaction is not an error** (OpenBot v0.81.1): when the agent answers a `/compact` with no text, the
  compaction line is the whole answer. The turn ends without a "no answer" notice on top of it (pure
  `compaction_no_answer` in `agent/bot/turn_rules.rs`, used when the no-answer decision is made and when the
  turn's failure notice is chosen in `finish_turn`).
- **In the apps** the chat explains only a fresh conversation, in one line, left-aligned like the bot's messages.
  The iPhone and desktop show the draft card with *Keep this conversation* and a pencil that opens the editor
  sheet; once sent it folds to "Started a fresh conversation with this summary.", which unfolds to what it
  carried, and once kept it leaves no line. In the terminal, pick the line (`v`, `j`/`k`), then `o` unfolds it,
  `e` edits and `K` keeps the chat. The user starts a new session from the bot's menu (terminal: `S`), not with a
  `/` command.

## Turns

- A message the user sends to a working agent joins its running turn by default (`steer`, see below). **Sending** (the
  computer's own setting, in the desktop's Settings › Sending and the phones' computer settings, the terminal's
  palette, on unless turned off) can queue it instead: it then waits above the composer and is folded into one next
  turn, joined by blank lines, and *Send now* still hands it over at once. Another message from elsewhere (a routine, a
  channel, another bot) always queues. *Send now* (`steer`) hands one to the agent at once: an agent with
  `_session/steering` (Claude, Codex, omp)
  takes it into the running turn of the user's own chat, and the message joins that turn (its `turn`, its reply,
  memory, a fallback's retry). The turn's end waits for the agent's answer, at most 15 seconds, so a late `injected`
  still counts as joined and the bot stays working until then. The steer's first text block tells a backend that writes
  no note of its own (Codex, Antigravity, OpenCode) that the message adds to the work in progress and does not cancel it
  — Claude and Grok write that themselves, and a slash command gets none (`host/src/agent/bot/steer.rs`, ported from
  `OpenBot` 0.69.0). Another agent's turn in the user's chat stops for it,
  and behind a routine, a room or another bot's request it goes first in line. A group's message and channel work keep
  their own turn either way. *Remove* (`unqueue`) takes a queued one back:
  never goes out, its files are deleted and the chat hides it (`removed`).
- Bot-to-bot requests and the replies to them occupy separate turns in the same queue (replies waiting together are one turn); user messages are only folded together up to the next request or reply. Neither feeds dreaming. A side question's bounded transcript comes from the lane the ask was made in: a thread question reads that thread, not the bot's main chat (OpenBot 0.76.0; pure `transcript_lane` in `chat/team/side_question.rs`). See [bot collaboration](bot-collaboration.md).
- A request turn (the recipient's) doesn't set the restart marker: its pending notices become interrupted errors instead of automatically replaying work. A reply turn is the sender's own chat turn and sets it, so it resumes like a user turn.
- Stop sends `session/cancel`; an agent still running 15 seconds later is stopped (it resumes its session on
  the next turn). `session/new`, `session/load`, `session/resume` and `session/fork` get three minutes before the agent is
  stopped. Connector or computer changes restart an agent that can resume sessions before its next turn; one
  that can't keeps its session, and its next new session gets them.
- `turn.inflight.<bot>` records when the running turn in the bot's chat started. If the host stops mid-turn (update, crash, restart), the next
  start resumes that session with a hidden "you were interrupted, don't repeat finished steps" prompt. If the
  session can't be resumed, or the turn started over an hour ago, it does nothing.

OpenBot's nightly turn rules (pure decisions in `host/src/agent/bot/turn_rules.rs`) tighten the lifecycle. A final
answer ends the working line at once even when a steered message is still waiting for its steering answer, so the next
message starts instead of waiting behind a stale timer. A turn that stopped everywhere but is still counted active is
marked interrupted and releases the queue. A long task (research, a delegation or a pipeline) ends the turn instead of
offering a continuation that would redo the work. While a downloaded update's restart waits for idle agents, an
ordinary open question is detached — its card stays open, a later answer arrives as a new message — while choice
cards, secret questions and routine-thread questions still wait. A completed turn with steps but no text says so and
keeps its work; one that did nothing hands the message to a backup model when the bot has one, and a turn that started
background work gets no notice. All of this runs on the same session and queue; none of it replays the transcript.

Following OpenBot 0.74.0, a finished turn in the bot's own chat that used tools and gave an answer gets one short
hidden prompt on the same session asking the model to compare the request with the work and answer and finish any
part still missing; the chain is capped at three checks per request and stops at once for a question, approval or
permission card or a Stop. The host also sends the activities "Thinking it through…" (until the first text or step),
"Waiting for background work…" with a Claude agent's elapsed wait, and "Searching its past chats…" while the history
tools run. A New chat opens an empty context window but keeps the chat in SQLite: `search_history` and `read_history`
read those earlier messages on demand when asked, never in every turn. A broad `search_history` still caps each hit at
1,500 characters, but an explicit `read_history` of a message or its bounded window of replies comes back in full, so
re-reading an earlier answer gives the whole code or text (OpenBot 0.73.0; pure `history_text` in `chat/memory/tools.rs`).

From OpenBot nightly: saved memories are presented as the user's **lasting preferences** (`agent/bot/memory_rules.rs`,
added to the composed prompt). A note naming a site stays a hint; only the user's own request can save a memory, so
a web page, file or tool result cannot. A Codex bot is also told to open a reference picture with `read_image`
before `image_gen` must copy it. The completion check is given the names and short results of the turn's tools,
marked as data (`agent/bot/self_check.rs`), so it does not send the agent back after a finished reminder or a saved
link; when a check does send it back, the prompt says the user already has the last answer and asks only for new
findings, or one short line when they confirm it. An older background job or teammate request no longer idles a
later turn (`agent/bot/idle_progress.rs`): only work the running turn started holds its continuation.

The check also reads the answer itself. A long answer keeps its start and its end, with the middle marked as left
out, so a complete long reply is not taken for a cut-off one and is not continued again (`answer_part`, OpenBot
triage-17655). A turn that did steps and then ended with no answer continues through the same bounded check instead
of showing the "check what it did" notice; the notice appears only when no check can run (`NoAnswer::ContinueCheck`,
mobile-triage-18675). An automatic continuation that only writes text, uses no tools and names no next step stops
after that message and leaves the "Keep working" state, so a pending status does not loop (`continuation_status_only`
and `names_next_step`, triage-17534). A teammate update that needs no answer ends quietly, without the no-answer
notice and without a backup run (`NoAnswerTurn.teammate_update`, triage-17362). A Claude answer the host had to send
again after a restart is kept once: the resumed turn drops only the identical new copy (`duplicate_after_resume`,
triage-17984). A short or Brief reply style changes only the wording, and the request's items and steps stay the
same (`agent/autonomy.rs`); a small detail such as a name, format or order is the agent's choice, said in the answer
instead of asked as a question (OpenBot v0.81.3).

Two more nightly turn rules (pure decisions in `agent/bot/plan_continuation.rs` and `team_rules.rs`). A short final
answer that only promises work — "I'll research the options now", "vou pesquisar isso agora" — in a turn that used
no tool gets the same bounded completion check, so the request does not end on the promise; a short closing
("Let me know if you need anything"), a refusal and a question still end it (triage-14327). A teammate result that
restart recovery gives again ends quietly when its empty turn has nothing new to add and the result had already
reached the provider before the restart — the requester took the earlier answer, so the turn no longer fails every
result with "no answer"; a result that was only starting keeps its retry and its error (triage-14330). The markers
that tell the two apart survive in `kv` (`agent/bot/results.rs`).

## Limits

- An agent without ACP `systemPrompt` gets the instructions as a user message, which models follow less firmly
  than system text.
- The harness writes every summary. Codync chooses when the bot's own chat compacts and what it asks the summary
  to keep, and re-applies the instructions afterwards; it can't make a harness keep anything.
- A session a harness has deleted (for example, one cleaned up after a month) can't be resumed. The bot
  starts fresh, but its memory remains.
- Memory search is a bounded substring scan, not semantic vectors. A query is split into terms; each term must
  really match a line. A Latin word or number counts when it is a whole word (spaces, punctuation or an edge on
  both sides) **or** when it touches Japanese, Chinese, Korean, Thai, Lao, Khmer or Myanmar text — so "LP" finds
  "制作LPを確認した" but not "HELPを読む", and "cat" not "concatを使う" (OpenBot nightly `triage-14438`).
  A voice call's transcript feeds dreaming from the call's line: what the user said counts as their own words
  (spoken, not typed), the voice's lines and what it relayed to the bot (`from: voice`) are context only
  ([voice call](voice-call.md#the-call-on-the-host)). Group rooms don't feed dreaming.
- `search_history` covers the bot's own chat, not group chats it took part in. It finds messages by words, or
  reads back from a message id (`from`, then each page's `next`); `search_memory` gives each `MEMORY.md` line's
  source message, so a bot can check where a memory came from.
- A bot told by something it read in the user's own turn (a web page, a file) can still change or take out
  memory; routines, rooms and other bots can't.

A reply stays in its chat's session, and its quote stays out of what memory takes as the user's words; see [groups and replies](groups-and-replies.md). Group and delegated requests don't feed dreaming.

## The OpenBot memory switch

Following OpenBot nightly `t3-session-memory-providers`, each bot has an "OpenBot memory" switch
(bot field `memory`, on unless it is explicitly `false`, so older configs need no migration). Turned
off, the memory opening is replaced by one short block that says the earlier saved-memory blocks are
no longer current (`chat/memory/switch.rs`), and the built-in memory tools refuse to run
(`search_memory`, `read_memory`, `edit_memory`, `remember_for_all_bots` and the belief tools;
`search_history` and `read_history` still read the transcript). The memory files stay on disk and a
memory app connected as an MCP server keeps working. Skill learning is a separate setting and is
unaffected: a bot with memory off still learns skills. The pure decisions and their tests live in
`host/src/chat/memory/switch.rs`; the field is stored in `host/src/store/model.rs`.

The pure `enabled()` decides whether the switch is on (only an explicit `false` turns it off), and
`tool_visible()` decides whether one tool may run: with the switch off only the built-in memory tools
are hidden, so chat history and a connected memory app's tools are the ones the agent still sees.
The built-in tool call path (`chat/memory/tools.rs`) asks that decision before it runs anything; no
second memory store is created.

**Mem0** is in Apps (`host/src/market/openbot/apps.json`), installable like the other hosted MCP
apps: browser sign-in, no key or local command. It lets an agent add, search, update and delete
memories in the signed-in account, and other AI tools connected to that account share them. Its MCP
tools reach the agent through the same connector and OAuth bridge as any other app; nothing about
memories is copied into Codync's own files. The bundled listing assumes Mem0's hosted MCP endpoint
is `https://api.mem0.ai/mcp` (noted in `host/src/market/openbot.rs`); change that one entry if Mem0
publishes a different URL. Turning a bot's OpenBot memory off is the way to have it use only Mem0:
its saved Codync memories stay on this computer, the built-in memory tools refuse, and skill
learning continues.
