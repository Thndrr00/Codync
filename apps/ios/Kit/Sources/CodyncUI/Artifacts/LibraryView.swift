import CodyncKit
import SwiftUI

/// A chat's Library (the details sheet's Library tab): the artifacts its bot published and the files shared in it,
/// grouped by when. A row does what tapping it in the chat does; an artifact's menu also renames or shares it.
struct LibraryView: View {
    let botId: String
    /// Opens an artifact in the chat's viewer (the details sheet closes first).
    let openArtifact: (ArtifactTarget) -> Void
    @Environment(BotStore.self) private var model
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    /// The files shared in the chat; its artifacts come from the store, where their events keep them current.
    @State private var files: [ChatLibraryItem] = []
    @State private var loaded = false
    @State private var error: String?
    @State private var renaming: Artifact?
    @State private var sharing: ArtifactFile?
    @State private var viewing: Attachment?
    @State private var versions: Artifact?
    @State private var deleting: Artifact?
    /// A pin or a delete went through: the Library is read again.
    @State private var reload = 0
    @State private var query = ""
    @State private var searchResults: [ArtifactSearchItem] = []
    @State private var collections: [ArtifactCollection] = []
    @State private var collection: String?
    @State private var collecting: Artifact?

    var body: some View {
        let all = files + model.artifacts.artifacts(of: botId).map(ChatLibraryItem.init)
        let found = Dictionary(uniqueKeysWithValues: searchResults.map { ($0.artifactId, $0) })
        let snippetOf: (ChatLibraryItem) -> String? = { item in
            if case .artifact(let artifact) = item.kind { return found[artifact.id]?.snippet }
            return nil
        }
        let searching = !query.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
        let active = collections.first { $0.name == collection }
        let items = all.filter { item in
            guard case .artifact(let artifact) = item.kind else { return !searching && active == nil }
            if searching { return found[artifact.id] != nil }
            if let active { return active.artifactIds.contains(artifact.id) }
            return true
        }
        VStack(alignment: .leading, spacing: 20) {
            SearchField("Search artifacts", text: $query)
            if let error {
                Text(L10n.tr(error)).font(.caption).foregroundStyle(Palette.danger).textSelection(.enabled)
            }
            if !searching, !collections.isEmpty {
                CardSection("Collections") {
                    ForEach(collections) { entry in
                        Button {
                            collection = entry.name == collection ? nil : entry.name
                        } label: {
                            LibraryRow(title: entry.name, detail: "\(entry.artifactIds.count) \(L10n.tr("artifacts"))") {
                                symbol(entry.name == collection ? "rectangle.stack.fill" : "rectangle.stack")
                            }
                        }
                        .buttonStyle(.plain)
                    }
                }
            }
            if !items.isEmpty {
                ForEach(ChatLibraryItem.sections(items), id: \.period) { section in
                    CardSection(section.period.rawValue) {
                        ForEach(section.items) { item in
                            row(item, snippet: snippetOf(item))
                        }
                    }
                }
            } else if loaded {
                empty(searching: searching, collection: active)
            } else {
                Spinner(size: 20).frame(maxWidth: .infinity).padding(.top, 40)
            }
        }
        .animation(Motion.reduced(Motion.fade, reduceMotion), value: loaded)
        .tracked(.screenViewed(.library))
        .task(id: "\(botId)/\(reload)") {
            do {
                files = try await model.loadLibrary(botId)
                collections = (try? await model.artifactCollections(botId: botId)) ?? []
            } catch {
                self.error = error.localizedDescription
            }
            loaded = true
        }
        // The search reads the artifacts' own words after a pause, so each keystroke doesn't read every file.
        .task(id: "search/\(botId)/\(query)") {
            let text = query.trimmingCharacters(in: .whitespacesAndNewlines)
            guard !text.isEmpty else {
                searchResults = []
                return
            }
            try? await Task.sleep(for: .milliseconds(220))
            guard !Task.isCancelled else { return }
            searchResults = (try? await model.searchArtifacts(botId: botId, query: text)) ?? []
        }
        .codyncSheet(item: $renaming) { ArtifactRenameSheet(artifact: $0) }
        .codyncSheet(item: $versions) { ArtifactVersionsSheet(artifact: $0) { reload += 1 } }
        .codyncSheet(item: $collecting) { artifact in
            ArtifactCollectionSheet(artifact: artifact, botId: botId, collections: collections) { collections = $0 }
        }
        .artifactShareSheet($sharing)
        .codyncSheet(item: $viewing) { AttachmentViewer(file: $0, botId: botId) }
        .fileExportSheet(model, botId: botId)
        .codyncDialog("Delete artifact?", isPresented: Binding(get: { deleting != nil }, set: { if !$0 { deleting = nil } }),
                      message: "Its cards stay in the chat. Its versions go too, and this can't be undone.") {
            [DialogAction("Delete artifact", destructive: true) {
                guard let target = deleting else { return }
                remove(target)
            }]
        }
    }

    @ViewBuilder private func row(_ item: ChatLibraryItem, snippet: String?) -> some View {
        switch item.kind {
        case .artifact(let artifact):
            Button { show(artifact) } label: {
                LibraryRow(title: artifact.title,
                           detail: snippet.map { "…\($0)…" } ?? artifact.provenanceLine ?? (artifact.kind == .deck ? L10n.tr("Deck") : L10n.tr("Artifact")),
                           pinned: artifact.pinned) { symbol(ArtifactCard.symbol) }
            }
            .buttonStyle(.plain)
            .contextActions {
                [MenuItem("Open", icon: "arrow.up.forward.square") { show(artifact) },
                 MenuItem("Rename artifact", icon: "pencil") { renaming = artifact },
                 MenuItem("Add to collection", icon: "rectangle.stack.badge.plus") { collecting = artifact },
                 MenuItem("Share artifact", icon: "square.and.arrow.up") { share(artifact) },
                 MenuItem(artifact.pinned ? "Unpin" : "Pin", icon: "pin", divider: true) { pin(artifact) },
                 MenuItem("Versions", icon: "clock.arrow.circlepath") { versions = artifact },
                 MenuItem("Delete artifact", icon: "trash", destructive: true) { deleting = artifact }]
            }
        case .file(let file, let entryId):
            Button { download(file, entryId: entryId) } label: {
                LibraryRow(title: file.name, detail: FileDownloadCard.detail(model.fileDownloads.states[file.id], size: file.size)) {
                    symbol(AttachmentIcon.symbol(file.name))
                }
            }
            .buttonStyle(.plain)
        case .attachment(let file, _) where file.isImage:
            Button { viewing = file } label: {
                LibraryRow(title: file.name) {
                    AttachmentImage(file: file, botId: botId, maxPixels: 120, contentMode: .fill)
                        .frame(width: 36, height: 36)
                        .clipShape(RoundedRectangle(cornerRadius: 8, style: .continuous))
                }
            }
            .buttonStyle(.plain)
        case .attachment(let file, _):
            // Like its chat card, nothing to open on the phone: the agent reads it on the computer.
            LibraryRow(title: file.name, detail: ByteCountFormatter.string(fromByteCount: file.size, countStyle: .file)) {
                symbol(AttachmentIcon.symbol(file.name))
            }
        }
    }

    private func symbol(_ name: String) -> some View {
        Image(systemName: name).font(.system(size: 18)).foregroundStyle(Palette.secondary)
    }

    private func empty(searching: Bool, collection: ArtifactCollection?) -> some View {
        VStack(spacing: 8) {
            Image(systemName: searching ? "magnifyingglass" : "books.vertical").font(.system(size: 34)).foregroundStyle(Palette.tertiary)
            Text(L10n.tr(searching ? "Nothing matches" : collection == nil ? "Library is empty" : "This collection is empty"))
                .font(.headline)
                .foregroundStyle(Palette.text)
            Text(L10n.tr(searching
                        ? "No artifact in this chat has those words in its title or text."
                        : collection == nil
                        ? "Artifacts {name} makes and files shared in this chat show here."
                        : "Add artifacts to it from an artifact’s menu.")
                 .replacingOccurrences(of: "{name}", with: model.bots[botId]?.name ?? ""))
                .font(.subheadline)
                .foregroundStyle(Palette.secondary)
        }
        .multilineTextAlignment(.center)
        .padding(.vertical, 32)
        .frame(maxWidth: .infinity)
    }

    private func show(_ artifact: Artifact) {
        // The chat's id, so a message about it replies in this chat; the read finds the member that owns it (a group).
        openArtifact(ArtifactTarget(botId: botId, id: artifact.id, title: artifact.title))
    }

    private func share(_ artifact: Artifact) {
        Task {
            do {
                sharing = ArtifactFile(url: try await model.artifactFile(artifact.id, botId: botId))
            } catch {
                self.error = error.localizedDescription
            }
        }
    }

    /// Pins the artifact to the top of the Library, or unpins it; `reload` keeps the list as the computer has it.
    private func pin(_ artifact: Artifact) {
        Task {
            do {
                try await model.pinArtifact(artifact, pinned: !artifact.pinned)
                reload += 1
            } catch {
                self.error = error.localizedDescription
            }
        }
    }

    /// Deletes the artifact and its versions; its cards stay in the chat.
    private func remove(_ artifact: Artifact) {
        Task {
            do {
                try await model.deleteArtifact(artifact)
                reload += 1
            } catch {
                self.error = error.localizedDescription
            }
        }
    }

    /// As the file's chat card does: download it for the share sheet, or stop the download under way.
    private func download(_ file: SharedFile, entryId: String) {
        Motion.animate {
            if case .downloading = model.fileDownloads.states[file.id] {
                model.fileDownloads.cancel(file.id)
            } else {
                model.fileDownloads.save(client: model.client, entryId: entryId, botId: botId, file: file)
            }
        }
    }
}

/// One Library row: its picture (a symbol or a thumbnail), the name, and an optional line under it.
private struct LibraryRow<Leading: View>: View {
    let title: String
    var detail: String?
    /// A small pin after the name: the user pinned the artifact to the top of the Library.
    var pinned = false
    @ViewBuilder let leading: Leading

    var body: some View {
        HStack(spacing: 12) {
            leading.frame(width: 36, height: 36)
            VStack(alignment: .leading, spacing: 2) {
                HStack(spacing: 4) {
                    Text(title).foregroundStyle(Palette.text).lineLimit(2)
                    if pinned { Image(systemName: "pin.fill").font(.caption2).foregroundStyle(Palette.secondary) }
                }
                if let detail { Text(L10n.tr(detail)).font(.caption).foregroundStyle(Palette.secondary) }
            }
            Spacer(minLength: 0)
        }
        .contentShape(Rectangle())
    }
}
