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
    @State private var comparing = false
    @State private var leftAt = "0"
    @State private var rightAt = "0"
    @State private var diff: (rows: [ArtifactDiffRow], truncated: Bool)?
    @State private var diffError: String?

    var body: some View {
        VStack(spacing: 0) {
            ModalHeader(comparing ? "Compare versions" : "Versions") {
                if busy { Spinner() }
            }
            CardForm {
                if comparing {
                    compareBody
                } else {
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
        }
        .background(Palette.background)
        .presentationDetents([.medium, .large])
        .task(id: artifact.id) { await load() }
        .task(id: "\(comparing)/\(leftAt)/\(rightAt)/\(artifact.id)") { await compare() }
        .codyncDialog("Restore this version?", isPresented: Binding(get: { restoring != nil }, set: { if !$0 { restoring = nil } }),
                      message: "The version shown now is kept as a version too, so this can be undone.") {
            [DialogAction("Restore") { restore() }]
        }
    }

    /// Two versions, side by side: each line's number and words, with what changed marked.
    @ViewBuilder private var compareBody: some View {
        CardSection {
            Button(L10n.tr("Back to versions")) { comparing = false }
                .buttonStyle(.secondary)
            ChoicePicker(selection: $leftAt, options: choices)
            ChoicePicker(selection: $rightAt, options: choices)
        }
        if let diff {
            if diff.truncated {
                Text(L10n.tr("Large documents: the two ends and the first changed lines are compared."))
                    .font(.caption2)
                    .foregroundStyle(Palette.tertiary)
            }
            ScrollView {
                LazyVStack(spacing: 0) {
                    ForEach(diff.rows) { row in
                        HStack(alignment: .top, spacing: 0) {
                            diffLine(row.left, row.leftText, row.kind == .remove || row.kind == .change ? Palette.removed : nil)
                            Divider()
                            diffLine(row.right, row.rightText, row.kind == .add || row.kind == .change ? Palette.added : nil)
                        }
                    }
                }
            }
            .frame(maxHeight: 360)
            .background(Palette.surface, in: RoundedRectangle(cornerRadius: 10, style: .continuous))
        }
        if let diffError {
            Text(L10n.tr(diffError)).font(.caption).foregroundStyle(Palette.danger).textSelection(.enabled)
        }
    }

    private func diffLine(_ number: Int?, _ text: String?, _ tint: Color?) -> some View {
        HStack(alignment: .top, spacing: 4) {
            Text(number.map(String.init) ?? "")
                .font(.caption2.monospaced())
                .foregroundStyle(Palette.tertiary)
                .frame(width: 24, alignment: .trailing)
            Text(text ?? "")
                .font(.caption2.monospaced())
                .foregroundStyle(Palette.text)
                .textSelection(.enabled)
                .frame(maxWidth: .infinity, alignment: .leading)
        }
        .padding(.vertical, 1)
        .padding(.horizontal, 4)
        .background((tint ?? .clear).opacity(tint == nil ? 0 : 0.12))
    }

    /// A version shown now is "0"; another is its `at`.
    private var choices: [(id: String, label: String)] {
        [("0", L10n.tr("Version shown now"))]
            + (versions ?? []).map { (id: String($0.at), label: "\($0.date.formatted(.relative(presentation: .named))) · \($0.title)") }
    }

    private func compare() async {
        guard comparing else { return }
        do {
            let before = leftAt == "0" ? try await model.artifactHTML(artifact) : try await model.artifactVersionHTML(artifact, at: Int64(leftAt) ?? 0)
            let after = rightAt == "0" ? try await model.artifactHTML(artifact) : try await model.artifactVersionHTML(artifact, at: Int64(rightAt) ?? 0)
            diff = artifactLineDiff(before, after)
            diffError = nil
        } catch {
            diffError = error.localizedDescription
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
            Button(L10n.tr("Compare")) {
                leftAt = String(version.at)
                rightAt = "0"
                comparing = true
            }
            .buttonStyle(.secondary)
            Button(L10n.tr("Restore")) { restoring = version }
                .buttonStyle(.secondary)
                .disabled(busy)
        }
    }

    private func detail(_ version: ArtifactVersion) -> String {
        let size = ByteCountFormatter.string(fromByteCount: version.size, countStyle: .file)
        let turn = version.turn.map { " · " + L10n.tr("Turn {n}").replacingOccurrences(of: "{n}", with: $0.formatted()) } ?? ""
        return "\(version.date.formatted(.relative(presentation: .named))) · \(size)\(turn)"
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
