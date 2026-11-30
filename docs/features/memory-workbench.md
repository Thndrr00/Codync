# Memory tools

Memory → **Memory tools** is available on desktop (macOS, Linux and Windows), iPhone and Android. In the terminal, open Memory (`M`) and press `w`.

The host owns the graph, validation and action forms. `memoryWorkbench {botId}` returns sections (`id`, `title`, `detail`, `items`, `actions`). Each item contains text, linked node IDs and available actions. Each action includes its ID, label, immutable string arguments, editable fields (key, label, value, multiline, options) and confirmation text. Clients submit `memoryWorkbenchAction {botId, action, args, confirmed}` and receive the refreshed sections. Unknown methods on older hosts are displayed as errors; no compatibility floor changes.

## Graph and editor

Every recorded MEMORY.md or note in the bot's enabled layers is a node, including forgotten notes. Local inline Markdown links resolve relative to their source note; external URLs and paths outside the memory layer never become edges. Follow an edge to navigate to its destination. The desktop uses a node sidebar; phones use a compact chooser; terminal actions include linked notes.

Create or edit the complete note, including its description frontmatter. The host applies the existing memory checks and limits. Save, forget, merge and restore compare the loaded SHA-256 hash with disk. Stale edits fail with a reload instruction and keep the client draft. Forget, merge and restore require a separate confirmation. Merge combines two notes in the same layer, excludes MEMORY.md and keeps both histories. The two versions commit in one database transaction; caught filesystem/database failures restore both files. As with existing file writes, a power failure between disk and journal is reconciled by the next scan; this is not a crash-atomic filesystem transaction.

History shows version, Unix milliseconds, author and action. Versions are retained for 30 days under the existing pruning policy. A forgotten note can be restored from an earlier version; it is not permanently erased until retention expires.

Terminal: arrows change section/node, PageUp/PageDown scroll the contents, `a` opens actions/links, Enter opens a form, Tab changes fields, left/right select an option, Ctrl+S applies, and `y` confirms. Paste works in text fields. Escape cancels the form.

## Validation

Regression tests cover local graph edges, stale hashes, confirmed forgetting, restore and two-note merge history. Client model tests cover preserving the base hash and draft fields. These tests, builds and app E2E have **not run**: this task explicitly prohibits compiling, executing tests or launching apps. Review and rustfmt are the permitted checks. Current release 2.54.0 is already ahead of the latest tag v2.53.0; no second version bump is needed.
