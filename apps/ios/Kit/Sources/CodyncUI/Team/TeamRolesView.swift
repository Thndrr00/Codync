import CodyncKit
import SwiftUI

/// Who may do what with each bot and group: the role matrix, a preset applied in batch, and one
/// picker per paired device.
struct TeamRolesView: View {
    let data: TeamOverview
    let busy: Bool
    let perform: @MainActor (HostClient) async throws -> Void

    var body: some View {
        CardSection("Who can do what", footer: "Recent changes are also in the Audit tab.") {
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
            CardSection("Recent changes", footer: "Filter every line in Audit.") {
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
            RoleBotCard(bot: bot, busy: busy, perform: perform)
        }
    }

    private func mark(_ on: Bool) -> some View {
        Image(systemName: on ? "checkmark" : "minus")
            .font(.caption2)
            .foregroundStyle(on ? Palette.text : Palette.tertiary)
            .accessibilityLabel(L10n.tr(on ? "Allowed" : "Not allowed"))
    }
}

private struct RoleBotCard: View {
    let bot: TeamRoleBot
    let busy: Bool
    let perform: @MainActor (HostClient) async throws -> Void

    @State private var selecting = false
    @State private var selected: Set<String> = []
    @State private var preset: TeamRole = .reader

    private var devices: [TeamRoleRow] {
        bot.roles.filter { $0.actor != "local" }
    }

    var body: some View {
        CardSection(bot.name, footer: devices.count == 1 ? "Pair a phone to give someone else a role." : nil) {
            if devices.count > 1 {
                HStack {
                    Spacer()
                    Button(selecting ? L10n.tr("Done") : L10n.tr("Apply in batch")) {
                        withAnimation(Motion.fade) { selecting.toggle() }
                    }
                    .buttonStyle(.secondary)
                }
            }
            if selecting {
                VStack(alignment: .leading, spacing: 8) {
                    ForEach(devices) { actor in
                        HStack {
                            Image(systemName: selected.contains(actor.actor) ? "checkmark.square.fill" : "square")
                                .foregroundStyle(selected.contains(actor.actor) ? Palette.accent : Palette.tertiary)
                            Text(actor.name)
                            Spacer()
                        }
                        .contentShape(Rectangle())
                        .onTapGesture {
                            if selected.contains(actor.actor) { selected.remove(actor.actor) } else { selected.insert(actor.actor) }
                        }
                        .accessibilityLabel(L10n.tr("Select \(actor.name)"))
                    }
                    HStack {
                        ChoicePicker(selection: $preset,
                                     options: TeamRole.allCases.map { (id: $0, label: L10n.tr($0.title)) })
                        .accessibilityLabel(L10n.tr("Role"))
                        Spacer()
                        Button(L10n.tr("Apply to \(selected.count)")) {
                            Task { await apply() }
                        }
                        .buttonStyle(.primary)
                        .disabled(selected.isEmpty || busy)
                    }
                    Text(L10n.tr("A preset gives every selected device the same role; it is the same owner-only decision as one change."))
                        .font(.caption2).foregroundStyle(Palette.tertiary)
                }
                .padding(10)
                .background(Palette.surface, in: RoundedRectangle(cornerRadius: 12))
            }
            ForEach(bot.roles) { actor in
                HStack(spacing: 10) {
                    if selecting && actor.actor != "local" {
                        Image(systemName: selected.contains(actor.actor) ? "checkmark.square.fill" : "square")
                            .foregroundStyle(selected.contains(actor.actor) ? Palette.accent : Palette.tertiary)
                    }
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

    @MainActor private func apply() async {
        let actors = selected.sorted()
        await perform { client in
            try await client.setTeamRoles(botId: bot.botId, assignments: actors.map { (actor: $0, role: preset.rawValue) })
        }
        selected = []
        selecting = false
    }
}
