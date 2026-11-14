import Foundation

// A project of a local OpenDesign daemon (`designProjects`): the files a bot's visual work reads.

public struct DesignProject: Sendable, Identifiable, Hashable {
    public var id: String
    public var name: String

    public init(id: String, name: String) {
        self.id = id
        self.name = name
    }
}

public extension DesignProject {
    /// The projects in one `designProjects` answer, which the host passes through from OpenDesign: its own
    /// array, or `{"projects": [...]}`. An entry without an id is skipped and one without a name shows its id;
    /// an answer in neither shape (an older or newer daemon) is none, so the picker stays out.
    static func list(in data: Data) -> [DesignProject] {
        guard let object = try? JSONSerialization.jsonObject(with: data) else { return [] }
        let rows = (object as? [Any]) ?? ((object as? [String: Any])?["projects"] as? [Any]) ?? []
        return rows.compactMap { row in
            guard let row = row as? [String: Any],
                  let id = row["id"] as? String,
                  !id.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty else { return nil }
            let name = (row["name"] as? String).flatMap {
                $0.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty ? nil : $0
            }
            return DesignProject(id: id, name: name ?? id)
        }
    }
}
