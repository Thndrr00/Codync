import CodyncKit
import SwiftUI

struct SavedRepliesView: View {
    let botId: String
    let draft: String
    let insert: (String) -> Void
    @Environment(BotStore.self) private var store
    @Environment(\.dismiss) private var dismiss
    @State private var model = SavedRepliesModel()
    @State private var query = ""
    @State private var name = ""
    @State private var text = ""
    @State private var global = false
    @State private var editing: String?
    /// The expanded text of the reply being previewed (the one being edited, or the one under "Preview").
    @State private var preview: String?
    @State private var previewError: String?

    var body: some View {
        VStack(spacing: 0) {
            ModalHeader("Saved replies")
            CardForm {
                CardSection {
                    TextField("Search saved replies", text: $query).textFieldStyle(.plain)
                    if model.busy { Text("Loading…").foregroundStyle(Palette.secondary) }
                    if let error = model.error {
                        Text(error).foregroundStyle(Palette.danger)
                        Button("Retry") { Task { _ = await model.request(store, bot: botId) } }.buttonStyle(.secondary)
                    }
                    if !model.busy && model.error == nil && model.replies.isEmpty {
                        Text("No saved replies yet. Save text, a prompt, or code below.").foregroundStyle(Palette.secondary)
                    }
                    SavedReplyVariablesHint()
                    ForEach(model.replies.filter { query.isEmpty || $0.name.localizedCaseInsensitiveContains(query) || $0.text.localizedCaseInsensitiveContains(query) }) { reply in
                        HStack {
                            Button { insertExpanded(reply.text) } label: {
                                VStack(alignment: .leading) {
                                    Text(reply.name)
                                    Text(reply.botId == nil ? "Global" : "This bot").font(.caption).foregroundStyle(Palette.secondary)
                                }
                            }.buttonStyle(.plain).disabled(model.busy)
                            Spacer()
                            IconButton("Preview", systemImage: "eye") { previewExpanded(reply.text) }
                            IconButton("Edit", systemImage: "pencil") { editing = reply.id; name = reply.name; text = reply.text; global = reply.botId == nil; preview = nil }
                            IconButton("Delete", systemImage: "trash") {
                                Task { _ = await model.request(store, bot: botId, method: "deleteReply", fields: ["id": reply.id]) }
                            }.disabled(model.busy)
                        }
                    }
                }
                if let preview {
                    CardSection("Preview") {
                        Text(preview).font(.body).foregroundStyle(Palette.text).textSelection(.enabled)
                        Text("Variables: {{bot}}, {{computer}}, {{date}}, {{time}}, {{datetime}}").font(.caption).foregroundStyle(Palette.secondary)
                    }
                } else if let previewError {
                    Text(previewError).font(.caption).foregroundStyle(Palette.danger)
                }
                CardSection(editing == nil ? "Save reply" : "Edit reply") {
                    TextField("Reply name", text: $name).textFieldStyle(.plain)
                    TextField("Reply text", text: $text, axis: .vertical).lineLimit(3...10).textFieldStyle(.plain)
                    Toggle("Available to every bot on this computer", isOn: $global).toggleStyle(.codync)
                    HStack(spacing: 8) {
                        Button(editing == nil ? "Save reply" : "Update reply") { Task { await save() } }
                            .buttonStyle(.primary).disabled(model.busy || name.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty || text.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)
                        if editing != nil || !text.isEmpty {
                            Button("Preview") { previewExpanded(text) }.buttonStyle(.secondary).disabled(text.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)
                        }
                        if editing != nil { Button("Cancel edit") { editing = nil; name = ""; text = ""; preview = nil }.buttonStyle(.secondary) }
                    }
                }
            }
        }
        .task { text = draft.hasPrefix("/") ? "" : draft; _ = await model.request(store, bot: botId) }
    }

    /// Inserts the reply with its variables filled, so `{{bot}}` reads as this bot's name in the composer.
    private func insertExpanded(_ raw: String) {
        Task {
            if let expanded = try? await store.withLink({ try await $0.expandSavedReply(botId: botId, text: raw) }) {
                insert(expanded.text)
            } else {
                // An older host has no expansion: insert the text as saved.
                insert(raw)
            }
            dismiss()
        }
    }

    private func previewExpanded(_ raw: String) {
        previewError = nil
        Task {
            do {
                let expanded = try await store.withLink { try await $0.expandSavedReply(botId: botId, text: raw) }
                preview = expanded.text
            } catch {
                previewError = error.localizedDescription
            }
        }
    }

    private func save() async {
        var fields = ["name": name, "text": text, "scope": global ? "global" : "bot"]
        if let editing { fields["id"] = editing }
        if await model.request(store, bot: botId, method: "saveReply", fields: fields) { editing = nil; name = ""; text = ""; preview = nil }
    }
}
