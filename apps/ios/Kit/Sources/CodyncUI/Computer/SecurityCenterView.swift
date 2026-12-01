import CodyncKit
import SwiftUI

public struct SecurityCenterView: View {
    @Environment(BotStore.self) private var store
    @State private var data: SecurityCenter?
    @State private var error: String?
    @State private var loading = true
    @State private var target: SecurityCenter.Device?
    public init() {}

    public var body: some View {
        VStack(spacing: 0) {
            ModalHeader { Text(L10n.tr("Security center")) } trailing: {
                IconButton("Refresh", systemImage: "arrow.clockwise") { Task { await load() } }
            }
            CardForm {
                if loading { CardSection { Spinner() } }
                else if let error {
                    CardSection {
                        Text(error).foregroundStyle(Palette.danger)
                        Button(L10n.tr("Try again")) { Task { await load() } }.buttonStyle(.secondary)
                    }
                } else if let data {
                    CardSection(footer: data.revocationNotice) {
                        ValueRow("Computer signing key", value: data.signKey)
                        ValueRow("Computer encryption key", value: data.boxKey)
                    }
                    if data.devices.isEmpty { CardSection { Text(L10n.tr("No devices have access.")) } }
                    ForEach(data.devices) { device in
                        CardSection(device.isCurrent
                            ? L10n.tr("{name} (this device)").replacingOccurrences(of: "{name}", with: device.name)
                            : device.name) {
                            ValueRow("State", value: L10n.tr(device.connected ? "Connected" : "Disconnected"))
                            ValueRow("Scopes", value: device.scopes.isEmpty
                                ? L10n.tr("no scopes")
                                : device.scopes.map { L10n.tr($0) }.joined(separator: ", "))
                            ValueRow("Source", value: L10n.tr(device.source == "account"
                                ? "Approved through the account"
                                : "Paired with a QR code"))
                            ValueRow("Public device key", value: device.key)
                            ValueRow("Last access", value: device.lastSeenAt.map { Date(timeIntervalSince1970: Double($0) / 1000).formatted() } ?? L10n.tr("Not recorded"))
                            ForEach(device.alerts, id: \.self) { Text(L10n.tr($0)).foregroundStyle(Palette.danger) }
                            if device.canRevoke {
                                Button(L10n.tr("Revoke access")) { Motion.animate { target = device } }.buttonStyle(.secondary)
                            }
                        }
                    }
                    CardSection("Security activity", footer: data.activityNotice) {
                        if data.activity.isEmpty { Text(L10n.tr("No recorded security activity.")) }
                        ForEach(Array(data.activity.enumerated()), id: \.offset) { _, activity in
                            ValueRow(activity.action, value: Date(timeIntervalSince1970: Double(activity.at) / 1000).formatted())
                        }
                    }
                }
            }
        }.background(Palette.background).task { await load() }
        .codyncDialog("Revoke access?", isPresented: Binding(get: { target != nil }, set: { if !$0 { target = nil } }),
            message: data.map { L10n.tr($0.revocationNotice) } ?? L10n.tr("The device disconnects immediately.")) {
            DialogAction("Revoke access", destructive: true) {
                guard let device = target else { return }
                Task {
                    do { try await store.revokeSecurityDevice(device.key); await load() }
                    catch { self.error = error.localizedDescription }
                }
            }
        }
    }
    private func load() async {
        loading = true
        error = nil
        do { data = try await store.securityCenter() }
        catch is CancellationError { }
        catch { self.error = error.localizedDescription }
        loading = false
    }
}
