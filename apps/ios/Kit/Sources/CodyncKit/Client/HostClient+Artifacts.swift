import CryptoKit
import Foundation

public struct ArtifactChunk: Decodable, Sendable {
    public let data: String
    public let size: Int64
    public let artifact: Artifact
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

    /// Where the artifact is in the user's review (`setArtifactApproval`).
    func setArtifactApproval(botId: String, artifactId: String, approval: ArtifactApproval) async throws -> Artifact {
        struct Res: Decodable { var artifact: Artifact }
        let res: Res = try await call("setArtifactApproval",
                                      ["botId": botId, "artifactId": artifactId, "approval": approval.rawValue])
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

    /// The artifacts waiting for the user's review, newest first (`reviewItems`); every bot unless `botId` is given.
    func reviewItems(botId: String? = nil) async throws -> [ArtifactReviewItem] {
        struct Res: Decodable { var items: [ArtifactReviewItem] }
        var body: [String: String] = [:]
        if let botId { body["botId"] = botId }
        let res: Res = try await call("reviewItems", body)
        return res.items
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

    /// Stores a comment against one node of an artifact (`addArtifactComment`).
    func addArtifactComment(botId: String, artifactId: String, selector: String, text: String) async throws -> ArtifactComment {
        struct Res: Decodable { var comment: ArtifactComment }
        let res: Res = try await call("addArtifactComment",
                                      ["botId": botId, "artifactId": artifactId, "selector": selector, "text": text])
        return res.comment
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
