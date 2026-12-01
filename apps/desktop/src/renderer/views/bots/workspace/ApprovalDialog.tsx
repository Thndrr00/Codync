import { useTr } from '../../../lib/use-language'
import { Dialog } from '../../../components/Overlay'
import { approvalDetail, isDestructive, type WorkspaceApproval } from '../../../store/workspace-tools'

/** The one confirmation every destructive workspace action goes through. */
export function ApprovalDialog({ pending, busy, onApprove, onCancel }: {
  pending: WorkspaceApproval | null
  busy: boolean
  onApprove: () => void
  onCancel: () => void
}) {
  const tr = useTr()
  return (
    <Dialog
      open={pending !== null}
      title={pending ? tr(pending.summary) : tr('Approve this change?')}
      message={pending ? approvalDetail(pending.kind, pending.details) : null}
      actions={pending ? [{ title: tr('Approve'), destructive: isDestructive(pending.kind) || undefined, action: onApprove }] : []}
      onClose={() => { if (!busy) onCancel() }}
    />
  )
}
