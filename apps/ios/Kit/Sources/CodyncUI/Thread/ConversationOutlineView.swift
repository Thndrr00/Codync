import CodyncKit
import SwiftUI

/// The conversation's turn map: what each turn asked, its tools, artifacts, approvals, errors and time. A search
/// narrows the turns, and a row jumps to it in the chat (the list places the entry, not this sheet).
struct ConversationOutlineView: View {
    let botId: String
    var thread: String?
    @Environment(BotStore.self) private var store
    @Environment(\.dismissModal) private var dismiss    @State private var outline: ConversationOutline?
    @State private var error: String?
    @State private var filter: Filter = .all
    @State private var query = ""

    enum Filter: String, CaseIterable { case all, tools, artifacts, approvals, errors }

    var body: some View {
        VStack(spacing: 0) {
            ModalHeader("Conversation outline")
            CardForm {
                if let totals = outline?.totals {
                    HStack(spacing: 12) {
                        Text("\(totals.turns) turns").font(.caption).foregroundStyle(Palette.secondary)
                        Text(outlineDuration(totals.durationMs)).font(.caption).foregroundStyle(Palette.secondary)
                        Text("\(totals.tools) tools").font(.caption).foregroundStyle(Palette.secondary)
                        if totals.errors > 0 { Text("\(totals.errors) errors").font(.caption).foregroundStyle(Palette.danger) }
                    }
                }
                SearchField("Search turns, tools, artifacts and errors", text: $query)
                SegmentedChoice(selection: $filter, options: Filter.allCases.map { (id: $0, label: $0.rawValue.capitalized) })
                if let error { Text(error).font(.caption).foregroundStyle(Palette.danger) }
                if outline == nil && error == nil {
                    Spinner(size: 16).frame(maxWidth: .infinity).padding(24)
                } else if turns.isEmpty {
                    Text(query.trimmingCharacters(in: .whitespaces).isEmpty ? "No turns match this filter." : "No turns match this search.")
                        .font(.subheadline).foregroundStyle(Palette.secondary)
                } else {
                    CardSection {
                        ForEach(turns) { turn in row(turn) }
                    }
                }
            }
        }
        .background(Palette.background)
        .task {
            do {
                outline = try await store.withLink { try await $0.conversationOutline(botId: botId, threadId: thread) }
                error = nil
            } catch {
                self.error = error.localizedDescription
            }
        }
    }

    private var turns: [OutlineTurn] {
        (outline?.turns ?? []).filter { turn in
            matchesFilter(turn) && matchesQuery(turn)
        }
    }

    private func matchesFilter(_ turn: OutlineTurn) -> Bool {
        switch filter {
        case .all: true
        case .tools: !turn.tools.isEmpty
        case .artifacts: !turn.artifacts.isEmpty
        case .approvals: turn.approvals > 0
        case .errors: !turn.errors.isEmpty
        }
    }

    /// The same search the terminal and desktop use: the title, a tool, an artifact title or an error.
    private func matchesQuery(_ turn: OutlineTurn) -> Bool {
        let needle = query.trimmingCharacters(in: .whitespaces).lowercased()
        guard !needle.isEmpty else { return true }
        return OutlineSearch.matches(turn, needle: needle)
    }

    private func row(_ turn: OutlineTurn) -> some View {
        Button {
            store.entryOpen = turn.entryId
            dismiss()
        } label: {
            VStack(alignment: .leading, spacing: 4) {
                HStack(spacing: 8) {
                    Image(systemName: turn.status == .error ? "exclamationmark.triangle" : turn.status == .working ? "circle.dotted" : turn.status == .queued ? "clock" : "checkmark.circle")
                        .font(.caption)
                        .foregroundStyle(turn.status == .error ? Palette.danger : Palette.secondary)
                    Text(turn.title).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text).lineLimit(1)
                    Spacer()
                    Text(outlineDuration(turn.durationMs)).font(.caption2).foregroundStyle(Palette.tertiary)
                }
                let details: [String?] = [ "Turn \(turn.turn)",
                       turn.tools.isEmpty ? nil : "\(turn.tools.count) tools",
                       turn.artifacts.isEmpty ? nil : "\(turn.artifacts.count) artifacts",
                       turn.approvals > 0 ? "\(turn.approvals) approvals" : nil,
                       turn.pendingApprovals > 0 ? "waiting on you" : nil ]
                Text(details.compactMap { $0 }.joined(separator: " · "))
                    .font(.caption).foregroundStyle(Palette.secondary)
                ForEach(turn.errors.indices, id: \.self) { index in
                    Text(turn.errors[index]).font(.caption).foregroundStyle(Palette.danger)
                }
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            .contentShape(Rectangle())
            .padding(.vertical, 5)
        }
        .buttonStyle(.plain)
        .accessibilityHint("Jumps to this turn in the chat")
    }
}
