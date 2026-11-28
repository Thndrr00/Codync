import { Text } from '../../components/Text'
import { channel_send_error, channel_send_error_kind } from '../../lib/channel-send-error'
import { useTr } from '../../lib/use-language'

/**
 * Why a channel message could not be posted now. The host is the one that sends; this only turns
 * its failure into a reason the person can act on. An unconfirmed post gets no second-send button:
 * the server may already have put it in the chat, so sending again would duplicate it.
 */
export function ChannelSendFailure({ error }: { error: string | null }) {
  const tr = useTr()
  const kind = error ? channel_send_error_kind(error) : null
  if (!error) return null
  return (
    <Text size="caption" role="alert" tone="danger">
      {kind ? tr(channel_send_error(kind)) : error}
    </Text>
  )
}
