# ComfyUI

ComfyUI is the graph editor Codync runs for image and video generation, the same way it runs n8n and
OpenDesign. The host starts it from the person's own checkout, on loopback, with the service switch,
port, models, queue, backups and updates in one place. Codync can also download and check a fresh
checkout for a computer that has none (see **First run** below); after that, the checkout, its Python
environment and its models stay the person's.

## Requirements

- A ComfyUI folder with `main.py` and the `comfy` package.
- Python 3.10 or newer: the checkout's `.venv` or `venv` when it has one, otherwise `python3` (or
  `python` / `py` on Windows) on the computer.
- Git, for the download path; a pinned archive needs none.

## First run

A computer with no ComfyUI checkout shows **Set up ComfyUI…** in **Settings → ComfyUI**. The wizard
follows the host's plan (`comfyBootstrap`), so a phone and the terminal describe the same download:

- **What it downloads.** The newest ComfyUI release: a shallow clone of its tag, whose `HEAD` must be
  the commit the release tag points at, or — when `COMFY_ARCHIVE_URL` and `COMFY_ARCHIVE_SHA256` pin
  one — an archive whose SHA-256 must match the download. Nothing is kept if the check fails.
- **Where.** `~/.codync/comfyui/ComfyUI` by default; the wizard lets the person choose another empty
  folder.
- **Python packages.** Off by default. Turning it on (or **Install Python packages** after the files
  are in place) creates the checkout's `.venv` and runs `pip install -r requirements.txt`, which
  downloads torch.
- Phases, so the card moves: `checking`, `cloning` or `downloading`, `verifying`, `unpacking`,
  `dependencies`, `done` (or `failed` with a sentence). `comfyBootstrapInstall {path?,
  installDependencies?}` runs it; `comfyBootstrapDependencies {}` adds the packages later;
  `comfyBootstrapReset {}` forgets a finished attempt. A checkout that is already chosen is replaced
  only when the person starts the wizard again.

`COMFY_RELEASE_API` (and `COMFY_TAG_API`) point a mirror, or a test, at another release list; both go
through the host's egress policy (public HTTPS only).

## Settings

**Settings → ComfyUI** holds it:

- **Run ComfyUI with this computer** starts it with the host and keeps it on across restarts. The
  dot and the sentence show `Stopped`, `Starting…`, `Running`, or the last error with the tail of
  ComfyUI's output.
- **Install folder** is the checkout. **Port** defaults to 8188 and must be 1024 or higher.
- **Models** lists the folders under `<install>/models` and how many model files each holds.
  Model files themselves are read-only to Codync; it never moves or deletes them.
- **Queue** shows what ComfyUI is generating now and what waits: the running and pending counts,
  plus the prompt ids. It reads ComfyUI's own `/queue`, so the numbers are the instance's.

Starting and stopping does not change the switch: **Stop** leaves the service on for the next host
start, while turning the switch off keeps it off.

## Backups and updates

ComfyUI's code and models are large, so a backup keeps only what belongs to the person: `user`
(workflows, settings and snapshots) and `extra_model_paths.yaml`. Zips live in
`~/.codync/comfyui-backups`; the newest five stay.

- **Back up now** stops a running instance for the moment it reads the folder, then starts it again.
- **Check for updates** fetches the checkout's git upstream and reports the current and upstream
  commits. Nothing is changed.
- **Update now** writes a backup, fast-forwards the checkout (`git pull --ff-only`) and restarts it.
  If git refuses, the backup stays and the checkout is unchanged.
- **Roll back** returns to the commit the last managed update replaced, with another backup first.

Folders that are not a git checkout say so; Codync leaves them alone.

## Every client

The desktop keeps all the actions. iPhone, Android and the terminal show the same service through
**Computer management → Services** (or the terminal's Services page): state, version, port and, for
ComfyUI, its live queue and whether a first-run setup is still needed (or why the last one stopped).
The local-without-account mode is unchanged: ComfyUI runs entirely on the computer, and no account is
needed to start it, read its queue or back it up.

Host tests cover the release/tag parsing, the archive's outer folder, path safety and the pin's
checksum; the download, clone and `pip` steps run against a real network and are not exercised by
the unit tests.
