import CodyncKit
import SwiftUI

/// The local OmniRoute gateway as one explicit three-way choice, the same on every device. The key and
/// the engine are managed on the computer, so a phone shows their state and the bot's route only.
struct OmniRouteRows: View {
    @Binding var draft: BotDraft
    @Environment(BotStore.self) private var model
    @State private var status: OmniRouteStatus?
    @State private var failure: String?
    @State private var models: [String] = []
    @State private var modelsError: String?
    @State private var loadingModels = false

    private var settings: OmniRouteSettings { draft.omniroute ?? OmniRouteSettings() }
    private var supported: Bool { OmniRouteSettings.supported(draft.backend) }

    var body: some View {
        VStack(alignment: .leading, spacing: 12) {
            HStack(spacing: 8) {
                Text(L10n.tr("OmniRoute")).foregroundStyle(Palette.text)
                Spacer()
                Text(stateLine).font(.caption).foregroundStyle(Palette.secondary)
            }
            SegmentedChoice(selection: mode, options: [
                (id: OmniRouteMode.off, label: "Off"),
                (id: OmniRouteMode.now, label: "Now"),
                (id: OmniRouteMode.onQuota, label: "On quota"),
            ])

            if !supported, settings.mode != .off {
                Text(L10n.tr("This agent cannot go through OmniRoute yet. Pick Claude Code, Codex or OpenCode, or turn it off."))
                    .font(.caption).foregroundStyle(Palette.warning)
            }

            switch settings.mode {
            case .off:
                Text(L10n.tr("The bot uses its own agent and account."))
                    .font(.caption).foregroundStyle(Palette.secondary)
            case .now:
                Text(L10n.tr("Every turn goes through OmniRoute from the start. OmniRoute chooses the provider and applies its own fallback."))
                    .font(.caption).foregroundStyle(Palette.secondary)
            case .onQuota:
                Text(L10n.tr("Your account answers first. When it reaches its usage limit, runs out of credits or is rate limited, the bot continues on OmniRoute in the same chat, and comes back when the limit resets."))
                    .font(.caption).foregroundStyle(Palette.secondary)
            }

            if settings.mode != .off {
                if models.isEmpty {
                    TextField(L10n.tr("Model or combo"), text: Binding(
                        get: { settings.model ?? "" },
                        set: { text in
                            let trimmed = text.trimmingCharacters(in: .whitespaces)
                            draft.omniroute = OmniRouteSettings(mode: settings.mode, model: trimmed.isEmpty ? nil : trimmed,
                                                                 autostart: settings.autostart)
                        }
                    ), prompt: Text("auto"))
                        .textFieldStyle(.plain)
                        .padding(.horizontal, 14)
                        .padding(.vertical, 11)
                        .background(Palette.background, in: RoundedRectangle(cornerRadius: 12, style: .continuous))
                } else {
                    // The gateway's own ids; "auto" keeps its habit of letting OmniRoute choose.
                    HStack(spacing: 8) {
                        ChoicePicker(selection: settings.model ?? "auto", options: [("auto", "auto")]
                            + models.map { (id: $0, label: $0) }) { picked in
                            modelsError = nil
                            draft.omniroute = OmniRouteSettings(mode: settings.mode,
                                                                model: picked == "auto" ? nil : picked,
                                                                autostart: settings.autostart)
                        }
                        Spacer(minLength: 0)
                    }
                }
                HStack(spacing: 8) {
                    if loadingModels {
                        Spinner()
                    } else {
                        Button(L10n.tr("Load models")) { Task { await loadModels() } }
                            .buttonStyle(SecondaryButtonStyle())
                            .controlSize(.small)
                    }
                    if !models.isEmpty {
                        Button(L10n.tr("Type it")) {
                            models = []
                            modelsError = nil
                        }
                        .buttonStyle(SecondaryButtonStyle())
                        .controlSize(.small)
                    }
                }
                if let modelsError {
                    Text(modelsError).font(.caption).foregroundStyle(Palette.warning)
                }

                SwitchRow(L10n.tr("Start it when needed"),
                          detail: L10n.tr("The host starts OmniRoute the first time a routed turn needs it."),
                          isOn: Binding(
                            get: { settings.autostart },
                            set: { on in draft.omniroute = OmniRouteSettings(mode: settings.mode, model: settings.model, autostart: on) }
                          ))

                if let status {
                    Text(keyLine(status))
                        .font(.caption)
                        .foregroundStyle(status.keySaved && status.keyWorks == false ? Palette.danger : Palette.secondary)
                    Text(engineLine(status)).font(.caption).foregroundStyle(Palette.tertiary)
                    if let error = status.error {
                        Text(error).font(.caption).foregroundStyle(Palette.danger)
                    }
                }

                Text(L10n.tr("OmniRoute routes to third-party providers with their own terms. Codync does not create accounts or bypass their limits."))
                    .font(.caption).foregroundStyle(Palette.tertiary)
            }

            if let failure {
                Text(failure).font(.caption).foregroundStyle(Palette.danger)
            }
        }
        .task { await refresh() }
    }

    private var mode: Binding<OmniRouteMode> {
        Binding(
            get: { settings.mode },
            set: { next in
                guard supported || next == .off else {
                    failure = L10n.tr("This agent cannot go through OmniRoute yet.")
                    return
                }
                failure = nil
                draft.omniroute = OmniRouteSettings(mode: next, model: settings.model, autostart: settings.autostart)
            }
        )
    }

    private func loadModels() async {
        guard !loadingModels else { return }
        loadingModels = true
        modelsError = nil
        do {
            let answer = try await model.omnirouteModels()
            models = answer.models
            modelsError = answer.error
            // A saved combo the gateway no longer lists would otherwise fall back to auto silently.
            if let saved = settings.model, !answer.models.isEmpty, !answer.models.contains(saved) {
                modelsError = L10n.tr("The saved model “{model}” is not in the list any more.")
                    .replacingOccurrences(of: "{model}", with: saved)
            }
        } catch {
            models = []
            modelsError = error.localizedDescription
        }
        loadingModels = false
    }

    private var stateLine: String {
        guard let status else { return "" }
        if !status.installed && status.answering != true { return L10n.tr("Not installed") }
        if status.running { return L10n.tr("Running") }
        if status.starting { return L10n.tr("Starting") }
        if status.answering == true { return L10n.tr("Answering") }
        return L10n.tr("Stopped")
    }

    private func keyLine(_ status: OmniRouteStatus) -> String {
        guard status.keySaved else { return L10n.tr("Set the OmniRoute key on the computer.") }
        return status.keyWorks == false
            ? L10n.tr("Saved, but OmniRoute did not accept it.")
            : L10n.tr("The key is saved on this computer.")
    }

    private func engineLine(_ status: OmniRouteStatus) -> String {
        if !status.installed && status.answering != true { return L10n.tr("OmniRoute is not installed on this computer.") }
        if status.running {
            let template = status.external
                ? L10n.tr("Running on {url} (started outside Codync).")
                : L10n.tr("Running on {url}.")
            return template.replacingOccurrences(of: "{url}", with: status.url)
        }
        // Something holds the port but hasn't proved it is OmniRoute: the key never goes to it.
        if status.answering == true {
            return L10n.tr("Something answers on {url} but is not confirmed as OmniRoute.")
                .replacingOccurrences(of: "{url}", with: status.url)
        }
        if status.starting {
            return L10n.tr("Starting on 127.0.0.1:{port}…")
                .replacingOccurrences(of: "{port}", with: String(status.port))
        }
        return L10n.tr("Stopped. It starts when a routed turn needs it.")
    }

    private func refresh() async {
        guard model.connection == .online else { return }
        do { status = try await model.client?.omnirouteStatus() } catch { failure = error.localizedDescription }
    }
}
