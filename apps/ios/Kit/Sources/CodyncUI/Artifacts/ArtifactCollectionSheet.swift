import CodyncKit
import SwiftUI

/// Picking the collections an artifact belongs to (`setCollection`): each row adds or removes it, and a new collection
/// starts with it. A change is saved at once, so closing the sheet keeps what the user did.
struct ArtifactCollectionSheet: View {
    let artifact: Artifact
    /// The chat whose collections these are (a group's own, even for a member's artifact).
    let botId: String
    let collections: [ArtifactCollection]
    /// The list after a change.
    var saved: ([ArtifactCollection]) -> Void = { _ in }
    @Environment(BotStore.self) private var model
    @Environment(\.dismiss) private var dismiss
    @State private var list: [ArtifactCollection] = []
    @State private var name = ""
    @State private var busy = false
    @State private var error: String?

    var body: some View {
        VStack(spacing: 0) {
            ModalHeader("Collections") {
                if busy { Spinner() }
            }
            CardForm {
                CardSection {
                    if list.isEmpty {
                        Text(L10n.tr("No collections yet. Name one below to keep this artifact in it."))
                            .font(.subheadline)
                            .foregroundStyle(Palette.secondary)
                    } else {
                        ForEach(list) { entry in row(entry) }
                    }
                }
                CardSection("New collection") {
                    TextField("Name | state:in_review kind:page", text: $name)
                    HStack {
                        Spacer(minLength: 0)
                        Button("Create") { create() }
                            .buttonStyle(.secondary)
                            .disabled(busy || name.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)
                    }
                }
                if let error {
                    Text(L10n.tr(error)).font(.caption).foregroundStyle(Palette.danger).textSelection(.enabled)
                }
            }
            .textFieldStyle(.plain)
        }
        .background(Palette.background)
        .presentationDetents([.medium, .large])
        .task(id: artifact.id) { list = collections }
    }

    /// One collection: whether this artifact is in it, its count, and Add or Remove.
    private func row(_ entry: ArtifactCollection) -> some View {
        let included = entry.artifactIds.contains(artifact.id)
        return HStack(spacing: 12) {
            Image(systemName: included ? "checkmark.circle.fill" : "rectangle.stack")
                .foregroundStyle(Palette.secondary)
            VStack(alignment: .leading, spacing: 2) {
                Text(entry.name).foregroundStyle(Palette.text).lineLimit(1)
                Text(entry.rules ?? "\(entry.artifactIds.count) \(L10n.tr("artifacts"))").font(.caption).foregroundStyle(Palette.secondary)
            }
            Spacer(minLength: 8)
            Button(L10n.tr(entry.rules != nil ? "Delete" : included ? "Remove" : "Add")) {
                let ids = entry.rules != nil ? [] : included ? entry.artifactIds.filter { $0 != artifact.id } : [artifact.id] + entry.artifactIds
                save(entry.name, ids)
            }
            .buttonStyle(.secondary)
            .disabled(busy)
        }
    }

    private func save(_ name: String, _ ids: [String]) {
        guard !busy else { return }
        busy = true
        Task {
            do {
                list = try await model.setArtifactCollection(botId: botId, name: name, artifactIds: ids)
                error = nil
                saved(list)
            } catch {
                self.error = error.localizedDescription
            }
            busy = false
        }
    }

    private func create() {
        let chosen = name.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !chosen.isEmpty, !busy else { return }
        busy = true
        Task {
            do {
                list = try await model.setArtifactCollection(botId: botId, name: chosen, artifactIds: [artifact.id])
                name = ""
                error = nil
                saved(list)
            } catch {
                self.error = error.localizedDescription
            }
            busy = false
        }
    }
}
