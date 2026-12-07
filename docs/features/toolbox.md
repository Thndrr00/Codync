# Local tools: the open catalog

The document "Qué cabe dentro de Codync" lists, area by area, the open and source-available programs
that fit inside Codync and what each one costs. This feature turns that catalog into something the
host knows: every entry, its license, how it enters, the document's verdict, and — for the entries that
are a program — whether this computer has it and how to run it.

A bot gets five tools: `list_tools`, to see what is installed and what it does, `run_tool`, to run
one with arguments, `start_tool`/`stop_tool` for the engines the host knows how to run, and
`dashboard_url` for where a running one answers. A person gets `codync-host tools`.

Nothing is packaged yet. A tool runs only where the user installed it, found on `PATH` or in the
`tools` folder beside the host; the modes that need a port, a crate or a service stay listed but not
runnable. Code: `host/src/toolbox/`.

## How a piece enters

The catalog says how a piece enters, and that decides what the host can do with it.

| Mode | How it enters | Runnable here |
|---|---|---|
| `Binario` | The host launches the program and reads what it prints: no port, no daemon | Yes |
| `Proceso` | A program that stays resident, or one driven by its own window | Yes when the entry names a command (Podman, QEMU, espanso); a windowed app isn't |
| `Librería` | A crate linked into the host | No: it needs code, not a call |
| `Motor` | A process with a port, under its own runner | Yes when its entry names a port: the host starts it, keeps its data in Codync's folder, waits for the port and stops its whole tree. Otherwise no, but `list_tools` still says whether it is installed |
| `Solo URL` | A service the user already runs | No: it is reached by URL, not launched |

Only a `Binario` or a `Proceso` with a command runs: `runnable` in the catalog is "it is one of those and
Codync knows the name it is called by". An `engine` names its program too, so it is *detectable* even though starting
it is the runner's job; a `Librería` or `Solo URL` entry names none.

The license never decides the mode, as the document says: a GPL process doesn't contaminate anything
and a restrictive binary is packaged the same. Copyleft only matters when code is linked into the host,
which is why the `Librería` entries are the ones to check before linking.

## What a bot sees

On the existing `chat` helper (`host/src/toolbox/mod.rs`, `tools()`): a separate MCP server would add a
process to every session.

| Tool | What it does |
|---|---|
| `list_tools {area?, query?, installed?, limit?}` | The catalog by area with each tool's mode, the document's verdict, one line on what it brings and the release's own priority. `installed` defaults to true: only programs on this computer — a `Binario` it can run, or a `Motor` it can't start yet but can see — and the first call looks for all of them once. `installed: false` shows the whole menu, with what each entry would add. |
| `run_tool {tool, args?, folder?, stdin?, timeoutSeconds?}` | Runs one installed program with exactly those arguments in the bot's project (or `folder`, relative to it) and answers with its exit code, stdout, stderr and how long it took. |
| `start_tool {tool}` | Starts an engine whose entry names a port (Ollama, Qdrant, Meilisearch, Node-RED, VictoriaMetrics, Syncthing, MinIO, ntfy, Mailpit) and waits until it answers, up to 45 s. Under Ask it waits on a card first. |
| `stop_tool {tool}` | Stops one this host started, with everything it started. |
| `dashboard_url {tool}` | Where a running engine's dashboard answers, and where the person opens it (Settings, Tools); it refuses when the engine isn't running. |

A bot hears about them in one line of its instructions (`BRIEF`), next to dev servers: check the list
before saying a format, a medium or a document can't be handled.

In **Settings → Tools**, an engine that is up shows its own card at the top (**Running engines**, with
**Open**) and **Open** on its catalog row: its dashboard opens in a window of Codync, not the browser.
`toolboxList` carries `running`, `starting` and `url` for startable engines so the clients can offer it;
only this computer's loopback is accepted. `codync-host tools list --running` prints the same set with
each address.

The answer is capped at 64 KiB per stream for the model, and says when it cut; on the catalog side the
cap is 256 KiB per stream.

## Finding a program

`detect::Paths` looks, in this order, reading each folder once:

1. `$CODYNC_TOOLS`, when set: the folder a build ships tools in.
2. `tools` beside the host binary, or `Contents/Resources/tools` inside a macOS app.
3. `PATH`.
4. The places a GUI-launched app doesn't always get: `%LOCALAPPDATA%\Microsoft\WinGet\Links`,
   `%LOCALAPPDATA%\Programs`, Scoop's `shims`, Chocolatey's `bin`, and the program folders on Windows;
   `/opt/homebrew/bin` and `/usr/local/bin` on macOS; `/usr/local/bin`, `/snap/bin`, Nix's
   `/nix/var/nix/profiles/default/bin` and `/run/current-system/sw/bin`, and
   `/home/linuxbrew/.linuxbrew/bin` on Linux; `~/.local/bin` and `~/.cargo/bin` everywhere, and
   `~/.nix-profile/bin`, `~/.linuxbrew/bin`, `~/.guix-profile/bin` and `~/bin` on Linux.

On Windows a command is also tried with each `PATHEXT`. A name with a separator is taken as a path.

The first `list_tools` of a host run looks for every runnable entry once and keeps the answer, so the
next one is instant; `toolboxScan` (and `codync-host tools scan`) looks again, for a user who installed
something meanwhile, for every entry that names a program, engines included. A version is asked with `--version` (then `-version`, then `version`) when a tool
runs, and for everything installed when a scan asks for them (`versions: true`, what the CLI does); a
program that doesn't answer one is still found.

## Running one

`run::run` runs the resolved absolute path with `Command::args`, never a shell:

- Arguments are a list, so no pipes, globs, redirections or `&&`; at most 64, each at most 4 KiB and
  none with a NUL byte.
- The working folder defaults to the bot's project (a thread: its own folder) and must exist.
- Optional `stdin`, at most 1 MiB; it is closed after writing.
- A deadline, 120 s by default and 900 s at most; past it the program is killed and the answer says
  `timedOut`. Each stream keeps 256 KiB and says when it cut.
- The host's environment, never the agent's, which can hold its API keys — as dev servers do.
- On Windows the process starts with `CREATE_NO_WINDOW`, so no console flashes for every call.

## Approval and safety

- **Only a catalog program runs.** `run_tool` takes a tool id, name or command from the catalog, and
  resolves it to a path itself; there is no way to ask for an arbitrary command. That is the whole
  point of the catalog being data: the set of things a bot can launch is fixed and reviewable.
- **Under Ask, a run waits on an approval card** with the program, its arguments and its folder
  (`chat::manage::approve`, as a bot's other changes). Under Auto it runs.
- A run is a child of the host, in the host's tree, and is killed with it. It is not isolated: it runs
  as the user, with the user's files and network, exactly as the document's "binario invocado" mode
  says. A tool that needs isolation (a container, a VM) is a catalog entry of its own.
- `toolboxRun`, `toolboxStart` and `toolboxStop` are local-only (`api/devices.rs`): a paired phone
  can't launch or stop programs on the computer. `toolboxList` and the first `toolboxScan` are
  read-only, so the phone's Programs tab may ask for them.

## In the app

**Settings → Tools** lists the catalog area by area: each program's mode, the document's verdict, its
version when known and whether it is installed, with **Look again** and **Show all**. Each area's
heading counts what this computer has of it (`3/40`). A search field filters by area, name, id, note,
mode, license or verdict, and areas with nothing left drop out — searching `terminal` keeps the whole
Terminal area, even programs whose own line doesn't say it. The first visit looks for every program
once, which can take a couple of minutes on a full machine; **Look again** repeats it. It is
read-only: running a program and starting an engine happen through a bot's tools or
`codync-host tools`.

On iPhone and Android, the computer's **Extensions** page has a **Programs** tab with the same
catalog, the same search, **Show all** and **Look again**, and each area's count. It is read-only
there too; programs run on the computer, never on the phone. On the desktop, hovering a program's
version says where it is on this computer.

## The CLI

```console
codync-host tools                      # what is installed, by area
codync-host tools list --all           # the whole catalog, ✓ installed
codync-host tools list --area media --query png
codync-host tools scan                 # look again
codync-host tools run jq -- -r '.name' package.json
codync-host tools run ffmpeg -- -i in.mp4 -vf scale=1280:-2 out.mp4
codync-host tools start qdrant           # start an engine, wait for its port
codync-host tools stop qdrant            # stop it and everything it started
codync-host tools list --running         # the engines that are up, with their addresses
```

Everything after `--` goes to the program unchanged. The command exits with the program's own code, so
it composes in scripts.

## The API

| Method | Answer |
|---|---|
| `toolboxList` | The catalog with what is known of each tool here: `installed` (`true`, `false`, or `null` before it was looked for), `path`, `version`, and the release's `rank`; `probed` and `versions` say whether everything was looked for and every installed version asked. |
| `toolboxScan {versions?}` | Looks for every runnable entry again; with `versions: true` it also asks the version of what is installed. Answers as `toolboxList` does. |
| `toolboxRun {tool, args?, folder?, stdin?, timeoutSeconds?}` | Runs it and answers with `code`, `stdout`, `stderr`, `truncated`, `timedOut` and `ms`. No approval card: it is this computer's own app or the CLI. |
| `toolboxStart {tool}` | Starts an engine with a port and waits for it (up to 45 s); answers with `running`, `port`, `url` and `since`. No approval card: it is this computer's own app or the CLI. |
| `toolboxStop {tool}` | Stops it, with everything it started. |

## The catalog

`catalog.toml` holds the thirty areas in the document's order, with its own verdict word for every row
(`Sí`, `Primero`, `Si se pide`, `Solo URL`…). The one thing the data adds is the command each entry is
known by, which the document doesn't give.

The document's "orden por valor y esfuerzo" is `catalog::PRIORITY`: 72 entries in the order it ranks
them, first tanda to third, repeats counted once. `rank` is that place.

What the catalog says about the areas Codync already covers is part of the data too: `llama.cpp` and
`Ollama` are engines, and `Vaultwarden` and `Gitea` are the two services that "casi caben enteros".

Adding a tool is one `[[area.tool]]` entry in `catalog.toml`; nothing else changes.

## Starting an engine

An engine whose catalog entry names a `port` (and, when it needs them, its `run` arguments) is one
the host starts itself, beside dev servers and with the same process tree:

- Its data goes to `~/.codync/tools/<id>/`, which is also its working folder, so a database lives
  there and survives restarts. Its output goes to `~/.codync/tools/<id>.log`.
- The host waits up to 45 s for `127.0.0.1:<port>` to accept a connection. If the process ends first
  or the port never opens, the tree is killed and the error carries the end of the log.
- `stop_tool` (or `toolboxStop`, or `tools stop`) kills the whole tree, as an agent's stop does; the
  data stays for the next start. The host stops every engine it started when it shuts down.
- An engine with no `port` (llama.cpp, SearXNG, Caddy, Prometheus…) is looked for and listed, but
  not started: it needs a model, a config or a package the catalog doesn't describe yet.

Ten entries have their port today: `ollama`, `omniroute`, `qdrant`, `meilisearch`, `node-red`,
`victoriametrics`, `syncthing`, `minio`, `ntfy` and `mailpit`. Adding one is `port`, `run` and `health` in `catalog.toml`.

## What this does not do yet

- No `Motor` without a `port` starts: llama.cpp, SearXNG, Caddy and the rest need a model, a config or a
  package their entry doesn't describe yet. The ten with a port do start.
- No `Librería` is linked: `tantivy`, `sqlite-vec` and `tree-sitter` are the ones that would replace
  work the host does by hand.
- No packaging: a tool is used where the user installed it. Shipping any (the top of `PRIORITY`) is a
  `resources/tools` folder and a first-run check, not new code here.

## Tests

`host/src/toolbox/tests.rs` and the unit tests beside `detect.rs` and `run.rs`: the thirty areas are
numbered once and in order, ids are unique, no command names two tools (except ntfy and Apprise, which
the document puts in two areas), every `Binario` names a command, only binaries and
processes are runnable, the priority list names real tools once, a tool is found by id, name or command,
arguments must be strings and are capped, and output is cut on a character boundary.
