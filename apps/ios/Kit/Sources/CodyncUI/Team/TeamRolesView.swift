import CodyncKit
import SwiftUI

/// Who may do what with each bot and group: the role matrix and one picker per paired device.
struct TeamRolesView: View {
    let data: TeamOverview
    let busy: Bool
    let perform: @MainActor (HostClient) async throws -> Void

    var body: some View {
        CardSection("Who can do what", footer: "Recent changes are listed below.") {
            Grid(alignment: .leading, horizontalSpacing: 10, verticalSpacing: 8) {
                GridRow {
                    Text(L10n.tr("Role")).font(.caption).foregroundStyle(Palette.secondary)
                    Text(L10n.tr("Chat")).font(.caption).foregroundStyle(Palette.secondary)
                    Text(L10n.tr("Approve")).font(.caption).foregroundStyle(Palette.secondary)
                    Text(L10n.tr("Rules")).font(.caption).foregroundStyle(Palette.secondary)
                    Text(L10n.tr("Extensions")).font(.caption).foregroundStyle(Palette.secondary)
                    Text(L10n.tr("Artifacts")).font(.caption).foregroundStyle(Palette.secondary)
                }
                ForEach(data.roleMatrix ?? []) { row in
                    GridRow {
                        Text(L10n.tr(row.role.capitalized)).font(.caption.weight(.medium))
                        mark(row.chat)
                        mark(row.approve)
                        mark(row.changeRules)
                        mark(row.installExtensions)
                        mark(row.viewArtifacts)
                    }
                }
            }
            ForEach(TeamRole.allCases, id: \.self) { role in
                Text(role.detail).font(.caption2).foregroundStyle(Palette.tertiary)
            }
        }

        if let audit = data.audit, !audit.isEmpty {
            CardSection("Recent changes") {
                ForEach(Array(audit.prefix(8))) { line in
                    HStack(spacing: 8) {
                        Text(Date(timeIntervalSince1970: Double(line.at) / 1000)
                            .formatted(date: .abbreviated, time: .shortened))
                            .font(.caption2).foregroundStyle(Palette.secondary)
                            .frame(width: 96, alignment: .leading)
                        Text(L10n.tr(line.action)).font(.caption)
                        Spacer()
                        Text(line.detail).font(.caption2).foregroundStyle(Palette.tertiary)
                            .lineLimit(1).truncationMode(.middle)
                    }
                }
            }
        }

        ForEach(data.roles) { bot in
            CardSection(bot.name, footer: bot.roles.count == 1 ? "Pair a phone to give someone else a role." : nil) {
                ForEach(bot.roles) { actor in
                    HStack(spacing: 10) {
                        VStack(alignment: .leading, spacing: 1) {
                            HStack(spacing: 5) {
                                Text(actor.name).font(.subheadline)
                                if actor.you { Text(L10n.tr("You")).font(.caption2).foregroundStyle(Palette.secondary) }
                                if !actor.assigned { Text(L10n.tr("default")).font(.caption2).foregroundStyle(Palette.tertiary) }
                            }
                            Text(actor.platform).font(.caption2).foregroundStyle(Palette.tertiary)
                        }
                        Spacer()
                        if actor.actor == "local" {
                            Text(L10n.tr("Owner")).font(.subheadline).foregroundStyle(Palette.secondary)
                        } else {
                            ChoicePicker(selection: Binding(get: { TeamRole(rawValue: actor.role) ?? .owner }, set: { role in
                                Task {
                                    await perform { client in
                                        try await client.setTeamRole(botId: bot.botId, actor: actor.actor, role: role.rawValue)
                                    }
                                }
                            }), options: TeamRole.allCases.map { (id: $0, label: L10n.tr($0.title)) })
                            .accessibilityLabel(L10n.tr("Role of \(actor.name) on \(bot.name)"))
                            .disabled(busy)
                        }
                    }
                }
            }
        }
    }

    private func mark(_ on: Bool) -> some View {
        Image(systemName: on ? "checkmark" : "minus")
            .font(.caption2)
            .foregroundStyle(on ? Palette.text : Palette.tertiary)
            .accessibilityLabel(L10n.tr(on ? "Allowed" : "Not allowed"))
    }
}
