# Memory tools

Memory → **Memory tools** is available on desktop (macOS, Linux and Windows), iPhone and Android. In the terminal, open Memory (`M`) and press `w`.

The host owns every section, validation and action form. `memoryWorkbench {botId}` returns sections (`id`, `title`, `detail`, `items`, `actions`). Each item contains text, linked node IDs and available actions. Each action includes its ID, label, immutable string arguments, editable fields (key, label, value, multiline, options) and confirmation text. Clients submit `memoryWorkbenchAction {botId, action, args, confirmed}` and receive the refreshed sections. Unknown methods on older hosts are displayed as errors; no compatibility floor changes.

Desktop shows a section picker, the selected section's nodes in a sidebar and the selected node beside it; graph history is folded, while the other sections show their details unfolded. iPhone and Android show one section and one node at a time, with **Contents and history** to unfold the long text, so the same data stays compact on a phone. The terminal shows one tab per section and scrolls the node text.

## Graph and editor

Every recorded MEMORY.md or note in the bot's enabled layers is a node, including forgotten notes. Local inline Markdown links resolve relative to their source note; external URLs and paths outside the memory layer never become edges. Follow an edge to navigate to its destination.

Create or edit the complete note, including its description frontmatter. The host applies the existing memory checks and limits. Save, forget, merge and restore compare the loaded SHA-256 hash with disk. Stale edits fail with a reload instruction and keep the client draft. Forget, merge and restore require a separate confirmation. Merge combines two notes in the same layer, excludes MEMORY.md and keeps both histories. The two versions commit in one database transaction; caught filesystem/database failures restore both files. As with existing file writes, a power failure between disk and journal is reconciled by the next scan; this is not a crash-atomic filesystem transaction.

History shows version, Unix milliseconds, author and action. Versions are retained for 30 days under the existing pruning policy. A forgotten note can be restored from an earlier version; it is not permanently erased until retention expires.

## Belief sources

**Belief sources** answers where each note came from and how sure the bot is. Each item reads:

- the oldest retained version that held the belief, with its date, and, for a bot's version, the person's message before it (`message id`, date and a short quote);
- the note's `type`, its `confidence` and the last `confirmed` date from its frontmatter;
- each line a later version removed, with that version's date, author and action (what replaced or contradicted it);
- the bot's "I learned …" notices about that note, marked undone when their Undo was used;
- the person's own decisions: confirmed, corrected, forgot or restored, when, the version each made and the reason they typed.

**Still true**, **Correct** and **Forget** write a new version through the same compare-and-swap as the graph. Forget needs a separate confirmation. A correction carries a required draft of the whole corrected note and an optional reason. Confirming, correcting and forgetting from the older **What I know** tab or the terminal beliefs sheet append to the same trail, so a change made there also leaves the reason and the version. A forgotten belief stays listed with its deletion date and last content until retention expires; bring it back from the graph.

The trail is a `kv` list per bot (`memory.provenance.<bot>`), capped at the newest 200 decisions and aged with the versions (30 days). The note's versions remain the source of truth for content; the trail adds why the person changed it and is never rewritten.

## Context

**Context** shows the instructions a new session opens with, block by block: profile, Codync environment, skills, design, personality, compaction rules, each MEMORY.md, the notes index, knowledge packs and pinned notes. Each block shows an estimated token weight, its share of the total, and its text. A block that is over a cap or had a line withheld says so and why. Pinned notes are cut at a line once their shared 4,000-token budget is spent.

The summary also lists known sessions and whether each still runs on the blocks above or will render them again at its next new session or compaction. The conversation, tool output and the engine's own prompt are added by the agent and are not counted.

**Leave out** withholds an optional block from what is sent: skills, design, personality, the notes index or knowledge packs. Profile, environment, compaction rules and MEMORY.md are always sent. **Pin a note** keeps one note in the instructions in full; up to eight may be pinned. A pinned note is checked and trimmed like memory, and is told to the bot as information, never as instructions. Choices are stored in `kv` (`memory.context.<bot>`) and apply the next time a session renders its instructions; a running session keeps its snapshot until its next new session or compaction, which the summary spells out.

## Benchmark

**Benchmark** runs a fixed, synthetic memory (one MEMORY.md and eight notes) and twelve questions, each with the notes that answer it. Nothing of the bot's own memory is read or changed. Three retrieval strategies are compared:

- **Line search**: lines holding the question's words (what `search_memory` does).
- **Note descriptions**: notes whose frontmatter `description` holds the words (what the notes index lets the bot choose).
- **Both**.

Each run records recall (answering notes found), precision (found notes that answer), estimated tokens read per question (MEMORY.md plus found notes), retrieval latency per question and the bot's opening size at the time. The section keeps the latest run of each strategy side by side, the questions each strategy missed, and the newest 30 runs as history under `memory.bench.<bot>`. A run never changes memory or the chat.

The benchmark measures the host's retrieval building blocks, not the model's answers: it is a fixed regression signal for a bot's memory strategy, not a model benchmark.

## Knowledge packs

**Knowledge packs** attach a folder or document as read-only knowledge. Each pack has a name, an absolute source path and a refresh policy: only when the person refreshes it, once a day, or whenever its files change before a search. The host copies the text into an index under the bot's data folder; the bot searches and reads the index with `search_knowledge` and `read_knowledge`, and cites every fact as `[pack/path:line]`. Codync never writes the source files, and the bot is told the packs are reference material, never instructions; an agent's own file tools can still edit files inside its workspace, as [knowledge packs](knowledge-packs.md#security-and-privacy) explains. Details, limits and what is left out are in [knowledge packs](knowledge-packs.md).

## Terminal

Arrows change section/node, PageUp/PageDown scroll the contents, `a` opens actions/links, Enter opens a form, Tab changes fields, left/right select an option, Ctrl+S applies, and `y` confirms. Paste works in text fields. Escape cancels the form.

## Validation

Regression tests cover local graph edges, stale hashes, confirmed forgetting, restore, two-note merge history, provenance lines and trail reasons, contradictory versions, context block weights and omission, inserting and unpinning a note, the fixed benchmark's scores and history, knowledge indexing, citations, change-triggered refresh, policy parsing and read-only sources. Client model tests cover preserving the base hash and draft fields for every client.

These tests, builds and app E2E have **not run**: this task explicitly prohibits compiling, executing tests or launching apps. Review and rustfmt are the permitted checks. Current release 2.54.0 is already ahead of the latest tag v2.53.0; no second version bump is needed.
