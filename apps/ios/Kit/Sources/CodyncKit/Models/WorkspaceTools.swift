import Foundation

/// The host's workspace file limit: one transfer or download above it is refused before reading.
public enum WorkspaceLimits {
    public static let maxFile: Int64 = 100 * 1024 * 1024

    public static func isTooLarge(_ size: Int64) -> Bool { size > maxFile }
}

/// One folder row in a bot's workspace (`listComputerFiles`).
public struct WorkspaceEntry: Decodable, Identifiable, Sendable, Hashable {
    public let name: String
    public let directory: Bool
    public let link: Bool
    public let size: Int64
    public let modified: Int64?
    public var id: String { name }
}

public struct WorkspaceListing: Decodable, Sendable {
    public let items: [WorkspaceEntry]
    public let truncated: Bool
}

public struct WorkspaceFileInfo: Decodable, Sendable {
    public let name: String
    public let path: String
    public let size: Int64
    public let sha256: String
    public let modified: Int64?
    public let mime: String?
    public let image: Bool
    public let text: Bool
}

public struct WorkspacePreview: Decodable, Sendable {
    public let text: String?
    public let binary: Bool
    public let truncated: Bool
    public let size: Int64
}

public struct WorkspaceApproval: Decodable, Sendable, Identifiable {
    public let approvalId: String
    public let summary: String
    public let kind: String
    public var id: String { approvalId }
}

public struct WorkspaceHistoryEvent: Decodable, Sendable, Identifiable {
    public let at: Int64
    public let path: String
    public let from: String?
    public let action: String
    public let size: Int64
    public let sha256: String?
    public let actor: String
    public var id: String { "\(at):\(path):\(action)" }
}

public struct WorkspaceHistory: Decodable, Sendable {
    public let path: String
    public let name: String
    public let events: [WorkspaceHistoryEvent]
    /// Events already returned before this page; pass as `before` for the next page.
    public let next: Int?
    public let total: Int?
}

public struct WorkspaceSnapshot: Decodable, Sendable, Identifiable {
    public let id: String
    public let label: String
    public let reason: String
    public let createdAt: Int64
    public let files: Int
    public let bytes: Int64
    public let archiveBytes: Int64
    public let skipped: Int
}

public struct WorkspaceSnapshots: Decodable, Sendable {
    public let snapshots: [WorkspaceSnapshot]
    public let retention: SnapshotRetention?
}

/// The host's snapshot policy: the newest `keep` archives stay, and any older than `days` go.
public struct SnapshotRetention: Decodable, Sendable, Equatable {
    public let keep: Int
    public let days: Int?
    public let archiveBytes: Int64?
}

public struct WorkspaceDiffRow: Decodable, Sendable, Identifiable {
    public let path: String
    public let size: Int64
    public var id: String { path }
}

public struct WorkspaceSnapshotDiff: Decodable, Sendable {
    public let snapshotId: String
    public let added: [WorkspaceDiffRow]
    public let modified: [WorkspaceDiffRow]
    public let deleted: [WorkspaceDiffRow]
    public let files: Int
    public let bytes: Int64
}

public struct GitStatusRow: Decodable, Sendable, Identifiable {
    public let path: String
    public let originalPath: String?
    public let index: String
    public let worktree: String
    public let status: String
    public var id: String { path }
}

public struct GitBranch: Decodable, Sendable, Identifiable {
    public let name: String
    public let current: Bool
    public var id: String { name }
}

public struct GitCommitSummary: Decodable, Sendable {
    public let short: String
    public let at: Int64?
    public let subject: String
}

public struct GitCommit: Decodable, Sendable, Identifiable {
    public let hash: String
    public let short: String
    public let author: String
    public let at: Int64
    public let subject: String
    public var id: String { hash }
}

public struct GitPanel: Decodable, Sendable {
    public let available: Bool
    public let repository: Bool
    public let message: String?
    public let branch: String?
    public let branches: [GitBranch]
    public let status: [GitStatusRow]
    public let clean: Bool
    public let lastCommit: GitCommitSummary?
    public let remote: String?
    public let repositoryName: String?
    /// Branches already on origin, and origin's default branch (which a pull request targets).
    public let remoteBranches: [String]?
    public let defaultBranch: String?
    public let githubConfigured: Bool
    public let ahead: Int?
    public let behind: Int?
}

public struct GitLog: Decodable, Sendable {
    public let commits: [GitCommit]
}

public struct GitDiff: Decodable, Sendable {
    public let path: String?
    public let staged: Bool
    public let diff: String
    public let truncated: Bool
}

public struct TerminalTab: Decodable, Sendable, Identifiable {
    public let id: String
    public let title: String
    public let cwd: String
    public let createdAt: Int64
    public let lastActivity: Int64
    public let alive: Bool
    public let exit: Int?
    public let size: Int
}

public struct TerminalTabs: Decodable, Sendable {
    public let tabs: [TerminalTab]
}

public struct TerminalChunk: Decodable, Sendable {
    public let id: String
    public let data: String
    public let offset: Int
    public let start: Int
    public let reset: Bool
    public let alive: Bool
    public let exit: Int?
    public let size: Int
}

public struct TerminalSearch: Decodable, Sendable {
    public struct Match: Decodable, Sendable, Identifiable {
        public let line: Int
        public let text: String
        public var id: String { "\(line):\(text)" }
    }
    public let query: String
    public let matches: [Match]
    public let truncated: Bool
}

public struct ComputerHealthAgent: Decodable, Sendable, Identifiable {
    public let botId: String
    public let botName: String
    public let pid: Int
    public let rss: Int64
    public var id: String { "\(botId):\(pid)" }
}

public struct ComputerHealthReading: Decodable, Sendable {
    public let ramTotal: Int64?
    public let ramFree: Int64?
    public let cpu: Double?
    public let diskTotal: Int64?
    public let diskFree: Int64?
    public let ramUsedPercent: Int?
    public let level: String?
    public let agents: [ComputerHealthAgent]?
}

public struct ComputerHealthService: Decodable, Sendable, Identifiable {
    public let id: String
    public let name: String
    public let state: String
    public let pid: Int?
    public let rss: Int64?
    public let cpu: Double?
}

public struct ComputerDiskUse: Decodable, Sendable, Identifiable {
    public let id: String
    public let label: String
    public let path: String
    public let bytes: Int64
}

public struct ComputerDisk: Decodable, Sendable {
    public let services: [ComputerDiskUse]
    public let total: Int64
}

public struct LargeWorkspaceFile: Decodable, Sendable, Identifiable {
    public let path: String
    public let size: Int64
    public let name: String
    public var id: String { path }
}

public struct ListeningPort: Decodable, Sendable, Identifiable {
    public let address: String
    public let port: Int?
    public let pid: Int?
    public let process: String?
    public var id: String { "\(address):\(port ?? 0):\(pid ?? 0)" }
}

public struct ListeningPorts: Decodable, Sendable {
    public let ports: [ListeningPort]
    public let note: String?
}

public struct CleanupCandidate: Decodable, Sendable, Identifiable {
    public let id: String
    public let kind: String
    public let label: String
    public let name: String
    public let path: String
    public let size: Int64
}

public struct CleanupPlan: Decodable, Sendable {
    public let candidates: [CleanupCandidate]
    public let bytes: Int64
}

public struct ComputerHealthPanel: Decodable, Sendable {
    public let health: ComputerHealthReading
    public let diskTotal: Int64?
    public let diskFree: Int64?
    public let services: [ComputerHealthService]
    public let disk: ComputerDisk
    public let largeFiles: [LargeWorkspaceFile]
    public let ports: ListeningPorts
    public let cleanup: CleanupPlan
}

public struct ComputerPanelPermissions: Decodable, Sendable {
    public let browser: Bool
    public let files: Bool
    public let shell: Bool
}

public struct ComputerPanelSummary: Decodable, Sendable {
    public let enabled: Bool
    public let permissions: ComputerPanelPermissions
    public let workspace: String
}

/// One body for the workspace methods: every field is optional and omitted when nil.
public struct WorkspaceRequest: Encodable, Sendable {
    public var botId: String
    public var path: String?
    public var name: String?
    public var uploadId: String?
    public var offset: Int64?
    public var data: String?
    public var done: Bool?
    public var before: Int?
    public var limit: Int?
    public var keep: Int?
    public var days: Int?
    public var snapshotId: String?
    public var label: String?
    public var action: String?
    public var approvalId: String?
    public var approve: Bool?
    public var paths: [String]?
    public var message: String?
    public var all: Bool?
    public var title: String?
    public var body: String?
    public var base: String?
    public var tabId: String?
    public var since: Int?
    public var query: String?
    public var candidateIds: [String]?
    public var cols: Int?
    public var rows: Int?

    public init(botId: String) { self.botId = botId }
}
