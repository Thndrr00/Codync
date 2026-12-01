import Foundation

/// What importing an account file would do, as `previewAccountImport` answers it.
public struct AccountImportPreview: Codable, Sendable {
    public let exportedAt: Int64
    public let sections: [Section]
    public let notice: String

    public struct Section: Codable, Sendable, Identifiable {
        public var id: String { section }
        public let section: String
        public let new: Int
        public let same: Int
        public let conflicts: Int
        public let unavailable: Int
        public let imported: Int
        public let items: [Item]

        public init(section: String, new: Int, same: Int, conflicts: Int, unavailable: Int, imported: Int,
                    items: [Item]) {
            self.section = section
            self.new = new
            self.same = same
            self.conflicts = conflicts
            self.unavailable = unavailable
            self.imported = imported
            self.items = items
        }
    }

    public struct Item: Codable, Sendable, Identifiable {
        public var id: String { "\(title)|\(status)|\(detail)" }
        public let title: String
        public let status: String
        public let detail: String

        public init(title: String, status: String, detail: String) {
            self.title = title
            self.status = status
            self.detail = detail
        }
    }
}

/// What `importAccount` did: counts per section and the items that failed.
public struct AccountImportReport: Codable, Sendable {
    public let sections: [Section]
    public let failed: [Failure]

    public struct Section: Codable, Sendable, Identifiable {
        public var id: String { section }
        public let section: String
        public let imported: Int
        public let skipped: Int
    }

    public struct Failure: Codable, Sendable, Identifiable {
        public var id: String { "\(section)|\(title)|\(error)" }
        public let section: String
        public let title: String
        public let error: String
    }
}
