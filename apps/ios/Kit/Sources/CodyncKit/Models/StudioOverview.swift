import Foundation

// A read-only view of the OpenDesign studio this computer runs (`studioOverview`), shared with every
// client: state, catalog counts, projects, render queue, kept backups and update status. No local
// paths cross the answer, so this is what a phone or the terminal can show.

public struct StudioOverview: Codable, Sendable {
    public struct Project: Codable, Hashable, Identifiable, Sendable {
        public var id: String
        public var name: String
    }

    public struct Catalog: Codable, Hashable, Sendable {
        public var skills: Int?
        public var skillNames: [String]
        public var templates: Int?
        public var templateNames: [String]
        public var plugins: Int?
        public var media: Media?

        public struct Media: Codable, Hashable, Sendable {
            public var images: Int?
            public var videos: Int?
        }

        public init(skills: Int? = nil, skillNames: [String] = [], templates: Int? = nil,
                    templateNames: [String] = [], plugins: Int? = nil, media: Media? = nil) {
            self.skills = skills
            self.skillNames = skillNames
            self.templates = templates
            self.templateNames = templateNames
            self.plugins = plugins
            self.media = media
        }

        public init(from decoder: Decoder) throws {
            let c = try decoder.container(keyedBy: CodingKeys.self)
            skills = try c.decodeIfPresent(Int.self, forKey: .skills)
            skillNames = try c.decodeIfPresent([String].self, forKey: .skillNames) ?? []
            templates = try c.decodeIfPresent(Int.self, forKey: .templates)
            templateNames = try c.decodeIfPresent([String].self, forKey: .templateNames) ?? []
            plugins = try c.decodeIfPresent(Int.self, forKey: .plugins)
            media = try c.decodeIfPresent(Media.self, forKey: .media)
        }
    }

    public struct Render: Codable, Hashable, Identifiable, Sendable {
        public var id: String
        public var projectName: String?
        public var projectId: String?
        public var kind: String?
        public var state: String?
        public var progress: Double?
    }

    public struct Backup: Codable, Hashable, Sendable {
        public var name: String
        public var size: Int64?
        public var createdAt: Int64?
    }

    public struct Update: Codable, Hashable, Sendable {
        public var installed: String?
        public var latest: String?
        public var available: Bool
        public var phase: String?

        public init(installed: String? = nil, latest: String? = nil, available: Bool = false, phase: String? = nil) {
            self.installed = installed
            self.latest = latest
            self.available = available
            self.phase = phase
        }

        public init(from decoder: Decoder) throws {
            let c = try decoder.container(keyedBy: CodingKeys.self)
            installed = try c.decodeIfPresent(String.self, forKey: .installed)
            latest = try c.decodeIfPresent(String.self, forKey: .latest)
            available = try c.decodeIfPresent(Bool.self, forKey: .available) ?? false
            phase = try c.decodeIfPresent(String.self, forKey: .phase)
        }
    }

    public var state: String
    public var version: String?
    public var space: Int64?
    public var error: String?
    public var projects: [Project]
    public var catalog: Catalog
    public var renders: [Render]
    public var backups: [Backup]
    public var backupsMessage: String?
    public var update: Update

    public init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        state = try c.decodeIfPresent(String.self, forKey: .state) ?? "stopped"
        version = try c.decodeIfPresent(String.self, forKey: .version)
        space = try c.decodeIfPresent(Int64.self, forKey: .space)
        error = try c.decodeIfPresent(String.self, forKey: .error)
        projects = try c.decodeIfPresent([Project].self, forKey: .projects) ?? []
        catalog = try c.decodeIfPresent(Catalog.self, forKey: .catalog) ?? Catalog.empty
        renders = try c.decodeIfPresent([Render].self, forKey: .renders) ?? []
        backups = try c.decodeIfPresent([Backup].self, forKey: .backups) ?? []
        backupsMessage = try c.decodeIfPresent(String.self, forKey: .backupsMessage)
        update = try c.decodeIfPresent(Update.self, forKey: .update) ?? Update.empty
    }
}

public extension StudioOverview {
    /// A host that isn't running, or an answer this app can't read, has no overview.
    static func decode(in data: Data) -> StudioOverview? {
        try? JSONDecoder().decode(StudioOverview.self, from: data)
    }

    /// "Running", "Starting…", and so on, as the status row says it.
    var stateLabel: String {
        switch state {
        case "running": "Running"
        case "starting": "Starting…"
        case "missing": "Not installed"
        case "error": "Not running"
        default: "Stopped"
        }
    }

    /// "3 skills · Logo, Deck, Poster", or the count alone when the build names nothing.
    func countLine(_ count: Int?, names: [String]) -> String {
        guard let count else { return "Not reported" }
        let shown = names.map(\.trimmed).filter { !$0.isEmpty }.prefix(3)
        return shown.isEmpty ? "\(count)" : "\(count) · \(shown.joined(separator: ", "))"
    }
}

public extension StudioOverview.Catalog {
    static let empty = StudioOverview.Catalog()
}

public extension StudioOverview.Update {
    static let empty = StudioOverview.Update()
}

private extension String {
    var trimmed: String { trimmingCharacters(in: .whitespacesAndNewlines) }
}
