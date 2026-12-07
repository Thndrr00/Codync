import Foundation

/// A saved roster view on this device: a status filter plus an optional model, section or computer.
public struct RosterView: Codable, Identifiable, Hashable, Sendable {
    public var id: String
    public var name: String
    public var filter: RosterFilter
    public var model: String?
    public var section: String?
    public var computerId: String?
    /// How many bots match on the computer that answered.
    public var count: Int?

    public init(id: String = "", name: String, filter: RosterFilter = .all, model: String? = nil, section: String? = nil, computerId: String? = nil, count: Int? = nil) {
        self.id = id
        self.name = name
        self.filter = filter
        self.model = model
        self.section = section
        self.computerId = computerId
        self.count = count
    }
}

public extension RosterView {
    /// The same saved view across computers, merged by `id` with each computer's `count` added. A view one
    /// computer has and another doesn't is kept once; deleting it everywhere leaves nothing to merge.
    static func merge(_ pages: [[RosterView]]) -> [RosterView] {
        var merged: [String: RosterView] = [:]
        for view in pages.flatMap({ $0 }) {
            if var found = merged[view.id] {
                found.count = (found.count ?? 0) + (view.count ?? 0)
                merged[view.id] = found
            } else {
                merged[view.id] = view
            }
        }
        return merged.values.sorted { $0.name.localizedCaseInsensitiveCompare($1.name) == .orderedAscending }
    }
}
