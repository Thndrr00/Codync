import Foundation

// Wire types for codync-host (see host/src/api/). Field names match the
// host's camelCase JSON. Timestamps are epoch milliseconds.

/// Just enough of a `bot` event to detect deletions.
struct BotStub: Decodable {
    var id: String
    var deleted: Bool?
    var rev: Int64
}

public struct Entry: Codable, Identifiable, Hashable, Sendable {
    public var id: String
    public var seq: Int64
    /// The chat it's in: a bot's, or a group's.
    public var botId: String
    public var rev: Int64
    /// user | agent | thought | tool | plan | permission | notice
    public var kind: String
    public var turn: Int64
    public var data: EntryData
    public var createdAt: Int64
    public var updatedAt: Int64
    /// A document's or Slack thread's side conversation it's in; nil in the chat itself.
    public var threadId: String? = nil

    public init(id: String, seq: Int64, botId: String, rev: Int64, kind: String, turn: Int64, data: EntryData, createdAt: Int64, updatedAt: Int64) {
        self.id = id
        self.seq = seq
        self.botId = botId
        self.rev = rev
        self.kind = kind
        self.turn = turn
        self.data = data
        self.createdAt = createdAt
        self.updatedAt = updatedAt
    }

    /// Chat-visible (Grok Bot model): user messages, final replies, approval cards, notices. Of memory and context,
    /// only a fresh conversation gets a line: memory lives in the bot's memory settings, a summary keeps the same
    /// conversation going, and a kept handoff changed nothing.
    public var isChat: Bool {
        guard !isInternal else { return false }
        return switch kind {
        case "user", "permission": true
        case "subagents": true
        case "notice": data.memory == nil && data.memoryFile == nil && data.compaction == nil && data.handoff?.status != "kept"
        case "agent": data.final == true
        default: false
        }
    }

    /// A message a reply can quote: the user's or a final bot reply, once the computer has it.
    public var isReplyable: Bool {
        !isInternal && (kind == "user" || (kind == "agent" && data.final == true)) && !id.hasPrefix("local-")
    }

    /// How a reply quotes this message until the computer's own quote arrives: who wrote it and its
    /// text, or its file names.
    public var replyQuote: ReplyQuote {
        let names = (data.attachments?.map(\.name) ?? []) + (data.files?.map(\.name) ?? [])
        let text = data.text.flatMap { $0.isEmpty ? nil : $0 } ?? names.joined(separator: ", ")
        return ReplyQuote(id: id, author: kind == "user" ? "user" : data.author ?? botId, text: String(text.prefix(500)),
                          artifact: data.artifact?.id)
    }

    public var date: Date { Date(milliseconds: createdAt) }
}

public struct FileDiff: Codable, Hashable, Sendable {
    public var path: String
    public var added: Int
    public var removed: Int
    public var isNew: Bool
    public var startLine: Int
    public var patch: String
}

public struct Location: Codable, Hashable, Sendable {
    public var path: String
    public var line: Int?
}

/// A credential the host found in a tool call's arguments: its category and where it sits, never the value.
public struct CredentialCaution: Codable, Hashable, Sendable {
    /// `sensitive_content` | `inspection_limit`
    public var reason: String
    public var findings: [Finding]

    public struct Finding: Codable, Hashable, Sendable {
        /// `credential_field` | `private_key` | `provider_token` | `authorization_header`
        public var category: String
        public var path: String
    }
}

public struct PermissionOption: Codable, Hashable, Sendable, Identifiable {
    public var optionId: String
    public var name: String
    /// allow_once | allow_always | reject_once | reject_always, or save | discard for a skill card
    public var kind: String
    public var id: String { optionId }
}

public struct PlanItem: Codable, Hashable, Sendable {
    public var content: String
    public var status: String
    public var priority: String?
}

public struct Usage: Codable, Hashable, Sendable {
    public var providers: [UsageProvider]
    public init(providers: [UsageProvider] = []) { self.providers = providers }
}

/// One skill in the Usage Breakdown's Skill tab.
public struct SkillUsageRow: Codable, Hashable, Sendable, Identifiable {
    public var id: String
    public var name: String
    /// Turns whose agent read this skill's `SKILL.md`, one per turn at most.
    public var loads: Int
    /// Estimated tokens of the skill text, added up.
    public var tokens: Int
    /// Estimated list cost in USD; nil when no load's model has a known rate.
    public var costUsd: Double?
    /// This skill's share of the tokens of all skill loads, 0–1.
    public var share: Double
    /// How many bots loaded it.
    public var agents: Int
}

public struct SkillUsage: Codable, Hashable, Sendable {
    public var skills: [SkillUsageRow]
    public var totalTokens: Int
    public init(skills: [SkillUsageRow] = [], totalTokens: Int = 0) {
        self.skills = skills
        self.totalTokens = totalTokens
    }
}

/// The computer's health as the host reports it (`hostHealth`).
public struct HostHealth: Codable, Hashable, Sendable {
    public var ramTotal: Int64
    public var ramFree: Int64
    public var ramUsedPercent: Int
    public var cpu: Double
    public var diskTotal: Int64
    public var diskFree: Int64
    /// `normal`, `warning` or `critical`.
    public var level: String
    /// New turns are not starting.
    public var refusing: Bool

    /// The numbers for the Usage header, in the order RAM, CPU, disk.
    public var lines: [(label: String, value: String)] {
        [
            ("RAM", "\(ramUsedPercent) % used · \(Self.bytes(ramFree)) free of \(Self.bytes(ramTotal))"),
            ("CPU", "\(Int(cpu.rounded())) %"),
            ("Disk", diskTotal > 0 ? "\(Self.bytes(diskFree)) free of \(Self.bytes(diskTotal))" : "Unknown"),
        ]
    }

    private static func bytes(_ bytes: Int64) -> String {
        let gb = 1024.0 * 1024 * 1024
        let mb = 1024.0 * 1024
        return bytes >= Int64(gb)
            ? String(format: "%.1f GB", Double(bytes) / gb)
            : "\(Int((Double(bytes) / mb).rounded())) MB"
    }
}

public struct UsageProvider: Codable, Hashable, Sendable, Identifiable {
    public var id: String
    public var name: String
    public var windows: [UsageWindow]
    public var source: String
    public var updatedAt: Int64
    public var status: String? = nil
}

public struct UsageWindow: Codable, Hashable, Sendable, Identifiable {
    public var id: String
    public var label: String
    public var percent: Double
    public var resetsAt: Int64?
    /// Human text when only that is known ("Sep 26 at 12pm (Asia/Taipei)").
    public var resetsText: String?
    /// A reading that isn't a share of a cap ("$4.20", "1.2M tokens", "Unlimited"). Shown instead of the percent.
    public var text: String? = nil
    public var resetDate: Date? { resetsAt.map(Date.init(milliseconds:)) ?? resetsText.flatMap { Self.parseReset($0) } }

    /// Claude Code's text: "Sep 26 at 12pm (Asia/Taipei)", "Sep 25 at 7:30pm (Asia/Taipei)", or just "7:30pm (…)".
    /// The year isn't given: the next such date from `now`.
    static func parseReset(_ text: String, now: Date = .now) -> Date? {
        guard let match = text.firstMatch(of: /^(?:(\w{3} \d{1,2}) at )?(\d{1,2})(?::(\d{2}))?(am|pm)(?: \(([^)]+)\))?$/) else { return nil }
        var cal = Calendar(identifier: .gregorian)
        cal.timeZone = match.5.flatMap { TimeZone(identifier: String($0)) } ?? .current
        guard let hour12 = Int(match.2) else { return nil }
        var parts = cal.dateComponents([.year, .month, .day], from: now)
        if let day = match.1 {
            let f = DateFormatter()
            f.locale = Locale(identifier: "en_US_POSIX")
            f.dateFormat = "MMM d"
            guard let md = f.date(from: String(day)) else { return nil }
            let c = Calendar(identifier: .gregorian).dateComponents([.month, .day], from: md)
            parts.month = c.month
            parts.day = c.day
        }
        parts.hour = hour12 % 12 + (match.4 == "pm" ? 12 : 0)
        parts.minute = match.3.flatMap { Int($0) } ?? 0
        guard var date = cal.date(from: parts) else { return nil }
        // Past by more than a day: it means next year (or tomorrow, for a bare time).
        if date < now - 86_400 || (match.1 == nil && date < now) {
            date = cal.date(byAdding: match.1 == nil ? .day : .year, value: 1, to: date) ?? date
        }
        return date
    }

    /// "resets in 3h 20m" / "resets Sep 26 at 12pm", or nil.
    public var resetDescription: String? {
        if let d = resetDate { return "resets in \(RelativeTime.until(d))" }
        return resetsText.map { "resets \($0.replacingOccurrences(of: #" \(.*\)$"#, with: "", options: .regularExpression))" }
    }
}

public struct Backend: Codable, Hashable, Sendable, Identifiable {
    public var id: String
    public var name: String
    public var available: Bool
    public var command: String
    public var installHint: String
    /// ACP registry id, for the agent's icon (`agent-<id>` in the asset catalog).
    public var registry: String?
    public var description: String?
    public var installed: Bool?
    /// Known to Codync by name: it can install and sign in to it.
    public var curated: Bool?
    /// Missing when the host can't tell.
    public var signedIn: Bool?
    public var canInstall: Bool?
    /// The signed-in account, when the agent's own files name it.
    public var email: String?
    /// Only for an agent that runs on Node.js, on a computer without its own: Codync's copy
    /// is `missing` or `added`.
    public var node: String?
    /// Whether this agent can keep isolated accounts beside the computer's own sign-in.
    public var accounts: Bool?
    /// Whether the computer's own sign-in can be removed (a logout command or its credential files).
    public var signOut: Bool?
    /// Codync's own build is unpacked under `~/.codync/agents`, so it can be deleted from here.
    public var downloaded: Bool?
    /// That build was deleted and nothing else runs this agent: its bots show it as not installed.
    public var turnedOff: Bool?

    /// It can't run until Node.js is added to the computer.
    public var needsNode: Bool { node == "missing" }
}

/// How an agent can be signed in, from asking the agent itself.
public struct AgentAuth: Decodable, Sendable {
    public var signedIn: Bool?
    /// The agent's own words when it wants signing in (can hold a pairing code).
    public var detail: String?
    public var methods: [AuthMethod]
    /// Keys saved on the computer for this agent (names only).
    public var savedEnv: [String]?
    /// Codync's own sign-in command is available.
    public var login: Bool?
}

public struct AuthMethod: Decodable, Sendable, Identifiable, Hashable {
    public enum Kind: String, Decodable, Sendable {
        /// Runs in a setup terminal.
        case terminal
        /// The agent signs itself in (usually a browser on the computer).
        case agent
        /// Keys typed here, kept on the computer.
        case envVar
    }

    public struct Var: Decodable, Sendable, Hashable {
        public var name: String
        public var label: String
        public var secret: Bool
        public var optional: Bool
    }

    public var id: String
    public var name: String
    public var description: String?
    public var kind: Kind?
    public var vars: [Var]?
    public var link: String?
}

/// What a setup terminal on the computer runs.
public enum SetupStep: String, Codable, Sendable {
    case install, node, login
}

public struct Hello: Codable, Sendable {
    public var icons: [String: CustomIcon]?
    public var iconsRevision: Int64?
    public var hostId: String
    public var name: String
    public var version: String
    public var os: String
    /// laptop · macmini · macstudio · imac · macpro · desktop · linux (missing from older hosts).
    public var device: String?
    public var home: String?
    public var backends: [Backend]
    public var rev: Int64
    /// Missing from hosts that predate remote screen.
    public var screen: ScreenState?
    /// The host's current direct addresses.
    public var urls: [String]?
    /// Channel identity (§9.4); missing only on loopback to an older host.
    public var computerId: ComputerID?
    public var signKey: String?
    public var boxKey: String?
    /// The oldest app version this host serves (missing from hosts that predate the check).
    public var minApp: String?
    /// The cloud relay the host uses; nil = cloud off.
    public var cloud: String?
    /// `installHostUpdate` can update this computer from here (missing from older hosts: it can't).
    public var canUpdate: Bool?
    /// The latest release the computer found; nil while unknown (development builds, older hosts).
    public var latestVersion: String?
    /// This phone paired without the computer joining its account: it calls `joinAccount` to finish (older hosts: nil).
    public var joinAccount: Bool?
}

public struct RecentWorkspace: Codable, Sendable, Identifiable {
    public var path: String
    public var usedAt: Int64
    public var id: String { path }
}

public struct DirListing: Codable, Sendable {
    public var recent: [RecentWorkspace]?
    public var ancestors: [DirItem]?
    public var path: String
    public var parent: String?
    public var isGit: Bool
    public var dirs: [DirItem]
}

public struct DirItem: Codable, Hashable, Sendable, Identifiable {
    public var name: String
    public var path: String
    public var isGit: Bool
    public var id: String { path }
}

/// Create / update payload for a group chat. Optional setup is encoded as null when it is nil, so
/// emptying the title, the picture or the lead in the editor clears it on the host.
public struct GroupDraft: Codable, Hashable, Sendable {
    public var id: String?
    public var kind = "group"
    public var name: String
    /// What the group is for; its bots are told.
    public var description = ""
    public var members: [String]
    public var pinned: Bool?
    /// A short line under the name; nil for none.
    public var title: String?
    /// Out of the open roster.
    public var archived = false
    /// Keeps what its members learn in the channel; their own chats don't get it.
    public var keepMemories = false
    /// The channel picture as a data URL; nil for none.
    public var avatarPhoto: String?
    /// The member that leads the channel; nil for none.
    public var chiefBotId: String?

    public init(name: String, description: String = "", members: [String]) {
        self.name = name
        self.description = description
        self.members = members
    }

    public init(_ group: Bot) {
        id = group.id
        name = group.name
        description = group.description
        members = group.members
        pinned = group.pinned
        title = group.title
        archived = group.archived
        keepMemories = group.keepMemories
        avatarPhoto = group.avatarPhoto
        chiefBotId = group.chiefBotId
    }

    private enum CodingKeys: String, CodingKey {
        case id, kind, name, description, members, pinned, title, archived, keepMemories, avatarPhoto, chiefBotId
    }

    public func encode(to encoder: Encoder) throws {
        var c = encoder.container(keyedBy: CodingKeys.self)
        try c.encodeIfPresent(id, forKey: .id)
        try c.encode(kind, forKey: .kind)
        try c.encode(name, forKey: .name)
        try c.encode(description, forKey: .description)
        try c.encode(members, forKey: .members)
        try c.encodeIfPresent(pinned, forKey: .pinned)
        try c.encode(title, forKey: .title)
        try c.encode(archived, forKey: .archived)
        try c.encode(keepMemories, forKey: .keepMemories)
        try c.encode(avatarPhoto, forKey: .avatarPhoto)
        try c.encode(chiefBotId, forKey: .chiefBotId)
    }
}

/// Create / update payload for a bot.
public struct BotDraft: Codable, Hashable, Sendable {
    public var id: String?
    public var name: String
    public var description: String
    public var avatarColor: String
    public var avatarShape: String
    public var backend: String
    public var command: String?
    public var cwd: String
    public var permission: String
    /// Sent as null when nil (`BotUpdate`): the agent's default.
    public var mode: String?
    public var model: String?
    public var modelOptions: [String: String] = [:]
    public var fastMode: Bool?
    /// Ends the commits the agent writes with Codync's co-author trailer. Nil from an older host.
    public var commitCoauthor: Bool?
    public var account: String?
    /// Nil where the host has none (an older one), so it isn't sent.
    public var fallbacks: [BotFallback]?
    public var selfFallbacks: Bool?
    public var pinned: Bool?
    public var hidden: Bool?
    public var notify: Bool?
    public var connectors: [String]?
    /// The person whose bot this is (`people`); nil is the owner's.
    public var person: String?
    public var skills: [String]?
    public var computer: Bool?
    /// Where the bot's computer runs; nil from an older host, so it isn't sent.
    public var computerRuntime: ComputerRuntimeSettings?
    public var manageTeam: Bool?
    /// Nil from a host without the switch, so it isn't sent.
    public var offeredToNetwork: Bool?
    public var reachableByAssistants: Bool?
    /// Nil from a host without it, so it isn't sent. Empty clears it.
    public var verifyCommand: String?
    public var backgroundModel: String?
    public var saver: Bool?
    public var personality: Personality?
    /// Only sent when the user changes it: unset, the host picks by the bot's folder.
    public var sharedMemory: Bool?
    /// Only sent when the user changes it.
    public var harnessMemory: Bool?

    public init(name: String = "", description: String = "", avatarColor: String = AvatarPalette.colors.randomElement()!.id,
                avatarShape: String = AvatarPalette.shapes.randomElement()!, backend: String = "claude", cwd: String = "",
                permission: String = "ask", mode: String? = AgentMode.auto) {
        self.name = name
        self.description = description
        self.avatarColor = avatarColor
        self.avatarShape = avatarShape
        self.backend = backend
        self.cwd = cwd
        self.permission = permission
        self.mode = mode
        computerRuntime = nil
    }

    public init(_ bot: Bot) {
        id = bot.id
        name = bot.name
        description = bot.description
        avatarColor = bot.avatarColor
        avatarShape = bot.avatarShape
        backend = bot.backend
        command = bot.command
        cwd = bot.managedWorkspace ? "" : bot.cwd
        permission = bot.permission
        mode = bot.mode
        model = bot.model
        modelOptions = bot.modelOptions
        fastMode = bot.fastMode
        commitCoauthor = bot.commitCoauthor
        account = bot.account
        fallbacks = bot.fallbacks
        selfFallbacks = bot.selfFallbacks
        pinned = bot.pinned
        hidden = bot.hidden
        notify = bot.notify
        connectors = bot.connectors
        person = bot.person
        skills = bot.skills
        computer = bot.computer
        computerRuntime = bot.computerRuntime
        manageTeam = bot.manageTeam
        offeredToNetwork = bot.offeredToNetwork
        reachableByAssistants = bot.reachableByAssistants
        verifyCommand = bot.verifyCommand
        backgroundModel = bot.backgroundModel
        saver = bot.saver
        personality = bot.personality
    }

    /// This draft with each field it hasn't changed from `base` (the bot as the form loaded it) taken from `fresh`
    /// (the bot as the host has it now), so saving the form keeps a change made elsewhere: a bot that manages the
    /// team, another device.
    public func rebased(from base: BotDraft, onto fresh: BotDraft) -> BotDraft {
        var draft = self
        func follow<Value: Equatable>(_ field: WritableKeyPath<BotDraft, Value>) {
            if self[keyPath: field] == base[keyPath: field] { draft[keyPath: field] = fresh[keyPath: field] }
        }
        follow(\.name); follow(\.description); follow(\.avatarColor); follow(\.avatarShape); follow(\.backend)
        follow(\.command); follow(\.cwd); follow(\.permission); follow(\.mode); follow(\.model); follow(\.modelOptions)
        follow(\.fastMode); follow(\.commitCoauthor); follow(\.fallbacks); follow(\.selfFallbacks); follow(\.pinned); follow(\.hidden)
        follow(\.notify); follow(\.connectors); follow(\.skills); follow(\.computer); follow(\.manageTeam)
        follow(\.computerRuntime)
        follow(\.sharedMemory); follow(\.harnessMemory); follow(\.offeredToNetwork); follow(\.reachableByAssistants)
        follow(\.verifyCommand); follow(\.backgroundModel); follow(\.saver); follow(\.personality)
        return draft
    }
}

public extension Date {
    init(milliseconds: Int64) { self.init(timeIntervalSince1970: Double(milliseconds) / 1000) }
}
