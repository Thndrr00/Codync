import CodyncKit
import SwiftUI

/// The Computer page of a bot's details: workspace files, snapshots, git, terminals and health.
struct ComputerToolsView: View {
    let botId: String
    @Environment(BotStore.self) private var store
    @State private var model: ComputerToolsStore?
    @State private var tab = "files"

    var body: some View {
        VStack(alignment: .leading, spacing: 16) {
            if let model {
                SegmentedChoice(selection: $tab, options: [
                    ("files", "Files"), ("snapshots", "Snapshots"), ("git", "Git"), ("terminal", "Terminal"), ("health", "Health"),
                ])
                if let summary = model.summary, !summary.enabled || !summary.permissions.files {
                    Text("Enable computer access and Workspace files in the bot's Details page on this computer.")
                        .font(.caption).foregroundStyle(Palette.secondary)
                }
                Group {
                    switch tab {
                    case "snapshots": ComputerSnapshotsView(model: model)
                    case "git": ComputerGitView(model: model)
                    case "terminal": ComputerTerminalView(model: model)
                    case "health": ComputerHealthView(model: model)
                    default: ComputerFilesView(model: model)
                    }
                }
                if let error = model.error {
                    Text(error).font(.caption).foregroundStyle(Palette.danger).textSelection(.enabled)
                }
                if let notice = model.notice {
                    Text(notice).font(.caption).foregroundStyle(Palette.secondary)
                }
            } else {
                WaitingRow("Loading the computer…")
            }
        }
        .task(id: botId) {
            if model?.botId != botId {
                let created = ComputerToolsStore(botId: botId, store: store)
                model = created
                await created.loadSummary()
            }
        }
        .codyncDialog(model?.pending?.summary ?? L10n.tr("Approve this change?"),
                      isPresented: Binding(get: { model?.pending != nil }, set: { if !$0 { model?.cancelApproval() } }),
                      message: model?.pending.map(approvalDetail),
                      actions: { [
                        DialogAction(L10n.tr("Approve"), destructive: true) {
                            if let model { Task { await model.resolve(approve: true) } }
                        }
                      ] })
        .codyncSheet(item: Binding(get: { model?.export }, set: { value in
            if value == nil, let url = model?.export?.url {
                try? FileManager.default.removeItem(at: url.deletingLastPathComponent())
            }
            model?.export = value
        })) { item in
            FileExportSheet(url: item.url) {
                try? FileManager.default.removeItem(at: item.url.deletingLastPathComponent())
                model?.export = nil
            }
        }
    }
}

func approvalDetail(_ approval: WorkspaceApproval) -> String {
    approval.kind == "snapshot.cleanup"
        || approval.kind.hasPrefix("file.")
        || approval.kind == "snapshot.restore"
        || approval.kind == "snapshot.delete"
        || approval.kind == "cleanup"
        || approval.kind.hasPrefix("git.")
        || approval.kind == "terminal.close"
        ? L10n.tr("Review the summary, then approve. Nothing has changed yet.")
        : L10n.tr("Nothing has changed yet.")
}

func computerByteCount(_ bytes: Int64) -> String {
    ByteCountFormatter.string(fromByteCount: bytes, countStyle: .file)
}

func computerWhen(_ at: Int64, milliseconds: Bool = true) -> String {
    let seconds = milliseconds ? Double(at) / 1000 : Double(at)
    return Date(timeIntervalSince1970: seconds).formatted(date: .abbreviated, time: .shortened)
}

/// A quiet row used while a computer page loads.
struct WaitingRow: View {
    let text: String
    init(_ text: String) { self.text = text }
    var body: some View {
        Text(L10n.tr(text)).font(.body).foregroundStyle(Palette.secondary)
    }
}
