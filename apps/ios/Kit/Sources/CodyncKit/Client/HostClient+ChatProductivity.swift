import Foundation

/// The host's `/` command catalog (`slashCommands`) and the check before a draft is sent
/// (`resolveSlashCommand`): one place names each command, its arguments and the values it offers, so the
/// iPhone, Android, desktop and terminal complete and refuse the same input.
public struct SlashArgument: Decodable, Hashable, Sendable {
    public var name: String
    public var placeholder: String
    public var required: Bool
    public var values: [String]

    public init(name: String, placeholder: String, required: Bool, values: [String]) {
        self.name = name
        self.placeholder = placeholder
        self.required = required
        self.values = values
    }
}

public struct HostSlashCommand: Decodable, Hashable, Sendable, Identifiable {
    public var name: String
    public var title: String
    public var detail: String
    /// `builtin` or `skill`.
    public var kind: String?
    public var args: [SlashArgument]
    public var id: String { name }

    public init(name: String, title: String, detail: String, kind: String?, args: [SlashArgument]) {
        self.name = name
        self.title = title
        self.detail = detail
        self.kind = kind
        self.args = args
    }
}

/// What `resolveSlashCommand` answers for a draft that starts with `/`.
public struct ResolvedSlashCommand: Decodable, Sendable {
    public var command: String
    public var kind: String?
    public var argument: String
    /// What the agent reads for a skill (its "read this skill first" note and the task).
    public var expanded: String?
    /// The template a `/template` named.
    public var templateId: String?
}

/// One variable a prompt template declares.
public struct PromptVariable: Decodable, Hashable, Sendable, Identifiable {
    public var name: String
    public var description: String
    public var required: Bool
    public var id: String { name }
}

/// A saved prompt of a project (`promptTemplates`), with `{{variables}}` the host fills and the ones the person types.
public struct PromptTemplate: Decodable, Hashable, Sendable, Identifiable {
    public var id: String
    public var project: String
    public var name: String
    public var description: String
    public var text: String
    public var variables: [PromptVariable]
    /// The variables its text names that it still needs.
    public var missing: [String]?
}

/// `previewPromptTemplate`: the text as it would be sent, and whether it is ready.
public struct PromptPreview: Decodable, Sendable {
    public var text: String
    public var filled: [Filled]
    public var missing: [String]
    public var valid: Bool

    public struct Filled: Decodable, Sendable { public var name: String; public var value: String }
}

/// One version of a message the user edited (`messageEdits`), without its text.
public struct MessageVersion: Decodable, Hashable, Sendable, Identifiable {
    public var version: UInt32
    public var at: Int64
    public var chars: Int
    public var current: Bool
    public var id: UInt32 { version }
}

public extension HostClient {
    /// Every `/` command of this chat with its arguments (empty from a host older than 2.59.0).
    func slashCommands(botId: String) async throws -> [HostSlashCommand] {
        struct Answer: Decodable { let commands: [HostSlashCommand] }
        let answer: Answer = try await call("slashCommands", ["botId": botId])
        return answer.commands
    }

    /// Checks a draft that starts with `/` before it is sent: the command, its argument, and what the agent reads for a skill.
    func resolveSlashCommand(botId: String, text: String) async throws -> ResolvedSlashCommand {
        struct Body: Encodable { let botId: String; let text: String }
        return try await call("resolveSlashCommand", Body(botId: botId, text: text))
    }

    /// The prompt templates of this bot's project.
    func promptTemplates(botId: String) async throws -> [PromptTemplate] {
        struct Answer: Decodable { let project: String; let templates: [PromptTemplate] }
        let answer: Answer = try await call("promptTemplates", ["botId": botId])
        return answer.templates
    }

    /// Creates or updates one template of the bot's project.
    func savePromptTemplate(botId: String, id: String?, name: String, text: String, description: String? = nil) async throws -> PromptTemplate {
        struct Body: Encodable { let botId: String; let id: String?; let name: String; let text: String; let description: String? }
        struct Answer: Decodable { let template: PromptTemplate }
        let answer: Answer = try await call("savePromptTemplate", Body(botId: botId, id: id, name: name, text: text, description: description))
        return answer.template
    }

    func deletePromptTemplate(botId: String, id: String) async throws {
        struct Body: Encodable { let botId: String; let id: String }
        let _: Empty = try await call("deletePromptTemplate", Body(botId: botId, id: id))
    }

    /// A template's text with what it has filled, and the required variables still empty.
    func previewPromptTemplate(botId: String, id: String, values: [String: String]) async throws -> PromptPreview {
        struct Body: Encodable { let botId: String; let id: String; let values: [String: String] }
        return try await call("previewPromptTemplate", Body(botId: botId, id: id, values: values))
    }

    /// Edits one of the user's own messages; the computer keeps the version it had.
    func editMessage(botId: String, entryId: String, text: String) async throws -> Entry {
        struct Body: Encodable { let botId: String; let entryId: String; let text: String }
        struct Answer: Decodable { let entry: Entry }
        let answer: Answer = try await call("editMessage", Body(botId: botId, entryId: entryId, text: text))
        return answer.entry
    }

    /// The versions of one of the user's messages, newest first, with the one in use.
    func messageEdits(botId: String, entryId: String) async throws -> (current: UInt32, versions: [MessageVersion]) {
        struct Body: Encodable { let botId: String; let entryId: String }
        struct Answer: Decodable { let current: UInt32; let versions: [MessageVersion] }
        let answer: Answer = try await call("messageEdits", Body(botId: botId, entryId: entryId))
        return (answer.current, answer.versions)
    }

    /// What changed from one version of a message to another (`-` removed, `+` added, ` ` kept).
    func messageEditDiff(botId: String, entryId: String, from: UInt32, to: UInt32) async throws -> String {
        struct Body: Encodable { let botId: String; let entryId: String; let from: UInt32; let to: UInt32 }
        struct Answer: Decodable { let diff: String }
        let answer: Answer = try await call("messageEditDiff", Body(botId: botId, entryId: entryId, from: from, to: to))
        return answer.diff
    }

    /// Saves an old version of a message as its newest text.
    func restoreMessage(botId: String, entryId: String, version: UInt32) async throws -> Entry {
        struct Body: Encodable { let botId: String; let entryId: String; let version: UInt32 }
        struct Answer: Decodable { let entry: Entry }
        let answer: Answer = try await call("restoreMessage", Body(botId: botId, entryId: entryId, version: version))
        return answer.entry
    }

    /// Answers a message in a thread of its own (a branch); a follow-up joins the same open thread.
    func replyInThread(botId: String, entryId: String, text: String, name: String? = nil) async throws -> Branch {
        struct Body: Encodable { let botId: String; let entryId: String; let text: String; let name: String?; let color = "" }
        struct Answer: Decodable { let branch: Branch }
        let answer: Answer = try await call("replyInThread", Body(botId: botId, entryId: entryId, text: text, name: name))
        return answer.branch
    }
}
