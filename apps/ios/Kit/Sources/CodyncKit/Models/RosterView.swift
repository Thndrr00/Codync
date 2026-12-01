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
