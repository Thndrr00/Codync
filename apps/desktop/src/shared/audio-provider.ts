/** The audio provider Settings shows (`audioProvider`): an OpenAI-compatible speech endpoint. */

import { isBelow } from '@shared/compat'

export interface AudioProvider {
  /** The endpoint, model and voice are saved and a key is in this computer's vault. */
  configured: boolean
  url: string
  model: string
  voice: string
}

/** What the host uses until Settings saves another endpoint. */
export const DEFAULT_AUDIO_URL = 'https://api.openai.com/v1'

/** What the host asks for until Settings saves another model. */
export const DEFAULT_AUDIO_MODEL = 'gpt-4o-mini-tts'

/** The voice the host uses until Settings saves another one. */
export const DEFAULT_AUDIO_VOICE = 'alloy'

/** The first host with `audioProvider`; an older one has no method, so Settings leaves Audio out. */
export const AUDIO_HOST = '2.39.0'

export const hasAudioProvider = (hostVersion: string | undefined) => !!hostVersion && !isBelow(hostVersion, AUDIO_HOST)
