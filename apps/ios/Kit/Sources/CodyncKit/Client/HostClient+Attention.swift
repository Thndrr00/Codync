import Foundation

public extension HostClient {
    /// The unified attention inbox for this computer.
    func attentionInbox(_ filter: AttentionFilter = AttentionFilter()) async throws -> AttentionPage {
        try await call("attentionInbox", filter)
    }

    /// Runs one action on every key; each item succeeds or fails on its own.
    func attentionAction(_ action: AttentionAction, keys: [String], until: Int64? = nil) async throws -> AttentionActionAnswer {
        struct Body: Encodable { let action: AttentionAction; let keys: [String]; let until: Int64? }
        return try await call("attentionAction", Body(action: action, keys: keys, until: until))
    }

    /// A bot's conversation branches, newest first.
    func branches(botId: String) async throws -> [Branch] {
        struct Answer: Decodable { let branches: [Branch] }
        let answer: Answer = try await call("branches", ["botId": botId])
        return answer.branches
    }

    /// Opens a branch from a message (or from the newest message) and names it.
    func createBranch(botId: String, fromEntryId: String?, name: String, color: String) async throws -> Branch {
        struct Body: Encodable { let botId: String; let fromEntryId: String?; let name: String; let color: String }
        struct Answer: Decodable { let branch: Branch }
        let answer: Answer = try await call("createBranch", Body(botId: botId, fromEntryId: fromEntryId, name: name, color: color))
        return answer.branch
    }

    /// Renames, recolors, archives, reopens or brings a branch back.
    func updateBranch(botId: String, branchId: String, action: String, name: String? = nil, color: String? = nil, summary: String? = nil) async throws -> Branch {
        struct Body: Encodable { let botId: String; let branchId: String; let action: String; let name: String?; let color: String?; let summary: String? }
        struct Answer: Decodable { let branch: Branch }
        let answer: Answer = try await call("updateBranch", Body(botId: botId, branchId: branchId, action: action, name: name, color: color, summary: summary))
        return answer.branch
    }

    /// The turn outline of a chat or a side conversation.
    func conversationOutline(botId: String, threadId: String? = nil) async throws -> ConversationOutline {
        struct Body: Encodable { let botId: String; let threadId: String? }
        return try await call("conversationOutline", Body(botId: botId, threadId: threadId))
    }

    /// A branch's own messages, oldest first (`thread`).
    func branchEntries(botId: String, threadId: String) async throws -> [Entry] {
        struct Body: Encodable { let botId: String; let rootId: String }
        struct Answer: Decodable { let entries: [Entry] }
        let answer: Answer = try await call("thread", Body(botId: botId, rootId: threadId))
        return answer.entries
    }

    /// Saved roster views for this device, with the number of bots each matches now.
    func rosterViews() async throws -> [RosterView] {
        struct Answer: Decodable { let views: [RosterView] }
        let answer: Answer = try await call("rosterViews")
        return answer.views
    }

    func saveRosterView(_ view: RosterView) async throws -> [RosterView] {
        struct Body: Encodable { let view: RosterView }
        struct Answer: Decodable { let views: [RosterView] }
        let answer: Answer = try await call("saveRosterView", Body(view: view))
        return answer.views
    }

    func deleteRosterView(id: String) async throws -> [RosterView] {
        struct Answer: Decodable { let views: [RosterView] }
        let answer: Answer = try await call("deleteRosterView", ["id": id])
        return answer.views
    }
}
