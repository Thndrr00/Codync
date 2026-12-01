import CodyncKit
import CryptoKit
import Foundation
import Observation

public struct WorkspaceExport: Identifiable, Sendable {
    public let id = UUID()
    public let url: URL
    public let name: String
}

/// Everything a phone may do with a bot's workspace: browse and preview, upload/download, take or restore
/// snapshots, read git and the terminal, and approve destructive actions. Terminals are read-only here.
@MainActor @Observable
public final class ComputerToolsStore {
    public let botId: String
    private let store: BotStore
    public private(set) var summary: ComputerPanelSummary?
    public private(set) var files: [WorkspaceEntry] = []
    public private(set) var path = ""
    public private(set) var preview: WorkspacePreview?
    public private(set) var previewImage: Data?
    public private(set) var info: WorkspaceFileInfo?
    public private(set) var history: [WorkspaceHistoryEvent] = []
    public private(set) var snapshots: [WorkspaceSnapshot] = []
    public private(set) var diff: WorkspaceSnapshotDiff?
    public private(set) var git: GitPanel?
    public private(set) var gitLog: [GitCommit] = []
    public private(set) var gitDiff: GitDiff?
    public private(set) var tabs: [TerminalTab] = []
    public private(set) var terminalOutput = ""
    public private(set) var terminalAlive = false
    public private(set) var terminalExit: Int?
    public private(set) var terminalMatches: [TerminalSearch.Match] = []
    public private(set) var health: ComputerHealthPanel?
    public private(set) var pending: WorkspaceApproval?
    public private(set) var loading = false
    public private(set) var busy = false
    public private(set) var error: String?
    public private(set) var notice: String?
    public var export: WorkspaceExport?
    public private(set) var uploadName: String?
    public private(set) var uploadProgress: Double?
    public private(set) var selectedTab: String?
    public private(set) var selectedSnapshot: String?
    public private(set) var terminalSince = 0

    public init(botId: String, store: BotStore) {
        self.botId = botId
        self.store = store
    }

    private func request<T: Decodable>(_ method: String, _ body: WorkspaceRequest, timeout: TimeInterval = 30) async throws -> T {
        try await store.withLink { try await $0.call(method, body, timeout: timeout) }
    }

    public func loadSummary() async {
        do {
            var body = WorkspaceRequest(botId: botId)
            body.path = nil
            summary = try await request("computerPanel", body)
            error = nil
        } catch {
            self.error = message(error)
        }
    }

    // MARK: files

    public func load(path next: String? = nil) async {
        loading = true
        error = nil
        do {
            var body = WorkspaceRequest(botId: botId)
            body.path = next ?? path
            let page: WorkspaceListing = try await request("listComputerFiles", body)
            files = page.items
            path = next ?? path
            preview = nil
            previewImage = nil
            info = nil
            history = []
        } catch {
            self.error = message(error)
        }
        loading = false
    }

    public func open(_ entry: WorkspaceEntry) async {
        if entry.directory {
            await load(path: joined(entry.name))
            return
        }
        loading = true
        error = nil
        let target = joined(entry.name)
        do {
            var body = WorkspaceRequest(botId: botId)
            body.path = target
            async let infoRequest: WorkspaceFileInfo = request("workspaceFileInfo", body)
            async let previewRequest: WorkspacePreview = request("previewWorkspaceFile", body)
            let (file, text) = try await (infoRequest, previewRequest)
            info = file
            preview = text
            history = []
            if file.image && file.size <= 20 * 1024 * 1024 {
                previewImage = try? await fetchData(target, info: file)
            } else {
                previewImage = nil
            }
        } catch {
            self.error = message(error)
        }
        loading = false
    }

    public func loadHistory(_ path: String) async {
        do {
            var body = WorkspaceRequest(botId: botId)
            body.path = path
            let answer: WorkspaceHistory = try await request("workspaceFileHistory", body)
            history = answer.events
        } catch {
            self.error = message(error)
        }
    }

    public func report(_ message: String) {
        error = message
    }

    public func upload(name: String, data: Data) async {
        guard busy == false else { return }
        guard !WorkspaceLimits.isTooLarge(Int64(data.count)) else {
            error = "A workspace file is at most 100 MiB."
            return
        }
        busy = true
        error = nil
        uploadName = name
        uploadProgress = 0
        let id = UUID().uuidString.replacingOccurrences(of: "-", with: "").lowercased()
        let target = joined(name)
        do {
            var offset = 0
            repeat {
                let end = min(offset + 384 * 1024, data.count)
                var body = WorkspaceRequest(botId: botId)
                body.path = target
                body.uploadId = id
                body.offset = Int64(offset)
                body.data = data.subdata(in: offset..<end).base64EncodedString()
                body.done = end >= data.count
                let _: [String: CodableValue] = try await request("uploadWorkspaceFile", body, timeout: 60)
                offset = end
                uploadProgress = data.isEmpty ? 1 : Double(offset) / Double(data.count)
            } while offset < data.count
            notice = "Uploaded \(name)"
            await load(path: path)
        } catch {
            self.error = message(error)
        }
        uploadName = nil
        uploadProgress = nil
        busy = false
    }

    public func download(_ path: String) async {
        guard busy == false else { return }
        busy = true
        error = nil
        do {
            var body = WorkspaceRequest(botId: botId)
            body.path = path
            let info: WorkspaceFileInfo = try await request("workspaceFileInfo", body)
            guard !WorkspaceLimits.isTooLarge(info.size) else {
                throw FileDownloadError.tooLarge
            }
            let bytes = try await fetchData(path, info: info)
            let folder = FileManager.default.temporaryDirectory.appendingPathComponent("codync-workspace-\(UUID().uuidString)", isDirectory: true)
            try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
            let url = folder.appendingPathComponent(info.name)
            try bytes.write(to: url)
            export = WorkspaceExport(url: url, name: info.name)
        } catch {
            self.error = message(error)
        }
        busy = false
    }

    private func fetchData(_ path: String, info: WorkspaceFileInfo) async throws -> Data {
        guard !WorkspaceLimits.isTooLarge(info.size) else { throw FileDownloadError.tooLarge }
        var bytes = Data(capacity: Int(info.size))
        var offset: Int64 = 0
        while offset < info.size {
            var body = WorkspaceRequest(botId: botId)
            body.path = path
            body.offset = offset
            let chunk: [String: CodableValue] = try await request("downloadWorkspaceFile", body)
            guard let text = chunk["data"]?.string, let data = Data(base64Encoded: text), !data.isEmpty,
                  Int64(data.count) <= info.size - offset else {
                throw CocoaError(.fileReadCorruptFile)
            }
            bytes.append(data)
            offset += Int64(data.count)
        }
        let digest = SHA256.hash(data: bytes).map { String(format: "%02x", $0) }.joined()
        guard digest == info.sha256 else { throw FileDownloadError.integrity }
        return bytes
    }

    public func rename(_ path: String, to name: String) async {
        var body = WorkspaceRequest(botId: botId)
        body.path = path
        body.name = name
        await prepare("file.rename", body)
    }

    public func delete(_ path: String) async {
        var body = WorkspaceRequest(botId: botId)
        body.path = path
        await prepare("file.delete", body)
    }

    // MARK: snapshots

    public func loadSnapshots() async {
        loading = true
        error = nil
        do {
            let answer: WorkspaceSnapshots = try await request("workspaceSnapshots", WorkspaceRequest(botId: botId), timeout: 60)
            snapshots = answer.snapshots
        } catch {
            self.error = message(error)
        }
        loading = false
    }

    public func createSnapshot(label: String) async {
        guard busy == false else { return }
        busy = true
        error = nil
        do {
            var body = WorkspaceRequest(botId: botId)
            body.label = label
            let _: [String: CodableValue] = try await request("createWorkspaceSnapshot", body, timeout: 120)
            notice = "Snapshot saved"
            await loadSnapshots()
        } catch {
            self.error = message(error)
        }
        busy = false
    }

    public func compareSnapshot(_ id: String) async {
        selectedSnapshot = id
        diff = nil
        do {
            var body = WorkspaceRequest(botId: botId)
            body.snapshotId = id
            diff = try await request("workspaceSnapshotDiff", body, timeout: 120)
        } catch {
            self.error = message(error)
        }
    }

    public func restoreSnapshot(paths: [String]) async {
        guard let id = selectedSnapshot else { return }
        var body = WorkspaceRequest(botId: botId)
        body.snapshotId = id
        body.paths = paths
        await prepare("snapshot.restore", body)
    }

    public func deleteSnapshot(_ id: String) async {
        var body = WorkspaceRequest(botId: botId)
        body.snapshotId = id
        await prepare("snapshot.delete", body)
    }

    // MARK: git

    public func loadGit() async {
        loading = true
        error = nil
        do {
            let panel: GitPanel = try await request("gitPanel", WorkspaceRequest(botId: botId), timeout: 60)
            git = panel
            if panel.repository {
                let log: GitLog = try await request("gitLog", WorkspaceRequest(botId: botId), timeout: 30)
                gitLog = log.commits
            } else {
                gitLog = []
            }
        } catch {
            self.error = message(error)
        }
        loading = false
    }

    public func showDiff(_ path: String?) async {
        var body = WorkspaceRequest(botId: botId)
        body.path = path
        do {
            gitDiff = try await request("gitDiff", body, timeout: 60)
        } catch {
            self.error = message(error)
        }
    }

    public func commit(message: String, all: Bool, paths: [String]) async {
        var body = WorkspaceRequest(botId: botId)
        body.message = message
        body.all = all
        body.paths = paths
        await prepare("git.commit", body)
    }

    public func createBranch(_ name: String) async {
        var body = WorkspaceRequest(botId: botId)
        body.name = name
        await prepare("git.branch", body)
    }

    public func checkout(_ name: String) async {
        var body = WorkspaceRequest(botId: botId)
        body.name = name
        await prepare("git.checkout", body)
    }

    public func push() async {
        await prepare("git.push", WorkspaceRequest(botId: botId))
    }

    public func pullRequest(title: String, text: String, base: String) async {
        var body = WorkspaceRequest(botId: botId)
        body.title = title
        body.body = text
        body.base = base
        await prepare("git.pullRequest", body)
    }

    // MARK: terminals (read-only)

    public func loadTabs() async {
        do {
            let answer: TerminalTabs = try await request("terminalTabs", WorkspaceRequest(botId: botId))
            tabs = answer.tabs
            if let selected = selectedTab, !tabs.contains(where: { $0.id == selected }) { selectedTab = nil }
            if selectedTab == nil, let first = tabs.first { await attach(first.id) }
        } catch {
            self.error = message(error)
        }
    }

    public func attach(_ id: String) async {
        selectedTab = id
        terminalOutput = ""
        terminalSince = 0
        terminalMatches = []
        do {
            var body = WorkspaceRequest(botId: botId)
            body.tabId = id
            let chunk: TerminalChunk = try await request("reconnectTerminalTab", body)
            apply(chunk, reset: true)
        } catch {
            self.error = message(error)
        }
    }

    public func pollTerminal() async {
        guard let id = selectedTab else { return }
        do {
            var body = WorkspaceRequest(botId: botId)
            body.tabId = id
            body.since = terminalSince
            let chunk: TerminalChunk = try await request("readTerminalTab", body)
            apply(chunk, reset: chunk.reset)
        } catch {
            self.error = message(error)
        }
    }

    public func searchTerminal(_ query: String) async {
        guard let id = selectedTab, !query.trimmingCharacters(in: .whitespaces).isEmpty else {
            terminalMatches = []
            return
        }
        do {
            var body = WorkspaceRequest(botId: botId)
            body.tabId = id
            body.query = query
            let answer: TerminalSearch = try await request("searchTerminalTab", body)
            terminalMatches = answer.matches
        } catch {
            self.error = message(error)
        }
    }

    public func closeTerminal(_ id: String) async {
        var body = WorkspaceRequest(botId: botId)
        body.tabId = id
        await prepare("terminal.close", body)
    }

    private func apply(_ chunk: TerminalChunk, reset: Bool) {
        let text = String(data: Data(base64Encoded: chunk.data) ?? Data(), encoding: .utf8) ?? ""
        terminalOutput = reset ? text : terminalOutput + text
        if terminalOutput.count > 512 * 1024 { terminalOutput = String(terminalOutput.suffix(512 * 1024)) }
        terminalSince = chunk.offset
        terminalAlive = chunk.alive
        terminalExit = chunk.exit
    }

    // MARK: health and approvals

    public func loadHealth() async {
        loading = true
        error = nil
        do {
            health = try await request("computerHealthPanel", WorkspaceRequest(botId: botId), timeout: 120)
        } catch {
            self.error = message(error)
        }
        loading = false
    }

    private func prepare(_ action: String, _ body: WorkspaceRequest) async {
        guard busy == false else { return }
        busy = true
        error = nil
        do {
            var payload = body
            payload.action = action
            pending = try await request("prepareComputerAction", payload, timeout: 60)
        } catch {
            self.error = message(error)
        }
        busy = false
    }

    public func resolve(approve: Bool) async {
        guard let pending, busy == false else { return }
        busy = true
        error = nil
        do {
            var body = WorkspaceRequest(botId: botId)
            body.approvalId = pending.approvalId
            body.approve = approve
            let _: [String: CodableValue] = try await request("resolveComputerAction", body, timeout: 120)
            self.pending = nil
            notice = approve ? "Done" : "Cancelled"
            await refreshAfterAction(pending.kind)
        } catch {
            self.error = message(error)
        }
        busy = false
    }

    public func cancelApproval() { Task { await resolve(approve: false) } }

    private func refreshAfterAction(_ kind: String) async {
        if kind.hasPrefix("git.") {
            await loadGit()
        } else if kind.hasPrefix("snapshot.") {
            await loadSnapshots()
        } else if kind == "terminal.close" {
            selectedTab = nil
            terminalOutput = ""
            await loadTabs()
        } else {
            await load()
        }
    }

    private func joined(_ name: String) -> String {
        path.isEmpty ? name : "\(path)/\(name)"
    }

    private func message(_ error: Error) -> String {
        if error is DecodingError { return "Update Codync on your computer to use this workspace view." }
        return error.localizedDescription
    }
}

/// A tiny JSON reader for replies whose shape varies by method (a download chunk, a resolved action).
public enum CodableValue: Decodable, Sendable {
    case string(String)
    case number(Double)
    case bool(Bool)
    case array([CodableValue])
    case object([String: CodableValue])
    case null

    public init(from decoder: Decoder) throws {
        let container = try decoder.singleValueContainer()
        if container.decodeNil() { self = .null }
        else if let value = try? container.decode(String.self) { self = .string(value) }
        else if let value = try? container.decode(Bool.self) { self = .bool(value) }
        else if let value = try? container.decode(Double.self) { self = .number(value) }
        else if let value = try? container.decode([CodableValue].self) { self = .array(value) }
        else { self = .object(try container.decode([String: CodableValue].self)) }
    }

    public var string: String? {
        if case .string(let value) = self { return value }
        return nil
    }
}
