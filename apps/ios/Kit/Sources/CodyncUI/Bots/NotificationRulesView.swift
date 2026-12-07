import CodyncKit
import SwiftUI

/// Per-bot notification rules, quiet hours and the daily summary for one computer.
/// The host stores them; every device edits the same list. A device can add its own
/// channel, window and summary, which win over the shared ones for that device only.
public struct NotificationRulesView: View {
    let store: BotStore
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @State private var settings = NotificationSettings()
    @State private var pending = 0
    @State private var devices: [NotificationDevice] = []
    @State private var loading = true
    @State private var saving = false
    @State private var error: String?
    @State private var zoneOpen = false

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
                    Button { zoneOpen = true } label: {
                        Text(settings.timezone.isEmpty ? "This computer's zone" : settings.timezone)
                            .font(.caption)
                            .lineLimit(1)
                    }
                    .buttonStyle(.plain)
                    .accessibilityHint("Pick the time zone quiet hours and the summary use")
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
                if !devices.isEmpty {
                    Text("Per device").font(.caption.weight(.semibold)).foregroundStyle(Palette.secondary)
                    ForEach(devices) { device in
                        deviceRow(device)
                    }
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
        .codyncSheet(isPresented: $zoneOpen) {
            VStack(spacing: 0) {
                Button("Use this computer's zone") {
                    settings.timezone = ""
                    zoneOpen = false
                }
                .buttonStyle(.secondary)
                .padding(.horizontal, 20)
                .padding(.bottom, 8)
                TimeZonePicker(selection: settings.timezone) { zone in
                    settings.timezone = zone
                    zoneOpen = false
                }
            }
        }
    }

    private func deviceRow(_ device: NotificationDevice) -> some View {
        let rule = settings.deviceRules.first { $0.device == device.key }
        return VStack(alignment: .leading, spacing: 6) {
            HStack {
                Text(device.name).font(.caption)
                Spacer()
                if rule != nil {
                    Button {
                        clearOverride(device.key)
                    } label: { Image(systemName: "arrow.uturn.backward").accessibilityLabel("Follow the shared rules") }
                        .buttonStyle(.secondary)
                }
            }
            HStack {
                DropdownMenu {
                    MenuItem("Follow the shared rules", selected: rule?.channel.isEmpty ?? true) { setChannel(device.key, "") }
                    MenuItem("Notification", selected: rule?.channel == "push") { setChannel(device.key, "push") }
                    MenuItem("In app only", selected: rule?.channel == "inApp") { setChannel(device.key, "inApp") }
                    MenuItem("Off", selected: rule?.channel == "off") { setChannel(device.key, "off") }
                } label: {
                    Text(rule?.channel == "push" ? "Notification" : rule?.channel == "inApp" ? "In app" : rule?.channel == "off" ? "Off" : "Shared")
                        .font(.caption)
                }
                DropdownMenu {
                    MenuItem("Keep the shared summary", selected: rule?.digest.isEmpty ?? true) { setDigest(device.key, "") }
                    MenuItem("No summary", selected: rule?.digest == "off") { setDigest(device.key, "off") }
                    MenuItem("One daily summary", selected: rule?.digest == "daily") { setDigest(device.key, "daily") }
                } label: {
                    Text(rule?.digest == "daily" ? "Daily" : rule?.digest == "off" ? "No summary" : "Shared").font(.caption)
                }
            }
            HStack {
                timeMenu(rule?.quietStart) { setQuiet(device.key, start: $0) }
                timeMenu(rule?.quietEnd) { setQuiet(device.key, end: $0) }
            }
        }
        .padding(10)
        .background(Palette.surface, in: RoundedRectangle(cornerRadius: 12))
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

    /// The override the sheet has for `device`, or an empty one that follows the shared rules.
    private func override(_ device: String) -> DeviceNotificationRule {
        settings.deviceRules.first { $0.device == device } ?? DeviceNotificationRule(device: device)
    }

    private func setChannel(_ device: String, _ channel: String) {
        var rule = override(device)
        rule.channel = channel
        put(rule)
        Task { await saveOverride(rule) }
    }

    private func setDigest(_ device: String, _ digest: String) {
        var rule = override(device)
        rule.digest = digest
        put(rule)
        Task { await saveOverride(rule) }
    }

    private func setQuiet(_ device: String, start: Int? = nil, end: Int? = nil) {
        var rule = override(device)
        if start != nil || end != nil {
            if let start { rule.quietStart = start }
            if let end { rule.quietEnd = end }
        }
        put(rule)
        Task { await saveOverride(rule) }
    }

    private func put(_ rule: DeviceNotificationRule) {
        settings.deviceRules.removeAll { $0.device == rule.device }
        settings.deviceRules.append(rule)
    }

    private func clearOverride(_ device: String) {
        settings.deviceRules.removeAll { $0.device == device }
        saving = true
        Task {
            defer { saving = false }
            if let view = await store.clearDeviceNotificationRule(device: device) {
                apply(view)
            } else {
                error = "The device's rule couldn't be saved. Check the connection."
            }
        }
    }

    private func saveOverride(_ rule: DeviceNotificationRule) async {
        if let view = await store.setDeviceNotificationRule(rule) {
            apply(view)
        } else {
            error = "The device's rule couldn't be saved. Check the connection."
        }
    }

    private func apply(_ view: NotificationView) {
        settings = view.settings
        pending = view.pending.count
        if let list = view.devices { devices = list }
        error = nil
    }

    private func load() async {
        guard let view = await store.notificationView() else {
            loading = false
            error = "Connect to this computer to edit its rules."
            return
        }
        settings = view.settings
        pending = view.pending.count
        devices = view.devices ?? []
        loading = false
    }

    private func save() async {
        saving = true
        defer { saving = false }
        if let view = await store.saveNotificationSettings(settings) {
            apply(view)
        } else {
            error = "The rules couldn't be saved. Check the connection."
        }
    }
}
