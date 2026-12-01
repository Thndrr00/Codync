import type { Bot } from '@shared/models'
import type { BotStore } from '../../store/bot-store'
import { ModalHeader, SheetPage } from '../../components/Overlay'
import { useTr } from '../../lib/use-language'
import { WorkspaceFilesPanel } from './workspace/WorkspaceFilesPanel'

/** A bot's folder as the full file manager: preview, upload, download, rename/delete with approval and history. */
export function BotFilesSheet({ bot, store, onClose }: { bot: Bot; store: BotStore; onClose: () => void }) {
  const tr = useTr()
  return <SheetPage>
    <ModalHeader title={tr('Files')} subtitle={`${bot.name} · ${tr('Inside this bot\'s folder')}`} onClose={onClose} closeTitle={tr('Close')} />
    <WorkspaceFilesPanel botId={bot.id} store={store} />
  </SheetPage>
}
