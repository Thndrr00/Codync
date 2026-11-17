import Foundation

// A design project shared with this computer's team (`designProjectsShared`): a bot workspace folder, the
// artifacts its bots published and the design system they follow. Local to this computer: nothing syncs to
// the cloud or another computer.

/// One bot that reads a shared design project, as the user sees it.
public struct SharedDesignProjectMember: Codable, Hashable, Sendable, Identifiable {
    public var id: String
    public var name: String

    public init(id: String, name: String) {
        self.id = id
        self.name = name
    }

    /// Lenient: a newer host may add fields this app doesn't know.
    public init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        id = try c.decode(String.self, forKey: .id)
        name = try c.decodeIfPresent(String.self, forKey: .name) ?? id
    }
}

public struct SharedDesignProject: Codable, Hashable, Sendable, Identifiable {
    public var id: String
    public var name: String
    /// The workspace folder the project's bots read.
    public var path: String
    /// The bots that read it.
    public var members: [SharedDesignProjectMember]
    /// The artifacts its member bots published.
    public var artifactCount: Int

    /// Whether `botId` reads this project: an older host's answer, which has no members, is nobody's.
    public func hasMember(_ botId: String) -> Bool {
        members.contains { $0.id == botId }
    }

    /// Who reads it, as its row says it.
    public var membersLine: String {
        members.isEmpty ? "Shared with nobody yet" : members.map(\.name).joined(separator: ", ")
    }

    /// What it counts: "1 artifact" or "4 artifacts".
    public var artifactsLine: String {
        artifactCount == 1 ? "1 artifact" : "\(artifactCount) artifacts"
    }

    /// Lenient: a newer host may add fields this app doesn't know.
    public init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        id = try c.decode(String.self, forKey: .id)
        name = try c.decodeIfPresent(String.self, forKey: .name) ?? id
        path = try c.decodeIfPresent(String.self, forKey: .path) ?? ""
        members = try c.decodeIfPresent([SharedDesignProjectMember].self, forKey: .members) ?? []
        artifactCount = try c.decodeIfPresent(Int.self, forKey: .artifactCount) ?? 0
    }
}

public extension SharedDesignProject {
    /// The projects in one `designProjectsShared` answer; an older host has no method, so there are none.
    static func list(in data: Data) -> [SharedDesignProject] {
        struct Answer: Decodable { var projects: [SharedDesignProject] }
        return (try? JSONDecoder().decode(Answer.self, from: data))?.projects ?? []
    }
}
