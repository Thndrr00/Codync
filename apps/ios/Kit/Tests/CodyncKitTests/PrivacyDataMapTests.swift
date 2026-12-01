import Foundation
import Testing
@testable import CodyncKit

struct PrivacyDataMapTests {
    @Test func mapKeepsStorageRetentionAndManagementLinks() throws {
        let data = Data(#"{"policyUrl":"https://codync.dev/privacy","entries":[{"id":"work","title":"Work","location":"Computer","retention":"Until removed","egress":"Provider","manageUrl":"https://codync.dev/docs/privacy"}]}"#.utf8)
        let map = try JSONDecoder().decode(PrivacyDataMap.self, from: data)
        #expect(map.entries.first?.id == "work")
        #expect(map.entries.first?.retention == "Until removed")
        #expect(map.entries.first?.manageUrl == "https://codync.dev/docs/privacy")
    }
    @Test func emptyMapDoesNotInventCategories() throws {
        let map = try JSONDecoder().decode(PrivacyDataMap.self, from: Data(#"{"policyUrl":"https://codync.dev/privacy","entries":[]}"#.utf8))
        #expect(map.entries.isEmpty)
    }
}
