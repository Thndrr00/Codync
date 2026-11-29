import Foundation

/// The computer's open catalog, as `toolboxList` answers it (Android `ToolCatalog`): every area of
/// the document with the programs it lists, what this computer has and what it can run.
public struct ToolCatalog: Codable, Sendable, Equatable {
    public struct Tool: Codable, Sendable, Equatable, Identifiable {
        public let id: String
        public let name: String
        public let license: String
        public let mode: String
        public let stance: String
        public let note: String
        public let runnable: Bool
        public let installed: Bool?
        public let version: String?
    }

    public struct Area: Codable, Sendable, Equatable, Identifiable {
        public let id: String
        public let number: Int
        public let title: String
        public let note: String
        public let tools: [Tool]

        /// What this computer has of the area, for the heading's count.
        public var installed: Int { tools.filter { $0.installed == true }.count }
    }

    /// One area with what the page shows of it.
    public struct ShownArea: Sendable, Equatable, Identifiable {
        public let area: Area
        public let tools: [Tool]
        public var id: String { area.id }
    }

    public let areas: [Area]
    public let installed: Int
    public let runnable: Int
    public let probed: Bool

    /// What to show: what is installed, or everything, narrowed by the search. An area with nothing
    /// left drops out, as on the desktop.
    public func shown(query: String, all: Bool) -> [ShownArea] {
        let needle = query.trimmingCharacters(in: .whitespaces)
        return areas.compactMap { area in
            // An area's own name keeps its tools: "Terminal" should find them even when no
            // program's line says it.
            let inArea = !needle.isEmpty
                && (area.title.localizedCaseInsensitiveContains(needle) || area.note.localizedCaseInsensitiveContains(needle))
            let tools = area.tools.filter { tool in
                (all || tool.installed == true)
                    && (needle.isEmpty || inArea || [tool.name, tool.id, tool.note, tool.mode, tool.license, tool.stance]
                        .contains { $0.localizedCaseInsensitiveContains(needle) })
            }
            return tools.isEmpty ? nil : ShownArea(area: area, tools: tools)
        }
    }
}
