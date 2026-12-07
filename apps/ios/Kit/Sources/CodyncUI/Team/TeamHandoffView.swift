import CodyncKit
import SwiftUI

/// Handing a task to another bot or computer: the context package leaves from a bot (the lead
/// by default), the host chooses a healthy target, and the reply returns to the origin's chat.
struct TeamHandoffView: View {
    let data: TeamOverview
    let busy: Bool
    let perform: @MainActor (HostClient) async throws -> Void

    @State private var adding = false
    @State private var title = ""
    @State private var context = ""
    @State private var target = ""
    @State private var remoteTarget = ""
    @State private var task = ""
    @State private var across = false

    private var targetOptions: [(id: String, label: String)] {
        [("", L10n.tr("Choose by health and load"))] + data.nodes.map { (id: $0.botId, label: $0.name) }
    }

    private var taskOptions: [(id: String, label: String)] {
        [("", L10n.tr("New card"))] + data.tasks.filter { $0.stateValue != .done }.map { (id: $0.id, label: $0.title) }
    }

    var body: some View {
        CardSection("Handoffs", footer: "The result comes back to the origin's conversation; the card follows it.") {
            if adding { form }
            if data.handoffs.isEmpty {
                Text(L10n.tr("No handoffs yet.")).font(.subheadline).foregroundStyle(Palette.tertiary)
            }
            ForEach(data.handoffs) { handoff in
                VStack(alignment: .leading, spacing: 4) {
                    HStack {
                        Text(handoff.title).font(.subheadline.weight(.medium))
                        Spacer()
                        Text(L10n.tr(handoff.statusValue.title)).font(.caption2.weight(.semibold))
                            .foregroundStyle(statusColor(handoff.status))
                            .padding(.horizontal, 7).padding(.vertical, 1)
                            .background(statusColor(handoff.status).opacity(0.12), in: Capsule())
                    }
                    Text("\(name(handoff.fromBotId)) → \(name(handoff.toBotId))\(handoff.computer.map { " · \($0)" } ?? "")")
                        .font(.caption).foregroundStyle(Palette.secondary)
                    if let line = handoff.result ?? handoff.error ?? (handoff.context.isEmpty ? nil : handoff.context) {
                        Text(line).font(.caption).foregroundStyle(Palette.tertiary).lineLimit(3)
                    }
                    if let taskId = handoff.taskId {
                        Text(L10n.tr("Task") + " · " + (data.tasks.first { $0.id == taskId }?.title ?? taskId))
                            .font(.caption2).foregroundStyle(Palette.tertiary)
                    }
                    if handoff.status == "queued" || handoff.status == "running" {
                        Button(L10n.tr("Close handoff")) {
                            Task {
                                await perform { client in _ = try await client.handoffClose(handoffId: handoff.id) }
                            }
                        }
                        .buttonStyle(.secondary)
                        .disabled(busy)
                    }
                }
                .padding(.vertical, 2)
            }
        } accessory: {
            Button(adding ? "Cancel" : "Hand off") { withAnimation(Motion.fade) { adding.toggle() } }
                .buttonStyle(.secondary)
        }
    }

    private var form: some View {
        VStack(alignment: .leading, spacing: 8) {
            TextField(L10n.tr("What is being handed off?"), text: $title).fieldBox()
            TextField(L10n.tr("Everything the receiving bot needs: goal, files, constraints, what done means."),
                      text: $context, axis: .vertical).fieldBox()
            HStack {
                ChoicePicker(selection: $target, options: targetOptions)
                TextField(L10n.tr("name@computer"), text: $remoteTarget).fieldBox()
            }
            ChoicePicker(selection: $task, options: taskOptions)
            if target.isEmpty && remoteTarget.trimmingCharacters(in: .whitespaces).isEmpty {
                Toggle(L10n.tr("Across computers"), isOn: $across).toggleStyle(.codync)
            }
            HStack {
                Spacer()
                Button(L10n.tr("Hand off")) { Task { await send() } }
                    .buttonStyle(.primary)
                    .disabled(title.trimmingCharacters(in: .whitespaces).isEmpty
                              || context.trimmingCharacters(in: .whitespaces).isEmpty || busy)
            }
        }
        .padding(10)
        .background(Palette.surface, in: RoundedRectangle(cornerRadius: 12))
    }

    @MainActor private func send() async {
        await perform { client in
            _ = try await client.handoffTask(title: title, context: context,
                                             toBotId: target.isEmpty ? (remoteTarget.trimmingCharacters(in: .whitespaces).isEmpty ? nil : remoteTarget.trimmingCharacters(in: .whitespaces)) : target,
                                             taskId: task.isEmpty ? nil : task,
                                             across: target.isEmpty && remoteTarget.trimmingCharacters(in: .whitespaces).isEmpty ? across : nil)
        }
        title = ""
        context = ""
        adding = false
    }

    private func name(_ id: String) -> String {
        data.nodes.first { $0.botId == id }?.name ?? data.groups.first { $0.botId == id }?.name ?? id
    }

    private func statusColor(_ status: String) -> Color {
        switch status {
        case "queued", "running": Palette.attention
        case "completed": Palette.added
        case "failed", "cancelled": Palette.danger
        default: Palette.secondary
        }
    }
}

