import CodyncKit
import Foundation

/// The reference ids last read per bot, so an attachment menu opens with the right checkmark
/// without a call for every message.
@MainActor private var designReferenceCache: [String: Set<String>] = [:]

extension BotStore {
    /// The design systems this computer offers; an older host has none, so the picker is left out.
    public func loadDesignSystems() async -> [DesignSystem] {
        guard let client else { return [] }
        return (try? await client.designSystems()) ?? []
    }

    /// The files the user marked as this bot's design reference; empty from an older host.
    public func loadDesignReferences(_ botId: String) async -> [DesignReference] {
        guard let client else { return [] }
        let refs = (try? await client.designReferences(botId: botId)) ?? []
        designReferenceCache[botId] = Set(refs.map(\.id))
        return refs
    }

    /// The ids last read for `botId`, when they were read on this run of the app.
    public func cachedDesignReferences(_ botId: String) -> Set<String>? {
        designReferenceCache[botId]
    }

    /// Marks an attachment as a design reference, or takes it back; `nil` when the computer refused.
    public func setDesignReference(_ botId: String, file: Attachment, on: Bool) async -> [DesignReference]? {
        guard let client else { return nil }
        guard let refs = try? await client.markDesignReference(botId: botId, uploadId: file.id, on: on) else { return nil }
        designReferenceCache[botId] = Set(refs.map(\.id))
        return refs
    }

    /// Answers a questions card; the computer posts the answers as the user's next message.
    public func answerQuestions(_ entry: Entry, answers: [QuestionsAnswer]) async throws {
        guard let client else { throw CancellationError() }
        try await client.answerQuestions(botId: entry.botId, entryId: entry.id, answers: answers)
    }
}
