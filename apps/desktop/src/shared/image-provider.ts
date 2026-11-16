/** The image provider Settings shows (`imageProvider`): an OpenAI-compatible endpoint and its model. */

export interface ImageProvider {
  /** The endpoint and model are saved and a key is in this computer's vault. */
  configured: boolean
  url: string
  model: string
}

/** What the host uses until Settings saves another endpoint. */
export const DEFAULT_IMAGE_URL = 'https://api.openai.com/v1'

/** What the host asks for until Settings saves another model. */
export const DEFAULT_IMAGE_MODEL = 'gpt-image-1'
