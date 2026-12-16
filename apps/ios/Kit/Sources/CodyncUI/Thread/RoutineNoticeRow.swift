import CodyncKit
import SwiftUI

/// A routine's line in the chat, which opens the routine. A failed run that still offers a retry
/// can be tried again or ended there; the messages stay.
struct RoutineNoticeRow: View {
    let entry: Entry
    let open: () -> Void
    @Environment(BotStore.self) private var model

    /// EntryData has no `source` field: the host's scheduled-task marker is dropped while decoding. Run notices
    /// (started and result) carry a `runId`; other routine notices don't, so this keeps the same cancel action.
    private var failed: Bool { entry.data.style != nil && entry.data.runId != nil }

    var body: some View {
        HStack(spacing: 8) {
            Button(action: open) {
                Label(L10n.tr(entry.data.text ?? "Routine"), systemImage: "clock.arrow.circlepath")
                    .font(.footnote).foregroundStyle(Palette.secondary).padding(.vertical, 10)
            }
            .buttonStyle(.plain)
            if entry.data.retry == true {
                if model.answering[entry.id] != nil {
                    Spinner(size: 12)
                } else {
                    IconButton("Try again", systemImage: "arrow.clockwise") { model.retryRoutineRun(entry) }
                }
            }
            if failed && entry.data.cancelled != true {
                IconButton("Cancel task", systemImage: "xmark") { model.cancelRoutineRun(entry) }
            }
            if entry.data.cancelled == true {
                Text("Cancelled").font(.caption).foregroundStyle(Palette.tertiary)
            }
        }
    }
}
