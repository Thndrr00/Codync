# Prompt templates per project

A prompt template is a saved prompt with `{{variables}}`, kept with the project it belongs to: a bot's workspace
folder. Every bot working in that folder shares its templates, the same on every device of the computer.

## Storage and shape

`promptTemplates {botId}` answers `{project, templates}`: the bot's workspace folder and its templates, each with
`id`, `name`, `description`, `text`, `variables` (`name`, `description`, `required`) and `missing` (the variables its
text names that the host or the person still fills). Templates live in this computer's kv store
(`prompt.templates.v1`), so they travel with the project on this computer only, like saved replies.

`savePromptTemplate {botId, id?, name, text, description?}` creates or updates one. The `{{variables}}` the text names
become its required variables (the ones the host fills — `{{bot}}`, `{{computer}}`, `{{date}}`, `{{time}}`,
`{{datetime}}` — are not asked for); a `variables` list may describe one or make it optional. `deletePromptTemplate
{botId, id}` removes one. Names contain 1–60 characters and are unique within a project, case-insensitively; a project
keeps at most 100 templates; a template's text is at most 16,000 characters and 12 variables. A group chat has no
workspace folder and keeps none.

## Filling and validation

`previewPromptTemplate {botId, id, values}` answers `{text, filled, missing, valid, variables}`. The host fills the
ones it knows first (exactly like a saved reply), then the person's `values`; `missing` names the required variables
still empty and `valid` is whether the text may be sent. Only a valid preview reaches the composer, so a prompt never
leaves with a `{{goal}}` still in it.

`/template <name>` opens the project's picker on that template (`resolveSlashCommand`); `/template` opens the list.

## Clients

- **Desktop:** the project prompts sheet lists the templates, fills one with a form and shows its preview as it is
  typed; Save and Delete are beside the list.
- **iPhone and Android:** the same sheet, with the fill form and preview.
- **Terminal:** `/template` lists them; `↵` opens the fill form, `Ctrl-P` previews, `↵` inserts a valid text.

Additive: no `minApp` or `minHost` change. An older host has no `promptTemplates`, so the picker reports it as
unavailable and the composer keeps working.
