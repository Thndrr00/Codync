import Foundation

/// Host-owned memory tools; the host validates every form and optimistic version.
public struct MemoryWorkbench: Codable, Sendable {
    public let sections: [MemoryWorkbenchSection]
}

public struct MemoryWorkbenchChoice: Codable, Sendable, Identifiable {
    public let id: String
    public let label: String
}

public struct MemoryWorkbenchField: Codable, Sendable, Identifiable {
    public var id: String { key }
    public let key: String
    public let label: String
    public let value: String
    public let multiline: Bool
    public let options: [MemoryWorkbenchChoice]
}

public struct MemoryWorkbenchAction: Codable, Sendable {
    public let id: String
    public let label: String
    public let args: [String: String]
    public let fields: [MemoryWorkbenchField]
    public let confirmation: String
    public var initialArguments: [String: String] {
        args.merging(Dictionary(uniqueKeysWithValues: fields.map { ($0.key, $0.value) })) { _, field in field }
    }
}

public struct MemoryWorkbenchNode: Codable, Sendable, Identifiable {
    public let id: String
    public let title: String
    public let detail: String
    public let text: String
    public let links: [MemoryWorkbenchChoice]
    public let actions: [MemoryWorkbenchAction]
}

public struct MemoryWorkbenchSection: Codable, Sendable, Identifiable {
    public let id: String
    public let title: String
    public let detail: String
    public let items: [MemoryWorkbenchNode]
    public let actions: [MemoryWorkbenchAction]
}

extension HostClient {
    public func memoryWorkbench(botId: String) async throws -> MemoryWorkbench {
        struct Body: Encodable { let botId: String }
        return try await call("memoryWorkbench", Body(botId: botId))
    }

    public func memoryWorkbenchAction(botId: String, action: String, args: [String: String], confirmed: Bool) async throws -> MemoryWorkbench {
        struct Body: Encodable { let botId: String; let action: String; let args: [String: String]; let confirmed: Bool }
        return try await call("memoryWorkbenchAction", Body(botId: botId, action: action, args: args, confirmed: confirmed))
    }
}
