import Foundation

public struct EntryData: Codable, Hashable, Sendable {
    /// What the agent reported its turn used (`host/src/turn_usage.rs`); nil from an older host or a turn
    /// that reported no numbers.
    public var usage: TurnUsage?
    /// Host-internal work: retained for revision ordering, never rendered as conversation content.
    public var `internal`: Bool?
    public var connectionRequest: ConnectionRequest?
    /// A memory line an older host put in the chat. Memory lives in the bot's memory settings, so it isn't shown.
    public var memory: MemoryLine?
    public var memoryFile: MemoryLine?
    /// notice: the agent summarized its context.
    public var compaction: Compaction?
    /// notice: the bot's chat starts over with this handoff.
    public var handoff: HandoffCard?
    public var routineId: String?
    public var runId: String?
    /// notice: a failed routine run the user can run again (`retryRoutineRun`).
    public var retry: Bool?
    /// notice: the bot moved to another agent of its chain, or back to its own.
    public var agentSwitch: AgentSwitch?
    /// notice (error): the bot has no fallbacks and its agent ran out of usage or was rate limited: offer to add one.
    public var addFallback: Bool?
    public var text: String?
    public var final: Bool?
    /// user: queued | sent | cancelled | failed · tool: pending | in_progress | completed | failed · permission: pending | answered | cancelled | expired
    public var status: String?
    public var clientNonce: String?
    public var title: String?
    public var toolKind: String?
    /// tool: whether it's the bot's own bookkeeping (composing its message, keeping its memory), left out of the
    /// working steps; `nil` from a host older than 2.25.0.
    public var bookkeeping: Bool?
    public var output: String?
    public var diffs: [FileDiff]?
    public var locations: [Location]?
    public var options: [PermissionOption]?
    public var selected: String?
    public var command: String?
    public var detail: String?
    public var cwd: String?
    public var entries: [PlanItem]?
    /// notice: info | error
    public var style: String?
    /// Structured conversation data added to the existing team-tool notice.
    public var botMessage: BotMessage?
    public var heading: String?
    public var delegationId: String?
    public var sourceBotId: String?
    public var targetBotId: String?
    /// The bot that wrote it (a group shows who spoke).
    public var author: String?
    /// user: the message it replies to, as the computer quoted it.
    public var replyTo: ReplyQuote?
    /// The user's emoji reactions, oldest first.
    public var reactions: [String]?
    /// The bots' reactions, one per bot, oldest first.
    public var botReactions: [BotReaction]?
    /// Files sent with a user message.
    public var attachments: [Attachment]?
    /// Immutable files explicitly sent by the bot.
    public var files: [SharedFile]?
    /// notice: a finished voice call's length.
    public var callSeconds: Int?
    /// The voice call it was said in (user), answered during (agent), or that it ends (notice); the chat shows those
    /// messages only in the call's conversation.
    public var call: String?
    /// user: `voice` when a call's voice model wrote it for the user (`send_to_bot`).
    public var from: String?
    /// notice: what was said on a realtime call, oldest first.
    public var transcript: [CallLine]?
    /// notice (a call): what it decided or taught, and the next steps it left.
    public var callSummary: String?
    public var callActions: [String]?
    /// notice (a call): the user's own notes, kept apart from the generated summary.
    public var callNotes: String?
    /// agent: an artifact card, the bot's artifact as published then (the newest version shows).
    public var artifact: ArtifactRef?
    /// notice: questions the bot asked with `ask_questions`, shown as a card until answered.
    public var questions: [ChatQuestion]?
    /// notice: the answers the card got, once the user answered (`answerQuestions`).
    public var answers: [AnsweredQuestion]?
    /// user: the answers card this message answers, when the user answered one.
    public var answersTo: String?
    /// user: the text this message answered before its author edited it (`editMessage`).
    public var editedFrom: String?
    /// user: when its last edit was saved, epoch ms.
    public var editedAt: Int64?
    /// notice: the branch's `threadId` a reply-in-thread row opens.
    public var branchThread: String?

    public init(text: String? = nil, status: String? = nil, clientNonce: String? = nil) {
        self.text = text
        self.status = status
        self.clientNonce = clientNonce
    }
}

/// One line of a voice call: what the user said (`from: user`) or the voice answered (`voice`), with when (ms).
public struct CallLine: Codable, Hashable, Sendable {
    public var from: String
    public var text: String
    public var at: Int64?
    /// The app's id for the line: one sent again (its first answer lost) is kept once.
    public var id: String?

    public init(from: String, text: String, at: Int64?, id: String? = nil) {
        self.from = from
        self.text = text
        self.at = at
        self.id = id
    }
}

/// The message a reply quotes: its entry, who wrote it (`user` or a bot id) and its text (at most 500
/// characters, or its file names), and the artifact when it is an artifact card. A partial quote still decodes, so the
/// message itself always shows.
public struct ReplyQuote: Codable, Hashable, Sendable {
    public var id: String
    public var author: String
    public var text: String
    public var artifact: String?

    public init(id: String, author: String, text: String, artifact: String? = nil) {
        self.id = id
        self.author = author
        self.text = text
        self.artifact = artifact
    }

    public init(from decoder: any Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        id = try c.decodeIfPresent(String.self, forKey: .id) ?? ""
        author = try c.decodeIfPresent(String.self, forKey: .author) ?? ""
        text = try c.decodeIfPresent(String.self, forKey: .text) ?? ""
        artifact = try c.decodeIfPresent(String.self, forKey: .artifact)
    }
}

/// A memory line from an older host, known only to keep it out of the chat.
public struct MemoryLine: Codable, Hashable, Sendable {}

/// One bot's emoji on a message.
public struct BotReaction: Codable, Hashable, Sendable {
    public var bot: String
    public var emoji: String
}

extension EntryData {
    /// The bots' reactions by emoji, in the order each first appeared.
    public var botReactionGroups: [(emoji: String, bots: [String])] {
        (botReactions ?? []).reduce(into: []) { groups, r in
            if let i = groups.firstIndex(where: { $0.emoji == r.emoji }) {
                groups[i].bots.append(r.bot)
            } else {
                groups.append((r.emoji, [r.bot]))
            }
        }
    }
}

/// What one turn's agent reported it used: tokens, and a cost when the adapter sends one.
public struct TurnUsage: Codable, Hashable, Sendable {
    public var inputTokens: Int64?
    public var outputTokens: Int64?
    public var cachedWriteTokens: Int64?
    public var cachedReadTokens: Int64?
    public var totalTokens: Int64?
    public var costUsd: Double?

    /// The sum of the counts when the agent didn't report its own total.
    public var tokens: Int64 {
        totalTokens ?? [inputTokens, outputTokens, cachedWriteTokens, cachedReadTokens].compactMap { $0 }.reduce(0, +)
    }

    /// "12,340 tokens · $0.03", or nil when nothing was reported.
    public func line(_ tr: (String) -> String = { L10n.tr($0) }) -> String? {
        var parts: [String] = []
        if tokens > 0 {
            parts.append(tr("{n} tokens").replacingOccurrences(of: "{n}", with: tokens.formatted()))
        }
        if let costUsd, costUsd > 0 {
            parts.append(String(format: "$%.2f", costUsd))
        }
        return parts.isEmpty ? nil : parts.joined(separator: " · ")
    }
}

/// A file sent with a message; the agent reads it on the computer.
public struct Attachment: Codable, Hashable, Sendable, Identifiable {
    public var id: String
    public var name: String
    public var size: Int64

    public init(id: String, name: String, size: Int64) {
        self.id = id
        self.name = name
        self.size = size
    }

    public var isImage: Bool { Self.isImage(name) }

    public static func isImage(_ name: String) -> Bool {
        ["png", "jpg", "jpeg", "heic", "gif", "webp", "tiff", "bmp"].contains((name as NSString).pathExtension.lowercased())
    }
}

