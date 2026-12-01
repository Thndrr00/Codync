import CodyncKit
import SwiftUI

/// One search across bots, messages, artifacts, files, routines and settings, merged from
/// every computer this account can see. A row runs the action the host attached to it.
public struct GlobalSearchView: View {
    let stores: [BotStore]
    let open: (BotStore, SearchAction) -> Void
    @Environment(\.dismissModal) private var dismiss
    @State private var query = ""
    @State private var results: [(BotStore, GlobalSearchResults)] = []
    @State private var loading = false

    public init(stores: [BotStore], open: @escaping (BotStore, SearchAction) -> Void) {
        self.stores = stores
        self.open = open
    }

    public var body: some View {
        VStack(spacing: 12) {
            ModalHeader("Search everything")
            SearchField(text: $query).padding(.horizontal, 16)
            if loading && results.isEmpty {
                Text("Searching…").foregroundStyle(Palette.secondary)
            } else if query.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty {
                Text("Search bots, messages, artifacts, files, routines and settings.")
                    .foregroundStyle(Palette.secondary)
                    .multilineTextAlignment(.center)
                    .padding(24)
                Spacer()
            } else if results.allSatisfy({ rows(for: $0.1).isEmpty }) {
                Text("Nothing matches").foregroundStyle(Palette.secondary)
                Spacer()
            } else {
                ScrollView {
                    LazyVStack(alignment: .leading, spacing: 18) {
                        ForEach(Array(results.enumerated()), id: \.offset) { _, pair in
                            let rows = rows(for: pair.1)
                            if !rows.isEmpty {
                                VStack(alignment: .leading, spacing: 6) {
                                    Text(pair.0.hostName).font(.caption).foregroundStyle(Palette.tertiary)
                                    ForEach(rows) { row in
                                        Button {
                                            open(pair.0, row.action)
                                            dismiss()
                                        } label: {
                                            HStack(spacing: 10) {
                                                Image(systemName: row.icon)
                                                    .frame(width: 24)
                                                    .foregroundStyle(Palette.secondary)
                                                VStack(alignment: .leading, spacing: 2) {
                                                    Text(row.title).font(.body).lineLimit(1)
                                                    if !row.subtitle.isEmpty {
                                                        Text(row.subtitle).font(.caption).foregroundStyle(Palette.secondary).lineLimit(1)
                                                    }
                                                }
                                                Spacer()
                                            }
                                            .padding(10)
                                            .background(Palette.surface, in: RoundedRectangle(cornerRadius: 12))
                                        }
                                        .buttonStyle(.plain)
                                    }
                                }
                                .padding(.horizontal, 16)
                            }
                        }
                    }
                    .padding(.vertical, 8)
                }
            }
        }
        .task(id: query) {
            let text = query.trimmingCharacters(in: .whitespacesAndNewlines)
            results = []
            guard !text.isEmpty else { loading = false; return }
            loading = true
            try? await Task.sleep(for: .milliseconds(300))
            guard !Task.isCancelled else { return }
            var found: [(BotStore, GlobalSearchResults)] = []
            for store in stores {
                if let result = await store.globalSearch(text) { found.append((store, result)) }
            }
            guard !Task.isCancelled else { return }
            results = found
            loading = false
        }
    }

    private struct Row: Identifiable {
        let id: String
        let icon: String
        let title: String
        let subtitle: String
        let action: SearchAction
    }

    private func rows(for result: GlobalSearchResults) -> [Row] {
        var rows: [Row] = []
        rows += result.bots.map { Row(id: "bot:\($0.id)", icon: "bubble.left", title: $0.name,
                                       subtitle: $0.description.isEmpty ? "Bot" : $0.description, action: $0.action) }
        rows += result.messages.map { Row(id: "message:\($0.id)", icon: "text.bubble", title: $0.text,
                                           subtitle: $0.botName, action: $0.action) }
        rows += result.artifacts.map { Row(id: "artifact:\($0.id)", icon: "doc.richtext", title: $0.title,
                                            subtitle: "Artifact · \($0.botName)", action: $0.action) }
        rows += result.files.map { Row(id: "file:\($0.path)", icon: "doc", title: $0.name,
                                        subtitle: $0.path, action: $0.action) }
        rows += result.routines.map { Row(id: "routine:\($0.id)", icon: "clock.arrow.circlepath", title: $0.name,
                                           subtitle: "Routine · \($0.botName)", action: $0.action) }
        rows += result.settings.map { Row(id: "setting:\($0.id)", icon: "gearshape", title: $0.label,
                                           subtitle: $0.detail, action: $0.action) }
        return rows
    }
}
