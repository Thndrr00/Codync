# ComfyUI

ComfyUI is the graph editor Codync runs for image and video generation, the same way it runs n8n and
OpenDesign. The host starts it from the person's own checkout, on loopback, with the service switch,
port, models, queue, backups and updates in one place. Nothing is installed or downloaded by Codync:
the checkout, its Python environment and its models stay the person's.

## Requirements

- A ComfyUI folder with `main.py` and the `comfy` package.
- Python: the checkout's `.venv` or `venv` when it has one, otherwise `python3` (or `python` /
  `py` on Windows) on the computer.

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
ComfyUI, its live queue. The local-without-account mode is unchanged: ComfyUI runs entirely on the
computer, and no account is needed to start it, read its queue or back it up.
