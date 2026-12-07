# Chat commands (`/`)

The composer's `/` list fills in a command, its argument and its task before a message goes out. The host owns the
catalog and the check, so every client offers the same names and refuses the same input.

## The catalog

`slashCommands {botId}` answers `{commands}`: each with `name`, `title`, `detail`, `kind` (`builtin` or `skill`) and
`args` (`name`, `placeholder`, `required`, `values`). The host lists the built-ins and the skills the bot has on (a
group's: every member's), with each skill's task as its only argument.

| Command | Arguments | What it does |
| --- | --- | --- |
| `/replies` | an optional part of a reply's name | Opens saved replies (`docs/features/chat-messages.md#saved-replies`); picking one inserts its text, filled with its variables. |
| `/fast` | `on` or `off` | Turns the agent's Fast mode on or off (a group's: on each member that offers it). |
| `/template` | a prompt template of this project | Opens the project's prompt templates (`docs/features/prompt-templates.md`). |
| `/<skill>` | what to do with it | The agent is told to read the skill first (`market::expand_command`). |

A draft that is only a built-in command (`/fast`, `/replies`, `/template`) runs it instead of being sent. Typing a
space after a command lists the values its arguments offer (`/fast ` → `on`, `off`; `/template ` → this project's
templates) as chips; tapping one fills it and leaves a space.

## The check before sending

A message that starts with `/` is checked on the host first, `resolveSlashCommand {botId, text}`. It answers
`{command, argument, expanded?, templateId?}`; an unknown command, a missing required argument or a value outside the
list is refused with a sentence the client shows in its usual error place, and nothing is sent. A skill's `expanded`
is what the agent reads; `/template <name>` answers the template's id, so the client opens the picker on it rather than
sending `template` as a message. A draft that isn't a command (a path, `/home/user`) reaches the agent untouched.

The host's limits (an unknown command, too long a value) apply before the upload of any attachment, so a refused
command costs nothing.

## Clients

- **Desktop:** the `/` menu filters as the name is typed; the argument's values appear as chips above the box.
  Enter with a bare built-in command runs it; Enter elsewhere sends, after the host's check.
- **iPhone and Android:** the same list and argument chips above the box. A command's picker opens over the chat.
- **Terminal:** the `/` list filters as the name is typed (`Tab` or `↵` runs the command). `/template` opens the
  template picker; `/replies` the saved replies.

Additive: no `minApp` or `minHost` change. A host that predates these methods has no `slashCommands`, so its clients keep
their own built-in list and send `/skill …` as typed.
