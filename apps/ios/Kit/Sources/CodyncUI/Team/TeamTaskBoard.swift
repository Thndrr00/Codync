import CodyncKit
import SwiftUI

/// The team's task board on the phone: cards by state, an owner, a blocker and evidence. A card
/// created from a message also appears in that conversation.
struct TeamTaskBoard: View {
    let data: TeamOverview
    let busy: Bool
    let perform: @MainActor (HostClient) async throws -> Void

    @State private var adding = false
    @State private var title = ""
    @State private var owner = ""
    @State private var state: TeamTaskState = .todo
    @State private var link = ""

    private var ownerOptions: [(id: String, label: String)] {
        [("", L10n.tr("Unassigned"))] + data.nodes.map { (id: $0.botId, label: $0.name) }
    }

    private var linkOptions: [(id: String, label: String)] {
        [("", L10n.tr("No chat"))] + data.nodes.map { (id: $0.botId, label: $0.name) }
    }

    var body: some View {
        CardSection("Task board", footer: "Every card keeps its conversation, routine and evidence.") {
            if adding { newTask }
            ForEach(TeamTaskState.allCases, id: \.self) { column in
                let tasks = data.tasks.filter { $0.stateValue == column }
                VStack(alignment: .leading, spacing: 8) {
                    HStack(spacing: 6) {
                        Text(L10n.tr(column.title)).font(.subheadline.weight(.semibold))
                        Text("\(tasks.count)").font(.caption).foregroundStyle(Palette.tertiary)
                    }
                    if tasks.isEmpty {
                        Text(L10n.tr("Nothing here.")).font(.caption).foregroundStyle(Palette.tertiary)
                    }
                    ForEach(tasks) { task in
                        TeamTaskCard(task: task, data: data, busy: busy, perform: perform)
                    }
                }
                .padding(.vertical, 2)
            }
        } accessory: {
            Button(adding ? "Cancel" : "New task") { withAnimation(Motion.fade) { adding.toggle() } }
                .buttonStyle(.secondary)
        }
    }

    private var newTask: some View {
        VStack(alignment: .leading, spacing: 8) {
            TextField(L10n.tr("What needs doing?"), text: $title).fieldBox()
            HStack {
                ChoicePicker(selection: $owner, options: ownerOptions)
                ChoicePicker(selection: $state, options: TeamTaskState.allCases.map { (id: $0, label: L10n.tr($0.title)) })
                ChoicePicker(selection: $link, options: linkOptions)
                Spacer()
                Button(L10n.tr("Add")) {
                    Task { await add() }
                }
                .buttonStyle(.primary)
                .disabled(title.trimmingCharacters(in: .whitespaces).isEmpty || busy)
            }
        }
        .padding(10)
        .background(Palette.surface, in: RoundedRectangle(cornerRadius: 12))
    }

    @MainActor private func add() async {
        let name = title.trimmingCharacters(in: .whitespaces)
        guard !name.isEmpty else { return }
        await perform { client in
            _ = try await client.createTeamTask(title: name, botId: owner.isEmpty ? nil : owner, state: state.rawValue,
                                                      conversation: link.isEmpty ? nil : TeamTaskLink(botId: link))
        }
        title = ""
        adding = false
    }
}

private struct TeamTaskCard: View {
    let task: TeamTask
    let data: TeamOverview
    let busy: Bool
    let perform: @MainActor (HostClient) async throws -> Void

    @State private var evidence = ""
    @State private var blocking = false
    @State private var blocker = ""

    var body: some View {
        VStack(alignment: .leading, spacing: 6) {
            Text(task.title).font(.subheadline.weight(.medium))
            if !task.detail.isEmpty {
                Text(task.detail).font(.caption).foregroundStyle(Palette.secondary).lineLimit(3)
            }
            if let blocker = task.blocker {
                Text(blocker).font(.caption).foregroundStyle(Palette.danger)
            }
            HStack(spacing: 8) {
                ChoicePicker(selection: Binding(get: { task.botId ?? "" }, set: { setOwner($0) }), options: ownerOptions)
                    .accessibilityLabel(L10n.tr("Owner of \(task.title)"))
                ChoicePicker(selection: Binding(get: { task.stateValue }, set: { setState($0) }),
                             options: TeamTaskState.allCases.map { (id: $0, label: L10n.tr($0.title)) })
                    .accessibilityLabel(L10n.tr("State of \(task.title)"))
            }
            if blocking {
                HStack {
                    TextField(L10n.tr("What is it waiting on?"), text: $blocker).fieldBox()
                    Button(L10n.tr("Block")) {
                        Task {
                            guard !blocker.trimmingCharacters(in: .whitespaces).isEmpty else { return }
                            await update(TeamTaskPatch(state: TeamTaskState.blocked.rawValue, blocker: blocker))
                            blocking = false
                        }
                    }
                    .buttonStyle(.secondary)
                }
            }
            if task.conversation != nil || task.routineId != nil {
                HStack(spacing: 8) {
                    if let conversation = task.conversation {
                        Text("💬 \(botName(conversation.botId))").font(.caption2).foregroundStyle(Palette.tertiary)
                    }
                    if let routine = task.routineId {
                        Text("⏱ \(routine)").font(.caption2).foregroundStyle(Palette.tertiary)
                    }
                }
            }
            ForEach(Array(task.evidence.suffix(3))) { item in
                Text(item.text).font(.caption2).foregroundStyle(Palette.tertiary).lineLimit(2)
            }
            HStack {
                TextField(L10n.tr("Leave evidence"), text: $evidence).fieldBox()
                IconButton("Add evidence", systemImage: "plus") {
                    Task {
                        let text = evidence.trimmingCharacters(in: .whitespaces)
                        guard !text.isEmpty else { return }
                        await update(TeamTaskPatch(evidence: text))
                        evidence = ""
                    }
                }
                .accessibilityLabel(L10n.tr("Add evidence to \(task.title)"))
                .disabled(evidence.trimmingCharacters(in: .whitespaces).isEmpty || busy)
            }
        }
        .padding(10)
        .background(Palette.background, in: RoundedRectangle(cornerRadius: 10))
    }

    private var ownerOptions: [(id: String, label: String)] {
        [("", L10n.tr("Unassigned"))] + data.nodes.map { (id: $0.botId, label: $0.name) }
    }

    private func botName(_ id: String) -> String {
        data.nodes.first { $0.botId == id }?.name ?? data.groups.first { $0.botId == id }?.name ?? id
    }

    private func setOwner(_ owner: String) {
        Task { await update(TeamTaskPatch(botId: owner)) }
    }

    private func setState(_ next: TeamTaskState) {
        if next == .blocked && task.blocker == nil {
            withAnimation(Motion.fade) { blocking = true }
            return
        }
        Task { await update(TeamTaskPatch(state: next.rawValue)) }
    }

    private func update(_ patch: TeamTaskPatch) async {
        await perform { client in
            _ = try await client.updateTeamTask(taskId: task.id, patch: patch)
        }
    }
}




