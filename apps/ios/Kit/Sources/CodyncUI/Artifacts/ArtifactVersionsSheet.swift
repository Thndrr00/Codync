import CodyncKit
import SwiftUI

/// An artifact's saved versions (Grok Bot's version history), newest first: when it was published, how big it was, and
/// Restore, which asks first. A restore saves the state it replaces as a version too, so it can be undone.
struct ArtifactVersionsSheet: View {
    let artifact: Artifact
    /// A restore went through: the Library reads again.
    var restored: () -> Void = {}
    @Environment(BotStore.self) private var model
    @State private var versions: [ArtifactVersion]?
    @State private var error: String?
    @State private var restoring: ArtifactVersion?
    @State private var busy = false

    var body: some View {
        VStack(spacing: 0) {
            ModalHeader("Versions") {
                if busy { Spinner() }
            }
            CardForm {
                CardSection {
                    if let versions {
                        if versions.isEmpty {
                            Text(L10n.tr("No earlier versions yet. Each publish keeps the one it replaces."))
                                .font(.subheadline)
                                .foregroundStyle(Palette.secondary)
                        } else {
                            ForEach(versions) { version in row(version) }
                        }
                    } else if error == nil {
                        Spinner(size: 20).frame(maxWidth: .infinity)
                    }
                }
                if let error {
                    Text(L10n.tr(error)).font(.caption).foregroundStyle(Palette.danger).textSelection(.enabled)
                }
            }
        }
        .background(Palette.background)
        .presentationDetents([.medium, .large])
        .task(id: artifact.id) { await load() }
        .codyncDialog("Restore this version?", isPresented: Binding(get: { restoring != nil }, set: { if !$0 { restoring = nil } }),
                      message: "The version shown now is kept as a version too, so this can be undone.") {
            [DialogAction("Restore") { restore() }]
        }
    }

    /// One version: its title, when and how big, and Restore.
    private func row(_ version: ArtifactVersion) -> some View {
        HStack(spacing: 12) {
            VStack(alignment: .leading, spacing: 2) {
                Text(version.title).foregroundStyle(Palette.text).lineLimit(1)
                Text(detail(version)).font(.caption).foregroundStyle(Palette.secondary)
            }
            Spacer(minLength: 8)
            Button(L10n.tr("Restore")) { restoring = version }
                .buttonStyle(.secondary)
                .disabled(busy)
        }
    }

    private func detail(_ version: ArtifactVersion) -> String {
        let size = ByteCountFormatter.string(fromByteCount: version.size, countStyle: .file)
        return "\(version.date.formatted(.relative(presentation: .named))) · \(size)"
    }

    private func load() async {
        do {
            versions = try await model.artifactVersions(artifact)
            error = nil
        } catch {
            self.error = error.localizedDescription
        }
    }

    private func restore() {
        guard let target = restoring, !busy else { return }
        busy = true
        Task {
            do {
                try await model.restoreArtifact(artifact, at: target.at)
                restoring = nil
                restored()
                // The restored state is a version of its own now.
                await load()
            } catch {
                self.error = error.localizedDescription
            }
            busy = false
        }
    }
}
