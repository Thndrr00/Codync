# Computer health

The host reads the computer every 10 seconds (`sysinfo`): memory, CPU, the disk the host keeps its data on, and the memory
of every agent process Codync started (the host knows their pids). `hostHealth` returns the last reading; clients read it
again every 10 to 15 seconds.

## Policy

Memory in use against two levels the person can change (`setHealthThresholds`, default 70 % and 85 %):

| Level | What happens |
|---|---|
| below 70 % | normal |
| 70 % and up (warning) | each chat with a running agent gets one notice that memory is getting full |
| 85 % and up (limit) | no new turn starts: the message fails with "Not started: this computer's memory is N % full, above the 85 % limit…" (the turn is never launched, so a person can send it again once memory frees up); idle agents give their memory back at once (`Cmd::FreeMemory`, the idle release without waiting out its 30 minutes); busy bots are left alone |
| an agent's memory | an agent above 1.5 GB that uses at least twice the least of its last six samples is told in its chat; if that persists for four samples in a row it is stopped, with a notice |

A reading older than a minute says nothing about now, so a stalled sampler never blocks work. A level is announced when it
changes, not at every sample. To keep a reading that hovers at the limit from flipping every 10 seconds, the level falls
only 3 points below the threshold that raised it (critical until below 82 %, warning until below 67 %), and each chat has
**one** memory banner that is updated in place: a lower reading says it is easing, and coming back to normal turns the same
line into "back to normal". Older duplicate banners are coalesced when the host starts.

## Where it shows

| Client | Where |
|---|---|
| Desktop | Settings → Diagnostics → Computer health (numbers, agents, the two levels to edit); the **Health** tab of a bot's computer panel; a line in the notch island when memory is short |
| Android | the **Health** tab of a bot's Computer page: level, memory, CPU, disk, services, ports, large files and cleanup |
| Terminal | one amber word in the header when memory is short; the **Health** tab of the computer sheet |
| iPhone | the **Health** tab of a bot's Computer page: the same reading and cleanup list |

## Health panel and cleanup

`computerHealthPanel {botId}` adds the per-service and cleanup view used by the desktop **Health**
tab, iPhone and Android **Computer → Health**, and the terminal UI's Health tab. It contains:

- the existing reading, plus CPU and RSS for the host, n8n and OpenDesign (`pid` and `rss` when the
  service runs), and the screen helper's state;
- disk used by the workspace, n8n data, studio data, snapshots and shared files;
- the workspace's 25 largest files (at least 10 MiB, build output excluded);
- listening TCP ports and the owning process, from `netstat` on Windows and `lsof`/`ss`/`netstat`
  elsewhere; a computer without a readable tool says so rather than inventing ports;
- cleanup candidates: unfinished uploads older than a day, host temporary files older than a week,
  snapshots beyond the newest ten, and workspace files of at least 25 MiB.

`prepareComputerAction` with `cleanup {candidateIds}` recomputes the list and returns the exact
paths and sizes for review. On approval, `resolveComputerAction` recomputes it again, refuses a
candidate whose size changed, confines every path to the workspace or Codync's data folder, and
only removes files. `cleanup` needs **Workspace files**; reading the panel also needs it.

The hosts' protected-entry and capability rules still apply. A phone reads the candidate list but
cannot prepare or execute cleanup: `resolveComputerAction` refuses a `cleanup` plan from a paired
device, and the phone screens show the list without a Clean action. Effects completed before a
revoked capability cannot be undone.

## Not done

- "Ask before an expensive turn when little memory is free": there is no measure of what makes a turn expensive. The limit
  refuses outright and the person can ask again.
- No SSE event: screens read `hostHealth` periodically (a new event type would be undecodable to older clients).
