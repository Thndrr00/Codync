import CodyncKit
import SwiftUI

/// The computer's X account: who answers there, and the account itself (host/src/x). Signing in
/// opens the X page in the browser on the computer; the sheet waits and reads the account again.
/// Nothing here holds a token.
public struct XSheet: View {
    @Environment(BotStore.self) private var store
    @State private var status: XStatus?
    @State private var agent = ""
    @State private var clientId = ""
    @State private var waiting = false
    @State private var busy = false
    @State private var error: String?
    @State private var loaded = false

    public init() {}

    public var body: some View {
        VStack(spacing: 0) {
            ModalHeader("X")
            CardForm {
                stateSection
                if let error {
                    Text(L10n.tr(error)).font(.caption).foregroundStyle(Palette.danger)
                }
            }
        }
        .background(Palette.background)
        // The sign-in finishes in the computer's browser, so the account is read again while this is open.
        .task {
            while !Task.isCancelled {
                await read()
                try? await Task.sleep(for: .milliseconds(1500))
            }
        }
        .animation(Motion.layout, value: status)
    }

    private var signedIn: Bool { status?.configured == true }

    /// What the poller last said went wrong. The account still reads as connected, so this is said
    /// rather than leaving the sheet looking healthy while nothing is answered.
    private var pollerFailure: String? {
        guard let state = status?.state, state.hasPrefix("error: ") else { return nil }
        return String(state.dropFirst("error: ".count))
    }

    private var bots: [(id: String, label: String)] {
        // A group has no agent of its own, and an external CLI has none to run here.
        store.bots.values.filter { !$0.isGroup && $0.backend != "external" }
            .sorted { $0.name.localizedStandardCompare($1.name) == .orderedAscending }.map { ($0.id, $0.name) }
    }

    @ViewBuilder private var stateSection: some View {
        if !loaded {
            CardSection {
                HStack(spacing: 8) { Spinner(); Text(L10n.tr("Checking the X account…")).foregroundStyle(Palette.secondary) }
            }
        } else if signedIn {
            CardSection(footer: "The agent answers replies to your posts that mention it. It never posts, likes or follows on its own.") {
                VStack(alignment: .leading, spacing: 4) {
                    Text(status?.handle ?? L10n.tr("Connected")).foregroundStyle(Palette.text)
                    Text(agentLine).font(.caption).foregroundStyle(Palette.secondary)
                }
                ValueRow("Agent") {
                    ChoicePicker(selection: $agent, options: bots, fill: Palette.bubbleUser)
                }
                .onChange(of: agent) { _, choice in
                    guard !choice.isEmpty, choice != (status?.agentId ?? "") else { return }
                    act { status = try await store.ready().setXAgent(agentId: choice); agent = status?.agentId ?? choice }
                }
                Button("Sign out") {
                    act { status = try await store.ready().xSignOut(); waiting = false }
                }
                .buttonStyle(.secondary)
                .disabled(busy)
                if waiting {
                    Text(L10n.tr("Finish signing in in the browser on this computer."))
                        .font(.caption)
                        .foregroundStyle(Palette.secondary)
                }
                if let pollerFailure {
                    Text(L10n.tr("X stopped answering: {reason}").replacingOccurrences(of: "{reason}", with: pollerFailure))
                        .font(.caption)
                        .foregroundStyle(Palette.secondary)
                }
            }
        } else {
            CardSection(footer: "X adds one agent to this computer. Reply to any post and mention your bot with what you want: summarize it, translate it, draft a reply. The answer comes back as a reply on X; the agent never posts, likes or follows on its own.") {
                ValueRow("Agent") {
                    ChoicePicker(selection: $agent, options: bots, fill: Palette.bubbleUser)
                }
                if bots.isEmpty {
                    Text(L10n.tr("Add a bot first.")).font(.caption).foregroundStyle(Palette.secondary)
                }
                VStack(alignment: .leading, spacing: 8) {
                    Text(L10n.tr("The X app's OAuth 2.0 client id")).font(.caption).foregroundStyle(Palette.secondary)
                    TextField("", text: $clientId)
                        .textFieldStyle(.plain)
                        .plainTextInput()
                        .textInputAutocapitalization(.never)
                        .autocorrectionDisabled()
                        .padding(.horizontal, 14)
                        .frame(height: 38)
                        .background(Palette.bubbleUser, in: Capsule())
                    Text(L10n.tr("From the X developer portal. The app must allow the loopback address this computer opens."))
                        .font(.caption)
                        .foregroundStyle(Palette.secondary)
                }
                Button(waiting ? "Waiting for the browser…" : "Sign in to X") {
                    act {
                        status = try await store.ready().xSignIn(agentId: agent, clientId: clientId.trimmingCharacters(in: .whitespacesAndNewlines))
                        waiting = status?.configured != true
                    }
                }
                .buttonStyle(.primary)
                .disabled(busy || agent.isEmpty || clientId.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)
                if waiting {
                    Text(L10n.tr("Finish signing in in the browser on this computer."))
                        .font(.caption)
                        .foregroundStyle(Palette.secondary)
                }
            }
        }
    }

    private var agentLine: String {
        guard let name = status?.agentName else { return L10n.tr("Pick the agent that answers on X.") }
        return L10n.tr("Answers with {agent}").replacingOccurrences(of: "{agent}", with: name)
    }

    private func read() async {
        do {
            let next = try await store.ready().xStatus()
            status = next
            if agent.isEmpty { agent = next.agentId ?? "" }
            if next.configured { waiting = false }
        } catch let failure {
            if error == nil { error = failure.localizedDescription }
        }
        loaded = true
    }

    private func act(_ work: @escaping @MainActor () async throws -> Void) {
        guard !busy else { return }
        busy = true
        error = nil
        Task {
            do {
                try await work()
            } catch {
                self.error = error.localizedDescription
            }
            busy = false
        }
    }
}
