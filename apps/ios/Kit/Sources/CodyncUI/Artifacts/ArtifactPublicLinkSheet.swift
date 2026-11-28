import CodyncKit
import SwiftUI

/// An artifact's public links ("Anyone with the link"): create one, copy its HTTPS URL, or revoke it. The host uploads
/// the version shown now as a snapshot, so a later publish leaves the link unchanged.
struct ArtifactPublicLinkSheet: View {
    let artifact: Artifact
    @Environment(BotStore.self) private var model
    @State private var links: [ArtifactPublicLink]?
    @State private var error: String?
    @State private var days = 7
    @State private var creating = false
    @State private var copied: String?
    @State private var revoking: ArtifactPublicLink?
    /// A create or revoke went through: the list is read again.
    @State private var round = 0

    private static let expiries: [(id: Int, label: String)] = [
        (7, "7 days"),
        (30, "30 days"),
        (90, "90 days"),
    ]

    var body: some View {
        VStack(spacing: 0) {
            ModalHeader("Public link") {
                if creating { Spinner() }
            }
            CardForm {
                CardSection("Anyone with the link",
                            footer: "Anyone with the link can open this version of the artifact. It is served from "
                                + "Codync’s cloud, so it opens even when this computer is offline, until it expires or "
                                + "you revoke it.") {
                    SegmentedChoice(selection: $days, options: Self.expiries)
                    HStack(spacing: 10) {
                        Button(L10n.tr(creating ? "Creating…" : "Create public link")) { create() }
                            .buttonStyle(.primary)
                            .disabled(creating)
                        if copied != nil {
                            Text(L10n.tr("Copied")).font(.caption2).foregroundStyle(Palette.tertiary)
                        }
                    }
                }
                CardSection("Links") {
                    if let links {
                        if links.isEmpty {
                            Text(L10n.tr("No public links yet."))
                                .font(.subheadline)
                                .foregroundStyle(Palette.secondary)
                        } else {
                            ForEach(links) { link in row(link) }
                        }
                    } else if error == nil {
                        Spinner(size: 20).frame(maxWidth: .infinity)
                    }
                    if let error {
                        Text(L10n.tr(error)).font(.caption).foregroundStyle(Palette.danger).textSelection(.enabled)
                    }
                }
                if error != nil, links == nil {
                    HStack {
                        Spacer(minLength: 0)
                        Button(L10n.tr("Refresh")) { round += 1 }
                            .buttonStyle(.secondary)
                    }
                }
            }
        }
        .background(Palette.background)
        .presentationDetents([.medium, .large])
        .task(id: "\(artifact.id)/\(round)") { await load() }
        .codyncDialog("Revoke public link?",
                      isPresented: Binding(get: { revoking != nil }, set: { if !$0 { revoking = nil } }),
                      message: "Anyone with this link will no longer be able to open the artifact. A new link can be made later.") {
            [DialogAction("Revoke link", destructive: true) {
                guard let link = revoking else { return }
                revoke(link)
            }]
        }
    }

    /// One link: its URL while it works, when it expires, and Copy or Revoke.
    private func row(_ link: ArtifactPublicLink) -> some View {
        HStack(spacing: 10) {
            VStack(alignment: .leading, spacing: 2) {
                Text(urlText(link))
                    .font(.callout)
                    .foregroundStyle(Palette.text)
                    .lineLimit(1)
                    .truncationMode(.middle)
                    .textSelection(.enabled)
                Text(stateLine(link)).font(.caption2).foregroundStyle(Palette.tertiary)
            }
            Spacer(minLength: 8)
            if link.state == .active, link.url != nil {
                Button(copied == link.id ? L10n.tr("Copied") : L10n.tr("Copy")) { copy(link) }
                    .buttonStyle(.secondary)
            }
            if link.state != .revoked {
                Button(L10n.tr("Revoke")) { revoking = link }
                    .buttonStyle(.secondary)
            }
        }
    }

    /// The capability URL, only while the link works; expired and revoked links keep no working address.
    private func urlText(_ link: ArtifactPublicLink) -> String {
        if link.state == .active, let url = link.url { return url }
        return L10n.tr("This link no longer works")
    }

    private func stateLine(_ link: ArtifactPublicLink) -> String {
        let when = link.date.formatted(date: .abbreviated, time: .shortened)
        let state = L10n.tr(link.state.label)
        switch link.state {
        case .active:
            return "\(state) · \(L10n.tr("Expires")) \(when)"
        case .expired:
            return "\(state) \(when)"
        case .revoked:
            return state
        }
    }

    private func load() async {
        do {
            links = try await model.artifactPublicLinks(artifact)
            error = nil
        } catch {
            self.error = error.localizedDescription
        }
    }

    private func copy(_ link: ArtifactPublicLink) {
        guard let url = link.url else { return }
        Pasteboard.copy(url)
        copied = link.id
    }

    /// Uploads the version shown now, copies the new URL, and reads the list again.
    private func create() {
        guard !creating else { return }
        creating = true
        error = nil
        copied = nil
        Task {
            do {
                let link = try await model.publishArtifactLink(artifact, days: days)
                Pasteboard.copy(link.url)
                copied = link.id
                round += 1
            } catch {
                self.error = error.localizedDescription
            }
            creating = false
        }
    }

    private func revoke(_ link: ArtifactPublicLink) {
        error = nil
        Task {
            do {
                try await model.revokeArtifactLink(artifact, linkId: link.id)
                if copied == link.id { copied = nil }
                round += 1
            } catch {
                self.error = error.localizedDescription
            }
        }
    }
}
