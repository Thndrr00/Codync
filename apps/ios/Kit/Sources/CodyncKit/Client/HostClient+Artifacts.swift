import CryptoKit
import Foundation

public struct ArtifactChunk: Decodable, Sendable {
    public let data: String
    public let size: Int64
    public let artifact: Artifact
}

/// An artifact's whole HTML for saving or sharing (`exportArtifact`), counted against the computer's daily exports.
public struct ArtifactExport: Decodable, Sendable {
    public let data: String
    public let size: Int64
    public let sha256: String
    public let artifact: Artifact

    public var html: Data? { Data(base64Encoded: data) }
}

/// The file a computer renders from an artifact (`exportArtifactFile`): a PDF or a PNG.
public enum ArtifactFileFormat: String, Decodable, Sendable {
    case pdf
    case png
}

/// A rendered PDF or PNG for saving or sharing (`exportArtifactFile`), counted against the day's exports.
public struct ArtifactFileExport: Decodable, Sendable {
    public let data: String
    public let size: Int64
    public let sha256: String
    public let format: ArtifactFileFormat
    public let artifact: Artifact

    public var bytes: Data? { Data(base64Encoded: data) }
}

/// What an artifact's `window.codyncFetch` asked the host for (`artifactFetch`): JSON when the answer said so, text
/// otherwise, never more than 1 MB.
public struct ArtifactFetchAnswer: Decodable, Sendable {
    public let status: Int
    public let contentType: String
    public let bytes: Int
    public let json: JSONSample?
    public let text: String?
}

/// What `verifyArtifact` says about the version shown.
public struct ArtifactVerification: Decodable, Sendable {
    public let valid: Bool
    public let reason: String
    public let artifact: Artifact
}

/// The viewers' settings on this computer (`viewerPreferences`): today, whether they still an artifact's own motion.
public struct ViewerPreferences: Decodable, Sendable {
    public let reducedMotion: Bool
}

public extension HostClient {
    /// The chat's Library, newest first. Kinds this app doesn't know are left out.
    func library(botId: String) async throws -> [ChatLibraryItem] {
        struct Res: Decodable { var items: [ChatLibraryItem.Wire] }
        let res: Res = try await call("library", ["botId": botId])
        return res.items.compactMap(\.item)
    }

    /// At most `FileDownload.chunkSize` bytes of an artifact's HTML, from `offset`.
    func readArtifact(botId: String, artifactId: String, offset: Int64) async throws -> ArtifactChunk {
        struct Body: Encodable { let botId: String; let artifactId: String; let offset: Int64 }
        return try await call("readArtifact", Body(botId: botId, artifactId: artifactId, offset: offset))
    }

    func renameArtifact(botId: String, artifactId: String, title: String) async throws -> Artifact {
        struct Res: Decodable { var artifact: Artifact }
        let res: Res = try await call("renameArtifact", ["botId": botId, "artifactId": artifactId, "title": title])
        return res.artifact
    }

    /// A corner label the viewers and PDF or PNG exports carry; an empty text clears it (`watermarkArtifact`).
    func watermarkArtifact(botId: String, artifactId: String, text: String) async throws -> Artifact {
        struct Res: Decodable { var artifact: Artifact }
        let res: Res = try await call("watermarkArtifact",
                                      ["botId": botId, "artifactId": artifactId, "text": text])
        return res.artifact
    }

    /// Where the artifact is in the user's review (`setArtifactApproval`). `note` is what you say with the verdict
    /// ("looks good", "check the pricing"); the bot reads it in its chat.
    func setArtifactApproval(botId: String, artifactId: String, approval: ArtifactApproval, note: String? = nil) async throws -> Artifact {
        struct Body: Encodable { let botId: String; let artifactId: String; let approval: String; let note: String? }
        struct Res: Decodable { var artifact: Artifact }
        let trimmed = note?.trimmingCharacters(in: .whitespacesAndNewlines)
        let res: Res = try await call("setArtifactApproval",
                                      Body(botId: botId, artifactId: artifactId, approval: approval.rawValue,
                                           note: (trimmed?.isEmpty ?? true) ? nil : trimmed))
        return res.artifact
    }

    /// One slide of a deck, by its position in `slides` (0-based); the deck's own approval follows (`setSlideApproval`).
    func setSlideApproval(botId: String, artifactId: String, index: Int, approval: ArtifactApproval) async throws -> Artifact {
        struct Body: Encodable { let botId: String; let artifactId: String; let index: Int; let approval: String }
        struct Res: Decodable { var artifact: Artifact }
        let res: Res = try await call("setSlideApproval",
                                      Body(botId: botId, artifactId: artifactId, index: index, approval: approval.rawValue))
        return res.artifact
    }

    /// An artifact's whole HTML for saving or sharing (`exportArtifact`), counted against the day's export quota.
    func exportArtifact(botId: String, artifactId: String) async throws -> ArtifactExport {
        try await call("exportArtifact", ["botId": botId, "artifactId": artifactId])
    }

    /// A PDF or PNG the computer renders from the artifact's HTML (`exportArtifactFile`), counted against the day's
    /// export quota. Rendering takes longer than a read; the timeout leaves room for a long page.
    func exportArtifactFile(botId: String, artifactId: String, format: ArtifactFileFormat) async throws -> ArtifactFileExport {
        struct Body: Encodable { let botId: String; let artifactId: String; let format: String }
        return try await call("exportArtifactFile",
                              Body(botId: botId, artifactId: artifactId, format: format.rawValue),
                              timeout: 120)
    }

    /// The artifacts waiting for the user's review, newest first (`reviewItems`); every bot unless `botId` is given,
    /// one design project with `projectId`, and one approval state with `approval`.
    func reviewItems(botId: String? = nil, projectId: String? = nil, approval: ArtifactApproval? = nil) async throws -> [ArtifactReviewItem] {
        struct Res: Decodable { var items: [ArtifactReviewItem] }
        var body: [String: String] = [:]
        if let botId { body["botId"] = botId }
        if let projectId { body["projectId"] = projectId }
        if let approval { body["approval"] = approval.rawValue }
        let res: Res = try await call("reviewItems", body)
        return res.items
    }

    /// Signs the version shown with this computer's identity (`signArtifact`).
    func signArtifact(botId: String, artifactId: String) async throws -> Artifact {
        struct Res: Decodable { var artifact: Artifact }
        let res: Res = try await call("signArtifact", ["botId": botId, "artifactId": artifactId])
        return res.artifact
    }

    /// Whether the version shown still matches its signature (`verifyArtifact`).
    func verifyArtifact(botId: String, artifactId: String) async throws -> ArtifactVerification {
        try await call("verifyArtifact", ["botId": botId, "artifactId": artifactId])
    }

    /// A URL the artifact asked for, fetched by the host under its egress policy (`artifactFetch`): GET by default,
    /// POST only with a body.
    func artifactFetch(botId: String, url: String, method: String? = nil, body: JSONSample? = nil) async throws -> ArtifactFetchAnswer {
        struct Body: Encodable { let botId: String; let url: String; let method: String?; let body: JSONSample? }
        return try await call("artifactFetch", Body(botId: botId, url: url, method: method, body: body))
    }

    /// The viewers' settings this computer keeps (`viewerPreferences`); an older host has neither method.
    func viewerPreferences() async throws -> ViewerPreferences {
        try await call("viewerPreferences")
    }

    /// Still every artifact's own animation and transitions, or let it run (`setViewerPreferences`).
    func setViewerPreferences(reducedMotion: Bool) async throws -> ViewerPreferences {
        struct Body: Encodable { let reducedMotion: Bool }
        return try await call("setViewerPreferences", Body(reducedMotion: reducedMotion))
    }

    /// The artifact's saved versions, newest first (`artifactVersions`).
    func artifactVersions(botId: String, artifactId: String) async throws -> [ArtifactVersion] {
        struct Res: Decodable { var versions: [ArtifactVersion] }
        let res: Res = try await call("artifactVersions", ["botId": botId, "artifactId": artifactId])
        return res.versions
    }

    /// One saved version's HTML (`readArtifactVersion`), for a diff.
    func readArtifactVersion(botId: String, artifactId: String, at: Int64) async throws -> ArtifactVersionHTML {
        struct Body: Encodable { let botId: String; let artifactId: String; let at: Int64 }
        return try await call("readArtifactVersion", Body(botId: botId, artifactId: artifactId, at: at))
    }

    /// Uploads the version shown as a public HTTPS snapshot (`publishArtifactLink`); `days` is 1–365.
    func publishArtifactLink(botId: String, artifactId: String, days: Int = 7) async throws -> ArtifactPublicLinkCreated {
        struct Body: Encodable { let botId: String; let artifactId: String; let days: Int }
        return try await call("publishArtifactLink",
                              Body(botId: botId, artifactId: artifactId, days: days), timeout: 90)
    }

    /// The artifact's public links, newest first (`artifactLinks`); expired and revoked ones carry no URL.
    func artifactLinks(botId: String, artifactId: String) async throws -> [ArtifactPublicLink] {
        struct Res: Decodable { var links: [ArtifactPublicLink] }
        let res: Res = try await call("artifactLinks", ["botId": botId, "artifactId": artifactId])
        return res.links
    }

    /// Stops a public link at once (`revokeArtifactLink`).
    func revokeArtifactLink(botId: String, artifactId: String, linkId: String) async throws {
        struct Body: Encodable { let botId: String; let artifactId: String; let linkId: String }
        struct Res: Decodable { var revoked: Bool }
        let _: Res = try await call("revokeArtifactLink", Body(botId: botId, artifactId: artifactId, linkId: linkId))
    }

    /// The chat's artifacts whose title or text holds `query` (`searchArtifacts`).
    func searchArtifacts(botId: String, query: String) async throws -> [ArtifactSearchItem] {
        struct Res: Decodable { var items: [ArtifactSearchItem] }
        let res: Res = try await call("searchArtifacts", ["botId": botId, "query": query])
        return res.items
    }

    /// The chat's artifact collections (`collections`), newest change first.
    func artifactCollections(botId: String) async throws -> [ArtifactCollection] {
        struct Res: Decodable { var collections: [ArtifactCollection] }
        let res: Res = try await call("collections", ["botId": botId])
        return res.collections
    }

    /// Saves `name` with `artifactIds` (`setCollection`); an empty list removes it.
    @discardableResult
    func setArtifactCollection(botId: String, name: String, artifactIds: [String]) async throws -> [ArtifactCollection] {
        struct Body: Encodable { let botId: String; let name: String; let artifactIds: [String] }
        struct Res: Decodable { var collections: [ArtifactCollection] }
        let res: Res = try await call("setCollection", Body(botId: botId, name: name, artifactIds: artifactIds))
        return res.collections
    }

    /// The bot that owns an artifact, whatever chat it is in (`resolveArtifact`), for a link inside one.
    func resolveArtifact(artifactId: String) async throws -> Artifact {
        struct Res: Decodable { var botId: String; var artifact: Artifact }
        let res: Res = try await call("resolveArtifact", ["artifactId": artifactId])
        return res.artifact
    }

    /// Makes the version published at `at` current again (`restoreArtifact`); the state it replaces is saved first.
    func restoreArtifact(botId: String, artifactId: String, at: Int64) async throws -> Artifact {
        struct Body: Encodable { let botId: String; let artifactId: String; let at: Int64 }
        struct Res: Decodable { var artifact: Artifact }
        let res: Res = try await call("restoreArtifact", Body(botId: botId, artifactId: artifactId, at: at))
        return res.artifact
    }

    func pinArtifact(botId: String, artifactId: String, pinned: Bool) async throws -> Artifact {
        struct Body: Encodable { let botId: String; let artifactId: String; let pinned: Bool }
        struct Res: Decodable { var artifact: Artifact }
        let res: Res = try await call("pinArtifact", Body(botId: botId, artifactId: artifactId, pinned: pinned))
        return res.artifact
    }

    /// Removes the artifact and its versions; its cards stay in the chat (`deleteArtifact`).
    func deleteArtifact(botId: String, artifactId: String) async throws {
        struct Res: Decodable { var deleted: Bool }
        let _: Res = try await call("deleteArtifact", ["botId": botId, "artifactId": artifactId])
    }

    /// An artifact's anchored comments, newest first (`artifactComments`).
    func artifactComments(botId: String, artifactId: String) async throws -> [ArtifactComment] {
        struct Res: Decodable { var comments: [ArtifactComment] }
        let res: Res = try await call("artifactComments", ["botId": botId, "artifactId": artifactId])
        return res.comments
    }

    /// Stores a comment against one node of an artifact (`addArtifactComment`); `shot` is a base64 PNG crop.
    func addArtifactComment(botId: String, artifactId: String, selector: String, text: String, shot: String? = nil) async throws -> ArtifactComment {
        struct Body: Encodable { let botId: String; let artifactId: String; let selector: String; let text: String; let shot: String? }
        struct Res: Decodable { var comment: ArtifactComment }
        let res: Res = try await call("addArtifactComment",
                                      Body(botId: botId, artifactId: artifactId, selector: selector, text: text, shot: shot))
        return res.comment
    }

    /// A comment's cropped screenshot, base64 PNG (`readArtifactCommentShot`).
    func readArtifactCommentShot(botId: String, artifactId: String, commentId: String) async throws -> Data {
        struct Res: Decodable { var data: String }
        let res: Res = try await call("readArtifactCommentShot",
                                      ["botId": botId, "artifactId": artifactId, "commentId": commentId])
        guard let bytes = Data(base64Encoded: res.data) else { throw FileDownloadError.invalidChunk }
        return bytes
    }

    /// An artifact's whole HTML, chunk by chunk. Published again meanwhile, it reads the new version from its start.
    func readArtifactHTML(botId: String, artifactId: String) async throws -> (artifact: Artifact, html: Data) {
        var html = Data()
        var version: String?
        while true {
            let offset = html.count
            let chunk = try await readArtifact(botId: botId, artifactId: artifactId, offset: Int64(offset))
            if chunk.artifact.sha256 != version {
                version = chunk.artifact.sha256
                html = Data()
                if offset > 0 { continue }
            }
            guard let bytes = Data(base64Encoded: chunk.data), !bytes.isEmpty, Int64(html.count + bytes.count) <= chunk.size
            else { throw FileDownloadError.invalidChunk }
            html.append(bytes)
            guard Int64(html.count) == chunk.size else { continue }
            let digest = SHA256.hash(data: html).map { String(format: "%02x", $0) }.joined()
            guard digest == chunk.artifact.sha256 else { throw FileDownloadError.integrity }
            return (chunk.artifact, html)
        }
    }
}
