import CodyncKit
import SwiftUI

/// A voice call's line in the chat: its title (written once the call ends) and length; tapping it opens the call.
struct CallLineRow: View {
    let entry: Entry
    let open: () -> Void

    var body: some View {
        let title = L10n.tr(entry.data.text ?? "Voice chat")
        let length = entry.data.callSeconds.map { String(format: " · %02d:%02d", $0 / 60, $0 % 60) } ?? ""
        Button(action: open) {
            HStack(spacing: 6) {
                Image(systemName: "waveform").foregroundStyle(Palette.secondary)
                Text(title).foregroundStyle(Palette.text)
                Text(length).monospacedDigit().foregroundStyle(Palette.secondary)
                Image(systemName: "chevron.right").font(.caption2).foregroundStyle(Palette.tertiary)
            }
            .font(.footnote)
            .lineLimit(1)
            .padding(.vertical, 6)
            .frame(maxWidth: .infinity)
            .contentShape(Rectangle())
        }
        .buttonStyle(PressScale())
        .accessibilityLabel("\(title)\(length)")
        .accessibilityHint("Opens the call")
    }
}

/// What a voice call said, oldest first: the user's and the voice's words, and the messages it carried to the bot
/// and back, which the chat itself leaves out.
struct CallConversationView: View {
    let line: Entry
    @Environment(BotStore.self) private var model
    /// The call's own messages, which the chat this device holds may not reach back to; nil while they load.
    @State private var fetched: [Entry]?
    @State private var error: String?

    var body: some View {
        let entry = model.chat(line.botId).first { $0.id == line.id } ?? line
        let messages = model.chat(line.botId).withCallEntries(fetched ?? []).callConversation(entry)
        VStack(spacing: 0) {
            ModalHeader(entry.data.text ?? "Voice chat")
            ScrollView {
                LazyVStack(alignment: .leading, spacing: 10) {
                    if let error {
                        Text(L10n.tr(error)).font(.footnote).foregroundStyle(Palette.danger)
                            .frame(maxWidth: .infinity).padding(.top, 24)
                    } else if fetched == nil, line.data.call != nil {
                        Spinner(size: 14).frame(maxWidth: .infinity).padding(.top, 24)
                            .accessibilityLabel(L10n.tr("Loading the call"))
                    } else if messages.isEmpty {
                        Text(L10n.tr("Nothing was said on this call.")).font(.footnote).foregroundStyle(Palette.tertiary)
                            .frame(maxWidth: .infinity).padding(.top, 24)
                    }
                    ForEach(Array(messages.enumerated()), id: \.offset) { _, message in row(message) }
                    CallRecordView(botId: line.botId, line: entry)
                }
                .padding(.horizontal, 16)
                .padding(.bottom, 12)
            }
            .defaultScrollAnchor(.bottom)
        }
        .background(Palette.background)
        .task(id: line.id) {
            guard let call = line.data.call else { return }
            do {
                fetched = try await model.callEntries(line.botId, call: call)
            } catch {
                fetched = []
                self.error = error.localizedDescription
            }
        }
    }

    @ViewBuilder private func row(_ message: CallMessage) -> some View {
        callRow(message)
    }
}

/// What the call decided and left to do, and the user's own notes, which never touch the transcript.
private struct CallRecordView: View {
    let botId: String
    let line: Entry
    @Environment(BotStore.self) private var model
    @State private var draft: String?
    @State private var state: SaveState = .idle

    private enum SaveState { case idle, saving, saved, failed }

    private var notes: String { draft ?? line.data.callNotes ?? "" }
    private var saved: String { (line.data.callNotes ?? "").trimmingCharacters(in: .whitespacesAndNewlines) }

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            if let summary = line.data.callSummary {
                block("Summary") {
                    MarkdownText(summary).equatable()
                }
            }
            if let actions = line.data.callActions, !actions.isEmpty {
                block("Actions") {
                    VStack(alignment: .leading, spacing: 5) {
                        ForEach(Array(actions.enumerated()), id: \.offset) { _, action in
                            HStack(alignment: .top, spacing: 6) {
                                Image(systemName: "circle.fill").font(.system(size: 4)).padding(.top, 6)
                                    .foregroundStyle(Palette.tertiary)
                                Text(action).font(.footnote).foregroundStyle(Palette.text)
                                    .fixedSize(horizontal: false, vertical: true)
                            }
                        }
                    }
                }
            }
            block("Your notes") {
                VStack(alignment: .leading, spacing: 8) {
                    TextEditor(text: Binding(
                        get: { notes },
                        set: { draft = $0; state = .idle }
                    ))
                    .font(.body)
                    .scrollContentBackground(.hidden)
                    .frame(minHeight: 76)
                    .padding(7)
                    .background(Palette.background, in: RoundedRectangle(cornerRadius: 12, style: .continuous))
                    .accessibilityLabel("Call notes")
                    HStack(spacing: 8) {
                        Button(state == .saving ? "Saving…" : "Save notes") { Task { await save() } }
                            .buttonStyle(.secondary)
                            .disabled(state == .saving || notes.trimmingCharacters(in: .whitespacesAndNewlines) == saved)
                        Text(stateText).font(.caption).foregroundStyle(state == .failed ? Palette.danger : Palette.tertiary)
                    }
                }
            }
        }
        .padding(12)
        .background(Palette.surface, in: RoundedRectangle(cornerRadius: 16, style: .continuous))
        .onChange(of: line.id) { _, _ in
            draft = nil
            state = .idle
        }
    }

    private var stateText: String {
        switch state {
        case .saved: L10n.tr("Saved on this computer.")
        case .failed: L10n.tr("The notes could not be saved.")
        case .idle, .saving: ""
        }
    }

    private func save() async {
        state = .saving
        do {
            _ = try await model.setCallNotes(botId, entryId: line.id, notes: notes)
            draft = nil
            state = .saved
        } catch {
            state = .failed
        }
    }

    @ViewBuilder private func block(_ title: String, @ViewBuilder content: () -> some View) -> some View {
        VStack(alignment: .leading, spacing: 5) {
            Text(L10n.tr(title)).font(.caption).fontWeight(.semibold).foregroundStyle(Palette.tertiary)
            content()
        }
    }
}

private extension CallConversationView {
    @ViewBuilder func callRow(_ message: CallMessage) -> some View {
        switch message.speaker {
        case .user:
            Text(message.text)
                .padding(.horizontal, 14).padding(.vertical, 9)
                .background(Palette.bubbleUser, in: RoundedRectangle(cornerRadius: 18, style: .continuous))
                .frame(maxWidth: .infinity, alignment: .trailing)
                .padding(.leading, 40)
        case .voice:
            Text(message.text)
                .foregroundStyle(Palette.secondary)
                .frame(maxWidth: .infinity, alignment: .leading)
                .padding(.trailing, 40)
        case .voiceToBot:
            Label(message.text, systemImage: "arrow.turn.down.right")
                .font(.footnote)
                .foregroundStyle(Palette.secondary)
                .frame(maxWidth: .infinity, alignment: .leading)
        case .bot:
            MarkdownText(message.text)
                .equatable()
                .padding(.horizontal, 16).padding(.vertical, 10)
                .background(Palette.bubbleAgent, in: RoundedRectangle(cornerRadius: 22, style: .continuous))
                .frame(maxWidth: .infinity, alignment: .leading)
                .padding(.trailing, 40)
        }
    }
}
