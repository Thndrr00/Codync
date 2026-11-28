/**
 * Why a channel message could not be posted. The host owns the send; the desktop only turns its
 * failure into a reason the person can act on. These are fixed strings so the wording can be
 * tested — and translated — without a host (OpenBot 0.81.1, t3-channel-action-error-details).
 */
export type ChannelSendErrorKind = 'offline' | 'archived' | 'unconfirmed'

export function channel_send_error(kind: ChannelSendErrorKind): string {
  switch (kind) {
    case 'offline': return 'Check your connection and try again.'
    case 'archived': return 'Restore the channel first.'
    case 'unconfirmed': return 'Check the chat before sending again.'
  }
}

/**
 * Host failure text → one of the kinds the app knows how to explain. An unconfirmed post is checked
 * first: the server may already have accepted it, so the UI must not offer a second send. Anything
 * else keeps its own text rather than being guessed at.
 */
export function channel_send_error_kind(message: string): ChannelSendErrorKind | null {
  const text = message.toLowerCase()
  if (/unconfirmed|not confirmed|accepted but/.test(text)) return 'unconfirmed'
  if (/archiv/.test(text)) return 'archived'
  if (/offline|connection|network|econn|fetch failed/.test(text)) return 'offline'
  return null
}
