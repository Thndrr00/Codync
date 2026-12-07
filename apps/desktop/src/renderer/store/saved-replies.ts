import { Observable } from '../lib/observable'
import type { BotStore } from './bot-store'

export interface SavedReply { id: string; botId: string | null; name: string; text: string }
export class SavedReplies extends Observable {
  replies: SavedReply[] = []
  busy = false
  error: string | null = null
  constructor(private store: BotStore, private botId: string) { super() }
  async request(method = 'savedReplies', body: Record<string, unknown> = {}): Promise<boolean> {
    if (this.busy) return false
    this.busy = true; this.error = null; this.changed()
    try {
      const result = await (await this.store.ready()).call<{ replies: SavedReply[] }>(method, { ...body, botId: this.botId })
      this.replies = result.replies
      return true
    } catch (error) {
      this.error = `Saved replies unavailable: ${error instanceof Error ? error.message : error}`
      return false
    } finally { this.busy = false; this.changed() }
  }

  /** `text` with its saved-reply variables filled for this chat (`expandSavedReply`); the text as saved if the host
   *  can't fill it. */
  async expand(text: string): Promise<string> {
    try {
      const answer = await (await this.store.ready()).call<{ text: string }>('expandSavedReply', { botId: this.botId, text })
      return answer.text
    } catch {
      return text
    }
  }
}
