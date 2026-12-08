import CodyncKit
import Foundation
import SwiftUI

extension BotStore {
    func serverSettings() async throws -> ServerSettings {
        try await ready().serverSettings()
    }

    func setServerSettings(_ settings: ServerSettings) async throws -> ServerSettings {
        try await ready().setServerSettings(settings)
    }

    /// Ends every remote control session; returns how many were running and whether a phone had
    /// taken control, so the sheet can say what it stopped.
    func stopAllRemoteControl() async throws -> (closed: Int, takeover: Bool) {
        let result = try await ready().screenStopAll()
        screen = result.screen
        return (result.closed, result.takeover)
    }
}

/// Settings that belong to this computer rather than to one bot: Personality (how its agents post
/// updates between steps), the Claude Code setup switch, and who may control it over remote desktop.
struct ServerSettingsSheet: View {
    @Environment(BotStore.self) private var store
    @State private var settings: ServerSettings?
    @State private var hosts = ""
    @State private var error: String?
    @State private var busy = false
    @State private var closed: Int?
    @State private var takeover = false
    @State private var confirmingStop = false

    var body: some View {
        VStack(spacing: 0) {
            ModalHeader("Agents on this computer")
            ScrollView {
                if let settings {
                    VStack(alignment: .leading, spacing: 30) {
                        CardSection(
                            "Personality",
                            footer: "How the agents on this computer post updates between their steps. Natural writes a short note only when a finding changes the plan or before a long step, then an answer that starts with the verdict. Classic shows their own text as it comes."
                        ) {
                            ValueRow("Updates between steps") {
                                ChoicePicker(selection: Binding(
                                    get: { settings.responseStyle.rawValue },
                                    set: { save(ServerSettings(responseStyle: .init(rawValue: $0) ?? .natural,
                                                               claudeUserSetup: settings.claudeUserSetup,
                                                               remoteControl: settings.remoteControl,
                                                               allowedAgentEndpoints: settings.allowedAgentEndpoints)) }
                                ), options: [
                                    (id: "natural", label: L10n.tr("Natural")),
                                    (id: "classic", label: L10n.tr("Classic")),
                                ])
                            }
                        }

                        CardSection(
                            "Claude Code",
                            footer: "Off by default: your agents do not load your CLAUDE.md, skills, agents, hooks or plugins from ~/.claude, so each turn sends a shorter prompt. Your sign-in settings still apply, and the files of an agent's workspace still load."
                        ) {
                            SwitchRow(
                                "Use my Claude Code setup",
                                detail: "Give Claude agents your own Claude Code configuration. Turn this on if they should use your CLAUDE.md, skills or hooks.",
                                isOn: Binding(
                                    get: { settings.claudeUserSetup },
                                    set: { on in
                                        save(ServerSettings(responseStyle: settings.responseStyle,
                                                            claudeUserSetup: on,
                                                            remoteControl: settings.remoteControl,
                                                            allowedAgentEndpoints: settings.allowedAgentEndpoints))
                                    }
                                )
                            )
                        }

                        CardSection(
                            "Allowed agent endpoints",
                            footer: "Private addresses an AG-UI agent may run at. List a host, or host:port to pin one port; a host alone covers every port. Matching is exact: no wildcards or suffixes. The list covers agent endpoints only, and the addresses holding Codync cloud credentials can never be listed."
                        ) {
                            VStack(alignment: .leading, spacing: 10) {
                                Text(L10n.tr("One host per line, such as agents.internal or 10.0.0.42:9000."))
                                    .font(.caption).foregroundStyle(Palette.secondary)
                                TextField("agents.internal", text: $hosts, axis: .vertical)
                                    .textInputAutocapitalization(.never)
                                    .autocorrectionDisabled()
                                    .fieldBox()
                                HStack {
                                    Button(L10n.tr("Save list")) { saveHosts() }
                                        .buttonStyle(.secondary)
                                        .disabled(busy)
                                    if settings.allowedAgentEndpoints.isEmpty {
                                        Text(L10n.tr("No private addresses are allowed. AG-UI agents can still run at public HTTPS addresses and on this computer."))
                                            .font(.caption).foregroundStyle(Palette.secondary)
                                    }
                                }
                            }
                        }

                        CardSection(
                            "Remote desktop",
                            footer: "Every device you paired may control this computer. Codync has one owner and no member roles yet, so \"Owners and admins\" reads as every device; \"Only this computer\" never lets a phone control it."
                        ) {
                            ValueRow("Who can control") {
                                ChoicePicker(selection: Binding(
                                    get: { settings.remoteControl.access.rawValue },
                                    set: { value in
                                        var next = settings.remoteControl
                                        next.access = .init(rawValue: value) ?? .everyone
                                        save(ServerSettings(responseStyle: settings.responseStyle,
                                                            claudeUserSetup: settings.claudeUserSetup,
                                                            remoteControl: next,
                                                            allowedAgentEndpoints: settings.allowedAgentEndpoints))
                                    }
                                ), options: [
                                    (id: "everyone", label: L10n.tr("Every device")),
                                    (id: "admins", label: L10n.tr("Owners and admins")),
                                    (id: "owner", label: L10n.tr("Only this computer")),
                                ])
                            }
                            SwitchRow(
                                "Ask on this computer",
                                detail: "Allow or deny each session here. A session nobody allows in 30 seconds does not start.",
                                isOn: Binding(
                                    get: { settings.remoteControl.askOnHost },
                                    set: { on in
                                        var next = settings.remoteControl
                                        next.askOnHost = on
                                        save(ServerSettings(responseStyle: settings.responseStyle,
                                                            claudeUserSetup: settings.claudeUserSetup,
                                                            remoteControl: next,
                                                            allowedAgentEndpoints: settings.allowedAgentEndpoints))
                                    }
                                )
                            )
                            ValueRow("Sessions", detail: sessionsDetail) {
                                Button(L10n.tr("Stop all")) { confirmingStop = true }
                                    .buttonStyle(.secondary)
                                    .disabled(busy)
                            }
                        }

                        if let error {
                            Text(L10n.tr(error)).font(.footnote).foregroundStyle(Palette.danger)
                        }
                    }
                    .padding(20)
                }
            }
        }
        .background(Palette.background)
        .task {
            guard let loaded = try? await store.serverSettings() else { return }
            settings = loaded
            hosts = loaded.allowedAgentEndpoints.joined(separator: "\n")
        }
        .codyncDialog(
            L10n.tr("Stop all remote control?"),
            isPresented: $confirmingStop,
            message: L10n.tr("Every screen session ends now, including one open on this phone. Remote screen stays on.")
        ) {
            [DialogAction(L10n.tr("Stop all"), destructive: true) { stopAll() }]
        }
    }

    /// What stopping every session did, or what the button will do.
    private var sessionsDetail: String {
        guard let closed else {
            return L10n.tr("Ends every remote control session now, without turning Remote screen off.")
        }
        let template = takeover
            ? L10n.tr("Stopped {count} session(s) and gave control back to the bots.")
            : L10n.tr("Stopped {count} session(s).")
        return template.replacingOccurrences(of: "{count}", with: String(closed))
    }

    private func save(_ next: ServerSettings, syncHosts: Bool = false) {
        guard !busy else { return }
        busy = true
        error = nil
        Task {
            do {
                let saved = try await store.setServerSettings(next)
                settings = saved
                if syncHosts {
                    hosts = saved.allowedAgentEndpoints.joined(separator: "\n")
                }
            } catch {
                self.error = error.localizedDescription
            }
            busy = false
        }
    }

    private func saveHosts() {
        let entries = hosts
            .components(separatedBy: CharacterSet(charactersIn: "\n,"))
            .map { $0.trimmingCharacters(in: .whitespaces) }
            .filter { !$0.isEmpty }
        var next = settings ?? ServerSettings()
        next.allowedAgentEndpoints = entries
        save(next, syncHosts: true)
    }

    private func stopAll() {
        busy = true
        error = nil
        Task {
            do {
                let result = try await store.stopAllRemoteControl()
                closed = result.closed
                takeover = result.takeover
            } catch {
                self.error = error.localizedDescription
            }
            busy = false
        }
    }
}
