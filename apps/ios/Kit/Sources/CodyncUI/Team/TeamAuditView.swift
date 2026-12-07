import CodyncKit
import SwiftUI

/// The team's changes: who changed a role or a card, filtered by kind and bot.
struct TeamAuditView: View {
    let data: TeamOverview
    let store: BotStore

    @State private var kind = ""
    @State private var bot = ""
    @State private var lines: [TeamAuditLine] = []
    @State private var total = 0
    @State private var error: String?

    private let kinds: [(id: String, label: String)] = [
        ("", "Everything"), ("roles", "Roles"), ("cards", "Cards"),
        ("handoffs", "Handoffs"), ("interventions", "Interventions"),
    ]

    private var botOptions: [(id: String, label: String)] {
        [("", L10n.tr("Anyone"))] + data.nodes.map { (id: $0.botId, label: $0.name) }
    }

    var body: some View {
        CardSection("Team audit", footer: "Pairing, revoked access and other security lines stay in Settings → Audit log.") {
            HStack {
                ChoicePicker(selection: $kind, options: kinds)
                ChoicePicker(selection: $bot, options: botOptions)
                Spacer()
                Text("\(lines.count) / \(total)")
                    .font(.caption2).foregroundStyle(Palette.tertiary).monospacedDigit()
            }
            if let error {
                Text(error).font(.caption).foregroundStyle(Palette.danger)
            }
            if lines.isEmpty {
                Text(L10n.tr("No team changes match this filter."))
                    .font(.subheadline).foregroundStyle(Palette.tertiary)
            }
            ForEach(lines) { line in
                HStack(spacing: 8) {
                    Text(Date(timeIntervalSince1970: Double(line.at) / 1000)
                        .formatted(date: .abbreviated, time: .shortened))
                        .font(.caption2).foregroundStyle(Palette.secondary)
                        .frame(width: 96, alignment: .leading)
                    VStack(alignment: .leading, spacing: 1) {
                        Text(L10n.tr(line.action)).font(.caption)
                        Text(line.detail).font(.caption2).foregroundStyle(Palette.tertiary).lineLimit(1)
                    }
                    Spacer()
                    Text(line.by == nil || line.by == "local" ? L10n.tr("This computer") : (line.by ?? ""))
                        .font(.caption2).foregroundStyle(Palette.tertiary)
                        .lineLimit(1).truncationMode(.middle)
                }
            }
        }
        .task(id: "\(kind)-\(bot)") { await reload() }
    }

    @MainActor private func reload() async {
        // The overview's own lines are the unfiltered view; ask the host only when a filter applies.
        guard !kind.isEmpty || !bot.isEmpty else {
            lines = Array((data.audit ?? []).prefix(30))
            total = data.audit?.count ?? 0
            error = nil
            return
        }
        do {
            let fetched = try await store.withLink {
                try await $0.teamAudit(kind: kind.isEmpty ? nil : kind, botId: bot.isEmpty ? nil : bot, limit: 100)
            }
            if Task.isCancelled { return }
            lines = fetched
            total = fetched.count
            error = nil
        } catch {
            if case .online = store.connection { self.error = error.localizedDescription }
        }
    }
}
