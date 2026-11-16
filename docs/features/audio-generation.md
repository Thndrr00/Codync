# Audio generation

A bot can turn text into a spoken audio file and share it in its chat. The host does the work:
`generate_audio` asks an OpenAI-compatible `audio/speech` endpoint that the person connects in
Settings, saves the file in the bot's working directory, and shares it through the same path as
`send_file`. No client holds the key and no agent ever sees it.

This is generated speech, not a call: the existing voice-call pipeline stays as it is. Music
generation is not part of this tool.

## The tool

`host/src/chat/audio.rs` defines `generate_audio` with `{text, voice?, format?}`:

- `text` is required and at most 4000 characters.
- `voice` is optional; by default the voice saved in Settings is used (`alloy` until one is saved).
- `format` is optional: `mp3` (the default), `opus`, `aac`, `flac`, `wav` or `pcm`.

The request is `POST <url>/audio/speech` with `{model, input, voice, response_format}`. The answer
is the audio itself. Anything over 20 MB is refused, not cut. The file is written as
`audio-<timestamp>.<format>` (never over another file) in the bot's working directory, then
attached to the chat. The tool's answer carries the path, byte size, format, voice and `attached`;
when sharing fails the audio is still saved and `attachmentError` says why.

## The provider

The endpoint, model and voice live in the host's key-value store (`audio.provider`); the key lives
in the credential vault (`audio.provider.key`). Settings reads and writes them with two methods:

- `audioProvider {}` → `{configured, url, model, voice}`, where `configured` means a key is saved
  for the audio provider or for the image provider it falls back to. The key itself never comes
  back, in any client.
- `setAudioProvider {url?, model?, voice?, key?}` saves the fields, and the key when one is given.
  An omitted or empty value keeps what was saved, so changing the voice never asks for the key
  again.

Defaults are `https://api.openai.com/v1`, `gpt-4o-mini-tts` and `alloy`; Settings starts from them.

When no separate audio provider is set, the image provider's endpoint, model and key stand in for
each field the audio provider leaves empty. A computer that already has one OpenAI-compatible
provider configured can therefore speak without a second form; the audio fields override it one by
one. With neither provider configured the tool fails with one sentence that says to add one in
Settings.

The address is checked before it is ever used with the key: an absolute `https` URL, or plain
`http` only on this computer (a local audio server). Credentials, a query and a fragment are
refused. A model id is limited to 200 characters of letters, digits and `-._/:`; a voice id to 64
characters of letters, digits and `-_.`; a key is at most 8 KiB with no control characters.

The key is computer-only: `setAudioProvider` with a `key` is refused for a paired phone, even with
control scope. The endpoint, model and voice may be changed from a phone; only the secret stays
home.

## The request

The endpoint goes out under the provider policy (`security::policy`), like the image provider, so a
public endpoint is reachable normally while a loopback or LAN one is reachable only on the exact
hosts the person allowlisted. A refused request surfaces the provider's own message ("Incorrect API
key provided…") in the bot's answer and in the turn's failure, so the person knows what to fix.

## What is partial

- There is no Settings form in the apps yet: the methods and the tool are in the host, and the
  terminal, desktop, iPhone and Android forms still have to be added.
- No streaming playback, no voice cloning, no music, and no audio editing.
- One provider per computer; every bot on it uses the same endpoint, key and default voice.

## Limits

- The endpoint must be OpenAI-compatible (`POST <url>/audio/speech`).
- The audio is generated once; asking again is a new request and a new charge from the provider.
- The 20 MB cap is a refusal, not a truncation.
