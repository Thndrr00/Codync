import CodyncKit
import Foundation
import os

private let log = Logger(subsystem: "com.pokai.Codync", category: "Artifacts")

extension BotStore {
    /// Whether the computer's host has the Library; an older one has no `library` method, so the app leaves it out.
    var hasLibrary: Bool { hostVersion.map { !AppVersion.isBelow($0.version, Artifact.firstHost) } ?? false }

    /// The chat's Library as the computer lists it now: its artifacts go to `artifacts` (where their events land too),
    /// the files shared in the chat come back.
    func loadLibrary(_ botId: String) async throws -> [ChatLibraryItem] {
        let items = try await withLink(replay: true) { try await $0.library(botId: botId) }
        // A group has no artifacts of its own: those its members published there come from the `library` answer itself.
        let group = bots[botId]?.isGroup == true
        let listed = items.filter { item in
            guard case .artifact(let artifact) = item.kind else { return true }
            artifacts.upsert(artifact)
            return group
        }
        artifactsChanged()
        return listed
    }

    /// A card on screen: the version it names is known now (history and the cache don't come as events), and the
    /// artifact's HTML is read unless the newest version is here.
    func showArtifact(_ ref: ArtifactRef, botId: String) {
        artifacts.announce(ref)
        Task { await loadViewerPreferences() }
        loadArtifact(ref.id, botId: botId)
    }

    /// Reads an artifact's HTML in the background unless the newest version known is already here.
    func loadArtifact(_ id: String, botId: String) {
        guard !retired, artifacts.needsRead(id) else { return }
        let owner = artifacts.details[id]?.botId ?? botId
        artifacts.reading.insert(id)
        artifacts.failures[id] = nil
        Task {
            do {
                try await readArtifact(id, botId: owner)
                artifacts.reading.remove(id)
                // A version published while this one was read is read next.
                loadArtifact(id, botId: botId)
            } catch {
                artifacts.reading.remove(id)
                artifacts.failures[id] = error.localizedDescription
            }
        }
    }

    private func readArtifact(_ id: String, botId: String) async throws {
        let read = try await withLink(replay: true) { try await $0.readArtifactHTML(botId: botId, artifactId: id) }
        artifacts.store(read.artifact, html: String(decoding: read.html, as: UTF8.self))
        artifactsChanged()
    }

    func renameArtifact(_ artifact: Artifact, title: String) async throws {
        let renamed = try await withLink {
            try await $0.renameArtifact(botId: artifact.botId, artifactId: artifact.id, title: title)
        }
        artifacts.upsert(renamed)
        artifactsChanged()
    }

    /// Sets the artifact's corner label, or removes it with an empty text (`watermarkArtifact`).
    func watermarkArtifact(_ artifact: Artifact, text: String) async throws {
        let updated = try await withLink {
            try await $0.watermarkArtifact(botId: artifact.botId, artifactId: artifact.id, text: text)
        }
        artifacts.upsert(updated)
        artifactsChanged()
    }

    /// Where the artifact is in the user's review; approving it takes it off the review list.
    func setArtifactApproval(botId: String, artifactId: String, approval: ArtifactApproval) async throws {
        let updated = try await withLink {
            try await $0.setArtifactApproval(botId: botId, artifactId: artifactId, approval: approval)
        }
        artifacts.upsert(updated)
        artifactReviews.removeAll { $0.botId == updated.botId && $0.artifactId == updated.id }
        artifactsChanged()
    }

    /// One slide of a deck, by its position in `slides` (0-based). The deck is approved once every slide is
    /// (`setSlideApproval`).
    func setSlideApproval(_ artifact: Artifact, index: Int, approval: ArtifactApproval = .approved) async throws {
        let updated = try await withLink {
            try await $0.setSlideApproval(botId: artifact.botId, artifactId: artifact.id, index: index, approval: approval)
        }
        artifacts.upsert(updated)
        artifactReviews.removeAll { $0.botId == updated.botId && $0.artifactId == updated.id }
        artifactsChanged()
    }

    /// The artifacts waiting for the user's review, newest first (`reviewItems`); one bot's, or every bot of this
    /// computer when `botId` is left out.
    public func loadArtifactReviews(botId: String? = nil) async throws {
        artifactReviews = try await withLink(replay: true) { try await $0.reviewItems(botId: botId) }
        artifactsChanged()
    }

    /// Pins the artifact to the top of the Library, or unpins it. `updatedAt` stays, so the version shown does too.
    func pinArtifact(_ artifact: Artifact, pinned: Bool) async throws {
        let updated = try await withLink {
            try await $0.pinArtifact(botId: artifact.botId, artifactId: artifact.id, pinned: pinned)
        }
        artifacts.upsert(updated)
        artifactsChanged()
    }

    /// The artifact's saved versions, newest first.
    func artifactVersions(_ artifact: Artifact) async throws -> [ArtifactVersion] {
        try await withLink { try await $0.artifactVersions(botId: artifact.botId, artifactId: artifact.id) }
    }

    /// One saved version's HTML, for a diff against another.
    func artifactVersionHTML(_ artifact: Artifact, at: Int64) async throws -> String {
        let version = try await withLink {
            try await $0.readArtifactVersion(botId: artifact.botId, artifactId: artifact.id, at: at)
        }
        return version.text ?? ""
    }

    /// The artifact's public links, newest first (`artifactLinks`); expired and revoked ones carry no URL.
    func artifactPublicLinks(_ artifact: Artifact) async throws -> [ArtifactPublicLink] {
        try await withLink { try await $0.artifactLinks(botId: artifact.botId, artifactId: artifact.id) }
    }

    /// Uploads the version shown as a public HTTPS snapshot (`publishArtifactLink`); `days` is 1–365.
    func publishArtifactLink(_ artifact: Artifact, days: Int) async throws -> ArtifactPublicLinkCreated {
        try await withLink {
            try await $0.publishArtifactLink(botId: artifact.botId, artifactId: artifact.id, days: days)
        }
    }

    /// Stops a public link at once (`revokeArtifactLink`).
    func revokeArtifactLink(_ artifact: Artifact, linkId: String) async throws {
        try await withLink {
            try await $0.revokeArtifactLink(botId: artifact.botId, artifactId: artifact.id, linkId: linkId)
        }
    }

    /// The artifact's newest HTML as text, read when the viewer didn't hold it (a diff opened from the Library).
    func artifactHTML(_ artifact: Artifact) async throws -> String {
        if let held = artifacts.html[artifact.id] { return held.text }
        let (fresh, data) = try await withLink {
            try await $0.readArtifactHTML(botId: artifact.botId, artifactId: artifact.id)
        }
        let text = String(decoding: data, as: UTF8.self)
        artifacts.store(fresh, html: text)
        return text
    }

    /// The chat's artifacts whose title or text holds `query`.
    func searchArtifacts(botId: String, query: String) async throws -> [ArtifactSearchItem] {
        try await withLink { try await $0.searchArtifacts(botId: botId, query: query) }
    }

    /// The chat's artifact collections, newest change first.
    func artifactCollections(botId: String) async throws -> [ArtifactCollection] {
        try await withLink { try await $0.artifactCollections(botId: botId) }
    }

    /// Saves a collection; an empty list of artifacts removes it.
    @discardableResult
    func setArtifactCollection(botId: String, name: String, artifactIds: [String]) async throws -> [ArtifactCollection] {
        try await withLink { try await $0.setArtifactCollection(botId: botId, name: name, artifactIds: artifactIds) }
    }

    /// The bot that owns an artifact, whatever chat it is in, for a link inside one.
    public func resolveArtifact(_ id: String) async throws -> Artifact {
        let artifact = try await withLink { try await $0.resolveArtifact(artifactId: id) }
        artifacts.upsert(artifact)
        artifactsChanged()
        return artifact
    }

    /// The artifact's anchored comments, newest first.
    func artifactComments(_ artifact: Artifact) async throws -> [ArtifactComment] {
        try await withLink { try await $0.artifactComments(botId: artifact.botId, artifactId: artifact.id) }
    }

    /// Stores a comment against one node of the artifact (a CSS selector) or its page.
    func addArtifactComment(_ artifact: Artifact, selector: String, text: String, shot: String? = nil) async throws -> ArtifactComment {
        try await withLink {
            try await $0.addArtifactComment(botId: artifact.botId, artifactId: artifact.id, selector: selector, text: text, shot: shot)
        }
    }

    /// Signs the version shown with this computer's identity (`signArtifact`).
    func signArtifact(_ artifact: Artifact) async throws {
        let signed = try await withLink {
            try await $0.signArtifact(botId: artifact.botId, artifactId: artifact.id)
        }
        artifacts.upsert(signed)
        artifactsChanged()
    }

    /// Whether the version shown still matches its signature (`verifyArtifact`).
    func verifyArtifact(_ artifact: Artifact) async throws -> ArtifactVerification {
        let answer = try await withLink {
            try await $0.verifyArtifact(botId: artifact.botId, artifactId: artifact.id)
        }
        artifacts.upsert(answer.artifact)
        artifactsChanged()
        return answer
    }

    /// A URL an artifact asked for, fetched by the host under its egress policy (`artifactFetch`).
    func artifactFetch(botId: String, url: String, method: String?, body: JSONSample?) async throws -> ArtifactFetchAnswer {
        try await withLink { try await $0.artifactFetch(botId: botId, url: url, method: method, body: body) }
    }

    /// The viewers' motion choice on this computer (`viewerPreferences`), read once; an older host keeps the app's own.
    func loadViewerPreferences() async {
        guard !viewerPreferencesLoaded else { return }
        viewerPreferencesLoaded = true
        do {
            viewerReducedMotion = try await withLink(replay: true) { try await $0.viewerPreferences() }.reducedMotion
        } catch {
            // An older host has no such method: the viewer keeps the artifact's own animation.
            viewerPreferencesLoaded = false
        }
    }

    /// Stills every artifact's own animation and transitions, or lets it run (`setViewerPreferences`).
    func setReducedMotion(_ on: Bool) async throws {
        let answer = try await withLink { try await $0.setViewerPreferences(reducedMotion: on) }
        viewerReducedMotion = answer.reducedMotion
        viewerPreferencesLoaded = true
    }

    /// Makes an earlier version current again (the state it replaces is saved first), and reads its HTML here.
    func restoreArtifact(_ artifact: Artifact, at: Int64) async throws {
        let restored = try await withLink {
            try await $0.restoreArtifact(botId: artifact.botId, artifactId: artifact.id, at: at)
        }
        artifacts.upsert(restored)
        artifactsChanged()
        loadArtifact(artifact.id, botId: artifact.botId)
    }

    /// Deletes the artifact and its versions; its cards stay in the chat.
    func deleteArtifact(_ artifact: Artifact) async throws {
        try await withLink { try await $0.deleteArtifact(botId: artifact.botId, artifactId: artifact.id) }
        artifacts.remove(artifact.id)
        artifactsChanged()
    }

    /// Asks the computer for the artifact's whole HTML (`exportArtifact`) and writes it as `<title>.html` for the share
    /// sheet. A Live Activity shows the request while it runs and ends when the file is ready.
    func exportArtifact(_ artifact: Artifact, link: URL? = nil) async throws -> URL {
        let job = ArtifactActivities.shared.start(.export, title: artifact.title, botId: artifact.botId,
                                                   computerId: computer.id,
                                                   link: link ?? storage.artifactURL(id: artifact.id, computerId: computer.id))
        do {
            ArtifactActivities.shared.update(job, phase: "Reading the HTML", progress: 0.35)
            let answer = try await withLink { try await $0.exportArtifact(botId: artifact.botId, artifactId: artifact.id) }
            guard let html = answer.html, Int64(html.count) == answer.size else { throw FileDownloadError.invalidChunk }
            artifacts.upsert(answer.artifact)
            artifactsChanged()
            ArtifactActivities.shared.update(job, phase: "Writing the file", progress: 0.85)
            let url = try writeArtifactExport(html, title: artifact.title, extension: "html")
            ArtifactActivities.shared.end(job, phase: "Saved")
            return url
        } catch {
            ArtifactActivities.shared.end(job, phase: "Couldn't export")
            throw error
        }
    }

    /// Asks the computer to render the artifact (`exportArtifactFile`) and writes the PDF or PNG for the share sheet.
    func exportArtifactFile(_ artifact: Artifact, format: ArtifactFileFormat, link: URL? = nil) async throws -> URL {
        let job = ArtifactActivities.shared.start(.export, title: artifact.title, botId: artifact.botId,
                                                   computerId: computer.id,
                                                   link: link ?? storage.artifactURL(id: artifact.id, computerId: computer.id))
        do {
            ArtifactActivities.shared.update(job, phase: "Rendering the \(format.rawValue.uppercased())", progress: 0.35)
            let answer = try await withLink {
                try await $0.exportArtifactFile(botId: artifact.botId, artifactId: artifact.id, format: format)
            }
            guard let bytes = answer.bytes, Int64(bytes.count) == answer.size else { throw FileDownloadError.invalidChunk }
            artifacts.upsert(answer.artifact)
            artifactsChanged()
            ArtifactActivities.shared.update(job, phase: "Writing the file", progress: 0.85)
            let url = try writeArtifactExport(bytes, title: artifact.title, extension: format.rawValue)
            ArtifactActivities.shared.end(job, phase: "Saved")
            return url
        } catch {
            ArtifactActivities.shared.end(job, phase: "Couldn't export")
            throw error
        }
    }

    /// One file in a folder of its own for the share sheet: `<title>.<extension>`, with the path characters a name
    /// may not hold replaced.
    private func writeArtifactExport(_ data: Data, title: String, extension fileExtension: String) throws -> URL {
        let folder = FileManager.default.temporaryDirectory.appending(path: "CodyncArtifacts/\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        let name = title.components(separatedBy: CharacterSet(charactersIn: "/:\\")).joined(separator: "-")
        let url = folder.appending(path: "\(name).\(fileExtension)")
        try data.write(to: url)
        return url
    }

    /// The artifact's newest HTML as `<title>.html`, in a folder of its own for the share sheet
    /// (`removeArtifactFile`).
    func artifactFile(_ id: String, botId: String) async throws -> URL {
        let owner = artifacts.details[id]?.botId ?? botId
        if artifacts.html[id] == nil || artifacts.needsRead(id) { try await readArtifact(id, botId: owner) }
        guard let artifact = artifacts.details[id], let html = artifacts.html[id] else { throw FileDownloadError.invalidMetadata }
        let folder = FileManager.default.temporaryDirectory.appending(path: "CodyncArtifacts/\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        let name = artifact.title.components(separatedBy: CharacterSet(charactersIn: "/:\\")).joined(separator: "-")
        let url = folder.appending(path: "\(name).html")
        try Data(html.text.utf8).write(to: url)
        return url
    }

    func removeArtifactFile(_ url: URL) {
        do {
            try FileManager.default.removeItem(at: url.deletingLastPathComponent())
        } catch {
            // The system clears the temporary folder in time anyway.
            log.debug("artifact file left behind: \(error.localizedDescription)")
        }
    }

    /// Writes this computer's artifacts and review count into the shared App Group, then asks the widget to redraw.
    func artifactsChanged() {
        let snapshots = artifacts.details.values.map {
            ArtifactSnapshot(computerId: computer.id, id: $0.id, botId: $0.botId, title: $0.title,
                             updatedAt: $0.updatedAt, approval: $0.approval)
        }
        storage.artifacts = storage.artifacts.filter { $0.computerId != computer.id } + snapshots
        storage.artifactReviewCounts[computer.id] = artifactReviews.count
        guard storage.id == SharedStore.activeContext.id else { return }
        onArtifactsChanged?()
    }
}
