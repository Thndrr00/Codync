import CodyncKit
import Foundation
import SwiftUI

/// An artifact's anchored comments, newest first: what to change at one node (a CSS selector) or on the page, and a box
/// to add one. The bot reads them as surgical edits (`read_artifact_comments`).
struct ArtifactCommentsSheet: View {
    let artifact: Artifact
    @Environment(BotStore.self) private var model
    @State private var comments: [ArtifactComment]?
    @State private var text = ""
    @State private var selector = ""
    @State private var busy = false
    @State private var error: String?

    private var trimmed: String { text.trimmingCharacters(in: .whitespacesAndNewlines) }

    var body: some View {
        VStack(spacing: 0) {
            ModalHeader("Comments") {
                if busy { Spinner() }
            }
            CardForm {
                CardSection {
                    if let comments {
                        if comments.isEmpty {
                            Text(L10n.tr("No comments yet. Point at a node and say what to change."))
                                .font(.subheadline)
                                .foregroundStyle(Palette.secondary)
                        } else {
                            ForEach(comments) { comment in row(comment) }
                        }
                    } else if error == nil {
                        Spinner(size: 20).frame(maxWidth: .infinity)
                    }
                }
                CardSection("Add a comment") {
                    TextField("What to change here", text: $text, axis: .vertical)
                        .lineLimit(2...5)
                    TextField("Paste selector (optional), e.g. #pricing .card", text: $selector)
                        .font(.body.monospaced())
                        .textInputAutocapitalization(.never)
                        .autocorrectionDisabled()
                }
                HStack {
                    Spacer(minLength: 0)
                    Button(busy ? "Adding…" : "Add comment") { add() }
                        .buttonStyle(.primary)
                        .disabled(busy || trimmed.isEmpty)
                }
                if let error {
                    Text(L10n.tr(error)).font(.caption).foregroundStyle(Palette.danger).textSelection(.enabled)
                }
            }
            .textFieldStyle(.plain)
        }
        .background(Palette.background)
        .presentationDetents([.medium, .large])
        .task(id: artifact.id) { await load() }
    }

    /// One comment: its text, the node it points at, and how long ago.
    private func row(_ comment: ArtifactComment) -> some View {
        VStack(alignment: .leading, spacing: 3) {
            Text(comment.text).foregroundStyle(Palette.text)
            HStack(spacing: 8) {
                Text(comment.selector).font(.caption2.monospaced()).foregroundStyle(Palette.tertiary).lineLimit(1)
                Spacer(minLength: 0)
                Text(comment.date.formatted(.relative(presentation: .named)))
                    .font(.caption2)
                    .foregroundStyle(Palette.tertiary)
            }
        }
    }

    private func load() async {
        do {
            comments = try await model.artifactComments(artifact)
            error = nil
        } catch {
            self.error = error.localizedDescription
        }
    }

    private func add() {
        guard !busy, !trimmed.isEmpty else { return }
        busy = true
        Task {
            do {
                _ = try await model.addArtifactComment(artifact, selector: selector.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
                                                       ? "body" : selector.trimmingCharacters(in: .whitespacesAndNewlines),
                                                       text: trimmed)
                text = ""
                selector = ""
                error = nil
                await load()
            } catch {
                self.error = error.localizedDescription
            }
            busy = false
        }
    }
}
