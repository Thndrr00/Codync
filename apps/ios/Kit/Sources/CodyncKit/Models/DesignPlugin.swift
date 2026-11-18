import Foundation

// A plugin entry in this computer's registry (`plugins`): an `open-design.json` package that waits
// in quarantine until its files are approved. Approval is what installs what it carries; nothing in
// a plugin is ever executed. See docs/features/plugins.md.

public struct DesignPlugin: Decodable, Sendable, Hashable {
    /// The manifest's name: lowercase letters, digits, `.`, `-` and `_`.
    public var id: String
    public var version: String
    public var title: String
    /// `skill`, `scenario`, `bundle` or `atom`.
    public var kind: String
    public var installed: Bool
    public var approved: Bool
    public var revoked: Bool
    public var sha256: String?
    public var signature: String?
    public var signedBy: String?
    /// The quarantined folder, while it is there.
    public var path: String?
    /// The manifest's own fields, listed only while its folder is there.
    public var specVersion: String?
    public var name: String?
    public var description: String?
    public var mode: String?
    public var capabilities: [String]?
    public var inputs: [DesignPluginInput]?
    public var designSystem: String?

    /// One row per version: a plugin id alone repeats across versions.
    public var identity: String { "\(id)@\(version)" }

    /// Approved files are usable; a revoked version never is again.
    public var usable: Bool { approved && !revoked }

    /// Where the entry stands, in one word.
    public var stateLabel: String {
        if revoked { return "Revoked" }
        if approved { return "Approved" }
        return installed ? "Quarantined" : "Not installed"
    }

    /// The first host with the plugin methods; an older one has none, so Extensions leaves Plugins out.
    public static let firstHost = "2.39.0"
}

/// One value a manifest says a client may ask for. Listed; nothing answers it yet.
public struct DesignPluginInput: Decodable, Sendable, Hashable {
    public var id: String
    public var label: String
    public var type: String
    public var required: Bool?
}

/// What `pluginScaffold` writes: a minimal skill plugin to edit.
public struct PluginScaffold: Decodable, Sendable {
    public var path: String
    public var files: [String]?
    public var ok: Bool?
    public var issues: [PluginIssue]?
}

public struct PluginIssue: Decodable, Sendable {
    public var path: String?
    public var message: String
}

/// Whether this computer lists plugins; an older host has no `plugins` method.
public func hasDesignPlugins(_ version: String?) -> Bool {
    guard let version else { return false }
    return !AppVersion.isBelow(version, DesignPlugin.firstHost)
}
