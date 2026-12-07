import CodyncKit
import SwiftUI

/// The team screen: the lead bot's control room, the task board, handoffs, who may do what, and
/// the changes made to all three. Summary and safe actions on the phone; the desktop keeps the
/// full graph and editors.
public struct TeamView: View {
    let store: BotStore
    @State private var data: TeamOverview?
    @State private var tab: TeamTab = .room
    @State private var error: String?
    @State private var busy = false

    public init(store: BotStore) { self.store = store }

    public var body: some View {
        VStack(spacing: 0) {
            ModalHeader("Team") {
                if busy { Spinner() } else {
                    IconButton("Refresh", systemImage: "arrow.clockwise") { Task { await reload() } }
                }
            }
            TabChoice(selection: $tab, options: TeamTab.allCases.map { (id: $0, label: L10n.tr($0.title)) })
                .padding(.horizontal, 20)
                .padding(.bottom, 10)
            if let error {
                Text(error).font(.footnote).foregroundStyle(Palette.danger).padding(.horizontal, 20)
            }
            CardForm {
                switch tab {
                case .room:
                    if let data { room(data) } else { loading }
                case .tasks:
                    if let data { TeamTaskBoard(data: data, store: store, busy: busy, perform: perform) } else { loading }
                case .handoffs:
                    if let data { TeamHandoffView(data: data, busy: busy, perform: perform) } else { loading }
                case .roles:
                    if let data { TeamRolesView(data: data, busy: busy, perform: perform) } else { loading }
                case .audit:
                    if let data { TeamAuditView(data: data, store: store) } else { loading }
                }
            }
        }
        .background(Palette.background)
        .task {
            while !Task.isCancelled {
                await reload()
                try? await Task.sleep(for: .seconds(8))
            }
        }
    }

    private var loading: some View {
        HStack(spacing: 8) {
            Spinner()
            Text(L10n.tr("Loading the team…")).foregroundStyle(Palette.secondary)
        }
    }

    @MainActor private func reload() async {
        do {
            let overview = try await store.withLink { try await $0.teamOverview() }
            if !Task.isCancelled { data = overview; error = nil }
        } catch {
            if case .online = store.connection { self.error = error.localizedDescription }
        }
    }

    @MainActor private func perform(_ work: @escaping @MainActor (HostClient) async throws -> Void) async {
        busy = true
        defer { busy = false }
        do {
            try await store.withLink(work)
            await reload()
            error = nil
        } catch {
            self.error = error.localizedDescription
        }
    }

    // MARK: control room

    @ViewBuilder private func room(_ data: TeamOverview) -> some View {
        let summary = data.summary
        LazyVGrid(columns: [GridItem(.flexible()), GridItem(.flexible())], spacing: 8) {
            summaryCell("Bots", summary.bots, icon: "person.2")
            summaryCell("Working", summary.working, icon: "bolt", tone: summary.working > 0 ? Palette.accent : Palette.secondary)
            summaryCell("Blocked", summary.blocked, icon: "exclamationmark.triangle", tone: summary.blocked > 0 ? Palette.danger : Palette.secondary)
            summaryCell("Tasks open", summary.tasksOpen, icon: "checklist", tone: Palette.secondary)
        }

        CardSection("Live team", footer: "Lines join a group to its members and a handoff to the bot that took it.") {
            TeamGraph(data: data)
                .frame(height: 210)
        }

        CardSection("Current work") {
            ForEach(data.nodes) { node in
                HStack(spacing: 10) {
                    Circle().fill(teamStatusColor(node.status)).frame(width: 8, height: 8)
                    VStack(alignment: .leading, spacing: 1) {
                        HStack(spacing: 5) {
                            Text(node.name).foregroundStyle(Palette.text)
                            if node.lead { Text(L10n.tr("Lead")).font(.caption2).foregroundStyle(Palette.secondary) }
                        }
                        Text(L10n.tr(node.activity.isEmpty ? teamStatusTitle(node.status) : node.activity))
                            .font(.caption).foregroundStyle(Palette.secondary).lineLimit(1)
                    }
                    Spacer()
                    if node.tasks > 0 {
                        Text("\(node.tasks)").font(.caption).foregroundStyle(Palette.tertiary)
                    }
                    Button(L10n.tr("Summary")) {
                        Task { await perform { _ = try await $0.teamAction("askSummary", botId: node.botId) } }
                    }
                    .buttonStyle(.secondary)
                    .accessibilityLabel(L10n.tr("Ask \(node.name) for a summary"))
                    .accessibilityHint(L10n.tr("The bot reports in its own chat."))
                    .disabled(busy)
                    IconButton("Pause", systemImage: "pause.fill") {
                        Task { await perform { _ = try await $0.teamAction("pause", botId: node.botId) } }
                    }
                    .accessibilityLabel(L10n.tr("Pause \(node.name)"))
                    .accessibilityHint(L10n.tr("Stops the bot's current work."))
                    .disabled(busy || !node.canPause)
                }
            }
        }

        CardSection("Blockers", footer: "A blocked card keeps what it waits on.") {
            if data.blockers.isEmpty {
                Text(L10n.tr("Nothing is blocked.")).font(.subheadline).foregroundStyle(Palette.tertiary)
            } else {
                ForEach(data.blockers) { blocker in
                    HStack(alignment: .top, spacing: 8) {
                        Image(systemName: blocker.kind == "approval" ? "hand.raised" : blocker.kind == "routine" ? "clock.badge.exclamationmark" : "exclamationmark.triangle")
                            .font(.caption)
                        VStack(alignment: .leading, spacing: 2) {
                            Text(blocker.title).font(.subheadline)
                            if let detail = blocker.detail {
                                Text(detail).font(.caption).foregroundStyle(Palette.secondary).lineLimit(2)
                            }
                            if let bot = data.nodes.first(where: { $0.botId == blocker.botId }) {
                                Text(bot.name).font(.caption2).foregroundStyle(Palette.tertiary)
                            }
                        }
                        Spacer()
                        if let task = blocker.taskId {
                            Button(L10n.tr("Clear")) {
                                Task { await perform { _ = try await $0.teamAction("clearBlocker", taskId: task) } }
                            }
                            .buttonStyle(.secondary)
                            .accessibilityHint(L10n.tr("Removes this blocker and lets the card move on."))
                            .disabled(busy)
                        }
                    }
                }
            }
        }

        CardSection("Budgets today") {
            ForEach(data.nodes) { node in
                let share = node.budget.limit.map { $0 > 0 ? min(1, Double(node.budget.used) / Double($0)) : 0 } ?? 0
                HStack {
                    Text(node.name).font(.subheadline).lineLimit(1)
                    Spacer()
                    if node.budget.limit != nil {
                        GeometryReader { bar in
                            Capsule().fill(Palette.border)
                                .overlay(alignment: .leading) {
                                    Capsule().fill(share > 0.9 ? Palette.danger : Palette.accent)
                                        .frame(width: bar.size.width * CGFloat(share))
                                }
                        }
                        .frame(width: 90, height: 4)
                        .accessibilityLabel(L10n.tr("Budget used by \(node.name)"))
                    }
                    Text(node.budget.limit.map { "\(node.budget.used.formatted()) / \($0.formatted())" } ?? "\(node.budget.used.formatted()) \(L10n.tr("tokens"))")
                        .font(.caption).foregroundStyle(share > 0.9 ? Palette.danger : Palette.secondary)
                        .monospacedDigit()
                }
            }
            if let usage = data.usage, !usage.isEmpty {
                HStack(spacing: 12) {
                    ForEach(usage) { provider in
                        Text("\(provider.name) · \(Int(provider.percent.rounded()))%")
                            .font(.caption).foregroundStyle(provider.percent > 85 ? Palette.danger : Palette.secondary)
                    }
                }
            }
        }
    }

    private func summaryCell(_ title: String, _ value: Int, icon: String, tone: Color = Palette.text) -> some View {
        VStack(alignment: .leading, spacing: 2) {
            HStack(spacing: 5) {
                Image(systemName: icon).font(.caption)
                Text("\(value)").font(.title2.weight(.semibold)).foregroundStyle(tone).monospacedDigit()
            }
            Text(L10n.tr(title)).font(.caption).foregroundStyle(Palette.secondary)
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .padding(10)
        .background(Palette.surface, in: RoundedRectangle(cornerRadius: 12))
    }
}

enum TeamTab: String, CaseIterable {
    case room, tasks, handoffs, roles, audit

    var title: String {
        switch self {
        case .room: "Control room"
        case .tasks: "Tasks"
        case .handoffs: "Handoffs"
        case .roles: "Roles"
        case .audit: "Audit"
        }
    }
}

func teamStatusColor(_ status: String) -> Color {
    switch status {
    case "working": Palette.accent
    case "needsInput": Palette.warning
    case "error": Palette.danger
    default: Palette.tertiary
    }
}

func teamStatusTitle(_ status: String) -> String {
    switch status {
    case "working": "Working"
    case "needsInput": "Needs you"
    case "error": "Error"
    default: "Idle"
    }
}

private struct TeamGraph: View {
    let data: TeamOverview

    var body: some View {
        GeometryReader { geo in
            let positions = layout(size: geo.size)
            ZStack {
                ForEach(data.links.indices, id: \.self) { index in
                    let link = data.links[index]
                    if let from = positions[link.from], let to = positions[link.to] {
                        Path { path in
                            path.move(to: from)
                            path.addLine(to: to)
                        }
                        .stroke(link.kind == "handoff" ? Palette.accent.opacity(0.35) : Palette.border,
                                style: StrokeStyle(lineWidth: 1, dash: link.kind == "group" ? [3, 4] : []))
                    }
                }
                ForEach(data.nodes) { node in
                    if let at = positions[node.botId] {
                        VStack(spacing: 2) {
                            ZStack {
                                Circle().fill(node.status == "idle" ? Palette.surface : teamStatusColor(node.status))
                                    .frame(width: node.lead ? 40 : 30, height: node.lead ? 40 : 30)
                                    .overlay(Circle().stroke(teamStatusColor(node.status), lineWidth: node.lead ? 2 : 1))
                                Text(String(node.name.prefix(1)).uppercased())
                                    .font(.caption.weight(.semibold))
                                    .foregroundStyle(node.status == "idle" ? Palette.text : Palette.onAccent)
                            }
                            Text(node.name).font(.caption2).foregroundStyle(Palette.secondary).lineLimit(1)
                        }
                        .position(at)
                    }
                }
                ForEach(data.groups) { group in
                    if let at = positions[group.botId] {
                        VStack(spacing: 2) {
                            RoundedRectangle(cornerRadius: 8)
                                .fill(Palette.surface)
                                .overlay(RoundedRectangle(cornerRadius: 8).stroke(Palette.tertiary, style: StrokeStyle(lineWidth: 1, dash: [2, 2])))
                                .frame(width: 30, height: 24)
                                .overlay(Text("\(group.members.count)").font(.caption2).foregroundStyle(Palette.text))
                            Text(group.name).font(.caption2).foregroundStyle(Palette.secondary).lineLimit(1)
                        }
                        .position(at)
                    }
                }
            }
        }
        .background(Palette.background, in: RoundedRectangle(cornerRadius: 10))
    }

    private func layout(size: CGSize) -> [String: CGPoint] {
        var out: [String: CGPoint] = [:]
        let lead = data.nodes.first(where: \.lead)
        if let lead { out[lead.botId] = CGPoint(x: size.width / 2, y: 42) }
        let rest = data.nodes.filter { $0.botId != lead?.botId }
        for (index, node) in rest.enumerated() {
            let x = rest.count == 1 ? size.width / 2 : 34 + CGFloat(index) * (size.width - 68) / CGFloat(max(1, rest.count - 1))
            out[node.botId] = CGPoint(x: x, y: size.height - 56)
        }
        for (index, group) in data.groups.enumerated() {
            out[group.botId] = CGPoint(x: 44 + CGFloat(index) * 92, y: size.height / 2)
        }
        return out
    }
}



