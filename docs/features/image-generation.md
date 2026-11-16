# Image generation

A bot can make a picture from a text prompt and share it in its chat as an image card. The host does
the work: `generate_image` asks an OpenAI-compatible `images/generations` endpoint that the person
connects in Settings, saves the picture in the bot's working directory, and shares it through the
same path as `send_file`. No client holds the key and no agent ever sees it.

## The tool

`host/src/chat/image.rs` defines `generate_image` with `{prompt, size?, model?}`:

- `prompt` is required and at most 4000 characters.
- `size` is optional and shaped like `1024x1024`; the provider decides whether it supports it.
- `model` is optional; by default the model saved in Settings is used.

The request asks for `b64_json`, so the picture normally arrives in the answer itself. A provider
that answers with an `https` address instead is followed, with the address checked like any other
remote URL. Anything over 10 MiB is refused, not cut. The file is written as
`image-<timestamp>.png` (never over another file) in the bot's working directory, then attached to
the chat. The tool's answer carries the path, byte size, width and height when the header allows
reading them, and `attached`; when sharing fails the picture is still saved and `attachmentError`
says why.

Every client shows the same result: an image card in the conversation, and the file in the bot's
Library. The terminal shows the attachment line and opens it like any other file.

## The provider

The endpoint and model live in the host's key-value store (`image.provider`); the key lives in the
credential vault (`image.provider.key`). Settings reads and writes them with two methods:

- `imageProvider {}` → `{configured, url, model}`, where `configured` means an endpoint and model
  are saved and a key is in the vault. The key itself never comes back, in any client.
- `setImageProvider {url?, model?, key?}` saves the endpoint and model, and the key when one is
  given. An omitted or empty value keeps what was saved, so changing the model never asks for the
  key again. An empty `key` keeps the saved one.

Defaults are `https://api.openai.com/v1` and `gpt-image-1`; Settings starts from them. `providerPresets {}`
lists the same starting points for the form (OpenAI, Atlas Cloud, Azure OpenAI, Google Gemini, Ollama,
LM Studio and vLLM) as `{presets: [{id, name, url, models, notes?}]}`. `testProvider {url, key?}` GETs
`{url}/models` for at most 8 seconds and answers `{ok, status, models?}`; it runs only on the
computer, since it carries the key being typed.

The address is checked before it is ever used with the key: an absolute `https` URL, or plain `http`
only on this computer (a local image server). Credentials, a query and a fragment are refused. A
model id is limited to 200 characters of letters, digits and `-._/:`. A key is at most 8 KiB with no
control characters.

The key is computer-only: `setImageProvider` with a `key` is refused for a paired phone, even with
control scope, and the phone's sheet shows whether a key is saved instead of a key field. The
endpoint and model may be changed from a phone; only the secret stays home.

## Sending the picture

The provider request goes out through `security::client` under the provider policy, so a public
endpoint is reachable normally while a loopback or LAN one is reachable only on the exact hosts the
person allowlisted, a redirect to another host is never followed, and a download the provider names
stays public-only. A refused request surfaces the provider's own message ("Incorrect API key
provided…") in the bot's answer and in the turn's failure, so the person knows what to fix. With no
provider saved the tool fails with one sentence that says to add one in Settings.

## In the apps

- **Desktop**: Settings → Image generation: endpoint, model, key (a secret field), Save, and whether
  it is configured. The other OpenDesign-related card, OpenDesign, is next to it.
- **iPhone and Android**: the computer's card in Computer management gets an Image generation row
  that opens a sheet with the endpoint, the model, and whether the key is saved. A host that doesn't
  know `imageProvider` shows a note to update it instead of the form.
- **Terminal**: the go-to palette's Image generation action opens the fields sheet; the key is drawn
  masked. The terminal talks to the host as the computer, so it can set the key.

## Limits

- One provider per computer; every bot on it uses the same endpoint and key.
- The endpoint must be OpenAI-compatible (`POST <url>/images/generations`).
- The picture is generated once; asking again is a new request and a new charge from the provider.
- No image editing, no reference image input, and no provider catalog: the model is typed in.
