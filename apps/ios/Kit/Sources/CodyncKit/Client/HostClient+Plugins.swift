import Foundation

// Plugins (`market::plugins`): an `open-design.json` package installed from a folder, an https
// archive or this computer's registry. Installing only stages it; approval installs what it carries.

public extension HostClient {
    /// This computer's plugin registry, newest first.
    func designPlugins() async throws -> [DesignPlugin] {
        struct Res: Decodable { var items: [DesignPlugin] }
        let res: Res = try await call("plugins")
        return res.items
    }

    /// Stages a folder, an https archive or an id the registry has; it always lands unapproved.
    func installPlugin(source: String) async throws -> DesignPlugin {
        struct Body: Encodable { var source: String }
        struct Res: Decodable { var plugin: DesignPlugin; var requiresApproval: Bool? }
        let res: Res = try await call("installPlugin", Body(source: source), timeout: 120)
        return res.plugin
    }

    /// Approves the files that are there now; that is what installs the payload.
    func approvePlugin(id: String, version: String) async throws -> DesignPlugin {
        struct Body: Encodable { var id, version: String }
        struct Res: Decodable { var plugin: DesignPlugin }
        let res: Res = try await call("approvePlugin", Body(id: id, version: version), timeout: 120)
        return res.plugin
    }

    /// Takes approval back; what that approval already installed stays.
    func revokePlugin(id: String, version: String) async throws -> DesignPlugin {
        struct Body: Encodable { var id, version: String }
        struct Res: Decodable { var plugin: DesignPlugin }
        let res: Res = try await call("revokePlugin", Body(id: id, version: version), timeout: 60)
        return res.plugin
    }

    /// Writes a minimal skill plugin under this computer's plugins folder.
    func pluginScaffold(id: String, title: String) async throws -> PluginScaffold {
        struct Body: Encodable { var id, title: String }
        return try await call("pluginScaffold", Body(id: id, title: title), timeout: 60)
    }
}
