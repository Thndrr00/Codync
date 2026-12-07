import CodyncKit
import SwiftUI

/// Extension health: MCP connectors, credential references, the plugin review queue and ACP adapters.
/// The phone shows state and lets the owner test, enable, rotate, review and approve; provider keys
/// are typed here and go straight to the computer's vault, never back.
public struct ExtensionsHealthView: View {
    @Environment(BotStore.self) private var store
    @State private var connectors: [ConnectorHealth]?
    @State private var credentials: [CredentialReference] = []
    @State private var audit: [CredentialAuditLine] = []
    @State private var plugins: [PluginReviewSummary] = []
    @State private var adapters: [AcpAdapter] = []
    @State private var loading = true
    @State private var error: String?
    @State private var unavailable: [String] = []
    @State private var busy: String?
    @State private var rotating: CredentialReference?
    @State private var reviewing: PluginReviewSummary?

    public init() {}

    public var body: some View {
        VStack(spacing: 0) {
            ModalHeader {
                HStack(spacing: 8) {
                    Image(systemName: "stethoscope").font(.title2).accessibilityHidden(true)
                    Text(L10n.tr("Extensions health"))
                }
            } trailing: {
                IconButton("Refresh", systemImage: "arrow.clockwise") { Task { await load(refreshAgents: true) } }
            }
            CardForm {
                if loading {
                    CardSection {
                        HStack(spacing: 10) {
                            Spinner()
                            Text(L10n.tr("Checking this computer's extensions…")).foregroundStyle(Palette.secondary)
                        }
                    }
                } else {
                    if let error { CardSection(footer: error) { Text(L10n.tr("Some checks didn't finish.")).foregroundStyle(Palette.danger) } }
                    if !unavailable.isEmpty {
                        CardSection(footer: L10n.tr("Update Codync on this computer to see this panel.")) {
                            Text("\(L10n.tr("Not available:")) \(unavailable.joined(separator: ", "))")
                                .foregroundStyle(Palette.secondary)
                        }
                    }
                    connectorSections
                    credentialSection
                    pluginSection
                    adapterSection
                }
            }
        }
        .background(Palette.background)
        .task { await load(refreshAgents: false) }
        .codyncSheet(item: $rotating) { item in
            RotateCredentialSheet(item: item, onClose: { rotating = nil }) { await load(refreshAgents: false) }
        }
        .codyncSheet(item: $reviewing) { item in
            PluginReviewSheet(item: item, onClose: { reviewing = nil }) { await load(refreshAgents: false) }
        }
    }

    @ViewBuilder private var connectorSections: some View {
        if let connectors {
            if connectors.isEmpty {
                CardSection("Connectors", footer: "Install an MCP server from Extensions to see its health here.") {
                    Text(L10n.tr("No connectors are installed.")).foregroundStyle(Palette.secondary)
                }
            } else {
                ForEach(connectors) { connector in
                    CardSection(connector.name, footer: connector.failureLine) {
                        ValueRow("State", value: connector.enabled ? L10n.tr("On") : L10n.tr("Off"))
                        ValueRow("Sign-in", value: connector.authLabel)
                        ValueRow("Tools", value: "\(connector.toolCount)")
                        if let lastTest = connector.lastTest, let ok = lastTest.ok {
                            ValueRow("Last test", value: ok ? L10n.tr("Passed") : L10n.tr("Failed"))
                        }
                        if !connector.tools.isEmpty {
                            Text(connector.tools.prefix(6).map(\.tool).joined(separator: " · "))
                                .font(.caption).foregroundStyle(Palette.secondary)
                        }
                        HStack(spacing: 8) {
                            Button(L10n.tr("Test")) {
                                act("test-\(connector.id)") { _ = try await store.testConnector(connector.id) }
                            }
                            .buttonStyle(SecondaryButtonStyle())
                            .accessibilityLabel(L10n.tr("Test \(connector.name)"))
                            .disabled(busy != nil)
                            Button(connector.enabled ? L10n.tr("Disable") : L10n.tr("Enable")) {
                                act("toggle-\(connector.id)") {
                                    _ = try await store.setConnectorEnabled(connector.id, enabled: !connector.enabled)
                                }
                            }
                            .buttonStyle(SecondaryButtonStyle())
                            .accessibilityLabel(L10n.tr(connector.enabled ? "Disable \(connector.name)" : "Enable \(connector.name)"))
                            .disabled(busy != nil)
                            Button(L10n.tr("Reinstall")) {
                                act("reinstall-\(connector.id)") { _ = try await store.reinstallConnector(connector.id) }
                            }
                            .buttonStyle(SecondaryButtonStyle())
                            .accessibilityLabel(L10n.tr("Reinstall \(connector.name)"))
                            .disabled(busy != nil)
                        }
                        if busy == "test-\(connector.id)" || busy == "toggle-\(connector.id)" || busy == "reinstall-\(connector.id)" {
                            Spinner()
                        }
                    }
                }
            }
        }
    }

    @ViewBuilder private var credentialSection: some View {
        CardSection("Credentials", footer: "References only. Values stay encrypted on the computer, and a connector's value is replaced where the connector uses it.") {
            if credentials.isEmpty {
                Text(L10n.tr("No saved credentials yet.")).foregroundStyle(Palette.secondary)
            } else {
                ForEach(credentials) { item in
                    VStack(alignment: .leading, spacing: 4) {
                        HStack {
                            VStack(alignment: .leading, spacing: 1) {
                                Text(item.label)
                                Text(item.serviceName).font(.caption).foregroundStyle(Palette.secondary)
                            }
                            Spacer()
                            if let updated = item.updatedAt {
                                Text(dateText(updated)).font(.caption).foregroundStyle(Palette.tertiary)
                            }
                        }
                        HStack(spacing: 8) {
                            Button(L10n.tr("Test")) {
                                act("cred-\(item.id)") { _ = try await store.testCredential(item.id) }
                            }
                            .buttonStyle(SecondaryButtonStyle())
                            .accessibilityLabel(L10n.tr("Test \(item.label)"))
                            .disabled(busy != nil)
                            Button(L10n.tr("Rotate")) {
                                if item.requiresValue {
                                    rotating = item
                                } else {
                                    act("rotate-\(item.id)") { _ = try await store.rotateCredential(item.id) }
                                }
                            }
                            .buttonStyle(SecondaryButtonStyle())
                            .accessibilityLabel(L10n.tr("Rotate \(item.label)"))
                            .disabled(busy != nil)
                        }
                    }
                }
            }
            if !audit.isEmpty {
                Text(L10n.tr("Recent credential activity")).font(.caption).foregroundStyle(Palette.secondary)
                ForEach(audit.prefix(5)) { line in
                    Text("\(line.action) · \(line.detail)").font(.caption).foregroundStyle(Palette.secondary)
                }
            }
        }
    }

    @ViewBuilder private var pluginSection: some View {
        CardSection("Plugin review", footer: "A plugin installs nothing until you approve it; approving installs the files and permissions shown in its review.") {
            if plugins.isEmpty {
                Text(L10n.tr("No plugin waits for review.")).foregroundStyle(Palette.secondary)
            } else {
                ForEach(plugins) { item in
                    VStack(alignment: .leading, spacing: 4) {
                        HStack {
                            VStack(alignment: .leading, spacing: 1) {
                                Text(item.title)
                                Text("\(item.kind) · \(item.version) · \(item.fileCount) files").font(.caption).foregroundStyle(Palette.secondary)
                            }
                            Spacer()
                            Button(L10n.tr("Review")) { reviewing = item }
                                .buttonStyle(SecondaryButtonStyle())
                                .accessibilityLabel(L10n.tr("Review \(item.title)"))
                        }
                        Text(item.permissions.actions.joined(separator: " "))
                            .font(.caption).foregroundStyle(Palette.secondary)
                    }
                }
            }
        }
    }

    @ViewBuilder private var adapterSection: some View {
        if !adapters.isEmpty {
            CardSection("Agent adapters", footer: "Full workaround details and upstream issues are on the desktop and in the terminal.") {
                ForEach(adapters) { adapter in
                    VStack(alignment: .leading, spacing: 3) {
                        HStack {
                            Text(adapter.name)
                            Spacer()
                            Text(adapter.health.message).font(.caption).foregroundStyle(Palette.secondary)
                        }
                        Text("\(adapter.versionLine) · \(adapter.workarounds.count) workarounds · \(adapter.upstreamIssues.count) upstream issues")
                            .font(.caption).foregroundStyle(Palette.secondary)
                        if let failure = adapter.failures.first {
                            Text("\(failure.botName): \(failure.text)").font(.caption).foregroundStyle(Palette.danger).lineLimit(2)
                        }
                    }
                }
            }
        }
    }

    private func load(refreshAgents: Bool) async {
        if connectors == nil { loading = true }
        error = nil
        async let connectorTask = store.loadConnectorHealth()
        async let vaultTask = store.loadCredentialVault()
        async let pluginTask = store.loadPluginReviewQueue()
        async let adapterTask = refreshAgents ? store.refreshAcpAdapters() : store.loadAcpAdapters()
        let health = await connectorTask
        let vault = await vaultTask
        let queue = await pluginTask
        let panel = await adapterTask
        connectors = health?.items
        credentials = vault?.items ?? []
        plugins = queue?.items ?? []
        adapters = panel?.adapters ?? []
        unavailable = [
            health == nil ? L10n.tr("Connectors") : nil,
            vault == nil ? L10n.tr("Credentials") : nil,
            queue == nil ? L10n.tr("Plugin review") : nil,
            panel == nil ? L10n.tr("Agent adapters") : nil,
        ].compactMap { $0 }
        if let auditAnswer = try? await store.credentialAudit() { audit = auditAnswer.lines }
        if health == nil && vault == nil && queue == nil && panel == nil {
            error = L10n.tr("Update Codync on this computer to see its extension health.")
        }
        loading = false
    }

    private func act(_ key: String, _ work: @escaping () async throws -> Void) {
        busy = key
        error = nil
        Task {
            defer { busy = nil }
            do {
                try await work()
                await load(refreshAgents: false)
            } catch { self.error = error.localizedDescription }
        }
    }
}

/// Replaces a provider value or rotates a secret Codync owns; the typed value never comes back.
private struct RotateCredentialSheet: View {
    @Environment(BotStore.self) private var store
    let item: CredentialReference
    let onClose: () -> Void
    let onSaved: () async -> Void
    @State private var value = ""
    @State private var busy = false
    @State private var error: String?

    var body: some View {
        VStack(spacing: 0) {
            ModalHeader("Rotate \(item.label)") {}
            CardForm {
                CardSection(item.serviceName, footer: "Paste the provider's new value. It is stored encrypted on the computer and is never shown again.") {
                    SecureField(L10n.tr("New value"), text: $value).plainTextInput()
                    Button(busy ? L10n.tr("Saving…") : L10n.tr("Save new value")) { save() }
                        .buttonStyle(PrimaryButtonStyle())
                        .disabled(busy || value.trimmingCharacters(in: .whitespaces).isEmpty)
                }
                if let error { CardSection { Text(error).foregroundStyle(Palette.danger) } }
            }
        }
        .background(Palette.background)
        .textFieldStyle(.plain)
        .onDisappear { value = "" }
    }

    private func save() {
        busy = true
        error = nil
        Task {
            defer { busy = false }
            do {
                _ = try await store.rotateCredential(item.id, value: value)
                value = ""
                await onSaved()
                onClose()
            } catch { self.error = error.localizedDescription }
        }
    }
}

/// The permissions, files, update diff and approve/revoke of one staged plugin.
private struct PluginReviewSheet: View {
    @Environment(BotStore.self) private var store
    let item: PluginReviewSummary
    let onClose: () -> Void
    let onChanged: () async -> Void
    @State private var review: PluginReview?
    @State private var busy = false
    @State private var error: String?

    var body: some View {
        VStack(spacing: 0) {
            ModalHeader(item.title) {}
            CardForm {
                if let review {
                    CardSection("Permissions", footer: review.permissions.files) {
                        ForEach(review.permissions.actions, id: \.self) { action in
                            Text("• \(action)").font(.caption)
                        }
                        Text(review.permissions.capabilities.joined(separator: " · "))
                            .font(.caption).foregroundStyle(Palette.secondary)
                    }
                    CardSection("Files", footer: "\(review.files.count) files, read only. Nothing in a plugin is executed.") {
                        ForEach(review.files.prefix(20), id: \.path) { file in
                            Text("\(file.path) · \(file.size) bytes").font(.caption)
                        }
                        if review.files.count > 20 {
                            Text(L10n.tr("And more files in the review on the desktop.")).font(.caption).foregroundStyle(Palette.secondary)
                        }
                    }
                    if let diff = review.diff, let from = review.diffFrom {
                        CardSection("Changes since \(from)") {
                            if let files = diff.files {
                                Text("+ \(files.added.count) · ~ \(files.changed.count) · − \(files.removed.count)").font(.caption)
                                ForEach(files.added + files.changed, id: \.self) { path in
                                    Text(path).font(.caption).foregroundStyle(Palette.secondary)
                                }
                            }
                            if let manifest = diff.manifest {
                                if !manifest.capabilitiesAdded.isEmpty {
                                    Text("New permissions: \(manifest.capabilitiesAdded.joined(separator: ", "))").font(.caption).foregroundStyle(Palette.danger)
                                }
                                if !manifest.capabilitiesRemoved.isEmpty {
                                    Text("Removed permissions: \(manifest.capabilitiesRemoved.joined(separator: ", "))").font(.caption)
                                }
                            }
                        }
                    }
                    HStack(spacing: 8) {
                        Button(busy ? L10n.tr("Working…") : L10n.tr("Approve")) { change(approve: true) }
                            .buttonStyle(PrimaryButtonStyle())
                            .accessibilityLabel(L10n.tr(busy ? "Working…" : "Approve \(item.title)"))
                            .accessibilityHint(L10n.tr("Installs the files and permissions shown above."))
                            .disabled(busy || review.approved)
                        Button(L10n.tr("Revoke")) { change(approve: false) }
                            .buttonStyle(SecondaryButtonStyle())
                            .accessibilityLabel(L10n.tr("Revoke \(item.title)"))
                            .accessibilityHint(L10n.tr("Withdraws this plugin's approval."))
                            .disabled(busy)
                    }
                } else if let error {
                    CardSection(footer: error) { Text(L10n.tr("The review isn't available.")).foregroundStyle(Palette.secondary) }
                } else {
                    CardSection { HStack { Spinner(); Text(L10n.tr("Reading the plugin…")).foregroundStyle(Palette.secondary) } }
                }
                if let error, review != nil { Text(error).font(.caption).foregroundStyle(Palette.danger) }
            }
        }
        .background(Palette.background)
        .task { await load() }
    }

    private func load() async {
        do { review = try await store.pluginReview(id: item.id, version: item.version) }
        catch { self.error = error.localizedDescription }
    }

    private func change(approve: Bool) {
        busy = true
        error = nil
        Task {
            defer { busy = false }
            do {
                if approve { try await store.approvePluginReview(item) } else { try await store.revokePluginReview(item) }
                await onChanged()
                onClose()
            } catch { self.error = error.localizedDescription }
        }
    }
}

private func dateText(_ milliseconds: Int64) -> String {
    Date(timeIntervalSince1970: TimeInterval(milliseconds) / 1000)
        .formatted(date: .abbreviated, time: .shortened)
}
