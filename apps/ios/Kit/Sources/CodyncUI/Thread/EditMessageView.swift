import CodyncKit
import SwiftUI

/// Editing one of the user's own messages, with every earlier version kept: compare a version with the current
/// text (`messageEditDiff`) and restore it as the newest one (`restoreMessage`).
struct EditMessageView: View {
    let entry: Entry
    var onSaved: (() -> Void)?
    @Environment(BotStore.self) private var model
    @Environment(\.dismiss) private var dismiss
    @State private var text: String
    @State private var versions: [MessageVersion] = []
    @State private var current: UInt32 = 1
    @State private var diff: (from: UInt32, to: UInt32, text: String)?
    @State private var busy = false
    @State private var error: String?

    init(entry: Entry, onSaved: (() -> Void)? = nil) {
        self.entry = entry
        self.onSaved = onSaved
        _text = State(initialValue: entry.data.text ?? "")
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            ModalHeader(title: { Text("Edit message") }, trailing: { IconButton("Close", systemImage: "xmark") { dismiss() } })
            TextEditor(text: $text)
                .font(.body)
                .scrollContentBackground(.hidden)
                .padding(10)
                .frame(minHeight: 120)
                .background(Palette.surface, in: RoundedRectangle(cornerRadius: 12, style: .continuous))
                .accessibilityLabel("Message text")
            if let editedFrom = entry.data.editedFrom {
                Text("The bot answered: \(editedFrom)").font(.caption2).foregroundStyle(Palette.tertiary)
            }
            if let error { Text(error).font(.caption).foregroundStyle(Palette.danger) }
            HStack(spacing: 10) {
                Button("Save") { Task { await save() } }
                    .buttonStyle(.borderedProminent)
                    .disabled(busy || text.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty || text == entry.data.text)
                Button("Cancel") { dismiss() }.buttonStyle(.bordered)
            }
            ScrollView {
                VStack(alignment: .leading, spacing: 6) {
                    Text("History").font(.subheadline.weight(.semibold))
                    if versions.count <= 1 { Text("No earlier versions yet.").font(.footnote).foregroundStyle(Palette.secondary) }
                    ForEach(versions) { version in
                        HStack(spacing: 8) {
                            Text("Version \(version.version)\(version.current ? " · current" : "") · \(version.chars) characters")
                                .font(.footnote)
                            Spacer()
                            if !version.current {
                                Button("Compare") { Task { await compare(version.version) } }
                                    .buttonStyle(.bordered).font(.caption)
                                Button("Restore") { Task { await restore(version.version) } }
                                    .buttonStyle(.bordered).font(.caption)
                            }
                        }
                        Divider()
                    }
                    if let diff {
                        HStack {
                            Text("Versions \(diff.from) → \(diff.to)").font(.footnote.weight(.semibold))
                            Spacer()
                            Button("Close diff") { self.diff = nil }.buttonStyle(.bordered).font(.caption)
                        }
                        Text(diff.text.isEmpty ? "No line changed." : diff.text)
                            .font(.system(.caption, design: .monospaced))
                            .textSelection(.enabled)
                            .frame(maxWidth: .infinity, alignment: .leading)
                            .padding(10)
                            .background(Palette.surface, in: RoundedRectangle(cornerRadius: 10, style: .continuous))
                    }
                }
            }
            .frame(maxHeight: 220)
        }
        .padding(16)
        .task { await load() }
    }

    private func save() async {
        guard !busy else { return }
        busy = true; error = nil
        defer { busy = false }
        do {
            let saved = try await model.withLink { try await $0.editMessage(botId: entry.botId, entryId: entry.id, text: text) }
            model.upsert(saved)
            onSaved?()
            dismiss()
        } catch { self.error = error.localizedDescription }
    }

    private func load() async {
        do {
            let answer = try await model.withLink { try await $0.messageEdits(botId: entry.botId, entryId: entry.id) }
            versions = answer.versions
            current = answer.current
        } catch { self.error = error.localizedDescription }
    }

    private func compare(_ version: UInt32) async {
        do {
            let text = try await model.withLink { try await $0.messageEditDiff(botId: entry.botId, entryId: entry.id, from: version, to: current) }
            diff = (version, current, text)
        } catch { self.error = error.localizedDescription }
    }

    private func restore(_ version: UInt32) async {
        guard !busy else { return }
        busy = true; error = nil
        defer { busy = false }
        do {
            let saved = try await model.withLink { try await $0.restoreMessage(botId: entry.botId, entryId: entry.id, version: version) }
            model.upsert(saved)
            onSaved?()
            dismiss()
        } catch { self.error = error.localizedDescription }
    }
}

/// Answers a message in a thread of its own (a branch seeded with it): the main chat keeps one line for the thread, and
/// when it closes the person gets one aggregated alert.
struct ThreadReplyView: View {
    let entry: Entry
    var onOpened: ((String) -> Void)?
    @Environment(BotStore.self) private var model
    @Environment(\.dismiss) private var dismiss
    @State private var text = ""
    @State private var busy = false
    @State private var error: String?

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            ModalHeader(title: { Text("Reply in a thread") }, trailing: { IconButton("Close", systemImage: "xmark") { dismiss() } })
            QuoteLine(text: entry.data.text ?? "")
            TextEditor(text: $text)
                .font(.body)
                .scrollContentBackground(.hidden)
                .padding(10)
                .frame(minHeight: 100)
                .background(Palette.surface, in: RoundedRectangle(cornerRadius: 12, style: .continuous))
                .accessibilityLabel("Thread reply")
            if let error { Text(error).font(.caption).foregroundStyle(Palette.danger) }
            HStack(spacing: 10) {
                Button("Reply in thread") { Task { await send() } }
                    .buttonStyle(.borderedProminent)
                    .disabled(busy || text.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)
                Button("Cancel") { dismiss() }.buttonStyle(.bordered)
            }
        }
        .padding(16)
    }

    private func send() async {
        guard !busy else { return }
        busy = true; error = nil
        defer { busy = false }
        do {
            let branch = try await model.withLink { try await $0.replyInThread(botId: entry.botId, entryId: entry.id, text: text.trimmingCharacters(in: .whitespacesAndNewlines)) }
            onOpened?("branch:\(branch.id)")
            dismiss()
        } catch { self.error = error.localizedDescription }
    }
}
