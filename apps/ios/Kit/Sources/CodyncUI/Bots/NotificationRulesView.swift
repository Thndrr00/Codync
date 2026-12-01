import CodyncKit
import SwiftUI

/// Per-bot notification rules, quiet hours and the daily summary for one computer.
/// The host stores them; every device edits the same list.
public struct NotificationRulesView: View {
    let store: BotStore
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @State private var settings = NotificationSettings()
    @State private var pending = 0
    @State private var loading = true
    @State private var saving = false
    @State private var error: String?

    public init(store: BotStore) { self.store = store }

    private var bots: [Bot] { store.bots.values.filter { !$0.hidden }.sorted { $0.name < $1.name } }
    private static let times: [(Int?, String)] = [(nil, "Off")] + (0..<48).map { index in
        let minutes = index * 30
        return (minutes, String(format: "%02d:%02d", minutes / 60, minutes % 60))
    }

    public var body: some View {
        CardSection("Notifications", footer: "Rules apply on this computer. The most specific rule wins; a daily summary replaces individual notifications.") {
            if loading {
                Text("Reading rules…").foregroundStyle(Palette.secondary)
            } else {
                ValueRow("Time zone") {
                    TextField("Empty uses this computer's zone", text: Binding(
                        get: { settings.timezone },
                        set: { settings.timezone = $0 }
                    ))
                    .plainTextInput()
                    .fieldBox()
                }
                ValueRow("Quiet from") {
                    timeMenu(settings.quietStart) { settings.quietStart = $0 }
                }
                ValueRow("Quiet until") {
                    timeMenu(settings.quietEnd) { settings.quietEnd = $0 }
                }
                ValueRow("Summary") {
                    DropdownMenu {
                        MenuItem("Individual notifications", selected: settings.digest == "off") { settings.digest = "off" }
                        MenuItem("One daily summary", selected: settings.digest == "daily") { settings.digest = "daily" }
                    } label: { Text(settings.digest == "daily" ? "Daily" : "Individual").font(.caption) }
                }
                if settings.digest == "daily" {
                    ValueRow("Summary at") {
                        DropdownMenu {
                            ForEach(0..<24, id: \.self) { hour in
                                MenuItem(String(format: "%02d:00", hour), selected: settings.digestHour == hour) {
                                    settings.digestHour = hour
                                }
                            }
                        } label: { Text(String(format: "%02d:00", settings.digestHour)).font(.caption) }
                    }
                }
                if pending > 0 {
                    Text("\(pending) \(pending == 1 ? "alert waits" : "alerts wait") for the next summary.")
                        .font(.caption)
                        .foregroundStyle(Palette.secondary)
                }
                ForEach(settings.rules) { rule in
                    ruleRow(rule)
                }
                HStack {
                    Button("Add rule") {
                        settings.rules.append(NotificationRule(botId: bots.first?.id, event: .all, channel: .push))
                    }
                    .buttonStyle(.secondary)
                    Spacer()
                    Button(saving ? "Saving…" : "Save") { Task { await save() } }
                        .buttonStyle(.secondary)
                        .disabled(saving)
                }
                if let error { Text(error).font(.caption).foregroundStyle(Palette.danger) }
            }
        }
        .task { await load() }
    }

    private func ruleRow(_ rule: NotificationRule) -> some View {
        VStack(alignment: .leading, spacing: 6) {
            HStack {
                DropdownMenu {
                    MenuItem("All bots", selected: rule.botId == nil) { update(rule.id) { $0.botId = nil } }
                    ForEach(bots) { bot in
                        MenuItem(bot.name, selected: rule.botId == bot.id) { update(rule.id) { $0.botId = bot.id } }
                    }
                } label: { Text(rule.botId.flatMap { store.bots[$0]?.name } ?? "All bots").font(.caption) }
                Spacer()
                Button {
                    settings.rules.removeAll { $0.id == rule.id }
                } label: { Image(systemName: "trash").accessibilityLabel("Remove rule") }
                    .buttonStyle(.secondary)
            }
            HStack {
                DropdownMenu {
                    ForEach(NotificationEvent.allCases, id: \.self) { event in
                        MenuItem(eventTitle(event), selected: rule.event == event) { update(rule.id) { $0.event = event } }
                    }
                } label: { Text(eventTitle(rule.event)).font(.caption) }
                DropdownMenu {
                    MenuItem("Notification", selected: rule.channel == .push) { update(rule.id) { $0.channel = .push } }
                    MenuItem("In app only", selected: rule.channel == .inApp) { update(rule.id) { $0.channel = .inApp } }
                    MenuItem("Off", selected: rule.channel == .off) { update(rule.id) { $0.channel = .off } }
                } label: { Text(rule.channel == .push ? "Notification" : rule.channel == .inApp ? "In app" : "Off").font(.caption) }
                Spacer()
            }
            HStack {
                timeMenu(rule.quietStart) { value in update(rule.id) { $0.quietStart = value } }
                timeMenu(rule.quietEnd) { value in update(rule.id) { $0.quietEnd = value } }
            }
        }
        .padding(10)
        .background(Palette.surface, in: RoundedRectangle(cornerRadius: 12))
    }

    private func timeMenu(_ value: Int?, choose: @escaping (Int?) -> Void) -> some View {
        DropdownMenu {
            ForEach(Array(Self.times.enumerated()), id: \.offset) { _, option in
                MenuItem(option.1, selected: option.0 == value) { choose(option.0) }
            }
        } label: { Text(Self.times.first { $0.0 == value }?.1 ?? "Off").font(.caption) }
    }

    private func eventTitle(_ event: NotificationEvent) -> String {
        switch event {
        case .all: "Every event"
        case .needsInput: "Needs input"
        case .done: "Finished"
        case .failed: "Failed"
        case .paused: "Paused"
        }
    }

    private func update(_ id: String, _ change: (inout NotificationRule) -> Void) {
        guard let index = settings.rules.firstIndex(where: { $0.id == id }) else { return }
        change(&settings.rules[index])
    }

    private func load() async {
        guard let view = await store.notificationView() else {
            loading = false
            error = "Connect to this computer to edit its rules."
            return
        }
        settings = view.settings
        pending = view.pending.count
        loading = false
    }

    private func save() async {
        saving = true
        defer { saving = false }
        if let view = await store.saveNotificationSettings(settings) {
            settings = view.settings
            pending = view.pending.count
            error = nil
        } else {
            error = "The rules couldn't be saved. Check the connection."
        }
    }
}
