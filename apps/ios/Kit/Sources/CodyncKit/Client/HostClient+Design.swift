import Foundation

public extension HostClient {
    /// The image prompt catalog and the categories a client groups it by.
    func designPrompts() async throws -> DesignPromptCatalog {
        try await call("designPrompts", timeout: 30)
    }

    /// The files the user marked as `botId`'s design reference, oldest first; empty from an older host.
    func designReferences(botId: String) async throws -> [DesignReference] {
        struct Res: Decodable { var references: [DesignReference] }
        let res: Res = try await call("designReferences", ["botId": botId])
        return res.references
    }

    /// Marks an attachment as a design reference, or takes it back (`markDesignReference`); the new list.
    @discardableResult
    func markDesignReference(botId: String, uploadId: String, on: Bool) async throws -> [DesignReference] {
        struct Body: Encodable { var botId, uploadId: String; var on: Bool }
        struct Res: Decodable { var on: Bool; var references: [DesignReference] }
        let res: Res = try await call("markDesignReference", Body(botId: botId, uploadId: uploadId, on: on))
        return res.references
    }

    /// Answers a questions card; the computer posts the answers as the user's next message to the bot.
    func answerQuestions(botId: String, entryId: String, answers: [QuestionsAnswer]) async throws {
        struct Body: Encodable { var botId, entryId: String; var answers: [QuestionsAnswer] }
        let _: Empty = try await call("answerQuestions", Body(botId: botId, entryId: entryId, answers: answers))
    }
}
